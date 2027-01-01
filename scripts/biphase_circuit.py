# /// script
# dependencies = ["numpy"]
# ///
"""The Musitronics Mu-Tron Bi-Phase in ngspice, typed from the maker's drawings and not from circuits/phasemu75, and what the plug-in plays against it. notes/phase-mu75.md has the sources.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/biphase_circuit.py NAME...   notches, doubts, light, turns; `tested` for the rows in twofold_tests.rs; `wiring` for whether the lists have the same parts
"""
import sys
import numpy as np
import spice
from spice import db, part, run, together

LIMIT = ".options temp=26.826 tnom=26.826\n"
DIODE = ".model dd d(IS=2.5n N=1.75)\n"
def chip(mhz=3, slew=1, rail=13.3, sharp=50):
    """Half a 4558 on 15 V either way. `sharp`: over how small a part of its supply it stops, a fiftieth or less."""
    return f"""
.subckt amp plus minus out
B1 0 a I={slew * 30e-6}*tanh(v(plus,minus)/{slew / (6.283185307 * mhz)})
C1 a 0 30p
R1 a 0 1000Meg
B2 a 0 I={slew * 30e-6}*(max(1+(v(a)/{rail}-1)*{sharp},0)^2-max(1+(-v(a)/{rail}-1)*{sharp},0)^2)
E1 out 0 a 0 1
.ends
"""
def halves(ohms, at):
    """A pot's two sides, its wiper so far from the bottom. Each end has 10 ohms more, as ours has."""
    return ohms * (1 - at) + 10, ohms * at + 10
IDEAL = """
.subckt amp plus minus out
E1 out 0 plus minus 1e6
.ends
"""
def phasor(source="AC 1", cell=10e3, back=0., way=4.87e3, trim=2.42e3, amp=IDEAL, R26=4.7e3, more=""):
    """One phasor, from its jack to its socket. `cell`: ohms of each of the six light sensors; `back`: how far the FEEDBACK pot's wiper is up; `way`: ohms of the sensor that the foot switch lights."""
    stages = "".join(f"""Ra{i} s{i} m{i} 4.7k
Rb{i} m{i} s{i + 1} 4.7k
Cs{i} s{i} p{i} 6800p
Rc{i} p{i} 0 220k
Rs{i} p{i} 0 {cell}
Xs{i} p{i} m{i} s{i + 1} amp
""" for i in range(6))
    over, under = halves(10e3, back)
    return f"""* a phasor
{LIMIT}{amp}
Vi in 0 DC 0 {source}
C1 in k 0.047u
R1 k 0 390k
R2 k b 3.9k
C2 b 0 30p
X10 b n dry amp
R3 n dry 390k
C3 n dry 0.1u
R4 dry f 4.7k
R5 f s0 4.7k
C4 f s0 0.001u
X11 g f s0 amp
C5 g 0 0.0033u
R6 g 0 4.7k
R7 g w 6.2k
{stages}C12 s6 j 0.47u
Rpt j w {over}
Rpb w 0 {under}
R26 j q 4.7k
R27 q r 4.7k
C13 q r 0.001u
X12 0 q r amp
Rs9 r t {way}
R123 t u {trim}
C14 u v 0.15u
R29 v x 4.7k
R31 dry x 12k
C15 x 0 470p
X13 x o o amp
{more}
"""
def curve(points=100, **k):
    d = run(phasor(**k), f"ac dec {points} 20 20k", "vdb(o)"); return d[:, 0], d[:, 1]
def turns_over(f, y, sign):
    """Its dips (sign -1) or peaks (1): hertz and dB."""
    i = [i for i in range(1, len(y) - 1) if sign * (y[i] - y[i - 1]) > 0 and sign * (y[i] - y[i + 1]) >= 0]
    return [(round(float(f[i])), round(float(y[i]), 1)) for i in i]
def notches():
    print("notches and peaks, hertz and dB, by the ohms of the six sensors and how far the feedback's wiper is up")
    jobs = [(c, b) for c in (2e3, 7e3, 30e3, 1e7) for b in (0, .5, 1)]
    for (c, b), (f, y) in zip(jobs, together(lambda c, b: curve(400, cell=c, back=b), jobs)): print(f"  {c:9.0f} {b}: dips {turns_over(f, y, -1)} peaks {turns_over(f, y, 1)}")
