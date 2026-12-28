#!/usr/bin/env python3
"""Reads a recording of the play tracker (src/track.rs) and says what happened in it.

    python3 tools/read_track.py recording.json [more files] [--map out.png] [--timeline]

Takes the file the browser saves, the desktop game's isla_spy_track.jsonl, or documents of the `plays` collection of the
claude.ai copy as db_query gives them (one JSON object a line, or a list). Pieces found twice count once.
--map draws each mission's path (needs Pillow, and the game built, for the ground under it); --timeline lists every event but the notes of his hands.
"""
import json, math, os, subprocess, sys, tempfile
from collections import Counter, defaultdict


def pieces(path):
    """(id, order, text) of every piece of recording in a file."""
    raw = open(path, encoding='utf-8').read()
    try:
        whole = [json.loads(raw)]
    except ValueError:
        whole = []
        for line in raw.splitlines():
            try:
                whole.append(json.loads(line))
            except ValueError:
                pass   # (a half-written line, or words around the documents)
    if whole and all(isinstance(o, dict) and 'e' in o and 'r' in o for o in whole):
        yield path, (0, 0), whole
        return
    def look(o):
        if isinstance(o, list):
            for q in o:
                yield from look(q)
        elif isinstance(o, dict):
            if isinstance(o.get('text'), str) and 'visit' in o and 'n' in o:
                lines = []
                for l in o['text'].splitlines():
                    try:
                        lines.append(json.loads(l))
                    except ValueError:
                        pass
                yield (o['visit'], o['n']), (o['visit'], o['n']), lines
            else:
                for q in o.values():
                    if isinstance(q, (dict, list)):
                        yield from look(q)
    yield from look(whole)


def missions(paths):
    seen = {}
    for p in paths:
        for key, order, lines in pieces(p):
            seen.setdefault(key, (order, lines))
    runs = []
    for _, lines in sorted(seen.values(), key=lambda v: v[0]):
        for l in lines:
            if l['e'] == 'start':
                runs.append([])
            if runs:
                runs[-1].append(l)
            else:
                runs.append([l])   # (its beginning is lost)
    return runs


def clock(s):
    return f'{int(s // 60)}:{int(s % 60):02d}'


def pct(a, b):
    return f'{100 * a / b:.0f}%' if b else '-'


