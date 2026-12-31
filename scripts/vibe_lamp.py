#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy", "numba"]
# ///
"""The Shin-ei Uni-Vibe's lamp and light sensors: how the values in `lamp.rs` and `fx/throb.rs` were found.

  scripts/vibe_lamp.py                how well the values in use agree with what was measured (half a minute)
  scripts/vibe_lamp.py --fit [SEED]   finds them again, from a start that the seed moves away from them (a minute)
  ... series=4700 diode=1N4148        either of them with other parts in the oscillator: any argument of vibe_circuit.oscillator_net; 2x1N4148 is two in a row

The oscillator that drives them is ngspice's, from `vibe_circuit.py`. Measured: Darabundit, Wedelich and Bischoff, DAFx-19 paper 31. The points of its figures 8 and 9 were read off the drawings by us.
notes/phase-se68.md has the results and what they mean.
"""
import sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
from numba import njit
from scipy.optimize import least_squares
from cores import AT_ONCE
import vibe_notches as notch
import vibe_circuit as circuit

# Figure 8: the first sensor at 4 Hz and intensity 10, in megohms, at these 64ths of a turn; and the most it reaches at intensities 1 to 10.
# Those are the marks on the knob, 10 its end: the paper has 640 curves, which are 64 speeds at ten intensities, and used the minimum to measure the noise
FALL, FALL_AT = np.array([1.15, 1.12, 1.063, .89, .655, .416, .218, .104, .049, .023]), np.arange(1, 11)
RISE = np.array([.157, .195, .236, .28, .326, .374, .424, .474, .525, .577, .625, .673, .719, .767, .813, .853, .892, .934, .973, 1.006, 1.036, 1.069, 1.102, 1.132, 1.154, 1.176, 1.198])
RISE_AT = np.arange(36, 63)
PEAK = np.array([.279, .342, .525, .669, .782, .903, 1.009, 1.075, 1.158, 1.198])
# Table 1, in megohms: the most, the least and the mean of each sensor over all settings
TABLE = np.stack([notch.DARK, notch.BRIGHT, notch.MEAN], 1) / 1e6
# Figure 9, noise at 2 Hz and intensity 7: the upper notch's highest point, and when it passes others, in 64ths of a turn from there
TOP = 6860
PATH = {627: (-16, 20), 1186: (-14, 16), 2725: (-11, 11), 3792: (-9, 9)}

COLD, LIT_K, LIT_W, SUPPLY, EMITTER = 105.0, 1458.0, 1.12, 21.0, 150.0
SETTINGS = [(f, i) for f in np.geomspace(.87, 7.5, 6) for i in (1, 3, 5, 7, 9, 10)]
HZ = np.geomspace(20, 24e3, 1200)

# What is fitted: heat J/K, colour K, law, where INTENSITY starts to act (marks past 1), the gain of the lamp's transistor;
# then gain, loss, dark (uS) and least (Mohm) of each sensor. Logarithms, but for the law and the dead end.
IN_USE = ([4.167e-05, 20614, 2.0394, 0.872, 514],
          [[9.284e6, 31.72, 0.2865, 0.002284], [2.178e7, 11.23, 0.05668, 0.002673], [8.12e7, 47.23, 0.1667, 0.003273], [7.186e7, 22.02, 0.009899, 0.002965]])
PLAIN = [2, 3]
SHARED = len(IN_USE[0])


def pack(shared, cells):
    x = np.array([v if i in PLAIN else np.log(v) for i, v in enumerate(shared)])
    return np.concatenate([x, np.log(cells).ravel()])


def unpack(x):
    shared = np.exp(x[:SHARED])
    shared[PLAIN] = x[:SHARED][PLAIN]
    return shared, np.exp(x[SHARED:]).reshape(4, 4)


