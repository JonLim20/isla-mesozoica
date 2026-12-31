# Cuts the flint nodules out of Jon's sheet (assets/sprites/source/flint.jpg): the first four rows, which lie about in the Tales.
#   python3 tools/cut_flint.py
# Writes assets/sprites/flint.png: 21 cells of 56 x 44 (half the sheet's size), 7 to a row, each nodule in the middle of its cell. `FLINT` in src/spy_ui.rs
# has the sizes. The shadows on the sheet are left out: the game draws its own.
import numpy as np
from PIL import Image
from scipy import ndimage as nd

W, H, ACROSS = 112, 88, 7
# the top and bottom of each row on the sheet, and the middles of its pictures
ROWS = [(166, 242, (286, 401, 517, 633, 749, 866)), (280, 367, (295, 434, 575, 717, 857)),
        (402, 492, (295, 434, 575, 717, 857)), (528, 613, (295, 434, 575, 717, 857))]
sheet = np.array(Image.open('assets/sprites/source/flint.jpg').convert('RGB')).astype(int)
cells = []
for top, bottom, mids in ROWS:
    for m in mids:
        a = sheet[top:bottom, m - 57:m + 57]
        r, b = a[..., 0], a[..., 2]
        # the backdrop and the shadows are dark and bluish; the broken faces are dark too, but shut in by their pale rims
        paper = (a.sum(-1) < 215) & (b - r >= 3)
        label, _ = nd.label(paper)
        edge = set(np.unique(np.concatenate([label[0], label[-1], label[:, 0], label[:, -1]]))) - {0}
        solid = nd.binary_fill_holes(~np.isin(label, list(edge)))
        label, n = nd.label(solid)
        solid = np.isin(label, 1 + np.nonzero(nd.sum(solid, label, range(1, n + 1)) >= 14)[0])
        ys, xs = np.nonzero(solid)
        cut = np.dstack([a * solid[..., None], solid * 255])[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
        h, w = cut.shape[:2]
        assert w <= W - 2 and h <= H - 2, (top, m, w, h)
        # the colour goes on a little way past the edge, so that no dark line shows when it is drawn smaller
        cell = np.zeros((H, W, 4), int)
        y, x = (H - h) // 2, (W - w) // 2
        cell[y:y + h, x:x + w] = cut
        near = nd.distance_transform_edt(cell[..., 3] == 0, return_distances=False, return_indices=True)
        cell[..., :3] = cell[near[0], near[1], :3]
        cells.append(cell)
        print(len(cells) - 1, w, h)
out = np.vstack([np.hstack(cells[k:k + ACROSS]) for k in range(0, len(cells), ACROSS)])
# half the size, near what it is drawn at, without the empty part bleeding into the edges
full = out.astype(float)
full[..., :3] *= full[..., 3:] / 255
small = full.reshape(out.shape[0] // 2, 2, out.shape[1] // 2, 2, 4).mean((1, 3))
some = small[..., 3:] > 0
small[..., :3] = np.where(some, small[..., :3] * 255 / np.maximum(small[..., 3:], 1), out[::2, ::2, :3])
Image.fromarray(small.round().clip(0, 255).astype(np.uint8)).save('assets/sprites/flint.png', optimize=True)
