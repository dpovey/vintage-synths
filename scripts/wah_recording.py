#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""How far the peak of a recorded wah travels, for notes/wah-du82.md, which names the recordings.

  uv run scripts/wah_recording.py FILE.wav...      mono or stereo; needs `ngspice`

The dry sound isn't known, nor what the amplifier does. So every moment's spectrum, in twelfths of an octave, is taken for one that stays the same (the guitar and the amplifier) plus
the wah's curve with its peak somewhere, and both are found in turns. The peak may go to an octave past either end of ours: a range that comes out like ours wasn't put in.
A phrase's own notes move it by a few twelfths of an octave.
"""
import sys
import numpy as np
from scipy import signal
from scipy.io import wavfile
import wah_circuit as wah
from spice import db, run, together

BANDS = 150 * 2 ** (np.arange(0, 61) / 12)      # to 4.8 kHz
PEAKS = 207 * 2 ** (np.arange(0, 54) / 12)      # to 4.4 kHz


def curves():
    """The circuit's curve in dB for each place of the peak, as deviation from its own mean."""
    f = np.geomspace(60, 20000, 700)
    def one(share):
        x = run(wah.net(wiper=share), "ac dec 200 20 60000", "vm(o)")
        return np.interp(np.log(f), np.log(x[:, 0]), db(x[:, 1]))
    shares = [.008, .25, .45, .6, .7, .78, .85, .9, .935, .96, .975, .985, .993, .999]
    ys = together(one, [(s,) for s in shares])
    at = [f[y.argmax()] for y in ys]
    out = []
    for p in PEAKS:
        i = int(np.argmin(np.abs(np.log(np.array(at) / p))))
        y = np.interp(np.log(BANDS * at[i] / p), np.log(f), ys[i])
        out.append(y - y.mean())
    return np.array(out), (min(at), max(at))


def spectra(file):
    sr, x = wavfile.read(file)
    x = x.astype(float) / (np.iinfo(x.dtype).max if x.dtype.kind == "i" else 1)
    x = x.mean(1) if x.ndim > 1 else x
    f, t, s = signal.stft(x, sr, nperseg=int(sr * .08), noverlap=int(sr * .06), nfft=8192)
    p = np.abs(s) ** 2
    y = np.array([p[(f > b * 2 ** (-1 / 12)) & (f < b * 2 ** (1 / 12))].mean(0) for b in BANDS]).T
    loud = y.sum(1)
    keep = loud > loud.max() * 1e-3
    y = 10 * np.log10(y[keep] + 1e-12)
    return t[keep], np.maximum(y, y.max(1, keepdims=True) - 45)


def track(y, shapes):
    y = y - y.mean(1, keepdims=True)
    still = np.zeros(y.shape[1])
    for _ in range(60):
        cost = ((y - still)[:, None] - shapes[None]) ** 2
        at = cost.mean(2).argmin(1)
        # the still part may tilt and bump, but not take the wah's place: it is smooth over an octave
        still = signal.savgol_filter((y - shapes[at]).mean(0), 13, 2)
    left = np.sqrt(((y - still - shapes[at]) ** 2).mean())
    return PEAKS[at], left, np.sqrt(((y - y.mean(0)) ** 2).mean())


if __name__ == "__main__":
    shapes, ends = curves()
    print(f"ours: {ends[0]:.0f} to {ends[1]:.0f} Hz")
    for file in sys.argv[1:]:
        t, y = spectra(file)
        hz, left, all_ = track(y, shapes)
        q = np.percentile(hz, [1, 5, 25, 50, 75, 95, 99]).round()
        print(f"{file}: {len(t)} moments; peak at 1, 5, 25, 50, 75, 95, 99 %: {q}; {all_:.1f} dB of movement, {left:.1f} left")
