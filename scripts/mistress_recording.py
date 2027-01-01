#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""How the delay of a recorded flanger moves, for notes/flange-eh78.md, which names the recordings.

  uv run scripts/mistress_recording.py DRY.wav WET.wav [--plot FILE.png]     both of the same playing, from the same moment

The wet sound's spectrum over the dry one's, turned into an answer to a click, shows the delayed sound as a peak that wanders. Of our pedal's sweep (its triangle, its RANGE and the law
of its clock) the RATE, RANGE and moment are looked for that lie on that peak. What says that it isn't chance: the same sweep at other moments, and how near the next best is.
"""
import argparse, sys
import numpy as np
from scipy.io import wavfile

LENGTH, HOP = 8192, 1024
# the modulator of `crates/synth-dsp/src/fx/flange_circuit.rs`: supply, stops, divider
VA, VB, HIGH, LOW, VB_OHMS = 14.4 * 3.22 / 7.12, 14.4 * .82 / 7.12, 13.1, .65, 725.6

def read(name):
    rate, x = wavfile.read(name)
    x = x / (np.iinfo(x.dtype).max if x.dtype.kind == "i" else 1)
    return rate, x if x.ndim == 1 else x.mean(1)

def answers(dry, wet, rate, longest=.009):
    """For each moment what comes out for a click, by the delay in halves of a sample; 0 where next to nothing plays."""
    n = (min(len(dry), len(wet)) - LENGTH) // HOP
    w, hz = np.hanning(LENGTH), np.fft.rfftfreq(LENGTH, 1 / rate)
    band = (hz > 100) & (hz < 6000)
    out, loud = [], []
    for i in range(n):
        a, b = (np.fft.rfft(x[i * HOP:i * HOP + LENGTH] * w) for x in (dry, wet))
        size = np.abs(a) ** 2
        c = np.fft.irfft(b * a.conj() / (size + .3 * np.median(size[band])) * band, 2 * LENGTH)
        out.append(c[:int(longest * 2 * rate)] / np.abs(c).max()); loud.append(size[band].sum())
    out, loud = np.array(out), np.array(loud)
    return out * (loud > 1e-4 * loud.max())[:, None], (np.arange(n) * HOP + LENGTH / 2) / rate

def sweep(t, ohms, up, start):
    """Seconds of delay at the times `t`: `ohms` of RATE, RANGE turned up by `up`, and the triangle at its top `start` seconds late."""
    low, high = (4 * VA - HIGH) / 3, (4 * VA - LOW) / 3
    each = (ohms + 3.9e3) * 16.5e-6
    fall, rise = (high - low) * each / (HIGH - VA), (high - low) * each / (VA - LOW)
    x = np.mod(t - start, fall + rise)
    share = np.where(x < fall, high - (high - low) * x / fall, low + (high - low) * (x - fall) / rise) * 27 / 74
    v = np.clip(share + (share - VB) * up * 1e5 / (22e3 + VB_OHMS), LOW, HIGH)
    return 1e-3 * (.90503 * v - 1.0301 + .110 / v ** 2), fall + rise

def fit(g, t, rate, sign):
    """The best sweep: how strong the peak is along it on average, and its numbers. `rate`: places in `g` for a second of delay."""
    def score(p):
        x = sweep(t, *p)[0] * rate; i = np.clip(x.astype(int), 0, g.shape[1] - 2); f = np.clip(x - i, 0, 1); k = np.arange(len(t))
        return sign * (g[k, i] * (1 - f) + g[k, i + 1] * f).mean()
    found = []
    for ohms in np.geomspace(5e4, 1e6, 45):
        turn = sweep(t, ohms, 1, 0)[1]
        for up in np.linspace(.1, 1, 13):
            for start in np.arange(0, turn, turn / 40): found.append((score((ohms, up, start)), ohms, up, start))
    found.sort(reverse=True)
    rng, best = np.random.default_rng(0), []
    for first in found[:8]:
        now = first
        for i in range(700):
            wide = .1 * .996 ** i
            p = (np.clip(now[1] * np.exp(wide * rng.normal()), 1, 1e6), np.clip(now[2] + wide * rng.normal(), 0, 1), now[3] + 5 * wide * rng.normal())
            if (s := score(p)) > now[0]: now = (s, *p)
        best.append(now)
    return max(best), score

def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("dry"); p.add_argument("wet"); p.add_argument("--plot", help="a picture of the answers, with the sweep that was found")
    a = p.parse_args()
    (rate, dry), (other, wet) = read(a.dry), read(a.wet)
    if rate != other: sys.exit("the files have different sample rates")
    g, t = answers(dry, wet, rate)
    # which way up the dry sound comes out: at once is dry
    dry_up = np.sign(g[:, 0].sum())
    # the dry sound itself is no delay
    seen = g.copy(); seen[:, :int(.25e-3 * 2 * rate)] = 0
    (best, score), sign = max(((fit(seen, t, 2 * rate, s), s) for s in (1, -1)), key=lambda x: x[0][0][0])
    d, turn = sweep(t, *best[1:])
    others = [score((best[1], best[2], best[3] + turn * k / 12)) for k in range(2, 11)]
    print(f"RATE at {best[1] / 1e3:.0f} k of 1 M, so {turn:.2f} s a turn; RANGE up by {100 * best[2]:.0f} %: {d.min() * 1e3:.2f} to {d.max() * 1e3:.2f} ms")
    # negative for a real pedal whose delayed sound adds: why isn't known, see the note
    print(f"the delayed sound's peak is {'positive' if sign == dry_up else 'negative'} against the dry one's, which doesn't say whether the two add or cancel")
    print(f"along it the peak is {best[0]:.3f} on average; along the same sweep at other moments at most {max(others):.3f}")
    if a.plot:
        import matplotlib; matplotlib.use("Agg"); import matplotlib.pyplot as plt
        plt.figure(figsize=(12, 5)); plt.imshow(dry_up * g.T, aspect="auto", origin="lower", cmap="RdBu_r", vmin=-.6, vmax=.6, extent=[t[0], t[-1], 0, 9])
        plt.plot(t, d * 1e3, "k:", lw=.8); plt.xlabel("seconds"); plt.ylabel("milliseconds"); plt.savefig(a.plot, dpi=90)

if __name__ == "__main__": main()
