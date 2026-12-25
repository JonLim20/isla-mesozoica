#!/usr/bin/env python3
"""Plays many missions of The Spy's Tale with the hunter killers in them, without a window, and sums them up.

    python3 tools/hunt_sims.py runs  --seeds 1-24 --styles careful,ordinary,fighter [--hunters off,1,2] [--linger 300] [--jobs 4] [--out runs.jsonl]
    python3 tools/hunt_sims.py paths recording.json --tries 3 [--styles oblivious,ordinary]   (a player's own steps: see src/track.rs)
    python3 tools/hunt_sims.py sum runs.jsonl [more.jsonl]

`runs` has a stand-in play whole missions (src/killer_test.rs says how he plays); --hunters says how many
are after him.
`paths` walks a recorded mission again with hunters after him: the one who left it knew nothing of them, so it says how soon they
find an ordinary player who takes no care. Each run is a process of its own and takes a minute or two.
"""
import argparse, json, os, statistics as st, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor, as_completed

GAME = os.environ.get('ISLA_GAME') or os.path.join(os.path.dirname(__file__), '..', 'target', 'release', 'isla_mesozoica')


def play(job):
    what, seed, env, tag = job
    r = subprocess.run([GAME, '--spy-test', what], env={**os.environ, 'ISLA_SEED': str(seed), **env}, capture_output=True, text=True)
    for l in r.stdout.splitlines():
        if l.startswith('JSON '):
            return {**json.loads(l[5:]), **tag}
    return {'seed': seed, 'broken': (r.stdout[-300:] + r.stderr[-300:]), **tag}


def play_all(jobs, n, out):
    rows = []
    with ThreadPoolExecutor(n) as pool:
        for done in as_completed([pool.submit(play, j) for j in jobs]):
            row = done.result()
            rows.append(row)
            if out:
                with open(out, 'a') as f:
                    f.write(json.dumps(row) + '\n')
    return rows


def recorded(path):
    """(seed, steps, times of shards) of each mission in a recording."""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    from read_track import missions
    for run in missions([path]):
        yield run[0], [(e['t'], e['x'], e['y']) for e in run if e['e'] == 'pos'], [e['t'] for e in run if e['e'] == 'shard']


def lakes_of(start):
    """Whether it was recorded on an island as they are now, or as they were before 25 Dec 2026 (the settlements tell)."""
    for l in ('on', 'off'):
        r = subprocess.run([GAME, '--spy-test', 'hunt-sites'], env={**os.environ, 'ISLA_SEED': str(start['seed']), 'ISLA_LAKES': l}, capture_output=True, text=True)
        if any(q.startswith('SITE') and all(abs(float(v) - w) < 2 for v, w in zip(q.split()[1:], start['sites'][0][1:3])) for q in r.stdout.splitlines()):
            return l
    raise SystemExit(f"island {start['seed']} has changed since this was recorded")


def mid(v):
    return st.median(v) if v else float('nan')


