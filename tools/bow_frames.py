# Builds the spy's upper body with the bow, the bow for the toolbar, and the River Reeds, out of Dr. Lim's sheets.
#   python3 tools/bow_frames.py <the bow sheet> <the action sheet of tools/arm_frames.py> <the reeds> [folder for a picture to look at]
# Writes assets/sprites/spy_bow.png: 5 columns (lowered, crouched shot, standing aim, full draw, strafing shot: the sheet's four candidates)
# by 3 rows (facing down, right, up), cells as in spy_arms.png (112 x 104, his hip at (56, 64)); below them the bow for the toolbar at
# (0, 312), 72 x 108, and the reeds at (112, 312), 81 x 90. Facing up the sheet shows no bow: its tips are the crouched candidate's.
import sys
import numpy as np
from PIL import Image, ImageDraw

W, H, SHRINK = 336, 312, 3
HIP = (168, 192)
LARGE, SMALL = 0.52, 2.65


def opened(path, least):
    """A sheet without its soft halo."""
    a = np.array(Image.open(path).convert('RGBA'))
    a[a[..., 3] <= least] = 0
    return Image.fromarray(a)


sheet, action = opened(sys.argv[1], 150), opened(sys.argv[2], 205)


def premul(im):
    a = np.array(im).astype(np.float32)
    a[..., :3] *= a[..., 3:] / 255
    return Image.fromarray(a.round().astype(np.uint8))


def plain(im):
    a = np.array(im).astype(np.float32)
    a[..., :3] = np.where(a[..., 3:] > 0, a[..., :3] * 255 / np.maximum(a[..., 3:], 1), 0)
    return Image.fromarray(a.clip(0, 255).round().astype(np.uint8))


def cut(src, areas=(), strips=()):
    """What lies inside the outlines `areas` (two points: a box) and along the lines `strips` (width, points)."""
    k = 4
    x0, y0 = [int(min(p[i] for s in list(areas) + [q for _, q in strips] for p in s)) - 4 for i in (0, 1)]
    x1, y1 = [int(max(p[i] for s in list(areas) + [q for _, q in strips] for p in s)) + 5 for i in (0, 1)]
    mask = Image.new('L', ((x1 - x0) * k, (y1 - y0) * k))
    d = ImageDraw.Draw(mask)
    at = lambda s: [((x - x0) * k, (y - y0) * k) for x, y in s]
    for s in areas:
        d.rectangle(at(s), fill=255) if len(s) == 2 else d.polygon(at(s), fill=255)
    for w, s in strips:
        d.line(at(s), fill=255, width=round(w * k), joint='curve')
    a = np.array(src.crop((x0, y0, x1, y1)))
    a[..., 3] = (a[..., 3] * (np.array(mask.resize((x1 - x0, y1 - y0), Image.Resampling.BOX)) / 255.0)).astype(np.uint8)
    return premul(Image.fromarray(a)), (x0, y0)


def put(piece, point, to, scale, degrees=0.0, flip=False):
    """The piece on a canvas, its place `point` (on the sheet) at `to`, turned clockwise."""
    im, (x0, y0) = piece
    c, s = np.cos(np.radians(degrees)) / scale, np.sin(np.radians(degrees)) / scale
    v = -1 if flip else 1
    m = (c, s, point[0] - x0 - (c * to[0] + s * to[1]), -s * v, c * v, point[1] - y0 - v * (-s * to[0] + c * to[1]))
    return im.transform((W, H), Image.Transform.AFFINE, m, Image.Resampling.BICUBIC)


