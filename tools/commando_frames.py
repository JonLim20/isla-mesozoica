# Builds every picture of the commandos out of Dr. Lim's sheet of them (31 Dec 2026), laid out as the spy's are, so that `draw_man` in
# src/spy_ui.rs draws both the same way.
#   python3 tools/commando_frames.py [folder for pictures and a clip to look at]
# Reads assets/sprites/source/commando.png, and the revolver and the machete from assets/sprites/spy_ui.png. Writes in assets/sprites:
#   commando_walk.png   as spy_walk.png: 9 rows (walk, run, crouch, each facing down, right, up) of 16 frames of two steps, legs only, the legs
#                       standing still, and the body with the rifle that goes on them; cells 84 x 68
#   commando.png        3 columns (down, right, up) of stills: prone, reloading, swimming, climbing (three of one climb); then 15 ways to lie dead
#   commando_arms.png   8 columns (revolver, revolver kicking, six of the machete's swing) by 3 rows, 112 x 104 with his hip at (56, 64); then
#                       a row of him lying with the revolver: down, right, up, and the same kicking
#   commando_bed.png    him in his sleeping bag, from spy_bed.png
# The bow on the sheet isn't used: he has none (Jon). The arm that draws it holds the revolver and the machete.
import math
import sys
import numpy as np
from PIL import Image, ImageDraw

CW, CH, K, N = 84, 68, 4, 16
AW, AH = 112, 104
# The large drawings at the size of the small ones.
BIG = 0.292
D = 'assets/sprites/'


def solid(im, lo, gain=1.0):
    a = np.array(im.convert('RGBA')).astype(np.float32)
    a[a[..., 3] < lo] = 0
    a[..., 3] = np.where(a[..., 3] > 0, 255, 0)
    a[..., :3] = (a[..., :3] * gain).clip(0, 255)
    return a


# (the soft halo round the drawings goes; the small ones are darker than the large, and are brought up to them)
SHEET = Image.open(D + 'source/commando.png')
LARGE = solid(SHEET, 200, 1.12)
SMALL = solid(SHEET, 200, 1.32)
UI = np.array(Image.open(D + 'spy_ui.png').convert('RGBA')).astype(np.float32)


def crumbs(a, least):
    """Without the loose bits of fewer than `least` pixels."""
    m = a[..., 3] > 0
    seen = np.zeros(m.shape, bool)
    for sy, sx in zip(*np.nonzero(m)):
        if seen[sy, sx]:
            continue
        seen[sy, sx] = True
        todo, got = [(sy, sx)], []
        while todo:
            y, x = todo.pop()
            got.append((y, x))
            for v in (y - 1, y, y + 1):
                for u in (x - 1, x, x + 1):
                    if 0 <= v < m.shape[0] and 0 <= u < m.shape[1] and m[v, u] and not seen[v, u]:
                        seen[v, u] = True
                        todo.append((v, u))
        if len(got) < least:
            for y, x in got:
                a[y, x] = 0
    return a


class Cut:
    """A part of a sheet: what is in the box and inside one of the outlines (if any), and outside those dropped."""

    def __init__(self, sheet, box, keep=(), drop=(), least=0, scale=None):
        x0, y0, x1, y1 = box
        a = sheet[y0:y1, x0:x1].copy()
        for shapes, inside in ((keep, True), (drop, False)):
            if shapes:
                mask = Image.new('L', (x1 - x0, y1 - y0))
                d = ImageDraw.Draw(mask)
                for s in shapes:
                    d.polygon([(x - x0, y - y0) for x, y in s], fill=255)
                a[(np.array(mask) == 0) == inside] = 0
        if least:
            a = crumbs(a, least)
        self.a, self.x0, self.y0 = a, x0, y0
        self.scale = scale or (BIG if sheet is LARGE else 1.0)

    def dyed(self, r, g, b):
        self.a[..., :3] = (self.a[..., :3] * (r, g, b)).clip(0, 255)
        return self


