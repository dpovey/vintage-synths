# /// script
# dependencies = ["numpy"]
# ///
"""The Roland Dimension D (SDD-320) in ngspice: the sound path of either side round a delay that stands for its chip, what each side gets of the other, and what moves the clocks.
notes/chorus-r79.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/crossed_circuit.py            all the tables
  uv run scripts/crossed_circuit.py NAME...    only these: clock, sweep, small, tones
"""
import sys
import numpy as np
import spice
spice.SECONDS = 240
from spice import db, part, run, together
from compander_circuit import MODELS, amplifier, half

def clock_net(control, more, threshold=.462, lag=20e-12, stray=10e-12, diode=1.0):
    """Six gates of an MC14069UB between ground and -14 V. `control`: volts of the triangle; `more`: ohms on the way, R36 or R37, while button 1 is down. Where these six turn, as a
    share of their supply, is fitted to the delays that the service notes print. No sheet gives what loads each (`lag`, farads behind 300 ohms) or the strays at the first one's input."""
    gate = lambda n, into, out, ohms=300: f"""B{n} g{n} 0 V = -14/(1+exp(-(v({into})+{14 * (1 - threshold)})/.25))
R{n} g{n} {out} {ohms}
C{n} {out} 0 {lag}"""
    return f"""* the clock of one chip
Vn n 0 -14
Vc c 0 {control}
R129 c j {6800 + more}
R130 j n 3.3k
R128 p x 330k
Vp p 0 14
D102 j x ds
Cx x 0 {stray} IC=-12
C126 x o2 150p
{gate(1, "xi", "o1")}
{gate(6, "o1", "o6")}
{gate(5, "o6", "o5")}
{gate(2, "o5", "o2")}
{gate(3, "o2", "o3", 150)}
D101 x o3 ds
* what protects the first gate's input
Rx x xi 400
Da xi 0 ds
Db n xi ds
.model ds D(IS={2.5e-9 * diode} N=1.75 RS=1 CJO=2p)
.options temp=26.829 tnom=26.829"""
def period(control, more, **parts):
    y = run(clock_net(control, more, **parts), "tran 5n 150u 40u 5n uic", "v(o6)")
    t, v = y[:, 0], y[:, 1] + 7
    ups = [t[i - 1] - v[i - 1] / (v[i] - v[i - 1]) * (t[i] - t[i - 1]) for i in range(1, len(v)) if v[i - 1] < 0 <= v[i]]
    return (ups[-1] - ups[0]) / (len(ups) - 1) if len(ups) > 2 else np.nan
VOLTS = (-3.5, -2.14, 0, 2.14, 3.5)
def clock():
    """Milliseconds that 1024 stages take: one period for each, as the MN3101 halves it and a sound takes two stages in one of its own."""
    print("volts " + " ".join(f"{v:6.2f}" for v in VOLTS))
    kinds = [("2, 3 and 4", 0, {}), ("1", 3900, {})] + [(f"2, {name}", 0, change) for name, change in
        (("gates turn at 0.45", dict(threshold=.45)), ("at 0.5", dict(threshold=.5)), ("gates twice as slow", dict(lag=40e-12)), ("no strays", dict(stray=1e-13)), ("diodes 40 mV less", dict(diode=2.4)))]
    found = iter(together(lambda v, more, parts: period(v, more, **parts), [(v, more, parts) for _, more, parts in kinds for v in VOLTS]))
    for name, *_ in kinds: print("      " + " ".join(f"{1024e3 * next(found):6.2f}" for _ in VOLTS) + f"  {name}")

def oscillator(pushed):
    """The square and the triangle, for a set of pushed buttons. Their switches are a chain: the lowest one that is in gets the square, and with none it goes to 3's and 4's place. The comparator's 12.7 V are those with which the printed 6.8 V of the triangle come out."""
    return f"""* what moves the clocks
* 10 us late, so that it goes on with what it had while the plus input crosses
Bs s1 0 V = 12.7*tanh(v(plus)*1000)
Rs s1 s2 1k
Cs s2 0 10n IC=12.7
Es s 0 s2 0 1
R29 plus n1 56k
R30 n1 n2 33k
R31 n2 d 100k
R32 d 0 3.9k
Ra s {'n1' if pushed & {1, 2} else 'n2'} 1
R51 plus tri 15k
R33 d m 1meg
C7 m tri .1u IC=0
E4 tri 0 0 m 1e5
R34 tri m2 100k
R35 m2 turned 100k
C8 m2 turned 2.2n
E5 turned 0 0 m2 1e5"""
SETS = (set(), {1}, {2}, {3}, {4}, {1, 4}, {2, 3})
def sweep():
    print("buttons, seconds, the triangle's volts, and the same turned over")
    def one(pushed):
        y = run(oscillator(pushed), "tran .2m 12 2 .2m uic", "v(tri) v(turned)")
        t, tri = y[:, 0], y[:, 1]
        ups = t[1:][(tri[:-1] < 0) & (tri[1:] >= 0)]
        return [(ups[-1] - ups[0]) / (len(ups) - 1), *(f(y[:, k]) for k in (1, 2) for f in (np.min, np.max))]
    for pushed, row in zip(SETS, together(one, [(s,) for s in SETS])): print("+".join(map(str, sorted(pushed))) or "none", " ".join(f"{x:.4f}" for x in row))

