"""A hunter killer's scream as it comes over the radio when he picks up a shard (Jon, 27 Dec 2026: "Play a hunter scream with
heavy radio static on shard pickup"). Made of his own roars, `roar1.opus` and `roar2.opus`.

    python3 tools/radio_scream.py <folder with his .opus files> assets/sounds

Four takes, killer_static_1 to 4: each roar as it is, and each a little slower and deeper. The set opens with a burst of static, the scream
breaks through it squeezed into a radio's narrow band and overdriven, drops out for a moment here and there, and goes under again.
Needs ffmpeg and numpy. The noise comes from a fixed seed: the files come out the same every time.
"""
import os
import subprocess
import sys

import numpy as np

RATE = 44100
LASTS = 2.6
# file, where its scream begins and ends (seconds), how fast it is played
TAKES = [("roar1", 0.95, 3.0, 1.0), ("roar2", 0.2, 2.3, 1.0), ("roar1", 2.6, 4.4, 0.86), ("roar2", 0.3, 2.2, 0.9)]
# how loud the whole is (rms, as the ear of a small speaker has it), and how the static stands to the scream
LEVEL = 0.16
STATIC = (0.34, 0.9)


def decode(path):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).astype(np.float64)


def band(x, low, high):
    """What is between two frequencies, with soft edges."""
    f = np.maximum(np.fft.rfftfreq(len(x), 1 / RATE), 1e-3)
    return np.fft.irfft(np.fft.rfft(x) / np.sqrt(1 + (low / f) ** 8) / np.sqrt(1 + (f / high) ** 8), len(x))


def wander(rng, n, hz):
    """A line that wanders between 0 and 1, about `hz` turns a second."""
    k = int(n / RATE * hz * 2) + 3
    return np.interp(np.arange(n), np.linspace(0, n, k), rng.random(k))


def scream(x, start, end, speed, seed):
    rng = np.random.default_rng(seed)
    n = int(LASTS * RATE)
    cut = x[int(start * RATE) : int(end * RATE)]
    cut = np.interp(np.arange(0, len(cut) - 1, speed), np.arange(len(cut)), cut)
    cut = cut[: int((LASTS - 0.55) * RATE)]
    edge = int(0.06 * RATE)
    cut[:edge] *= np.linspace(0, 1, edge)
    cut[-edge * 3 :] *= np.linspace(1, 0, edge * 3)
    voice = np.zeros(n)
    at = int(0.22 * RATE)
    voice[at : at + len(cut)] = cut
    # squeezed into the set's band, overdriven, and squeezed again
    voice = band(voice, 380, 2900)
    voice /= np.sqrt(np.mean(voice[at : at + len(cut)] ** 2))
    voice = band(np.tanh(2.6 * voice), 380, 3300)
    # it flutters, and drops out here and there
    voice *= 0.72 + 0.28 * np.sin(2 * np.pi * np.cumsum(24 + 16 * wander(rng, n, 5)) / RATE)
    here = np.ones(n)
    t = 0.45
    while t < LASTS - 0.7:
        lasts = rng.uniform(0.03, 0.09)
        here[int(t * RATE) : int((t + lasts) * RATE)] = 0.06
        t += lasts + rng.uniform(0.16, 0.5)
    here = np.convolve(here, np.ones(88) / 88, "same")
    # static: a hiss that swells and sinks, louder wherever the scream is gone, and crackles
    hiss = band(rng.standard_normal(n), 700, 7500)
    hiss /= np.sqrt(np.mean(hiss**2))
    swell = STATIC[0] + (STATIC[1] - STATIC[0]) * wander(rng, n, 9) ** 2
    clear = np.zeros(n)
    clear[at : at + len(cut)] = 1.0
    clear = np.convolve(clear * here, np.ones(1200) / 1200, "same")
    hiss *= swell + (1 - clear) * 0.35
    crack = np.zeros(n)
    for i in rng.integers(0, n - 400, 70):
        m = int(rng.integers(20, 260))
        crack[i : i + m] += rng.standard_normal(m) * np.exp(-np.linspace(0, 5, m)) * rng.uniform(0.6, 2.2)
    out = voice * here * 1.0 + hiss * 0.62 + band(crack, 900, 9000) * 0.8
    # the set is keyed open and shut
    out[: int(0.012 * RATE)] *= np.linspace(0, 1, int(0.012 * RATE))
    tail = int(0.16 * RATE)
    out[-tail:] *= np.linspace(1, 0, tail) ** 1.5
    out *= LEVEL / np.sqrt(np.mean(out**2))
    a = np.abs(out)
    return np.where(a <= 0.7, out, np.sign(out) * (0.7 + 0.25 * np.tanh((a - 0.7) / 0.25)))


def main():
    src, to = sys.argv[1], sys.argv[2]
    for k, (name, start, end, speed) in enumerate(TAKES):
        x = scream(decode(os.path.join(src, name + ".opus")), start, end, speed, 40 + k)
        path = os.path.join(to, f"killer_static_{k + 1}.mp3")
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-", "-c:a", "libmp3lame", "-b:a", "64k", "-map_metadata", "-1", path], input=x.astype(np.float32).tobytes(), check=True)


main()
