# Cuts the broken portal out of Jon's picture of it (assets/sprites/source/portal.jpg, broken on the left, repaired on the right).
#   python3 tools/cut_portal.py
# Writes assets/sprites/portal.png: on the left the whole of it; on the right only the arch and its pillars, which the game
# draws again over whatever stands behind them. `Portal` in src/ruins.rs has the sizes.
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as nd

BOX = (26, 128, 646, 712)  # the broken one, in the picture
a = np.array(Image.open('assets/sprites/source/portal.jpg').convert('RGB').crop(BOX)).astype(int)
r, g, b = a[..., 0], a[..., 1], a[..., 2]
# the backdrop is dark blue-green with a faint grid; the drawing's own darks are neutral or green
paper = (b - r >= 5) & (b >= g - 1) & (r < 34) & (g < 58)
paper = nd.binary_opening(paper, iterations=1)
label, n = nd.label(paper)
sizes = nd.sum(paper, label, range(1, n + 1))
out = np.isin(label, 1 + np.nonzero(sizes > 150)[0])
out = nd.binary_dilation(out, iterations=1) & (a.sum(-1) < 150)
solid = ~out
# (specks of the grid left behind)
label, n = nd.label(solid)
sizes = nd.sum(solid, label, range(1, n + 1))
solid = np.isin(label, 1 + np.nonzero(sizes > 150)[0])
whole = np.dstack([a, solid * 255]).astype(np.uint8)

# the arch with its hanging vines, and the two pillars down to their feet
over = Image.new('L', (whole.shape[1], whole.shape[0]))
draw = ImageDraw.Draw(over)
draw.rectangle((0, 0, 619, 250), fill=255)
draw.rectangle((95, 250, 207, 425), fill=255)
draw.polygon([(413, 250), (527, 250), (527, 378), (501, 382), (501, 425), (413, 425)], fill=255)
arch = whole.copy()
arch[..., 3] = np.minimum(arch[..., 3], np.array(over))


def half(im):
    """Half the size, without the backdrop's colour bleeding into the edges."""
    im = im.astype(float)
    im[..., :3] *= im[..., 3:] / 255
    im = im.reshape(im.shape[0] // 2, 2, im.shape[1] // 2, 2, 4).mean((1, 3))
    im[..., :3] /= np.maximum(im[..., 3:], 1) / 255
    return im.round().clip(0, 255).astype(np.uint8)


Image.fromarray(np.hstack([half(whole), half(arch)])).save('assets/sprites/portal.png')

# ---- The repaired and operational one, on the right of the picture (Jon, 31 Dec 2026): the Poacher's last egg brings it to life.
# Writes assets/sprites/portal_on.png, at the same scale: the whole of it; its arch, pillars and vortex, to go over what stands behind;
# and only what shines (runes, crystals, lightning, cables), to go over the dark. And portal_rim.txt: how far the edge of the vortex is
# from its middle, all the way round, as the game turns the vortex within it (`portal_on` in src/ruins_art.rs).
BOX = (697, 96, 1317, 712)  # (32 taller than the broken one, for its keystone and its glow)
MID = (1008 - BOX[0], 388 - BOX[1])
a = np.array(Image.open('assets/sprites/source/portal.jpg').convert('RGB').crop(BOX)).astype(int)
r, g, b = a[..., 0], a[..., 1], a[..., 2]
H, W = r.shape
yy, xx = np.mgrid[:H, :W]
# the vortex: all that is teal inside the arch, without the lightning that leaves it over the steps
teal = (np.minimum(g, b) - r > 14) & (yy < 436) & (yy > 120) & (abs(xx - MID[0]) < 124)
teal = nd.binary_opening(teal, iterations=5)
label, n = nd.label(teal)
hole = nd.binary_fill_holes(nd.binary_closing(label == label[MID[1], MID[0]], iterations=6))
SIDES = 96
rim = []
for k in range(SIDES):
    t = k / SIDES * 2 * np.pi
    d = np.arange(0, 220)
    x, y = (MID[0] + np.cos(t) * d).astype(int), (MID[1] + np.sin(t) * d).astype(int)
    rim.append(d[hole[y, x]].max())
rim = nd.median_filter(np.array(rim, float), 5, mode='wrap')
# the backdrop, with the halo of the glow on it: whatever is dark and bluish and hangs together with the edge of the picture
paper = (b - r >= 5) & (b >= g - 4) & (r < 34) & (a.sum(-1) < 215)
paper = nd.binary_opening(paper, iterations=1)
label, n = nd.label(paper)
edge = set(np.unique(np.concatenate([label[0], label[:, 0], label[:, -1], label[-1]]))) - {0}
out = np.isin(label, list(edge)) & ~hole
out = nd.binary_dilation(out, iterations=2) & (a.sum(-1) < 235) & (b - r > 0)
solid = ~out
label, n = nd.label(solid)
solid = label == 1 + np.argmax(nd.sum(solid, label, range(1, n + 1)))
whole = np.dstack([a, solid * 255]).astype(np.uint8)
over = Image.new('L', (W, H))
draw = ImageDraw.Draw(over)
draw.rectangle((85, 0, 535, 282), fill=255)
draw.rectangle((95, 282, 525, 432), fill=255)
arch = whole.copy()
arch[..., 3] = np.minimum(arch[..., 3], np.array(over))
shine = np.clip((np.minimum(g, b) - r - 34) / 60, 0, 1) * solid * ~nd.binary_dilation(hole, iterations=2)
light = np.dstack([a, shine * 255]).astype(np.uint8)
Image.fromarray(np.hstack([half(whole), half(arch), half(light)])).save('assets/sprites/portal_on.png', optimize=True)
# (in half-size pixels: the middle, then the edge)
open('assets/sprites/portal_rim.txt', 'w').write(' '.join(f'{v / 2:.1f}' for v in [*MID, *rim]) + '\n')
