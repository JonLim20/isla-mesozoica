# Builds the spy's upper body with the revolver, the scanner (the walkie-talkie) and the machete out of Dr. Lim's action sheet,
# to go on the walking legs of tools/walk_frames.py. What the sheet lacks is put together from its own pieces: the revolver and the
# radio seen from the front, the radio seen from behind, and the machete's swing.
#   python3 tools/arm_frames.py <the sheet> [folder for a picture to look at]
# Then run tools/prone_frames.py: it mends the last two columns of the middle row, where a third arm showed, and makes the lying poses.
# Writes assets/sprites/spy_arms.png: 11 columns (revolver, revolver kicking, radio, six of the swing, and the revolver with the radio, still and kicking) by
# 3 rows (facing down, right, up), each cell 112 x 104 with his hip at (56, 64).
import math
import sys
import numpy as np
from PIL import Image, ImageDraw

W, H, SHRINK = 336, 312, 3
HIP = (168, 192)
sheet = np.array(Image.open(sys.argv[1]).convert('RGBA'))
# (the soft halo and the painted swooshes go)
solid = sheet[..., 3] > 205
sheet[~solid] = 0


class Figure:
    """One drawing on the sheet. Places are in half pixels of the sheet from (x0, y0), with his hip at `hip`."""

    def __init__(self, x0, y0, hip):
        self.x0, self.y0, self.hip = x0, y0, hip

    def at(self, p):
        return (p[0] - self.hip[0]) / 2 + HIP[0], (p[1] - self.hip[1]) / 2 + HIP[1]

    def cut(self, *keep, drop=()):
        """The parts inside the outlines `keep` and outside `drop`, on a canvas."""
        mask = Image.new('L', (W, H))
        d = ImageDraw.Draw(mask)
        for shape in keep:
            d.polygon([self.at(p) for p in shape], fill=255)
        for shape in drop:
            d.polygon([self.at(p) for p in shape], fill=0)
        left, top = round(self.x0 + self.hip[0] / 2 - HIP[0]), round(self.y0 + self.hip[1] / 2 - HIP[1])
        out = np.zeros((H, W, 4), np.uint8)
        x, y = max(left, 0), max(top, 0)
        part = sheet[y:top + H, x:left + W]
        out[y - top:y - top + part.shape[0], x - left:x - left + part.shape[1]] = part
        out[np.array(mask) == 0] = 0
        return biggest(out, len(keep))


def biggest(a, n):
    """Only the `n` biggest joined pieces: no crumbs of a neighbour."""
    m = a[..., 3] > 0
    label, sizes = np.zeros(m.shape, int), [0]
    for sy, sx in zip(*np.nonzero(m)):
        if label[sy, sx]:
            continue
        sizes.append(0)
        stack = [(sy, sx)]
        label[sy, sx] = len(sizes) - 1
        while stack:
            y, x = stack.pop()
            sizes[-1] += 1
            for v, u in ((y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)):
                if 0 <= v < H and 0 <= u < W and m[v, u] and not label[v, u]:
                    label[v, u] = len(sizes) - 1
                    stack.append((v, u))
    best = [k for k in np.argsort(sizes)[::-1][:n] if sizes[k] > 60]
    a[~np.isin(label, best) | ~m] = 0
    a = a.astype(np.float32)
    a[..., :3] *= a[..., 3:] / 255
    return Image.fromarray(a.round().astype(np.uint8))


def turned(im, pivot, to, degrees, sx=1.0, sy=1.0):
    """`im` with its point `pivot` at `to`, stretched, then turned clockwise."""
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    m = (c / sx, s / sx, pivot[0] - (c * to[0] + s * to[1]) / sx, -s / sy, c / sy, pivot[1] - (-s * to[0] + c * to[1]) / sy)
    return im.transform(im.size, Image.Transform.AFFINE, m, Image.Resampling.BICUBIC)


