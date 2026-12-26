"""Cuts Jon's hunter killer music and voices (26 Dec 2026) into the game's sound files.

    python3 tools/cut_hunter_music.py <folder with his .opus files> assets/sounds

Hunter_killer.opus (2:30) becomes three pieces, as Jon asked: the start, for the first shard (0:00 to 0:29), a loop for
when a hunter killer is on him (0:29 to 2:10), and the end (from 2:10). The cuts lie on the beat: the bar that begins at
0:28.4 and the one at 2:10.05 are 36 bars apart to the hundredth of a second, so the loop runs round without a seam.
hunterspotted.opus is a loop of its own. The roars, deaths and the retreat go through tools/prepare_sounds.py like any
other voice. Music is mono (the game plays it so) at 80 kbit/s, constant: build.rs reads its length from its size.
Needs ffmpeg and numpy.
"""
import os
import subprocess
import sys
import tempfile

import numpy as np

RATE = 44100
# seconds: where the loop begins and ends (four beats of 0.7059 s to a bar)
BAR = 4 * 0.7059
LOOP = 28.405
END = LOOP + 36 * BAR
VOICES = {"roar1": "killer_yell_1", "roar2": "killer_yell_2", "death": "killer_death_1", "death2": "killer_death_2", "retreat": "killer_retreat"}


def decode(path):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).astype(np.float64)


def rms(x):
    return np.sqrt(np.mean(x**2))


def limit(x):
    a = np.abs(x)
    return np.where(a <= 0.7, x, np.sign(x) * (0.7 + 0.25 * np.tanh((a - 0.7) / 0.25)))


def fades(x, start, end):
    x = x.copy()
    for n, ramp, at in ((int(start * RATE), np.linspace(0, 1, int(start * RATE)), 0), (int(end * RATE), np.linspace(1, 0, int(end * RATE)) ** 2, len(x) - int(end * RATE))):
        x[at : at + n] *= ramp
    return x


def loop(x, a, b, join):
    """x from a to b, its last `join` seconds crossed with what comes before a, so that the end runs into the start."""
    i, j, n = int(a * RATE), int(b * RATE), int(join * RATE)
    out = x[i:j].copy()
    k = np.linspace(0, np.pi / 2, n)
    before = x[i - n : i] if i >= n else np.zeros(n)
    out[-n:] = out[-n:] * np.cos(k) + before * np.sin(k)
    return out


def save(x, path):
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-", "-c:a", "libmp3lame", "-b:a", "80k", "-map_metadata", "-1", path], input=limit(x).astype(np.float32).tobytes(), check=True)


def main():
    src, out = sys.argv[1], sys.argv[2]
    song = decode(os.path.join(src, "Hunter_killer.opus"))
    at = lambda s: int(s * RATE)
    fight = loop(song, LOOP, END, 0.02)
    # (one gain for all three, so that they follow each other as in the song)
    song *= 0.1 / rms(fight)
    # (the stroke that opens the loop rings out at the end of the start)
    save(fades(song[: at(31.2)], 0.0, 2.2), os.path.join(out, "music_hunter_start.mp3"))
    save(fight * 0.1 / rms(fight), os.path.join(out, "music_hunter_fight_loop.mp3"))
    save(fades(song[at(END) : at(147.0)], 0.0, 1.5), os.path.join(out, "music_hunter_end.mp3"))
    seen = decode(os.path.join(src, "hunterspotted.opus"))[: at(177.0)]
    save(fades(seen * 0.1 / rms(seen), 0.02, 0.5), os.path.join(out, "music_hunter_seen_loop.mp3"))
    with tempfile.TemporaryDirectory() as tmp:
        for name, to in VOICES.items():
            subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", os.path.join(src, name + ".opus"), os.path.join(tmp, to + ".wav")], check=True)
        subprocess.run([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), "prepare_sounds.py"), tmp, out], check=True)


main()
