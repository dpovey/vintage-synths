# /// script
# dependencies = ["numpy"]
# ///
"""The LA-2A's two circuits in ngspice, typed from the schematic in its manual of 1966: the amplifier, and the side chain that drives the glowing panel. Then the
circuits that the plug-in plays against them. notes/comp-te65.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/leveler_circuit.py            all the tables but `wiring`
  uv run scripts/leveler_circuit.py NAME...    only these: rest, gain, dirt, drive, tested
  uv run scripts/leveler_circuit.py wiring     whether the circuits that the solver plays have the same parts at the same places as these, and the same gains
"""
import sys
import numpy as np
import spice
from spice import db, run, together
from valve_stages import AQ5, AX7, BH7, pentode, triode

SUPPLY = 275

def amplifier(source="AC 1", gain=1, ax7=AX7, bh7=BH7, koren=False, c4=100e-12, henries=300, caps=True, load=15000):
    """From GAIN's top to T2's primary. `gain`: how far its wiper is up. `load`: what 600 ohms look like through T2, 5 to 1."""
    top, bottom = 1e5 * (1 - gain) + 1, 1e5 * gain + 1
    return f"""* the amplifier
Vs vs 0 {SUPPLY}
Vi in 0 DC 0 {source}
Rt in g1 {top}
Rb g1 0 {bottom}
R9 v1 p1 220k
{triode("1a", "p1", "g1", "k1", ax7, koren=koren)}R10 k1 0 1.5k
C1 p1 g2 .02u
R12 g2 0 470k
R13 v1 p2 220k
{triode("1b", "p2", "g2", "k2", ax7, koren=koren)}R14 k2 0 2.7k
R16 vs v1 68k
C7c v1 0 30u
C2 p2 g3 .1u
R15 g3 o 470k
R17 vs p3 10k
{triode("2a", "p3", "g3", "k3", bh7, ohms=1000)}R18 k3 o 1k
C3 p3 g4 .1u
R19 g4 0 470k
{triode("2b", "o", "g4", "k4", bh7, ohms=1000)}R20 k4 0 1k
R21 o m 100k
R22 m 0 33k
C4 m 0 {c4}
R11 m k1 68k
C5 o t 10u
Lt t 0 {henries}
Rl t 0 {load}
{'Cg1 g1 p1 1.7p' if caps else ''}
{'Cg2 g2 p2 1.7p' if caps else ''}
"""

def chain(source="AC 1", reduction=1, response=0, balance=1, panel=1e-9, c11=.01e-6, ax7=AX7, aq5=AQ5, koren=False):
    """From PEAK REDUCTION's top to the panel. `response`: R37's ohms, 0 as delivered."""
    top, bottom = 1e5 * (1 - reduction) + 1, 1e5 * reduction + 1
    return f"""* the side chain
Vs vs 0 {SUPPLY}
Vi in 0 DC 0 {source}
Rt in g1 {top}
Rb g1 0 {bottom}
R33 vs p1 220k
{triode("3", "p1", "g1", "k1", ax7, times=2, koren=koren)}R31 k1 0 1k
C8 k1 0 .03u
C9 p1 a .02u
R37 a b {response + 1}
C12 a b .001u
C6 b c .01u
R30 c 0 47k
R3a b g2 {1e6 * (1 - balance) + 1}
R3b g2 0 {1e6 * balance + 1}
R35 vs s 220k
C7d s 0 30u
R34 vs p2 22k
{pentode("4", "p2", "g2", "s", "k2", aq5)}R36 k2 0 1k
C10 k2 0 50u
C11 p2 e {c11}
R8 e 0 2.2meg
Cp e 0 {panel}
"""

def tone(net, out, volts, hz=1000, wait=.3, turns=10, steps=200, count=7, **knobs):
    """Volts of the first harmonics of a sine that starts from rest."""
    got = run(net(source=f"SIN(0 {volts} {hz})", **knobs), f"tran {1 / hz / steps} {wait + turns / hz} {wait} {1 / hz / steps}", out)
    t = np.linspace(wait, wait + turns / hz, turns * steps, endpoint=False)
    y = np.interp(t, got[:, 0], got[:, 1])
    return np.array([spice.part(y, hz * (n + 1), steps * hz) for n in range(count)])