@njit(cache=True)
def driver(g1, before, ohms, gain, v):
    """The lamp's transistor at one moment, its base fed by the volts `before` through the conductance g1. `v` is the volts of base, collector and emitter,
    and starts the search for the next ones. Gives the lamp's current."""
    vt, leak, back, g2, g3, gl, ge = .02585, 1e-14, 4., 1e-5, 1 / 47e3, 1 / ohms, 1 / EMITTER
    for _ in range(60):
        be, bc = min((v[0] - v[2]) / vt, 32.), min((v[0] - v[1]) / vt, 32.)
        f, r = leak * np.exp(be), leak * np.exp(bc)
        sf, sr = f / vt + 1e-12, r / vt + 1e-12
        base, collector = (f - leak) / gain + (r - leak) / back, f - r - (r - leak) / back
        # what each place is out by, and its slopes
        e0 = g1 * (before - v[0]) + g2 * (v[1] - v[0]) - g3 * v[0] - base
        e1 = gl * (SUPPLY - v[1]) - g2 * (v[1] - v[0]) - collector
        e2 = base + collector - ge * v[2]
        a00, a01, a02 = g1 + g2 + g3 + sf / gain + sr / back, -g2 - sr / back, -sf / gain
        a10, a11, a12 = -g2 + sf - sr * (1 + 1 / back), gl + g2 + sr * (1 + 1 / back), -sf
        a20, a21, a22 = -(sf / gain + sf - sr), -sr, ge + sf * (1 + 1 / gain)
        det = a00 * (a11 * a22 - a12 * a21) - a01 * (a10 * a22 - a12 * a20) + a02 * (a10 * a21 - a11 * a20)
        d0 = (e0 * (a11 * a22 - a12 * a21) - a01 * (e1 * a22 - a12 * e2) + a02 * (e1 * a21 - a11 * e2)) / det
        d1 = (a00 * (e1 * a22 - a12 * e2) - e0 * (a10 * a22 - a12 * a20) + a02 * (a10 * e2 - e1 * a20)) / det
        d2 = (a00 * (a11 * e2 - e1 * a21) - a01 * (a10 * e2 - e1 * a20) + e0 * (a10 * a21 - a11 * a20)) / det
        # no junction may open by more than this at once
        most = max(d0 - d2, d0 - d1)
        share = min(1., .06 / most) if most > .06 else 1.
        v[0] += share * d0; v[1] += share * d1; v[2] += share * d2
        if share == 1. and abs(d0) + abs(d1) + abs(d2) < 1e-6: break
    return gl * (SUPPLY - v[1])


@njit(cache=True)
def turn(hz, wave, knob, gain, heat, colour, law, cells, n, turns):
    """The four sensors' megohms at n moments of the last of some turns, and at rest. `wave` is what the oscillator does in one."""
    size = len(wave)
    kelvin, v = 1000., np.array([3.4, 14., 2.7])
    for _ in range(800):
        ohms = COLD * (kelvin / 300) ** 1.2
        amps = driver(0., 0., ohms, gain, v)
        kelvin += 4 * (amps * amps * ohms - LIT_W * (kelvin ** 4 - 300 ** 4) / LIT_K ** 4)
    rest_volts = v[2]
    c4, c5 = wave.mean(), -v[0]
    light = np.exp(-colour * (1 / kelvin - 1 / LIT_K))
    lit = (cells[:, 0] * light / cells[:, 1]) ** (1 / law)
    rest = 1 / (lit + cells[:, 2]) + cells[:, 3]
    # the knob is a source behind a resistor
    ra, rb = max(1., 50e3 * (1 - knob)), max(1., 50e3 * knob)
    share, g1 = rb / (ra + rb), 1 / (ra * rb / (ra + rb) + 4.7e3)
    sub = max(1, int(np.ceil(1 / (hz * n) / 6e-4)))
    h, out = 1 / (hz * n * sub), np.empty((4, n))
    for _ in range(turns):
        for k in range(n):
            for s in range(sub):
                ohms = COLD * (kelvin / 300) ** 1.2
                at = (k + s / sub) / n * size
                i = int(at)
                e = wave[i % size] + (at - i) * (wave[(i + 1) % size] - wave[i % size])
                amps = driver(g1, (e - c4) * share - c5, ohms, gain, v)
                i5 = g1 * ((e - c4) * share - c5 - v[0])
                c4 += h * (e - c4 - (e - c4) * share + ra * rb / (ra + rb) * i5) / ra / 10e-6
                c5 += h * i5 / 10e-6
                kelvin = max(300., kelvin + h / heat * (amps * amps * ohms - LIT_W * (kelvin ** 4 - 300. ** 4) / LIT_K ** 4))
                light = np.exp(-colour * (1 / kelvin - 1 / LIT_K))
                for c in range(4):
                    lit[c] = (lit[c] + h * cells[c, 0] * light) / (1 + h * cells[c, 1] * lit[c] ** (law - 1))
            for c in range(4):
                out[c, k] = 1 / (lit[c] + cells[c, 2]) + cells[c, 3]
    return out, rest, rest_volts


