# /// script
# dependencies = ["numpy"]
# ///
"""The Shin-ei FY-2 in ngspice, and the circuit in `crates/synth-dsp/src/fx/scoop_circuit.rs` against it. notes/fuzz-se73.md has the sources.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/scoop_circuit.py            all the tables but `wiring`
  uv run scripts/scoop_circuit.py NAME...    only these: rest, doubts, turned, scooped, fine, tested (small and loud)
  uv run scripts/scoop_circuit.py wiring     whether the circuit that the solver plays has the same parts at the same places as this one
"""
import sys
import numpy as np
import spice
from spice import db, run, together

POT = 250e3
def npn(gain=200): return dict(IS=1e-14, BF=gain, BR=4), 3e-12, 10e-12

def net(source="AC 1", fuzz=1, guitar=1, pickup=1, scoop=1, q1=None, q2=None, caps=1, early="", supply=9, **parts):
    """`fuzz`: 0 to 1, how near its wiper is to the filter. `guitar`: what its volume pot lets through; `pickup`: whether there is one, or a line straight in. `scoop`: 1 as the
    pedal is; below that, so much of a pot of 5 k is between the filter and ground. `q1`, `q2`: transistors, as `npn` gives them."""
    one, two = q1 or npn(), q2 or npn()
    p = dict(C1="47n", R1="2.2meg", C2="1n", R2="22k", C3="47n", R3="1.2meg", R4="47k", R9="100k", C8="47n", C5="3.3n", C4="2.2n", R5="10k", R6="15k", C6="1n", C7="100n", R8=50e3, R7=50e3) | parts
    share = lambda x, whole: whole * min(max(x, 1e-4), 1 - 1e-4)
    small = lambda i, m, c, b: f"Ccb{i} {c} {b} {m[1]}\nCbe{i} {b} 0 {m[2]}" if caps else ""
    # the guitar, as in scripts/face_circuit.py
    return f"""* fy-2
.options temp=26.826 tnom=26.826
.model q1 npn({' '.join(f'{k}={v}' for k, v in one[0].items())} {early})
.model q2 npn({' '.join(f'{k}={v}' for k, v in two[0].items())} {early})
Vs vcc 0 {supply}
Vi in 0 DC 0 {source}
Rcoil in l {'6k' if pickup else '10'}
Lcoil l top {'2.5' if pickup else '1n'}
Cturns in top {'130p' if pickup else '1f'}
Bpot 0 top I=V(in)/{POT:.0f}
Cas in as 500p
Vas as 0 0
Fcable 0 top Vas 1
Rg1 top j {share(1 - guitar, POT)}
Rg2 j 0 {share(guitar, POT)}
Ccable j 0 500p
C1 j b1 {p['C1']}
R1 c1 b1 {p['R1']}
C2 c1 b1 {p['C2']}
Q1 c1 b1 0 q1
R2 vcc c1 {p['R2']}
C3 c1 b2 {p['C3']}
R3 c2 b2 {p['R3']}
Q2 c2 b2 0 q2
R4 h c2 {p['R4']}
R9 vcc h {p['R9']}
C8 vcc h {p['C8']}
C5 c2 a {p['C5']}
C4 c1 w {p['C4']}
Rf1 a w {share(fuzz, p['R8'])}
Rf2 w t {share(1 - fuzz, p['R8'])}
R5 t m {p['R5']}
C6 t o {p['C6']}
R6 o m {p['R6']}
C7 m s {p['C7']}
Rs s 0 {5e3 * (1 - scoop) + 1}
Rv o 0 {p['R7']}
{small(1, one, 'c1', 'b1')}
{small(2, two, 'c2', 'b2')}
"""
HERTZ = (30, 100, 300, 1000, 2000, 3000, 4000, 5000, 8000)
def gains(hertz=HERTZ, at="o", **k):
    got = run(net(**k), "ac dec 300 10 20k", f"vdb({at})")
    return np.interp(np.log(hertz), np.log(got[:, 0]), got[:, 1])
def tone(volts, hz, waves=8, wait=.4, steps=200, count=7, at="o", **changed):
    """The steady volts, and those of the first harmonics, that a sine of so many volts peak comes out with."""
    step = 1 / hz / steps
    end = wait + waves / hz
    d = run(net(source=f"SIN(0 {volts} {hz})", **changed), f"tran {step} {end} {wait} {step}", f"v({at})")
    assert d[-1, 0] > end * .9999, "ngspice stopped on the way"
    at = d[0, 0] + np.arange(12000) / 12000 * waves / hz
    y = np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[waves * k for k in range(count + 1)]] / 6000
    y[0] /= 2
    return y
