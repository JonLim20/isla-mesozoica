# Builds the spy lying down with the revolver, the bow and the scanner, and mends him facing sideways with the revolver and the scanner at once
# (a third arm showed at his waist, and his left hand was on the revolver too). It works from the finished sheets in assets/sprites, all cut from
# Dr. Lim's drawings, so his large sheets aren't needed. Run it again after tools/cut_spy.py, tools/arm_frames.py or tools/bow_frames.py.
#   python3 tools/prone_frames.py [folder for a picture to look at]
# Writes assets/sprites/spy_prone.png: 7 columns (revolver, revolver kicking, bow at rest, bow drawn, revolver with the scanner, the same
# kicking, scanner) by 3 rows (facing down, right, up), each cell 112 x 104 with the middle of his cell in spy.png at (56, 52);
# and in assets/sprites/spy_arms.png columns 9 and 10 of the middle row.
import math
import sys
import numpy as np
from PIL import Image, ImageDraw

W, H, Z = 112, 104, 4
D = 'assets/sprites/'
stills, arms, bows = [Image.open(D + n + '.png').convert('RGBA') for n in ('spy', 'spy_arms', 'spy_bow')]


def premul(im):
    a = np.array(im).astype(np.float32)
    a[..., :3] *= a[..., 3:] / 255
    return Image.fromarray(a.round().astype(np.uint8))


def plain(im):
    a = np.array(im).astype(np.float32)
    a[..., :3] = np.where(a[..., 3:] > 0, a[..., :3] * 255 / np.maximum(a[..., 3:], 1), 0)
    return Image.fromarray(a.clip(0, 255).round().astype(np.uint8))


def cell(sheet, col, row):
    return sheet.crop((col * W, row * H, (col + 1) * W, (row + 1) * H))


def lying(col):
    """Him lying with the rifle, in the middle of a cell of the new size."""
    out = Image.new('RGBA', (W, H))
    out.paste(stills.crop((col * 84, 3 * 68, (col + 1) * 84, 4 * 68)), (14, 18))
    return out


def cut(im, *keep, drop=()):
    """What lies inside the outlines `keep` and outside `drop`."""
    mask = Image.new('L', (W * Z, H * Z))
    d = ImageDraw.Draw(mask)
    for shapes, v in ((keep, 255), (drop, 0)):
        for s in shapes:
            d.polygon([(x * Z, y * Z) for x, y in s], fill=v)
    a = np.array(im)
    a[..., 3] = (a[..., 3] * (np.array(mask.resize((W, H), Image.Resampling.BOX)) / 255.0)).astype(np.uint8)
    return premul(Image.fromarray(a))


