"""Cuts single footsteps for The Spy's Tale out of recordings of somebody walking.

    python3 tools/cut_steps.py <walk_sand_a.mp3 or the like> <ground> <output folder> [steps]
    python3 tools/prepare_sounds.py <that folder> assets/sounds

A walk recorded in one go gives steps that belong together but are never alike. Writes spy_step_<ground>_1.wav and on.
Needs ffmpeg and numpy.
"""
import os
import subprocess
import sys

import numpy as np

RATE = 44100
HOP = RATE // 100
# the longest a step lasts (seconds): water falls back for a while after the foot
LONGEST = {"water": 0.85, "sand": 0.42, "leaves": 0.45, "rock": 0.4, "concrete": 0.42, "paving": 0.38}
# and the shortest time between two steps in the recording
APART = {"water": 1.3}


def main():
    src, ground, out = sys.argv[1:4]
    want = int(sys.argv[4]) if len(sys.argv) > 4 else 6
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", src, "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    x = np.frombuffer(raw, np.float32).astype(np.float64)
    power = np.mean(x[: len(x) // HOP * HOP].reshape(-1, HOP) ** 2, 1)
    level = 10 * np.log10(np.convolve(power, np.ones(5) / 5, "same") + 1e-9)
    # each step's peak, the loudest first
    apart = int(APART.get(ground, 0.4) * 100)
    peaks, left = [], level.copy()
    while left.max() > level.max() - 14:
        p = int(left.argmax())
        peaks.append(p)
        left[max(p - apart, 0) : p + apart] = -99
    longest = int(LONGEST[ground] * 100)
    cuts = []
    for p in peaks:
        # it begins where the sound rises out of what came before
        start = p
        while start > 0 and p - start < 25 and level[start - 1] > level[p] - 20:
            start -= 1
        if start + longest <= len(level):
            cuts.append(start)
    cuts = sorted(cuts[:want])
    os.makedirs(out, exist_ok=True)
    for k, start in enumerate(cuts, 1):
        s = x[start * HOP : (start + longest) * HOP].copy()
        fade = len(s) * 2 // 5
        s[-fade:] *= np.cos(np.linspace(0, np.pi / 2, fade)) ** 2
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-", os.path.join(out, f"spy_step_{ground}_{k}.wav")], input=s.astype(np.float32).tobytes(), check=True)
    print(ground, len(cuts), "steps at", [c / 100 for c in cuts])


main()
