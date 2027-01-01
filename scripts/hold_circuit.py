# /// script
# dependencies = ["numpy"]
# ///
"""The Maestro FSH-1's circuit in ngspice, and the one in `crates/synth-dsp/src/fx/hold_circuit.rs` against it. notes/filter-ma74.md has the sources.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/hold_circuit.py NAME...   rest, curves, doubts, loud, moves, clocks; `tested` for the rows in hold_tests.rs; `wiring` for whether the solver's circuit has the same parts
"""
import sys
import numpy as np
import spice
from spice import db, together

def run(net, control, columns):
    """`spice.run`, and sure that it got to the end: ngspice can stop partway and call it a success."""
    d = spice.run(net, control, columns)
    if control.startswith("tran") and d[-1, 0] < .9999 * float(control.split()[2]): sys.exit(f"ngspice stopped at {d[-1, 0]} s of {control}")
    return d

LIMIT = ".options temp=26.826 tnom=26.826 cputime=60\n"
# A CA3080 from its transistors: a pair, its tail's mirror, and the three mirrors that take both sides' currents to the output. Its data sheet's drawing.
OTA = """
.model n3080 npn(IS=2e-16 BF=125 VAF=100 CJE=.5p CJC=.6p TF=.35n)
.model p3080 pnp(IS=2e-16 BF=60 VAF=60 CJE=.5p CJC=1p TF=4n)
.subckt ca3080 plus minus out bias vp vn
D1 bias vn2 dn
Vz vn2 vn 0
Q3 tail bias vn n3080
Q1 a minus tail n3080
Q2 b plus tail n3080
Q4 a a4 vp p3080
Q5 a4 a4 vp p3080
Q6 m a a4 p3080
Q7 b b7 vp p3080
Q8 b7 b7 vp p3080
Q9 out b b7 p3080
Q10 out m c n3080
Q11 c c vn n3080
Q12 m c vn n3080
.model dn d(IS=2e-16 N=1)
.ends
"""
# The same as the solver has it: a pair, what its bases take, and an output that stops short of the supplies.
SIMPLE = """
.subckt ca3080 plus minus out bias vp vn
D1 bias z dn
Vz z vn 0
.model dn d(IS=2e-16 N=1)
B1 0 out I=i(Vz)*tanh(v(plus,minus)/.0517)
B2 plus 0 I=i(Vz)*tanh(v(plus,minus)/.0517)/250
B3 minus 0 I=-i(Vz)*tanh(v(plus,minus)/.0517)/250
B4 out 0 I=1e-4*max(1+(v(out)/7-1)*50,0)^2
B5 0 out I=1e-4*max(1+(-v(out)/7.5-1)*50,0)^2
.ends
"""
def pot(turned):
    """The range pot's two ends, in ohms."""
    return max(1, 1e5 * (1 - turned)), max(1, 1e5 * turned)
