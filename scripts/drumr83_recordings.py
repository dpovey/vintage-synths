# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""Drum-R83's circuits against recordings of a TR-909, over its knobs' range.

  uv run scripts/drumr83_recordings.py FOLDER [bass snare low mid high rim clap]

FOLDER has the 160 files of the set "Roland TR-909 Sample Set" (Rob Roy Recordings, 1995; its readme allows free copies of the whole, unchanged and not for profit, so none is here). Their names
say where the knobs were: bt3a7d0 is the bass drum with TUNE at 3, ATTACK at 7 and DECAY at 0 of 10, a stands for 10. They come from the mixer's output, so ours goes through its high-pass.
How loud each was recorded isn't known: ours is set as loud over the first 150 ms. For each file:
  pitch    the strongest line from 20 to 120 ms, ours over the recording's
  fall     ms until all but 1 % of the energy has passed
  bands    ours less the recording's in dB, in octaves from 40 Hz up to 10 kHz, over the first 150 ms
"""
import re, sys
from pathlib import Path
import numpy as np
from scipy.io import wavfile
from scipy.signal import resample_poly
import drumr83_circuits as c

AT = {"0": 0, "3": .3, "7": .7, "a": 1}
FILES = {"bass": ("bt(.)a(.)d(.)", ["tune", "attack", "decay"]), "snare": ("st(.)t(.)s(.)", ["tune", "tone", "snappy"]),
         "low": ("lt(.)d(.)", ["tune", "decay"]), "mid": ("mt(.)d(.)", ["tune", "decay"]), "high": ("ht(.)d(.)", ["tune", "decay"]), "rim": ("rim127", []), "clap": ("handclp1", [])}
RATE, MS = 44100, 700
EDGES = [40, 80, 160, 320, 640, 1280, 2560, 5120, 10000]

def recorded(f):
    rate, x = wavfile.read(f)
    # most of the set's files have a second header where the sound should begin, as noise at full scale; it ends at the first two zeros
    if x.ndim == 1 and x[:2].tobytes() == b"RIFF": x = x[20 + np.argmax((x[20:-1] == 0) & (x[21:] == 0)):]
    x = x / 32768 if x.ndim == 1 else x.mean(1) / 32768
    return resample_poly(x, RATE, rate) if rate != RATE else x
def mixer(x, hz=128):
    """What the capacitor before the mixer leaves."""
    y, held, takes = np.empty(len(x)), 0., 1 - np.exp(-2 * np.pi * hz / c.RATE)
    for i, v in enumerate(x): held += (v - held) * takes; y[i] = v - held
    return y
def from_start(x):
    """From where it first reaches a tenth of its peak in the first 30 ms."""
    n = RATE // 33
    x = x[np.argmax(np.abs(x[:n]) > .1 * np.abs(x[:n]).max()):][:RATE * MS // 1000]
    return np.r_[x, np.zeros(RATE * MS // 1000 - len(x))]
def pitch(x):
    y = x[RATE // 50:RATE * 12 // 100]
    p = np.abs(np.fft.rfft(y * np.hanning(len(y)), 1 << 17)); return np.fft.rfftfreq(1 << 17, 1 / RATE)[p.argmax()]
def fall(x):
    e = np.cumsum(x ** 2); return np.argmax(e > .99 * e[-1]) / RATE * 1e3
def bands(x):
    y = x[:RATE * 15 // 100]; p, f = np.abs(np.fft.rfft(y, 1 << 14)) ** 2, np.fft.rfftfreq(1 << 14, 1 / RATE)
    return np.array([10 * np.log10(p[(f >= a) & (f < b)].sum() / p.sum() + 1e-7) for a, b in zip(EDGES, EDGES[1:])])

def compare(voice, folder):
    pattern, knobs = FILES[voice]
    files = [(f, m) for f in sorted(folder.glob("*.wav")) if (m := re.fullmatch(pattern, f.stem)) and all(k in AT for k in m.groups())]
    jobs = [(voice, MS + 20, True, {k: AT[x] for k, x in zip(knobs, m.groups())}) for _, m in files]
    rows = []
    for (f, _), y in zip(files, c.played(jobs)):
        a, b = from_start(recorded(f)), from_start(resample_poly(mixer(y), 147, c.RATE * 147 // RATE))
        rows.append((pitch(b) / pitch(a), fall(a), fall(b), bands(b) - bands(a), bands(a)))
        print(f"{f.stem:9} pitch x{rows[-1][0]:.2f}  fall {rows[-1][1]:4.0f} ms, ours {rows[-1][2]:4.0f}  bands", " ".join(f"{d:+5.1f}" if at > -30 else "    ." for d, at in zip(*rows[-1][3:])))
    # a band that holds a thousandth of the sound or less says nothing about it
    far = np.concatenate([np.abs(r[3][r[4] > -20]) for r in rows])
    print(f"{voice}: pitch x{np.median([r[0] for r in rows]):.2f}, fall x{np.median([r[2] / r[1] for r in rows]):.2f} (medians of {len(rows)}); bands within 20 dB of the loudest differ by {np.median(far):.1f} dB, nine in ten by less than {np.quantile(far, .9):.1f}\n")

if __name__ == "__main__":
    for v in sys.argv[2:] or FILES: compare(v, Path(sys.argv[1]))
