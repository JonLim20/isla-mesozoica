#!/usr/bin/env python3
"""Cut Jon's hunter killer sheet (assets/sprites/source/hunter_killer_parts.png: four heads, four bodies, four tails)
into the sheet the game reads (assets/sprites/hunter_killer.png + .txt), laid out as dino_parts.txt: `row col x y w h meanRGB`.

Row 19 is the parts, at half the size of the picture, otherwise unchanged. Row 20 is the light of its green lamps, worked
out from the same picture: the green pixels themselves and a soft halo round them, on a cell PAD wider all round than the
part's, so that it lies right when it is drawn on the same middle. Tails have no green lamps, so they have no light.

Run: python3 tools/cut_hunter_parts.py   (needs Pillow and numpy)
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SRC = os.path.join(ROOT, "assets/sprites/source/hunter_killer_parts.png")
OUT = os.path.join(ROOT, "assets/sprites/hunter_killer")
PARTS, LIGHT = 19, 20
FIRST = [0, 4, 16]  # the first column of the heads, the bodies, the tails
PAD = 48  # (in the picture's pixels)
GREEN = np.array([96, 255, 72], np.float32)


def runs(mask):
    edges = np.flatnonzero(np.diff(np.concatenate(([0], mask.astype(np.int8), [0]))))
    return list(zip(edges[::2], edges[1::2]))


def half(im):
    # (colours weighted by how solid they are, or the see-through background would bleed into the edges)
    return im.convert("RGBa").resize((round(im.width / 2), round(im.height / 2)), Image.LANCZOS).convert("RGBA")


def light(part, gain):
    """The part's green lamps alone, with their halo, on a cell PAD wider all round."""
    wide = Image.new("RGBA", (part.width + 2 * PAD, part.height + 2 * PAD))
    wide.paste(part, (PAD, PAD))
    a = np.asarray(wide).astype(np.float32)
    r, g, b, solid = (a[:, :, k] for k in range(4))
    lamp = np.clip((g - np.maximum(r, b) - 20) / 45, 0, 1) * np.clip((g - 95) / 70, 0, 1) * (solid / 255)
    if lamp.sum() < 60:
        return None
    blur = lambda s: np.asarray(Image.fromarray((lamp * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(s))).astype(np.float32) / 255
    halo = 0.85 * (1 - np.exp(-gain * (1.2 * blur(4) + 3.0 * blur(10) + 6.0 * blur(18))))
    # (fading out before the edge of the cell)
    h, w = lamp.shape
    edge = np.minimum(np.minimum.outer(np.arange(h), np.arange(w)), np.minimum.outer(np.arange(h)[::-1], np.arange(w)[::-1]))
    halo *= np.clip(edge / (PAD * 0.6), 0, 1)
    core = np.clip(blur(1) * 1.2, 0, 1)
    out = core + halo * (1 - core)
    hot = np.clip(a[:, :, :3] * 1.15 + 18, 0, 255)
    rgb = (hot * core[..., None] + GREEN * (halo * (1 - core))[..., None]) / np.maximum(out, 1e-4)[..., None]
    return Image.fromarray(np.dstack([np.clip(rgb, 0, 255), out * 255]).astype(np.uint8))


def main():
    im = Image.open(SRC).convert("RGBA")
    solid = np.asarray(im)[:, :, 3] > 20
    bands = [b for b in runs(solid.any(1)) if b[1] - b[0] > 40]
    if len(bands) != 3:
        sys.exit(f"expected heads, bodies and tails, found {len(bands)} rows")
    cells = []
    for first, (y0, y1) in zip(FIRST, bands):
        xs = [x for x in runs(solid[y0:y1].any(0)) if x[1] - x[0] > 20]
        if len(xs) != 4:
            sys.exit(f"expected 4 parts in a row, found {len(xs)}")
        for n, (x0, x1) in enumerate(xs):
            ys = runs(solid[y0:y1, x0:x1].any(1))
            part = im.crop((x0, y0 + ys[0][0], x1, y0 + ys[-1][1]))
            cells.append((PARTS, first + n, half(part)))
            # (eyes are small, and are what gives it away)
            lit = light(part, 2.0 if first == 0 else 1.0) if first < 16 else None
            if lit:
                cells.append((LIGHT, first + n, half(lit)))
    # packed in rows, 2 px apart
    cells.sort(key=lambda c: (c[0], c[1]))
    width, x, y, tall, at = 1024, 2, 2, 0, []
    for _, _, c in cells:
        if x + c.width + 2 > width:
            x, y, tall = 2, y + tall + 2, 0
        at.append((x, y))
        x, tall = x + c.width + 2, max(tall, c.height)
    sheet = Image.new("RGBA", (width, y + tall + 2))
    lines = [
        "# Jon's hunter killer (cut from assets/sprites/source/hunter_killer_parts.png by tools/cut_hunter_parts.py)",
        "# row col x y w h meanRGB  (row 19 its parts, row 20 the light of its green lamps; cols 0-3 heads, 4-7 torsos, 16-19 tails)",
    ]
    for (row, col, c), (x, y) in zip(cells, at):
        sheet.paste(c, (x, y))
        a = np.asarray(c)
        m = a[a[:, :, 3] > 90][:, :3].mean(0).astype(int)
        lines.append(f"{row} {col} {x} {y} {c.width} {c.height} {m[0]:02x}{m[1]:02x}{m[2]:02x}")
    sheet.save(OUT + ".png")
    with open(OUT + ".txt", "w") as f:
        f.write("\n".join(lines) + "\n")
    print(f"{len(cells)} cells -> {OUT}.png {sheet.size}")


if __name__ == "__main__":
    main()
