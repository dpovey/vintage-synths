#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""How the delay of a recorded flanger moves, for notes/flange-eh78.md, which names the recordings.

  uv run scripts/mistress_recording.py DRY.wav WET.wav [--plot FILE.png]     both of the same playing, from the same moment
  uv run scripts/mistress_recording.py DRY.wav WET.wav --loudness            whether the delayed sound adds to the dry one or cancels it
  uv run scripts/mistress_recording.py DRY.wav --loudness                    the same for two flangers made up from the dry sound, one of each kind

The wet sound's spectrum over the dry one's, turned into an answer to a click, shows the delayed sound as a peak that wanders. Of our pedal's sweep (its triangle, its RANGE and the law
of its clock) the RATE, RANGE and moment are looked for that lie on that peak. What says that it isn't chance: the same sweep at other moments, and how near the next best is.

`--loudness` leaves out which way up the sounds are. How much louder the wet spectrum is than the dry one has a ripple along the frequencies, whose peaks lie at whole turns of the delay
if the two add and halfway between if they cancel; a triangle is looked for, of any speed and reach, along which that ripple is strongest. The true kind stands out from the same sweep at other
moments; the other kind finds something too, but weaker.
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

def ripples(dry, wet, rate, delays):
    """For each moment and delay, how strongly the wet sound's gain in nepers goes like a cosine that is highest at whole turns of the delay. And the moments."""
    long = 4096
    n = (min(len(dry), len(wet)) - long) // HOP
    w, hz = np.hanning(long), np.fft.rfftfreq(long, 1 / rate)
    band = (hz > 90) & (hz < 3500)
    power = lambda x: np.abs(np.array([np.fft.rfft(x[i * HOP:i * HOP + long] * w)[band] for i in range(n)])) ** 2
    a, b = power(dry), power(wet)
    # only where the dry sound has something to say
    good = (a > 1e-2 * a.max(1)[:, None]) & (a.sum(1) > 1e-3 * a.sum(1).max())[:, None]
    many = np.maximum(good.sum(1), 1)[:, None]
    gain = np.where(good, np.log((b + 1e-9) / (a + 1e-9)) / 2, 0)
    gain = np.where(good, gain - gain.sum(0) / np.maximum(good.sum(0), 1), 0)
    gain = np.clip(np.where(good, gain - gain.sum(1)[:, None] / many, 0), -1.5, 1.5)
    waves = np.cos(2 * np.pi * hz[band][:, None] * delays)
    mean = good @ waves / many
    size = good @ waves ** 2 - mean ** 2 * many
    return np.where(many > 25, (gain @ waves - gain.sum(1)[:, None] * mean) / np.maximum(size, 1), 0), (np.arange(n) * HOP + long / 2) / rate

def triangle(t, turn, start, low, high): return low + (high - low) * (1 - np.abs(2 * ((t / turn + start) % 1) - 1))

def by_loudness(dry, wet, rate, turns):
    delays = np.arange(.15e-3, 10e-3, .04e-3)
    m, t = ripples(dry, wet, rate, delays)
    def score(p):
        x = np.clip((triangle(t, *p) - delays[0]) / (delays[1] - delays[0]), 0, len(delays) - 1.001); i = x.astype(int); k = np.arange(len(t))
        return (m[k, i] * (1 - x + i) + m[k, i + 1] * (x - i)).mean()
    for sign, name in ((1, "adds"), (-1, "cancels")):
        found = sorted(((sign * score(p), p) for turn in turns for start in np.arange(0, 1, .04) for low in (.2e-3, .5e-3, 1e-3, 1.6e-3) for high in np.arange(1.5e-3, 9.6e-3, .5e-3)
                        if high > low + .7e-3 for p in [(turn, start, low, high)]), reverse=True)
        rng, best = np.random.default_rng(0), []
        for value, now in found[:6]:
            now = np.array(now)
            for i in range(1500):
                p = now + rng.normal(size=4) * [.03, .01, 6e-5, 1.2e-4] * .997 ** i
                if p[2] >= .15e-3 and (s := sign * score(p)) > value: value, now = s, p
            best.append((value, tuple(now)))
        value, (turn, start, low, high) = max(best)
        others = max(sign * score((turn, start + k / 12, low, high)) for k in range(1, 12))
        print(f"  if it {name}: {value:.3f} along a triangle of {turn:.2f} s, {low * 1e3:.2f} to {high * 1e3:.2f} ms; the same at other moments at most {others:.3f}", flush=True)

def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("dry"); p.add_argument("wet", nargs="?"); p.add_argument("--plot", help="a picture of the answers, with the sweep that was found")
    p.add_argument("--loudness", action="store_true", help="whether the two add or cancel, from how loud each frequency is alone")
    a = p.parse_args()
    if not a.wet:
        if not a.loudness: p.error("the wet recording is missing")
        rate, dry = read(a.dry)
        at = np.arange(len(dry))
        late = np.interp(at - rate * triangle(at / rate, 4.59, .212, .27e-3, 4.5e-3), at, dry)
        for sign in (1, -1):
            print(f"made up, 4.59 s, 0.27 to 4.50 ms, then overdriven; it {'adds' if sign > 0 else 'cancels'}:")
            by_loudness(dry, np.tanh(8 / np.abs(dry).max() * (dry + sign * late)), rate, np.arange(3.5, 6, .1))
        return
    (rate, dry), (other, wet) = read(a.dry), read(a.wet)
    if rate != other: sys.exit("the files have different sample rates")
    if a.loudness: return by_loudness(dry, wet, rate, np.r_[np.arange(1.2, 8, .1), np.arange(8, 26, .5)])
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