# the chip as in crates/synth-dsp/src/bucket.rs: what it lifts, where it clips at 15 V, and its even harmonics
GAIN, WINDOW, LEAN = 1.04, 3.312, .0058
# the NE570's amplifiers rest at 7.4 V of 14, and stop 1 V from either end
DOWN, UP = 6.4, 5.6
ideal = lambda n, minus, out: f"E{n} {out} 0 0 {minus} 1e6"
def follower(n, base, out, ohms, amps):
    return f"Gf{n} 0 {out} {base} {out} {amps / .02585}\nRf{n} {base} {out} {300 * .02585 / amps}\nRe{n} {out} 0 {ohms}"
def side(n, source, delay, start, offset):
    """One side from its jack `in{n}` to the dry sound `dry{n}` and the delayed `wet{n}`. `start`: amperes in the averaging of the compressor and the expander at the beginning."""
    curve = f"{GAIN}*({WINDOW}*(v(u{n})-v(u{n})^5/5)+{LEAN}*({WINDOW}*v(u{n}))^2)"
    return f"""Vin{n} in{n} 0 {source}
E1{n} h{n} 0 in{n} 0 .753
C105{n} h{n} i{n} 10u
R107{n} i{n} m3{n} 10k
R110{n} m3{n} dry{n} 13.6k
{ideal("3" + n, f"m3{n}", f"dry{n}")}
C108{n} dry{n} a1{n} 3.3n
R112{n} a1{n} m4{n} 47k
C109{n} dry{n} a2{n} 47n
R113{n} a2{n} m4{n} 220k
R115{n} m4{n} up{n} 22k
C110{n} m4{n} up{n} 47p
{ideal("4" + n, f"m4{n}", f"up{n}")}
C111{n} up{n} a3{n} 4.7u
R3{n} a3{n} mc{n} 20k
{half("c" + n, f"small{n}", f"mc{n}", rectifier=.22e-6, offset=offset, start=start[0])}
R116{n} small{n} a4{n} 47k
R117{n} a4{n} mc{n} 47k
C116{n} a4{n} 0 10u
C114{n} small{n} mc{n} 10p
{amplifier("c" + n, f"mc{n}", f"small{n}", DOWN, UP)}
R118{n} small{n} b1{n} 12k
R119{n} b1{n} b2{n} 12k
C118{n} b1{n} b3{n} 4.7n
C119{n} b2{n} 0 330p
{follower("1" + n, f"b2{n}", f"b3{n}", 12e3, 1.7e-3)}
R121{n} b3{n} b4{n} 12k
R122{n} b4{n} b5{n} 12k
C120{n} b4{n} b6{n} 1.8n
C121{n} b5{n} 0 1.2n
{follower("2" + n, f"b5{n}", f"b6{n}", 22e3, .9e-3)}
C122{n} b6{n} b7{n} 1u
R124{n} b7{n} chip{n} 4.7k
C124{n} chip{n} 0 1n
R125{n} chip{n} 0 105k
Bu{n} u{n} 0 V = max(-1, min(1, v(chip{n})/{WINDOW}))
Bt{n} 0 t{n} I = {curve}/1000
Rt{n} t{n} 0 1000
T{n} t{n} 0 o{n} 0 Z0=1000 TD={delay} REL=1e9 ABS=1e9
Ro{n} o{n} 0 1000
Eo{n} k{n} 0 o{n} 0 2
C129{n} k{n} d1{n} 47n
R132{n} k{n} 0 100k
R133{n} d1{n} d2{n} 1k
R134{n} d2{n} 0 100k
C130{n} d2{n} 0 220p
R135{n} q1{n} d3{n} 10k
C132{n} q1{n} 0 1u
R136{n} d3{n} d4{n} 4.7k
E9{n} d4{n} 0 d2{n} d3{n} 1e6
R137{n} d4{n} e1{n} 12k
R138{n} e1{n} e2{n} 12k
C133{n} e1{n} e3{n} 5.6n
C134{n} e2{n} 0 330p
{follower("3" + n, f"e2{n}", f"e3{n}", 12e3, 1.1e-3)}
R140{n} e3{n} e4{n} 12k
C135{n} e4{n} 0 2.7n
R141{n} e4{n} e5{n} 12k
R142{n} e5{n} e6{n} 12k
C136{n} e5{n} e7{n} 4.7n
C137{n} e6{n} 0 330p
{follower("4" + n, f"e6{n}", f"e7{n}", 22e3, .58e-3)}
{half("x" + n, f"e7{n}", f"mx{n}", rectifier=.22e-6, offset=offset, start=start[1], input=4.7e-6)}
C143{n} big{n} f1{n} 4.7u
Rx{n} f1{n} mx{n} 20k
C142{n} big{n} mx{n} 330p
R146{n} big{n} f2{n} 47k
R145{n} f2{n} mx{n} 47k
C141{n} f2{n} 0 10u
{amplifier("x" + n, f"mx{n}", f"big{n}", DOWN, UP)}
C145{n} big{n} g1{n} 47n
R147{n} g1{n} m5{n} 47k
R149{n} m5{n} wet{n} 680k
R150{n} m5{n} g2{n} 330k
C147{n} g2{n} wet{n} 47n
R151{n} m5{n} g3{n} 47k
C148{n} g3{n} wet{n} 3.3n
C149{n} m5{n} wet{n} 150p
{ideal("5" + n, f"m5{n}", f"wet{n}")}"""
def mixer(n, dry, own, other, four):
    return f"""R152{n} {own} h1{n} 22k
C150{n} h1{n} m6{n} 15n
R156{n} m6{n} turned{n} {21.8e3 if four else 6.8e3}
{ideal("6" + n, f"m6{n}", f"turned{n}")}
C153{n} turned{n} h2{n} 27n
R157{n} h2{n} j{n} 10k
C162{n} {other} h3{n} .1u
R158{n} h3{n} j{n} 10k
R159{n} {dry} h4{n} 47k
C154{n} h4{n} 0 15n
R160{n} h4{n} h5{n} 2.2k
{follower("5" + n, f"h5{n}", f"h6{n}", 12e3, 1.1e-3)}
C155{n} h6{n} h7{n} .47u
R162{n} h7{n} j{n} 47k
R167{n} j{n} out{n} 22k
Q112{n} j{n} m7{n} 300
C156{n} {dry} h8{n} 1u
R163{n} h8{n} m7{n} 10k
R166{n} m7{n} out{n} 10k
C158{n} m7{n} out{n} 47p
{ideal("7" + n, f"m7{n}", f"out{n}")}""".replace("Q112", "Rq112")
def net(sources, delays=(8e-3, 6.5e-3), four=False, start=(1e-5, 1e-5), offset=0):
    """Both sides with the effect on, A the right and B the left. The biases are left out, so volts are off each stage's rest."""
    return f"* the unit\n{side('A', sources[0], delays[0], start, offset)}\n{side('B', sources[1], delays[1], start, offset)}\n{mixer('A', 'dryA', 'wetA', 'wetB', four)}\n{mixer('B', 'dryB', 'wetB', 'wetA', four)}\n{MODELS}"

