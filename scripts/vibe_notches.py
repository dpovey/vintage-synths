#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy"]
# ///
"""Where the notches of the Shin-ei Uni-Vibe's circuit are: the calculation behind notes/phase-se68.md.

Parts from R. G. Keen's drawings (1998); gains and the light sensors' ranges as Darabundit, Wedelich and Bischoff
measured them on one unit (DAFx-19, table 1). Needs numpy. Run it from anywhere; it prints its results.
"""
import numpy as np

CP = np.array([0.015e-6, 0.22e-6, 470e-12, 0.0047e-6])  # each stage's capacitor
CDC, R6 = 1e-6, 4.7e3  # in series with each light sensor
ALPHA = np.array([1.01, 0.98, 0.97, 0.95])  # emitter's gain, and collector's
BETA = np.array([1.11, 1.09, 1.10, 1.09])
DARK = np.array([2.79e6, 2.59e6, 3.32e6, 4.16e6])
MEAN = np.array([0.405e6, 0.233e6, 0.29e6, 0.240e6])
BRIGHT = np.array([12.7e3, 6.86e3, 7.69e3, 6.22e3])
F = np.geomspace(1, 40e3, 400_001)


def corners(ldr, cp=CP):
    return (CDC + cp) / (2 * np.pi * (ldr + R6) * cp * CDC)


def wet(ldr, f=F, cp=CP, alpha=ALPHA, beta=BETA, cdc=CDC):
    """The four stages in a row, from the parts: two voltage dividers added for each."""
    s, out = 2j * np.pi * f, 1.0
    for r, c, a, b in zip(ldr + R6, cp, alpha, beta):
        through_c, through_r = 1 / (s * c), r + 1 / (s * cdc)
        out = out * (a * through_c - b * through_r) / (through_c + through_r)
    return out


def notches(h, f=F):
    """Minima of an even mix with the dry sound: where, and how deep against both in step."""
    m = 20 * np.log10(np.abs(1 + h) / 2)
    at = np.flatnonzero((m[1:-1] < m[:-2]) & (m[1:-1] < m[2:])) + 1
    return [(round(float(f[i]), 1), round(float(m[i]), 1)) for i in at]


def printed(ldr, sr, f, fix):
    """The paper's equations 19 to 21; `fix` puts back the tan() that (20) lacks."""
    z, out = np.exp(-2j * np.pi * f / sr), 1.0
    for w, c, a, b in zip(corners(ldr), CP, ALPHA, BETA):
        t, kc = np.tan(np.pi * w / sr), c / (c + CDC)
        down = (t + 1) + (t - 1) * z
        up_c = (kc * t + 1) + (kc * t - 1) * z
        up_e = (1 - kc) * (1 + z) * (t if fix else 1)
        out = out * (a * up_e - b * up_c) / down
    return out


if __name__ == "__main__":
    for name, ldr in (("dark", DARK), ("mean", MEAN), ("bright", BRIGHT)):
        h = wet(ldr)
        print(f"{name:7} corners Hz {np.round(corners(ldr), 1)}  notches (Hz, dB) {notches(h)}")
        level = 20 * np.log10(np.abs(h[[np.argmin(abs(F - x)) for x in (50, 100, 1000, 10000)]]))
        print(f"{'':7} wet alone at 50, 100, 1000, 10000 Hz: {np.round(level, 1)} dB")
        ideal = wet(ldr, alpha=np.ones(4), beta=np.ones(4), cdc=1.0)
        print(f"{'':7} with ideal stages: {notches(ideal)}")
        swapped = wet(ldr, cp=CP[[0, 1, 3, 2]])
        print(f"{'':7} with the last two capacitors exchanged: {notches(swapped)}")
    f = np.array([50.0, 200.0, 1000.0, 5000.0])
    for fix in (False, True):
        off = 20 * np.log10(np.abs(printed(MEAN, 48e3, f, fix)) / np.abs(wet(MEAN, f)))
        print(f"paper's discrete form, tan() put back: {fix}: level against the circuit {np.round(off, 2)} dB at {f} Hz")
    # stage 3 can turn above half of 48 kHz, where its tan() has no meaning; plain steps, without the tan(), put the notch too low
    true = notches(wet(BRIGHT))[-1][0]
    for sr in (48e3, 96e3):
        f = np.geomspace(1000, 0.49 * sr, 200_001)
        plain = wet(BRIGHT, sr / np.pi * np.tan(np.pi * f / sr))
        ways = {"plain steps": plain} | ({"with tan()": printed(BRIGHT, sr, f, True)} if corners(BRIGHT).max() < sr / 2 else {})
        for name, h in ways.items():
            at = notches(h, f)[-1][0]
            print(f"upper notch, bright, at {sr / 1e3:.0f} kHz, {name}: {at:.0f} Hz, {100 * (at / true - 1):+.1f} %")
    load = 1 / (1 / 220 + 1 / 100)  # k; the volume knob is 100 k
    print(f"mixer: chorus {20 * np.log10(100 / 150):.1f} dB with both in step, vibrato {20 * np.log10(load / (47 + load)):.1f} dB")
