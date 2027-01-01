# /// script
# dependencies = ["numpy"]
# ///
"""The circuits of a tonewheel organ and of its loudspeaker cabinet in ngspice, typed from the drawings: figure 24 of Hammond's service manual for the B-3 and C-3, and
Electro Music's drawing of the 122's amplifier. notes/organ-h55.md has the sources. Needs `ngspice` on the path (brew install ngspice).

Here every circuit is whole: all four valves of the preamplifier share their cathode resistor, the transformers are coils with a common field, and the vibrato's line has its
coils. The plug-in's are cut apart where one feels little of the next, so that this also tests the cuts.

  uv run scripts/tonewheel_circuit.py            all the tables but `tested`
  uv run scripts/tonewheel_circuit.py NAME...    only these: rest, gain, drop, line, decay, speaker
  uv run scripts/tonewheel_circuit.py tested     the rows that the plug-in's and the cabinet's tests hold the solver to
"""
import sys
import numpy as np
import spice
from spice import db, run, together
from valve_stages import AX7, BH7, pentode, triode

spice.SECONDS = 120

# amperes, amplification, volts over which it opens, offset, power: fitted to the data sheets that crates/synth-dsp/src/solver/valves.rs names
AU7, AU7_LOW = (5.978e-4, 15.865, 1.6278, 0, 1.4642), (2.5521e-3, 14.652, 1.6939, -3.7592, 1.0)
AU6, K6550 = (2.75e-3, 36.855, .4913, 0, 1.3377), (3.02e-3, 8.3292, 6.0, 0, 1.4021)
SHARES = (.011, .069, .361, .58, .767)

def coils(name, first, second, ratio, henries, leak, wire):
    """A transformer: its primary's henries, `ratio` turns of it for one of the secondary, and what leaks, seen from the primary."""
    return f"R{name} {first[0]} {name}i {wire}\nL{name}1 {name}i {first[1]} {henries}\nL{name}2 {second[0]} {second[1]} {(henries + leak) / ratio ** 2}\nK{name} L{name}1 L{name}2 {(henries / (henries + leak)) ** .5}\n"

def taps():
    """What lies on the line's first six places."""
    return "".join(f"Ru{i} l{i} tap{i} {a}\nRd{i} tap{i} com {b}\n" for i, (a, b) in enumerate((("27k", "68k"), ("56k", "150k"), ("39k", "150k"), ("33k", "180k"), ("18k", "180k"), ("12k", "180k"))))
