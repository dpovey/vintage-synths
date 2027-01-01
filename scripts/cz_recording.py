# /// script
# dependencies = ["numpy", "soundfile"]
# ///
"""Digi-C84's waves against recordings of the sound chip in a Casio CZ-1: Michael Rickard's, https://www.kasploosh.com/cz/11800-spelunking/ (Ogg, to be fetched by hand).

  uv run scripts/cz_recording.py FOLDER          FOLDER has wv000.ogg, wv000_allwindows.ogg, wv000_wv001_allwindows.ogg and so on

Nothing is fitted but the loudness: the shapes are those of crates/synth-dsp/src/phase_distortion.rs, at the highest warp that the chip allows for this note.
Printed for each: dB rms between the harmonics, for those within 40 dB of the loudest and below 12 kHz.
"""
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

HZ, WARP = 220.92, 0x400 - 45   # the recordings' note, and the chip's limit there
at = np.arange(0x800)
half, first = at & 0x3FF, at < 0x400
knee = 0x400 - WARP
WAVES = [
    np.where(at < knee, at * 0x400 // knee, 0x400 + (at - knee) * 0x400 // (0x800 - knee)),
    np.where(half < knee, half * 0x400 // knee | at & 0x400, at & 0x400 | 0x3FF),
    np.minimum(np.maximum(at - WARP, 0) * 0x400 // knee, 0x7FF),
    at * 0,
    np.where(at < knee, at * 0x800 // knee, (at - knee) * 0x800 // (0x800 - knee)),
    np.where(first, at, np.where(half < knee, 0x400 + half * 0x400 // knee, 0x7FF)),
    (at * WARP >> 6) & 0x7FF,
    np.where(half < knee, np.minimum(half * 0x400 // knee, 0x3FF - half * 0x400 // knee), 0),
]
# where MAME's model of the chip differs
MAME = WAVES[:2] + [np.where(at < 2 * knee, at * 0x400 // knee, 0x7FF)] + WAVES[3:6] + [(at + (at * WARP >> 6)) & 0x7FF, np.where(half < knee, half * 0x400 // knee, 0x7FF)]
WINDOWS = [at * 0, at, np.where(first, 2 * half ^ 0x7FE, 2 * half), np.where(first, 0, 2 * half), np.where(first, 2 * at, 0x7FF)] + [2 * (half ^ 0x3FF)] * 3


def chip(waves, window):
    y = np.concatenate([(1 - np.cos(2 * np.pi * w / 2047)) * (0x800 - WINDOWS[window]) for w in waves])
    return abs(np.fft.rfft(y))[1:109]


def recorded(x, rate):
    n = 1 << 19
    X = abs(np.fft.rfft(x * np.blackman(len(x)), n))
    return np.array([X[int((HZ / 2 * k - 6) * n / rate):int((HZ / 2 * k + 6) * n / rate)].max() for k in range(1, 109)])


def off(a, b):
    use = (a > a.max() / 100) | (b > b.max() / 100)
    d = [20 * np.log10(np.maximum(v / v.max(), 0.003)) for v in (a, b)]
    d = (d[0] - d[1])[use]
    return np.sqrt(np.mean((d - np.median(d)) ** 2))


def notes(x, rate):
    """The loud stretches, 0.7 s from the middle of each."""
    e = np.sqrt(np.convolve(x**2, np.ones(480) / 480, "same")[::480])
    on = np.flatnonzero(np.diff(np.concatenate([[0], e > e.max() * 0.12, [0]])))
    for a, b in zip(on[::2], on[1::2]):
        if b - a > 60:
            yield x[max(0, (a + b) * 240 - int(0.35 * rate)):][: int(0.7 * rate)]


def read(f):
    x, rate = sf.read(f, always_2d=True)
    return x[:, 0], rate


folder, ours, mames = Path(sys.argv[1]), [], []
# played alone, a wave that is moved in its cycle or turned round sounds the same: the windows and the pairs tell
for f in sorted(folder.glob("wv???_wv???_allwindows.ogg")):
    pair = [int(p[2:], 2) for p in f.stem.split("_")[:2]]
    x, rate = read(f)
    heard = list(notes(x, rate))
    if len(heard) != 8:
        print(f"{f.stem}: left out, {len(heard)} notes loud enough")
        continue
    d = [[off(recorded(h, rate), chip([waves[p] for p in pair], w)) for waves in (WAVES, MAME)] for w, h in enumerate(heard)]
    ours += [a for a, _ in d]
    mames += [b for _, b in d]
    print(f.stem, " ".join(f"{a:.1f}" for a, _ in d), "  MAME" if any(p in (2, 6, 7) for p in pair) else "", " ".join(f"{b:.1f}" for _, b in d) if any(p in (2, 6, 7) for p in pair) else "")
for name, v in ("ours", ours), ("MAME's", mames):
    print(f"{name}: {len(v)} notes, median {np.median(v):.2f} dB, 90 % under {np.percentile(v, 90):.2f}, most {max(v):.2f}")