def cell(*layers):
    out = np.zeros((H, W, 4), np.float32)
    for im in layers:
        a = np.array(im).astype(np.float32)
        out = a + out * (1 - a[..., 3:] / 255)
    small = np.array(Image.fromarray(out.clip(0, 255).round().astype(np.uint8)).resize((W // SHRINK, H // SHRINK), Image.Resampling.BOX)).astype(np.float32)
    small[..., :3] = np.where(small[..., 3:] > 0, small[..., :3] * 255 / np.maximum(small[..., 3:], 1), 0)
    return Image.fromarray(small.clip(0, 255).round().astype(np.uint8))


def box(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


slash_front = Figure(60, 1370, (192, 286))
slash_side = Figure(60, 1370, (462, 284))
slash_back = Figure(60, 1370, (812, 290))
gun_side = Figure(840, 1370, (424, 276))
gun_back = Figure(840, 1370, (768, 292))
radio_side = Figure(1600, 1370, (470, 276))
radio_back = Figure(1600, 1370, (783, 292))

# seen from the front, without the arm that holds the machete
FRONT = slash_front.cut([(131, 90), (300, 90), (286, 262), (252, 294), (246, 322), (204, 322), (204, 290), (122, 290), (122, 186), (131, 186)], drop=[[(131, 90), (170, 90), (140, 118), (131, 150)]])
# the same without his left forearm and hand, which are elsewhere when they hold the radio; the hip behind them is his other one, mirrored
FRONT_LEFT_UP = slash_front.cut([(131, 90), (300, 90), (286, 236), (274, 252), (256, 256), (240, 246), (226, 262), (222, 290), (122, 290), (122, 186), (131, 186)], drop=[[(131, 90), (170, 90), (140, 118), (131, 150)]])
FRONT_HIP = slash_front.cut([(134, 226), (190, 226), (190, 290), (134, 290)])
F_SHOULDER = slash_front.at((137, 168))
F_ARM = slash_front.cut([(84, 136), (142, 146), (142, 190), (84, 176)])
F_BLADE = slash_front.cut([(20, 120), (60, 112), (180, 30), (205, 38), (140, 102), (100, 134), (92, 182), (20, 182)])
F_WRIST = slash_front.at((88, 156))

SIDE = slash_side.cut([(370, 80), (560, 80), (560, 215), (530, 232), (528, 268), (505, 292), (415, 292), (350, 335), (330, 320), (370, 240)])
S_ELBOW = slash_side.at((516, 256))
S_ARM = slash_side.cut([(506, 226), (560, 250), (575, 255), (640, 140), (680, 150), (680, 200), (600, 300), (570, 318), (540, 312), (540, 294), (500, 280)])

BACK = slash_back.cut([(715, 60), (940, 60), (940, 292), (715, 292)], drop=[[(690, 60), (760, 60), (775, 105), (755, 142), (690, 130)]])
B_SHOULDER = slash_back.at((890, 180))

GUN_ARM = gun_side.cut([(378, 178), (398, 164), (440, 176), (508, 172), (536, 145), (630, 145), (630, 182), (580, 200), (562, 226), (510, 218), (440, 236), (395, 234), (378, 212)])
GUN_SIDE = gun_side.cut([(320, 70), (520, 70), (500, 150), (500, 250), (478, 270), (468, 280), (385, 280), (320, 345), (295, 335), (325, 240)])
G_SHOULDER = gun_side.at((400, 198))
GUN_BACK = gun_back.cut([(670, 50), (870, 50), (870, 260), (824, 276), (820, 296), (716, 296), (712, 270), (670, 260)])

RADIO_SIDE = radio_side.cut([(355, 60), (610, 60), (610, 200), (530, 282), (355, 282)])
RADIO_ARM = radio_side.cut([(414, 176), (440, 158), (470, 172), (492, 214), (536, 196), (540, 160), (580, 80), (606, 90), (590, 160), (584, 204), (500, 268), (450, 262), (414, 220)])
R_SHOULDER = radio_side.at((442, 188))
RADIO_HAND = radio_side.cut([(535, 160), (580, 80), (606, 90), (590, 160), (584, 204), (560, 214), (535, 200)])
RADIO_BACK = radio_back.cut([(670, 50), (900, 50), (900, 268), (846, 276), (838, 296), (728, 296), (722, 276), (670, 268)])

SWING = [0.0, 0.16, 0.42, 0.70, 0.90, 1.0]


def mix(a, b, u):
    return a + (b - a) * u


def front_gun(kick):
    # (the arm of the side view, turned to point at whoever looks, and so shorter)
    s = F_SHOULDER
    return cell(FRONT, turned(GUN_ARM, G_SHOULDER, (s[0] - 4, s[1] + 11 - kick * 3), 58 - kick * 10, 0.78 - kick * 0.06, 0.85))


def side_gun(kick):
    s = G_SHOULDER
    return cell(turned(GUN_SIDE, gun_side.at((424, 276)), HIP, -2.0 * kick), turned(GUN_ARM, s, (s[0] - 4 * kick, s[1]), -11.0 * kick))


def front_swing(u):
    arm = mix(12, -100, u)
    s = F_SHOULDER
    dx, dy = F_WRIST[0] - s[0], F_WRIST[1] - s[1]
    c, k = math.cos(math.radians(arm)), math.sin(math.radians(arm))
    # (raised, the arm is foreshortened; coming down it is seen at its full length)
    long = mix(1.0, 1.75, u)
    s = (s[0] - 5 * u, s[1] + 13 * u)
    wrist = (s[0] + (dx * c - dy * k) * long, s[1] + (dx * k + dy * c) * long)
    return cell(FRONT, turned(F_BLADE, F_WRIST, wrist, mix(-25, 95, u)), turned(F_ARM, F_SHOULDER, s, arm, long, 0.9))


def side_swing(u):
    return cell(turned(S_ARM, S_ELBOW, S_ELBOW, mix(-66, 34, u)), turned(SIDE, slash_side.at((462, 284)), HIP, mix(-7, 3, u)))


def back_swing(u):
    # (his arm reaches past his head; only the hand and the blade show)
    a = math.radians(mix(-8, -128, u))
    hand = (HIP[0] + 4 + math.cos(a) * 45, B_SHOULDER[1] - 12 + math.sin(a) * 42)
    return cell(turned(F_BLADE, slash_front.at((66, 150)), hand, mix(52, -62, u)), BACK)


rows = [
    [front_gun(0), front_gun(1), cell(turned(RADIO_ARM, R_SHOULDER, (F_SHOULDER[0] + 2, F_SHOULDER[1] + 8), 0, -0.80, 0.90), FRONT)] + [front_swing(u) for u in SWING],
    [side_gun(0), side_gun(1), cell(RADIO_SIDE)] + [side_swing(u) for u in SWING],
    [cell(GUN_BACK), cell(turned(GUN_BACK, HIP, (HIP[0], HIP[1] + 3), 0)), cell(turned(RADIO_HAND, radio_side.at((560, 190)), radio_back.at((866, 172)), 6), RADIO_BACK)] + [back_swing(u) for u in SWING],
]


def both(row, kick):
    """The revolver in his right hand and the scanner in his left."""
    if row == 0:
        s = F_SHOULDER
        radio = turned(RADIO_ARM, R_SHOULDER, (slash_front.at((262, 0))[0] - 6, s[1] + 12), 6, 0.80, 0.90)
        gun = turned(GUN_ARM, G_SHOULDER, (s[0] - 4, s[1] + 11 - kick * 3), 58 - kick * 10, 0.78 - kick * 0.06, 0.85)
        hip = turned(FRONT_HIP, slash_front.at((190, 226)), slash_front.at((190, 226)), 0, -1.0)
        return cell(radio, hip, FRONT_LEFT_UP, gun)
    if row == 1:
        s = G_SHOULDER
        radio = turned(RADIO_ARM, R_SHOULDER, (s[0] + 14, s[1] + 12), 34, 0.86, 0.90)
        return cell(radio, turned(GUN_SIDE, gun_side.at((424, 276)), HIP, -2.0 * kick), turned(GUN_ARM, s, (s[0] - 4 * kick, s[1]), -11.0 * kick))
    hand = turned(RADIO_HAND, radio_side.at((560, 190)), (HIP[0] - 44, radio_back.at((0, 172))[1] + 4), -6, -1.0)
    return cell(hand, turned(GUN_BACK, HIP, (HIP[0], HIP[1] + 3 * kick), 0))


for r, row in enumerate(rows):
    row += [both(r, 0), both(r, 1)]
CW, CH = W // SHRINK, H // SHRINK
out = Image.new('RGBA', (CW * 11, CH * 3))
for r, row in enumerate(rows):
    for c, im in enumerate(row):
        out.paste(im, (c * CW, r * CH))
out.save('assets/sprites/spy_arms.png', optimize=True)

if len(sys.argv) > 2:
    walk = Image.open('assets/sprites/spy_walk.png')
    ground = Image.new('RGBA', out.size, (112, 140, 84, 255))
    for r in range(3):
        for c in range(11):
            ground.alpha_composite(walk.crop((16 * 84, r * 68, 17 * 84, (r + 1) * 68)), (c * CW + 56 - (41, 32, 41)[r], r * CH + 64 - 40))
    ground.alpha_composite(out)
    ground.convert('RGB').resize((out.width * 3, out.height * 3), Image.Resampling.LANCZOS).save(sys.argv[2].rstrip('/') + '/spy-arms.png')

# His sleeping bag, a placeholder: the bag is drawn here, the face is Dr. Lim's. One cell of 48 x 72, assets/sprites/spy_bed.png
BW, BH, Z = 48, 72, 6
bed = Image.new('RGBA', (BW * Z, BH * Z))
d = ImageDraw.Draw(bed)
INK, DARK, OLIVE, PALE, LINING = (22, 24, 20, 255), (62, 72, 44, 255), (88, 101, 60, 255), (116, 130, 80, 255), (150, 118, 78, 255)


def sack(grow, col):
    """Wide at the shoulders, narrow at the feet."""
    left = [(24 - w - grow, y) for w, y in ((13, 24), (14, 32), (13.5, 42), (11.5, 54), (9.5, 63))]
    feet = [(24 - 7, 68 + grow), (24 + 7, 68 + grow)]
    right = [(48 - x, y) for x, y in reversed(left)]
    d.polygon([(x * Z, y * Z) for x, y in left + feet + right], fill=col)


d.rounded_rectangle([8 * Z, 3 * Z, 40 * Z, 30 * Z], 11 * Z, fill=INK)          # the hood
d.rounded_rectangle([9.3 * Z, 4.3 * Z, 38.7 * Z, 30 * Z], 10 * Z, fill=DARK)
d.rounded_rectangle([12 * Z, 7 * Z, 36 * Z, 30 * Z], 8 * Z, fill=LINING)
sack(1.4, INK)
sack(0, OLIVE)
for y, w in ((36, 14), (44, 13), (52, 11.5), (60, 9.8)):                       # quilting
    d.arc([(24 - w) * Z, (y - 4) * Z, (24 + w) * Z, (y + 2) * Z], 10, 170, fill=DARK, width=Z)
    d.arc([(24 - w) * Z, (y - 2.6) * Z, (24 + w * 0.6) * Z, (y + 3.4) * Z], 60, 165, fill=PALE, width=Z // 2)
d.line([(31 * Z, 27 * Z), (32 * Z, 42 * Z), (29.5 * Z, 64 * Z)], fill=INK, width=Z)   # the zip
d.line([(31 * Z, 27 * Z), (32 * Z, 42 * Z), (29.5 * Z, 64 * Z)], fill=(190, 180, 140, 255), width=Z // 3)
head = slash_front.cut([(134, 118), (142, 98), (206, 98), (214, 120), (210, 165), (196, 196), (176, 206), (152, 196), (136, 165)])
head = head.crop(head.getbbox())
k = 17 * Z / head.width
head = head.resize((17 * Z, round(head.height * k)), Image.Resampling.LANCZOS)
bed.alpha_composite(head, ((BW * Z - head.width) // 2, 8 * Z))
d.rounded_rectangle([10 * Z, 26 * Z, 38 * Z, 32 * Z], 3 * Z, fill=INK)          # the edge turned down under his chin
d.rounded_rectangle([11 * Z, 27 * Z, 37 * Z, 31 * Z], 2 * Z, fill=LINING)
a = np.array(bed).astype(np.float32)
a[..., :3] *= a[..., 3:] / 255
small = np.array(Image.fromarray(a.round().astype(np.uint8)).resize((BW, BH), Image.Resampling.BOX)).astype(np.float32)
small[..., :3] = np.where(small[..., 3:] > 0, small[..., :3] * 255 / np.maximum(small[..., 3:], 1), 0)
bed = Image.fromarray(small.clip(0, 255).round().astype(np.uint8))
bed.save('assets/sprites/spy_bed.png', optimize=True)
