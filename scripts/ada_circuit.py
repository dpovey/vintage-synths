# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""The A/DA Flanger, revision 3, in ngspice: typed from its maker's drawing 1081, and not from `circuits/flangean79`. notes/flange-an79.md has the sources.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/ada_circuit.py NAME...
    levels    how loud the clean sound comes out with each of the two builders' sets of values
    sings     how much comes round at most, by where the ENHANCE trimmer stands
    top       where the trimmer of the triangle stands
    law       how quickly the clock goes by the volts of its control, for other transistors too, and where the trimmers then stand
    clock     the same as the table in widest_sweep.rs
    tested, loud, gated, swept, mixed, moved    the rows in widest_tests.rs
    wiring    whether the lists of parts make the same circuits
"""
import sys
import numpy as np
import spice
from scipy.interpolate import PchipInterpolator
from scipy.optimize import brentq
from spice import db, run, together
spice.SECONDS = 180

LIMIT = ".options temp=26.826 tnom=26.826 reltol=1e-4 vntol=1e-7 abstol=1e-12\n"
# by their data sheets: hertz, volts a second, and how near the output comes to ground and to 15 V
CHIPS = {"rc3403": (1e6, .6e6, 1, 1.5, 75), "lm324": (1e6, .5e6, .6, 1.5, 100), "mc1458": (1e6, .5e6, 1, 1, 75)}
def chips():
    return "".join(f"""
.subckt {name} plus minus out vp
B1 0 x I={slew}*30p*tanh(v(plus,minus)*{2 * np.pi * hertz / slew})
Cx x 0 30p
Rx x mid {2e5 / (2 * np.pi * hertz * 30e-12):.6g}
Bm mid 0 V=v(vp)/2
B2 x 0 I=1e-2*max(v(x)-v(vp)+{top},0)
B3 0 x I=1e-2*max({bottom}-v(x),0)
E1 o 0 x 0 1
Ro o out {ohms}
.ends""" for name, (hertz, slew, bottom, top, ohms) in CHIPS.items()) + "\n"

# the builder's drawing, and what the list from one modified board has instead
BUILDER = {"c1": "0.01u", "r3": "2.7k", "r10": "27k", "c7": "0.47u", "r39": "22k", "r40": "68k", "c18": "1500p", "r43": "27k"}
LISTED = {"c1": "0.1u", "r3": "4.7k", "r10": "47k", "c7": "0.0047u", "r39": "30k", "r40": "47k", "c18": "1200p", "r43": "4.7k"}
GAIN = .88
T2 = .244 * 20e3
def sound(source="AC 1", enhance=0., odd=0, delay=2e-3, gate=.6, gain=GAIN, t2=None, values=BUILDER, wet=None, loop=1):
    """`enhance`: how far up its knob is. `delay`: of the chip, which is a line that bends nothing here. `gate`: volts at Q1's. `wet`: a source in the chip's place. `loop`: 0 cuts the way round."""
    v, t2 = values, T2 if t2 is None else t2
    return f"""* the sound path
{LIMIT}{chips()}
Vp vp 0 15
Vb vb 0 7.5
Vi in 0 DC 0 {source}
C1 in a {v["c1"]}
R1 a p1a 1k
R5 p1a vb 1Meg
X1a p1a m1a o1a vp rc3403
R4 o1a m1a 30k
R2 m1a b 30k
C2 b 0 4.7u
R3 m1a c {v["r3"]}
C3 c 0 .01u
R9 o1a d 20k
.model d1n914 d(IS=2.52e-9 N=1.752)
D1 d e d1n914
D2 e f d1n914
D3 g d d1n914
D4 f g d1n914
C6 f vb 2.2u
R10 d h {v["r10"]}
C7 h m1b {v["c7"]}
X1b p1b m1b o1b vp rc3403
R11 m1b o1b 47k
C8 m1b o1b 100p
RT1a vp bias0 {20e3 * (1 - .226)}
RT1b bias0 r13 {20e3 * .226}
R13 r13 0 10k
R12 bias0 p1b 68k
C9 p1b wiper .1u
RP1a wiper vb {10e3 * max(enhance, 1e-6)}
RP1b wiper p1top {10e3 * max(1 - enhance, 1e-6)}
RT2 p1top {"o1d" if loop else "vb"} {t2}
R14 o1b i3 1k
C10 i3 0 .01u
{wet or f'''Bin 0 t1 I=v(i3)*{gain}/1000
Rin t1 0 1000
Tline t1 0 t2 0 Z0=1000 TD={delay} REL=1e9 ABS=1e9
Rend t2 0 1000
Echip chip 0 t2 0 2'''}
* of each row's two outputs one has the sound and the other rests, in turns
R22 chip s 100k
R23 vb s 100k
R24 chip s 100k
R25 vb s 100k
C13 s m2c .1u
X2c vb m2c o2c vp rc3403
R26 m2c o2c 43k
C14 m2c o2c 100p
R34 o2c x 10k
R35 x vb 1Meg
Vg gate 0 {gate}
.model j4393 njf(VTO=-1.5 BETA={10e-3 / 1.5 ** 2})
J1 x gate vb j4393
R36 x m1c 10k
R37 x p1c 10k
X1c p1c m1c o1c vp rc3403
R38 m1c o1c 30k
Rsw p1c vb {"1e12" if odd else ".001"}
R39 o1c j {v["r39"]}
C18 j o1d {v["c18"]}
R40 j p1d {v["r40"]}
C19 p1d 0 510p
X1d p1d o1d o1d vp rc3403
R41 o1b m2b 68k
R42 o1c m2b 68k
X2b vb m2b o2b vp rc3403
R43 m2b o2b {v["r43"]}
R44 m2b k 5.1k
C20 k o2b .01u
R45 o2b l 100
C21 l out 1u
R46 out 0 100k
"""
HERTZ = (30, 100, 300, 1000, 3000, 8000, 16000)
def small(hz, node="out", **k): return run(sound(**k), f"ac lin 1 {hz} {hz}", f"vm({node})")[0][1]
def levels():
    for name, values in (("builder", BUILDER), ("listed", LISTED)):
        print(name, "clean, dB:", np.round([db(small(hz, values=values, wet="Vw chip 0 7.5")) for hz in HERTZ], 1))
        print(name, "delayed:  ", np.round([db(small(hz, values=values, source="AC 0", wet="Vw chip 0 7.5 AC 1")) for hz in HERTZ], 1))

def round_(t2, odd):
    """The most that comes round at any pitch with ENHANCE all the way up, were the chip's wire its only loss."""
    hz, v = run(sound(source="AC 0", wet="Vw chip 0 7.5 AC 1", enhance=1, odd=odd, t2=t2), "ac dec 200 10 10k", "vm(i3)").T
    return GAIN * v.max(), hz[v.argmax()]
