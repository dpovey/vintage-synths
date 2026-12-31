#!/usr/bin/env python3
"""What is in a recording of one steady note? Prints, per file:

- the 2nd, 3rd and 4th harmonics below the 1st, as recorded;
- the best fit of a pulse (its width) or a triangle-saw mix (the saw's share) through a linear four-pole ladder filter,
  with the range of widths or shares that fit within 0.25 dB of the best;
- how far the pitch wanders, in cents, after its straight-line trend is removed (notes of 2 s or more).

  uv run --with numpy --with scipy --with soundfile scripts/measure_note.py NOTE.wav ...

Notes so dark that only a few harmonics are left fit anything. An error under about 1 dB suggests one bare oscillator; mixtures fit badly. The filter can stand in for part of the shape,
so read the range, not only the best value.
"""
import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.optimize import minimize

from cores import AT_ONCE


def pitch(x, sr):
    n = len(x)
    ac = np.fft.irfft(np.abs(np.fft.rfft(x * np.hanning(n), 4 * n)) ** 2)[:n]
    ac /= ac[0] + 1e-20
    d = ac[:min(int(sr / 25), n - 2)]
    lo = max(np.argmax(d < 0.3), int(sr / 2000))
    if d.min() >= 0.3:
        return 0.0
    d = d[lo:]
    i = np.argmax(d > 0.93 * d.max())
    while i + 1 < len(d) and d[i + 1] > d[i]:
        i += 1
    k = i + lo
    a, b, c = ac[k - 1:k + 2]
    return sr / (k + 0.5 * (a - c) / (a - 2 * b + c))


def harmonics(x, sr, f):
    n = len(x)
    spectrum = np.abs(np.fft.rfft(x * np.hanning(n), 8 * n))
    at = [int(h * f * 8 * n / sr) for h in range(1, 41) if h * f < 0.45 * sr]
    return 20 * np.log10([spectrum[max(0, i - 9):i + 10].max() + 1e-12 for i in at])


def shape(kind, a, n):
    if kind == "pulse":
        return np.abs(np.sin(np.pi * n * a)) * 4 / (np.pi * n)
    return np.hypot((1 - a) * np.where(n % 2 == 1, 8 / (np.pi * n) ** 2, 0), a * 2 / (np.pi * n))


def model(kind, a, fc, k, f):
    ladder = np.abs((1 + k) / ((1 + 1j * f / fc) ** 4 + k))
    return 20 * np.log10(shape(kind, a, np.arange(1, len(f) + 1)) * ladder + 1e-5)


def fit(h, f):
    w = np.clip((h - h.max() + 60) / 30, 0.03, 1)
    fs = f * np.arange(1, len(h) + 1)
    floor = lambda x: np.maximum(x, x.max() - 62)

    def error(p, kind, a):
        fc, k = 2 ** p[0], p[1]
        if not (0 <= k < 3.95 and 20 < fc < 4e4):
            return 1e4
        d = floor(h) - floor(model(kind, a, fc, k, fs))
        d -= (w * d).sum() / w.sum()
        return np.sqrt((w * d * d).sum() / w.sum())

    def filtered(kind, a):
        start = min((error((fc, k), kind, a), fc, k) for fc in np.arange(6, 15.2, 0.7) for k in (0, 1.5, 3))
        r = minimize(error, start[1:], (kind, a), "Nelder-Mead", options=dict(xatol=2e-3, fatol=1e-3, maxiter=150))
        return r.fun, kind, a, 2 ** r.x[0], r.x[1]

    fits = [filtered("pulse", a) for a in np.linspace(0.04, 0.5, 47)] + [filtered("saw share", a) for a in np.linspace(0, 1, 41)]
    _, kind, a, *_ = min(fits)
    step, top = (0.01, 0.5) if kind == "pulse" else (0.025, 1)
    fits += [filtered(kind, b) for b in np.linspace(max(0, a - step), min(top, a + step), 21) if b > 0 or kind != "pulse"]
    best = min(fits)
    near = [f[2] for f in fits if f[1] == kind and f[0] < best[0] + 0.25]
    return (*best, min(near), max(near))


def wander(x, sr, f):
    """Standard deviation in cents, from the phase of the first harmonic after 0.45 s, while the note is loud."""
    size = (int(sr / f * 4) | 1) * 3
    window = np.hanning(size)
    z = np.convolve(x * np.exp(-2j * np.pi * f * np.arange(len(x)) / sr), window / window.sum(), "same")[int(0.45 * sr):]
    if len(z) < 2 * sr:
        return None
    quiet = np.abs(z) < 0.35 * np.abs(z[0])
    z = z[:(np.argmax(quiet) if quiet.any() else len(z)) - size]
    step = int(0.05 * sr)
    if len(z) < 1.5 * sr:
        return None
    c = 1200 * np.log2(1 + np.diff(np.unwrap(np.angle(z))[::step]) * sr / (2 * np.pi * step * f))
    t = np.arange(len(c))
    return (c - np.polyval(np.polyfit(t, c, 1), t)).std()


def row(path):
    x, sr = sf.read(path, dtype="float32", always_2d=True)
    x, size, found = x.mean(1), int(0.3 * sr), []
    for t in (0.06, 0.4, 1.0):
        z = x[int(t * sr):int(t * sr) + size]
        if len(z) == size and np.sqrt((z ** 2).mean()) > 2e-3 and (f := pitch(z, sr)) > 25:
            h = harmonics(z, sr, f)
            found.append((*fit(h, f), f, h[1:4] - h[0]))
    if not found:
        return Path(path).stem, None, None
    best = min(found, key=lambda r: r[0])
    return Path(path).stem, best, wander(x, sr, best[7])


if __name__ == "__main__":
    with Pool(AT_ONCE) as pool:
        rows = list(pool.imap_unordered(row, sys.argv[1:]))
    for name, r, cents in sorted((r for r in rows if r[1]), key=lambda r: r[1][0]):
        err, kind, a, fc, k, lo, hi, f, h = r
        w = "" if cents is None else f"  wander {cents:.2f} cents"
        print(f"{name}: {f:.1f} Hz, harmonics {' '.join(f'{v:.1f}' for v in h)} dB, {kind} {a:.3f} ({lo:.3f} to {hi:.3f}), "
              f"error {err:.2f} dB, cutoff {fc:.0f} Hz, feedback {k:.2f}{w}")
    for name, r, _ in rows:
        if not r:
            print(f"{name}: skipped, no steady pitch found")
