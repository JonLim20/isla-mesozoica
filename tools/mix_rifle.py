"""Makes the rifle's four takes: two ElevenLabs gunshots laid on one another, with a low thump and a sharp crack added.

    python3 tools/elevenlabs_sounds.py <folder> rifle_part
    python3 tools/mix_rifle.py <folder>/rifle_part_1.mp3 <folder>/rifle_part_2.mp3 assets/sounds

The first is the main blast. The takes are the same shot at slightly different pitches. They are not evened out by
prepare_sounds.py, which would take the weight away again. Needs ffmpeg and numpy.
"""
import os
import subprocess
import sys

import numpy as np

RATE = 44100
SECONDS = 1.3
PITCHES = [1.0, 1.03, 0.975, 1.015]


def blast(path):
    """A gunshot from the moment it goes off, at full height."""
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    x = np.frombuffer(raw, np.float32).astype(np.float64)
    a = np.abs(x)
    x = x[max(np.argmax(a > a.max() * 0.3) - 60, 0) :]
    n = int(SECONDS * RATE)
    return np.pad(x / np.abs(x).max(), (0, n))[:n]


def high_pass(x, hz):
    f = np.maximum(np.fft.rfftfreq(len(x), 1 / RATE), 1e-3)
    return np.fft.irfft(np.fft.rfft(x) / np.sqrt(1 + (hz / f) ** 4), len(x))


def main():
    main_shot, under, out = sys.argv[1:4]
    y = blast(main_shot) + 0.5 * blast(under)
    t = np.arange(len(y)) / RATE
    # a thump that falls from 127 to 42 Hz, and the crack of a bullet faster than sound
    y += 0.35 * np.sin(2 * np.pi * np.cumsum(42 + 85 * np.exp(-t * 22)) / RATE) * np.exp(-t * 9) * np.minimum(t / 0.002, 1)
    y += 0.7 * high_pass(np.random.default_rng(3).standard_normal(len(y)), 1800) / 3 * np.exp(-t * 90)
    # pushed hard, which is what makes it sound loud
    y = high_pass(np.tanh(3.4 * y) / np.tanh(3.4), 28)
    y *= 1.05 / np.abs(y).max()
    fade = int(0.25 * RATE)
    y[-fade:] *= np.linspace(1, 0, fade) ** 2
    y[:40] *= np.linspace(0, 1, 40)
    for k, pitch in enumerate(PITCHES, 1):
        n = int(len(y) / pitch)
        x = np.interp(np.arange(n) * pitch, np.arange(len(y)), y)
        a = np.abs(x)
        x = np.where(a <= 0.7, x, np.sign(x) * (0.7 + 0.25 * np.tanh((a - 0.7) / 0.25)))
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-", "-c:a", "libmp3lame", "-q:a", "5", "-map_metadata", "-1", os.path.join(out, f"rifle_fire_{k}.mp3")], input=x.astype(np.float32).tobytes(), check=True)


main()
