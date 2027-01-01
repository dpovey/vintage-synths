# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""The Interfax Harmonic Percolator in ngspice, in two sets of values, and the circuit in `crates/synth-dsp/src/fx/percolator_circuit.rs` against it. notes/fuzz-if75.md has the sources.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/percolator_circuit.py NAME...   fit, held, doubts, even, conflicts, fine, tested (small and loud), wiring
"""
import sys
import numpy as np
import spice
from spice import db, run, together

POT = 250e3
def germanium(gain=26, amperes=1.09e-6, leak=.162e-6): return dict(IS=amperes, BF=gain, BR=round(max(amperes / max(leak - amperes / gain, 1e-9), .05), 3)), 10e-12, 100e-12
def silicon(gain=161): return dict(IS=1e-14, BF=gain, BR=4), 2.5e-12, 8e-12
# the two sets: the resistors and capacitors, and the transistors
MEASURED = dict(R1="51k", R2="91k", R3="3.9meg", C4="2.2u", C5="1.5n")
USUAL = dict(R1="220k", R2="20k", R3="750k", C4="1u", C5="1n")
SETS = [MEASURED, USUAL]
DIODE = "D(IS=2e-7 N=1.3)"

def net(source="AC 1", version=0, harmonics=1, pickup=1, diodes=1, q1=None, q2=None, caps=1, supply=9, meter="", diode=DIODE, early="", **parts):
    """`harmonics`: the share of the sound that its wiper lets through. `meter`: where a meter of 10 megohms hangs. `diodes`: whether they are in."""
    one, two = q1 or germanium(), q2 or silicon()
    p = dict(C1="100p", C2="50n", C3="47u", R4="91k", C6="100n", R5="4.7k", BAL="50k") | SETS[version] | parts
    share = lambda x, whole: whole * min(max(x, 1e-4), 1 - 1e-4)
    small = f"Ccb1 c1 b1 {one[1]}\nCbe1 b1 e {one[2]}\nCcb2 c2 b2 {two[1]}\nCbe2 b2 e {two[2]}" if caps else ""
    return f"""* percolator
.options temp=26.826 tnom=26.826
.model q1 pnp({' '.join(f'{k}={v}' for k, v in one[0].items())} {early})
.model q2 npn({' '.join(f'{k}={v}' for k, v in two[0].items())} {early})
.model dg {diode}
Vs vcc 0 {supply}
Vi in 0 DC 0 {source}
Rcoil in l {'6k' if pickup else '10'}
Lcoil l top {'2.5' if pickup else '1n'}
Cturns in top {'130p' if pickup else '1f'}
Bpot 0 top I=V(in)/{POT:.0f}
Cas in as 500p
Vas as 0 0
Fcable 0 top Vas 1
Rg1 top j {share(0, POT)}
Rg2 j 0 {share(1, POT)}
Ccable j 0 500p
Rh1 j w {share(1 - harmonics, 100e3)}
Rh2 w 0 {share(harmonics, 100e3)}
C1 w 0 {p['C1']}
C2 w b1 {p['C2']}
R1 b1 c1 {p['R1']}
R2 c1 0 {p['R2']}
Q1 c1 b1 e q1
C3 e 0 {p['C3']}
C4 b2 c1 {p['C4']}
C5 c1 0 {p['C5']}
R3 c2 b2 {p['R3']}
Q2 c2 b2 e q2
R4 vcc c2 {p['R4']}
C6 c2 o {p['C6']}
D1 foot o dg
R5 o a {p['R5']}
D2 a foot dg
Rfoot foot 0 {1e-3 if diodes else 1e9}
Rbal o 0 {p['BAL']}
{f'Rmeter {meter} 0 10meg' if meter else ''}
{small}
"""
HERTZ = (30, 100, 300, 1000, 2000, 3000, 4000, 5000, 8000)
def gains(hertz=HERTZ, at="o", **k):
    got = run(net(**k), "ac dec 300 10 20k", f"vdb({at})")
    return np.interp(np.log(hertz), np.log(got[:, 0]), got[:, 1])
def tone(volts, hz, waves=8, wait=.6, steps=200, count=8, at="o", **changed):
    """The steady volts, and those of the first harmonics, that a sine of so many volts peak comes out with."""
    step = 1 / hz / steps
    end = wait + waves / hz
    d = run(net(source=f"SIN(0 {volts} {hz})", **changed), f"tran {step} {end} {wait} {step}", f"v({at})")
    assert d[-1, 0] > end * .9999, "ngspice stopped on the way"
    at = d[0, 0] + np.arange(12000) / 12000 * waves / hz
    y = np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[waves * k for k in range(count + 1)]] / 6000
    y[0] /= 2
    return y
NODES = ("c1", "b1", "e", "c2", "b2")
def bias(met=False, **k):
    """Volts at rest; `met`: as a meter of 10 megohms would read each, which pulls at the bases."""
    if met: return np.array([run(net(meter=n, **k), "op", f"v({n})")[0][1] for n in NODES])
    return run(net(**k), "op", " ".join(f"v({n})" for n in NODES))[0][1:]
# madbeanpedals measured a copy of each set, at 9.42 V with a diode in the supply that takes about 0.2. Of a copy by Chuck Collins, who took three originals apart for it, a forum has the
# volts but not the supply; its emitters are given as 1.61 and 1.62
TOLD = {"copy of the measured set": (0, 9.23, (3.7, 3.77, 3.9, 5.41, 3.8)), "copy of the usual set": (1, 9.23, (1.37, 1.89, 2.01, 2.91, 2.58)), "Collins' copy": (1, None, (1.46, 1.46, 1.615, 2.49, 1.93))}
def simplex(f, x, step, rounds=130):
    """The lowest place of `f` near `x`, by Nelder and Mead's way."""
    points = [np.array(x, float)] + [np.array(x, float) + step * np.eye(len(x))[i] for i in range(len(x))]
    found = [f(p) for p in points]
    for _ in range(rounds):
        order = np.argsort(found); points = [points[i] for i in order]; found = [found[i] for i in order]
        middle = np.mean(points[:-1], axis=0)
        one = middle + (middle - points[-1]); y = f(one)
        if y < found[0]:
            two = middle + 2 * (middle - points[-1]); z = f(two)
            points[-1], found[-1] = (two, z) if z < y else (one, y)
        elif y < found[-2]: points[-1], found[-1] = one, y
        else:
            two = middle + .5 * (points[-1] - middle); z = f(two)
            if z < found[-1]: points[-1], found[-1] = two, z
            else:
                points = [points[0]] + [points[0] + .5 * (p - points[0]) for p in points[1:]]; found = [found[0]] + [f(p) for p in points[1:]]
    return points[int(np.argmin(found))], min(found)
