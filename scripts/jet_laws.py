# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""Works out the laws of Octa-R81's controls from the values in the Jupiter-8's drawings (service notes, second edition). `plugins/octar81/src/laws.rs` has the
results. Voltages of the panel's controls run from 0 to 5 V; a transistor with its base at ground turns them into an amplifier's current, less 0.6 V.

  uv run scripts/jet_laws.py"""
import numpy as np
from scipy.optimize import brentq
PAIR = 0.0517
soft = lambda v: 0.06 * np.logaddexp(0, v / 0.06)      # a junction starting to conduct, about

print('SOURCE MIX, p. 36: IC2, D1, D2, and TR5 and TR12 on the module board')
def one(v):
    # - input at 0 V: 39 k from the control, 120 k from -15 V, 56 k round, and D1 from the tap between 27 k and 150 k to -15 V
    f = lambda o: v / 39e3 - 15 / 120e3 + o / 56e3 + diode((o / 27e3 - 15 / 150e3) / (1 / 27e3 + 1 / 150e3), 0.0, 27e3 * 150e3 / 177e3)
    return brentq(f, -30, 30)
def diode(tap, to, r):
    """What flows from a tap behind r through a diode."""
    i = lambda d: 2.5e-9 * (np.exp(d / 0.0452) - 1)
    d = brentq(lambda d: tap - to - d - r * i(d), -40, 0.9); return i(d)
def two(v):
    p = v * 47 / 377
    f = lambda o: (o - p) / 120e3 - p / 12e3 + diode((o / 39e3 - 15 / 220e3) / (1 / 39e3 + 1 / 220e3), p, 39e3 * 220e3 / 259e3)
    return brentq(f, -30, 30)
a, b = soft(one(0.0) - 0.6), soft(two(5.0) - 0.6)
for k in range(11): print(f'  {k}: VCO-1 {soft(one(k / 2) - 0.6) / a:.3f}, VCO-2 {soft(two(k / 2) - 0.6) / b:.3f}')

print('sine, p. 12: TR11 folds the saw to 5.3 V from top to bottom, which goes through 125 k into two diodes and 47 k, then 11 times')
def shape(t, amps): return brentq(lambda y: (t * 2.65 - y) / 125e3 - y / 47e3 - 2 * amps * np.sinh(y / 0.0452), -2, 2)
amps = brentq(lambda i: 11 * shape(1.0, i) - 5, 1e-12, 1e-7)
p = np.arange(4096) / 4096; tri = 1 - 4 * np.abs((p + 0.75) % 1 - 0.5); y = np.array([shape(t, amps) for t in tri]); h = np.abs(np.fft.rfft(y))
print(f'  diodes of {amps:.1e} A give the +-5 V that is drawn; third harmonic {20 * np.log10(h[3] / h[1]):.1f} dB, fifth {20 * np.log10(h[5] / h[1]):.1f}')
t = np.linspace(0, 1, 201); y = np.array([11 / 5 * shape(t, amps) for t in t]); m = np.stack([t ** k for k in (1, 3, 5, 7, 9)], 1); c = np.linalg.lstsq(m, y, rcond=None)[0]
print('  as t, t^3 to t^9:', np.round(c, 4), f'within {np.abs(m @ c - y).max():.4f}')

print('HPF, p. 12: 22 k and 1 M into TR18, 680 p, 470 of 150 k')
for k in (0, 1, 2, 5, 10):
    i = soft(((k / 2 - 0.6) / 22e3 + 14.4 / 1e6) * 22e3) / 22e3
    print(f'  {k}: {i / PAIR * 470 / 150470 / (2 * np.pi * 680e-12):.0f} Hz')

print('VCF LFO MOD, section 23: a square of 4186 Hz comes out half as high when the LFO is down, CUTOFF at 10')
n = np.arange(1, 400, 2); th = np.arange(4000) / 4000
for stages in (2, 4):
    pp = lambda fc: np.ptp(np.imag((4 / np.pi / n / (1 + 1j * n * 4186 / fc) ** stages) @ np.exp(2j * np.pi * n[:, None] * th)))
    fc = brentq(lambda f: pp(f) - 1.0, 300, 18350); print(f'  {6 * stages} dB: {fc:.0f} Hz, {np.log2(18350 / fc):.2f} octaves below')

print('ENV KEY FOLLOW, p. 12 and 36: the share of its cycle in which IC35 lets the envelope run')
for key in (36, 48, 60, 72, 84, 96):
    v = (56 * (key - 60) / 12 + 27 * 15) / 83; t = 35 / 27.06
    print(f'  {key}: {min(1, -np.log(1 - min(v / 7.5, 0.9999) * (1 - np.exp(-t))) / t):.2f}')

print('PULSE WIDTH MOD, p. 12: 1 k across IC20, so that the pair is far past straight')
for name, volts, ohms in (('manual', 15 * 18 / 40, 9.9e3), ('LFO up', 5 * 30 / 45 + 10 * 15 / 45, 10e3), ('LFO middle', 10 * 15 / 45, 10e3), ('envelope', 10 * 15 / 33, 8.2e3)):
    print(f'  {name}: {volts * 1e3 / (ohms + 40e3) * 1e3:.0f} mV, tanh {np.tanh(volts * 1e3 / (ohms + 40e3) / PAIR):.3f}')

print('sliders with a resistor at the wiper, p. 23: what 5 comes to')
def taper(x, to_top=np.inf, to_ground=np.inf, foot=0.0):
    a = 1 / (1 / max(1e4 * (1 - x), 1e-3) + 1 / to_top); b = 1 / (1 / max(1e4 * x + foot, 1e-3) + 1 / to_ground); return b / (a + b)
for name, how in (('attack, decay, release', dict(to_top=4.7e3)), ('LFO delay', dict(to_top=6.8e3)), ('VCO LFO MOD', dict(to_ground=4.7e3, foot=560)), ('VCO ENV MOD', dict(foot=560))):
    print(f'  {name}:', ' '.join(f'{taper(k / 10, **how):.3f}' for k in range(11)))
