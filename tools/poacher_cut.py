# The parts of the Poacher, cut from Dr. Lim's sheet and painting of him, and how they are laid on a picture.
# For tools/poacher_moves.py and tools/poacher_frames.py.
import math
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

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