def fitted(names, start, held=None):
    """The transistors that explain those volts best: log10 of both gains, of Q1's saturation current and of its leakage, and a supply that isn't told."""
    def volts(x):
        a, b = held or (10 ** min(x[0], 3), 10 ** min(x[1], 3))
        k = dict(q1=germanium(a, 10 ** np.clip(x[2], -7.5, -4.5), 10 ** np.clip(x[3], -9, -5)), q2=silicon(b))
        return [bias(met=True, version=TOLD[n][0], supply=TOLD[n][1] or x[4], **k) for n in names]
    def off(x): return np.sqrt(np.mean([(v - TOLD[n][2]) ** 2 for n, v in zip(names, volts(x))]))
    x, y = simplex(off, [*np.log10(start), 9.1], .25)
    return x, y, volts(x)
def fit():
    jobs = [(list(TOLD)[:2], (28, 150, .5e-6, .05e-6)), (list(TOLD)[2:], (47, 150, .5e-6, 1.5e-6)), (list(TOLD)[2:], (47, 263, .5e-6, 1.5e-6), (47, 263)), (list(TOLD)[2:], (130, 180, .5e-6, .5e-6), (130, 180))]
    for (names, *k), (x, y, v) in zip(jobs, together(fitted, jobs)):
        print(f"{' and '.join(names)}{', gains held at %d and %d' % k[1] if len(k) > 1 else ''}: gains {10 ** x[0]:.0f} and {10 ** x[1]:.0f}, {10 ** x[2] * 1e6:.2f} uA, leak {10 ** x[3] * 1e6:.3f} uA, supply {x[4]:.2f}; off by {y:.3f} V")
        for n, got in zip(names, v): print("   told", " ".join(f"{t:.2f}" for t in TOLD[n][2]), "  fitted", " ".join(f"{t:.2f}" for t in got), flush=True)
def at_rest(version, one, two, supply, meter):
    """The five volts of NODES with the meter on one of them: our own solution of the circuit at rest, without ngspice. `one`, `two`: as `germanium` and `silicon` give them."""
    from scipy.optimize import least_squares
    p = {k: float(v.replace("k", "e3").replace("meg", "e6")) for k, v in SETS[version].items() if k[0] == "R"}
    on = lambda volts: np.expm1(np.minimum(volts / .02585, 80))
    def left(x):
        """The microamperes that go into each node and don't come out of it."""
        c1, b1, e, c2, b2 = x
        def currents(q, be, bc):
            there, back = q["IS"] * on(be), q["IS"] * on(bc)
            return there - back - back / q["BR"], there / q["BF"] + back / q["BR"]
        (i1, j1), (i2, j2) = currents(one[0], e - b1, c1 - b1), currents(two[0], b2 - e, b2 - c2)
        r1, r3 = (c1 - b1) / p["R1"], (c2 - b2) / p["R3"]
        y = np.array([i1 - r1 - c1 / p["R2"], j1 + r1, i2 + j2 - i1 - j1, (supply - c2) / 91e3 - i2 - r3, r3 - j2])
        y[meter] -= x[meter] / 10e6
        return y * 1e6
    return min((least_squares(left, TOLD[list(TOLD)[version]][2] + np.array(d), x_scale=.1, xtol=1e-13, ftol=1e-13, gtol=1e-13) for d in ((0, 0, 0, 0, 0), (0, 0, .05, 0, .5))), key=lambda q: q.cost).x