def sings():
    for t2 in (0, 2e3, 4e3, 5e3, 5.5e3, 6e3, 8e3, 12e3, 20e3): print(f"{t2 / 1e3:5.1f} k:", *(f"{name} {x:.3f} at {hz:.0f} Hz" for name, (x, hz) in (("even", round_(t2, 0)), ("odd", round_(t2, 1)))))
    print("0.97 at", round(brentq(lambda t: max(round_(t, 0)[0], round_(t, 1)[0]) - .97, 0, 20e3, xtol=5)), "ohms")

def turns(volts, beta=.4e-3, vt=1.5, gamma=.6, farads=51e-12, stray=10e-12, r69=1e6, delay=80e-9, ohms=220):
    """Turns a second of the CD4047 with the CD4007's P-channel transistor in the way of its capacitor's charge, for so many volts at its gate."""
    net = f"""* the clock
Vdd vdd 0 15
Vg g 0 {volts}
.model pm PMOS(LEVEL=1 VTO=-{vt} KP={beta} GAMMA={gamma} PHI=.6 LAMBDA=0.01 CBD=1p CBS=1p)
M1 r g s vdd pm W=1u L=1u
R68 s rc 47
R69 rc r {r69}
C29 rc c {farads}
Cs rc 0 {stray}
* a push, or it begins balanced on its threshold
Ik 0 rc PULSE(2m 0 200n 1n 1n 1 2)
Bx 0 x I = 0.5e-3*(1+tanh(15*(v(rc)-7.5)))
Rx x 0 1k
Cx x 0 {delay / 2 / .693e3}
Bw 0 w I = 0.5e-3*(1+tanh(10*(v(x)-.5)))
Rw w 0 1k
Cw w 0 {delay / 2 / .693e3}
Brs 0 r I = {7.5 / ohms}*(1-tanh(10*(v(w)-.5)))
Bcs 0 c I = {7.5 / ohms}*(1+tanh(10*(v(w)-.5)))
Rr r 0 {ohms}
Rc c 0 {ohms}
Cr r 0 20p
Cg s 0 2p
Cc c 0 20p"""
    end = 4e-6
    while end < 3e-3:
        t, w = run(net, f"tran {end / 4000} {end} 0 {end / 4000}", "v(w)").T
        found, low = [], False
        for i in range(len(w) - 1):
            low |= w[i] < .3
            if low and w[i + 1] > .5: found.append(t[i] + (t[i + 1] - t[i]) * (.5 - w[i]) / (w[i + 1] - w[i])); low = False
        if len(found) > 3: return 1 / np.diff(found[1:]).mean()
        end *= 3
    sys.exit(f"the clock stands at {volts} V")
