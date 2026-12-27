#!/usr/bin/env python3
"""Draws assets/sprites/green_pulse.png: the hunter killers' green pulses (Claude's drawing, to the green of Jon's lamps on them).

    python3 tools/green_pulse_art.py [out.png]

Eight frames across, 96 pixels each, all flying to the right:
  row 0  homing: a ball of green plasma with arcs crawling over it and a loose, waving tail
  row 1  set on its way: white-hot, drawn out, with a hard straight tail
  row 2  the splash as one strikes something
  row 3  the three of them gathering at the muzzle
"""
import os
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

N, CELL, BIG = 8, 96, 4
S = CELL * BIG
RIM, LAMP, HOT = (18, 120, 40), (97, 255, 77), (232, 255, 214)
yy, xx = np.mgrid[0:S, 0:S].astype(np.float32) / BIG - CELL / 2


def blob(x, y, rx, ry, p=2.0):
    return np.exp(-(((xx - x) / rx) ** 2 + ((yy - y) / ry) ** 2) ** (p / 2))


def lines(paths, wide, soft):
    im = Image.new('L', (S, S), 0)
    d = ImageDraw.Draw(im)
    for p in paths:
        d.line([((x + CELL / 2) * BIG, (y + CELL / 2) * BIG) for x, y in p], fill=255, width=int(wide * BIG), joint='curve')
    return np.asarray(im.filter(ImageFilter.GaussianBlur(soft * BIG)), np.float32) / 255


def paint(glow, body, hot):
    """Three layers of light, from the outside in, as a picture with see-through edges."""
    a = np.clip(glow * 0.62 + body + hot, 0, 1)
    col = np.zeros((S, S, 3), np.float32)
    g, b, h = np.clip(glow, 0, 1)[..., None], np.clip(body, 0, 1)[..., None], np.clip(hot, 0, 1)[..., None]
    col = np.array(RIM) * (1 - g) + np.array((50, 205, 60)) * g
    col = col * (1 - b) + np.array(LAMP) * b
    col = col * (1 - h) + np.array(HOT) * h
    # (nothing reaches the edge of its cell)
    edge = np.clip((CELL / 2 - 1 - np.maximum(np.abs(xx), np.abs(yy))) / 6, 0, 1)
    im = np.dstack([col, a * edge * 255]).clip(0, 255).astype(np.uint8)
    return Image.fromarray(im, 'RGBA').resize((CELL, CELL), Image.LANCZOS)


def arc(rng, r, x0, squash=1.0):
    a, n = rng.uniform(0, 6.28), 7
    span = rng.uniform(1.0, 2.2)
    return [(x0 + np.cos(a + span * i / n) * r * rng.uniform(0.75, 1.15) * squash, np.sin(a + span * i / n) * r * rng.uniform(0.75, 1.15)) for i in range(n + 1)]


def homing(f, rng):
    ph = f / N * 2 * np.pi
    beat = 1 + 0.07 * np.sin(ph)
    # two strands of tail that wind round each other
    tail = [[(12 - t, np.sin(t * 0.21 - ph + k * np.pi) * (2.0 + t * 0.13)) for t in np.linspace(4, 50, 26)] for k in (0, 1)]
    fade = np.clip((xx + 36) / 40, 0, 1)
    strands = lines(tail, 2.6, 1.1) * fade
    haze = blob(-4, 0, 30, 13) * np.clip((xx + 42) / 40, 0, 1)
    glow = blob(12, 0, 23 * beat, 21 * beat) + haze * 0.55 + strands * 0.7
    ball = blob(12, 0, 11.5 * beat, 10.5 * beat, 4)
    crawl = lines([arc(rng, 12.5, 12) for _ in range(4)], 1.3, 0.5)
    return paint(glow, ball * 0.92 + strands * 0.9, blob(14, -1, 6.5, 5.6, 3) * 0.95 + crawl * 0.85)


def committed(f, rng):
    beat = 1 + 0.10 * np.sin(f / N * 4 * np.pi)
    cone = np.clip(1 - np.abs(yy) / np.maximum(0.6, 9.5 * np.clip((xx + 44) / 58, 0, 1)), 0, 1) * (xx < 16) * np.clip((xx + 44) / 40, 0, 1)
    streaks = lines([[(14, y), (rng.uniform(-42, -18), y * 1.25)] for y in rng.uniform(-9, 9, 5)], 1.2, 0.5) * np.clip((xx + 44) / 50, 0, 1)
    glow = blob(10, 0, 30 * beat, 17 * beat) + cone * 0.8
    body = blob(14, 0, 15, 9.0, 3) + cone * 0.95 + streaks * 0.6
    hot = blob(17, 0, 11.5, 6.4, 3) * 1.15 + np.clip(cone * 1.5 - 0.55, 0, 1) + streaks * 0.5
    # a bow wave ahead of it
    r = np.hypot((xx - 8) / 1.15, yy)
    bow = np.exp(-((r - 19) / 1.5) ** 2) * np.clip((xx - 14) / 10, 0, 1)
    return paint(glow, body + bow * 0.75, hot)


def splash(f, rng, rays):
    k = (f + 0.6) / N
    gone = (1 - k) ** 0.8
    r = np.hypot(xx, yy)
    ring = np.exp(-((r - 6 - 36 * k ** 0.6) / (3.4 * (1 - k) + 0.8)) ** 2) * gone
    out = [[(np.cos(a) * l * k ** 0.5 * 0.45, np.sin(a) * l * k ** 0.5 * 0.45), (np.cos(a) * l * k ** 0.5, np.sin(a) * l * k ** 0.5)] for a, l in rays]
    sparks = lines(out, 2.4 * (1 - k) + 0.7, 0.5) * gone
    core = blob(0, 0, 17 * (1 - k) + 3, 17 * (1 - k) + 3)
    return paint(blob(0, 0, 34, 34) * gone, ring * 0.9 + sparks + core * gone * 0.8, core * gone ** 2 + sparks * 0.6)


def gathering(f, rng):
    k = (f + 1) / N
    glow = body = hot = 0
    motes = []
    for n in range(3):
        a = n * 2.094 + k * 4.2
        d = 26 * (1 - k) + 9
        x, y = np.cos(a) * d, np.sin(a) * d
        r = 3.0 + 4.5 * k
        glow = glow + blob(x, y, r * 2.4, r * 2.4)
        body = body + blob(x, y, r, r, 3)
        hot = hot + blob(x, y, r * 0.55, r * 0.55, 3)
        motes.append([(np.cos(a - t) * (d + 9 * t), np.sin(a - t) * (d + 9 * t)) for t in np.linspace(0, 1.3, 12)])
    trail = lines(motes, 1.8, 0.8)
    return paint(glow + blob(0, 0, 20 * k, 20 * k) * 0.6, body + trail * 0.75, hot + blob(0, 0, 4 * k + 0.1, 4 * k + 0.1) * k)


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'sprites', 'green_pulse.png')
    sheet = Image.new('RGBA', (N * CELL, 4 * CELL))
    rays = [(a, l) for a, l in zip(np.linspace(0, 6.28, 13)[:-1] + np.random.default_rng(3).uniform(-0.2, 0.2, 12), np.random.default_rng(4).uniform(26, 45, 12))]
    for f in range(N):
        for row, im in enumerate([homing(f, np.random.default_rng(10 + f)), committed(f, np.random.default_rng(30 + f)), splash(f, None, rays), gathering(f, None)]):
            sheet.paste(im, (f * CELL, row * CELL))
    sheet.save(out)
    print(out, os.path.getsize(out) // 1024, 'KB')


if __name__ == '__main__':
    main()
