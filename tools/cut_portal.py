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
