# How the Poacher walks, runs, goes crouched, lies and crawls: a jointed figure (tools/poacher_rig.py) made of the parts of Dr. Lim's drawings
# that his machete pictures are made of (Jon, 31 Dec 2026: walking, crouching and prone looked weird, the machete is fine).
#   python3 tools/poacher_moves.py [folder for clips to look at]       (then run tools/poacher_frames.py, which takes his standing legs from here)
# Writes in assets/sprites:
#   poacher_walk.png   as spy_walk.png: 9 rows (walk, run, crouch, each facing down, right, up) of 16 frames of two steps, legs only, the legs
#                      standing still, and the body with the rifle that goes on them; cells 84 x 68, his hip at y 40 (crouched 46)
#   poacher_go.png     the same rows and frames (17: standing still) of the whole of him with the bow lowered in his hand, his arms swinging
#   poacher_prone.png  8 columns by 3 rows (down, right, up), 112 x 104: as spy_prone.png, and the eighth with the rifle
#   poacher_crawl.png  crawling: 16 frames to a row; rifle, revolver, bow, scanner, each facing down, right, up; 112 x 104
import sys
from multiprocessing import Pool
from poacher_rig import *

GROUND = -STANDS + ANKLE
HIPS = {'down': 41, 'side': 32, 'up': 41}
HIP_Y = 40.0
# walking, running, crouched: how low his hip goes, how far he leans, his step, how high his feet come, how long a foot is down, bob and sway
GAITS = [(0.4, R(4), 8.5, 3.6, 0.60, 1.0, 0.9), (1.2, R(15), 12.5, 9.0, 0.36, 1.9, 0.8), (6.0, R(27), 7.0, 3.2, 0.64, 0.6, 0.8)]
TAU = math.tau


def smooth(u):
    return u * u * (3 - 2 * u)


def bears(kind, way, f):
    """How the hip is carried in frame `f` (N: standing): sideways, up, and how far he tilts. `carries` in src/poacher_ui.rs must be the same."""
    if f == N:
        return 0.0, 0.0, 0.0
    ph = f / N * TAU
    bob, sway = GAITS[kind][5:]
    up = -bob * math.cos(2 * (ph - [0.05, 0.17, 0.05][kind] * TAU))
    if way == 'side':
        return 0.0, up, 0.015 * math.sin(2 * ph)
    c = math.cos(ph - 0.3 * TAU) * (-1 if way == 'down' else 1)
    return sway * c, up, 0.022 * c


def foot(kind, p):
    """The ankle of a leg `p` (0 to 1) after it came down: forward, above the ground, the toe up."""
    low, _, step, lift, down, _, _ = GAITS[kind]
    p %= 1.0
    if p < down:
        u = p / down
        heel = max(0.0, (u - 0.62) / 0.38)
        toe = max(0.0, 1 - u / 0.15)
        return step * (1 - 2 * u), heel ** 2 * 2.6, R(16) * toe - R(48) * heel ** 1.5
    u = (p - down) / (1 - down)
    e = smooth(u) * 0.55 + u * 0.45
    up = math.sin(math.pi * u ** 0.75) * lift + 2.6 * max(0.0, 1 - u * 2.2) ** 2
    return -step + 2 * step * e, up, R(-48) * (1 - u) ** 1.3 + R(16) * u ** 3


def feet(kind, f, up):
    wide = [2.9, 2.4, 4.2][kind]
    base = GROUND + GAITS[kind][0] - up
    if f == N:
        d = 5.5 if kind == 2 else 2.4
        return [(d, base, 0.0, wide + 0.9), (-d, base + (1.6 if kind == 2 else 0), R(-30) if kind == 2 else 0.0, wide + 0.9)]
    out = []
    for m in (0.0, 0.5):
        x, y, pitch = foot(kind, f / N + m)
        out.append((x + [0, -1.5, 0.5][kind], base + y, pitch, wide))
    return out


def hip_at(kind, way):
    return HIPS[way], HIP_Y + GAITS[kind][0] * (1 if kind == 2 else 0)