VOLTS = (1, 2, 2.5, 3, 3.5, 3.75, 4, 4.25, 4.5, 4.75, 5, 5.25, 5.5, 5.75, 6, 6.5, 7, 7.5, 8, 9, 10, 11, 12, 13.5)
# MANUAL's two ends at RANGE's wiper, and what the maker's calibration has there
ENDS, CLOCKS = (12.296, 2.362), (1.3e6, 34.8e3)
def law():
    for name, k in {"as ours": {}, "0.3 mA/V2": dict(beta=.3e-3), "0.6 mA/V2": dict(beta=.6e-3), "opens at 1 V": dict(vt=1.), "opens at 2 V": dict(vt=2.), "no body effect": dict(gamma=0), "gates 40 ns": dict(delay=40e-9),
                    "gates 110 ns": dict(delay=110e-9), "5 pF stray": dict(stray=5e-12), "20 pF stray": dict(stray=20e-12)}.items():
        line = PchipInterpolator(VOLTS, np.log(together(lambda v: turns(v, **k), [(v,) for v in VOLTS])))
        fast, slow = (brentq(lambda v: line(v) - np.log(hz), VOLTS[0], VOLTS[-1]) for hz in CLOCKS)
        gain = (slow - fast) / (ENDS[0] - ENDS[1])
        print(f"{name:15} gate {fast:.2f} to {slow:.2f} V, T5 {51 / gain - 82:.1f} k of 100, T4 at {(fast + gain * ENDS[0]) / (1 + gain):.2f} V of 5 to 10; ms of delay along MANUAL:",
              *(f"{512e3 / np.exp(line(slow - gain * x * (ENDS[0] - ENDS[1]))):.2f}" for x in np.linspace(0, 1, 9)))
def clock():
    """Kilohertz at the CD4047's pin 13, from 1 V at its control to 12.5, an eighth of a volt apart."""
    print(", ".join(f"{hz / 1e3:.4g}" for hz in together(turns, [(1 + i / 8,) for i in range(93)])))

def swing(ohms, c23=.01e-6, t3=None, turns_=3.3):
    """The triangle with SPEED's pot at so many ohms: turns a second, its lowest and its highest."""
    t3 = T3 if t3 is None else t3
    about = 49.5e-6 * (ohms + 1e3)
    net = f"""* the triangle
{LIMIT}{chips()}
Vp vp 0 15
R56 vp a 68k
RT3a a m4a {20e3 * (1 - t3) + .01}
RT3b m4a b {20e3 * t3 + .01}
R57 b 0 82k
X4a p4a m4a sq vp mc1458
C23 m4a sq {c23}
R58 sq p4a 100k
R59 tri p4a 75k
R60 sq c {1e3 + ohms}
C24 tri d 33u
C25 c d 33u
Rd d 0 1e12
X4b p4b c tri vp mc1458
R47 p4b 0 2.7k
R61 p4b vp 2.7k
.ic v(tri)=5 v(c)=7.5 v(d)=6"""
    end = turns_ * about + .02
    t, y = run(net, f"tran {end / 2e4} {end} 0 {min(end / 4000, 2e-4)} uic", "v(tri)").T
    late = t > .3 * end
    t, y = t[late], y[late]; mid = (y.min() + y.max()) / 2
    up = np.nonzero((y[1:] > mid) & (y[:-1] <= mid))[0]
    at = t[up] + (t[up + 1] - t[up]) * (mid - y[up]) / (y[up + 1] - y[up])
    return 1 / np.diff(at).mean(), y.min(), y.max()
