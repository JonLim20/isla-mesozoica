# The Poacher as a jointed figure: the parts cut from Dr. Lim's sheet, hung on a skeleton in three dimensions and seen from any side.
# Points are (forward, to his right, up) from his hip, in the pixels of a cell; tools/poacher_moves.py poses him and writes the pictures.
import copy
from poacher_cut import *

# how much of the ground's depth is seen
DEEP = 0.45
THIGH_L, SHIN_L, ANKLE = 10.8, 10.4, 2.6
UPPER_L, FORE_L = 9.0, 10.0
STANDS = THIGH_L + SHIN_L + ANKLE - 0.8

SHOULDER = {'side': (0.0, 4.5, 15.0), 'front': (0.0, 7.4, 15.5), 'back': (0.0, 7.4, 15.5)}

BICEP = (Cut(ART, (325, 280, 445, 450), [[(372, 284), (436, 306), (436, 345), (412, 366), (402, 402), (388, 440), (334, 436), (331, 400), (345, 370), (343, 325)]], least=60), (396, 306), (362, 436))
FORE = (ARM, (697, 608), (776, 613))
THIGH = (Cut(SHEET, (734, 662, 776, 722), [[(738, 664), (764, 672), (770, 690), (774, 718), (746, 718), (744, 700), (736, 690)]]), (750, 668), (762, 714))
SHIN = (Cut(SHEET, (742, 704, 780, 748), [[(745, 706), (772, 706), (773, 736), (771, 747), (751, 747), (748, 730)]]), (759, 707), (761, 745))
BOOT = (Cut(SHEET, (138, 354, 182, 382), [[(143, 354), (164, 354), (177, 367), (179, 376), (170, 381), (150, 379), (142, 372)]], least=20), (152, 359), (177, 374))



def add(a, b, k=1.0):
    return tuple(x + y * k for x, y in zip(a, b))


def size3(v):
    return math.sqrt(sum(x * x for x in v))


class Eye:
    """How he is turned on the screen: `yaw` 0 is to the right, 90 degrees towards us."""

    def __init__(self, yaw, at):
        self.c, self.s, self.at = math.cos(yaw), math.sin(yaw), at
        self.view = 'side' if abs(self.c) > 0.72 else 'front' if self.s > 0 else 'back'
        self.flip = -1.0 if self.view == 'side' and self.c < 0 else 1.0

    def near(self, p):
        return p[0] * self.s + p[1] * self.c

    def flat(self, p):
        """A direction on the screen."""
        return p[0] * self.c - p[1] * self.s, DEEP * self.near(p) - p[2]

    def see(self, p):
        x, y = self.flat(p)
        return self.at[0] + x, self.at[1] + y


def edged(im, wide=0.45, dark=(22, 17, 13)):
    """The picture with a dark line round it, as Dr. Lim's small figures have."""
    a = np.array(im).astype(np.float32)
    m = Image.fromarray(a[..., 3].astype(np.uint8)).filter(ImageFilter.MaxFilter(2 * round(wide * K) + 1)).filter(ImageFilter.GaussianBlur(0.8))
    e = np.array(m).astype(np.float32) * 0.92
    out = np.dstack([np.full_like(e, d) * e / 255 for d in dark] + [e])
    return Image.fromarray((a + out * (1 - a[..., 3:] / 255)).clip(0, 255).round().astype(np.uint8))


def over(layers):
    out = np.array(layers[0]).astype(np.float32)
    for im in layers[1:]:
        a = np.array(im).astype(np.float32)
        out = a + out * (1 - a[..., 3:] / 255)
    return Image.fromarray(out.clip(0, 255).round().astype(np.uint8))


def bone(piece, frm, to, thick, dim, size):
    cut, a, b = piece
    want = max(1.5, math.hypot(to[0] - frm[0], to[1] - frm[1]))
    has = math.hypot(b[0] - a[0], b[1] - a[1]) * cut.scale
    turn = math.atan2(to[1] - frm[1], to[0] - frm[0]) - math.atan2(b[1] - a[1], b[0] - a[0])
    # (stretched along itself: turn the piece upright first, by drawing it with its own axis as x)
    return stretched(cut, a, b, frm, to, max(want / has, 0.45), thick, dim, size)