def first(gain):
    """The transistors that explain the ten volts best, by `at_rest`, when the first one's gain is given: saturation current, leak, the second's gain, and how far the worst of the ten is off."""
    from scipy.optimize import least_squares
    def off(x): return np.concatenate([[at_rest(s, germanium(gain, 10 ** x[0], 10 ** x[1]), silicon(10 ** x[2]), 9.23, n)[n] - TOLD[name][2][n] for n in range(5)] for s, name in enumerate(list(TOLD)[:2])])
    tries = [least_squares(off, np.log10(x), diff_step=1e-3, bounds=([-9, -9.5, 1], [-4, -5, 3.3]), max_nfev=40) for x in ((1e-6, 1e-7, 160), (1e-7, 1.5e-6, 165), (3e-6, 5e-7, 160))]
    best = min(tries, key=lambda q: abs(q.fun).max())
    return *10 ** best.x, abs(best.fun).max()
def held():
    """Which first transistors fit the volts, gain by gain, in a solution that owes nothing to ngspice; then, in ngspice, how each that fits sounds: small sounds, and the even and odd harmonics as `even` has them."""
    from concurrent.futures import ProcessPoolExecutor
    each = (6, 8, 10, 15, 20, 26, 30, 35, 47)
    with ProcessPoolExecutor(2) as pool: found = dict(zip(each, pool.map(first, each)))
    for gain, (amperes, leak, two, worst) in found.items(): print(f"gain {gain}: {amperes * 1e6:.2f} uA, leak {leak * 1e6:.3f} uA, second gain {two:.0f}; the worst of ten is {worst:.3f} V off", flush=True)
    fits = {"ours": {}} | {f"gain {g}": dict(q1=germanium(g, a, l), q2=silicon(two)) for g, (a, l, two, worst) in found.items() if worst < .055}
    jobs = [(s, n, v) for s in (0, 1) for n in fits for v in (None, .003, .01, .02, .03, .05, .1, .2, .3)]
    for (s, n, v), y in zip(jobs, together(lambda s, n, v: gains(version=s, **fits[n]) if v is None else tone(v, 330, version=s, count=15, **fits[n])[1:], jobs)):
        print(f"  set {s}, {n}: small " + " ".join(f"{x:.1f}" for x in y) if v is None else f"     {v} V: even {db(np.hypot.reduce(y[1::2]) / y[0]):+.1f}, odd {db(np.hypot.reduce(y[2::2]) / y[0]):+.1f}", flush=True)
LOUD = [(110, .1), (330, .01), (330, .1), (330, .5), (1000, .1)]
def harmonics(tries):
    """Small sounds, and tones: volts of the strongest harmonic, and dB of the first six against it."""
    jobs = [(n, None) for n in tries] + [(n, t) for n in tries for t in LOUD]
    got = together(lambda n, t: gains(**tries[n]) if t is None else tone(t[1], t[0], **tries[n]), jobs)
    for i, n in enumerate(tries):
        print(f"  {n}: small", " ".join(f"{x:.1f}" for x in got[i]))
        for j, (hz, v) in enumerate(LOUD):
            y = got[len(tries) + i * len(LOUD) + j][1:]
            print(f"     {hz} Hz {v} V: {y.max():.4f} V;", " ".join(f"{db(x / y.max()):.1f}" for x in y[:6]), flush=True)
def doubts():
    """What the transistors and the diodes change, whose kind is known but not their numbers."""
    for v in (0, 1):
        tries = {"as built": {}, "gains 47 and 263": dict(q1=germanium(47), q2=silicon(263)), "leak 0.05 uA": dict(q1=germanium(leak=.05e-6)), "leak 0.5 uA": dict(q1=germanium(leak=.5e-6)), "leak 2 uA": dict(q1=germanium(leak=2e-6)),
                 "gain 15": dict(q1=germanium(15)), "gain 60": dict(q1=germanium(60)), "0.3 uA": dict(q1=germanium(26, .3e-6)), "Q2 300": dict(q2=silicon(300)), "farads 4 times": dict(q1=(germanium()[0], 40e-12, 400e-12)), "Early": dict(early="VAF=50"),
                 "diodes 10 times leakier": dict(diode="D(IS=2e-6 N=1.3)"), "7.5 V": dict(supply=7.5)}
        harmonics({f"set {v}, {n}": dict(version=v) | k for n, k in tries.items()})