def top():
    "Where T3 stands for a triangle whose top is at MANUAL's."
    t3 = brentq(lambda x: swing(30e3, t3=x)[2] - ENDS[0], 0, 1, xtol=1e-3)
    print(f"T3 at {t3:.3f}:", swing(30e3, t3=t3))
T3 = .118
def swept():
    for (ohms,), (hz, low, high) in zip(jobs := [(o,) for o in (1e3, 3e3, 10e3, 30e3, 100e3)], together(swing, jobs)): print(f"({ohms}, {hz:.4f}, [{low:.3f}, {high:.3f}]),")

def mixer(up, share, triangle):
    """MANUAL's op-amp, RANGE's pot and the op-amp that drives the clock's transistor. `up`: how far up MANUAL is, as an expression that may have the time in it. `share`: of RANGE."""
    return f"""* the control volts
{LIMIT}{chips()}
Vp vp 0 15
Vt tri 0 {triangle}
R48 vp p2a 100k
R49 p2a 0 51k
X2a p2a five five vp rc3403
R50 five tip 100
* the pot, whose clockwise end is at ground
Bup up 0 V={up}
Bp3a five wiper I=v(five,wiper)/(1+10k*v(up))
Bp3b wiper 0 I=v(wiper)/(1+10k*(1-v(up)))
R51 five p3d 22k
R52 p3d 0 100k
R53 wiper m3d 510k
R54 m3d man 1Meg
X3d p3d m3d man vp lm324
RP4a man range {50e3 * share + .01}
RP4b range tri {50e3 * (1 - share) + .01}
R62 vp vc 47
C26 vc 0 33u
R63 vc t4a 20k
RT4a t4a p3c {20e3 * (1 - T4)}
RT4b p3c t4b {20e3 * T4}
R64 t4b 0 20k
C27 p3c 0 4.7u
R65 range t5 82k
RT5 t5 m3c {100e3 * T5}
X3c p3c m3c control vc lm324
R66 m3c control 51k
C28 m3c control .1u
R67 control 0 10k"""
T4, T5 = .378, .203
def mixed():
    """Volts at the clock's transistor, for places of MANUAL and RANGE and volts of the triangle."""
    jobs = [(up, share, tri) for up, tri in ((0, 7.4), (.5, 3.), (.5, 12.), (1, 3.)) for share in (0, .25, .5, .75, 1)]
    for job, y in zip(jobs, together(lambda *j: run(mixer(*j), "op", "v(control)").flat[-1], jobs)): print(f"({job[0]:.1f}, {job[1]}, {job[2]}, {y:.3f}),", end=" ")
    print()
AFTER = (1e-3, 2e-3, 5e-3, 10e-3, 20e-3, 40e-3)
def moved():
    """The same after MANUAL jumps from a quarter to three quarters, with RANGE down and at half."""
    for share in (0, .5):
        t, y = run(mixer("time<0.05 ? .25 : .75", share, 7.4), "tran 2e-5 .1 0 2e-5", "v(control)").T
        print(f"({share:.1f}, {[round(float(x), 3) for x in np.interp([.05 + a for a in AFTER], t, y)]}),")

