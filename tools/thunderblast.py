"""The thunderblast that a hunter killer lets go as it flees (Jon, 27 Dec 2026). Cut from his own three recordings of thunder.

    python3 tools/thunderblast.py assets/sounds/unused assets/sounds

Three takes, killer_thunder_1 to 3: each begins at the loudest crack of thunder_1 to 3, because the blast is over in a second, and rolls
away. Needs ffmpeg.
"""
import os
import subprocess
import sys

# where the crack begins in each recording, and how long the take lasts (seconds)
CRACKS = [0.71, 0.30, 1.53]
LASTS = 2.4


def lasts(path):
    out = subprocess.run(["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", path], capture_output=True, text=True, check=True)
    return float(out.stdout)


def main():
    where, to = sys.argv[1:3]
    for k, at in enumerate(CRACKS, 1):
        rec = os.path.join(where, f"thunder_{k}.mp3")
        at = min(at, lasts(rec) - 2.0)
        n = min(LASTS, lasts(rec) - at)
        # (a hard start, a long tail)
        how = f"afade=t=in:d=0.008,afade=t=out:st={n - 1.7:.2f}:d=1.7:curve=qsin,aresample=44100"
        path = os.path.join(to, f"killer_thunder_{k}.mp3")
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-ss", f"{at}", "-t", f"{n}", "-i", rec, "-af", how, "-ac", "1", "-b:a", "96k", path], check=True)


main()
