# /// script
# dependencies = ["numpy"]
# ///
"""The EQP-1A in ngspice, typed from the drawings apart from the lists in circuits/eqpu61, for the tests of `crates/synth-dsp/src/fx/passive.rs`. Its iron is left out: `iron.rs` has tests of
its own. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/eq_circuit.py curves    gain from the input's terminals to the line's 600 ohms, knobs at a few places
  uv run scripts/eq_circuit.py drive     the amplifier alone: volts of the first five harmonics, for a 1 kHz tone from grid to grid
"""
import sys
import numpy as np
import spice
from valve_stages import AX7, triode

AU7 = (5.978e-4, 15.865, 1.6278, 0, 1.4642)

def wound(name, a, b, turns, coils, henries, leak):
    """An ideal transformer: its first winding with a magnetising coil behind some leakage, and each other winding as a source that hands its current back."""
    out = [f"L{name}k {a} {name}p {leak}", f"L{name}m {name}p {b} {henries}"]
    for i, (c, d, n) in enumerate(coils):
        out += [f"V{name}{i} {c} {name}{i} 0", f"E{name}{i} {name}{i} {d} {name}p {b} {n / turns}", f"F{name}{i} {name}p {b} V{name}{i} {-n / turns}"]
    return "\n".join(out)

def amplifier():
    """Pulse Techniques, drawing E-72,658-2. Both halves of the output's first winding are on one core: the second is a coil of the first."""
    return f"""{triode("1a", "p1", "g1", "k1", AX7)}{triode("1b", "p2", "g2", "k2", AX7)}
Rk k1 k2 820
Cp p1 p2 20p
Rp1 b250 p1 200k
Rp2 b250 p2 200k
Cc1 p1 q1 .25u
Cc2 p2 q2 .25u
Rg1 q1 m 1meg
Rg2 q2 m 1meg
Rm1 b250 m 470k
Rm2 m 0 62k
{triode("2a", "o1", "q1", "c1", AU7, 1.05, 1000)}{triode("2b", "o2", "q2", "c2", AU7, .95, 1000)}
Rc1 c1 0 4.7k
Rc2 c2 0 4.7k
Cc3 c1 0 50u
Cc4 c2 0 50u
Vb1 b290 0 290
Vb2 b250 0 250
Rw1 o1 w1 300
Rw2 o2 w2 300
Lk2 w2 w3 9.5m
{wound("T", "w1", "b290", 11.1, [("b290", "w3", 11.1), ("s", "0", 4.96), ("fa", "fm", .5), ("fm", "fb", .5)], 38.1 / 4, 9.5e-3)}
Rs s out 30
Rl out 0 600
Cz out z 3n
Rz z 0 620
Rt fm 0 1k
Rf1 fa k1 360
Rf2 fb k2 360
.nodeset v(p1)=139 v(p2)=139 v(k1)=1.3 v(k2)=1.3 v(fm)=1.1 v(q1)=29 v(q2)=29 v(m)=29 v(c1)=39 v(c2)=39 v(o1)=287 v(o2)=287 v(w1)=290 v(w2)=290 v(w3)=290 v(Tp)=290"""

STEPS = {"low": {20: (1.83e-6, 68e-9), 30: (1.15e-6, 39e-9), 60: (.55e-6, 20.2e-9), 100: (.33e-6, 12e-9)}, "cut": {5: 288e-9, 10: 136e-9, 20: 68e-9},
         "high": {3: (18e-9, .15), 4: (18e-9, .082), 5: (15e-9, .068), 8: (8.2e-9, .047), 10: (8.2e-9, .033), 12: (5.6e-9, .033), 16: (3.3e-9, .027)}}
def network(lowboost=0, lowcut=0, highboost=0, highcut=0, width=.5, low=60, high=8, cut=10):
    """Each pot as its share of ohms. Ends of 10 milliohms, as ours."""
    (cb, ca), (c, l) = STEPS["low"][low], STEPS["high"][high]
    r = lambda name, a, b, ohms: f"R{name} {a} {b} {ohms + .01}"
    return "\n".join(["Rsrc src i 600", "Ra i l 60", "Lt1 l 0 10", "Rb l top 60", "R1 top 0 620",
        r("hb1", "top", "w", 1e4 * (1 - highboost)), r("hb2", "w", "pass", 1e4 * highboost), f"Chb w x {c}", f"Lhb x y {l}", f"Rbw y pass {24 + 2500 * width}",
        r("hc1", "pass", "cutw", 1e3 * (1 - highcut)), r("hc2", "cutw", "low", 1e3 * highcut), "Rhc cutw hc 75", f"Chc hc low {STEPS['cut'][cut]}",
        r("lb", "low", "0", 1e4 * lowboost), f"Clb low 0 {cb}", r("lc", "pass", "behind", 1e5 * lowcut), "Rser behind out2 1k", f"Clc pass out2 {ca}", "Rback out2 low 10k",
        "Rp out2 h 1750", wound("H", "h", "0", 1, [("s1", "0", 1), ("0", "s2", 1)], 100, 1e-9), "Rs1 s1 g1 1735", "Rs2 s2 g2 1735", "Czi g1 gz 270p", "Rz2 gz g2 43k", "Cm g1 g2 52.65p"])

PLACES = [{}, dict(lowboost=.5, lowcut=.5, low=60), dict(lowboost=1, low=20, highboost=1, high=16, width=0), dict(highcut=1, cut=5, lowcut=1, low=100), dict(highboost=.5, high=3, width=1, highcut=.5, cut=20)]
HERTZ = (20, 60, 200, 1000, 3000, 8000, 15000)
def curve(at):
    net = f"* the whole\nVin src 0 DC 0 AC 2\n{network(**PLACES[at])}\n{amplifier()}"
    got = spice.run(net, "ac dec 200 10 30k", "vm(out)")
    return np.interp(np.log(HERTZ), np.log(got[:, 0]), spice.db(got[:, -1]))
def curves():
    for p, y in zip(PLACES, spice.together(curve, [(i,) for i in range(len(PLACES))])): print(f"    [{', '.join(f'{x:.2f}' for x in y)}], // {p}")
def tone(volts):
    net = f"* the amplifier\nVin in 0 SIN(0 {volts} 1000)\nE1 a 0 in 0 .5\nE2 b 0 in 0 -.5\nRi1 a g1 5235\nRi2 b g2 5235\n{amplifier()}\n.options method=gear reltol=1e-5"
    got = spice.run(net, "tran 2u 60m 50m 2u", "v(out)")
    y = np.interp(np.linspace(.05, .06, 5000, endpoint=False), got[:, 0], got[:, 1])
    return [spice.part(y, 1000 * (n + 1), 500e3) for n in range(5)]
def drive():
    jobs = [(v,) for v in (.1, 1, 1.8, 3)]
    for (v,), y in zip(jobs, spice.together(tone, jobs)): print(f"    ({v:.1f}, [{', '.join(f'{x:.5f}' for x in y)}]),")

if __name__ == "__main__": [globals()[x]() for x in sys.argv[1:] or ["curves", "drive"]]