def spread(a):
    """Its colours carried on beyond its edge, so that no light or dark line comes round it."""
    a = a.copy()
    for _ in range(3):
        m = a[..., 3:] > 0
        n, c = np.zeros_like(a[..., :1]), np.zeros_like(a[..., :3])
        for dy, dx in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            k = np.roll(m, (dy, dx), (0, 1))
            n += k
            c += np.roll(a[..., :3], (dy, dx), (0, 1)) * k
        new = ~m & (n > 0)
        a[..., :3] = np.where(new, c / np.maximum(n, 1), a[..., :3])
        a[..., 3:] = np.where(new, 1, a[..., 3:])
    return a


def put(cut, pivot, to, angle=0.0, sx=1.0, sy=1.0, dim=1.0, size=(CW, CH)):
    """`cut` with its point `pivot` (on its sheet) at `to` in a cell, turned by `angle` (clockwise) and stretched before that."""
    edge = 6
    a = np.pad(cut.a, ((edge, edge), (edge, edge), (0, 0)))
    rgb, alpha = Image.fromarray(spread(a)[..., :3].round().astype(np.uint8)), Image.fromarray(a[..., 3].astype(np.uint8))
    sx, sy = sx * cut.scale * K, sy * cut.scale * K
    px, py, tx, ty = pivot[0] - cut.x0 + edge, pivot[1] - cut.y0 + edge, to[0] * K, to[1] * K
    f = max(abs(sx), abs(sy))
    if f < 0.9:
        # (made small before it is turned, or its lines break up)
        w, h = round(rgb.width * f), round(rgb.height * f)
        px, py, sx, sy = px * w / rgb.width, py * h / rgb.height, sx * rgb.width / w, sy * rgb.height / h
        rgb, alpha = rgb.resize((w, h), Image.Resampling.BOX), alpha.resize((w, h), Image.Resampling.BOX)
    c, s = math.cos(angle), math.sin(angle)
    m = (c / sx, s / sx, px - (c * tx + s * ty) / sx, -s / sy, c / sy, py - (-s * tx + c * ty) / sy)
    rgb, alpha = (np.array(i.transform((size[0] * K, size[1] * K), Image.Transform.AFFINE, m, Image.Resampling.BICUBIC)).astype(np.float32) for i in (rgb, alpha))
    return Image.fromarray(np.dstack([rgb * dim * alpha[..., None] / 255, alpha]).round().astype(np.uint8))


def stack(layers, size=(CW, CH)):
    out = np.zeros((size[1] * K, size[0] * K, 4), np.float32)
    for im in layers:
        a = np.array(im).astype(np.float32)
        out = a + out * (1 - a[..., 3:] / 255)
    im = Image.fromarray(out.clip(0, 255).round().astype(np.uint8)).resize(size, Image.Resampling.BOX)
    a = np.array(im).astype(np.float32)
    a[..., :3] = np.where(a[..., 3:] > 0, a[..., :3] * 255 / np.maximum(a[..., 3:], 1), 0)
    return Image.fromarray(a.clip(0, 255).round().astype(np.uint8))


def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


# ---- walking: where his hip is in the cell for each gait, and on the sheet