def doubts():
    print("what a value or a model does to the curve, at most, dB below 15 kHz where the curve as drawn is above -15 dB: sensors at 7 k, feedback's wiper at 0.5 and 1")
    def far(k, b):
        (_, y), (f, x) = curve(200, cell=7e3, back=b), curve(200, back=b, **(dict(cell=7e3) | k)); far = np.where((y > -15) & (f < 15e3), np.abs(x - y), 0); return f"{far.max():.2f} at {f[far.argmax()]:.0f} Hz"
    rows = {"4558s, 3 MHz": dict(amp=chip()), "2 MHz": dict(amp=chip(mhz=2)), "loaded by 1 M through 560 and 10 u": dict(more="R32 o y 560\nC16 y z 10u\nRl z 0 1Meg"), "the sensor that lets it through 1 k more": dict(way=5.87e3), "sensors 10 % down": dict(cell=6.3e3)}
    for n, k in rows.items(): print(f"  {n}: {far(k, .5)}, {far(k, 1)}")

def driver(sweep="DC 0", at=.2, bright=.5, more="", R103=3.9e3, amp=chip(), meter="Vl kk k 0"):
    """What lights the six sensors. `at`: the trimmer for the middle; `bright`: the other. The second trimmer hangs beside it, its wiper loaded alike."""
    over, under = halves(10e3, at)
    return f"""* an LED by a voltage
{LIMIT}{DIODE}{amp}
.model qq npn(IS=1e-14 BF=210 BR=4)
.model led d(IS=7.6e-18 N=2)
Vp vcc 0 15
Vs sw 0 {sweep}
R97 sw p 47k
R102 c p 47k
R103 p 0 {R103}
R110 vcc t 2.2k
RT1 t c {over}
RT2 c l {under}
RT3 t c2 {over}
RT4 c2 l {under}
R112 c2 p2 47k
R113 p2 0 3.9k
R111 l 0 2.2k
X7 p m o amp
R98 m k 220k
R99 m z 10k
DR9 z 0 dd
R100 m 0 68k
Q1 vcc o a qq
DR16 k a dd
DL a {'kk' if meter else 'k'} led
{meter}
R101 y 0 220
R129 k y {1e3 * bright + 10}
{more}
"""
def lit(ma): return 1e3 / (1e3 * (20.5 * max(ma, 1e-3) ** -1.1 + 1.3))
def light():
    volts = np.arange(-5.5, 5.6, .5)
    def line(at, bright):
        d = run(driver(at=at, bright=bright), "dc Vs -5.5 5.5 0.5", "i(Vl) v(k)"); return d[:, 1] * 1e3, d[:, 2]
    rows = [(.2, .5), (.15, .5), (.3, .5), (.5, .5), (.2, 0), (.2, 1)]
    for (at, bright), (ma, _) in zip(rows, together(line, rows)):
        hz = [(lit(x) * 1e-3 + 1 / 220e3) / (2 * np.pi * 6.8e-9) for x in ma]
        print(f"middle {at}, bright {bright}"); print("  V   ", " ".join(f"{v:6.1f}" for v in volts)); print("  mA  ", " ".join(f"{x:6.2f}" for x in ma)); print("  Hz  ", " ".join(f"{x:6.0f}" for x in hz))

