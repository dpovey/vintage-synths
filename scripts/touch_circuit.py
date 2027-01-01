# /// script
# dependencies = ["numpy"]
# ///
"""The Musitronics Mu-Tron III's circuit in ngspice, and the one in `crates/synth-dsp/src/fx/touch_circuit.rs` against it. notes/filter-mu72.md has the sources.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/touch_circuit.py NAME...   curves, doubts, loud, moves, spreads, howl, loud_howl; `tested` for the rows in touch_tests.rs; `wiring` for whether the solver's circuit has the same parts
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
def mover(volts, hz, down=False, R23=3.9e3, stop=.3, more="", lighter=.35, darker=1.3, cell=1.):
    """From the first chip's output to the light sensor, which by our model of it is a capacitor's volts, in microsiemens. `lighter`, `darker`: its speeds; `cell`: how many times the data sheet's ohms."""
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
DL o6 kl led
Vl kl k6 0
R22 k6 m6 120k
R23 k6 0 {R23}
{more}
* 20.5 k/mA^1.1 and 1.3 k is what it comes to, by the lamp's own current; it gets there by the law of phase-se68.md's sensors, and has two speeds
Bt 0 to I=1e3/{cell}/(20.5*pwr(max(i(Vl)*1e3,1e-6),-1.1)+1.3)
Rt to 0 1
Bs 0 lit I=(v(to)>v(lit) ? {lighter} : {darker})*(pwr(max(v(to),1e-9),2.0394)-pwr(max(v(lit),1e-6),2.0394))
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
        d = run(mover(v, hz, down, R23), "tran 10u 1.25 0 10u", "v(ctl) i(Vl) v(lit)")
        t = d[:, 0]
        return [np.interp(AT, t, d[:, 1]), np.interp(AT, t, d[:, 2]) * 1e3, 1e3 / (np.interp(AT, t, d[:, 3]) + .1)]
    for k, (v, a, r) in zip(FOLLOWED, together(one, FOLLOWED)):
        print(f"  ({k[0]:.1f}, {k[1]:.1f}, {str(k[2]).lower()}, {[round(float(x), 4) for x in v]}, {[round(float(x), 4) for x in a]}, {[round(float(x), 2) for x in r]}),")
def spreads():
    """How far a loud note opens the filter, how soon, and how it closes, if what isn't known of the sensors and the lamp's resistor were otherwise. RANGE at LOW."""
    def one(name, more):
        d = run(mover(1, 110, **more), "tran 20u 1.3 0 20u", "v(lit)"); hz = lambda s: (np.interp(s, d[:, 0], d[:, 1]) * 1e-6 + .1e-6 + 1 / 220e3) / (2 * np.pi * 4e-9)
        t = np.arange(0, .3, 1e-4); top = hz(.299)
        # the envelope lets go about when the tone ends or some time after: from when the filter has come down by a semitone
        u = np.arange(.3, 1.3, 1e-4); off = u[hz(u) < top * 2 ** (-1 / 12)][0]
        return f"{name}: {top:.0f} Hz, half of it after {t[hz(t) > top / 2][0] * 1e3:.0f} ms; an octave down after {(u[hz(u) < top / 2][0] - off) * 1e3:.0f} ms, two after {(u[hz(u) < top / 4][0] - off) * 1e3 if (hz(u) < top / 4).any() else np.nan:.0f}"
    print("\n".join(together(one, [("as built", {}), ("decay by the cell's own sheet", dict(darker=.455)), ("decay of the P1109", dict(darker=3.9)), ("rise and decay alike, 0.36", dict(lighter=.36, darker=.36)), ("decay 4 times as fast", dict(darker=5.2)), ("decay 12 times as fast", dict(darker=15.6)),
        ("half the ohms", dict(cell=.5)), ("twice the ohms", dict(cell=2)), ("lamp resistor 1.5 k", dict(R23=1.5e3)), ("lamp resistor 10 k", dict(R23=10e3))])))
def howl():
    """Chips lag, and the more the higher the filter's peak: from where does it howl by itself? A click, and what is left of it."""
    def one(hz, mhz):
        cell = 1 / (hz * 2 * np.pi * 1.8e-9 - 1 / 220e3)
        d = run(sound("PULSE(0 1m 0 1u 1u 40u 1)", gain=1e6, peak=150e3, cell=cell, amp=chip(mhz)), "tran 0.5u 0.008 0 0.5u", "v(a4)")
        return f"peak {hz:.0f} Hz, {mhz} MHz: " + ", ".join(f"{abs(d[(d[:, 0] >= u) & (d[:, 0] < u + 5e-4), 1]).max():.1e} V" for u in (5e-4, 3e-3, 7.4e-3)) + " after 0.5, 3 and 7.4 ms"
    print("\n".join(together(one, [(f, 3) for f in (18.7e3, 27e3, 32.5e3, 36e3, 40e3, 44e3, 50e3, 63e3)] + [(63e3, 300)])))
def loud_howl():
    """The same after something loud, with GAIN full: then it begins lower, and how low hangs on how fast the chip's output can move. What is left after 12 ms."""
    SOURCES = {"a click of 1 V": "PULSE(0 1 10u 0.1u 0.1u 21u 1)", "2 ms of 5 V pulses": "PULSE(0 5 10u 1u 1u 100u 250u 8)"}
    def one(hz, slew, pot, name):
        d = run(sound(SOURCES[name], peak=pot, cell=1 / (hz * 2e3 * np.pi * 1.8e-9 - 1 / 220e3), amp=chip(3, slew)), "tran 0.4u 0.014 0 0.4u", "v(a3)")
        y = d[d[:, 0] > .012, 1]; return f"{slew} V/us, PEAK {pot / 1e3:.0f} k, peak {hz} kHz, {name}: " + (f"howls at {np.sum(np.diff(np.sign(y)) > 0) / 2:.1f} kHz" if abs(y).max() > 1 else "dies away")
    print("\n".join(together(one, [(hz, slew, 150e3, name) for slew, all in ((.8, (16, 18, 20)), (1, (21, 22, 23, 25)), (1.7, (30, 32, 34))) for hz in all for name in SOURCES] + [(hz, 1, pot, name) for pot in (5e3, 15e3, 40e3) for hz in (26, 30, 36) for name in SOURCES])))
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