def preamp(v1="", v2="", drum="", pedal=1, tone=.82, loud=True, chorus=False, tap=None, bars=1e-6, whole=True, lifted=False, stray=2e-9, held=False):
    """Amperes into the two channels' transformers and the percussion's volts, to the line. `tap`: the place on the vibrato's line that the scanner stands at.
    `whole`: with that line, which takes ngspice long; without it 10 kOhm stand for it. `lifted`: percussion is on, and not SOFT, so R1 is in, with `stray` farads across it.
    `held`: the cathodes that share R17 stay where they are, as in the plug-in."""
    share = np.interp(4 * pedal, range(5), SHARES)
    coil = "".join(f"Lv{i} l{i} wire{i} .5\nRv{i} wire{i} l{i + 1} 435\nCv{i + 1} l{i + 1} com {'4n' if i < 17 else '1n'}\n" for i in range(18))
    return f"""* the preamplifier, AO-28
V280 hh 0 280
V290 h2 0 290
I1 low a DC 0 {v1}
I2 0 b DC 0 {v2}
Vdrum drum 0 DC 0 {drum}
Rload1 a low {1 / bars}
R2 a low 1meg
C1 a low 470p
R1 low 0 {3.9e6 if lifted else .01}
Cstray low 0 {stray}
Rload2 b 0 {1 / bars}
R2b b 0 1meg
C1b b 0 470p
* the channel without vibrato: V1
R3 a 0 270k
R6 a g1 47k
C3 g1 k 100p
Cgk1 g1 k 5.5p
R7 hh s1 2.2meg
C4 s1 0 .33u
R8 hh p1 470k
{pentode("v1", "p1", "g1", "s1", "k", AU6, share=.38)}C5 p1 f1 .01u
R5 f1 a 10meg
R4 a f2 1.8meg
C2 f2 f1 39p
R9 f1 m 820k
R10 m 0 3.9meg
C6 m d 30p
* the channel with vibrato: V2 and half of V3
R12 b 0 270k
R16 b g2 47k
C8 g2 k 100p
Cgk2 g2 k 5.5p
R20 hh s2 2.2meg
C10 s2 0 .33u
R19 hh p2 470k
{pentode("v2", "p2", "g2", "s2", "k", AU6, share=.38)}{'Vk k 0 1.78' if held else 'R17 k 0 1200' + chr(10) + 'C9 k 0 30u'}
C12 p2 g3a 4700p
R21 g3a q 1meg
R25 h2 p3a 100
{triode("v3a", "p3a", "g3a", "k3a", BH7, ohms=1000)}Cgp3a g3a p3a 2.6p
R22 k3a q 820
R23 q 0 22k
R24 q 0 22k
C13 k3a l0 1u
C11 k3a s 4700p
R18 s 0 10meg
R14 s y 10meg
R15 y b 2.7meg
R13 y z 4.7meg
C7 z b 24p
* the vibrato's line
{coil + taps() + 'R77 l18 com 15k' if whole else 'R77 l0 com 10k'}
R44 com 0 {'22k' if chorus else '.01'}
Cscan {'0' if tap is None else tap} d 30p
* what comes together at V4
Cdrum drum d 150p
R27 d 0 1.8meg
R28 d g4a 270k
C15 p4a d 51p
Cgp4a g4a p4a 1.7p
Cgk4a g4a k 1.6p
R29 hh p4a 330k
{triode("v4a", "p4a", "g4a", "k", AX7)}C16 p4a e1 .033u
* the expression pedal
C18 e1 n1 220p
R30 e1 n1 1.8meg
R31 n1 x1 68k
C19 x1 0 2200p
C20 n1 n2 220p
R32 n1 n2 1.8meg
R33 n2 x2 68k
C21 x2 0 1000p
R34 n2 0 15meg
Cup e1 r {200e-12 * share}
Cdown n2 r {200e-12 * (1 - share)}
R35 r 0 3.3meg
C22 e2 r 75p
Cgp4b r p4b 1.7p
Cgk4b r k 1.6p
R36 hh p4b 330k
{triode("v4b", "p4b", "r", "k", AX7)}C23 p4b e2 .033u
R37 e2 pp 270k
R38 pp 0 390k
R39 pp f 330k
C24 e2 f 82p
Rtab e2 f {10 if loud else 1e9}
R40a f g3 {300e3 * (1 - tone) + 1}
R40b g3 t {300e3 * tone + 1}
R41 t t2 100k
C25 t2 0 1000p
{triode("v3b", "p3", "g3", "k3", BH7, ohms=1000)}Cgp3b g3 p3 2.6p
Cgk3b g3 k3 3.2p
R42 k3 0 1200
C26 k3 0 30u
{coils("T3", ("h2", "p3"), ("out", "0"), 7.07, 33, .41, 500)}Rline out 0 200
"""

def percussion(source="AC 1", charge=27.9, soft_tab=False):
    """From the volts on the drawbar's wire to those that go to V4, with the charge on C31 held."""
    return f"""* percussion
V205 q 0 205
V37 k7 0 37
Vh h 0 DC 0 {source}
Et4 s 0 h 0 33
R47 s g5 47k
C29 g5 k5 100p
Cgk5 g5 k5 1.8p
Cgp5 g5 p5 1.6p
{triode("v5", "p5", "g5", "k5", AU7, ohms=1000)}R49 k5 0 2200
C30 k5 0 25u
R48 s f5 470k
C28 f5 p5 .047u
Rt5 q a5 500
L51 a5 p5 30
L52 ga ct 30
L53 ct gb 30
K51 L51 L52 .99999
K52 L51 L53 .99999
K53 L52 L53 .99999
V31 ct 0 {charge}
{triode("v7a", "pa", "ga", "k7", AU7_LOW, ohms=1000)}{triode("v7b", "pb", "gb", "k7", AU7_LOW, ohms=1000)}Cpa pa k7 5p
Cpb pb k7 5p
Rpa pa ia 300
Rpb pb ib 300
L61 ia q 40
L62 q ib 40
L63 p 0 {160 / 1.5 ** 2}
K61 L61 L62 .999
K62 L61 L63 .9995
K63 L62 L63 .9995
R61 p 0 33k
{'R46 p 0 12k' if soft_tab else ''}
R62 p n 100k
C32 p n 390p
C33 n 0 3300p
C34 n o 1000p
R63 o 0 390k
C35 o 0 150p
"""