def sweeper(rates=(.5, .5), square=(False, False), depth=1., a="gen1", b="gen1", reverse=False, foot=0., rate_by="man", every=False, chips=None):
    """All of the board that moves the light, from the pots and the pedal to the two drivers' inputs, `toa` and `tob`, each loaded as its driver loads it. `every`: all the switches' contacts are closed,
    for `wiring`."""
    hand, hand2 = halves(25e3, rates[0]), halves(25e3, rates[1]); shallow, deep = halves(10e3, depth)
    def way(name, x, y, closed): return f"Rk{name} {x} {y} 1" if every or closed else ""
    def load(x, n): return "" if every else f"RL{n} {x} pl{n} 47k\nRN{n} cl{n} pl{n} 47k\nRO{n} pl{n} 0 3.9k\nVl{n} cl{n} 0 {CENTRE}"
    return f"""* all that sweeps
{LIMIT}{DIODE}{chips or chip()}
Vp vcc 0 15
Vm vee 0 -15
Vf foot 0 {foot}
R78 foot 0 1Meg
R79 foot fp 3.9k
X16a fp fn fo amp
R80 fn fo 24k
R81 fo hp 39k
R83 hp 0 39k
R84 hn fs 39k
R85 hn hw 36k
R125a 0 hw 10
R125b hw he 10010
R86 he vee 47k
X16b hp hn fs amp
R82 fo l 4.7k
R87 l 0 430
R89 l ped 10k
R88 l y 560
DR8 y ped dd
R135a vcc rw {hand[0]}
R135b rw 0 {hand[1]}
R65 rw man 47k
{way("man", "man", "s", rate_by == "man")}
{way("ped", "ped", "s", rate_by == "ped")}
R67 s w 390k
R126a w 0 {.49 * 10e3 + 10}
R126b u w {.51 * 10e3 + 10}
R68 u vcc 120k
R66 s z 39k
DR1 z f dd
X12a 0 s f amp
R70 f n 39k
R71 n r 39k
X12b 0 n r amp
R69 f a 33k
R72 r b 33k
DR2 i a dd
DR3 q a dd
DR4 b q dd
DR5 b i dd
C33 i t 0.47u
X13b 0 i t amp
R73 h q 68k
R74 h t 47k
X13a h 0 q amp
R75 t sine 47k
R76 q e 120k
C36 e 0 0.47u
{way("sine", "sine", "g", not square[0])}
{way("square", "e", "g", square[0])}
R77 g gg 47k
R128 gg 0 11010
X15a g gen1 gen1 amp
R90 h2 t2 47k
R91 h2 q2 68k
X14a h2 0 q2 amp
R136a q2 w2 {hand2[0]}
R136b w2 l2 {hand2[1]}
R93 l2 0 120
R94 w2 i2 39k
C34 i2 t2 0.47u
X14b 0 i2 t2 amp
R92 q2 e2 10k
C35 vcc e2 2.2u
{way("sine2", "t2", "g2", not square[1])}
{way("square2", "e2", "g2", square[1])}
R127 g2 gen2 {LEVEL * 10e3 + 10}
{way("a1", "gen1", "da", a == "gen1")}
{way("ap", "fs", "da", a == "foot")}
R137a da toa {shallow}
R137b toa la {deep}
R96 la 0 560
{way("b1", "gen1", "db", b == "gen1")}
{way("b2", "gen2", "db", b == "gen2")}
{way("bp", "fs", "db", b == "foot")}
R138a db wb {shallow}
R138b wb lb {deep}
R105 lb 0 560
R106 wb rn 39k
R107 rn rv 39k
R108 rp 0 18k
X15b rp rn rv amp
{way("norm", "wb", "tob", not reverse)}
{way("rev", "rv", "tob", reverse)}
R104 wb ld 47k
{way("load", "ld", "0", reverse)}
{load("toa", "a")}
{load("tob", "b")}
{"" if every else ".ic v(t)=-4 v(h)=6 v(t2)=-4 v(h2)=6"}
"""
LEVEL = .593   # generator 2's trimmer
def centre():
    """What the trimmer gives the driver's second resistor while the sweep is at 0 V, and so about all the time."""
    return float(run(driver(), "dc Vs 0 0.1 0.1", "v(c)")[0, 1])
CENTRE = 4.716   # volts; `tested` says what `centre` finds

SMALL = [(7e3, 0, 4870), (7e3, 1, 4870), (2e3, .5, 4870), (30e3, .5, 4870), (1e7, 1, 4870), (7e3, .2, 1e7)]
LOUD = [(110, 1, 7e3, .5), (1000, 4, 7e3, .5), (440, 6, 3e3, 1), (200, 11, 3e3, 1), (1000, 9, 2e3, .8), (440, 15, 7e3, .5), (3000, 8, 2e3, 1)]
FAST = chip(mhz=40, slew=40, sharp=2000)
HARD = chip(sharp=2000)   # stops all at once, as ours does
def tone(hz, volts, turns=12, wait=.15, count=5, **k):
    step = 1 / hz / 1000
    d = run(phasor(f"SIN(0 {volts} {hz})", amp=FAST, **k), f"tran {step} {wait + turns / hz} {wait} {step}", "v(o)")
    at = d[0, 0] + np.arange(12000) / 12000 * turns / hz
    return np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * n for n in range(1, count + 1)]] / 6000
# rates, squares, depth, what sweeps A and B, turned round, the pedal's volts, and which of them sets the rate; then about how many turns a second the first and second make
SWEPT = [((.5, .5), (False, False), 1, "gen1", "gen2", False, 0, "man", 9.4, 5.3), ((.5, .5), (False, False), .5, "gen1", "gen1", True, 0, "man", 9.4, 5.3), ((.05, .1), (True, True), 1, "gen1", "gen2", False, 0, "man", 1.5, 1.2),
    ((1, 1), (True, True), .7, "gen1", "gen2", True, 0, "man", 22, 20), ((.5, .5), (False, False), 1, "gen1", "gen1", False, 6, "ped", 6.9, 5.3), ((.5, 1), (False, False), 1, "foot", "foot", False, 5, "man", 9.4, 20), ((.5, 1), (False, False), .6, "foot", "foot", True, 10, "man", 9.4, 20)]