HIP = {'down': [(41, 38), (41, 38), (41, 42)], 'side': [(32, 38), (33, 38.5), (32, 42)], 'up': [(41, 38), (41, 38), (41, 42)]}
BODY = {
    'down': [(Cut(SMALL, (58, 286, 92, 318)), (75, 317)),
             (Cut(SMALL, (347, 286, 380, 326), [rect(347, 286, 380, 316), rect(369, 316, 380, 326)]), (362.5, 317)),
             (Cut(SMALL, (631, 291, 668, 330), [rect(631, 291, 668, 319), rect(658, 319, 668, 330)]), (651, 319))],
    'side': [(Cut(LARGE, (80, 92, 232, 212), [rect(80, 92, 232, 190), rect(80, 190, 101, 212)]), (128, 190)),
             (Cut(LARGE, (370, 92, 512, 215), [rect(370, 92, 512, 190), rect(370, 190, 402, 204), rect(442, 190, 450, 198), rect(456, 190, 512, 215)]), (424, 190)),
             (Cut(LARGE, (655, 118, 820, 224), [rect(655, 118, 820, 199), rect(655, 199, 729, 212), rect(655, 212, 698, 221)]), (704, 212))],
    'up': [(Cut(SMALL, (154, 286, 182, 318)), (167, 317)),
           (Cut(SMALL, (440, 286, 470, 317)), (454.5, 317)),
           (Cut(SMALL, (726, 291, 758, 321), [rect(726, 291, 758, 316), rect(726, 316, 746, 321)]), (739, 320))],
}
LEG_DOWN = (Cut(SMALL, (363, 315, 371, 343)), (366.7, 317))
LEG_UP = (Cut(SMALL, (455, 315, 461, 343)), (458.0, 317))
# (hip, knee: the thigh with the holster is the near one)
THIGH_FAR = (Cut(LARGE, (134, 186, 175, 236), [[(136, 187), (158, 187), (170, 214), (169, 233), (152, 226), (138, 204)]]), (147, 192), (161, 224))
THIGH_NEAR = (Cut(LARGE, (98, 186, 138, 236), [[(104, 187), (136, 187), (133, 206), (119, 232), (103, 229), (99, 215)]]), (121, 193), (110, 227))
SHIN = (Cut(LARGE, (148, 214, 186, 275), [[(152, 224), (156, 216), (170, 216), (174, 250), (186, 262), (186, 275), (152, 275)]]), (161, 224), (161, 262))


def bone(piece, at, angle, dim, stretch=1.0):
    """A thigh or shin hung at `at`; at angle 0 it points straight down. Gives the picture and its other end."""
    cut, a, b = piece
    rest = math.atan2(b[0] - a[0], b[1] - a[1])
    l = math.hypot(b[0] - a[0], b[1] - a[1]) * BIG * stretch
    end = (at[0] - math.sin(angle) * l, at[1] + math.cos(angle) * l)
    return put(cut, a, at, angle + rest, stretch, stretch, dim), end


def head_on(way, kind, phase, still, whole=False):
    """Seen from the front or behind: the leg swinging through is foreshortened and lifted, the other is planted."""
    leg, top = LEG_DOWN if way == 'down' else LEG_UP
    # (sway and bob as `draw_man` has them)
    lift, sway, bob = [(0.36, 0.7, 1.0), (0.48, 1.0, 1.7), (0.30, 0.6, 0.8)][kind]
    length = [1.0, 1.0, 0.80][kind]
    hx, hy = HIP[way][kind]
    if still:
        lift = sway = bob = 0.0
    s = math.sin(phase)
    up = bob * (abs(s) - 0.4)
    legs = []
    for m, k in ((-1, s), (1, -s)):
        short = lift * max(0.0, k) ** 0.8 if k > 0 else 0.0
        x = hx + m * [4.2, 3.9, 5.0][kind] + sway * s * 0.4
        turn = m * [-0.07, -0.03, -0.10][kind]
        legs.append((k, put(leg, top, (x, hy - up - 0.5), turn, m, length * (1.0 - short), 1.0 if k <= 0 else 1.0 - 0.18 * k)))
    legs.sort(key=lambda l: -l[0])
    cut, hip = BODY[way][kind]
    body = put(cut, hip, (hx + sway * s, hy - up), math.radians(1.3) * s * (0 if still else 1))
    return stack([legs[0][1], legs[1][1]] + [body] * whole)