def cabinet(source="AC 1", volume=1):
    """Volts across the line, both ends of it away from the ground, to those at the loudspeakers."""
    half = lambda n, grid, end: f"""R{n}1 c{n} {grid} 1meg
Cg{n} w{n} {grid} .015u
{triode(f"2{n}", f"p{n}", grid, "k2", AU7, ohms=1000)}R{n}2 v260 p{n} 56k
Cc{n} p{n} d{n} .1u
R{n}3 d{n} 0 220k
{pentode(f"p{n}", end, f"d{n}", "v310", "kk", K6550, share=.055, knee=(6e-3, 31, 4))}Cf{n} {end} f{n} 4700p
R{n}4 f{n} d{n} 390k
Ce{n} {end} 0 4700p
Vc{n} c{n} 0 0
R{n}5 {end} j{n} 70
"""
    return f"""* the 122's amplifier
V1 v260 0 260
V2 v310 0 310
V3 v420 0 420
Vin in 0 DC 0 {source}
Ea la 0 in 0 .5
Eb lb 0 in 0 -.5
R1 la wa 10k
R3 lb wb 10k
Rv wa wb {1e5 * volume + 1}
{half("a", "ga", "ea")}{half("b", "gb", "eb")}C7 ga gb 1000p
R6 k2 0 1.2k
R12 kk 0 150
C11 kk 0 200u
L1 ja v420 10
L2 v420 jb 10
L3 o 0 {40 * 16 / 6600}
K1 L1 L2 .998
K2 L1 L3 .9994
K3 L2 L3 .9994
Rs o 0 16
"""

def tone(net, out, size, hz=1000, wait=.3, turns=8, steps=150, count=5, more=""):
    """Volts of the first harmonics of a sine that starts from rest."""
    end = wait + turns / hz
    got = run(net(f"SIN(0 {size} {hz})"), f"{more}\ntran {1 / hz / steps} {end} {wait} {1 / hz / steps}", out)
    if got[-1, 0] < end * .9999: sys.exit(f"ngspice stopped at {got[-1, 0]} s")
    t = np.linspace(wait, end, turns * steps, endpoint=False)
    y = np.interp(t, got[:, 0], got[:, 1])
    return np.array([spice.part(y, hz * (n + 1), steps * hz) for n in range(count)])

def rest():
    got = lambda net, names: {n: float(v) for n, v in zip(names.split(), run(net, "op", " ".join(f"v({n})" for n in names.split()))[0][1:].round(1))}
    print("volts at rest. The drawing: screens 60, p1 and p2 130, k 1.7, p4a 145, p4b 140, k3a 100, k3 12, p3 285\n ", got(preamp(), "s1 p1 k p4a p4b s2 p2 k3a q k3 p3"))
    print("the percussion. The drawing: k5 8.5, p5 and both plates of V7 200\n ", got(percussion(charge=25), "k5 p5 pa pb"))
    print("the cabinet's. The drawing: k2 6, its plates 130, kk 25, the 6550s' plates 415\n ", got(cabinet(), "k2 pa kk ea"))

HERTZ = (34, 66, 130, 500, 1000, 3000, 6000)
def at(net, out, hertz=HERTZ):
    got = run(net, f"ac dec 100 {min(20, hertz[0])} 12k", out)
    return [round(float(np.interp(np.log(f), np.log(got[:, 0]), got[:, 1])), 2) for f in hertz]
WAYS = [("without vibrato, the pedal down", dict(v1="AC 1")), ("half down", dict(v1="AC 1", pedal=.5)), ("up", dict(v1="AC 1", pedal=0)), ("SOFT", dict(v1="AC 1", loud=False)),
        ("tone at 0", dict(v1="AC 1", tone=0)), ("with vibrato, at place 0", dict(v2="AC 1", tap="tap0")), ("at place 18", dict(v2="AC 1", tap="l18")), ("chorus, at place 18", dict(v2="AC 1", tap="l18", chorus=True)),
        ("percussion", dict(drum="AC 1")), ("percussion on NORMAL", dict(v1="AC 1", lifted=True))]
DEEP = (3, 10, 34)
def gain():
    print(f"volts on the line in dB for an ampere, or for a volt of the percussion's, at {HERTZ} Hz")
    for (name, knobs), y in zip(WAYS, together(lambda name, knobs: at(preamp(**knobs), "vdb(out)"), WAYS)): print(f"  {name:<32}", y)
    print("gains at 130 Hz, by the drawing 27, 75 and 62 for V1 and V4, 18 for V3: from a to f1, d to p4a, r to p4b, g3 to p3")
    print(" ", run(preamp(v1="AC 1"), "ac lin 1 130 130", "vm(f1)/vm(a) vm(p4a)/vm(d) vm(p4b)/vm(r) vm(p3)/vm(g3) vm(k3a)/vm(b)")[0][1:].round(1))