def walks(kind, way, f, how):
    """One frame of him on his feet. how: 'legs', or 'bow' for the whole of him with the bow lowered."""
    sway, up, tilt = bears(kind, way, f)
    x, y = hip_at(kind, way)
    at = (x + sway, y - up)
    ft = feet(kind, f, up)
    if how == 'legs':
        return figure(WAY_YAW[way], at, (CW, CH), feet=ft, trunk=False)[0]
    lean = GAITS[kind][1]
    ph = f / N * TAU
    move = 0.0 if f == N else math.cos(ph - 0.03 * TAU)
    swing, bent = [(R(30), R(24)), (R(46), R(88)), (R(14), R(50))][kind]
    # (the arm goes against the leg of its side; at the front of its swing the elbow closes)
    hands = []
    for m, k in ((1, -move), (-1, move * 0.55)):
        a = lean * 0.4 + swing * k + (R(-6) if kind == 1 else R(4))
        b = a + bent * (1.0 if m > 0 else 0.62) + R(16) * max(0.0, k)
        s = shoulder(Eye(WAY_YAW[way], at), m, lean, 0.10 * move)
        e = add(s, (math.sin(a) * UPPER_L, m * 1.8, -math.cos(a) * UPPER_L))
        hands.append(add(e, (math.sin(b) * FORE_L, -m * (0.6 + 3.0 * (kind == 1)), -math.cos(b) * FORE_L)))
    points = {'side': R(28) + move * R(7), 'down': R(62) + move * R(5), 'up': R(-58) - move * R(5)}[way]
    # (he carries it in his left hand; from behind and in front it is seen narrower)
    held = lambda marks, size: [('left', edged(over(bow(marks['left'], points, 0.0, False, 0.86, size)), 0.4))]
    poles = [(-9.0, m * 5.0, -8.0) for m in (1, -1)]
    return figure(WAY_YAW[way], at, (CW, CH), lean, 0.10 * move, tilt, hands[0], hands[1], ft, held, poles=poles, bare=True)[0]


def rifle_body(kind, way, at, size, up=False):
    lean = [R(5), R(13), R(20)][kind] if not up else R(5)
    low = kind == 1 and not up
    if up:
        # (reloading: the muzzle up, his left hand at the magazine)
        right, left, lie = (7, 5, 7), (12, 0, 9), {'side': R(-42), 'down': R(-52), 'up': R(-120)}[way]
    else:
        right = (6.5, 3.5, 7.5) if low else (8.0, 3.5, 12.5)
        left = None
        lie = {'side': R(27) if low else R(4), 'down': R(52), 'up': R(-60)}[way]
        if way != 'side':
            right = (5, 4.5, 6.5) if way == 'down' else (8, 6.0, 11.0)
    eye = Eye(WAY_YAW[way], at)
    if left is None:
        # (his left hand under the barrel, wherever that is)
        g = eye.see(right)
        reach = {'side': 12.5, 'down': 11.0, 'up': 9.0}[way]
        f = (g[0] + math.cos(lie) * reach - math.sin(lie) * -1.2, g[1] + math.sin(lie) * reach + 1.2)
        left = back_to(eye, f, 9.0)
    held = lambda marks, size: [('right', edged(rifle(marks['right'], lie, size), 0.4))]
    if way == 'up':
        held = lambda marks, size: [('right', edged(rifle(marks['right'], lie, size), 0.4))]
    return figure(WAY_YAW[way], at, size, lean, right=right, left=left, legs=False, held=held, poles=[(-5, 5, -10), (0, -7, -9)])[0]


def back_to(eye, spot, forward):
    """The point `forward` of him that is seen at `spot`."""
    x, y = spot[0] - eye.at[0], spot[1] - eye.at[1]
    if abs(eye.c) > 0.7:
        return x * eye.c, -3.0, -y + DEEP * -3.0 * eye.c
    return forward, -x * eye.s, DEEP * forward * eye.s - y



# ---- lying on his belly and crawling, seen from above: along the way he faces, and to his right, from his hip

P = (112, 104)
TRUNK_DROP = [[(680, 140), (748, 140), (748, 176), (736, 187), (694, 187), (684, 176)]]
TRUNK = Cut(SHEET, (640, 140, 800, 335), BACK_KEEP, TRUNK_DROP, least=60)
TRUNK_BARE = Cut(SHEET, (640, 140, 800, 335), BACK_KEEP, TRUNK_DROP + [[(764, 145), (742, 160), (742, 205), (728, 222), (716, 240), (700, 262), (686, 284), (664, 300), (682, 306), (700, 296), (716, 272), (738, 236), (752, 205), (764, 160)]], least=60)
NAPE = Cut(SHEET, (686, 145, 742, 194), [[(690, 148), (738, 148), (738, 178), (726, 192), (700, 192), (692, 178)]], least=20)