def sideways(kind, phase, still, whole=False):
    """Seen from the side: hip and knee."""
    swing, bend, base, crook, bob = [(29, 42, -4, 6, 1.2), (46, 78, -8, 14, 2.0), (22, 34, -40, 62, 0.8)][kind]
    hx, hy = HIP['side'][kind]
    if still:
        phase, swing, bend, bob = 0.6, [17, 17, 14][kind], 8, 0.0
    up = bob * (abs(math.cos(phase)) * -1 + 0.6)
    layers = []
    for far in (True, False):
        p = phase + (math.pi if far else 0.0)
        # (forwards is to the right: a turn against the clock)
        thigh = math.radians(base - swing * math.sin(p))
        # (the knee folds as the leg comes through)
        knee = math.radians(crook + bend * max(0.0, math.cos(p)) ** 1.3)
        dim = 0.74 if far else 1.0
        upper, at = bone(THIGH_FAR if far else THIGH_NEAR, (hx + (1.6 if far else -0.8), hy - up), thigh, dim)
        layers += [upper, bone(SHIN, at, thigh + knee, dim)[0]]
    cut, hip = BODY['side'][kind]
    body = put(cut, hip, (hx, hy - up), math.radians(1.0) * math.sin(2 * phase) * (0 if still else 1))
    return stack(layers + [body] * whole)


def frame(kind, way, f, whole=False):
    still, phase = f == N, f / N * math.tau
    return sideways(kind, phase, still, whole) if way == 'side' else head_on(way, kind, phase, still, whole)


WAYS = ('down', 'side', 'up')
walk = Image.new('RGBA', (CW * (N + 2), CH * 9))
for r in range(9):
    kind, way = r // 3, WAYS[r % 3]
    for f in range(N + 1):
        walk.paste(frame(kind, way, f), (f * CW, r * CH))
    cut, hip = BODY[way][kind]
    walk.paste(stack([put(cut, hip, HIP[way][kind])]), ((N + 1) * CW, r * CH))
walk.save(D + 'commando_walk.png', optimize=True)

# ---- the arm that draws the bow, with something else in its fist

SHOULDER, FIST = (727, 440), (775, 456)
ARM = Cut(LARGE, (720, 426, 782, 470), [[(722, 432), (733, 432), (745, 446), (768, 452), (781, 452), (781, 466), (768, 467), (738, 461), (722, 452)]])
GUN = Cut(UI, (336, 176, 464, 248), scale=0.115)
BLADE = Cut(UI, (412, 328, 510, 400), scale=0.24)
RIFLE = Cut(LARGE, (1026, 750, 1120, 806), drop=[[(1026, 750), (1068, 750), (1046, 769), (1034, 781), (1026, 781)]], least=40)
A = (AW, AH)


def arm(at, angle, long=1.0, thick=1.0, dim=1.0, size=A):
    """The arm from the shoulder `at` pointing along `angle` (0 right, clockwise). Gives the picture and where the fist is."""
    rest = math.atan2(FIST[1] - SHOULDER[1], FIST[0] - SHOULDER[0])
    l = math.hypot(FIST[0] - SHOULDER[0], FIST[1] - SHOULDER[1]) * BIG * long
    return put(ARM, SHOULDER, at, angle - rest, long, thick, dim, size), (at[0] + math.cos(angle) * l, at[1] + math.sin(angle) * l)


def gun(at, angle, size=A):
    # (on the sheet of tools it points left)
    return put(GUN, (438, 212), at, angle, -1.0, 1.0, 1.0, size)


def blade(at, angle):
    return put(BLADE, (424, 383), at, angle + math.radians(38), size=A)


def at(cut, hip, p):
    """Where a point of the sheet comes in a cell of commando_arms.png."""
    return 56 + (p[0] - hip[0]) * cut.scale, 64 + (p[1] - hip[1]) * cut.scale


# his bodies with nothing in hand: what the rifle covered is mended with the vest of the man with the bow
VEST = Cut(LARGE, (680, 446, 732, 488), [rect(684, 447, 730, 488)])
side = Cut(LARGE, (80, 385, 172, 505), [rect(80, 385, 172, 484), rect(80, 484, 107, 505)], [[(166, 440), (172, 440), (172, 505), (150, 505), (154, 480)]], 30)
near = Cut(LARGE, (80, 385, 172, 490), [[(92, 428), (112, 424), (121, 440), (120, 452), (134, 460), (144, 465), (148, 474), (140, 480), (122, 476), (100, 474)]])
SIDE_HIP = (128, 484)
front = Cut(SMALL, (58, 286, 84, 318), drop=[rect(58, 304, 66, 318)])
FRONT_HIP = (75, 317)
back = Cut(SMALL, (154, 286, 182, 318), drop=[rect(172, 286, 182, 299)])
back_armless = Cut(SMALL, (154, 286, 182, 318), drop=[rect(172, 286, 182, 318)])
BACK_HIP = (167, 317)


