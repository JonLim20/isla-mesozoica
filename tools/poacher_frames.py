# Builds every picture of the Poacher out of Dr. Lim's sheet and painting of him (31 Dec 2026), with the same movements as the spy.
#   python3 tools/poacher_frames.py [folder for pictures and a clip to look at]
# Reads assets/sprites/source/poacher.png and poacher_concept.png, and the spy's own rifle, revolver and scanner from assets/sprites/spy_ui.png:
# the guns on the Poacher's sheet are other ones, and Jon wants them to be the spy's. Writes in assets/sprites:
#   poacher_walk.png   as spy_walk.png: 9 rows (walk, run, crouch, each facing down, right, up) of 16 frames of two steps, legs only, the legs
#                      standing still, and the body with the rifle that goes on them; cells 84 x 68, his hip at y 40
#   poacher_arms.png   his other bodies, 144 x 136 with his hip at (72, 84), 11 to a row and two rows to each way he faces: revolver, the same
#                      kicking, scanner, revolver with scanner, the same kicking, bow lowered, crouched shot, aim, full draw, strafing shot, then
#                      (second row) none; six of a stroke of the machete, and five of the heavy blow
#   poacher.png        3 columns (down, right, up) of stills: prone, reloading, swimming, climbing; then the ways he lies when he has fallen
#   poacher_prone.png  as spy_prone.png: 7 columns by 3 rows, 112 x 104
#   poacher_kata.png   his kata, whole figures, 144 x 136 with his hip at (72, 84): see KATA below
#   poacher_bed.png    asleep under his hides, 48 x 72; poacher_ui.png: his portrait, 170 x 170
#   poacher_whole.png  the whole painting of him, for the front screen, 440 high
import math
import sys
import numpy as np
from PIL import Image, ImageDraw

CW, CH, K, N = 84, 68, 4, 16
AW, AH = 144, 136
HX, HY = 72, 84
A = (AW, AH)
# The large drawings of the sheet, and the painting, at the size he has in the game.
BIG, SHOWN = 0.225, 0.073
D = 'assets/sprites/'


def solid(im, lo, gain=1.0):
    a = np.array(im.convert('RGBA')).astype(np.float32)
    a[a[..., 3] < lo] = 0
    a[..., 3] = np.where(a[..., 3] > 0, 255, 0)
    a[..., :3] = (a[..., :3] * gain).clip(0, 255)
    return a


# (the soft halo round the drawings goes)
SHEET = solid(Image.open(D + 'source/poacher.png'), 200, 1.22)
SMALL = solid(Image.open(D + 'source/poacher.png'), 200, 1.25)
ART = solid(Image.open(D + 'source/poacher_concept.png'), 200, 1.2)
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
        self.scale = scale or (BIG if sheet is SHEET else SHOWN if sheet is ART else 1.0)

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


R = math.radians
WAYS = ('down', 'side', 'up')

# ---- pieces

# the painting without arms, bow and blade: his own body, for whatever his arms do
TORSO = Cut(ART, (280, 85, 660, 640), [
    [(380, 85), (600, 85), (665, 150), (650, 250), (630, 262), (630, 318), (596, 322), (592, 445), (588, 470), (622, 482), (624, 540), (606, 548), (634, 590), (630, 628), (560, 612), (440, 572),
     (400, 552), (384, 530), (386, 470), (404, 440), (406, 390), (424, 330), (400, 316), (372, 300), (356, 280), (366, 252), (380, 232), (432, 212), (380, 195)],
    [(284, 180), (366, 180), (384, 240), (356, 280), (344, 296), (322, 262)]], least=400)