def conflicts():
    """Where the drawings of the usual set disagree: between the transistors 1 uF or 0.1, the resistor 20 k, 22 or 91, the capacitor to ground 1 nF or none."""
    harmonics({n: dict(version=1) | k for n, k in {"as drawn twice": {}, "0.1 uF": dict(C4="100n"), "22 k": dict(R2="22k"), "91 k": dict(R2="91k"), "no 1 nF": dict(C5="1f"), "after Giblet: 22 k, 0.1 uF, none": dict(R2="22k", C4="100n", C5="1f")}.items()})
def even():
    """How strong the even harmonics are beside the odd ones above the note, both against the note, as a tone gets louder; as it is, without the diodes, and with diodes alike on both sides."""
    jobs = [((kind, s), hz, v) for kind in ("as it is", "no diodes", "diodes alike") for s in (0, 1) for hz in (110, 330) for v in (.001, .003, .01, .03, .1, .3, 1)]
    def one(n, hz, v):
        kind, s = n
        y = tone(v, hz, version=s, diodes=kind != "no diodes", count=15, **(dict(R5="1") if kind == "diodes alike" else {}))[1:]
        return y[0], db(np.hypot.reduce(y[1::2]) / y[0]), db(np.hypot.reduce(y[2::2]) / y[0]), db(y[1] / y[0]), db(y[2] / y[0])
    for ((kind, s), hz, v), (first, e, o, two, three) in zip(jobs, together(one, jobs)): print(f"  {kind}, set {s}, {hz} Hz, {v} V: note {first:.4f} V, even {e:+.1f}, odd {o:+.1f}, 2nd {two:+.1f}, 3rd {three:+.1f}", flush=True)

def fine():
    """Whether the steps and the wait of `tone` are enough."""
    jobs = [(s, hz, v, k) for s in (0, 1) for hz, v in ((330, .1), (1000, .1)) for k in ({}, dict(steps=800), dict(wait=1.2))]
    for (s, hz, v, k), y in zip(jobs, together(lambda s, hz, v, k: tone(v, hz, version=s, **k), jobs)): print(f"  set {s}, {hz} Hz {v} V {k}: {y[1]:.5f}", " ".join(f"{db(x / y[1]):.2f}" for x in y[2:6]), flush=True)

# the set, what HARMONICS lets through, diodes, pickup
KNOBS = [(0, 1, 1, 1), (0, .125, 1, 1), (0, 1, 0, 1), (0, 1, 1, 0), (1, 1, 1, 1), (1, .125, 1, 1), (1, 1, 0, 1), (1, .01, 1, 0)]
TONES = [(1, 1, 1, 110, .1), (1, 1, 1, 330, .003), (1, 1, 1, 330, .03), (1, 1, 1, 330, .3), (1, 1, 1, 1000, .1), (1, 1, 0, 5000, .1), (.125, 1, 1, 330, .1), (1, 0, 1, 330, .003), (1, 0, 1, 330, .1), (1, 0, 0, 1000, .3)]
ROWS = [(s, *t) for s in (0, 1) for t in TONES]
def named(s, h, d, p): return dict(version=s, harmonics=h, diodes=d, pickup=p)
def small():
    """The rows for small sounds that `percolator_tests.rs` holds the solver to."""
    for k, g in zip(KNOBS, together(lambda *k: gains(**named(*k)), KNOBS)): print(f"    ({k[0]}, {', '.join(f'{float(x)}' for x in k[1:])}, {[round(float(x), 2) for x in g]}),", flush=True)
def loud():
    """The rows for tones: the strongest harmonic in volts, and dB of the first six against it."""
    got = together(lambda *k: tone(k[5], k[4], steps=400, **named(*k[:4])), ROWS)
    for k, y in zip(ROWS, got): print(f"    ({k[0]}, {', '.join(f'{float(x)}' for x in k[1:])}, {y[1:].max():.5f}, [{', '.join(f'{db(x / y[1:].max()):.1f}' for x in y[1:7])}]),", flush=True)
def tested(): small(); loud()
def wiring():
    for s, test in ((0, "netlist"), (1, "netlist_of_the_usual")):
        mine = spice.ours("synth-dsp", f"fx::percolator::tests::{test}")
        # the solver's netlist has no way to follow the sound with a current, so what makes up for the pot and the cable is left out of both
        spice.compare(net(version=s, harmonics=.5).replace(f"I=V(in)/{POT:.0f}", "I=0").replace("Cas in as 500p\nVas as 0 0\nFcable 0 top Vas 1\n", ""), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in",))

if __name__ == "__main__":
    for name in sys.argv[1:]: globals()[name]()