def total(rows):
    groups = {}
    for r in rows:
        if 'broken' in r:
            print('BROKEN', r['seed'], r['broken'])
            continue
        groups.setdefault((r['style'], r['killers']), []).append(r)
    for (style, on), g in sorted(groups.items()):
        n = len(g)
        out = sum(r['end'] == 'Some(Extracted)' for r in g)
        dead = [r for r in g if r['end'] == 'Some(Dead)']
        by_them = [r for r in dead if any(w in r['fate'].lower() for w in ('hunter killer', 'shock trap'))]
        met = [r for r in g if r['met']]
        print(f"\n{style}, {on or 'no'} hunter{'' if on == 1 else 's'}: {n} missions, {out} got away ({100 * out / n:.0f}%), {len(dead)} died ({len(by_them)} of the hunters), {n - out - len(dead)} neither ({[r['left'] for r in g if r['end'] == 'None'][:6]})")
        print(f"  shards {mid([r['shards'] for r in g]):.0f} (middle), minutes {mid([r['min'] for r in g]):.0f}, shots {mid([r['shots'] for r in g]):.0f}, rounds left {mid([r['ammo'] for r in g]):.0f}")
        if on:
            print(f"  never met: {n - len(met)}; first met after {mid([r['first'] for r in met]):.1f} min (from {min([r['first'] for r in met], default=0):.1f}); met {mid([r['met'] for r in met]):.0f} times; in sight {mid([r['watched'] for r in met]):.0f} s; shook off {mid([r['lost'] for r in met]):.0f} times")
            p = sum(r['pulses'] for r in g)
            print(f"  pulses {p}, {100 * sum(r['hits'] for r in g) / max(p, 1):.0f}% hit; bites {sum(r['bites'] for r in g)}; grenades {sum(r['grenades'] for r in g)}, flares {sum(r['flares'] for r in g)}, traps {sum(r['traps'] for r in g)} ({sum(r['zapped'] for r in g)} stepped on), cams {sum(r['cams'] for r in g)}, yells {sum(r['yells'] for r in g)}, doors {sum(r['doors'] for r in g)}")
            print(f"  broke off {sum(r['broke'] for r in g)} times, killed {sum(r['prey'] for r in g)} animals; hunters that died: {sum(len(r['died']) for r in g)} ({[d.split(': ')[1] for r in g for d in r['died']][:8]})")
            t = [sum(r['time'][k] for r in g) for k in range(8)]
            print('  their time: ' + ', '.join(f'{w} {100 * v / max(sum(t), 1):.0f}%' for w, v in zip(('search', 'trail', 'house', 'fight', 'break', 'feed', 'prey', 'sleep'), t)))
            clues = {}
            for r in g:
                for k, v in r['clues'].items():
                    clues[k] = clues.get(k, 0) + v
            print('  clues: ' + ', '.join(f'{k} {v}' for k, v in sorted(clues.items(), key=lambda q: -q[1])))
        fates = {}
        for r in dead:
            fates[r['fate']] = fates.get(r['fate'], 0) + 1
        print('  died of:', fates)


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument('what', choices=['runs', 'paths', 'sum'])
    a.add_argument('files', nargs='*')
    a.add_argument('--seeds', default='1-8')
    a.add_argument('--styles', default=None)
    a.add_argument('--hunters', default='2', help='off, 1 or 2; several with commas')
    a.add_argument('--linger', default='300')
    a.add_argument('--spared', action='store_true', help='other animals leave him alone: the hunters by themselves')
    a.add_argument('--tries', type=int, default=3)
    a.add_argument('--jobs', type=int, default=os.cpu_count())
    a.add_argument('--out')
    a = a.parse_args()
    if a.what == 'sum':
        return total([json.loads(l) for f in a.files for l in open(f)])
    many = [{'ISLA_KILLERS': v} for v in a.hunters.split(',')]
    if a.spared:
        many = [{**m, 'ISLA_SPARED': 'on'} for m in many]
    if a.what == 'runs':
        lo, hi = (a.seeds.split('-') + [a.seeds])[:2]
        jobs = [('hunt-sim', s, {'ISLA_PLAYER': p, 'ISLA_LINGER': a.linger, **m}, {}) for m in many for s in range(int(lo), int(hi) + 1) for p in (a.styles or 'careful,ordinary,fighter').split(',')]
        return total(play_all(jobs, a.jobs, a.out))
    with tempfile.TemporaryDirectory() as d:
        jobs = []
        for n, (start, steps, shards) in enumerate(q for f in a.files for q in recorded(f)):
            path = os.path.join(d, f'{n}.txt')
            open(path, 'w').write('\n'.join('%s %s %s' % p for p in steps))
            for k in range(a.tries):
                for p in (a.styles or 'oblivious').split(','):
                    for m in many:
                        jobs.append(('hunt-replay', start['seed'], {'ISLA_PATH': path, 'ISLA_SHARDS': ','.join(map(str, shards)), 'ISLA_TRY': str(k), 'ISLA_PLAYER': p, 'ISLA_LAKES': lakes_of(start), **m}, {'mission': n + 1}))
        total(play_all(jobs, a.jobs, a.out))


if __name__ == '__main__':
    main()
