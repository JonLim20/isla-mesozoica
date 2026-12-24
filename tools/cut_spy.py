# Cuts the spy's sprites, his portrait and the tools' pictures out of Dr. Lim's sheets.
#   python3 tools/cut_spy.py <folder with the three sheets>
# Writes assets/sprites/spy.png (7 rows of 3 cells, 84 x 68: standing, running, crouching, prone, reloading, swimming,
# facing down, right, up; the game mirrors "right" for "left"; and three stills of him climbing) and assets/sprites/spy_ui.png (see src/spy_ui.rs).
import sys
from collections import deque
import numpy as np
from PIL import Image

D = sys.argv[1].rstrip('/') + '/'
M = Image.open(D + 'spy-movement-sprites.png')
P = Image.open(D + 'spy-poses-and-inventory-items.png')
L = Image.open(D + 'spy-large-art.png')


def clean(im, lo=70, keep_one=True):
    """Drops the soft halo round a drawing and anything that isn't joined to its biggest piece."""
    a = np.array(im)
    m = a[..., 3] > lo
    if keep_one:
        h, w = m.shape
        label = np.zeros((h, w), int)
        sizes = [0]
        for sy, sx in zip(*np.nonzero(m)):
            if label[sy, sx]:
                continue
            sizes.append(0)
            n = len(sizes) - 1
            label[sy, sx] = n
            q = deque([(sy, sx)])
            while q:
                y, x = q.popleft()
                sizes[n] += 1
                for dy in (-1, 0, 1):
                    for dx in (-1, 0, 1):
                        v, u = y + dy, x + dx
                        if 0 <= v < h and 0 <= u < w and m[v, u] and not label[v, u]:
                            label[v, u] = n
                            q.append((v, u))
        m &= label == int(np.argmax(sizes))
    a[~m] = 0
    return Image.fromarray(a)


CW, CH = 84, 68
FLIP = Image.Transpose.FLIP_TOP_BOTTOM
rows = [
    (P, [(41, 513, 78, 566), (94, 514, 147, 566), (157, 511, 187, 569)], False),
    (P, [(328, 511, 365, 569), (383, 512, 434, 568), (444, 509, 476, 569)], False),
    (M, [(334, 424, 371, 469), (384, 423, 434, 469), (442, 420, 471, 471)], False),
    (M, [(610, 419, 646, 468), (768, 428, 844, 452), (610, 419, 646, 468)], True),
    (M, [(175, 791, 213, 844), (229, 792, 282, 844), (291, 789, 322, 845)], False),
    (M, [(888, 790, 919, 842), (809, 803, 870, 830), (888, 790, 919, 842)], True),
    (M, [(486, 789, 513, 847), (537, 789, 564, 847), (588, 789, 615, 847)], False),
]
sheet = Image.new('RGBA', (CW * 3, CH * len(rows)))
for r, (im, boxes, flip) in enumerate(rows):
    for c, b in enumerate(boxes):
        k = clean(im.crop((b[0] - 1, b[1] - 1, b[2] + 2, b[3] + 2)))
        if flip and c == 2:
            k = k.transpose(FLIP)
        sheet.paste(k, (c * CW + (CW - k.width) // 2, r * CH + (CH - k.height) // 2))
sheet.save('assets/sprites/spy.png')

ui = Image.new('RGBA', (512, 512))


def put(im, box, x, y, w, h):
    k = clean(im.crop(box))
    k = k.crop(k.getbbox())
    s = min(w / k.width, h / k.height)
    k = k.resize((round(k.width * s), round(k.height * s)), Image.Resampling.LANCZOS)
    ui.paste(k, (x + (w - k.width) // 2, y + (h - k.height) // 2))


put(L, (240, 90, 860, 950), 0, 0, 330, 440)          # the spy, whole
face = clean(L).crop((398, 96, 618, 316)).resize((170, 170), Image.Resampling.LANCZOS)
ui.paste(face, (336, 0))                             # his portrait
put(P, (900, 665, 1108, 795), 336, 176, 128, 72)     # revolver
put(P, (30, 665, 353, 795), 336, 252, 160, 72)       # rifle (without the silencer: he has none)
put(P, (470, 648, 566, 800), 336, 328, 72, 108)      # scanner
put(P, (600, 655, 868, 805), 412, 328, 98, 72)        # machete
ui.save('assets/sprites/spy_ui.png')
