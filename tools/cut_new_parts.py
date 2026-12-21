#!/usr/bin/env python3
"""Cut Jon's wave 2/3 dinosaur sheet (assets/sprites/source/new_species_parts.png) into a parts sheet the
game reads (assets/sprites/dino_parts_new.png + dino_parts_new.txt), the same layout as dino_parts.txt:
one line per part, `row col x y w h meanRGB`. Rows 12-18 are the sheet's species in order (Triceratops,
Stegosaurus, Pachycephalosaurus, Struthiomimus, Carnotaurus, Deinosuchus, Protoceratops); columns 0-3 heads,
4-7 torsos, 16-19 tails (the sheet has no limbs). The pixels are copied unchanged.

A ninth value, `bodyw`, is added for the torsos of Deinosuchus (drawn with its sprawled legs) and
Stegosaurus (plates): the share of the cell's width that is body alone, measured at the waist (the
narrowest row between 35% and 70% of the way down, between the fore and hind legs). The game starts the
tail at that width instead of the width where the tail leaves the torso, which there is the leg span
(plan section 8).

Run: python3 tools/cut_new_parts.py   (needs Pillow and numpy)
"""
import os
import sys

import numpy as np
from PIL import Image

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SRC = os.path.join(ROOT, "assets/sprites/source/new_species_parts.png")
OUT_PNG = os.path.join(ROOT, "assets/sprites/dino_parts_new.png")
OUT_TXT = os.path.join(ROOT, "assets/sprites/dino_parts_new.txt")
NAMES = ["Triceratops", "Stegosaurus", "Pachycephalosaurus", "Struthiomimus", "Carnotaurus", "Deinosuchus", "Protoceratops"]
FIRST_ROW = 12
COLS = [0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19]
LEFT = 190  # the species labels are left of this
# torsos drawn with legs (Deinosuchus) or plates (Stegosaurus) standing out: these get a bodyw
BODYW_ROWS = (13, 17)


def runs(mask):
    out, start = [], None
    for i, v in enumerate(mask):
        if v and start is None:
            start = i
        elif not v and start is not None:
            out.append((start, i))
            start = None
    if start is not None:
        out.append((start, len(mask)))
    return out


def main():
    im = np.array(Image.open(SRC).convert("RGBA"))
    alpha = im[:, :, 3]
    solid = alpha > 20
    # species bands (the first band is the column headings)
    bands = [b for b in runs(solid[:, LEFT:].any(1)) if b[1] - b[0] > 40]
    if len(bands) != len(NAMES):
        sys.exit(f"expected {len(NAMES)} rows of parts, found {len(bands)}")
    parts = []
    for r, (y0, y1) in enumerate(bands):
        xs = [(a + LEFT, b + LEFT) for a, b in runs(solid[y0:y1, LEFT:].any(0))]
        if len(xs) != len(COLS):
            sys.exit(f"{NAMES[r]}: expected {len(COLS)} parts, found {len(xs)}")
        for c, (x0, x1) in zip(COLS, xs):
            ys = runs(solid[y0:y1, x0:x1].any(1))
            py0, py1 = y0 + ys[0][0], y0 + ys[-1][1]
            parts.append((FIRST_ROW + r, c, x0, py0, x1 - x0, py1 - py0))
    # pack: one sheet row per species, 2 px apart
    pad = 2
    width = max(sum(p[4] + pad for p in parts if p[0] == row) for row in range(FIRST_ROW, FIRST_ROW + len(NAMES))) + pad
    heights = [max(p[5] for p in parts if p[0] == row) for row in range(FIRST_ROW, FIRST_ROW + len(NAMES))]
    height = sum(h + pad for h in heights) + pad
    sheet = np.zeros((height, width, 4), np.uint8)
    lines = [
        "# Jon's wave 2/3 dinosaur parts (cut from assets/sprites/source/new_species_parts.png by tools/cut_new_parts.py)",
        "# row col x y w h meanRGB [bodyw]  (rows 12-18: " + ", ".join(NAMES) + "; cols 0-3 heads, 4-7 torsos, 16-19 tails; no limbs)",
        "# bodyw (torsos only): share of the cell width that is body, not legs or plates, where the tail leaves it",
    ]
    oy = pad
    for ri, row in enumerate(range(FIRST_ROW, FIRST_ROW + len(NAMES))):
        ox = pad
        for (_, c, x, y, w, h) in [p for p in parts if p[0] == row]:
            cell = im[y:y + h, x:x + w]
            sheet[oy:oy + h, ox:ox + w] = cell
            m = cell[:, :, 3] > 90
            mean = cell[m][:, :3].mean(0).astype(int) if m.any() else np.array([128, 128, 128])
            line = f"{row} {c} {ox} {oy} {w} {h} {mean[0]:02x}{mean[1]:02x}{mean[2]:02x}"
            if 4 <= c <= 7 and row in BODYW_ROWS:
                widths = [int(np.ptp(m[yy].nonzero()[0]) + 1) if m[yy].any() else 0 for yy in range(h)]
                waist = min(widths[int(h * 0.35):int(h * 0.7)])
                line += f" {waist / w:.3f}"
            lines.append(line)
            ox += w + pad
        oy += heights[ri] + pad
    Image.fromarray(sheet).save(OUT_PNG)
    with open(OUT_TXT, "w") as f:
        f.write("\n".join(lines) + "\n")
    print(f"{len(parts)} parts -> {OUT_PNG} ({width}x{height})")


if __name__ == "__main__":
    main()