def lies(way, what, u=0, f=None):
    """what: rifle, gun, bow, both, radio; u: the gun kicks, or the bow is drawn; f: a frame of crawling."""
    d = WAY_YAW[way]
    c, n = math.cos(d), math.sin(d)
    # (from above he is seen a little shorter, whichever way he lies)
    long, wide = (1.0, 0.72) if way == 'side' else (0.84, 1.0)
    crawls = f is not None
    ph = (f or 0) / N * TAU
    roll = 0.07 * math.sin(ph) if crawls else 0.0
    at = lambda x, y: (P[0] / 2 + (x - 3) * long * c - y * wide * n, P[1] / 2 + (x - 3) * long * n + y * wide * c)
    if crawls:
        reach = [0.5 + 0.5 * math.cos(ph), 0.5 - 0.5 * math.cos(ph)]
        # (the knee of the other side comes up with the arm)
        drawn = [smooth(0.5 - 0.5 * math.cos(ph + 0.35)), smooth(0.5 + 0.5 * math.cos(ph + 0.35))]
    else:
        reach, drawn = [0.6, 0.6], [0.0, 0.16]
    legs = []
    for m, k in ((-1, drawn[1]), (1, drawn[0])):
        hip = at(0, m * 3.2)
        foot_at = at(-20.6 + 9.6 * k, m * (5.6 + 3.4 * k))
        knee, foot_at = elbow_of(hip, foot_at, at(-4, m * 22), THIGH_L * long, SHIN_L * long)
        toe = math.atan2(foot_at[1] - knee[1], foot_at[0] - knee[0])
        dim = 0.84 if way == 'side' and m < 0 else 1.0
        # (the sole up, the toe trailing)
        boot = stretched(BOOT[0], (152, 359), (177, 374), foot_at, ray(foot_at, toe + 0.25 * m * (1 if way == 'side' else -1), 5.2), 0.8, 0.85, 0.92 * dim, P)
        legs.append(edged(over([boot, bone(SHIN, knee, ray(foot_at, toe, 0.8), 1.0, dim, P), bone(THIGH, hip, knee, 1.0, dim, P)])))
    # his trunk, turning a little from side to side as he pulls
    neck = at(18.5, 10 * roll)
    long_of = math.hypot(neck[0] - at(0, 0)[0], neck[1] - at(0, 0)[1])
    k = long_of / ((296 - 187) * BIG) * 0.95
    parts = [(TRUNK_BARE, 1.0)] if what == 'bow' else [(TRUNK, 1.0)]
    trunk = []
    if what == 'bow':
        # (what the bow on his back hid is mended with the other half)
        trunk = [stretched(BACK_HALF, BACK_HIP, (719, 187), at(x, 0), at(x + 18.5, 0), k, 0.96 * m, 1.0, P) for x in (-4, 0) for m in (-1.0, 1.0)]
    trunk += [stretched(part, BACK_HIP, (717, 187), at(0, 0), neck, k, 0.96, 1.0, P) for part, _ in parts]
    # his hands: (along, to his right)
    kick = u if what in ('gun', 'both') else 0
    if crawls:
        right, left = (21.5 + 10.5 * reach[0], 7.5 - 3.0 * reach[0]), (21.5 + 10.5 * reach[1], -7.5 + 3.0 * reach[1])
    elif what == 'rifle':
        right, left = (26.5, 3.5), (33.5, 0.5)
    elif what == 'gun':
        right, left = (32 - kick, 0.7), (31.4 - kick, -1.0)
    elif what == 'bow':
        left = (33, -1.0)
        right = (22, 3.0) if u else (27, 6)
    elif what == 'both':
        right, left = (32 - kick, 3.0), (29, -8.5)
    else:
        right, left = (27, 7.5), (31, -5.0)
    s = {1: at(15.5, 6.6), -1: at(15.5, -6.6)}
    hands, arms = {}, {}
    for m, h in ((1, right), (-1, left)):
        dim = 0.84 if way == 'side' and m < 0 else 1.0
        arms[m], hands[m] = arm_of(s[m], at(*h), at(24, m * 26), dim, P)
    lie = d + (-0.20 if way == 'side' else -0.16) * kick
    things = {1: [], -1: []}
    if what == 'rifle':
        g = hands[1]
        things[1] = [edged(rifle(g, d - (0.75 + 0.10 * math.sin(ph) if crawls else 0), P), 0.3)]
    if what in ('gun', 'both'):
        things[1] = [edged(gun(hands[1], lie, P), 0.3)]
    if what == 'bow':
        turn = d + (0 if u else 0.35 if not crawls else 0.25)
        pull = math.hypot(hands[-1][0] - hands[1][0], hands[-1][1] - hands[1][1]) if u else 0
        things[-1] = [edged(over(bow(hands[-1], turn, pull, bool(u), 0.88, P)), 0.3)]
    if what in ('both', 'radio'):
        things[-1] = [edged(put(RADIO, (372, 420), off(hands[-1], (0, 1)), 0, size=P), 0.3)]
    if way == 'side':
        head = [put(HEAD, (505, 235), off(at(18.5, 0), (0, -0.5 + 0.5 * math.sin(2 * ph) * crawls)), R(8), size=P)]
    elif way == 'down':
        head = [put(HEAD, (520, 190), at(21.5, 8 * roll), 0, size=P)]
    else:
        head = [put(NAPE, (715, 186), at(18.0, 8 * roll), 0, size=P)]
    first, then = things[-1] + [arms[-1]], things[1] + [arms[1]]
    if way == 'side':
        return legs[:1] + first + legs[1:] + trunk + then + head
    return legs + first + then + trunk + head