def rest():
    print("volts at rest: V1's supply, plates and cathodes; V2's plate, middle and lower cathode. Drawn: 205, 115, 1.2, 120, 1.1, 220, 100")
    for koren in (False, True):
        print(f"  {'Koren' if koren else 'ours ':<6}", np.round(run(amplifier(koren=koren), "op", "v(v1) v(p1) v(k1) v(p2) v(k2) v(p3) v(o) v(k4)")[0][-8:], 2))
    print("V3's plate and cathode, V4's plate, screen and cathode. Drawn: the cathode of V3 at 0.75")
    for koren in (False, True): print(f"  {'Koren' if koren else 'ours ':<6}", np.round(run(chain(koren=koren), "op", "v(p1) v(k1) v(p2) v(s) v(k2)")[0][-5:], 2))

FEW = (20, 100, 1000, 5000, 15000)
HERTZ = (20, 30, 100, 1000, 5000, 10000, 15000, 20000)
def gain():
    for name, net, out, more in (("amplifier", amplifier, "vdb(t)", ({}, dict(gain=.23), dict(c4=50e-12), dict(c4=380e-12), dict(koren=True))), ("side chain", chain, "vdb(e)", ({}, dict(reduction=.5), dict(response=1e6), dict(koren=True)))):
        print(f"{name}: dB at {', '.join(map(str, HERTZ))} Hz")
        for knobs in more:
            got = run(net(**knobs), "ac dec 50 10 40k", out)
            print("  ", np.round(np.interp(np.log(HERTZ), np.log(got[:, 0]), got[:, 1]), 2), knobs)
def dirt():
    print("the amplifier's harmonics 2 to 5 in dB below the first, by dBm into 600 ohms, and all of them in percent. The manual: less than 0.35 % at +10 dBm, 0.75 % at +16")
    jobs = [(volts, koren) for koren in (False, True) for volts in (.02, .06, .075, .15, .3)]
    for (volts, koren), y in zip(jobs, together(lambda volts, koren: tone(amplifier, "v(t)", volts, koren=koren), jobs)):
        print(f"   {volts} V, {db(y[0] / 5 / np.sqrt(2) / .7746):5.1f} dBm", np.round(db(y[1:5] / y[0]), 1), f"{100 * np.sqrt((y[1:] ** 2).sum()) / y[0]:.3f} %", "Koren" if koren else "")
def drive():
    print("the panel's volts for a tone of 1 kHz at V3's grid: harmonics 1 to 3")
    levels = (.01, .03, .1, .2, .3, .5, 1, 2, 5)
    got = together(lambda volts, koren: tone(chain, "v(e)", volts, koren=koren)[:3], [(v, k) for v in levels for k in (False, True)])
    for i, volts in enumerate(levels): print(f"   {volts}", np.round(got[2 * i], 2), "Koren", np.round(got[2 * i + 1], 2))

def tested():
    """The rows that `leveler_tests.rs` holds the solver to: gains in dB at `FEW` hertz, then volts of the first harmonic of a tone and the next four in dB below it."""
    for which, net, out in (("amplifier", amplifier, "t"), ("chain", chain, "e")):
        got = run(net(), "ac dec 100 10 20k", f"vdb({out})")
        print(f'  ("{which}", {[float(round(np.interp(np.log(f), np.log(got[:, 0]), got[:, 1]), 3)) for f in FEW]}),')
    rows = [("amplifier", 1000, v) for v in (.02, .075, .3, .6)] + [("amplifier", 100, .075), ("chain", 1000, .01), ("chain", 1000, .05), ("chain", 1000, .2), ("chain", 1000, 1), ("chain", 100, .05), ("chain", 5000, .1)]
    nets = dict(amplifier=(amplifier, "v(t)"), chain=(chain, "v(e)"))
    # what an overdriven valve draws moves the 30 uF of its supply, which take seconds
    for (which, hz, volts), y in zip(rows, together(lambda which, hz, volts: tone(*nets[which], volts, hz, wait=6, steps=300), rows)):
        print(f'  ("{which}", {hz:.1f}, {volts}, [{y[0]:.4f}, {", ".join(f"{db(x / y[0]):.1f}" for x in y[1:5])}]),')
def wiring():
    for which, net, out in (("amplifier", amplifier, "v(t)"), ("chain", chain, "v(e)")):
        print(which)
        mine = spice.ours("synth-dsp", f"fx::leveler::tests::netlist_of_the_{which}")
        spice.compare(net(), mine, (out, spice.outputs(mine)[0]), inputs=("in", "vs"))

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "gain", "dirt", "drive", "tested"]: globals()[name]()