PEDAL, WAVES = {}, {}
def travel(intensity, dead):
    return max(0., (intensity - 1 - dead) / (9 - dead))
def wave(hz, intensity):
    """One turn of the oscillator in ngspice, with the pedal where it gives this speed at the most INTENSITY, and with the load of this one."""
    if hz not in PEDAL:
        # the speed goes by the resistor beside each capacitor, 220 k across the pedal's
        low, high = 0., 130e3
        for _ in range(12):
            PEDAL[hz] = (low + high) / 2 if high < 2e3 else (max(low, 200.) * high) ** .5
            got, _ = circuit.one_turn(PEDAL[hz])
            if abs(got / hz - 1) < 2e-3: break
            low, high = (PEDAL[hz], high) if got > hz else (low, PEDAL[hz])
    if (hz, intensity) not in WAVES:
        WAVES[hz, intensity] = circuit.one_turn(PEDAL[hz], knob=travel(intensity, IN_USE[0][3]))[1]
    return WAVES[hz, intensity]


def waves():
    """All that the comparison needs, some at a time."""
    need = {(f, i) for f, i in SETTINGS} | {(4., i) for i in range(1, 11)} | {(2., 7)}
    with ThreadPoolExecutor(AT_ONCE) as pool:
        list(pool.map(lambda f: wave(f, 10), {f for f, _ in need}))
        list(pool.map(lambda s: wave(*s), need))


def sensors(x, hz, intensity, n=128):
    (heat, colour, law, dead, gain), cells = unpack(x)
    return turn(hz, wave(hz, intensity), travel(intensity, dead), gain, heat, colour, law, cells, n, max(3, int(2 * hz)))


def upper_notch(megohms):
    found = notch.notches(notch.wet(megohms * 1e6, HZ), HZ)
    return found[-1][0] if found else 20.


def compare(x):
    """Everything the fit looks at: figure 8, table 1 and the highest point of figure 9."""
    four, rest, _ = sensors(x, 4., 10)
    first, most = four[0], four[0].argmax()
    at = lambda when: np.interp((most + (when - 62.5) * 2) % 128, np.arange(129), np.append(first, first[0]))
    peak = np.array([rest[0], *(sensors(x, 4., i)[0][0].max() for i in range(2, 10)), first.max()])
    every = np.concatenate([sensors(x, f, i)[0] for f, i in SETTINGS], 1)
    table = np.stack([every.max(1), every.min(1), every.mean(1)], 1)
    top = upper_notch(sensors(x, 2., 7)[0].min(1))
    return at(FALL_AT), at(RISE_AT), peak, table, top