CRAWLS = ('rifle', 'gun', 'bow', 'radio')


def job(what):
    kind, size = what[0], (CW, CH)
    if kind == 'legs':
        layers = walks(what[1], what[2], what[3], 'legs')
    elif kind == 'go':
        layers = walks(what[1], what[2], what[3], 'bow')
    elif kind == 'rifle':
        layers = rifle_body(what[1], what[2], hip_at(what[1], what[2]), size)
    else:
        layers, size = lies(*what[1:]), P
    return stack(layers, size)


if __name__ == '__main__':
    todo, where = [], []

    def ask(sheet, x, y, *what):
        todo.append(what)
        where.append((sheet, x, y))

    walk = Image.new('RGBA', (CW * (N + 2), CH * 9))
    go = Image.new('RGBA', (CW * (N + 1), CH * 9))
    prone = Image.new('RGBA', (P[0] * 8, P[1] * 3))
    crawl = Image.new('RGBA', (P[0] * N, P[1] * 12))
    for r in range(9):
        for f in range(N + 1):
            ask(walk, f * CW, r * CH, 'legs', r // 3, WAYS[r % 3], f)
            ask(go, f * CW, r * CH, 'go', r // 3, WAYS[r % 3], f)
        ask(walk, (N + 1) * CW, r * CH, 'rifle', r // 3, WAYS[r % 3])
    for r, way in enumerate(WAYS):
        for k, (what, u) in enumerate([('gun', 0), ('gun', 1), ('bow', 0), ('bow', 1), ('both', 0), ('both', 1), ('radio', 0), ('rifle', 0)]):
            ask(prone, k * P[0], r * P[1], 'lies', way, what, u)
        for k, what in enumerate(CRAWLS):
            for f in range(N):
                ask(crawl, f * P[0], (k * 3 + r) * P[1], 'lies', way, what, 0, f)
    with Pool() as pool:
        for (sheet, x, y), im in zip(where, pool.map(job, todo, 8)):
            sheet.paste(im, (x, y))
    for im, name in ((walk, 'walk'), (go, 'go'), (prone, 'prone'), (crawl, 'crawl')):
        im.save(D + f'poacher_{name}.png', optimize=True)
    if len(sys.argv) > 1:
        out, GRASS = sys.argv[1].rstrip('/'), (112, 140, 84, 255)
        for name, im in (('go', go), ('prone', prone), ('crawl', crawl)):
            g = Image.new('RGBA', im.size, GRASS)
            g.alpha_composite(im)
            g.convert('RGB').save(f'{out}/{name}.png')
