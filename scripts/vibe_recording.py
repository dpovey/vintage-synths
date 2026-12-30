#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy", "numba"]
# ///
"""The model of the Uni-Vibe's lamp and stages against a recording of an original: a chord that rings on while the effect moves it.

  scripts/vibe_recording.py FILE.wav [START SECONDS]

Each partial of the chord is followed on its own, its slow decay taken away, and the turns laid over each other. The model gets the speed that is found
in the recording and is tried at each INTENSITY; only the moment at which its turn starts is free. That and the choice of INTENSITY can make anything agree
a little, so three controls get the same freedom: the model run backwards, its partials exchanged at random, and a plain sweep, as quick up as down. For notes/phase-se68.md, which names the recordings.
"""
import sys
import numpy as np
from scipy import signal
from scipy.io import wavfile
import vibe_lamp as lamp
import vibe_notches as notch

MOMENTS, HOP, WINDOW = 64, 128, 4096


def level(x):
    return 20 * np.log10(np.abs(x) + 1e-7)


def partials(x, sr):
    """The strong ones that stand apart, 70 to 2000 Hz."""
    size = 1 << 19
    y, f = level(np.fft.rfft(x * np.hanning(len(x)), size)), np.fft.rfftfreq(size, 1 / sr)
    at, _ = signal.find_peaks(y, distance=int(35 / f[1]), prominence=15)
    at = [i for i in at if 70 < f[i] < 2000 and y[i] > y.max() - 58]
    # not in the foot of a much louder neighbour
    return np.array([f[i] for i in at if all(y[j] - y[i] < 25 or abs(f[j] - f[i]) > 90 for j in at)])


def movement(x, sr, hz):
    """Each partial's level in dB over time, without its decay."""
    w, t = np.hanning(WINDOW) / np.hanning(WINDOW).sum(), np.arange(len(x)) / sr
    y = np.array([level(signal.fftconvolve(x * np.exp(-2j * np.pi * f * t), w, "same")[::HOP]) for f in hz])
    t = t[::HOP]
    keep = (t > .3) & (t < t[-1] - .1)
    t, y = t[keep], y[:, keep]
    return t, np.array([e - np.polyval(np.polyfit(t, e, 3), t) for e in y])


def speed(t, y):
    def left(hz):
        a = np.stack([g(2 * np.pi * k * hz * t) for k in (1, 2, 3, 4) for g in (np.cos, np.sin)], 1)
        return np.sum((y.T - a @ np.linalg.lstsq(a, y.T, rcond=None)[0]) ** 2)
    rough = min(np.arange(.8, 8, .02), key=left)
    return min(np.arange(rough - .02, rough + .02, .002), key=left)


def folded(t, y, hz, which=None):
    turns = t * hz
    moment = (turns % 1 * MOMENTS).astype(int)
    use = np.ones(len(t), bool) if which is None else turns.astype(int) % 2 == which
    m = np.array([[np.median(e[(moment == k) & use]) for k in range(MOMENTS)] for e in y])
    return m - m.mean(1, keepdims=True)


def model(hz, intensity, f, sr):
    ohms = lamp.sensors(lamp.pack(*lamp.IN_USE), hz, intensity, 2 * MOMENTS)[0] * 1e6
    y = np.array([np.abs(1 + notch.wet(r, f)) for r in ohms.T]).T
    # as blurred as the recording is by the window that looks at it
    blur = np.hanning(max(1, round(WINDOW * hz / sr * 2 * MOMENTS)) + 2)
    y = np.array([np.convolve(np.tile(e, 3), blur / blur.sum(), "same")[2 * MOMENTS:4 * MOMENTS:2] for e in y])
    return level(y) - level(y).mean(1, keepdims=True), ohms


def match(ours, real):
    """dB rms off and correlation, with the turn started where it is nearest."""
    off, k = min((np.sqrt(np.mean((np.roll(ours, k, 1) - real) ** 2)), k) for k in range(MOMENTS))
    return off, np.corrcoef(np.roll(ours, k, 1).ravel(), real.ravel())[0, 1]


def even_sweep(ohms, f):
    y = np.array([level(1 + notch.wet(np.full(4, r), f)) for r in ohms]).T
    return y - y.mean(1, keepdims=True)


def main(file, start=0., seconds=None):
    sr, x = wavfile.read(file)
    x = x[int(start * sr):int((start + seconds) * sr) if seconds else None]
    x = (x.mean(1) if x.ndim > 1 else x) / 32768
    f = partials(x, sr)
    t, y = movement(x, sr, f)
    hz = speed(t, y)
    real = folded(t, y, hz)
    odd, even = folded(t, y, hz, 1), folded(t, y, hz, 0)
    rms = lambda e: np.sqrt(np.nanmean(e ** 2))
    print(f"{hz:.2f} turns a second; partials at {np.round(f).astype(int).tolist()} Hz")
    print(f"they move by {rms(real):.1f} dB rms, and odd turns differ from even ones by {rms(odd - even):.1f}")
    ours = {i: model(hz, i, f, sr) for i in (3, 4, 5, 6, 7, 8, 8.5, 9, 9.5, 10)}
    for intensity, (y, ohms) in ours.items():
        off, alike = match(y, real)
        print(f"INTENSITY {intensity:4}: {off:.1f} dB off, correlation {alike:.2f}; sensor 1 from {ohms[0].min() / 1e3:.0f} k to {ohms[0].max() / 1e6:.2f} M")
    most = lambda ys: max(match(y, real)[1] for y in ys)
    backwards = most(y[:, ::-1] for y, _ in ours.values())
    dice = np.random.default_rng(0)
    mixed = [most(y[p] for y, _ in ours.values()) for p in (dice.permutation(len(f)) for _ in range(100))]
    turn = .5 + .5 * np.cos(2 * np.pi * np.arange(MOMENTS) / MOMENTS)
    plain = most(even_sweep(low * (high / low) ** turn, f) for low in (8e3, 18e3, 40e3, 80e3) for high in (.3e6, .8e6, 2e6, 4e6))
    print(f"controls, the best correlation of each: backwards {backwards:.2f}; partials exchanged {np.median(mixed):.2f}, at most {max(mixed):.2f} of 100; a plain sweep {plain:.2f}")


if __name__ == "__main__":
    main(sys.argv[1], *map(float, sys.argv[2:4]))
