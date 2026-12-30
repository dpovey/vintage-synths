#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy", "numba"]
# ///
"""The Shin-ei Uni-Vibe's lamp, light sensors and oscillator: how the values in `lamp.rs` and `fx/throb.rs` were found.

  scripts/vibe_lamp.py                how well the values in use agree with what was measured (seconds)
  scripts/vibe_lamp.py --fit [SEED]   finds them again, from a start that the seed moves away from them (a minute)
  scripts/vibe_lamp.py --oscillator   the oscillator's speed, shape and strength, calculated from Keen's parts (a minute)

Measured: Darabundit, Wedelich and Bischoff, DAFx-19 paper 31. The points of its figures 8 and 9 were read off the drawings by us.
notes/phase-se68.md has the results and what they mean.
"""
import sys
import numpy as np
from numba import njit
from scipy.optimize import least_squares
import vibe_notches as notch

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

COLD, LIT_K, LIT_W, SUPPLY = 105.0, 1458.0, 1.12, 21.0
SETTINGS = [(f, i) for f in np.geomspace(.87, 7.6, 6) for i in (1, 3, 5, 7, 9, 10)]
HZ = np.geomspace(20, 24e3, 1200)

# What is fitted: heat J/K, colour K, law, volts at 7.6 Hz, where INTENSITY starts to act (marks past 1), strength at 0.87 Hz as a share of that at 7.6, emitter ohms;
# then gain, loss, dark (uS) and least (Mohm) of each sensor. Logarithms, but for the law, the dead end and the share.
IN_USE = ([4.053e-5, 22856, 1.6411, 2.598, .794, .571, 150],
          [[6.365e5, 19.50, .2495, .00277], [2.043e6, 10.96, .2080, .00162], [1.972e6, 12.68, .1171, .00167], [3.081e6, 11.82, .0599, .00172]])
PLAIN = [2, 4, 5]


def pack(shared, cells):
    x = np.array([v if i in PLAIN else np.log(v) for i, v in enumerate(shared)])
    return np.concatenate([x, np.log(cells).ravel()])


def unpack(x):
    shared = np.exp(x[:7])
    shared[PLAIN] = x[:7][PLAIN]
    return shared, np.exp(x[7:]).reshape(4, 4)


@njit(cache=True)
def turn(hz, volts, emitter, heat, colour, law, cells, n, turns):
    """The four sensors' megohms at n moments of the last of some turns, and at rest."""
    # the lamp's transistor hangs from the supply through the lamp, and takes its bias from below it
    kelvin, amps = 1100.0, .02
    for _ in range(600):
        ohms = COLD * (kelvin / 300) ** 1.2
        amps = .9 * amps + .1 * max(0., (47 / 147 * max(SUPPLY - amps * ohms, 0.) - .65) / emitter)
        kelvin += 4 * (amps * amps * ohms - LIT_W * (kelvin ** 4 - 300 ** 4) / LIT_K ** 4)
    rest_volts = amps * emitter
    light = np.exp(-colour * (1 / kelvin - 1 / LIT_K))
    lit = (cells[:, 0] * light / cells[:, 1]) ** (1 / law)
    rest = 1 / (lit + cells[:, 2]) + cells[:, 3]
    sub = max(1, int(np.ceil(1 / (hz * n) / 6e-4)))
    h, out = 1 / (hz * n * sub), np.empty((4, n))
    for _ in range(turns):
        for k in range(n):
            for s in range(sub):
                ohms = COLD * (kelvin / 300) ** 1.2
                amps = min(max((rest_volts + volts * np.sin(2 * np.pi * (k + s / sub) / n)) / emitter, 0.), SUPPLY / (ohms + emitter))
                kelvin = max(300., kelvin + h / heat * (amps * amps * ohms - LIT_W * (kelvin ** 4 - 300. ** 4) / LIT_K ** 4))
                light = np.exp(-colour * (1 / kelvin - 1 / LIT_K))
                for c in range(4):
                    lit[c] = (lit[c] + h * cells[c, 0] * light) / (1 + h * cells[c, 1] * lit[c] ** (law - 1))
            for c in range(4):
                out[c, k] = 1 / (lit[c] + cells[c, 2]) + cells[c, 3]
    return out, rest, rest_volts


def rise_hz(share):
    """The speed in 1 - exp(-speed / this) that gives this share of the strength at the slowest."""
    low, high = .05, 60.
    for _ in range(40):
        mid = (low * high) ** .5
        low, high = (mid, high) if (1 - np.exp(-.87 / mid)) / (1 - np.exp(-7.6 / mid)) > share else (low, mid)
    return low