def bias(**k): return run(net(**k), "op", "v(b1) v(c1) v(b2) v(c2)")[0][1:]
TRIES = {"as built": {}, "gain 100": dict(q1=npn(100), q2=npn(100)), "gain 400": dict(q1=npn(400), q2=npn(400)), "gain 40, 8.8 V": dict(q1=npn(40), q2=npn(40), supply=8.8)}
def rest():
    print("volts at rest: base and collector of Q1, and of Q2; General Guitar Gadgets' copy at 8.8 V: 0.6 6.6 0.6 2.0")
    for (name, k), v in zip(TRIES.items(), together(lambda n: bias(**TRIES[n]), [(n,) for n in TRIES])): print(f"  {name}:", " ".join(f"{x:.3f}" for x in v), flush=True)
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
DOUBTS = {"as built": {}, "gain 40": dict(q1=npn(40), q2=npn(40)), "gain 100": dict(q1=npn(100), q2=npn(100)), "gain 400": dict(q1=npn(400), q2=npn(400)), "Early": dict(early="VAF=100"), "no capacitors": dict(caps=0), "a line, no pickup": dict(pickup=0), "scoop 0": dict(scoop=0)}
def doubts(): harmonics(DOUBTS)
def turned(): harmonics({f"fuzz {f}": dict(fuzz=f) for f in (0, .25, .5, .75, 1)})
def scooped(): harmonics({f"scoop {x}": dict(scoop=x) for x in (1, .75, .5, 0)})
def fine():
    """Whether the steps and the wait of `tone` are enough."""
    jobs = [(hz, v, k) for hz, v in ((330, .1), (1000, .1)) for k in ({}, dict(steps=800), dict(wait=.8))]
    for (hz, v, k), y in zip(jobs, together(lambda hz, v, k: tone(v, hz, **k), jobs)): print(f"  {hz} Hz {v} V {k}: {y[2]:.5f}", " ".join(f"{db(x / y[2]):.2f}" for x in y[1:6]), flush=True)

# fuzz, scoop, the guitar's volume, pickup
KNOBS = [(1, 1, 1, 1), (0, 1, 1, 1), (.5, 1, 1, 0), (1, 1, 1, 0), (1, 0, 1, 1), (.5, .5, .125, 1), (1, 1, .008, 0)]
ROWS = [(1, 1, 1, 1, hz, v) for hz, v in ((110, .1), (330, .01), (330, .1), (330, 1), (1000, .1), (5000, .3))] + [(0, 1, 1, 1, 330, .1), (0, 1, 1, 1, 1000, .1), (.5, 1, 1, 0, 110, .03), (.5, 1, 1, 0, 1000, .3), (1, 0, 1, 1, 330, .1), (.5, .5, 1, 0, 1000, .1), (1, 1, .125, 1, 330, .3)]
def named(f, s, g, p): return dict(fuzz=f, scoop=s, guitar=g, pickup=p)
def small():
    """The rows for small sounds that `scoop_tests.rs` holds the solver to."""
    for k, g in zip(KNOBS, together(lambda *k: gains(**named(*k)), KNOBS)): print(f"    ({', '.join(f'{float(x)}' for x in k)}, {[round(float(x), 2) for x in g]}),", flush=True)
def loud():
    """The rows for tones: the strongest harmonic in volts, and dB of the first six against it."""
    got = together(lambda *k: tone(k[5], k[4], steps=400, **named(*k[:4])), ROWS)
    for k, y in zip(ROWS, got): print(f"    ({', '.join(f'{float(x)}' for x in k)}, {y[1:].max():.5f}, [{', '.join(f'{db(x / y[1:].max()):.1f}' for x in y[1:7])}]),", flush=True)
def tested(): small(); loud()
def wiring():
    mine = spice.ours("synth-dsp", "fx::scoop::tests::netlist")
    # the solver's netlist has no way to follow the sound with a current, so what makes up for the pot and the cable is left out of both
    spice.compare(net(fuzz=.5, scoop=.5002, guitar=.5).replace(f"I=V(in)/{POT:.0f}", "I=0").replace("Cas in as 500p\nVas as 0 0\nFcable 0 top Vas 1\n", ""), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in",))

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "doubts", "turned", "scooped", "fine", "tested"]: globals()[name]()
