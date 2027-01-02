# /// script
# dependencies = ["numpy"]
# ///
"""The Systech Harmonic Energizer in ngspice, typed from the drawings of its tracing and of two copies, and the circuit in `crates/synth-dsp/src/fx/energizer_circuit.rs` against it.
notes/filter-sy75.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/energizer_circuit.py NAME...   supply, curves, knobs, width, peaks, doubts, bends, fine, tested (small and loud), wiring
"""
import sys
import numpy as np
import spice
from spice import db, together

LIMIT = ".options temp=26.826 tnom=26.826 cputime=300 reltol=1e-5 vntol=1e-8 abstol=1e-13\n"
def chip(hertz=.5e6, slew=.5e6, short=1.0, most=1e4):
    """Half a TL022: 0.5 MHz and 0.5 V a microsecond by its data sheet. How near its output comes to each end of its supply isn't there for so few volts; 1 is by its schematic."""
    return f"""
.subckt tl022 plus minus out vp
B1 0 x I={slew}*30p*tanh(v(plus,minus)*{2 * np.pi * hertz / slew})
Cx x 0 30p
Rx x mid {most / (2 * np.pi * hertz * 30e-12):.6g}
Bm mid 0 V=v(vp)/2
B2 x 0 I=1e-2*max(v(x)-v(vp)+{short},0)
B3 0 x I=1e-2*max({short}-v(x),0)
E1 o 0 x 0 1
Ro o out 100
.ends
"""
def net(source="AC 1", frequency=1, width=1, gain=1, supply=7.5, ideal=0, hertz=.5e6, slew=.5e6, short=1.0, most=1e4, idss=4e-3, shut=2.0, **parts):
    """The shares of the three pots, as far as they are turned up: `frequency` and `gain` of their ohms, `width` of BANDWIDTH's track from the first chip's output to its capacitor."""
    p = dict(R1="1k", C1="2.2n", R6="5.1k", C2="10u", C9="100n") | parts
    left = lambda x, whole: whole * min(max(x, 1e-4), 1 - 1e-4)
    return f"""* harmonic energizer
{LIMIT}{chip(hertz * (1000 if ideal else 1), slew * (1000 if ideal else 1), short, most)}
.model j njf(VTO={-shut} BETA={idss / shut ** 2} LAMBDA=0 IS=1e-14)
Vs va 0 {supply}
Vh vb 0 {supply / 2}
Vi in 0 DC 0 {source}
R1 in a {p['R1']}
C1 a g {p['C1']}
R2 g 0 10Meg
J1 va g s j
R3 s 0 22k
R4 s c 22k
C2 c n {p['C2']}
X1 vb n f1 va tl022
C3 n f1 47n
R5 n f1 27k
R6 n w {p['R6']}
Rb1 f1 w {left(width, 5e3)}
Rb2 w k {left(1 - width, 5e3)}
C4 k 0 10u
R7 f1 m2 10k
X2 vb m2 f2 va tl022
C5 m2 f2 47n
R8 f2 m3 20k
X3 vb m3 f3 va tl022
Rf m3 d {left(frequency, 50e3)}
R9 d h 510
C6 h q 10u
R10 q 0 100k
C7 f3 q 10u
R11 f3 n 2.2k
X4 f1 m4 o4 va tl022
Rg m4 o4 {left(gain, 50e3)}
R12 m4 t 1k
C8 t 0 10u
R13 o4 u 1k
C9 u o {p['C9']}
R17 o 0 1Meg
"""
def run(text, control, columns):
    d = spice.run(text, control, columns)
    if control.startswith("tran") and d[-1, 0] < .9999 * float(control.split()[2]): sys.exit(f"ngspice stopped at {d[-1, 0]} s of {control}")
    return d
def response(at="o", **k): return run(net(**k), "ac dec 400 10 30k", f"vdb({at})")
def peak(**k):
    """Hertz and dB of the peak, and its width between the points 3 dB below."""
    d = response(**k); i = int(np.argmax(d[:, 1])); top = d[i, 1]; hz = d[:, 0]
    lo = np.nonzero(d[:i, 1] < top - 3.01)[0]; hi = np.nonzero(d[i:, 1] < top - 3.01)[0]
    return hz[i], top, hz[lo[-1]] if len(lo) else 0, hz[i + hi[0]] if len(hi) else 9e9