def side_body():
    return [put(side, SIDE_HIP, (56, 64), size=A), put(VEST, (707, 484), at(side, SIDE_HIP, (139, 484)), size=A, sx=0.78, sy=0.9), put(near, SIDE_HIP, (56, 64), size=A)]


def front_body():
    return [put(front, FRONT_HIP, (56, 64), size=A), put(VEST, (707, 484), at(front, FRONT_HIP, (74.5, 316)), size=A, sx=0.98, sy=0.98)]


def handed(way, what, u):
    """With the revolver (u: it kicks) or the machete (u: how far through the swing)."""
    r = math.radians
    if way == 'side':
        s = at(side, SIDE_HIP, (156, 436))
        if what == 'gun':
            a, f = arm(s, r(-3 - 13 * u))
            return stack([gun((f[0], f[1] - 0.5), r(-2 - 24 * u))] + side_body() + [a], A)
        turn = r(-72 + 125 * u)
        a, f = arm(s, turn)
        return stack(side_body() + [blade(f, turn + r(-30 + 40 * u)), a], A)
    if way == 'down':
        s = at(front, FRONT_HIP, (65.5, 301))
        if what == 'gun':
            a, f = arm(s, r(58 - 10 * u), 0.82 - 0.06 * u)
            return stack(front_body() + [gun(f, r(82 - 16 * u)), a], A)
        turn = r(172 - 118 * u)
        a, f = arm(s, turn, 0.9)
        return stack(front_body() + [blade(f, turn + r(28 - 56 * u)), a], A)
    s = at(back, BACK_HIP, (171.5, 301))
    if what == 'gun':
        # (he holds it out in front of him: it shows over his shoulder)
        return stack([gun((s[0] + 2.5, s[1] - 1.5 - 1.5 * u), r(-90 + 12 * u), A), put(back, BACK_HIP, (56, 64), size=A)], A)
    turn = r(-8 - 118 * u)
    a, f = arm(s, turn, 0.9)
    layers = [blade(f, turn + r(28 - 56 * u)), a, put(back_armless, BACK_HIP, (56, 64), size=A)]
    return stack(layers, A)


arms = Image.new('RGBA', (AW * 8, AH * 4))
for r, way in enumerate(WAYS):
    for k in range(8):
        arms.paste(handed(way, 'gun', k) if k < 2 else handed(way, 'blade', (k - 2) / 5), (k * AW, r * AH))

# ---- stills. Seen from above, flat on his face with his arms before him: one of the fallen, who crawls and swims so too


def middle(cut):
    y, x = np.nonzero(cut.a[..., 3])
    return cut.x0 + (x.min() + x.max() + 1) / 2, cut.y0 + (y.min() + y.max() + 1) / 2


def whole(cut, size=(CW, CH), **how):
    return put(cut, middle(cut), (size[0] / 2, size[1] / 2), size=size, **how)


def small(x0, y0, x1, y1, **how):
    return Cut(SMALL, (x0, y0, x1, y1), least=6, **how)