def report(run, k, timeline):
    first = run[0]
    r0 = first['r']
    of = defaultdict(list)
    for l in run:
        of[l['e']].append(l)
    pos = of['pos']
    secs = run[-1]['r'] - r0
    print(f'\n=== Mission {k}: island {first.get("seed", "?")}, day {first.get("day", "?")}, {first.get("hour", "?")} h, ' f'{clock(secs)} of play' + (f' (carried on {clock(first["since_landing"])} after landing)' if first.get('since_landing', 0) > 5 else ''))
    end = (of['end'] or of['leave'] or [None])[-1]
    print('Ended:', 'recording stops' if not end else end.get('fate') or end.get('why'))
    if not pos:
        return

    hands = [n for l in of['hands'] for n in l['all']]
    if hands:
        print(f"Testing room: {len(hands)} notes of the keys, the mouse and where the two of them were (what is in them: docs/HANDOVER.md)")
    print('\nHow he moved')
    share = Counter(p['how'] for p in pos)
    print('  ' + ', '.join(f'{h} {pct(n, len(pos))}' for h, n in share.most_common()))
    far = sum(p['went'] for p in pos)
    inside = sum(p['room'] is not None for p in pos)
    print(f'  {far:.0f} units in all; indoors {pct(inside, len(pos))}; hunted {pct(sum(p["hunters"] > 0 for p in pos), len(pos))}; hands full: ' + ', '.join(f'{t} {pct(n, len(pos))}' for t, n in Counter(p['tool'] for p in pos).most_common()))
    # stuck: the keys say go, and he hardly does
    spots, run_of = [], []
    for p in pos + [None]:
        if p and p['going'] > 0.8 and p['went'] < 3 and p['how'] in ('walk', 'stand', 'crouch', 'sprint', 'swim'):
            run_of.append(p)
        else:
            if len(run_of) >= 2:
                spots.append(run_of)
            run_of = []
    print(f'  Pushing against something: {len(spots)} times, {sum(len(s) for s in spots) * 0.5:.0f} s in all')
    for s in sorted(spots, key=len, reverse=True)[:5]:
        print(f'    {clock(s[0]["r"] - r0)}  {len(s) * 0.5:.1f} s at {s[0]["x"]:.0f},{s[0]["y"]:.0f}' + (f' in room {s[0]["room"]}' if s[0]['room'] else ''))
    idle, was = [], None
    for p in pos + [None]:
        if p and p['how'] in ('stand', 'crouch', 'prone') and p['went'] < 1 and p['going'] < 0.1:
            was = was or p
            last = p
        elif was:
            if last['r'] - was['r'] > 12:
                idle.append((last['r'] - was['r'], was))
            was = None
    print(f'  Standing still over 12 s: {len(idle)} times' + (': ' + ', '.join(f'{clock(p["r"] - r0)} for {s:.0f} s' for s, p in sorted(idle, key=lambda i: -i[0])[:6]) if idle else ''))

    if of['shard']:
        print('\nShards')
        before = r0
        for n, l in enumerate(of['shard'], 1):
            print(f'  {l.get("n", n)}: at {clock(l["r"] - r0)}, {clock(l["r"] - before)} after the last')
            before = l['r']

    print('\nHunters')
    by = defaultdict(list)
    for h in of['hunter_off']:
        by[h['sp']].append(h)
    for sp, hs in sorted(by.items(), key=lambda v: -len(v[1])):
        print(f'  {sp}: {len(hs)} times, {sum(h["secs"] for h in hs) / len(hs):.0f} s each, nearest {min(h["nearest"] for h in hs):.0f}, seen by the player {sum(h["seen"] for h in hs)} of {len(hs)}, killed {sum(h["dead"] for h in hs)}')
    if not by:
        print('  none')
    blows, dodges = of['blow'], of['dodge']
    print(f'  Blows {len(blows)} ({sum(not b["seen"] for b in blows)} unseen); dodges {len(dodges)}, {sum(d["blow_coming"] for d in dodges)} with a blow on its way; {len(of["dodged"])} blows dodged')
    for b in blows:
        d = next((d for d in dodges if 0 <= d['t'] - b['t'] < 0.6), None)
        if d:
            b['reacted'] = d['t'] - b['t']
    quick = sorted(b['reacted'] for b in blows if 'reacted' in b)
    if quick:
        print(f'  Time to react to a blow: {quick[len(quick) // 2]:.2f} s in the middle, {quick[0]:.2f} at best')
    for h in of['hurt']:
        print(f'  {clock(h["r"] - r0)}  hurt: {h["lost"]:.0f} by {h["by"] or "?"}, {h["hp"]:.0f} left')

    if of['killers']:
        print('\nHunter killers')
        ids = sorted({k['id'] for l in of['killers'] for k in l['all']})
        for n, i in enumerate(ids, 1):
            ks = [(l['r'], k) for l in of['killers'] for k in l['all'] if k['id'] == i]
            plans = Counter(k['plan'] for _, k in ks)
            sight = [r for r, k in ks if k['sees']]
            print(f'  {n}: ' + ', '.join(f'{p} {pct(c, len(ks))}' for p, c in plans.most_common()))
            print(f'     nearest {min(k["d"] for _, k in ks):.0f}; had him in sight {len(sight)} s' + (f', first at {clock(sight[0] - r0)}' if sight else '') + f'; health at worst {min(k["hp"] for _, k in ks):.0f}' + ('' if ks[-1][0] > of['killers'][-1]['r'] - 3 else f'; dead by {clock(ks[-1][0] - r0)}'))
        for l in of['hunt'][-1:]:
            print('  in all: ' + ', '.join(f'{k} {v}' for k, v in l.items() if k not in ('r', 't', 'e')))
        for l in of['scene']:
            print(f'  {clock(l["r"] - r0)}  {l["what"]}')
        # (recordings made since 26 Dec 2026 also say what each one sensed, decided and did, with where and how far from
        # him it was, and end with the file on each: src/killer_file.rs)
        for n, i in enumerate(sorted({l['id'] for l in of['hk']}), 1):
            print(f'  What hunter killer {n} sensed and did')
            for l in of['hk']:
                if l['id'] == i:
                    print(f'    {clock(l["r"] - r0)}  {l["what"]}: {l["say"] or "-"}  ({l["d"]:.0f} from him)')
        # (since 27 Dec 2026: what they did about doors that were shut fast, his own among them)
        fast = [l for l in of['hk'] if l['what'] == 'door' and l['say'].startswith('shut fast')]
        if fast:
            into = sum('means to' in l['say'] for l in fast)
            print(f'  Doors shut fast: tried {len(fast)}, left alone {len(fast) - into}, set about {into} ({sum("hunch" in l["say"] for l in fast)} on a hunch); '
                  f'broken down {sum(l["say"] == "breaks it down" for l in of["hk"])}, given up {sum(l["say"].startswith("gives up") for l in of["hk"])}')
        for l in of['hk_file']:
            print(f'  {l["name"]}: ' + ('alive at the end' if l['alive'] else 'dead') + ''.join(f'\n     {s}' for s in ([l['say']] if isinstance(l['say'], str) else l['say'])))
    if of['music']:
        print('\nMusic')
        for a, b in zip(of['music'], of['music'][1:] + [run[-1]]):
            print(f'  {clock(a["r"] - r0)} to {clock(b["r"] - r0)}  {a["now"] or "none"}')

    print('\nGuns')
    shots = sum(s['n'] for s in of['shot'])
    heard = Counter(n for s in of['sound'] for n in s['names'])
    hits = heard['bullet_hit_flesh'] + heard['bullet_hit_armour']
    print(f'  {shots} shots, {hits} hits ({pct(hits, shots)}), {sum(s["n"] for s in of["kill"])} kills, {heard["gun_empty"]} clicks on an empty gun')

    print('\nWhat he lived on')
    for what in ('food', 'water', 'owed'):
        v = [p[what] for p in of['pack']]
        if v:
            print(f'  {what}: {v[0]} at first, {(max if what == "owed" else min)(v)} at worst, {v[-1]} at last')
    if of['pack']:
        a, b = of['pack'][0], of['pack'][-1]
        print('  pack at last: ' + ', '.join(f'{k} {b[k]}' for k in ('revolver', 'rifle', 'bandages', 'rations', 'flask', 'twigs', 'stones', 'herbs', 'arrows', 'smoke')))
        print(f'  rooms searched {b.get("rooms_searched", 0)}, scanned {b["rooms_scanned"]}')
    jobs = Counter((j['what'], j['done']) for j in of['job_end'])
    if jobs:
        print('  jobs: ' + ', '.join(f'{w} {"done" if d else "broken off"} x{n}' for (w, d), n in jobs.most_common()))

    print('\nKeys and screens')
    keys = Counter(l['k'] for l in of['key'])
    print('  ' + (', '.join(f'{k} {n}' for k, n in keys.most_common(24)) or 'none written down'))
    # pressing E, H or F with nothing offered
    prompt, vain = '', Counter()
    for l in run:
        if l['e'] == 'prompt':
            prompt = l['text']
        elif l['e'] == 'key' and l['k'] in 'EHF' and f'[{l["k"]}]' not in prompt:
            vain[l['k']] += 1
    if vain:
        print('  pressed with nothing offered: ' + ', '.join(f'{k} {n}' for k, n in vain.most_common()))
    up = {}
    held = defaultdict(list)
    for l in of['screen']:
        if l['on']:
            up[l['what']] = l['r']
        elif l['what'] in up:
            held[l['what']].append(l['r'] - up.pop(l['what']))
    for w, v in held.items():
        print(f'  {w}: opened {len(v)} times, {sum(v) / len(v):.0f} s each')

    print('\nWhat the game said most')
    for t, n in Counter(l['text'] for l in of['note']).most_common(12):
        print(f'  {n:3d}  {t}')
    tips = of['tip']
    if tips:
        print('\nTips')
        for (i, w), n in Counter((f"{t['id']} {t['step'] + 1}", t['what']) for t in tips).items():
            print(f'  {i}: {w} x{n}')

    print('\nHow the game ran')
    fps = sorted(p['fps'] for p in pos)
    bad = [p for p in pos if p['worst_ms'] > 50]
    print(f'  {fps[len(fps) // 2]:.0f} frames a second in the middle, {fps[len(fps) // 20]:.0f} in the worst twentieth; the island takes {sum(p["sim_ms"] for p in pos) / len(pos):.1f} ms a frame, {max(p["sim_ms"] for p in pos):.1f} at most')
    print(f'  Frames over 50 ms: in {len(bad)} of {len(pos)} half seconds' + ('; worst ' + ', '.join(f'{p["worst_ms"]:.0f} ms at {clock(p["r"] - r0)}' for p in sorted(bad, key=lambda p: -p['worst_ms'])[:5]) if bad else ''))

    for m in of['mark']:
        near = [l for l in run if abs(l['r'] - m['r']) < 10 and l['e'] not in ('pos', 'pack', 'mark', 'killers')]
        at = min(pos, key=lambda p: abs(p['r'] - m['r']))
        print(f'\nMARKED by the player at {clock(m["r"] - r0)}, {at["x"]:.0f},{at["y"]:.0f}, {at["how"]}, {at["hp"]:.0f} health, {at["hunters"]} hunters')
        for l in near:
            line(l, r0)
    if timeline:
        print('\nTimeline')
        for l in run:
            if l['e'] not in ('pos', 'pack', 'prompt', 'start', 'killers', 'hk', 'hk_file', 'hands'):
                line(l, r0)