TORSO_HIP = (505, 556)
FLAP = Cut(SHEET, (396, 655, 445, 718), [[(402, 657), (440, 657), (438, 692), (420, 717), (403, 692)]])
HEAD = Cut(ART, (370, 85, 670, 262), [[(380, 85), (600, 85), (665, 150), (648, 262), (480, 262), (470, 215), (420, 215), (376, 190)]], least=400)
# from behind, arms off and the bow off his pack: what it covered is mended with the other half, mirrored
BACK_KEEP = [[(686, 145), (742, 145), (742, 184), (757, 184), (757, 206), (750, 250), (760, 262), (762, 280), (752, 304), (722, 332), (700, 312), (680, 306), (682, 262), (682, 236), (690, 226), (690, 196), (678, 192), (696, 186)]]
BACK = Cut(SHEET, (640, 140, 800, 335), BACK_KEEP, least=60)
BACK_BARE = Cut(SHEET, (640, 140, 800, 335), BACK_KEEP, [[(764, 145), (742, 160), (742, 205), (728, 222), (716, 240), (700, 262), (686, 284), (664, 300), (682, 306), (700, 296), (716, 272), (738, 236), (752, 205), (764, 160)]], least=60)
BACK_HALF = Cut(SHEET, (680, 186, 719, 300), [[(690, 200), (719, 188), (719, 256), (704, 256), (690, 268), (684, 262), (684, 236)]])
BACK_HIP = (719, 296)
# an arm from elbow to fist, held out: whatever he holds goes in it
ARM = Cut(SHEET, (688, 592, 788, 632), [[(697, 598), (712, 597), (728, 603), (750, 601), (765, 597), (776, 600), (784, 606), (783, 616), (778, 625), (766, 628), (752, 620), (738, 624), (715, 627), (697, 616), (692, 608)]])
ARM_A, ARM_B = (700, 608), (774, 612)
HANGS = Cut(ART, (585, 320, 690, 565), [[(596, 322), (632, 318), (640, 390), (668, 400), (690, 480), (686, 540), (662, 563), (632, 545), (634, 500), (596, 440), (586, 390)]], least=60)
HANGS_A = (612, 335)
UP_ARM = Cut(SHEET, (640, 160, 700, 236), [[(642, 162), (674, 162), (672, 205), (692, 196), (690, 226), (676, 236), (642, 236)]], least=20)
# what he holds. The guns and the scanner are the spy's own
RIFLE = Cut(UI, (336, 252, 496, 324), scale=0.235)
RIFLE_GRIP, RIFLE_FORE = (386, 300), (462, 281)
GUN = Cut(UI, (336, 176, 464, 248), scale=0.125)
RADIO = Cut(UI, (336, 328, 408, 436), scale=0.115)
BLADE = Cut(SHEET, (985, 680, 1132, 755), [[(988, 740), (1080, 694), (1096, 696), (1116, 682), (1132, 690), (1126, 712), (1100, 706), (1099, 718), (1090, 714), (1030, 748), (1000, 754), (988, 750)]], least=60, scale=0.225)
BLADE_GRIP, BLADE_TIP = (1104, 698), (992, 745)
STAVE = Cut(SHEET, (184, 506, 248, 722), [[(188, 508), (200, 508), (240, 575), (246, 612), (242, 642), (239, 660), (207, 694), (196, 720), (184, 720), (186, 694), (215, 664), (221, 642), (218, 615), (225, 600), (223, 575), (189, 535)]], least=30, scale=0.2)
STAVE_GRIP = (232, 622)
POINT = Cut(SHEET, (236, 610, 272, 628), [[(242, 612), (272, 612), (272, 628), (242, 622)]])


def limb(cut, a, b, frm, to, thick=1.0, dim=1.0, size=A):
    """A piece whose ends on its sheet are `a` and `b`, laid from `frm` to `to`."""
    want, has = math.hypot(to[0] - frm[0], to[1] - frm[1]), math.hypot(b[0] - a[0], b[1] - a[1]) * cut.scale
    turn = math.atan2(to[1] - frm[1], to[0] - frm[0])
    # (turned past the upright it would be upside down)
    flip = -1.0 if math.cos(turn) < -0.05 else 1.0
    rest = math.atan2((b[1] - a[1]) * flip, b[0] - a[0])
    return put(cut, a, frm, turn - rest, want / has, thick * flip, dim, size)


def arm(frm, to, dim=1.0, size=A):
    return limb(ARM, ARM_A, ARM_B, frm, to, 1.0, dim, size)


def ray(at, angle, far):
    return at[0] + math.cos(angle) * far, at[1] + math.sin(angle) * far


def rifle(at, angle, size=A, flip=1.0):
    return put(RIFLE, RIFLE_GRIP, at, angle, 1.0, flip, 1.0, size)


def gun(at, angle, size=A):
    # (it points left in the picture)
    return put(GUN, (447, 226), at, angle, -1.0, 1.0, 1.0, size)


def blade(at, angle, long=1.0, size=A):
    """The machete pointing along `angle`, the edge leading when it turns clockwise."""
    rest = math.atan2(BLADE_TIP[1] - BLADE_GRIP[1], -(BLADE_TIP[0] - BLADE_GRIP[0]))
    return put(BLADE, BLADE_GRIP, at, angle - rest, -long, 1.0, 1.0, size)


def line(points, col, wide, size=A):
    im = Image.new('RGBA', (size[0] * K, size[1] * K))
    ImageDraw.Draw(im).line([(x * K, y * K) for x, y in points], fill=col, width=round(wide * K), joint='curve')
    return im


def bow(at, angle, pull=0.0, arrow=True, tall=1.0, size=A):
    """The bow held at `at` and pointing along `angle`; the string drawn back by `pull`."""
    c, s = math.cos(angle), math.sin(angle)
    spot = lambda x, y: (at[0] + x * c - y * s, at[1] + x * s + y * c)
    ends = [spot((192 - 232) * 0.2, (528 - 622) * 0.2 * tall), spot((190 - 232) * 0.2, (700 - 622) * 0.2 * tall)]
    out = [line([ends[0], spot(-max(pull, 8.4), 0), ends[1]], (196, 186, 160, 255), 0.45, size), put(STAVE, STAVE_GRIP, at, angle, 1.0, tall, 1.0, size)]
    if arrow:
        out += [line([spot(-max(pull, 8.4), 0), spot(4, 0)], (104, 80, 58, 255), 1.0, size), put(POINT, (244, 617), spot(3, 0), angle - 0.2, 1.1, 1.1, 1.0, size)]
    return out


def torso(hip=(HX, HY), lean=0.0, sx=1.0, sy=1.0, size=A):
    return [put(FLAP, (420, 660), ray(hip, lean + R(-90), 1.5), lean * 0.5, sx, sy, 1.0, size), put(TORSO, TORSO_HIP, hip, lean, sx, sy, 1.0, size)]


def behind(hip=(HX, HY), bare=False, size=A):
    half = [put(BACK_BARE, BACK_HIP, hip, 0, -1.0, 1.0, 1.0, size)] + [put(BACK_HALF, (719, 296), hip, 0, m, 1.0, 1.0, size) for m in (-1.0, 1.0)] if bare else []
    return half + [put(BACK_BARE if bare else BACK, BACK_HIP, hip, size=size)]


