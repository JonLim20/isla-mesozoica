# Builds the spy's walking, running and crouch-walking frames out of Dr. Lim's own stills: the body and the weapon are cut
# from each still, one leg is cut out too, and the legs are posed step by step under the body.
#   python3 tools/walk_frames.py [folder for a picture and a clip to look at]
# Reads assets/sprites/spy.png (rows: standing, running, crouching; columns: facing down, right, up) and writes
# assets/sprites/spy_walk.png: 9 rows (walk, run, crouch, each facing down, right, up) of 16 frames of two steps, legs only,
# in the 17th column the legs standing still, and in the 18th the body with the rifle that goes on them. The game puts body and
# legs together (`draw_man`, which must sway the body as `head_on` and `sideways` do here); tools/arm_frames.py makes the other bodies.
import math
import sys
import numpy as np
from PIL import Image

CW, CH, K, N = 84, 68, 4, 16
S = Image.open('assets/sprites/spy.png').convert('RGBA')


def cell(row, col):
    return np.array(S.crop((col * CW, row * CH, (col + 1) * CW, (row + 1) * CH)))


def keep(a, f):
    y, x = np.mgrid[0:CH, 0:CW]
    b = a.copy()
    b[~f(x, y)] = 0
    return Image.fromarray(b)


def piece(a, x0, y0, x1, y1):
    return keep(a, lambda x, y: (x >= x0) & (x < x1) & (y >= y0) & (y < y1))


def big(im):
    # (premultiplied, so that the edges don't darken)
    a = np.array(im).astype(np.float32)
    a[..., :3] *= a[..., 3:] / 255
    return Image.fromarray(a.round().astype(np.uint8)).resize((CW * K, CH * K), Image.Resampling.BICUBIC)


def placed(im, pivot, to, angle=0.0, sx=1.0, sy=1.0, dim=1.0):
    """`im` (big) with its point `pivot` put at `to`, turned by `angle` (clockwise on the screen) and stretched."""
    c, s = math.cos(angle), math.sin(angle)
    px, py, tx, ty = (v * K for v in (*pivot, *to))
    m = (c / sx, s / sx, px - (c * tx + s * ty) / sx, -s / sy, c / sy, py - (-s * tx + c * ty) / sy)
    out = im.transform(im.size, Image.Transform.AFFINE, m, Image.Resampling.BICUBIC)
    if dim < 1.0:
        a = np.array(out).astype(np.float32)
        a[..., :3] *= dim
        out = Image.fromarray(a.astype(np.uint8))
    return out


def stack(layers):
    out = np.zeros((CH * K, CW * K, 4), np.float32)
    for im in layers:
        a = np.array(im).astype(np.float32)
        out = a + out * (1 - a[..., 3:] / 255)
    im = Image.fromarray(out.clip(0, 255).round().astype(np.uint8)).resize((CW, CH), Image.Resampling.BOX)
    a = np.array(im).astype(np.float32)
    a[..., :3] = np.where(a[..., 3:] > 0, a[..., :3] * 255 / np.maximum(a[..., 3:], 1), 0)
    return Image.fromarray(a.clip(0, 255).round().astype(np.uint8))


def beside(x0, y0, x1, y1, w):
    """Within w of the line from (x0, y0) to (x1, y1): the rifle hanging over the legs."""
    l = math.hypot(x1 - x0, y1 - y0)
    return lambda x, y: (abs((x - x0) * (y1 - y0) - (y - y0) * (x1 - x0)) / l < w) & (x > x0) & (x < x1 + 3)


stand, run, low = 0, 1, 2
front = [cell(r, 0) for r in range(3)]
side = [cell(r, 1) for r in range(3)]
back = [cell(r, 2) for r in range(3)]
guns = [beside(38, 32, 60, 60, 2.2), beside(36, 28, 60, 51, 2.6), beside(38, 33, 60, 57, 2.4)]
BODY = {
    'down': [big(keep(front[0], lambda x, y: (y < 41) | guns[0](x, y) | ((x > 46) & (x < 54) & (y < 45)))),
             big(keep(front[1], lambda x, y: (y < 40) | guns[1](x, y))),
             big(keep(front[2], lambda x, y: (y < 42) | guns[2](x, y)))],
    'side': [big(keep(side[0], lambda x, y: (y < 40) & ~((x > 35) & (y > 37) & (x < 45)))),
             big(keep(side[1], lambda x, y: (y < 40) | (x > 45) & (y < 47))),
             big(keep(side[2], lambda x, y: (y < 35) | (x > 27) & (x < 37) & (y < 43) | (x > 45) & (y < 39)))],
    'up': [big(keep(back[0], lambda x, y: (y < 41) | (y < 44) & ((x < 31) | (x > 50)))), big(keep(back[1], lambda x, y: (y < 41) | (y < 44) & ((x < 31) | (x > 50)))), big(keep(back[2], lambda x, y: y < 42))],
}
LEG_DOWN = big(piece(front[1], 43, 40, 50, 64))
LEG_UP = big(piece(back[0], 32, 40, 39, 64))
THIGH = big(piece(side[0], 24, 39, 36, 51))
SHIN = big(piece(side[0], 23, 49, 36, 62))


