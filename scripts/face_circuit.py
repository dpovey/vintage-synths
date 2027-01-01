# /// script
# dependencies = ["numpy"]
# ///
"""The Fuzz Face with germanium and with silicon transistors, and the Rangemaster, in ngspice, and the circuits in `crates/synth-dsp/src/fx/face_circuit.rs` against
them. notes/fuzz-da66.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/face_circuit.py            all the tables but `wiring`
  uv run scripts/face_circuit.py NAME...    only these: rest, doubts, guitar, fine, tested (small and loud)
  uv run scripts/face_circuit.py wiring     whether the circuits that the solver plays have the same parts at the same places as these, and the same gains
"""
import sys
import numpy as np
import spice
from spice import db, run, together

VERSIONS = ["germanium", "unsorted", "silicon", "booster"]
VT = .02585   # volts, at 26.826 degrees
def leaks(amperes, gain, through):
    """The gain the wrong way round with which so many amperes flow from collector to emitter while the base is open (Ebers and Moll)."""
    return (gain + 1) / (through / amperes - 1)
# Saturation current, gain, gain the wrong way round, slope either way; collector to base and base to emitter, farads
def ac128(gain, through=100e-6, farads=.9e-9): return dict(IS=23.75e-6, BF=gain, BR=leaks(23.75e-6, gain, through), NF=1.168, NR=1.171), 100e-12, farads
MEASURED = dict(IS=23.75e-6, BF=44.9, BR=4.568, NF=1.168, NR=1.171), 100e-12, .9e-9
def bc108c(gain): return dict(IS=7.6e-14, BF=gain, BR=4, NF=1, NR=1), 2.5e-12, 9e-12
OC44 = dict(IS=2.029e-6, BF=108.1, BR=8.602, NF=1.062, NR=1.105), 10e-12, 410e-12

def equations(line, models, sign):
    name, c, b, e, model = line.split()
    m, vt = models[model][0], 8.617333e-5 * (273.15 + 26.826)
    on = lambda x, y, slope: f"{m['IS']}*(exp({sign}*V({x},{y})/{slope * vt:.9g})-1)"
    forward, back = on(b, e, m.get("NF", 1)), on(b, c, m.get("NR", 1))
    return f"""B{name}f {c} {e} I={sign}*({forward}-{back})
B{name}e {b} {e} I={sign}*{forward}/{m['BF']}
B{name}c {b} {c} I={sign}*{back}/{m['BR']}"""

def net(source="AC 1", version=0, fuzz=1, guitar=1, pickup=1, q1=None, q2=None, extra="", supply=9, early="", caps=1, turned=0, exact=0, **parts):
    """`fuzz`: share of the linear pot. `guitar`: what its volume pot lets through; `pickup`: whether there is one, or a line straight in. `q1`, `q2`: transistors, as `ac128` gives them.
    `turned`: with NPN transistors and +9 V in any case, as the solver has it.
    `exact`: the transistors by Ebers and Moll's equations. ngspice's own has another curve for a junction that is reversed by more than 3 kT/q, which germanium's leakage shows."""
    version = int(version)
    usual = [(ac128(75), ac128(120)), (MEASURED, MEASURED), (bc108c(420), bc108c(480)), (OC44, OC44)][version]
    one, two = q1 or usual[0], q2 or usual[1]
    silicon = version == 2
    kind, sign = ("npn", 1) if silicon or turned else ("pnp", -1)
    p = dict(R1="33k", R2="330" if silicon else "470", R3="8.2k", R4="100k", C1="2.2u", C2="20u", C3="10n", RV="500k") if version < 3 else dict(
        R1="470k", R2="68k", R3="3.9k", C1="5n", C2="47u", C3="10n", RV="10k", RL="1meg")
    p |= parts
    share = lambda x, ohms: ohms * min(max(x, 1e-4), 1 - 1e-4)
    models = "\n".join(f".model q{i} {kind}({' '.join(f'{k}={v}' for k, v in m[0].items())} {early})" for i, m in ((1, one), (2, two)))
    # what plays: a guitar's sound as a high-impedance input takes it down is what its jack would give with nothing in it, so the coil is only in the way; the pot and the cable after it were in that sound too, and two currents make up for what they draw
    plays = f"""Vi in 0 DC 0 {source}
Rcoil in l {'6k' if pickup else '10'}
Lcoil l top {'2.5' if pickup else '1n'}
Cturns in top {'130p' if pickup else '1f'}
Bpot 0 top I=V(in)/250k
Cas in as 500p
Vas as 0 0
Fcable 0 top Vas 1
Rg1 top j {share(1 - guitar, 250e3)}
Rg2 j 0 {share(guitar, 250e3)}
Ccable j 0 500p"""
    small = lambda i, m, c, b, e: f"Ccb{i} {c} {b} {m[1]}\nCbe{i} {b} {e} {m[2]}" if caps else ""
    if version < 3: circuit = f"""C1 j b1 {p['C1']}
Q1 c1 b1 0 q1
R1 vcc c1 {p['R1']}
Q2 c2 c1 e2 q2
R3 o1 c2 {p['R3']}
R2 vcc o1 {p['R2']}
R4 b1 e2 {p['R4']}
Rf1 e2 w {share(1 - fuzz, 1e3)}
Rf2 w 0 {share(fuzz, 1e3)}
C2 w 0 {p['C2']}
C3 o1 o {p['C3']}
Rv o 0 {p['RV']}
{small(1, one, 'c1', 'b1', '0')}
{small(2, two, 'c2', 'c1', 'e2')}"""
    else: circuit = f"""C1 j b1 {p['C1']}
R1 vcc b1 {p['R1']}
R2 b1 0 {p['R2']}
Q1 c1 b1 e1 q1
R3 e1 0 {p['R3']}
C2 e1 0 {p['C2']}
Rv vcc c1 {p['RV']}
C3 c1 o {p['C3']}
Rl o 0 {p['RL']}
{small(1, one, 'c1', 'b1', 'e1')}"""
    if exact: circuit = "\n".join(equations(line, {"q1": one, "q2": two}, sign) if line.startswith("Q") else line for line in circuit.splitlines())
    return f"""* {VERSIONS[version]}
.options temp=26.826 tnom=26.826
{models}
Vs vcc 0 {sign * supply}
{plays}
{circuit}
{extra}
"""
HERTZ = (30, 100, 300, 1000, 2000, 3000, 4000, 5000, 8000)
def gains(hertz=HERTZ, **k):
    got = run(net(**k), "ac dec 300 10 20k", "vdb(o)")
    return np.interp(np.log(hertz), np.log(got[:, 0]), got[:, 1])