def sensors(x, hz, intensity, n=128):
    (heat, colour, law, volts, dead, share, emitter), cells = unpack(x)
    k = max(0., (intensity - 1 - dead) / (9 - dead))
    knob = k / (1 + k * (1 - k) * 50 / 37)   # 50 k working into 37
    f1 = rise_hz(share)
    strength = (1 - np.exp(-hz / f1)) / (1 - np.exp(-7.6 / f1)) * hz * hz / np.sqrt((hz * hz + .3 ** 2) * (hz * hz + .4 ** 2))
    return turn(hz, volts * strength * knob, emitter, heat, colour, law, cells, n, max(3, int(1.2 * hz)))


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
    print("heat {:.4g} J/K, colour {:.0f} K, law {:.4f}, {:.3f} V at 7.6 Hz, INTENSITY acts from {:.3f} marks past 1, {:.3f} of the strength at 0.87 Hz, emitter {:.0f} ohms".format(*shared))
    print(f"strength 1 - exp(-speed / {rise_hz(shared[5]):.3f} Hz); at rest {sensors(x, 4., 1)[2]:.2f} V")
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
        print(f"  {hz} Hz: {(np.flatnonzero(path[:65] >= hz)[0] - 64) / 2:.1f} and {np.flatnonzero(path[64:] <= hz)[0] / 2:.1f}; drawn {drawn[0]} and {drawn[1]}")


def fit(seed):
    x = pack(*IN_USE)
    low = pack([5e-6, 1e4, 1.05, .5, 0, .2, 149.9], [[1e3, .05, 1e-3, 1e-4]] * 4)
    high = pack([5e-4, 4e4, 3, 8, .95, 1, 1150], [[1e9, 1e3, .35, .0125]] * 4)
    scale = np.array([.1, .1, .1, .1, .2, .1, .1] + [.4, .3, .3, .3] * 4)
    start = np.clip(x + 2 * scale * np.random.default_rng(seed).normal(size=len(x)), low + 1e-3, high - 1e-3)
    s = least_squares(misses, start, bounds=(low, high), x_scale=scale, loss="soft_l1", f_scale=2, diff_step=2e-3, max_nfev=40)
    print(f"seed {seed}: misses {s.cost:.1f}, those in use {cost(x):.1f}; {s.nfev} steps")
    report(s.x)


def cost(x):
    z = (misses(x) / 2) ** 2
    return .5 * 4 * np.sum(2 * (np.sqrt(1 + z) - 1))


def oscillator():
    """Three capacitors of 1 uF round a pair of transistors, with a diode pair that holds the swing: Keen's drawing."""
    from scipy.integrate import solve_ivp
    farads, bias_ohms, gain, supply = 1e-6, 2.2e6, .995, SUPPLY
    for pot in (100e3, 50e3, 25e3, 10e3, 5e3, 0):
        ohms = 1 / (1 / (4.7e3 + pot) + 1 / 220e3)
        out = lambda y: np.clip(gain * y.sum(0) - 1.3, 0, supply - .8)

        def slope(t, y):
            a, b, c = y
            e = out(y)
            into = (supply * 4.7 / 8 - a - b - c) / bias_ohms - e / 4e3 / 2e4
            second = into + (e - b - c) / ohms
            diodes = 5e-9 * np.sinh(np.clip(b / .048, -30, 30))
            return [into / farads, (second - diodes) / farads, (second + (e - c) / ohms) / farads]
        end = 40 * 6.28 * ohms * farads * 2
        s = solve_ivp(slope, (0, end), [1.4, .1, 7], rtol=1e-6, atol=1e-7, max_step=end / 3000, dense_output=True)
        t = np.linspace(.6 * end, end, 20001)
        e = out(s.sol(t))
        up = np.flatnonzero((e[:-1] < e.mean()) & (e[1:] >= e.mean()))
        if len(up) < 3:
            print(f"pedal {pot / 1e3:.0f} k: not going after {end:.0f} s")
            continue
        parts = np.abs(np.fft.rfft((e - e.mean()) * np.hanning(len(e))))
        k = parts.argmax()
        over = [100 * parts[k * j - 3:k * j + 4].max() / parts[k] for j in (2, 3)]
        print(f"pedal {pot / 1e3:3.0f} k: {(len(up) - 1) / (t[up[-1]] - t[up[0]]):.2f} Hz, {np.ptp(e):.2f} V from top to bottom, second harmonic {over[0]:.1f} %, third {over[1]:.1f} %")


if __name__ == "__main__":
    if "--oscillator" in sys.argv:
        oscillator()
    elif "--fit" in sys.argv:
        fit(int((sys.argv[sys.argv.index("--fit") + 1:] or ["0"])[0]))
    else:
        print(f"misses {cost(pack(*IN_USE)):.1f}")
        report(pack(*IN_USE))