def swept(rates, square, depth, a, b, reverse, foot, by, first, second):
    """Turns a second of both, and the lowest and highest volts at the drivers."""
    stop = 4 / min(first, second); d = run(sweeper(rates, square, depth, a, b, reverse, foot, by, chips=HARD), f"tran {stop / 20000} {stop} 0 {stop / 8000}", "v(t) v(t2) v(toa) v(tob)")
    x = d[:, 0]; late = x > stop / 2
    def hertz(y):
        up = [x[i] - y[i] * (x[i + 1] - x[i]) / (y[i + 1] - y[i]) for i in range(len(y) - 1) if y[i] < 0 <= y[i + 1] and late[i]]; return 1 / np.mean(np.diff(up))
    return [hertz(d[:, 1]), hertz(d[:, 2]), *(f(d[late, k]) for k in (3, 4) for f in (min, max))]
def small():
    hz = (30, 100, 300, 1000, 3000, 8000)
    def one(cell, back, way):
        f, y = curve(400, cell=cell, back=back, way=way, trim=2420 + 10); return np.interp(np.log(hz), np.log(f), y)
    for (cell, back, way), y in zip(SMALL, together(one, SMALL)): print(f"    ({cell:.1f}, {back:.1f}, {way:.1f}, {[round(float(x), 2) for x in y]}),")
def loud():
    for (hz, v, cell, back), y in zip(LOUD, together(lambda hz, v, cell, back: tone(hz, v, cell=cell, back=back, trim=2430), LOUD)):
        print(f"    ({hz:.1f}, {v:.1f}, {cell:.1f}, {back:.1f}, [{y[0]:.4f}, {', '.join(f'{db(x / y[0]):.1f}' for x in y[1:])}]),")
def lamps():
    d = run(driver(), "dc Vs -5.5 5.5 0.5", "i(Vl)"); print("    ", [round(float(x) * 1e3, 3) for x in d[::2, 1]]); print("centre", centre())
def moving():
    for j, y in zip(SWEPT, together(swept, SWEPT)):
        r, q, depth, a, b, rev, foot, by, *_ = j; way = ["gen1", "gen2", "foot"]
        print(f"    ({str(list(q)).lower()}, {depth:.1f}, {str(a == 'foot').lower()}, {way.index(b)}, {str(rev).lower()}, {foot / 10:.1f}, {str(by == 'ped').lower()}, {[round(float(x), 3) for x in y]}),")
def tested():
    """The rows that `twofold_tests.rs` holds ours to."""
    small(); loud(); lamps(); moving()
def wiring():
    whole = phasor(cell=7e3, back=.3, trim=2430, more="Vsw sw 0 0\nR30 sw y 2.7k\n.model led d(IS=7.6e-18 N=2)\nDP y vee led\nVm vee 0 -15\nR32 o s 560\nC16 s z 10u")
    for theirs, test in ((whole, "netlist"), (driver(amp=IDEAL, meter=""), "netlist_of_the_light"), (sweeper(every=True, rates=(.3, .3), depth=.3, chips=IDEAL), "netlist_of_the_sweep")):
        print(test); spice.compare(theirs, spice.ours("synth-dsp", f"fx::twofold::tests::{test}"))

def turns():
    """How fast the generators go round at the ends of their pots and with the pedal, and how far the second phasor's sweep goes by each at DEPTH 10: rows for RATES."""
    jobs = [((0, 0), (False, False), 1, "gen1", "gen2", False, 0, "man", .1, .096), ((1, 1), (False, False), 1, "gen1", "gen2", False, 0, "man", 22, 20), ((1, 1), (False, False), 1, "gen1", "gen1", False, 10, "ped", 22, 20)]
    for j, y in zip(jobs, together(swept, jobs)): print(j[:4], "%.4f and %.4f turns a second; volts" % tuple(y[:2]), *(f"{x:.3f}" for x in y[2:]))

if __name__ == "__main__":
    for name in sys.argv[1:] or ["notches", "doubts", "light", "turns"]: globals()[name]()