def hangs(frm, angle, flip=1.0, dim=1.0, size=A):
    return put(HANGS, HANGS_A, frm, angle, flip, 1.0, dim, size)


# where his shoulders are, from his hip, seen from the front, the side and behind
LEFT, RIGHT = (7.2, -15.5), (-7.4, -15.5)


def off(hip, d):
    return hip[0] + d[0], hip[1] + d[1]


# ---- with the rifle: on the legs of poacher_walk.png

RF_FLAPS = [rect(335, 510, 560, 658), [(400, 655), (441, 655), (440, 690), (420, 716), (402, 692)], [(372, 655), (402, 655), (398, 674), (372, 684)], [(438, 655), (470, 655), (472, 684), (440, 672)]]
RF = Cut(SHEET, (335, 510, 560, 720), RF_FLAPS, [[(383, 573), (392, 573), (420, 584), (432, 576), (466, 590), (520, 604), (520, 622), (552, 633), (552, 645), (498, 636), (490, 616), (468, 611), (462, 612), (459, 648), (437, 648), (437, 612), (420, 600), (384, 602)]], least=30)
RF_HIP = (420, 668)
RF_HANDS = Cut(SHEET, (335, 510, 560, 720), [[(404, 600), (428, 602), (441, 612), (438, 621), (404, 624)], [(466, 612), (478, 612), (491, 620), (491, 646), (462, 640), (460, 616)]])


def with_rifle(way, hip, kick=0.0, size=(CW, CH)):
    place = lambda p: (hip[0] + (p[0] - RF_HIP[0]) * BIG, hip[1] + (p[1] - RF_HIP[1]) * BIG)
    if way == 'side':
        return torso(hip, 0, 0.9, 0.95, size) + [put(RF, RF_HIP, hip, size=size), arm(off(hip, (6.0, -14.5)), place((474, 622)), 0.75, size), rifle(place((424, 607)), R(16), size), put(RF_HANDS, RF_HIP, hip, size=size)]
    if way == 'down':
        # (across him, the muzzle down to his left)
        l, r = off(hip, LEFT), off(hip, RIGHT)
        g = off(hip, (-3.0, -7.5))
        f = ray(g, R(48), 13.5)
        return torso(hip, size=size) + [rifle(g, R(48), size), arm(off(l, (1.0, 2.0)), f, 0.92, size), arm(off(r, (-1.0, 2.5)), off(g, (1.0, 1.0)), 1.0, size)]
    return [hangs(off(hip, (-6.0, -16.0)), R(6), -1.0, 0.9, size), hangs(off(hip, (6.8, -16.0)), R(-6), 1.0, 0.9, size)] + behind(hip, size=size)


# ---- legs

LEG_DOWN = (Cut(SHEET, (436, 664, 492, 778), [[(438, 668), (470, 668), (474, 700), (482, 730), (492, 768), (488, 778), (464, 778), (456, 740), (446, 715), (436, 690)]]), (454, 670), (478, 770))
LEG_UP = (Cut(SHEET, (664, 294, 712, 384), [[(684, 296), (708, 300), (710, 320), (704, 345), (694, 384), (666, 384), (664, 350), (674, 345), (674, 330)]]), (696, 290), (682, 376))
THIGH = (Cut(SHEET, (734, 662, 776, 722), [[(738, 664), (764, 672), (770, 690), (774, 718), (746, 718), (744, 700), (736, 690)]]), (750, 668), (762, 708))
SHIN = (Cut(SHEET, (742, 704, 788, 762), [[(745, 706), (772, 706), (772, 736), (788, 748), (788, 760), (762, 760), (748, 750)]]), (760, 708), (760, 752))
HIPS = {'down': 41, 'side': 32, 'up': 41}
HIP_Y = 40.0


def bone(piece, at, angle, dim, long):
    """A thigh or shin hung at `at`; at angle 0 it points straight down."""
    cut, a, b = piece
    rest = math.atan2(b[0] - a[0], b[1] - a[1])
    stretch = long / (math.hypot(b[0] - a[0], b[1] - a[1]) * BIG)
    end = (at[0] - math.sin(angle) * long, at[1] + math.cos(angle) * long)
    return put(cut, a, at, angle + rest, 1.0, stretch, dim), end


def head_on(way, kind, phase, still, whole=False):
    """Seen from the front or behind: the leg swinging through is foreshortened and lifted, the other is planted."""
    leg, a, b = LEG_DOWN if way == 'down' else LEG_UP
    rest = math.atan2(b[0] - a[0], b[1] - a[1])
    # (sway and bob as `draw_man` has them)
    lift, sway, bob = [(0.36, 0.7, 1.0), (0.48, 1.0, 1.7), (0.30, 0.6, 0.8)][kind]
    length = [1.0, 1.0, 0.80][kind] * (1.0 if way == 'down' else 1.2)
    hx, hy = HIPS[way], HIP_Y + 1.0
    if still:
        lift = sway = bob = 0.0
    s = math.sin(phase)
    up = bob * (abs(s) - 0.4)
    legs = []
    for m, k in ((-1, s), (1, -s)):
        short = lift * max(0.0, k) ** 0.8 if k > 0 else 0.0
        x = hx + m * [4.4, 4.0, 5.4][kind] + sway * s * 0.4
        turn = m * [-0.07, -0.03, -0.12][kind]
        side = m if way == 'down' else -m
        legs.append((k, put(leg, a, (x, hy - up), turn + rest * side, side, length * (1.0 - short), 1.0 if k <= 0 else 1.0 - 0.18 * k)))
    legs.sort(key=lambda l: -l[0])
    layers = [legs[0][1], legs[1][1]]
    if whole:
        layers += with_rifle(way, (HIPS[way] + sway * s, HIP_Y - up))
    return stack(layers)