def stretched(cut, a, b, frm, to, along, across, dim, size):
    """`cut` laid with its line a-b from `frm` towards `to`, scaled along and across that line."""
    edge = 6
    p = np.pad(cut.a, ((edge, edge), (edge, edge), (0, 0)))
    rgb, alpha = Image.fromarray(spread(p)[..., :3].round().astype(np.uint8)), Image.fromarray(p[..., 3].astype(np.uint8))
    f = cut.scale * K * max(along, across)
    px, py = a[0] - cut.x0 + edge, a[1] - cut.y0 + edge
    k = 1.0
    if f < 0.9:
        w, h = round(rgb.width * f), round(rgb.height * f)
        px, py, k = px * w / rgb.width, py * h / rgb.height, w / rgb.width
        rgb, alpha = rgb.resize((w, h), Image.Resampling.BOX), alpha.resize((w, h), Image.Resampling.BOX)
    u, v = cut.scale * K * along / k, cut.scale * K * across / k
    g = math.atan2(b[1] - a[1], b[0] - a[0])
    t = math.atan2(to[1] - frm[1], to[0] - frm[0])
    # screen -> along/across -> piece
    ct, st, cg, sg = math.cos(t), math.sin(t), math.cos(g), math.sin(g)
    m00, m01 = cg * ct / u + sg * st / v, cg * st / u - sg * ct / v
    m10, m11 = sg * ct / u - cg * st / v, sg * st / u + cg * ct / v
    tx, ty = frm[0] * K, frm[1] * K
    m = (m00, m01, px - m00 * tx - m01 * ty, m10, m11, py - m10 * tx - m11 * ty)
    rgb, alpha = (np.array(i.transform((size[0] * K, size[1] * K), Image.Transform.AFFINE, m, Image.Resampling.BICUBIC)).astype(np.float32) for i in (rgb, alpha))
    return Image.fromarray(np.dstack([rgb * dim * alpha[..., None] / 255, alpha]).round().astype(np.uint8))


def knee_of(hip, foot):
    """Where the knee is, always forward of the line; the foot comes as far as the leg reaches."""
    d = add(foot, hip, -1)
    l = size3(d)
    most = THIGH_L + SHIN_L - 0.15
    if l > most:
        d = tuple(x * most / l for x in d)
        l, foot = most, add(hip, d)
    a = (THIGH_L ** 2 - SHIN_L ** 2 + l * l) / (2 * l)
    h = math.sqrt(max(0.0, THIGH_L ** 2 - a * a))
    n = tuple(x / l for x in d)
    # (forwards, square to the leg)
    k = add((1.0, 0.0, 0.0), n, -n[0])
    s = size3(k) or 1.0
    return add(add(hip, n, a), k, h / s), foot


def leg(eye, m, foot, pitch, dim, size):
    """m: 1 his right, -1 his left; `foot` is the ankle; `pitch`: the toe up (radians)."""
    hip = (0.0, m * 2.9, 0.0)
    knee, foot = knee_of(hip, foot)
    toe = add(foot, (math.cos(pitch) * 5.6, m * 0.8, math.sin(pitch) * 5.6 - 1.6))
    h, k, f, t = (eye.see(p) for p in (hip, knee, foot, toe))
    parts = [bone(THIGH, h, k, 1.0, dim, size)]
    boot = []
    if eye.view == 'side':
        turn = math.atan2(t[1] - f[1], (t[0] - f[0]) * eye.flip)
        boot = [put(BOOT[0], BOOT[1], (f[0], f[1] - 0.6), (turn - R(30)) * eye.flip, eye.flip * 0.98, 0.98, dim, size)]
    else:
        boot = [put(BOOT[0], (158, 360), (f[0], f[1] - 1.0), 0.0, m * eye.c_sign() * 0.80, 0.98 if eye.view == 'front' else 0.72, dim, size)]
    shin = bone(SHIN, k, (f[0], f[1] + 0.4), 1.0, dim, size)
    return edged(over([boot[0], shin, parts[0]]))


Eye.c_sign = lambda self: -1.0 if self.view == 'front' else 1.0