def tone(volts, hz, turns=8, wait=.4, steps=200, count=7, **changed):
    """Volts of the first harmonics that a sine of so many volts peak comes out with."""
    step = 1 / hz / steps
    d = run(net(source=f"SIN(0 {volts} {hz})", **changed), f"tran {step} {wait + turns / hz} {wait} {step}", "v(o)")
    at = d[0, 0] + np.arange(12000) / 12000 * turns / hz
    return np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * k for k in range(1, count + 1)]] / 6000
def bias(**k):
    names = "v(c1) v(b1) v(c2) v(e2)" if k.get("version", 0) < 3 else "v(c1) v(b1) v(e1)"
    return run(net(**k), "op", names)[0][1:]

TRIES = {"selected, 75 and 120, 100 uA": {}, "no leakage": dict(q1=ac128(75, 24.5e-6), q2=ac128(120, 24.5e-6)), "200 uA": dict(q1=ac128(75, 2e-4), q2=ac128(120, 2e-4)), "300 uA": dict(q1=ac128(75, 3e-4), q2=ac128(120, 3e-4)),
    "40 and 40": dict(q1=ac128(40), q2=ac128(40)), "110 and 110": dict(q1=ac128(110), q2=ac128(110)), "180 and 180": dict(q1=ac128(180), q2=ac128(180)), "120 and 75": dict(q1=ac128(120), q2=ac128(75)),
    "50 and 50, next to no leakage": dict(q1=ac128(50, 24.5e-6), q2=ac128(50, 24.5e-6)), "40 and 40, next to none": dict(q1=ac128(40, 24.5e-6), q2=ac128(40, 24.5e-6)),
    "as measured by Holmes": dict(version=1),
    "silicon": dict(version=2), "silicon 200": dict(version=2, q1=bc108c(200), q2=bc108c(200)), "silicon 800": dict(version=2, q1=bc108c(800), q2=bc108c(800)), "booster": dict(version=3)}
def rest():
    print("volts at rest: collector and base of Q1, collector and emitter of Q2 (booster: its emitter)")
    for (name, k), v in zip(TRIES.items(), together(lambda n: bias(**TRIES[n]), [(n,) for n in TRIES])): print(f"  {name}:", " ".join(f"{x:.3f}" for x in v))

LOUD = [(110, .1), (262, .01), (262, .1), (262, 1), (1000, .1), (5000, .1)]
def harmonics(names, tries):
    """Small sounds, and tones: the first harmonic in volts, the second to the fifth below it in dB."""
    jobs = [(n, None) for n in names] + [(n, t) for n in names for t in LOUD]
    got = together(lambda n, t: gains(**tries[n]) if t is None else tone(t[1], t[0], **tries[n]), jobs)
    for i, n in enumerate(names):
        print(f"  {n}: small", " ".join(f"{x:.1f}" for x in got[i]))
        for j, (hz, v) in enumerate(LOUD):
            y = got[len(names) + i * len(LOUD) + j]
            print(f"     {hz} Hz {v} V: {y[0]:.3f} V;", " ".join(f"{db(x / y[0]):.1f}" for x in y[1:5]))