def drop():
    """Percussion on NORMAL against SOFT. Siemens of the contacts: one key with the first three drawbars out brings 4.3e-7, four keys 1.5e-6."""
    print(f"dB that the drawbars drop by with percussion on NORMAL, by the farads across R1, at {HERTZ} Hz")
    for bars in (4.3e-7, 1.5e-6):
        soft = at(preamp(v1="AC 1", bars=bars), "vdb(out)")
        for stray in (1e-12, 1e-10, 5e-10, 1e-9, 2e-9, 3e-9): print(f"  {bars:g} S, {stray:g} F", [round(a - b, 1) for a, b in zip(at(preamp(v1="AC 1", bars=bars, lifted=True, stray=stray), "vdb(out)"), soft)])
PLACES = ("tap0", "tap1", "tap3", "l6", "l12", "l18")
def line():
    print(f"the vibrato's line: dB from the driver to some of its places, and the milliseconds that 500 Hz takes, at {HERTZ} Hz")
    for chorus in (False, True):
        net = preamp(v2="AC 1", chorus=chorus)
        late = run(net, "ac lin 1 500 500", " ".join(f"cph(v({p})/v(l0))" for p in PLACES))[0][1:]
        for p, turn in zip(PLACES, late): print(f"  {'chorus' if chorus else 'vibrato'} {p:<4}", at(net, f"db(v({p})/v(l0))"), round(float(-turn / 2 / np.pi / .5), 3))
def decay():
    print("percussion: times that V5 and V7 amplify 500 Hz, and V7 to P, by the volts on C31. The drawing: 500 for T4 to T5, and 5.5 for V7 at 25 V")
    for charge in (31.4, 27.9, 25, 23, 21, 19, 17, 15): print(f"  {charge:5} V", run(percussion(charge=charge), "ac lin 1 500 500", "vm(p5)/vm(h) vm(p)/vm(p5) vm(o)")[0][1:].round(3))
LOUD = [(1000, .1), (1000, 1), (1000, 4), (1000, 8), (1000, 16), (1000, 30), (100, 4), (5000, 4)]
def speaker():
    print("the cabinet's amplifier: watts into 16 ohms and harmonics 2 to 5 in dB, by volts on the line")
    for (hz, v), y in zip(LOUD, together(lambda hz, v: tone(cabinet, "v(o)", v, hz), LOUD)): print(f"  {hz} Hz, {v} V: {y[0]:.3f} V, {y[0] ** 2 / 32:.1f} W", db(y[1:] / y[0]).round(1))
def tested():
    """Gains in dB at `HERTZ`, then volts of the first harmonic of a loud tone and the next four in dB below it."""
    row = lambda y: f"[{y[0]:.5g}, {', '.join(f'{db(x / y[0]):.1f}' for x in y[1:])}]"
    print("// whole: amperes or volts to the line, dB")
    for (name, knobs), y in zip(WAYS, together(lambda name, knobs: at(preamp(**knobs), "vdb(out)"), WAYS)): print(f'("{name}", {y}),')
    print("// the lowest, with the cathodes held, at", DEEP); print([at(preamp(v1="AC 1", held=True), "vdb(out)", DEEP), at(preamp(drum="AC 1", held=True), "vdb(out)", DEEP)])
    print("// the line: dB from its near end")
    for chorus in (False, True):
        for p in PLACES: print(f'({str(chorus).lower()}, "{p}", {at(preamp(v2="AC 1", chorus=chorus), f"db(v({p})/v(l0))")}),')
    print("// percussion: dB at 500 Hz by the charge, and by hertz")
    print([(c, round(float(run(percussion(charge=c), "ac lin 1 500 500", "vdb(o)")[0][1]), 2)) for c in (31.4, 27.9, 25, 21, 18)], at(percussion(), "vdb(o)"), at(percussion(soft_tab=True), "vdb(o)"))
    print("// the cabinet's amplifier, dB"); print(at(cabinet(), "vdb(o)"))
    loud = [("no vibrato", lambda s: preamp(v1=s, whole=False), "v(out)", x, hz, .3) for x, hz in ((1e-8, 500), (1e-7, 500), (4e-7, 500), (4e-7, 100))] + [("vibrato", lambda s: preamp(v2=s), "v(l0)", x, hz, .1) for x, hz in ((1e-7, 500), (1e-6, 500))]
    loud += [("percussion", percussion, "v(o)", x, 500, .3) for x in (1e-3, 1e-2, 3e-2)] + [("cabinet", cabinet, "v(o)", v, hz, .3) for hz, v in LOUD]
    for (name, _, _, x, hz, _), y in zip(loud, together(lambda name, net, out, x, hz, wait: tone(net, out, x, hz, wait), loud)): print(f'("{name}", {hz:.1f}, {x:g}, {row(y)}),')

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "gain", "drop", "line", "decay", "speaker"]: globals()[name]()