def head_on(way, kind, phase, still, whole=False):
    """Seen from the front or behind: the leg swinging through is foreshortened and lifted, the other is planted."""
    leg, x0 = (LEG_DOWN, 46.3) if way == 'down' else (LEG_UP, 35.5)
    lift, sway, bob = [(0.36, 0.7, 1.0), (0.48, 1.0, 1.7), (0.30, 0.6, 0.8)][kind]
    length, hip = [(1.0, 39.0), (1.0, 39.0), (0.80, 41.5)][kind]
    if still:
        lift = sway = bob = 0.0
    s = math.sin(phase)
    up = bob * (abs(s) - 0.4)
    legs = []
    for m, k in ((-1, s), (1, -s)):
        short = lift * max(0.0, k) ** 0.8 if k > 0 else 0.0
        x = 40.9 + m * [5.6, 5.0, 6.2][kind] + sway * s * 0.4
        # (a mirrored leg for the other side)
        flip = (m < 0) == (way == 'down')
        legs.append((k, placed(leg, (x0, 40.0), (x, hip - up), 0.0, -1.0 if flip else 1.0, length * (1.0 - short), 1.0 if k <= 0 else 1.0 - 0.18 * k)))
    legs.sort(key=lambda l: -l[0])
    body = placed(BODY[way][kind], (41, 40), (41 + sway * s, 40 - up), math.radians(1.3) * s * (0 if still else 1))
    return stack([legs[0][1], legs[1][1]] + [body] * whole)


def sideways(kind, phase, still, whole=False):
    """Seen from the side: hip and knee."""
    swing, bend, base, crook, bob = [(33, 46, -3, 5, 1.2), (48, 78, -8, 14, 2.0), (22, 34, -40, 62, 0.8)][kind]
    hip = [(31.5, 40.0), (33.0, 41.0), (31.0, 39.5)][kind]
    scale = [1.0, 1.02, 0.98][kind]
    if still:
        phase, swing, bend, bob = 0.6, [15, 15, 14][kind], 8, 0.0
    up = bob * (abs(math.cos(phase)) * -1 + 0.6)
    layers = []
    for far in (True, False):
        p = phase + (math.pi if far else 0.0)
        # (forwards is to the right: a turn against the clock)
        thigh = math.radians(base - swing * math.sin(p))
        # (the knee folds as the leg comes through)
        knee = math.radians(crook + bend * max(0.0, math.cos(p)) ** 1.3)
        h = (hip[0] + (1.0 if far else 0.0), hip[1] - up)
        l = 10.0 * scale
        kn = (h[0] - math.sin(thigh) * l, h[1] + math.cos(thigh) * l)
        d = 0.72 if far else 1.0
        layers.append(placed(SHIN, (30.0, 50.0), kn, thigh + knee, scale, scale, d))
        layers.append(placed(THIGH, (31.0, 40.0), h, thigh, scale, scale, d))
    body = placed(BODY['side'][kind], (32, 40), (32, 40 - up), math.radians(1.0) * math.sin(2 * phase) * (0 if still else 1))
    return stack(layers + [body] * whole)


def frame(kind, way, f, whole=False):
    still, phase = f == N, f / N * math.tau
    return sideways(kind, phase, still, whole) if way == 'side' else head_on(way, kind, phase, still, whole)


WAYS = ('down', 'side', 'up')
sheet = Image.new('RGBA', (CW * (N + 2), CH * 9))
for r in range(9):
    for f in range(N + 1):
        sheet.paste(frame(r // 3, WAYS[r % 3], f), (f * CW, r * CH))
    sheet.paste(stack([BODY[WAYS[r % 3]][r // 3]]), ((N + 1) * CW, r * CH))
sheet.save('assets/sprites/spy_walk.png', optimize=True)

if len(sys.argv) > 1:
    out = sys.argv[1].rstrip('/')
    clip = []
    for f in range(N):
        g = Image.new('RGBA', (CW * 3, CH * 3), (112, 140, 84, 255))
        for r in range(9):
            g.alpha_composite(frame(r // 3, WAYS[r % 3], f, True), (r % 3 * CW, r // 3 * CH))
        clip.append(g.convert('RGB').resize((CW * 9, CH * 9), Image.Resampling.LANCZOS))
    clip[0].save(out + '/spy-walking.gif', save_all=True, append_images=clip[1:], duration=55, loop=0)