def starts(volts, hz):
    """Where the averaging ends up, roughly, so that little has to settle."""
    small = (volts * .4 * .775 * 2 ** .5) ** .5
    return [x / 1e4 * 2 / np.pi for x in (small, 1.5 * small)]
def play(volts, hz, both=False, turns=8, wait=1.5, **knobs):
    # the compressor's two 47 k and 10 uF take a second to come to rest, and until then an offset makes more of the second harmonic
    n = 400 if hz <= 1000 else 200
    wait = round(wait * hz) / hz
    tone = f"SIN(0 {volts} {hz})"
    y = run(net((tone, tone if both else "0"), start=starts(volts, hz), **knobs), f"tran {1 / hz / n} {wait + turns / hz} {wait} {1 / hz / n} uic", "v(outA) v(outB) v(smallA) v(wetA)")
    t = np.arange(turns * n) / (n * hz) + wait
    return [[part(np.interp(t, y[:, 0], y[:, k]), m * hz, n * hz) for m in (1, 2, 3)] for k in (1, 2, 3, 4)]
def small():
    """By frequency: the first harmonic at the right output and the left one, the compressor's and the right delayed sound's; with the sound in the right alone, and in both; in mode 3 and 4."""
    jobs = [(.5, hz, both, four) for both, four in ((False, False), (False, True), (True, False)) for hz in (55, 110, 410, 1000, 2510, 5010)]
    for (volts, hz, both, four), y in zip(jobs, together(lambda v, hz, both, four: play(v, hz, both, four=four), jobs)):
        print(f"({str(both).lower()}, {str(four).lower()}, {hz:.1f}, [" + ", ".join(f"{h[0]:.5f}" for h in y) + "]),", flush=True)
def tones():
    """Loud tones in the right: the delayed sound, and its harmonics below the first in dB, then the left output, which has nothing else. The offset has the sign that
    crates/synth-dsp/src/compander.rs gives it; a real cell may lean either way. 1.737 V is the +4 dBm that the unit is made for, 5.493 V its most."""
    jobs = [(volts, hz) for volts in (.1, 1.737, 5.493) for hz in (110, 410, 1000)]
    for (volts, hz), y in zip(jobs, together(lambda v, hz: play(v, hz, offset=-.9e-3), jobs)):
        print(f"({volts}, {hz:.1f}, " + ", ".join(f"[{h[0]:.5f}, {db(h[1] / h[0]):.1f}, {db(h[2] / h[0]):.1f}]" for h in (y[3], y[1])) + "),", flush=True)

if __name__ == "__main__":
    tables = dict(clock=clock, sweep=sweep, small=small, tones=tones)
    for name in sys.argv[1:] or tables: tables[name]()