def misses(x):
    fall, rise, peak, table, top = compare(x)
    near = lambda model, drawn: (model - drawn) / (.03 + .05 * drawn)
    _, cells = unpack(x)
    alike = np.log(cells[1:] / cells[0]).ravel()   # the four are of one kind, so not further apart than they need to be
    r = np.concatenate([near(fall, FALL), .7 * near(rise, RISE), 2 * np.log(peak / PEAK) / .06, 2 * np.log(table / TABLE).ravel() / .1, [4 * np.log(top / TOP) / .1], .3 * alike])
    return np.nan_to_num(r, nan=1e3, posinf=1e3, neginf=-1e3)


def report(x):
    shared, cells = unpack(x)
    print("heat {:.4g} J/K, colour {:.0f} K, law {:.4f}, INTENSITY acts from {:.3f} marks past 1, the transistor's gain {:.0f}".format(*shared))
    print(f"at rest {sensors(x, 4., 1)[2]:.2f} V")
    for i, c in enumerate(cells):
        print(f"sensor {i + 1}: gain {c[0]:.4g}, loss {c[1]:.4g}, dark {c[2]:.4g} uS, least {c[3] * 1e6:.0f} ohms")
    fall, rise, peak, table, top = compare(x)
    print("fitted. Figure 8, falling:", np.round(fall, 3), "\n                   drawn:", FALL)
    print("                  rising:", np.round(rise[::4], 3), "\n                   drawn:", RISE[::4])
    print("  the most at intensity 1 to 10, of the drawn:", np.round(peak / PEAK, 2))
    print("  most, least and mean of each sensor, of table 1:", np.round(table / TABLE, 2).tolist())
    print(f"  figure 9's notch goes up to {top:.0f} Hz; drawn {TOP}")
    path = np.array([upper_notch(r) for r in sensors(x, 2., 7)[0].T])
    path = np.roll(path, 64 - path.argmax())
    print("not fitted. When that notch passes, in 64ths of a turn from its highest point:")
    for hz, drawn in PATH.items():
        if path.max() < hz: continue
        print(f"  {hz} Hz: {(np.flatnonzero(path[:65] >= hz)[0] - 64) / 2:.1f} and {np.flatnonzero(path[64:] <= hz)[0] / 2:.1f}; drawn {drawn[0]} and {drawn[1]}")


def fit(seed):
    x = pack(*IN_USE)
    # colour: light of 700 nm at the reddest, past which such a sensor sees little; gain: 2SC828s were sold with up to 520
    low = pack([5e-6, 20550, 1.05, 0, 100], [[1e3, .05, 1e-3, 1e-4]] * 4)
    high = pack([5e-4, 4e4, 3, .95, 520], [[1e9, 1e3, .35, .0125]] * 4)
    scale = np.array([.1, .1, .1, .2, .1] + [.4, .3, .3, .3] * 4)
    start = np.clip(x + 2 * scale * np.random.default_rng(seed).normal(size=len(x)), low + 1e-3, high - 1e-3)
    s = least_squares(misses, start, bounds=(low, high), x_scale=scale, loss="soft_l1", f_scale=2, diff_step=2e-3, max_nfev=40)
    print(f"seed {seed}: misses {s.cost:.1f}, those in use {cost(x):.1f}; {s.nfev} steps")
    report(s.x)


def cost(x):
    z = (misses(x) / 2) ** 2
    return .5 * 4 * np.sum(2 * (np.sqrt(1 + z) - 1))


if __name__ == "__main__":
    for name, value in (a.split("=", 1) for a in sys.argv[1:] if "=" in a):
        circuit.PLAYED[name] = {"1N4148": circuit.SIGNAL_DIODE, "2x1N4148": "IS=4e-9 N=3.8"}[value] if name == "diode" else float(value)
    waves()
    if "--fit" in sys.argv:
        fit(int(([a for a in sys.argv[2:] if a.isdigit()] or ["0"])[0]))
    else:
        print(f"misses {cost(pack(*IN_USE)):.1f}")
        report(pack(*IN_USE))