FLAT = (326, 811, 364, 853)
flat = small(*FLAT)
wet = small(*FLAT).dyed(0.72, 1.05, 1.28)
crawl_up = [whole(flat, sy=-1.0), put(RIFLE, (1062, 783), (45, 16), math.radians(-52))]
prone_side = Cut(LARGE, (884, 160, 1130, 262), least=30)
swim = Cut(LARGE, (30, 688, 256, 790), least=60)
reload_side = Cut(LARGE, (80, 385, 222, 575), least=60)
climb = [small(441, 578, 470, 637), small(352, 578, 380, 637)]
STILLS = [
    [[whole(small(895, 296, 937, 336))], [whole(prone_side)], crawl_up],
    [[whole(small(58, 580, 92, 637))], [put(reload_side, (128, 482), (32, 38))], [whole(small(155, 578, 182, 637))]],
    [[whole(wet)], [whole(swim)], [whole(wet, sy=-1.0)]],
    [[whole(climb[0])], [whole(climb[1])], [whole(climb[0], sx=-1.0)]],
]
FALLEN = [
    Cut(LARGE, (318, 684, 548, 806), least=40), Cut(LARGE, (612, 684, 830, 808), least=40), Cut(LARGE, (896, 680, 1122, 810), least=40),
    flat, small(370, 811, 434, 855), small(436, 811, 480, 856), small(484, 811, 544, 853),
    small(604, 811, 658, 855), small(660, 811, 720, 855), small(724, 811, 776, 855), small(776, 811, 840, 855),
    small(893, 811, 940, 858), small(944, 811, 1002, 858), small(1008, 811, 1060, 858), small(1062, 811, 1130, 855),
]
cells = [stack(c) for row in STILLS for c in row] + [stack([whole(c)]) for c in FALLEN]
still = Image.new('RGBA', (CW * 3, CH * 9))
for k, c in enumerate(cells):
    still.paste(c, (k % 3 * CW, k // 3 * CH))
still.save(D + 'commando.png', optimize=True)

# lying with the revolver
lying = Cut(LARGE, (884, 160, 1130, 262), [[(884, 160), (1060, 160), (1063, 215), (1040, 226), (1030, 262), (884, 262)]], least=30)
m = middle(prone_side)
for k in range(2):
    s = (56 + (1022 - m[0]) * BIG, 52 + (220 - m[1]) * BIG)
    a, f = arm(s, math.radians(2 - 6 * k), 1.12)
    beside = [put(lying, m, (56, 52), size=A), gun((f[0], f[1] - 0.5), math.radians(-14 * k)), a]
    for c, layers in enumerate([
        [gun((45.5, 68.5 - k), math.radians(90 - 10 * k)), whole(flat, A)], beside,
        [gun((66.5, 35.5 + k), math.radians(-90 + 10 * k)), whole(flat, A, sy=-1.0)]]):
        arms.paste(stack(layers, A), ((k * 3 + c) * AW, AH * 3))
arms.save(D + 'commando_arms.png', optimize=True)

# in his sleeping bag: the spy's, with another head
bed = Image.open(D + 'spy_bed.png').convert('RGBA')
ImageDraw.Draw(bed).rectangle((15, 8, 32, 23), fill=(152, 118, 80, 255))
head = Cut(LARGE, (686, 396, 726, 434), [[(689, 396), (720, 396), (720, 424), (714, 433), (700, 433), (689, 424)]], scale=0.5)
bed.alpha_composite(stack([put(head, (705, 397), (24, 9), size=bed.size)], bed.size).crop((0, 0, 48, 26)))
bed.save(D + 'commando_bed.png', optimize=True)

if len(sys.argv) > 1:
    out = sys.argv[1].rstrip('/')
    GRASS = (112, 140, 84, 255)
    for name, im in (('stills', still), ('arms', arms), ('walk', walk)):
        g = Image.new('RGBA', im.size, GRASS)
        g.alpha_composite(im)
        k = 1 if name == 'walk' else 2
        g.convert('RGB').resize((im.width * k, im.height * k), Image.Resampling.BICUBIC).save(f'{out}/commando-{name}.png')
    clip = []
    for f in range(N):
        g = Image.new('RGBA', (CW * 3, CH * 3), GRASS)
        for r in range(9):
            g.alpha_composite(frame(r // 3, WAYS[r % 3], f, True), (r % 3 * CW, r // 3 * CH))
        clip.append(g.convert('RGB').resize((CW * 9, CH * 9), Image.Resampling.LANCZOS))
    clip[0].save(out + '/commando-walking.gif', save_all=True, append_images=clip[1:], duration=55, loop=0)
    g = Image.new('RGB', (CW * 9, CH * 9 * 2))
    g.paste(clip[4], (0, 0))
    g.paste(clip[9], (0, CH * 9))
    g.save(out + '/commando-two-frames.png')