def box(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def put(piece, at=(0, 0), to=(0, 0), degrees=0.0, sx=1.0, sy=1.0):
    """The piece on a large canvas, its point `at` at `to`, stretched, then turned clockwise."""
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    m = (c / sx / Z, s / sx / Z, at[0] - (c * to[0] + s * to[1]) / sx, -s / sy / Z, c / sy / Z, at[1] - (-s * to[0] + c * to[1]) / sy)
    turned = (degrees, sx, sy) != (0.0, 1.0, 1.0) or any((b - a) % 1 for a, b in zip(at, to))
    return piece.transform((W * Z, H * Z), Image.Transform.AFFINE, m, Image.Resampling.BICUBIC if turned else Image.Resampling.NEAREST)


def line(points, col, width):
    im = Image.new('RGBA', (W * Z, H * Z))
    ImageDraw.Draw(im).line([(x * Z, y * Z) for x, y in points], fill=col, width=round(width * Z), joint='curve')
    return premul(im)


def stack(*layers):
    out = np.zeros((H * Z, W * Z, 4), np.float32)
    for im in layers:
        a = np.array(im).astype(np.float32)
        out = a + out * (1 - a[..., 3:] / 255)
    return plain(Image.fromarray(out.clip(0, 255).round().astype(np.uint8)).resize((W, H), Image.Resampling.BOX))


# --- pieces of his standing bodies
GUN, RADIO, DRAWN = cell(arms, 0, 1), cell(arms, 2, 1), cell(bows, 3, 1)
BOTH_ARMS = cut(GUN, [(48, 46), (57, 45), (65, 47), (66, 43), (69, 43), (76, 42), (90, 42), (90, 48), (83, 49), (78, 56), (70, 55.5), (69, 53.6), (58, 54.6), (48, 54.6)])
GUN_ARM = cut(GUN, [(48, 46), (57, 45), (62, 48.3), (70, 48.3), (71, 47), (76, 42), (90, 42), (90, 48), (83, 49), (78, 56), (70, 55.5), (69, 53.6), (58, 54.6), (48, 54.6)])
SHOULDER = (52, 50)
PISTOL = cut(GUN, [(75.5, 42), (90, 42), (90, 48), (83, 49), (79, 50), (75.5, 47)])
HEAD = cut(GUN, [(54, 30), (68, 30), (68, 46), (64, 47.5), (58, 45), (54, 42)])
HAIR = cut(cell(arms, 0, 2), box(49, 27, 61.2, 40))
RADIO_ARM = cut(RADIO, [(59, 57), (66, 54), (68, 52), (70, 50), (70, 44), (76, 36), (79, 36), (79, 48), (75, 55), (68, 61), (62, 63), (58, 62)])
RADIO_HAND = cut(RADIO, [(66.5, 53), (69, 50), (70, 44), (76, 36), (79, 36), (79, 48), (75, 55), (69, 57)])
BOW_ARM = cut(DRAWN, [(64, 42), (74, 43), (81, 43), (84, 46), (84, 51), (74, 51), (64, 50)])
STAVE = cut(DRAWN, [(72.5, 22), (80, 22), (87, 38), (87, 52), (80, 69.5), (72.5, 69.5), (80, 52), (80, 40)])
POINT = cut(DRAWN, box(86, 42, 93.5, 46.5))
GRIP = (83, 46)
STRING, SHAFT = (168, 164, 146, 255), (88, 74, 56, 255)


def bow(at, degrees, tall, pull, arrow):
    """The bow held at `at`, pointing `degrees` clockwise from the right; its string drawn back by `pull`."""
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    spot = lambda x, y: (at[0] + x * c - y * s, at[1] + x * s + y * c)
    tips = [spot(-7.5, y * tall) for y in (-22, 22)]
    out = [line([tips[0], spot(-max(pull, 7.5), 0), tips[1]], STRING, 0.45), put(STAVE, GRIP, at, degrees, 1.0, tall)]
    if arrow:
        out += [line([spot(-pull, 0), spot(4, 0)], SHAFT, 1.1), put(POINT, (86, 44.4), spot(3, 0), degrees)]
    return out


# --- facing right
SIDE = lying(1)
S_BODY = put(cut(SIDE, [(14, 30), (62, 30), (62, 48), (64, 52), (64, 59.5), (14, 66)]))
S_SHOULDER = (57.5, 55)


def side_head(dx=0):
    return put(HEAD, (54, 44), (59 + dx, 52), 0, 0.94, 0.94)


def side_gun(kick, radio):
    s = (S_SHOULDER[0] - kick, S_SHOULDER[1])
    far = [put(RADIO_ARM, (62, 61), (68 - kick, 57))] if radio else []
    return stack(*far, S_BODY, side_head(-kick), put(GUN_ARM if radio else BOTH_ARMS, SHOULDER, s, -5 * kick))


def side_bow(drawn):
    grip = (84, 55) if drawn else (81, 59)
    arm = put(BOW_ARM, (64, 46), (64, 55), math.degrees(math.atan2(grip[1] - 55, grip[0] - 64)))
    near = put(cut(cell(bows, 2, 1), [(41, 42), (55, 42), (58, 44), (58, 48), (41, 50)]), (43, 46), (56, 56), 4)
    return stack(*bow(grip, 0 if drawn else 12, 0.62, 18 if drawn else 0, drawn), S_BODY, arm, side_head(), near)


def side_radio():
    return stack(S_BODY, side_head(), put(RADIO_ARM, (60, 60), (62, 59), 8), put(cut(GUN, box(48, 46, 59, 54.6)), SHOULDER, S_SHOULDER, 20))


# --- facing down, and up (the same upside down, his hair where his face was)
FRONT = lying(0)
MID = 54.0
F_BODY = put(cut(FRONT, [(36, 24), (74, 24), (74, 48), (66, 54), (62, 59), (47, 59), (43, 54), (36, 48)]))
F_ARM = cut(FRONT, [(35, 48), (47, 46), (46, 56), (45, 58.5), (52, 62.3), (51.5, 67.5), (47, 67), (35, 62)])
F_SLEEVE = cut(FRONT, [(35, 48), (47, 46), (46, 56), (45, 58.5), (48, 60.3), (47, 67), (35, 62)])


def front(up, left=0.0, right=0.0, under=(), over=(), glove=False):
    """His body and his arms folded in front of him, turned in by so many degrees (None: that arm is elsewhere; glove: that hand is with the scanner), with what lies under and over
    them. Facing up it is all turned upside down, with the back of his head."""
    arm = [put(F_ARM, (43, 49), (43, 49), -left)] if left is not None else []
    arm += [put(F_SLEEVE if glove else F_ARM, (43, 49), (2 * MID - 43, 49), right, -1.0)] if right is not None else []
    im = stack(F_BODY, *under, *arm, *over)
    if not up:
        return im
    return stack(put(premul(im.transpose(Image.Transpose.FLIP_TOP_BOTTOM))), put(HAIR, (55, 34), (MID, H - 53), 0, 1.0, 1.05))


def front_gun(up, kick, radio):
    gun = put(PISTOL, (76, 46), (MID, 62 - 2 * kick), 90)
    if radio:
        return front(up, 9 + 3 * kick, -26, [gun], [put(RADIO_HAND, (71, 53), (65.5, 66), 110, 0.9, 0.9)], True)
    return front(up, 9 + 3 * kick, 9 + 3 * kick, [gun])


def front_bow(up, drawn):
    grip = (62, 74 if drawn else 72)
    arm = put(BOW_ARM, (64, 46), (63, 53), 90)
    return front(up, 14 if drawn else 0, None, [arm, *bow(grip, 90, 0.8, 14 if drawn else 0, drawn)])


def front_radio(up):
    return front(up, 0, 0, (), [put(RADIO_HAND, (71, 53), (58.5, 64.5), 140, 0.9, 0.9)], True)


def standing(kick):
    """Facing right on his feet: his right arm with the revolver, and his left hand holding the scanner up beyond it, its elbow behind him."""
    gun = cell(arms, kick, 1)
    # (without the sleeve of his left arm, which reached for the revolver)
    far = [(66.2, 42), (72, 42), (75.4, 45.6), (70, 48.6), (66.2, 48.6)] if not kick else [(66, 40), (71, 38), (75, 43.4), (70, 47), (66, 48)]
    return stack(put(RADIO_ARM, (62, 61), (62 - kick, 53)), put(cut(gun, box(0, 0, W, H), drop=[far])))


rows = [
    [front_gun(up, 0, False), front_gun(up, 1, False), front_bow(up, False), front_bow(up, True), front_gun(up, 0, True), front_gun(up, 1, True), front_radio(up)]
    for up in (False, True)
]
rows.insert(1, [side_gun(0, False), side_gun(1, False), side_bow(False), side_bow(True), side_gun(0, True), side_gun(1, True), side_radio()])
out = Image.new('RGBA', (W * 7, H * 3))
for r, row in enumerate(rows):
    for c, im in enumerate(row):
        out.paste(im, (c * W, r * H))
out.save(D + 'spy_prone.png', optimize=True)
for k in (0, 1):
    arms.paste(standing(k), ((9 + k) * W, H))
arms.save(D + 'spy_arms.png', optimize=True)

if len(sys.argv) > 1:
    look = Image.new('RGBA', (W * 7, H * 4), (112, 140, 84, 255))
    look.alpha_composite(out)
    walk = Image.open(D + 'spy_walk.png')
    for c in range(9):
        r = c // 3
        if c % 3 < 2 and r < 3:
            x = (c - r) * W
            look.alpha_composite(walk.crop((16 * 84, r * 3 * 68 + 68, 17 * 84, r * 3 * 68 + 136)), (x + 24, 3 * H + 24))
            look.alpha_composite(arms.crop(((9 + c % 3) * W, H, (10 + c % 3) * W, 2 * H)), (x, 3 * H))
    look.convert('RGB').resize((look.width * 3, look.height * 3), Image.Resampling.LANCZOS).save(sys.argv[1].rstrip('/') + '/spy-prone.png')