def supply():
    """What the transistor leaves of a battery: typed from the tracing. The chips draw 130 to 250 uA a pair by their sheet; the rest is ours."""
    for battery, chips in ((9, 260e-6), (9, 500e-6), (9.6, 260e-6), (7.5, 260e-6)):
        t = f"""* supply
{LIMIT}.model d1 D(IS=2.52n N=1.752 RS=.568)
.model q NPN(IS=1e-14 BF=150)
Vb gry 0 {battery}
D1 gry c d1
R1 gry b1 22k
R2 b1 0 240k
C1 b1 0 10u
R3 b1 b 1k
Q1 c b va q
R4 va vb 10k
R5 vb 0 10k
Ichips va 0 {chips}
Rjfet va 0 75k
"""
        print(f"  {battery} V, chips {chips * 1e6:.0f} uA:", " ".join(f"{x:.2f}" for x in run(t, "op", "v(va) v(vb)")[0][1:]), flush=True)
def curves():
    jobs = [(f, w) for f in (0, .03, .1, .3, 1) for w in (0, .5, .9, 1)]
    for (f, w), (hz, top, lo, hi) in zip(jobs, together(lambda f, w: peak(frequency=f, width=w, gain=0), jobs)): print(f"  frequency {f}, width {w}: {hz:.0f} Hz, {top:+.1f} dB, {lo:.0f} to {hi:.0f}", flush=True)
def knobs():
    """What the manual says of the knobs: two audio pots as `taper.rs` has them, and BANDWIDTH, which is linear."""
    audio = lambda x: (32.1 ** x - 1) / 31.1
    jobs = [(f, 1, 0) for f in (0, .25, .5, .75, 1)] + [(.5, w, 0) for w in (0, .25, .5, .75, .95)] + [(.5, 1, g) for g in (.25, .5, .75, 1)]
    for (f, w, g), (hz, top, lo, hi) in zip(jobs, together(lambda f, w, g: peak(frequency=audio(f), width=w, gain=audio(g)), jobs)): print(f"  FREQUENCY {f}, BANDWIDTH {w}, GAIN {g}: {hz:.0f} Hz, {top:+.1f} dB, {hi - lo:.0f} Hz wide", flush=True)
def width():
    """51 k or 5.1 k at BANDWIDTH."""
    jobs = [(r, f, w) for r in ("51k", "5.1k") for f in (.03, .3, 1) for w in (0, .25, .5, .75, 1)]
    for (r, f, w), (hz, top, lo, hi) in zip(jobs, together(lambda r, f, w: peak(frequency=f, width=w, gain=0, R6=r), jobs)): print(f"  {r}, frequency {f}, width {w}: {hz:.0f} Hz, {top:+.1f} dB, {lo:.0f} to {hi:.0f}: {hi - lo:.0f} Hz", flush=True)
def peaks():
    jobs = [(f, i) for f in (.01, .03, .1, .3, 1) for i in (0, 1)]
    for (f, i), (hz, top, lo, hi) in zip(jobs, together(lambda f, i: peak(frequency=f, ideal=i), jobs)): print(f"  frequency {f}, {'ideal' if i else 'TL022'}, all up: {hz:.0f} Hz, {top:+.1f} dB, {hi - lo:.0f} Hz wide", flush=True)

def tone(volts, hz, waves=8, wait=.6, steps=400, count=8, at="o", **changed):
    """The steady volts, and those of the first harmonics, that a sine of so many volts peak comes out with."""
    step = 1 / hz / steps; end = wait + waves / hz
    d = run(net(source=f"SIN(0 {volts} {hz})", **changed), f"tran {step} {end} {wait} {step}", f"v({at})")
    at = d[0, 0] + np.arange(12000) / 12000 * waves / hz
    y = np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[waves * k for k in range(count + 1)]] / 6000
    y[0] /= 2
    return y
HERTZ = (30, 100, 200, 400, 630, 1000, 1150, 2000, 5000, 10000)
def gains(**k):
    d = response(**k); return np.interp(np.log(HERTZ), np.log(d[:, 0]), d[:, 1])
LOUD = [(1, .03), (1, .1), (1, .3), (.03, .1), (.03, .3)]   # FREQUENCY, volts: a tone at the peak
AT = {1: 1145, .3: 634, .03: 225}
def doubts():
    """What isn't on the drawings, or is told in two ways: small sounds with all knobs up and FREQUENCY at 1 and at .03, then tones at the peak with GAIN at .1 of its ohms and at 1."""
    tries = {"as built": {}, "short 0.7 V": dict(short=.7), "short 2 V": dict(short=2), "supply 9 V": dict(supply=9), "supply 6.1 V": dict(supply=6.1), "chips twice as quick": dict(hertz=1e6, slew=1e6), "ideal chips": dict(ideal=1),
             "chips that amplify 1000 times at most": dict(most=1e3), "chips without such an end": dict(most=1e8), "JFET 2 mA 1 V": dict(idss=2e-3, shut=1), "JFET 9 mA 5 V": dict(idss=9e-3, shut=5), "C2 1 uF": dict(C2="1u"), "C9 1 uF": dict(C9="1u"), "R6 51k": dict(R6="51k"), "R1 10k": dict(R1="10k"), "C1 2n": dict(C1="2n")}
    jobs = [(n, ("small", f)) for n in tries for f in (1, .03)] + [(n, (f, v, g)) for n in tries for f, v in LOUD for g in (.02, 1)]
    def one(n, t): return gains(frequency=t[1], **tries[n]) if t[0] == "small" else tone(t[1], AT[t[0]], frequency=t[0], gain=t[2], steps=200, **tries[n])
    got = dict(zip(jobs, together(one, jobs)))
    for n in tries:
        print(f"  {n}")
        for (m, t), y in got.items():
            if m != n: continue
            if t[0] == "small": print(f"    frequency {t[1]}:", " ".join(f"{x:.1f}" for x in y))
            else: print(f"    {AT[t[0]]} Hz {t[1]} V gain {t[2]}: {y[1:].max():.3f} V;", " ".join(f"{db(x / y[1:].max()):.1f}" for x in y[1:7]), flush=True)
