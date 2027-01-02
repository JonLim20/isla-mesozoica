#!/usr/bin/env python3
"""Takes the pictures in Dr Yang's info pad (assets/pad/*.jpg) from the game itself: scenes of src/spy_shots.rs, cut to 640 x 360.

    cargo build --release && python3 tools/pad_shots.py [name ...]      (then build again: the game has the pictures in it)

Needs xvfb and Pillow. WHERE says which island and which place on it each is taken; change it if one comes out badly.
PAD_PLACES=1,2,3 tries several places instead, into /tmp/pad_tries.
"""
import os, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
GAME = ROOT / "target/release/isla_mesozoica"
OUT = ROOT / "assets/pad"
W, H = 640, 360
# the picture: the island's seed, the place on it
WHERE = {
    "run": (3, 1), "smoke": (3, 1), "low": (3, 1), "warn": (3, 1), "hunted": (3, 3), "tree": (3, 1), "glass": (3, 3), "map": (3, 1),
    "rifle": (3, 5), "rifle-aim": (3, 5), "revolver": (3, 3), "fan": (3, 5), "find": (3, 1), "bow": (3, 3), "cut": (3, 1),
    "cook": (3, 1), "window": (3, 3), "signal": (3, 3), "shard": (3, 1),
}


def take(scene, seed, place, size=(1440, 900), **more):
    with tempfile.TemporaryDirectory() as d:
        f = Path(d) / "shot.png"
        env = dict(os.environ, ISLA_SEED=str(seed), ISLA_PLACE=str(place), ISLA_SPY=scene, ISLA_SIZE="%dx%d" % size, **more)
        subprocess.run(["xvfb-run", "-a", "-s", "-screen 0 1920x1200x24", str(GAME), "--screenshot", str(f)], env=env, cwd=d, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        return Image.open(f).convert("RGB")


def middle(im, w=W, h=H, dy=0):
    x, y = (im.width - w) // 2, (im.height - h) // 2 + dy
    return im.crop((x, y, x + w, y + h))


def picture(name, seed, place):
    if name == "map":
        im = take("map", seed, place, (1060, 660))
        # (the island and its grid, without the words round it)
        return middle(im, 1040, 585).resize((W, H), Image.LANCZOS)
    if name == "low":
        # standing, crouched and lying down, each with what the signs over his health say
        out, each = Image.new("RGB", (W, H)), W // 3
        for k in range(3):
            im = take("shot-low", seed, place, ISLA_LOW=str(k))
            w = each if k < 2 else W - 2 * each
            out.paste(middle(im, w, H), (k * each, 0))
            # (the eye, how far off he is seen: 14 from the left, 64 high, over his health)
            y = im.height - 210
            sign = im.crop((162, y, 234, y + 64))
            out.paste(sign, (k * each + (w - 72) // 2, H - 74))
        draw = ImageDraw.Draw(out)
        for k in (1, 2):
            draw.line([(k * each, 0), (k * each, H)], fill=(97, 224, 235), width=2)
        return out
    im = take("shot-" + name, seed, place)
    if name == "signal":
        out = middle(im)
        panel = im.crop((im.width - 250, im.height - 146, im.width - 14, im.height - 14))
        out.paste(panel, (W - 236 - 10, H - 132 - 10))
        return out
    return middle(im)


def main():
    names = sys.argv[1:] or list(WHERE)
    places = [int(p) for p in os.environ.get("PAD_PLACES", "").split(",") if p]
    jobs = [(n, WHERE[n][0], p) for n in names for p in places] if places else [(n, *WHERE[n]) for n in names]
    out = Path("/tmp/pad_tries") if places else OUT
    out.mkdir(parents=True, exist_ok=True)

    def one(job):
        name, seed, place = job
        try:
            im = picture(name, seed, place)
        except subprocess.CalledProcessError as e:
            return print("failed:", job, e)
        im.save(out / (f"{name}_{place}.jpg" if places else f"{name}.jpg"), quality=84, optimize=True, progressive=False)

    with ThreadPoolExecutor(4) as pool:
        list(pool.map(one, jobs))


main()
