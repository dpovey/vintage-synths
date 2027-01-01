# /// script
# dependencies = ["numpy"]
# ///
"""The Musitronics Mu-Tron III's circuit in ngspice, and the one in `crates/synth-dsp/src/fx/touch_circuit.rs` against it. notes/filter-mu72.md has the sources.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/touch_circuit.py NAME...   curves, doubts, loud, moves; `tested` for the rows in touch_tests.rs; `wiring` for whether the solver's circuit has the same parts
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
def chip(mhz=3, slew=1, rail=8):
    """Half a 4558 on 9 V either way: 3 MHz, a volt a microsecond, and stops 1 V short of its supplies."""
    return f"""
.subckt amp plus minus out
B1 0 a I={slew * 30e-6}*tanh(v(plus,minus)/{slew / (6.283185307 * mhz)})
C1 a 0 30p
R1 a 0 1000Meg
B2 a 0 I={slew * 30e-6}*(max(1+(v(a)/{rail}-1)*50,0)^2-max(1+(-v(a)/{rail}-1)*50,0)^2)
E1 out 0 a 0 1
.ends
"""
IDEAL = """
.subckt amp plus minus out
E1 out 0 plus minus 1e6
.ends
"""
OUTS = {"hp": "a2", "bp": "a3", "lp": "a4"}
def sound(source="AC 1", gain=0., peak=0., cell=1e7, low=False, amp=None, R=(), C=()):
    """The sound path. `gain`, `peak`: ohms in the pots. `cell`: of each light sensor."""
    v = dict(R2=3.3e3, R4=120e3, R5=4.7e3, R7=22e3, R8=22e3, R9=12e3, R10=220e3, R12=220e3, C1=4.7e-6, C5=1800e-12, C7=1800e-12) | dict(R) | dict(C)
    more = "C4 m3 a3 2200p\nC6 m4 a4 2200p" if low else ""
    return f"""* filter, from the jack to the mode switch
{LIMIT}{amp or chip()}
Vi in 0 DC 0 {source}
RG in g {max(gain, 1)}
R2 g c {v['R2']}
C1 c m1 {v['C1']}
R4 m1 a1 {v['R4']}
C3 m1 a1 10p
R3 p1 0 120k
C2 p1 0 0.1u
X1 p1 m1 a1 amp
R5 a1 p2 {v['R5']}
R9 a3 pk {v['R9']}
RP pk p2 {max(peak, 1)}
R7 a2 m2 {v['R7']}
R8 a4 m2 {v['R8']}
X2 p2 m2 a2 amp
R10 a2 m3 {v['R10']}
RL1 a2 m3 {cell}
C5 m3 a3 {v['C5']}
X3 0 m3 a3 amp
R12 a3 m4 {v['R12']}
RL2 a3 m4 {cell}
C7 m4 a4 {v['C7']}
X4 0 m4 a4 amp
{more}
"""
def mover(volts, hz, down=False, R23=3.9e3, stop=.3, more=""):
    """From the first chip's output to the light sensor, which by our model of it is a capacitor's volts, in microsiemens."""
    into = "R14 k5 m5 22k" + ("\nR24 k5 m5 12k" if down else "")
    ways = "R19 vp p6 180k\nR20 p6 0 120k\nR21 ctl m6 120k" if down else "Vw p6 ctl 0\nR21 ctl m6 120k"
    return f"""* the envelope and the lamp
{LIMIT}{chip()}
.model dd d(IS=2.52n N=1.752 RS=.568 CJO=4p TT=5n)
.model led d(IS=7.6e-18 N=2)
Vp vp 0 9
Vn vn 0 -9
Bi a1 0 V=time<{stop} ? {volts}*sin(6.283185307*{hz}*time) : 0
C8 a1 k5 2.2u
{into}
R15 p5 0 1Meg
X5 p5 m5 o5 amp
D1 m5 o5 dd
D2 o5 b5 dd
R16 b5 m5 1Meg
R17 b5 ctl 330
C9 ctl 0 4.7u
R18 ctl vn 47k
{ways}
X6 p6 m6 o6 amp
DL o6 k6 led
R22 k6 m6 120k
R23 k6 0 {R23}
{more}
* 20.5 k/mA^1.1 and 1.3 k is what it comes to; it gets there by the law of phase-se68.md's sensors
Bs 0 lit I=.36*(pwr(1e3/(20.5*pwr(max(v(k6)/{R23}*1e3,1e-6),-1.1)+1.3),2.0394)-pwr(max(v(lit),1e-6),2.0394))
Cs lit 0 1 IC=1e-3
.ic v(ctl)=-.0628
"""
def curve(out="bp", **k):
    d = run(sound(**k), "ac dec 200 20 20k", f"vdb({OUTS[out]})"); return d[:, 0], d[:, 1]
def peak(out="bp", **k):
    f, y = curve(out, **k); i = y.argmax(); w = f[y > y[i] - 3]
    return f[i], y[i], f[i] / (w[-1] - w[0])
SHOW = "%.0f Hz %.2f dB Q %.2f"
def curves():
    for low in (False, True):
        for cell in (1e7, 45e3, 13e3, 4.8e3):
            print("LOW " if low else "HIGH", f"{cell:.3g} ohms:", *(f"peak {p:.0f}: " + SHOW % peak(cell=cell, peak=p, low=low) + ";" for p in (0, 15e3, 150e3)))
    for g in (0, 1e5, 1e6): print(f"GAIN pot {g:.0f}: {curve('lp', gain=g)[1][40]:.2f} dB low-pass at 32 Hz")
def doubts():
    k = dict(cell=13e3, peak=150e3)
    for name, more in {"usual": {}, "ideal chips": dict(amp=IDEAL), "TL072": dict(amp=chip(4, 13, 7.5)), "1 MHz": dict(amp=chip(1, .5)), "2.5 MHz": dict(amp=chip(2.5)), "C1 1 u": dict(C={"C1": 1e-6}),
        "caps + 5 %": dict(C={"C5": 1890e-12, "C7": 1890e-12}), "one cap + 10 %": dict(C={"C5": 1980e-12})}.items():
        print(f"{name}: " + SHOW % peak(**k, **more) + f"; 40 Hz {np.interp(40, *curve('lp', **more)):.2f} dB")

FOLLOWED = [(.2, 110, False), (1, 110, False), (1, 1000, False), (5, 440, False), (8, 110, False), (.2, 110, True), (1, 440, True), (5, 440, True)]
AT = (.003, .01, .03, .1, .29, .33, .4, .6, 1.2)
def moves(R23=3.9e3):
    """A tone from the first chip for 0.3 s, then silence. Volts on C9, milliamperes in the lamp and kiloohms of a sensor at these seconds."""
    print("V, Hz, DOWN: volts at", AT, "s; milliamperes; kiloohms")
    def one(v, hz, down):
        d = run(mover(v, hz, down, R23), "tran 10u 1.25 0 10u", "v(ctl) v(k6) v(lit)")
        t = d[:, 0]
        return [np.interp(AT, t, d[:, 1]), np.interp(AT, t, d[:, 2]) / R23 * 1e3, 1e3 / (np.interp(AT, t, d[:, 3]) + .1)]
    for k, (v, a, r) in zip(FOLLOWED, together(one, FOLLOWED)):
        print(f"  ({k[0]:.1f}, {k[1]:.1f}, {str(k[2]).lower()}, {[round(float(x), 4) for x in v]}, {[round(float(x), 4) for x in a]}, {[round(float(x), 2) for x in r]}),")
def tone(out, volts, hz, turns=12, wait=.15, count=5, **k):
    step = 1 / hz / 400
    d = run(sound(f"SIN(0 {volts} {hz})", **k), f"tran {step} {wait + turns / hz} {wait} {step}", f"v({OUTS[out]})")
    at = d[0, 0] + np.arange(12000) / 12000 * turns / hz
    return np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * n for n in range(1, count + 1)]] / 6000
LOUD = [("lp", 110, .1, 0, 0, 13e3), ("lp", 110, .3, 0, 0, 13e3), ("hp", 110, .3, 0, 0, 13e3), ("bp", 440, .3, 0, 15e3, 45e3), ("bp", 1000, .3, 33e3, 150e3, 45e3), ("lp", 1000, 1, 0, 15e3, 13e3), ("hp", 1000, 1, 1e5, 0, 13e3)]
def loud():
    for (out, hz, v, g, p, cell), y in zip(LOUD, together(lambda out, hz, v, g, p, cell: tone(out, v, hz, gain=g, peak=p, cell=cell), LOUD)):
        print(f"  ({list(OUTS).index(out)}, {hz:.1f}, {v}, {g:.1f}, {p:.1f}, {cell:.1f}, [{y[0]:.4f}, {', '.join(f'{db(x / y[0]):.1f}' for x in y[1:])}]),")
SMALL = [("lp", 0, 0, 1e7, False), ("lp", 1e6, 15e3, 45e3, False), ("bp", 0, 15e3, 13e3, False), ("bp", 0, 150e3, 13e3, True), ("hp", 1e5, 150e3, 45e3, True), ("hp", 0, 0, 4.8e3, False)]
def tested():
    """The rows that `touch_tests.rs` holds the solver to."""
    hz = (30, 100, 300, 1000, 3000, 8000)
    def one(out, gain, peak, cell, low):
        f, y = curve(out, gain=gain, peak=peak, cell=cell, low=low); return np.interp(np.log(hz), np.log(f), y)
    for (out, g, p, cell, low), y in zip(SMALL, together(one, SMALL)):
        print(f"  ({list(OUTS).index(out)}, {g:.1f}, {p:.1f}, {cell:.1f}, {str(low).lower()}, {[round(float(x), 2) for x in y]}),")
    loud()
def wiring():
    mine = spice.ours("synth-dsp", "fx::touch::tests::netlist")
    spice.compare(sound(cell=13e3, peak=15e3, gain=1e5, low=True), mine, ("v(a4)", spice.outputs(mine)[2]), inputs=("in",))

# for `scripts/fxmatch.py`, with the light standing still
UNIT = spice.Unit(net=lambda source="SIN(0 0 1)", **k: sound(source, **k), out="v(a4)", settings={"dark": {"cell": 1e7, "peak": 15e3}, "middle": {"cell": 45e3, "peak": 15e3}, "bright": {"cell": 13e3, "peak": 150e3}},
    plays=("synth-dsp", "fx::touch::tests::plays"))

if __name__ == "__main__":
    for name in sys.argv[1:] or ["curves", "doubts"]: globals()[name]()