def sideways(kind, phase, still, whole=False):
    """Seen from the side: hip and knee."""
    swing, bend, base, crook, bob = [(29, 42, -4, 6, 1.2), (46, 78, -8, 14, 2.0), (22, 34, -46, 74, 0.8)][kind]
    if still:
        phase, swing, bend, bob = 0.6, [19, 19, 14][kind], 8, 0.0
    up = bob * (abs(math.cos(phase)) * -1 + 0.6)
    layers = []
    for far in (True, False):
        p = phase + (math.pi if far else 0.0)
        thigh = R(base - swing * math.sin(p))
        knee = R(crook + bend * max(0.0, math.cos(p)) ** 1.3)
        dim = 0.72 if far else 1.0
        upper, at = bone(THIGH, (HIPS['side'] + (1.6 if far else -1.0), HIP_Y + 0.5 - up), thigh, dim, 10.8)
        layers += [bone(SHIN, at, thigh + knee, dim, 10.6)[0], upper]
    if whole:
        layers += with_rifle('side', (HIPS['side'], HIP_Y - up))
    return stack(layers)


def frame(kind, way, f, whole=False):
    still, phase = f == N, f / N * math.tau
    return sideways(kind, phase, still, whole) if way == 'side' else head_on(way, kind, phase, still, whole)