def line(l, r0):
    rest = ', '.join(f'{k} {v}' for k, v in l.items() if k not in ('r', 't', 'e'))
    print(f'    {clock(l["r"] - r0)}  {l["e"]}  {rest}')


def draw(runs, out):
    from PIL import Image, ImageDraw
    game = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'target', 'release', 'isla_mesozoica')
    for k, run in enumerate(runs, 1):
        f, pos = run[0], [l for l in run if l['e'] == 'pos']
        if f['e'] != 'start' or not pos:
            continue
        w, h = f['island']
        size = (1600, round(1600 * h / w))
        im = Image.new('RGB', size, (40, 70, 80))
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, 'ground.png')
            if os.path.exists(game) and subprocess.run([game, '--terrain-png', str(f['seed']), p], capture_output=True).returncode == 0:
                # (--terrain-png writes the picture upside down; for a run played before 25 Dec 2026, when islands
                # got more lakes, set ISLA_LAKES=off)
                im = Image.open(p).convert('RGB').transpose(Image.Transpose.FLIP_TOP_BOTTOM).resize(size)
        im = Image.blend(im, Image.new('RGB', size, (20, 25, 30)), 0.35)
        z = size[0] / w
        g = ImageDraw.Draw(im)
        for site, x, y, r in f['sites']:
            g.rectangle([(x - r) * z, (y - r) * z, (x + r) * z, (y + r) * z], outline=(200, 200, 190))
        for a, b in zip(pos, pos[1:]):
            if b['r'] - a['r'] < 2 or math.dist((a['x'], a['y']), (b['x'], b['y'])) < 400:
                g.line([a['x'] * z, a['y'] * z, b['x'] * z, b['y'] * z], fill=(240, 70, 60) if b['hunters'] else (255, 220, 120), width=3)
        def spot(p, col, r=6):
            g.ellipse([p[0] * z - r, p[1] * z - r, p[0] * z + r, p[1] * z + r], fill=col, outline=(0, 0, 0))
        spot(f['at'], (255, 255, 255))
        for q in [f['shard']] + [l['next'] for l in run if l['e'] == 'shard' and l.get('next')]:
            spot(q, (90, 230, 240))
        for q in (f['dock'], f['hilltop']):
            if q:
                spot(q, (110, 220, 110))
        for l in run:
            if l['e'] in ('hurt', 'mark'):
                p = min(pos, key=lambda p: abs(p['r'] - l['r']))
                spot((p['x'], p['y']), (255, 0, 0) if l['e'] == 'hurt' else (255, 0, 255), 4 if l['e'] == 'hurt' else 7)
        name = out if len(runs) == 1 else f'{os.path.splitext(out)[0]}-{k}.png'
        im.save(name)
        print(f'\nMap of mission {k}: {name} (white landing, cyan shards, green ways out, yellow path, red path hunted, red spots hurt, purple marks)')


if __name__ == '__main__':
    args = sys.argv[1:]
    out = None
    if '--map' in args:
        i = args.index('--map')
        out = args[i + 1]
        del args[i:i + 2]
    timeline = '--timeline' in args
    files = [a for a in args if not a.startswith('--')]
    if not files:
        sys.exit(__doc__)
    runs = missions(files)
    print(f'{len(runs)} mission(s) in the recording')
    for k, run in enumerate(runs, 1):
        report(run, k, timeline)
    if out:
        draw(runs, out)
