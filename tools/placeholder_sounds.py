"""Makes stand-ins for sounds on the sound list that have not been recorded yet.

    python3 tools/placeholder_sounds.py <empty folder>
    python3 tools/prepare_sounds.py <that folder> assets/sounds/unused

They carry the names agreed in the sound list, so a real recording simply replaces the file of the same name. When it does,
take the name out of assets/sounds/PLACEHOLDERS.txt and out of this script. Needs numpy.
"""
import os
import sys
import wave

import numpy as np

RATE = 44100


def noise(rng, secs):
    return rng.standard_normal(int(secs * RATE))


def band(x, lo, hi):
    """Only what lies between two frequencies, with soft shoulders."""
    f = np.maximum(np.fft.rfftfreq(len(x), 1 / RATE), 1e-3)
    y = np.fft.irfft(np.fft.rfft(x) / np.sqrt((1 + (lo / f) ** 6) * (1 + (f / hi) ** 6)), len(x))
    return y / (np.abs(y).max() + 1e-9)


def decay(n, rate, attack=0.001):
    t = np.arange(n) / RATE
    return np.minimum(t / attack, 1) * np.exp(-t * rate)


def hump(n, peak=0.4):
    """Up and down again, highest at `peak` of the way through."""
    t = np.linspace(0, 1, n)
    return np.interp(t, [0, peak, 1], [0, 1, 0]) ** 1.5


def tone(freq, n, partials):
    """Ringing partials: (times the pitch, loudness, how fast it dies)."""
    t = np.arange(n) / RATE
    return sum(a * np.sin(2 * np.pi * freq * m * t) * np.exp(-t * d) for m, a, d in partials)


def mix(secs, *parts):
    """Lay (start, loudness, samples) over each other."""
    out = np.zeros(int(secs * RATE))
    for at, loud, x in parts:
        i = int(at * RATE)
        x = x[: len(out) - i]
        out[i : i + len(x)] += loud * x
    return out


def thud(rng, hz, secs=0.18, grit=0.4):
    n = int(secs * RATE)
    t = np.arange(n) / RATE
    body = np.sin(2 * np.pi * hz * (t + 0.012 * (1 - np.exp(-t * 60)))) * decay(n, 28)
    return body + grit * band(noise(rng, secs), 250, 2500) * decay(n, 60)


def whoosh(rng, secs, lo, hi):
    x = noise(rng, secs)
    return band(x, lo, hi) * hump(len(x))


def metal(rng, hz, secs=0.15, rate=45):
    n = int(secs * RATE)
    return tone(hz, n, [(1, 0.5, rate), (2.76, 0.35, rate * 1.3), (5.4, 0.2, rate * 1.8), (8.9, 0.1, rate * 2.5)]) + 0.3 * band(noise(rng, secs), 2000, 9000) * decay(n, 180)


def crack(rng, hz, secs=0.05):
    x = noise(rng, secs)
    return band(x, hz * 0.6, hz * 2) * decay(len(x), 110, 0.0005)


def arrow_land_ground(rng):
    n = int(0.4 * RATE)
    t = np.arange(n) / RATE
    hz = rng.uniform(75, 100)
    quiver = np.sin(2 * np.pi * hz * 2.2 * t) * (0.6 + 0.4 * np.sin(2 * np.pi * 27 * t)) * np.exp(-t * 11)
    return mix(0.5, (0, 1, thud(rng, hz)), (0, 0.5, crack(rng, 1800)), (0.02, 0.35, quiver))


def arrow_land_wall(rng):
    parts = [(0, 1.0, crack(rng, 3500)), (0, 0.6, metal(rng, rng.uniform(1500, 1900)))]
    at, loud = 0.16, 0.5
    while at < 0.65:
        # the shaft, bouncing on the ground
        parts.append((at, loud, tone(rng.uniform(650, 950), int(0.08 * RATE), [(1, 0.6, 60), (2.6, 0.4, 90)]) + 0.5 * crack(rng, 2200, 0.08)))
        at += rng.uniform(0.07, 0.15)
        loud *= 0.7
    return mix(0.8, *parts)


def smoke_throw(rng):
    pin = metal(rng, rng.uniform(2600, 3100), 0.12, 60)
    return mix(0.8, (0.02, 0.5, pin), (0.09, 0.35, metal(rng, 3600, 0.08, 80)), (0.3, 0.9, whoosh(rng, 0.38, 350, 2200)))


def smoke_burst(rng):
    n = int(1.45 * RATE)
    gas = band(noise(rng, 1.45), 700, 6500) * np.minimum(np.arange(n) / RATE / 0.05, 1) * np.exp(-np.arange(n) / RATE * 2.4)
    return mix(1.5, (0, 1, thud(rng, rng.uniform(85, 110), 0.25, 0.9)), (0, 0.8, crack(rng, 1200, 0.08)), (0.03, 0.55, gas))


def smoke_cloud_loop(rng):
    x = noise(rng, 9.5)
    t = np.arange(len(x)) / RATE
    flutter = 1 + 0.12 * np.sin(2 * np.pi * 1.3 * t) + 0.08 * band(noise(rng, 9.5), 3, 14)
    return 0.4 * (band(x, 1800, 7500) + 0.4 * band(noise(rng, 9.5), 300, 1200)) * flutter


