# /// script
# dependencies = ["numpy", "scipy", "pillow"]
# ///
"""Which capacitor lifts the treble in the Deluxe Electric Mistress, 500 or 300 pF: the pedal's circuit fitted to Ralf Metzger's measured curves of one, for notes/flange-eh78.md.

  uv run scripts/mistress_curves.py comb_dem2.gif comb_dem2_fb.gif

The two plots are on Metzger's pages, which the note links: version 2 with the sweep stopped, COLOR down and COLOR up. The delay and the two trimmers are free in each fit, the level isn't
compared, and what lies more than 14 dB below the loudest is left out, since the plots smooth the notches. It needs no ngspice: the circuit is solved here, with the chip's own loss.
"""
import sys
import numpy as np
from PIL import Image
from scipy.optimize import minimize

HERTZ = np.geomspace(110, 8500, 260)

def gain(hz, color, delay, c6, trim, feedback):
    """From the first capacitor to the output, for COLOR at 0 to 1; `trim` and `feedback`: ohms of the two trimmers."""
    s, names = 2j * np.pi * hz, {}
    parts = [("in", "a", 1 / (s * 27e-9)), ("a", "m1", 390e3), ("m1", "o1", 390e3), ("o1", "b", 1 / (s * 33e-9)), ("b", "m2", 1e5), ("m2", "o2", 1e5), ("m2", "o2", 1 / (s * 56e-12)),
             ("p2", 0, 1e5), ("p2", "c", 240e3), ("c", "o2", 1 / (s * c6)), ("chip", "w", 1400), ("w", 0, trim), ("w", "m3", 160e3), ("w", "p3", 47e3), ("p3", 0, 1 / (s * 4.7e-6)),
             ("o2", "d", 1 / (s * 100e-9)), ("d", "m3", 160e3), ("m3", "o", 1e5), ("m3", "e", 68e3), ("e", "o", 1 / (s * 1e-9)), ("m3", "o", 1 / (s * 180e-12)),
             ("o", "f", 68e3), ("o", "f", 1 / (s * 33e-9)), ("f", "g", feedback), ("g", "p1", max((1 - color) * 1e4, 1e-3)), ("p1", "h", max(color * 1e4, 1e-3)), ("h", 0, 1 / (s * 33e-6)),
             ("o", "out", 1 / (s * 4.7e-6)), ("out", 0, 47e3)]
    for a, b, _ in parts:
        for x in (a, b):
            if x: names.setdefault(x, len(names))
    n = len(names)
    m, right = np.zeros((n + 5, n + 5), complex), np.zeros(n + 5, complex)
    for a, b, z in parts:
        for x, y in ((a, b), (b, a)):
            if not x: continue
            m[names[x], names[x]] += 1 / z
            if y: m[names[x], names[y]] -= 1 / z
    # the chip: its delay, the hold of a clock period, and what each stage leaves behind, as in crates/synth-dsp/src/bucket.rs
    clock = 256 / delay
    lost = .05 + .36 * clock * 1e-6
    share = np.array([1, lost, lost ** 2 / 2, lost ** 3 / 6])
    chip = 1.254 * np.exp(-s * delay) * np.sinc(hz / clock) * (share / share.sum() * np.exp(-s / clock) ** np.arange(4)).sum()
    m[names["in"], n] = m[n, names["in"]] = right[n] = 1
    m[names["chip"], n + 1] = m[n + 1, names["chip"]] = 1
    m[n + 1, names["o2"]] = -chip
    for k, (plus, minus, out) in enumerate((("p1", "m1", "o1"), ("p2", "m2", "o2"), ("p3", "m3", "o")), n + 2):
        m[names[out], k] = m[k, names[plus]] = 1
        m[k, names[minus]] = -1
    return np.linalg.solve(m, right)[names["out"]]

def curve(file):
    """The red line of a plot, in dB at HERTZ. The axes, in the file's own pixels: 100 Hz at 18.5, a decade in 223.75; 0 dB at 9.5, 10 dB in 28.8."""
    a = np.asarray(Image.open(file).convert("RGB")).astype(int)
    red = (a[..., 0] > 200) & (a[..., 1] < 120) & (a[..., 2] < 120)
    x = np.flatnonzero(red.any(0))
    y = np.array([np.flatnonzero(red[:, i]).mean() for i in x])
    return np.interp(HERTZ, 10 ** (2 + (x + .25 - 18.5) / 223.75), -(y + .25 - 9.5) / 2.88)

if __name__ == "__main__":
    if len(sys.argv) != 3: sys.exit(__doc__)
    for file, color in zip(sys.argv[1:], (0, 1)):
        measured = curve(file)
        for c6 in (500e-12, 300e-12):
            def off(p):
                ours = np.array([20 * np.log10(abs(gain(hz, color, p[0] * 1e-3, c6, np.clip(p[1], 1, 10) * 1e3, np.clip(p[2], 14, 90) * 1e3)) + 1e-9) for hz in HERTZ])
                there = (ours > ours.max() - 14) & (measured > measured.max() - 14)
                e = (ours - measured)[there]
                return np.sqrt(np.mean(np.clip(e - np.median(e), -8, 8) ** 2))
            best = min((minimize(off, start, method="Nelder-Mead", options=dict(maxiter=70, xatol=1e-3, fatol=1e-3)) for start in ([2.44, 7.7, 18], [2.44, 9.9, 25])), key=lambda r: r.fun)
            print(f"COLOR {'up' if color else 'down'}, {c6 * 1e12:.0f} pF: {best.fun:.2f} dB rms off, with {best.x[0]:.3f} ms, {best.x[1]:.1f} k at the gain trimmer and {best.x[2]:.0f} k at the feedback's", flush=True)