def elbow_of(s, h, pole, upper=UPPER_L, fore=FORE_L):
    """On the screen: of the two places for his elbow the one nearer to `pole`."""
    dx, dy = h[0] - s[0], h[1] - s[1]
    l = math.hypot(dx, dy) or 0.01
    if l > upper + fore - 0.1:
        k = (upper + fore - 0.1) / l
        h, dx, dy, l = (s[0] + dx * k, s[1] + dy * k), dx * k, dy * k, l * k
    if l < 8.0:
        # (it comes towards us or goes away: seen shorter)
        k = 0.55 + 0.45 * l / 8.0
        upper, fore = upper * k, fore * k
    a = (upper ** 2 - fore ** 2 + l * l) / (2 * l)
    b = math.sqrt(max(0.0, upper ** 2 - a * a))
    m = (s[0] + dx / l * a, s[1] + dy / l * a)
    two = [(m[0] - dy / l * b * k, m[1] + dx / l * b * k) for k in (1, -1)]
    return min(two, key=lambda e: math.hypot(e[0] - pole[0], e[1] - pole[1])), h


def arm_of(s, h, pole, dim, size):
    e, h = elbow_of(s, h, pole)
    return edged(over([bone(BICEP, s, e, 1.0, dim, size), bone(FORE, e, h, 0.92, dim, size)])), h


def body(eye, lean, size, tilt=0.0, bare=False):
    """His trunk and head, the same as in the pictures of his machete, leaning forward by `lean`; from in front that is seen as shorter."""
    if eye.view == 'side':
        return torso(eye.at, lean * eye.flip + tilt, 0.92 * eye.flip, 1.0, size)
    k = max(0.74, math.cos(lean) - DEEP * math.sin(lean)) if eye.view == 'front' else max(0.8, math.cos(lean))
    if eye.view == 'front':
        return torso(eye.at, tilt, 1.0, k, size)
    cut = BACK_BARE if bare else BACK
    half = [put(BACK_BARE, BACK_HIP, eye.at, tilt, -1.0, k, 1.0, size)] + [put(BACK_HALF, (719, 296), eye.at, tilt, m, k, 1.0, size) for m in (-1.0, 1.0)] if bare else []
    return half + [put(cut, BACK_HIP, eye.at, tilt, 1.0, k, 1.0, size)]


def shoulder(eye, m, lean, twist=0.0):
    f, r, u = SHOULDER[eye.view]
    r *= m
    f, r = f + r * -math.sin(twist), r * math.cos(twist)
    c, s = math.cos(lean), math.sin(lean)
    return f * c + u * s, r, u * c - f * s


WAY_YAW = {'down': R(90), 'side': 0.0, 'up': R(-90)}


def figure(yaw, at, size, lean=0.0, twist=0.0, tilt=0.0, right=None, left=None, feet=None, held=None, legs=True, trunk=True, poles=None, bare=False):
    """The layers of him. right, left: his hands; feet: ((forward, up, pitch) right, left), a width besides.
    held: a function of the two hands on the screen giving (layer, 'right' or 'left' or 'over') of what he carries. Returns layers and marks."""
    eye = Eye(yaw, at)
    out, marks = [], {}
    if legs:
        two = []
        for m, foot in ((1, feet[0]), (-1, feet[1])):
            p = (foot[0], m * foot[3], foot[1])
            d = eye.near((foot[0] * 0.4, m * 2.9, 0))
            two.append((d, m, p, foot[2]))
        two.sort(key=lambda q: q[0])
        for k, (d, m, p, pitch) in enumerate(two):
            out.append(leg(eye, m, p, pitch, 0.74 if k == 0 and eye.view == 'side' else 0.9 if k == 0 else 1.0, size))
    if not trunk:
        return out, marks
    behind_him, before = [], []
    for m, hand, name in ((-1, left, 'left'), (1, right, 'right')):
        s3 = shoulder(eye, m, lean, twist)
        s = eye.see(s3)
        h = eye.see(hand)
        # (elbows go down, out and back, unless he says)
        out_by = (-7.0, m * 6.0, -9.0) if not poles else poles[0 if m > 0 else 1]
        pole = eye.see(add(s3, out_by))
        dim = 0.8 if eye.view == 'side' and m * eye.c < 0 else 1.0
        picture, h = arm_of(s, h, pole, dim, size)
        marks[name] = h
        mid = eye.near(tuple((a + b) / 2 for a, b in zip(s3, hand)))
        (before if mid > -0.6 else behind_him).append((mid, name, picture))
    things = []
    if held:
        things += held(marks, size)
    for group, trunk_first in ((behind_him, False), (before, True)):
        if trunk_first:
            out += body(eye, lean, size, tilt, bare)
        for _, name, picture in sorted(group, key=lambda q: q[0]):
            out += [im for n, im in things if n == name] + [picture] + [im for n, im in things if n == name + ' over']
    out += [im for n, im in things if n == 'over']
    return out, marks