def cry(rng, secs, start, end, rough):
    """A choked voice sliding in pitch."""
    n = int(secs * RATE)
    k = np.linspace(0, 1, n)
    wobble = 1 + 0.03 * np.sin(2 * np.pi * rng.uniform(16, 24) * k * secs) + rough * 0.05 * band(noise(rng, secs), 10, 90)
    phase = 2 * np.pi * np.cumsum((start + (end - start) * k) * wobble) / RATE
    voice = sum(np.sin(phase * h) / h**1.1 for h in range(1, 9))
    choke = np.clip(1 + rough * band(noise(rng, secs), 8, 40), 0, 2)
    return (voice * 0.5 + rough * 0.3 * band(noise(rng, secs), start, start * 8)) * choke * hump(n, 0.25)


def snort(rng, secs, lo, hi):
    x = noise(rng, secs)
    flap = 0.6 + 0.4 * np.sign(np.sin(2 * np.pi * rng.uniform(28, 45) * np.arange(len(x)) / RATE))
    return band(x, lo, hi) * band(np.convolve(flap, np.ones(200) / 200, "same"), 0.01, 400) * hump(len(x), 0.15)


def stunned_small(rng):
    hz = rng.uniform(900, 1150)
    parts = [(0, 1, cry(rng, 0.38, hz, hz * 0.6, 0.5))]
    parts += [(at, 0.8, snort(rng, 0.13, 900, 5000)) for at in (0.55, 0.78, 1.05 + rng.uniform(0, 0.12))]
    return mix(1.5, *parts)


def stunned_large(rng):
    hz = rng.uniform(75, 95)
    return mix(2.0, (0, 1, cry(rng, 0.8, hz, hz * 0.7, 1.0)), (0.95, 0.9, snort(rng, 0.38, 150, 1600)), (1.45, 0.8, snort(rng, 0.45, 130, 1400)))


def grapple_throw(rng):
    parts = [(0.12 * k, 0.3 + 0.08 * k, whoosh(rng, 0.14, 500, 2600)) for k in range(5)]
    parts += [(0.8, 1, tone(rng.uniform(210, 260), int(0.2 * RATE), [(1, 0.7, 30), (2.4, 0.4, 45)]) + crack(rng, 1300, 0.2)), (0.8, 0.4, metal(rng, 2100))]
    # the rope pulling tight
    creak = tone(170, int(0.45 * RATE), [(1, 0.4, 5), (2, 0.3, 6), (3, 0.2, 7)]) * (0.5 + 0.5 * np.sin(2 * np.pi * 38 * np.arange(int(0.45 * RATE)) / RATE))
    return mix(1.5, *parts, (0.98, 0.35, creak))


def nest_dismantle(rng):
    parts = [(0, 0.25, whoosh(rng, 0.9, 1500, 8000)), (0.9, 0.3, whoosh(rng, 1.0, 1500, 8000))]
    parts += [(at, rng.uniform(0.3, 1), crack(rng, rng.uniform(1200, 4000), 0.04)) for at in np.sort(rng.uniform(0.05, 1.85, 26))]
    return mix(2.0, *parts)


def rock_throw(rng):
    return mix(0.5, (0, 0.25, whoosh(rng, 0.2, 200, 900)), (0.1, 1, whoosh(rng, 0.34, 400, 2400)))


def rock_land(rng):
    parts = []
    at, loud = 0.0, 1.0
    for _ in range(4):
        hz = rng.uniform(480, 700)
        knock = tone(hz, int(0.12 * RATE), [(1, 0.6, 70), (2.3, 0.5, 100), (4.1, 0.3, 140)]) + 0.5 * crack(rng, 1800, 0.12)
        parts += [(at, loud, knock), (at, loud * 0.6, thud(rng, 110, 0.12))]
        at += rng.uniform(0.1, 0.2) * loud**0.3
        loud *= 0.5
    return mix(0.8, *parts)



def rifle_ready(rng):
    # two small clicks and a clear ring: heard with the world gone quiet
    ring = tone(1760, int(0.45 * RATE), [(1, 0.5, 9), (1.5, 0.3, 11), (2.01, 0.12, 20)])
    return mix(0.6, (0.0, 0.8, metal(rng, 2100, 0.06, 90)), (0.07, 1.0, metal(rng, 2700, 0.08, 70)), (0.08, 0.8, ring))


TAKES = {
    arrow_land_ground: 3,
    arrow_land_wall: 3,
    smoke_throw: 2,
    smoke_burst: 2,
    smoke_cloud_loop: 1,
    stunned_small: 2,
    stunned_large: 2,
    grapple_throw: 2,
    nest_dismantle: 2,
    rock_throw: 2,
    rock_land: 3,
    rifle_ready: 1,
}


def main():
    os.makedirs(sys.argv[1], exist_ok=True)
    for k, (make, takes) in enumerate(TAKES.items()):
        for take in range(1, takes + 1):
            x = make(np.random.default_rng(100 * k + take))
            name = make.__name__ if make.__name__.endswith("_loop") else f"{make.__name__}_{take}"
            with wave.open(os.path.join(sys.argv[1], name + ".wav"), "wb") as w:
                w.setnchannels(1)
                w.setsampwidth(2)
                w.setframerate(RATE)
                w.writeframes((x / np.abs(x).max() * 0.8 * 32767).astype("<i2").tobytes())


main()