def gate_net(source, up):
    return f"""* the threshold
{LIMIT}{chips()}
Vp vp 0 15
Vb vb 0 7.5
Vi first 0 {source}
C16 first p3a .1u
R29 p3a vb 68k
X3a p3a m3a o3a vp lm324
R28 m3a o3a 1.3Meg
R27 m3a a {100 + 10e3 * (1 - up) + .01}
C15 a 0 4.7u
R30 o3a m3b 100k
R31 m3b o3b 100k
X3b vb m3b o3b vp lm324
.model d1n914 d(IS=2.52e-9 N=1.752)
D5 j o3a d1n914
D6 j o3b d1n914
R32 j vb 22k
R33 j gate 22k
C17 gate 0 2.2u"""
TIMES = (.05, .1, .2, .3, .35, .4, .5, .7)
def gated():
    """A tone for 0.3 s, and then silence: volts at Q1's gate."""
    for up, hz, volts in ((0, 200, 1e-3), (0, 200, .01), (0, 200, .1), (1, 200, 1e-4), (1, 200, 1e-3), (1, 1000, .01)):
        t, y = run(gate_net(f"DC 7.5 PULSE(0 1 0 1u 1u 1 2) ".split("PULSE")[0] + f"SIN(7.5 {volts} {hz} 0 0) ", up).replace("Vi first 0 DC 7.5 ", "Vt t 0 ").replace("C16 first", f"Bi first 0 V=7.5+(v(t)-7.5)*(time<0.3 ? 1 : 0)\nRt t 0 1k\nC16 first"), "tran 50u .7 0 20u", "v(gate)").T
        print(f"({up}.0, {hz}.0, {volts}, {[round(float(x), 2) for x in np.interp(TIMES, t, y)]}),")

def tested():
    jobs = [(hz, "out", e, odd) for e in (0., .5, 1.) for odd in (0, 1) for hz in HERTZ]
    got = together(lambda hz, node, e, odd: db(small(hz, node, enhance=e, odd=odd)), jobs)
    for i in range(0, len(jobs), 7): print(f"({jobs[i][2]}, {jobs[i][3]}.0, {[round(float(x), 2) for x in got[i:i + 7]]}),")
def tone(hz, volts, enhance, odd):
    rate = 64 * hz; seconds = max(.5, 40 / hz)
    t, y = run(sound(source=f"SIN(0 {volts} {hz})", enhance=enhance, odd=odd), f"tran {1 / rate} {seconds} {seconds - 20 / hz} {min(1 / rate, 1e-5)}", "v(out)").T
    y = np.interp(seconds - 20 / hz + np.arange(20 * 64) / rate, t, y)
    return [spice.part(y, n * hz, rate) for n in range(1, 6)]
def loud():
    jobs = [(200., .1, 0., 0), (200., 1., 0., 0), (1000., .3, 0., 1), (1000., 1., 0., 0), (1000., 1., .5, 1), (3000., 1., 0., 0), (200., 1., .8, 0), (5000., 1., 0., 0), (8000., 1., 0., 0), (8000., .3, .5, 0), (12000., 1., 0., 0)]
    for job, y in zip(jobs, together(tone, jobs)): print(f"({job[0]}, {job[1]}, {job[2]}, {job[3]}.0, [{y[0]:.4f}, {', '.join(f'{db(x / y[0]):.1f}' for x in y[1:])}]),")

def wiring():
    mine = spice.ours("synth-dsp", "fx::widest::tests::netlist_of_the_sound")
    spice.compare(sound(wet="Vw chip 0 7.5", enhance=.5), mine, ("v(out)", spice.outputs(mine)[0]), inputs=("in", "chip", "p15", "vp", "vb"))
    mine = spice.ours("synth-dsp", "fx::widest::tests::netlist_of_the_gate")
    spice.compare(gate_net("DC 7.5 AC 1", 0), mine, ("v(gate)", spice.outputs(mine)[0]), inputs=("first", "vp", "vb"))

UNIT = spice.Unit(net=lambda source="AC 1", enhance=0., odd=0, delay=2e-3, **k: sound(source, enhance=enhance, odd=odd, delay=delay, **k), out="v(out)",
    settings={"even": {"enhance": 0., "odd": 0}, "odd": {"enhance": 0., "odd": 1}, "round": {"enhance": .7, "odd": 0}}, plays=("synth-dsp", "fx::widest::tests::plays"), volts=(.03, .1, .3, 1))
if __name__ == "__main__":
    for name in sys.argv[1:]: globals()[name]()