def bends():
    """Where it runs out of supply: a tone at the peak, at the filter's own three outputs and the last chip's. `low`: the lowest twentieth of FREQUENCY's travel, where the filter itself does."""
    low = (0, .002, .004, .006, .01, .015)
    hertz = AT | dict(zip(low, (round(x[0]) for x in together(lambda f: peak(frequency=f, gain=0), [(f,) for f in low]))))
    jobs = [(f, v, g, at) for f in (1, .3, .03) for v in (.1, 1) for g in (0, .1, 1) for at in ("f1", "f2", "f3", "o4")] + [(f, v, 0, at) for f in low for v in (.3, .5, 1) for at in ("f1", "f2", "f3", "o4")]
    got = together(lambda f, v, g, at: tone(v, hertz[f], frequency=f, gain=g, at=at, steps=200), jobs)
    for i in range(0, len(jobs), 4):
        f, v, g, _ = jobs[i]; print(f"  frequency {f}, {hertz[f]} Hz, {v} V, gain {g}:", ", ".join(f"{jobs[i + k][3]} {got[i + k][1]:.2f} V 3rd {db(got[i + k][3] / got[i + k][1]):.0f}" for k in range(4)), flush=True)

def fine():
    """Whether the steps and the wait of `tone` are enough, and how high the peak is with finer ones."""
    jobs = [(hz, v, k) for hz, v in ((225, .1), (1145, .03), (1145, .3)) for k in ({}, dict(steps=800), dict(wait=1.2))]
    for (hz, v, k), y in zip(jobs, together(lambda hz, v, k: tone(v, hz, frequency=.03 if hz == 225 else 1, **k), jobs)): print(f"  {hz} Hz {v} V {k}: {y[1]:.5f}", " ".join(f"{db(x / y[1]):.2f}" for x in y[2:6]), flush=True)

# the shares of FREQUENCY, BANDWIDTH and GAIN
KNOBS = [(1, 1, 1), (.15, .5, .15), (.03, 1, 1), (.3, 0, 0), (0, .9, .3), (1, 0, 1), (.15, 1, 0)]
TONES = [(1, 1, 1, 1145, .003), (1, 1, 1, 1145, .03), (1, 1, 1, 1145, .3), (1, 1, 1, 330, .1), (.03, 1, 1, 110, .1), (.03, 1, 1, 225, .03), (.03, 1, 1, 225, 1), (.15, .5, .15, 440, .1), (.15, .5, .15, 440, 1),
         (.3, 0, 1, 630, .3), (1, 1, 1, 5000, .3), (1, 1, 0, 1145, 1), (0, 1, 0, 110, .5), (0, 1, 0, 110, 1)]
def small():
    """The rows for small sounds that `energizer_tests.rs` holds the solver to."""
    for k, g in zip(KNOBS, together(lambda f, w, g: gains(frequency=f, width=w, gain=g), KNOBS)): print(f"    ({', '.join(f'{float(x)}' for x in k)}, {[round(float(x), 2) for x in g]}),", flush=True)
def loud():
    """The rows for tones: the strongest harmonic in volts, and dB of the first six against it."""
    got = together(lambda f, w, g, hz, v: tone(v, hz, frequency=f, width=w, gain=g), TONES)
    for k, y in zip(TONES, got): print(f"    ({', '.join(f'{float(x)}' for x in k)}, {y[1:].max():.5f}, [{', '.join(f'{db(x / y[1:].max()):.1f}' for x in y[1:7])}]),", flush=True)
def tested(): small(); loud()
def wiring():
    mine = spice.ours("synth-dsp", "fx::energizer::tests::netlist")
    spice.compare(net(frequency=.15, width=.5, gain=.15), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in",))

if __name__ == "__main__":
    for name in sys.argv[1:]: globals()[name]()