def sound(source="AC 1", amps=50e-6, turned=.4, ota=OTA, C5="27n", R7="1Meg", supply=8, early="VAF=80", jfet="VTO=-3 BETA=.78m LAMBDA=.01", gain=200):
    """The sound path, with each chip given `amps`. The range pot's wiper sees 22 k to where the envelope's op-amp holds its input."""
    top, low = pot(turned)
    return f"""* filter, from the jack to the output
{LIMIT}.model qn npn(IS=1e-14 BF={gain} BR=4 {early})
.model jf njf({jfet})
{ota}
Vp vp 0 {supply}
Vn vn 0 -{supply}
Vi in 0 DC 0 {source}
C1 in b0 47n
R2 b0 0 100k
R1 b0 b 10k
Q1 vp b e qn
R3 e vn 22k
C2 e s 150n
R15a s w {top}
R15b w 0 {low}
R16 w fo 22k
Vfo fo 0 0
R4 s m1 100k
R5 m1 0 3.3k
R7 m1 y {R7}
X1 v2 m1 g1 p1 vp vn ca3080
I1 0 p1 {amps}
C3 g1 0 1n
J1 vp g1 y jf
R8 y vn 12k
R9 y m2 100k
R10 m2 0 3.3k
R12 p2 0 3.3k
X2 p2 m2 v2 q2 vp vn ca3080
I2 0 q2 {amps}
C5 v2 0 {C5}
R11 y o1 3.3k
C4 o1 o 150n
R14 o 0 100k
"""
# a 741 on 9 V either way: 1 MHz, half a volt a microsecond, and stops 1 V short of its supplies
CHIP = """
.subckt lm741 plus minus out
B1 0 a I=15e-6*tanh(v(plus,minus)/.0796)
C1 a 0 30p
R1 a 0 1000Meg
B2 a 0 I=15e-6*(max(1+(v(a)/8-1)*50,0)^2-max(1+(-v(a)/8-1)*50,0)^2)
E1 o 0 a 0 1
R2 o out 75
.ends
"""
MOVES = LIMIT + """.model dd d(IS=2.52n N=1.752 RS=.568 CJO=4p TT=5n)
.model qp pnp(IS=1.41e-15 BF=180 VAF=18.7 BR=4)
.model jf njf(VTO=-3 BETA=.7778m CGS=3p CGD=3p IS=1e-14)
Vp vp 0 9
Vn vn 0 -9
Vq vq 0 -8
""" + CHIP + OTA
# from the emitter of Q3 to the two chips' bias pins, whose own transistors take the current
BIAS = """
R21 vp e3 1Meg
R22 e3 ctl 22k
Q3 c 0 e3 qp
R20 c 0 2.7Meg
C7 c 0 150n
R6 c p1 22k
R13 c p2 22k
.model db d(IS=2e-16 N=1)
D8 p1 z1 db
D9 p2 z2 db
Vz1 z1 vq 0
Vz2 z2 vq 0
"""
def pedal(volts, hz, turned=1.0, stop=.3):
    """All of it in FILTER, from the jack: the sound path, the envelope that loads it, and the current that tunes it."""
    top, low = pot(turned)
    return f"""* the whole pedal
{MOVES}
.model qn npn(IS=1e-14 BF=200 BR=4)
{SIMPLE.replace("ca3080", "ota").replace("dn", "dq")}
Vh vh 0 8
Bi in 0 V=time<{stop} ? {volts}*sin(6.283185307*{hz}*time) : 0
C1 in b0 47n
R2 b0 0 100k
R1 b0 b 10k
Q1 vh b e qn
R3 e vq 22k
C2 e s 150n
Ra s w {top}
Rb w 0 {low}
R16 w m 22k
X5 0 m o lm741
D2 m o dd
D3 o k dd
R17 k m 1Meg
R18 k ctl 3.3k
C6 vp ctl 4.7u
R19 ctl 0 100k
R21 vp e3 1Meg
R22 e3 ctl 22k
Q3 c 0 e3 qp
R20 c 0 2.7Meg
C7 c 0 150n
R6 c p1 22k
R13 c q2 22k
R4 s m1 100k
R5 m1 0 3.3k
R7 m1 y 1Meg
X1 v2 m1 g1 p1 vh vq ota
C3 g1 0 1n
J1 vh g1 y jf
R8 y vq 12k
R9 y m2 100k
R10 m2 0 3.3k
R12 p2 0 3.3k
X2 p2 m2 v2 q2 vh vq ota
C5 v2 0 27n
"""
def holder(ohms=330e3, wiper=.5, offset=.5, source="SIN(0 2 7)"):
    """S/H, with a known wave in the noise's place. `ohms`: what is left of the speed pot and R29."""
    return f"""* the clock, the switch and what holds
{MOVES}
Vi no 0 DC 0 {source}
Rwa no w {max(1, 1e4 * (1 - wiper))}
Rwb w 0 {max(1, 1e4 * wiper)}
X5 q m5 ck lm741
R28 ck m5 {ohms}
R32 ck x5 3.3k
D1 x5 m5 dd
C10 m5 vn 150n IC=0
R33 ck q 22k
R34 q 0 47k
R30 ck g5 1Meg
J5 w g5 h jf
C9 h vn 47n
J6 vp h ctl jf
R31 ctl vn 22k
Roa vp t {max(1, 1e5 * (1 - offset))}
Rob t vn {max(1, 1e5 * offset)}
R23 e3 t 100k
{BIAS}"""
def curve(**k):
    d = run(sound(**k), "ac dec 200 20 20k", "vdb(o)"); return d[:, 0], d[:, 1]
def peak(**k):
    f, y = curve(**k); i = y.argmax(); w = f[y > y[i] - 3]
    return f[i], y[i], f[i] / (w[-1] - w[0])
def rest():
    names = "b e g1 y v2 m1"
    for name, o in (("transistors", OTA), ("simple", SIMPLE)):
        d = run(sound(ota=o), "op", " ".join(f"v({n})" for n in names.split()))[0][1:]
        print(name, ", ".join(f"{n} {x:.4f}" for n, x in zip(names.split(), d)))
def curves():
    print("amperes each: peak Hz, dB, Q")
    for a in (3e-6, 10e-6, 30e-6, 100e-6, 155e-6):
        print(f"{a:.0e}", *("%.0f Hz %.2f dB Q %.2f;" % peak(amps=a, ota=o) for o in (OTA, SIMPLE)))
def doubts():
    for name, k in {"usual": {}, "30 n": dict(C5="30n"), "33 n": dict(C5="33n"), "8.7 V": dict(supply=8.7), "gain 100": dict(gain=100), "J201": dict(jfet="VTO=-.8 BETA=1.0m"), "2N5457": dict(jfet="VTO=-1.8 BETA=.93m")}.items():
        print(name, "%.0f Hz %.2f dB Q %.2f" % peak(**k))