def cell(*layers):
    out = Image.new('RGBA', (W, H))
    base = np.array(out).astype(np.float32)
    for im in layers:
        a = np.array(im).astype(np.float32)
        base = a + base * (1 - a[..., 3:] / 255)
    return plain(Image.fromarray(base.clip(0, 255).round().astype(np.uint8)).resize((W // SHRINK, H // SHRINK), Image.Resampling.BOX))


def rel(hip, pts):
    return [(hip[0] + x, hip[1] + y) for x, y in pts]


# facing down: the large drawings
def front(hip, areas, strips):
    return cell(put(cut(sheet, areas, strips), hip, HIP, LARGE))


BOW_LOW = (((607, 478), (640, 472), (700, 476), (750, 456), (780, 443), (812, 423), (838, 385), (868, 372), (872, 382), (850, 400), (830, 442), (800, 459), (760, 479), (736, 486), (736, 508), (714, 506), (714, 488), (690, 498), (618, 492)),)
crouch = front((717, 387), [((606, 220), (800, 389)), ((750, 385), (797, 385), (797, 440), (784, 482), (754, 482), (755, 420)), ((655, 385), (712, 385), (718, 412), (700, 412), (690, 398)), *BOW_LOW],
               [(4, ((695, 385), (790, 516))), (13, ((788, 513), (808, 540))), (3.5, ((626, 474), (755, 427))), (3.5, ((788, 411), (850, 387)))])
stand = front((139, 370), [((25, 165), (285, 374)), ((222, 372), (250, 372), (247, 395), (228, 425), (203, 455), (190, 465), (182, 457), (195, 430), (215, 402))], [(3.5, ((158, 370), (191.5, 447)))])
full = front((417, 370), [((305, 165), (577, 374)), ((508, 370), (546, 370), (530, 400), (527, 418), (516, 418), (513, 402), (497, 425), (480, 440), (471, 462), (463, 452), (477, 430), (498, 400))], [(3.5, ((436, 369), (475, 440)))])
strafe = front((983, 370), [((877, 165), (1133, 374)), ((1066, 370), (1096, 370), (1094, 395), (1092, 426), (1078, 426), (1074, 407), (1056, 430), (1045, 447), (1036, 466), (1028, 460), (1035, 438), (1058, 410))], [(3.5, ((1009, 371), (1035, 443)))])

# facing right: the small ones, with the head of the action sheet, which has his visor
HEAD = cut(action, [((1046, 1405), (1088, 1405), (1088, 1449), (1080, 1460), (1066, 1457), (1056, 1449), (1046, 1440))])
HEAD_AT = (1066, 1432)


def side(hip, head, areas=(), strips=()):
    """`hip` and `head` (the middle of it) on the sheet."""
    to = tuple(HIP[i] + (head[i] - hip[i]) * SMALL for i in (0, 1))
    return cell(put(cut(sheet, areas, strips), hip, HIP, SMALL), put(HEAD, HEAD_AT, to, 0.98))


def drawn(hip, head):
    return side(hip, head, [rel(hip, ((-19, -40), (12, 2))), rel(hip, ((11, -50), (42, -6))), rel(hip, ((17, -7), (42, 11)))], [(1.6, rel(hip, ((11, -7), (18, 4))))])


sides = [
    side((682, 721), (691, 692), [((666, 684), (704, 723)), ((700, 700), (712, 726))], [(3, ((687, 730), (700, 730.5), (707, 726), (712, 719), (718, 703))), (3, ((704, 721), (719, 732))), (1.6, ((704, 711), (717, 703)))]),
    side((802, 719), (811, 691), [((786, 684), (822, 721)), ((818, 698), (836, 722))], [(3, ((808, 728.5), (824, 725), (832, 718), (836.5, 706), (837.5, 696))), (3, ((831, 717), (846, 725))), (1.6, ((825, 706), (836, 698)))]),
    drawn((111, 716), (113, 686)), drawn((394, 716), (397, 686)), drawn((1080, 716), (1082, 686)),
]

# facing up: the small ones, the tips of the bow showing past him
TIPS = cut(sheet, BOW_LOW)


def back(hip, up, wide=()):
    body = put(cut(sheet, [rel(hip, ((-20, -42), (21, 2))), *[rel(hip, w) for w in wide]]), hip, HIP, SMALL)
    return cell(put(TIPS, (747, 458), (HIP[0], HIP[1] - up), LARGE, -23, flip=True), body)


HANDS = [((-20, 0), (-10, 9)), ((10, 0), (20, 9))]
backs = [back((175, 716), 36, HANDS), back((461, 716), 64), back((461, 716), 90), back((461, 716), 94), back((1031, 716), 90)]

# the bow alone: the full draw's, with its own wrapping laid where his hand was
Z = 2
bow = cut(sheet, [((490, 175), (512, 175), (524, 232), (546, 250), (544, 290), (545, 341), (524, 341), (524, 300), (514, 285), (508, 250), (490, 212)),
                  ((509, 374), (532, 374), (530, 418), (516, 418), (512, 404), (480, 442), (472, 462), (463, 452), (477, 428), (498, 400))])
wrap = cut(sheet, [((524, 311), (545, 311), (545, 339), (524, 339))])
icon = Image.new('RGBA', (110 * Z, 300 * Z))


def lay(piece, dx=0, dy=0, degrees=0):
    im, (x0, y0) = piece
    im = im.resize((im.width * Z, im.height * Z), Image.Resampling.BICUBIC).rotate(degrees, Image.Resampling.BICUBIC, expand=True)
    icon.alpha_composite(plain(im), (round((x0 - 455 + dx) * Z), round((y0 - 170 + dy) * Z)))


lay(wrap, -5, 38, -12)
lay(wrap, -1, 20, -5)
lay(bow)
ink = ImageDraw.Draw(icon)
ink.line([((x - 455) * Z, (y - 170) * Z) for x, y in ((499, 200), (473, 440))], fill=(206, 196, 170, 255), width=2 * Z)
icon = premul(icon.crop(icon.getbbox()))
icon.thumbnail((72, 108), Image.Resampling.LANCZOS)
icon = plain(icon)

# the reeds: his drawing is in blocks of about 8.2 dots; one dot for each here
reeds = np.array(Image.open(sys.argv[3]).convert('RGBA'))
ys, xs = np.nonzero(reeds[..., 3] > 200)
reeds = Image.fromarray(reeds).crop((xs.min(), ys.min(), xs.max() + 1, ys.max() + 1))
reeds = plain(premul(reeds).resize((81, 90), Image.Resampling.BOX))

rows = [[crouch, crouch, stand, full, strafe], sides, backs]
CW, CH = W // SHRINK, H // SHRINK
out = Image.new('RGBA', (CW * 5, CH * 3 + 108))
for r, row in enumerate(rows):
    for c, im in enumerate(row):
        out.paste(im, (c * CW, r * CH))
out.paste(icon, ((72 - icon.width) // 2, 312 + (108 - icon.height) // 2))
out.paste(reeds, (112, 312))
out.save('assets/sprites/spy_bow.png', optimize=True)

if len(sys.argv) > 4:
    walk = Image.open('assets/sprites/spy_walk.png')
    ground = Image.new('RGBA', out.size, (112, 140, 84, 255))
    for r in range(3):
        for c in range(5):
            y = (r + 6 if c < 2 else r) * 68
            ground.alpha_composite(walk.crop((16 * 84, y, 17 * 84, y + 68)), (c * CW + 56 - (41, 32, 41)[r], r * CH + 64 - 40))
    ground.alpha_composite(out)
    ground.convert('RGB').resize((out.width * 3, out.height * 3), Image.Resampling.LANCZOS).save(sys.argv[4].rstrip('/') + '/spy-bow.png')