def moving(gain):
    """The charge between base and emitter follows the current, as in a real one, in place of a fixed capacitor."""
    m, back, _ = ac128(gain)
    return dict(m, TF=106e-9), back, 1e-15
DOUBTS = {"germanium": {}, "charge that moves": dict(q1=moving(75), q2=moving(120)), "collectors to bases 50 p": dict(q1=(ac128(75)[0], 50e-12, .9e-9), q2=(ac128(120)[0], 50e-12, .9e-9)), "Early effect": dict(early="VAF=19.7"),
    "no capacitors": dict(caps=0), "R3 15 k": dict(R3="15k"), "line, no pickup": dict(pickup=0), "unsorted": dict(version=1), "silicon": dict(version=2), "silicon, Early effect": dict(version=2, early="VAF=60"), "booster": dict(version=3), "booster, Early effect": dict(version=3, early="VAF=8.2")}
def doubts(): harmonics(DOUBTS, DOUBTS)
GUITAR = {f"{VERSIONS[v]}, guitar at {g}": dict(version=v, guitar=g) for v in (0, 2, 3) for g in (1, .5, .2, .05)}
def fine():
    """Whether the steps and the wait of `tone` are enough: the same tones with three times as many steps, and after twice the wait."""
    for hz, v, i in ((262, .1, 0), (262, 1, 2), (262, .1, 3), (1000, 1, 0)):
        for k in ({}, dict(steps=600), dict(wait=.8)): y = tone(v, hz, version=i, **k); print(f"  {VERSIONS[i]}, {hz} Hz {v} V {k}: {y[0]:.4f}", " ".join(f"{db(x / y[0]):.2f}" for x in y[1:5]), flush=True)
def guitar(): harmonics(GUITAR, GUITAR)

KNOBS = [(0, 1, 1, 1), (0, 0, 1, 0), (0, .5, .125, 1), (1, 1, 1, 1), (2, 1, 1, 1), (2, 0, 1, 0), (2, .5, .125, 1), (3, 0, 1, 1), (3, 0, .125, 0), (0, 1, .125, 1), (0, 1, .008, 1), (1, 1, .125, 1), (2, 1, .125, 1), (2, 1, .008, 1), (3, 0, .125, 1), (3, 0, .008, 1)]
ROWS = [(i, f, 1, p, hz, v) for i in range(4) for f, p, hz, v in ((1, 1, 262, .01), (1, 1, 262, .1), (1, 1, 262, 1), (0, 1, 262, .3), (.5, 0, 1000, .1), (1, 0, 5000, .03), (1, 1, 5000, .3)) if i < 3 or f == 1] + [(i, 1, .02, 1, 262, .3) for i in (0, 2)] + [(i, 1, .125, 1, hz, .1) for i in (0, 2, 3) for hz in (262, 3000)]
def named(i, f, g, p): return dict(version=i, fuzz=f, guitar=g, pickup=p)
def small():
    """The rows for small sounds that `face_tests.rs` holds the solver to: the germanium fuzzes by their equations, which ngspice doesn't solve for loud ones."""
    for k, g in zip(KNOBS, together(lambda *k: gains(exact=k[0] < 2, **named(*k)), KNOBS)): print(f"        ({k[0]}, {', '.join(f'{x:.3f}' for x in k[1:])}, {[round(float(x), 2) for x in g]}),", flush=True)
def loud():
    """The rows for tones."""
    for k, y in zip(ROWS, together(lambda *k: tone(k[5], k[4], steps=400, **named(*k[:4])), ROWS)):
        print(f"        ({k[0]}, {', '.join(f'{x:.3f}' for x in k[1:4])}, {k[4]:.1f}, {float(k[5])}, [{y[0]:.4f}, {', '.join(f'{db(x / y[0]):.1f}' for x in y[1:5])}]),", flush=True)

def tested(): small(); loud()
def wiring():
    for i, name in enumerate(VERSIONS):
        print(name)
        mine = spice.ours("synth-dsp", f"fx::face::tests::netlist_{i}")
        # the solver's netlist has no way to follow the sound with a current, so what makes up for the pot and the cable is left out of both
        spice.compare(net(version=i, fuzz=.5, guitar=.5, turned=1).replace("I=V(in)/250k", "I=0").replace("Cas in as 500p\nVas as 0 0\nFcable 0 top Vas 1\n", ""), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in",))

# for `scripts/fxmatch.py`
UNIT = spice.Unit(net=net, out="v(o)", settings={"germanium": dict(version=0, fuzz=1, guitar=1, pickup=1), "unsorted": dict(version=1, fuzz=1, guitar=1, pickup=1), "silicon": dict(version=2, fuzz=1, guitar=1, pickup=1), "booster": dict(version=3, fuzz=1, guitar=1, pickup=1)},
                  plays=("synth-dsp", "fx::face::tests::plays"), alike={}, rate=192e3, volts=(.003, .01, .03, .1, .3, 1))

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "doubts", "guitar", "tested"]: globals()[name]()