FOLLOWED = [(1, 41, .3), (1, 82, .1), (1, 110, .02), (1, 110, .3), (.4, 82, .3), (1, 1000, .3), (.3, 440, .3), (.1, 440, 1), (1, 3000, 1)]
def moves():
    """FILTER, the whole pedal: a tone for 0.3 s, then silence. Volts on C6 and microamperes of one chip at these seconds."""
    at = (.01, .03, .1, .29, .4, .8, 1.5)
    print("range, Hz, V: volts at", at, "s; microamperes")
    def one(turned, hz, volts):
        d = run(pedal(volts, hz, turned), "tran 20u 1.55 0 20u", "v(ctl) i(v.x1.vz)")
        return [np.interp(at, d[:, 0], y) for y in d[:, 1:].T]
    for k, (v, a) in zip(FOLLOWED, together(one, FOLLOWED)): print(f"  ({k[0]:.1f}, {k[1]:.1f}, {k[2]}, {[round(float(x), 4) for x in v]}, {[round(float(x) * 1e6, 3) for x in a]}),")
def clocks():
    """S/H: when the clock turns, and what is held, with a slow sine in the noise's place."""
    def one(ohms):
        long = .25 * ohms / 330e3
        d = run(holder(ohms), f"tran 5u {3 * long + .1} 0 10u uic", "v(ck) v(h) v(ctl) i(vz1) v(m5) v(q)")
        t, ck, h, ctl, a = d[:, :5].T
        up = t[1:][(ck[1:] > 0) & (ck[:-1] <= 0)]; down = t[1:][(ck[1:] < 0) & (ck[:-1] >= 0)]
        return up, down, [np.interp(x + .02, t, y) for x in down for y in (h, ctl, a * 1e6)], ck.min(), ck.max()
    for ohms, (up, down, held, low, high) in zip((330e3, 2.33e6), together(one, [(330e3,), (2.33e6,)])):
        print(f"{ohms:.3g} ohms: period {np.diff(up)[-1] * 1e3:.2f} ms, high for {(down[-1] - up[-1]) * 1e3:.3f} ms, out {low:.2f} to {high:.2f} V; ups {np.round(up[:4], 5)}")
        print("  held, given on, microamperes:", " | ".join(" ".join(f"{x:.3f}" for x in held[i:i + 3]) for i in range(0, 12, 3)))
def tone(volts, hz, amps, turns=12, wait=.4, count=5, ota=SIMPLE, **k):
    step = 1 / hz / 250
    d = run(sound(f"SIN(0 {volts} {hz})", amps, ota=ota, **k), f"tran {step} {wait + turns / hz} {wait} {step}", "v(o)")
    at = d[0, 0] + np.arange(12000) / 12000 * turns / hz
    return np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * n for n in range(1, count + 1)]] / 6000
LOUD = [(1000, .01, 10e-6), (1000, .1, 10e-6), (1000, .3, 10e-6), (1000, 1, 10e-6), (220, 1, 5e-6), (440, 1, 50e-6), (2500, .3, 30e-6)]
# what gives ngspice the models that ours has
ALIKE = dict(ota=SIMPLE, early="", jfet="VTO=-3 BETA=.7778m")
def tested():
    """The rows that `hold_tests.rs` holds the solver to, with the models that it has."""
    hz = (30, 100, 300, 1000, 3000, 8000)
    def one(a):
        d = run(sound(amps=a, **ALIKE), "ac dec 200 20 20k", "vdb(o)"); i = d[:, 1].argmax()
        return d[i], np.interp(np.log(hz), np.log(d[:, 0]), d[:, 1])
    amps = (3e-6, 10e-6, 30e-6, 100e-6, 155e-6)
    for a, (top, g) in zip(amps, together(one, [(a,) for a in amps])): print(f"  ({a}, {top[0]:.0f}.0, {top[1]:.2f}, {[round(float(x), 2) for x in g]}),")
    for (f, v, a), y in zip(LOUD, together(lambda f, v, a: tone(v, f, a, **ALIKE), LOUD)): print(f"  ({f:.1f}, {v}, {a}, [{y[0]:.4f}, {', '.join(f'{db(x / y[0]):.1f}' for x in y[1:])}]),")
def loud():
    """Harmonics of tones, with the chips' transistors and with the simple ones."""
    for name, o in (("transistors", OTA), ("simple", SIMPLE)):
        print(name)
        for (hz, v, a), y in zip(LOUD, together(lambda hz, v, a: tone(v, hz, a, ota=o), LOUD)): print(f"  ({hz:.1f}, {v}, {a}, [{y[0]:.4f}, {', '.join(f'{db(x / y[0]):.1f}' for x in y[1:])}]),")

def wiring():
    """The one part that differs is the diode at the chips' bias pins, which here takes a current that ours is told as a number."""
    mine = spice.ours("synth-dsp", "fx::hold::tests::netlist")
    theirs = sound(amps=3e-5, **ALIKE)
    spice.compare(theirs, mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in", "vp", "vn", "fo"))

# for `scripts/fxmatch.py`, with the filter standing still at `ua` microamperes in each chip
UNIT = spice.Unit(net=lambda source="SIN(0 0 1)", ua=10, **k: sound(source, amps=ua * 1e-6, **k), out="v(o)", settings={name: {"ua": ua} for name, ua in (("rest", 3.1), ("middle", 20), ("high", 60))},
    plays=("synth-dsp", "fx::hold::tests::plays"), alike=ALIKE)

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "curves", "doubts"]: globals()[name]()