walk = Image.new('RGBA', (CW * (N + 2), CH * 9))
for r in range(9):
    for f in range(N + 1):
        walk.paste(frame(r // 3, WAYS[r % 3], f), (f * CW, r * CH))
    walk.paste(stack(with_rifle(WAYS[r % 3], (HIPS[WAYS[r % 3]], HIP_Y))), ((N + 1) * CW, r * CH))
walk.save(D + 'poacher_walk.png', optimize=True)

# ---- his other bodies

GF = Cut(SHEET, (640, 510, 790, 720), [rect(640, 510, 790, 658), [(700, 655), (741, 655), (740, 692), (719, 718), (702, 692)], [(668, 660), (702, 655), (698, 690), (668, 690)], [(736, 655), (768, 655), (768, 680), (738, 676)]],
         [[(768, 580), (790, 580), (790, 613), (784, 612), (781, 603), (772, 598), (768, 590)], [(640, 655), (682, 655), (668, 690), (640, 690)]], least=30)
GF_HIP = (720, 668)
BF_KEEP = [rect(50, 510, 184, 658), [(108, 655), (147, 655), (146, 690), (127, 716), (110, 692)], [(80, 655), (112, 655), (102, 684), (80, 690)], [(144, 655), (178, 655), (180, 690), (146, 680)], rect(184, 590, 246, 644)]
BF = Cut(SHEET, (50, 510, 250, 720), BF_KEEP, [[(150, 510), (184, 510), (184, 560), (152, 568)], [(184, 590), (205, 590), (212, 600), (188, 596)], [(214, 590), (246, 590), (246, 611), (220, 611)]], least=30)
BF_HIP = (127, 668)
HIP = (HX, HY)
S_SHOULDER = off(HIP, (-3.5, -14.0))


def fig(cut, hip, turn=0.0):
    return put(cut, hip, HIP, turn, size=A)


def radio_up(frm, to, dim=1.0, flip=1.0):
    return [put(RADIO, (372, 420), off(to, (0.3, 1.5)), R(8) * flip, flip, 1.0, dim, A), arm(frm, to, dim)]


def revolver(way, kick, radio=False):
    if way == 'side':
        turn = R(-4 * kick)
        f = ray(HIP, math.atan2(607 - 668, 775 - 720) + turn, math.hypot(55, 61) * BIG)
        far = radio_up(off(HIP, (5, -14)), off(HIP, (14, -25)), 0.85) if radio else []
        return far + [fig(GF, GF_HIP, turn), gun((f[0] + 0.5, f[1] - 0.5), R(-3 - 22 * kick))]
    l, r = off(HIP, LEFT), off(HIP, RIGHT)
    if way == 'down':
        f = off(HIP, (-2.0, -3.5 - 1.5 * kick))
        other = radio_up(off(l, (1, 3)), off(l, (4.5, -5)), 0.95) if radio else [arm(off(l, (1, 2.5)), off(f, (1.5, 0.5)), 0.9)]
        return torso() + other + [gun(f, R(72 - 18 * kick)), arm(off(r, (-1, 2.5)), f)]
    f = off(HIP, (12, -23 - 1.5 * kick))
    other = radio_up(off(r, (0, 1)), off(HIP, (-13, -23)), 0.95, -1.0) if radio else [hangs(off(HIP, (-6, -16)), R(6), -1.0, 0.9)]
    return other + [gun(f, R(-88 + 14 * kick)), arm(off(l, (0, 0.5)), f, 0.95)] + behind()


def scanner(way):
    l, r = off(HIP, LEFT), off(HIP, RIGHT)
    if way == 'side':
        return torso(lean=R(3), sx=0.9) + radio_up(off(HIP, (-3, -13.5)), off(HIP, (11, -14)))
    if way == 'down':
        return [hangs(off(r, (-1, 0)), 0, -1.0)] + torso() + radio_up(off(l, (1, 3)), off(HIP, (6, -11)), 1.0)
    return [hangs(off(HIP, (-6, -16)), R(6), -1.0, 0.9)] + radio_up(off(l, (0, 0.5)), off(HIP, (13, -22)), 0.95) + behind()


def archer(way, k):
    """k: 0 lowered, 1 a crouched shot, 2 aim, 3 full draw, 4 on the move."""
    pull = [0, 15, 14, 18, 15][k]
    l, r = off(HIP, LEFT), off(HIP, RIGHT)
    if way == 'side':
        if k == 0:
            g = off(HIP, (13, -6))
            return [arm(off(HIP, (4, -14)), g, 0.8)] + torso(lean=R(4), sx=0.9) + bow(g, R(38), 0, True) + [arm(off(HIP, (-5, -13.5)), off(HIP, (6.5, -9.5)))]
        # (his own drawing, with the string and the arrow over it again: they are thin)
        turn = R([0, 6, 2, -2, 4][k])
        spot = lambda p: ray(HIP, math.atan2(p[1] - 668, p[0] - 127) + turn, math.hypot(p[0] - 127, p[1] - 668) * BIG)
        g = spot((232, 624))
        return bow(g, turn + R(11), 18 + pull * 0.35)[:2] + [fig(BF, BF_HIP, turn)] + [bow(g, turn + R(11), 22)[2], put(POINT, (244, 617), off(g, (2.5, -0.6)), turn, 1.1, 1.1, size=A)]
    if way == 'down':
        if k == 0:
            g = off(HIP, (8, -2))
            return torso() + [hangs(off(r, (-1, 0)), 0, -1.0)] + bow(g, R(60), 0, False) + [arm(off(l, (1, 2)), g)]
        g = off(HIP, (7.5, -4.5))
        way_to = R(66)
        back = ray(g, way_to + math.pi, pull * 0.72)
        return torso() + bow(g, way_to, pull * 0.72, True, 0.92) + [arm(off(l, (1, 1.5)), g, 0.95), arm(off(r, (-3.5, 1)), back)]
    g = off(HIP, (7, -31) if k else (13, -10))
    if k == 0:
        return bow(g, R(-50), 0, False) + [arm(off(l, (0, 1)), g, 0.95), hangs(off(HIP, (-6, -16)), R(6), -1.0, 0.9)] + behind(bare=True)
    return bow(g, R(-84), pull * 0.7, True) + [arm(off(l, (-1, -1)), g, 0.95), arm(off(HIP, (-9, -14)), off(HIP, (-14, -21)), 0.95)] + behind(bare=True)


def cut_down(way, u, heavy=False):
    """A stroke of the machete, u from 0 (raised) to 1 (through). The heavy blow comes from right over his head, both hands on it."""
    e = u * u * (3 - 2 * u)
    l, r = off(HIP, LEFT), off(HIP, RIGHT)
    if way == 'side':
        a = R((-150 if heavy else -112) + (205 if heavy else 172) * e)
        s = off(HIP, (-2.5 + 3 * e, -15 + 2 * e))
        f = ray(s, a, 15.5 if heavy else 16.5)
        lean = R((-12 if heavy else -7) + (26 if heavy else 15) * e)
        far = [arm(off(HIP, (4, -15)), off(f, (0.5, 1.5)) if heavy else off(HIP, (12 - 16 * e, -10)), 0.75)]
        return far + torso(lean=lean, sx=0.92) + [blade(f, a + R(-55 + 70 * e), 1.0), arm(s, f)]
    if way == 'down':
        a = R((-110 if heavy else 205) + (190 if heavy else -165) * e)
        s = off(r, (0, 1))
        f = ray(s, a, 15.5)
        turn = 1.0 if heavy else -1.0
        far = arm(off(l, (1, 2)), off(f, (1, 1)) if heavy else off(l, (8, 3 + 4 * e)), 0.92)
        return [far] * (not heavy) + torso(lean=R(-4 + 8 * e) * -turn) + [far] * heavy + [blade(f, a + R(-50 + 60 * e) * turn), arm(s, f)]
    a = R(20 - 190 * e) if not heavy else R(-60 - 60 * e)
    s = off(l, (0, 0))
    f = ray(s, a, 16)
    return [blade(f, a - R(-50 + 60 * e)), arm(s, f, 0.95), arm(off(HIP, (-9, -14)), off(f, (-1, 1)) if heavy else off(HIP, (-19, -9 - 6 * e)), 0.92)] + behind(bare=False)


arms = Image.new('RGBA', (AW * 11, AH * 6))
for r, way in enumerate(WAYS):
    first = [revolver(way, 0), revolver(way, 1), scanner(way), revolver(way, 0, True), revolver(way, 1, True)] + [archer(way, k) for k in range(5)]
    second = [cut_down(way, k / 5) for k in range(6)] + [cut_down(way, k / 4, True) for k in range(5)]
    for y, row in ((r * 2, first), (r * 2 + 1, second)):
        for c, layers in enumerate(row):
            arms.paste(stack(layers, A), (c * AW, y * AH))
arms.save(D + 'poacher_arms.png', optimize=True)

# ---- lying: the fallen man's legs and pack, with another head and arms

LAID = Cut(SHEET, (880, 585, 1092, 756), [[(880, 676), (935, 658), (965, 640), (985, 622), (998, 622), (1000, 600), (1040, 588), (1066, 600), (1080, 612), (1086, 650), (1062, 656), (1038, 684), (1018, 700), (1012, 712), (985, 722), (957, 728), (958, 754), (935, 752), (928, 712), (905, 720), (880, 712)]], least=40)
LAID_AT = (1062, 622)
NAPE = Cut(SHEET, (686, 145, 742, 192), [[(690, 148), (738, 148), (738, 176), (726, 190), (694, 190)]], least=20)


def lies(way, what, size, u=0):
    """what: rifle, gun, bow, both, radio, none; u: the gun kicks, or the bow is drawn."""
    cx, cy = size[0] / 2, size[1] / 2
    turn, s, d, side = {'side': (R(24), (cx + 4, cy + 1), R(4), 1), 'down': (R(122), (cx, cy + 5), R(90), 1), 'up': (R(-58), (cx, cy - 5), R(-90), -1)}[way]
    c, n = math.cos(d), math.sin(d)
    at = lambda x, y: (s[0] + x * c - y * n, s[1] + x * n + y * c)
    body = [put(LAID, LAID_AT, s, turn, size=size)]
    if way == 'side':
        head = [put(HEAD, (520, 245), at(4.5, -3.5), R(6), size=size)]
    elif way == 'down':
        head = [put(HEAD, (540, 200), at(5, 0), 0, size=size)]
    else:
        head = [put(NAPE, (715, 180), at(3, 0), 0, size=size)]
    near, far = (at(0, 4), at(1, -4)) if way != 'up' else (at(0, -5), at(1, 5))
    k = -u if way == 'side' else 0
    if way == 'side':
        near, far = at(-1, 2), at(3, 1)
    grip, fore = at(13 - u, 2 if way == 'side' else 0), at(19, 1)
    if what == 'rifle':
        hold = [arm(far, fore, 0.8, size), rifle(at(11, 1), d, size, 1.0), arm(near, at(11.5, 2), 1.0, size)]
    elif what == 'gun':
        hold = [arm(far, off(grip, (0, 0.5)), 0.8, size), gun(grip, d + R(-14 * u), size), arm(near, grip, 1.0, size)]
    elif what == 'both':
        g = at(14 - u, 3.5 if way != 'up' else -4)
        r = at(12, -5 if way != 'up' else 6)
        hold = [put(RADIO, (372, 420), off(r, (0, 1)), 0, size=size), arm(far, r, 0.85, size), gun(g, d + R(-14 * u), size), arm(near, g, 1.0, size)]
    elif what == 'radio':
        r = at(12, -2)
        hold = [arm(far, at(9, 3), 0.8, size), put(RADIO, (372, 420), off(r, (0, 1)), 0, size=size), arm(near, r, 1.0, size)]
    elif what == 'bow':
        g = at(14, 1)
        hold = bow(g, d + (0 if u else R(16)), 13 if u else 0, bool(u), 0.72, size) + [arm(far, g, 0.85, size), arm(near, at(3, 1) if u else at(8, 5), 1.0, size)]
    else:
        hold = [arm(near, at(12, 3), 1.0, size), arm(far, at(13, -3), 0.85, size)]
    return hold + body + head if way == 'up' else body + (hold + head if way == 'down' else hold[:1] + head + hold[1:])


P = (112, 104)
prone = Image.new('RGBA', (P[0] * 7, P[1] * 3))
for r, way in enumerate(WAYS):
    for c, (what, u) in enumerate([('gun', 0), ('gun', 1), ('bow', 0), ('bow', 1), ('both', 0), ('both', 1), ('radio', 0)]):
        prone.paste(stack(lies(way, what, P, u), P), (c * P[0], r * P[1]))
prone.save(D + 'poacher_prone.png', optimize=True)

# ---- stills


def middle(cut):
    y, x = np.nonzero(cut.a[..., 3])
    return cut.x0 + (x.min() + x.max() + 1) / 2, cut.y0 + (y.min() + y.max() + 1) / 2


def whole(cut, turn=0.0, **how):
    return put(cut, middle(cut), (CW / 2, CH / 2), turn, **how)


def small(x0, y0, x1, y1):
    return Cut(SMALL, (x0, y0, x1, y1), least=6)


def reloads(way):
    """The muzzle up, his other hand at the magazine."""
    C = (CW, CH)
    hip = (HIPS[way], HIP_Y)
    legs = [walk.crop((N * CW, WAYS.index(way) * CH, (N + 1) * CW, (WAYS.index(way) + 1) * CH)).resize((CW * K, CH * K), Image.Resampling.BICUBIC)]
    a = np.array(legs[0]).astype(np.float32)
    a[..., :3] *= a[..., 3:] / 255
    legs = [Image.fromarray(a.round().astype(np.uint8))]
    if way == 'up':
        return legs + [arm(off(hip, (6.5, -14)), off(hip, (14, -8)), 1.0, C), arm(off(hip, (-7, -14)), off(hip, (-13, -7)), 0.95, C)] + behind(hip, size=C)
    g = off(hip, (3, -9) if way == 'side' else (-1, -7))
    return legs + torso(hip, R(3), 0.92 if way == 'side' else 1.0, size=C) + [rifle(g, R(-38), C), arm(off(hip, (6, -13)), off(g, (6.5, 3.0)), 0.85, C), arm(off(hip, (-6, -13)), off(g, (0.5, 1)), 1.0, C)]


CLIMBS = Cut(SHEET, (636, 118, 800, 384), least=200)
SWIMS = Cut(SHEET, (895, 172, 1118, 348), least=60)
FALLS = Cut(SHEET, (878, 572, 1140, 758), least=60)
FALLS_BARE = Cut(SHEET, (878, 572, 1140, 758), drop=[[(1000, 758), (984, 736), (1040, 690), (1044, 676), (1070, 684), (1140, 676), (1140, 758)]], least=60)
STILLS = [
    [lies(w, 'rifle', (CW, CH)) for w in WAYS],
    [reloads(w) for w in WAYS],
    [[whole(small(888, 403, 938, 440))], [whole(SWIMS)], [whole(small(1022, 393, 1062, 442))]],
    [[whole(CLIMBS)], [whole(CLIMBS, sx=0.94, sy=0.96)], [whole(CLIMBS, sx=-1.0)]],
    [[whole(FALLS)], [whole(FALLS_BARE, R(38))], [whole(FALLS_BARE, R(-52))]],
    [[whole(small(885, 798, 940, 845))], [whole(small(947, 800, 1008, 842))], [whole(small(1012, 797, 1058, 846))]],
]
still = Image.new('RGBA', (CW * 3, CH * len(STILLS)))
for r, row in enumerate(STILLS):
    for c, layers in enumerate(row):
        still.paste(stack(layers), (c * CW, r * CH))
still.save(D + 'poacher.png', optimize=True)

# ---- the kata: 12 whole figures, facing right. The game turns them to where he goes and draws the light on the blade

THIGH_LONG, SHIN_LONG = 10.8, 10.6


def stands(hip, near, far, flip=1.0):
    """His legs seen from the side: thigh and knee of each, in degrees (forwards is less than 0)."""
    out = []
    for (t, k), dx, dim in ((far, 1.6, 0.72), (near, -1.0, 1.0)):
        cut, a, b = THIGH
        up, knee = laid(THIGH, off(hip, (dx, 0.5)), R(t), dim, THIGH_LONG)
        out += [laid(SHIN, knee, R(t + k), dim, SHIN_LONG)[0], up]
    return out


def laid(piece, at, angle, dim, long):
    cut, a, b = piece
    rest = math.atan2(b[0] - a[0], b[1] - a[1])
    end = (at[0] - math.sin(angle) * long, at[1] + math.cos(angle) * long)
    return put(cut, a, at, angle + rest, 1.0, long / (math.hypot(b[0] - a[0], b[1] - a[1]) * BIG), dim, A), end


def strikes(hip, lean, reach, edge, near, far, other=None, far_reach=15.5):
    """Side on: the arm along `reach` and the machete along `edge` (degrees). other: where his free hand points; None: on the hilt too."""
    l = R(lean)
    s = off(hip, (-3 * math.cos(l) + 14.5 * math.sin(l), -14.5 * math.cos(l) - 3 * math.sin(l)))
    e = off(s, (6 * math.cos(l), 6 * math.sin(l)))
    f = ray(s, R(reach), far_reach)
    o = off(f, (0.5, 1.5)) if other is None else ray(e, R(other), 14)
    return stands(hip, near, far) + [arm(e, o, 0.8)] + torso(hip, l, 0.93) + [blade(f, R(edge), 1.12), arm(s, f)]


def turns(hip, back, reach, edge, other, spread=9.0):
    """Head on or from behind, in the spin: both arms out."""
    leg, a, b = LEG_UP if back else LEG_DOWN
    rest = math.atan2(b[0] - a[0], b[1] - a[1])
    legs = [put(leg, a, off(hip, (m * 4.4, 1)), m * R(-spread) + rest * (-m if back else m), -m if back else m, 1.1 if back else 0.95, 1.0, A) for m in (-1, 1)]
    m = 1 if back else -1
    s, o = off(hip, (m * 7.2, -14.5)), off(hip, (-m * 7.2, -14.5))
    f = ray(s, R(reach), 15.5)
    held = [blade(f, R(edge), 1.12), arm(s, f), arm(o, ray(o, R(other), 14), 0.95)]
    return legs + (held + behind(hip) if back else torso(hip) + held)


H = lambda x, y: (HX + x, HY + y)
KATA = [
    strikes(H(-3, 7), 16, 150, 195, (-62, 100), (-78, 84), -20),          # coiled, the blade behind him
    strikes(H(2, 5), 22, 95, 165, (38, 22), (-58, 48), -160),             # off the mark
    strikes(H(4, 4), 12, -8, -14, (40, 16), (-52, 44), 175),              # across
    strikes(H(4, 2), -6, -66, -92, (30, 14), (-40, 32), 150),             # and up
    turns(H(3, 1), False, 178, 172, -4, 14),                              # round: from the front
    turns(H(2, 0), True, -6, 6, 186, 14),                                 # from behind
    turns(H(2, 1), False, 160, 128, -20, 18),                             # and again
    strikes(H(2, -13), -16, -118, -162, (-70, 104), (-38, 88)),           # he leaps
    strikes(H(5, -15), 4, -72, -84, (-30, 82), (-72, 96)),                # over them
    strikes(H(7, 4), 30, 8, 30, (44, 14), (-66, 58)),                     # and comes down on it
    strikes(H(7, 8), 38, 34, 24, (52, 34), (-76, 74)),                    # low, the blade in the ground
    strikes(H(2, 2), 4, 58, -18, (24, 10), (-30, 24), -168),              # up again, ready
]
kata = Image.new('RGBA', (AW * 6, AH * 2))
for k, layers in enumerate(KATA):
    kata.paste(stack(layers, A), (k % 6 * AW, k // 6 * AH))
kata.save(D + 'poacher_kata.png', optimize=True)

# ---- asleep: the spy's bag made over into hides, his blade by his side

bed = np.array(Image.open(D + 'spy_bed.png').convert('RGBA')).astype(np.float32)
grey = bed[..., :3].mean(-1, keepdims=True)
y, x = np.mgrid[0:72, 0:48]
patch = (np.sin(x * 0.9 + np.sin(y * 0.31) * 2) + np.sin(y * 0.55 + x * 0.2) > 0.75)[..., None]
bed[..., :3] = (grey * np.where(patch, (0.92, 0.70, 0.48), (1.38, 1.08, 0.74))).clip(0, 255)
hair = np.random.default_rng(5)
bed = Image.fromarray(bed.round().astype(np.uint8))
pen = ImageDraw.Draw(bed)
pen.rectangle((15, 8, 32, 25), fill=(112, 84, 58, 255))
for k in range(60):
    # (fur at the edge turned down)
    u = 10 + hair.random() * 28
    v = 27.5 + hair.random() * 3
    light = 0.7 + hair.random() * 0.45
    pen.line((u, v, u + hair.random() * 2 - 1, v + 2.5), fill=tuple(int(q * light) for q in (178, 156, 122)) + (255,))
face = Cut(ART, (370, 85, 670, 300), [[(380, 85), (600, 85), (665, 150), (640, 262), (600, 290), (500, 280), (478, 240), (470, 215), (420, 215), (376, 190)]], least=400, scale=0.093)
for lid in ([(518, 178), (552, 178), (556, 192), (518, 190)], [(580, 180), (602, 178), (604, 190), (582, 192)]):
    shut = Image.fromarray(face.a.astype(np.uint8))
    d = ImageDraw.Draw(shut)
    p = [(a - face.x0, b - face.y0) for a, b in lid]
    d.polygon(p, fill=(196, 132, 100, 255))
    d.line([p[3], p[2]], fill=(52, 34, 28, 255), width=4)
    face.a = np.array(shut).astype(np.float32)
bed.alpha_composite(stack([put(face, (545, 180), (24, 17), 0, size=bed.size)], bed.size).crop((0, 0, 48, 28)))
bed.alpha_composite(stack([put(BLADE, BLADE_GRIP, (43.6, 28), R(-90) - math.atan2(BLADE_TIP[1] - BLADE_GRIP[1], BLADE_TIP[0] - BLADE_GRIP[0]) + R(180), size=bed.size)], bed.size))
bed.save(D + 'poacher_bed.png', optimize=True)

# ---- his portrait
ui = Image.fromarray(ART[88:318, 420:650].astype(np.uint8)).resize((170, 170), Image.Resampling.LANCZOS)
ui.save(D + 'poacher_ui.png', optimize=True)
# (his painting, for the front screen)
art = Image.fromarray(ART.astype(np.uint8))
art = art.crop(art.getbbox())
art.resize((round(art.width * 440 / art.height), 440), Image.Resampling.LANCZOS).save(D + 'poacher_whole.png', optimize=True)

if len(sys.argv) > 1:
    out = sys.argv[1].rstrip('/')
    GRASS = (112, 140, 84, 255)
    g = Image.new('RGBA', arms.size, GRASS)
    for r in range(6):
        for c in range(11):
            y = r // 2
            g.alpha_composite(walk.crop((16 * 84, y * 68, 17 * 84, y * 68 + 68)), (c * AW + HX - HIPS[WAYS[y]], r * AH + HY - 40))
    g.alpha_composite(arms)
    g.convert('RGB').save(out + '/arms.png')
    for name, im in (('stills', still), ('prone', prone), ('kata', kata)):
        g = Image.new('RGBA', im.size, GRASS)
        g.alpha_composite(im)
        g.convert('RGB').resize((im.width * 2, im.height * 2), Image.Resampling.BICUBIC).save(f'{out}/{name}.png')
    g = Image.new('RGBA', (48 + 170, 170), GRASS)
    g.alpha_composite(bed)
    g.alpha_composite(ui, (48, 0))
    g.convert('RGB').resize((872, 680), Image.Resampling.BICUBIC).save(out + '/bed.png')
    clip = []
    for f in range(N):
        g = Image.new('RGBA', (CW * 3, CH * 3), GRASS)
        for r in range(9):
            g.alpha_composite(frame(r // 3, WAYS[r % 3], f, True), (r % 3 * CW, r // 3 * CH))
        clip.append(g.convert('RGB').resize((CW * 9, CH * 9), Image.Resampling.LANCZOS))
    clip[0].save(out + '/walking.gif', save_all=True, append_images=clip[1:], duration=55, loop=0)
    g = Image.new('RGB', (CW * 18, CH * 9))
    g.paste(clip[4], (0, 0)); g.paste(clip[9], (CW * 9, 0))
    g.save(out + '/two.png')
