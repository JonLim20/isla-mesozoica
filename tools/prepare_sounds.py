"""Turns the generated sounds into the game's sound files.

    python3 tools/prepare_sounds.py <folder of .mp3/.wav files> <output folder> [name ...]

Every sound comes out as a mono MP3 (music stays stereo) with silence trimmed off both ends, its volume evened
out by kind, and loops cross-faded so that the end runs into the start. Files keep the names agreed in the sound
list. Needs ffmpeg and numpy. The game builds in whatever .mp3 files are directly in assets/sounds; the ones it
has no use for yet are in assets/sounds/unused.
"""
import glob
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np

RATE = 44100
# how long a loop is once cross-faded (memory: a decoded second is about 170 KB in a browser)
LOOP_MAX = 20.0
FADE = 1.0
MAX_GAIN = 32.0  # dB; beyond this a nearly silent take is mostly hiss
# average level (dB) of the ambience loops, as loud as the made-up ones they replace
AMB = {"wind": -17, "insects": -25, "crickets": -26, "birds": -23, "surf": -19, "rain": -20, "stream": -19}


# the generated footfalls are nearly all deep bass, which would make a Dryosaurus thud like a giant and vanish on small
# speakers: cut it below these (Hz), and give the big bodies the overtones that carry their weight
STEP_BASS = {"small": 250, "raptor": 150, "heavy": 70, "giant": 35, "large": 60}


def decode(path, channels):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-ac", str(channels), "-ar", str(RATE), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, channels).astype(np.float64)


def db(v):
    return 20 * np.log10(np.maximum(v, 1e-9))


def windows(x, seconds):
    n = int(RATE * seconds)
    m = np.mean(x, 1)
    m = np.pad(m, (0, -len(m) % n))
    return np.sqrt(np.mean(m.reshape(-1, n) ** 2, 1))


def high_pass(x, hz):
    f = np.fft.rfftfreq(len(x), 1 / RATE)[:, None]
    return np.fft.irfft(np.fft.rfft(x, axis=0) / np.sqrt(1 + (hz / np.maximum(f, 1e-3)) ** 4), len(x), axis=0)


def heard(x):
    """Roughly what a phone's or laptop's small speaker lets through: levels are judged on this."""
    return high_pass(x, 200)


def limit(x):
    """Leave quiet samples alone and round off peaks over 0.7 so that nothing passes 0.95."""
    a = np.abs(x)
    return np.where(a <= 0.7, x, np.sign(x) * (0.7 + 0.25 * np.tanh((a - 0.7) / 0.25)))


def prepare(name, x):
    if name.startswith("music_"):
        return x * 10 ** (min(-20 - db(np.sqrt(np.mean(x**2))), MAX_GAIN) / 20)
    if name.endswith("_loop"):
        rms = db(np.sqrt(np.mean(x**2)))
        x = x * 10 ** (min(AMB.get(name.removeprefix("amb_").removesuffix("_loop"), -22) - rms, MAX_GAIN) / 20)
        fade = min(int(FADE * RATE), len(x) // 4)
        n = min(int(LOOP_MAX * RATE), len(x) - fade)
        k = np.linspace(0, np.pi / 2, fade)[:, None]
        out = x[:n].copy()
        out[:fade] = x[:fade] * np.sin(k) + x[n : n + fade] * np.cos(k)
        return out
    # trim the ends, keeping 10 ms before the sound starts
    level = db(windows(x, 0.01))
    top = level.max()
    start = max(np.argmax(level > top - 30) - 1, 0) * RATE // 100
    end = min((len(level) - np.argmax(level[::-1] > top - 40)) * RATE // 100, len(x))
    x = x[start:end].copy()
    if name.startswith("step_"):
        body = name.split("_")[1]
        x = high_pass(x, STEP_BASS[body])
        if body in ("heavy", "giant", "large"):
            x = np.tanh(3 * x / np.abs(x).max())
    # voices sit a little under blows and footfalls, which are short
    w = windows(heard(x), 0.05)
    voice = len(x) > RATE * 0.6
    gain = -13 - db(np.quantile(w, 0.9)) if voice else -11 - db(w.max())
    gain = min(gain, MAX_GAIN, 4 - db(np.abs(x).max()))
    x *= 10 ** (gain / 20)
    f = min(int(0.03 * RATE), len(x) // 4)
    x[-f:] *= np.linspace(1, 0, f)[:, None]
    g = min(int(0.002 * RATE), f)
    x[:g] *= np.linspace(0, 1, g)[:, None]
    return x


def main():
    src, out, only = sys.argv[1], sys.argv[2], set(sys.argv[3:])
    os.makedirs(out, exist_ok=True)

    def one(path):
        name = os.path.splitext(os.path.basename(path))[0]
        if only and name not in only:
            return
        ch = 2 if name.startswith("music_") else 1
        x = limit(prepare(name, decode(path, ch)))
        enc = ["-b:a", "128k"] if ch == 2 else ["-q:a", "5"]
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", str(ch), "-i", "-", "-c:a", "libmp3lame", *enc, "-map_metadata", "-1", os.path.join(out, name + ".mp3")], input=x.astype(np.float32).tobytes(), check=True)

    with ThreadPoolExecutor(os.cpu_count()) as ex:
        list(ex.map(one, sorted(glob.glob(os.path.join(src, "*.mp3")) + glob.glob(os.path.join(src, "*.wav")))))


main()
