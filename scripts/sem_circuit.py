# /// script
# dependencies = ["numpy"]
# ///
"""The SEM 1A's circuits (Oberheim's drawings of its filter, oscillators, amplifier, envelopes and LFO) in ngspice, to hold Mono-Ob74's against.

Typed from the drawings apart from the Rust code; notes/mono-ob74.md says what each model's numbers are from. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/sem_circuit.py NAME...    these tables: curves, loud, envelope, control, amplifier, lfo, oscillator, pulse, depth, lows, bends; without a name, all
"""
import sys
from math import pi
import numpy as np
import spice

# the solver's temperature
HEAD = ".options temp=26.826 tnom=26.826 reltol=1e-4 abstol=1e-13 vntol=1e-7 method=trap\n"
VT = .02585

# 2N5172 and 2N3905: usual gains. 1N4148. 2N4302: 2 mA and -2 V lie in the middle of its data sheet (0.5 to 5 mA, up to -4 V, 1 to 2 mS)
MODELS = """
.model qn NPN(is=1e-14 bf=200 br=4 vaf=100 cje=8p cjc=4p tf=.4n)
.model qp PNP(is=1e-14 bf=150 br=4 vaf=60 cje=8p cjc=4p tf=.6n)
.model ds D(is=2.52n n=1.752 rs=.568 cjo=4p tt=6n)
.model jf NJF(vto={vto} beta={beta} lambda={bend} is=1e-14 cgs=3p cgd=2p)
* inside a CA3080, so that it has the 9600 uS, 15 Mohm and 2 MHz of its data sheet at 500 uA
.model cn NPN(is=1e-15 bf=150 vaf=270 cje=.6p cjc=.6p cjs=1p tf=.35n)
.model cp PNP(is=1e-15 bf=60 vaf=140 cje=.5p cjc=.8p tf=120n)
"""
# plus, minus, current in, out. Two transistors, a mirror under them, and three of three transistors that take the difference to the output
OTA = """
.subckt ca3080 p m abc out vp vm
q1 a m e cn
q2 b p e cn
d1 abc vm junk
.model junk D(is=1e-15 n=1)
q3 e abc vm cn
* each side goes up into a mirror of three
q4 a a1 vp cp
q4b a1 a1 vp cp
q5 lo a a1 cp
q6 b b1 vp cp
q6b b1 b1 vp cp
q7 out b b1 cp
* and the first comes down again
q8 lo c1 vm cn
q8b c1 c1 vm cn
q9 out lo c1 cn
.ends
"""
def amp(name, p, m, out, hertz, slew, rail=13.5):
    """An op-amp of so many hertz and volts a second: a pair that charges a capacitor, and rails."""
    farads = 30e-12
    most = slew * farads
    return f"""
b{name} 0 {name}x i={most}*tanh({2 * pi * hertz * farads / most}*(v({p})-v({m})))
c{name} {name}x 0 {farads}
r{name} {name}x 0 1e9
d{name}h {name}x {name}h dr{name}
v{name}h {name}h 0 {rail - .6}
d{name}l {name}l {name}x dr{name}
v{name}l {name}l 0 {-rail + .6}
.model dr{name} D(is=1e-14 n=1)
e{name} {name}o 0 {name}x 0 1
r{name}o {name}o {out} 75"""
def over(net, end, control, columns):
    """`spice.run` for a `tran` that lasts until `end`: ngspice can stop on the way and say nothing."""
    y = spice.run(net, control, columns)
    if y[-1, 0] < end * .999: sys.exit(f"ngspice stopped at {y[-1, 0]:.4g} s of {end:.4g}")
    return y
def a741(name, p, m, out): return amp(name, p, m, out, 1e6, .5e6)
# a 301A has 1 MHz and 0.5 V a microsecond with 30 pF
def a301(name, p, m, out, pf): return amp(name, p, m, out, 1e6 * 30 / pf, .5e6 * 30 / pf)

# ohms that a 50 k knob leaves at its end: a guess, as the drawing has none and data sheets only give a most
END = 30
HP, BP, LP = "hp", "bpo", "lpo"
def vcf(source="AC 1", amperes=48e-6, resonance=0., fet=True, chip=True, slow=True, vto=-2., beta=.5e-3, bend=0., start=""):
    """The filter from the mixer's knobs on. `amperes`: into each CA3080. `resonance`: 0..1, the knob. Without `fet` the followers are perfect, without `chip` the CA3080s are a
    formula, and without `slow` the op-amps are far faster than they were. `bend`: how much more a FET lets through for each volt across it; the data sheet only gives a most, .025."""
    k = 1 - resonance
    net = "* the filter\n" + HEAD + MODELS.format(vto=vto, beta=beta, bend=bend) + OTA + f"""
vp vp 0 15
vm vm 0 -15
vin in 0 dc 0 {source}
c15 in i1 .15u
r135 i1 n2 220k
r136 n2 0 220k
r137 n2 0 220k
r139 n2 hp 100k
r138 n2 lp 100k
c18 n2 lp 10p
r141 p3 0 22k
r142 hp a 100k
r144 a 0 220
r145 am 0 220
r148 bp b 100k
r150 b 0 220
r151 bm 0 220
c20 g1 0 300p
c21 g2 0 300p
r147 bp vm 15k
r153 lp vm 15k
* the resonance
r_up bpo w {max(END, 50e3 * (1 - k))}
r_dn w 0 {max(END, 50e3 * k)}
r157 w q 33k
r156 d q 100k
d11 v d ds
d12 d v ds
r159 bpo v 47k
r158 v 0 10k
c22 q n2 .33u
"""
    if chip: net += f"""i1 0 abc1 {amperes}
i2 0 abc2 {amperes}
x1 a am abc1 g1 vp vm ca3080
x2 b bm abc2 g2 vp vm ca3080
* the trimmers, as they are when nothing leans
r143 am t1 1meg
r149 bm t2 1meg
vt1 t1 0 0
vt2 t2 0 0
"""
    else: net += "".join(f"""b{i}a 0 {g} i={amperes}*(tanh((v({a})-v({m}))/{2 * VT})-v({g})/7500)
""" for i, a, m, g in ((1, "a", "am", "g1"), (2, "b", "bm", "g2")))
    if fet: net += "j39 vp g1 bp jf\nj40 vp g2 lp jf\n"
    else: net += "e39 bp 0 g1 0 1\ne40 lp 0 g2 0 1\n"
    if slow: net += a301("a12", "p3", "n2", "hp", 5) + a741("a14", "bp", "bpo", "bpo") + a741("a16", "lp", "lpo", "lpo")
    else: net += "ea12 hp 0 p3 n2 1e6\nea14 bpo 0 bp 0 1\nea16 lpo 0 lp 0 1\n"
    return net + "\n" + start

def ac(outs=(HP, BP, LP), points="ac dec 60 20 20k", **knobs):
    y = spice.run(vcf(**knobs), points, " ".join(f"vm({o})" for o in outs))
    return y[:, 0], y[:, 1:]

def tone(volts, hz, out=LP, turns=6, settle=.03, count=8, **knobs):
    """Volts of the first harmonics of a sine that has gone on for `settle` seconds, and their mean."""
    settle = np.ceil(settle * hz) / hz
    end = settle + turns / hz
    # a start at the crest's middle, and small steps: 400 a turn or 2 us
    step = min(1 / hz / 400, 2e-6)
    y = over(vcf(source=f"sin(0 {volts} {hz})", **knobs), end, f"tran {step} {end} 0 {step}\nlinearize v({out})", f"v({out})")
    t = settle + np.arange(turns * 1024) / hz / 1024
    v = np.interp(t, y[:, 0], y[:, 1])
    return np.array([spice.part(v, hz * n, 1024 * hz) for n in range(1, count + 1)])

def peak(**knobs):
    """Where the band-pass is loudest for a small sound, in hertz, and its gain."""
    f, y = ac(outs=(BP,), points="ac dec 100 20 40k", **knobs)
    at = f[y[:, 0].argmax()]
    f, y = ac(outs=(BP,), points=f"ac lin 801 {at * .97} {at * 1.03}", **knobs)
    return f[y[:, 0].argmax()], y.max()

AMPERES, RES = (4.8e-6, 20e-6, 48e-6, 240e-6, 700e-6), (0, .5, .8, .95, 1)
def curves():
    print("into each CA3080, RES, the band-pass's peak in Hz and dB, and there without FETs")
    jobs = [(i, r) for i in AMPERES for r in RES]
    both = lambda i, r: peak(amperes=i, resonance=r) + peak(amperes=i, resonance=r, fet=False)
    for (i, r), (hz, g, hz2, g2) in zip(jobs, spice.together(both, jobs)): print(f"({i:.1e}, {r}, {hz:.1f}, {spice.db(g):.2f}), // without FETs {hz2:.1f} {spice.db(g2):.2f}", flush=True)

# volts, hertz, current, RES
LOUD = [(5, 200, 48e-6, 0), (5, 200, 48e-6, 1), (5, 1000, 48e-6, 0), (5, 1000, 48e-6, .8), (5, 1000, 48e-6, 1), (.5, 1000, 48e-6, 1), (10, 200, 48e-6, .8), (10, 1000, 48e-6, 1), (5, 5000, 240e-6, 1),
    (3, 438, 20e-6, .9), (3, 438, 20e-6, 1)]
def loud(**knobs):
    print("volts and Hz of a sine, into each CA3080, RES; low-pass and band-pass: dBV, and harmonics 2 to 5 below it")
    def one(v, hz, i, r):
        # what is large in the circuit settles in 33 k by .33 uF, and what rings in Q / (pi f), 0.07 s with RES 10 at 440 Hz
        return [tone(v, hz, out=o, amperes=i, resonance=r, settle=.4 if r >= .9 else .05, count=5, **knobs) for o in (LP, BP)]
    row = lambda h: "[" + ", ".join(f"{x:.1f}" for x in [spice.db(h[0]), *spice.db(h[1:] / h[0])]) + "]"
    for j, hs in zip(LOUD, spice.together(one, LOUD)): print(f"({j[0]:.1f}, {j[1]:.1f}, {j[2]:.1e}, {j[3]:.2f}, {row(hs[0])}, {row(hs[1])}),", flush=True)


def bends():
    """What `bend` does to the second harmonic, in dB."""
    jobs = [(v, hz, i, r, b) for v, hz, i, r in (LOUD[0], LOUD[3], LOUD[7]) for b in (0, .01, .02)]
    def one(v, hz, i, r, b): return [spice.db(h[1] / h[0]) for h in (tone(v, hz, out=o, amperes=i, resonance=r, settle=.05, count=2, bend=b) for o in (LP, BP))]
    for j, (low, band) in zip(jobs, spice.together(one, jobs)): print(f"{j[0]} V, {j[1]} Hz, RES {j[3]}, {j[4]}: low-pass {low:.1f}, band-pass {band:.1f}", flush=True)

def envelope_net(attack, decay, sustain, gate):
    """The first envelope with the jumpers for a gate alone (W to A, B to E, C to D). Ohms of the two time knobs, and the sustain knob 0..1."""
    return "* envelope\n" + HEAD + MODELS.format(vto=-2, beta=.5e-3, bend=0) + f"""
vp vp 0 15
vm vm 0 -15
vg gate 0 pulse({gate})
* the gate: Q27, Q28
r101 gate b27 94k
q27 b b27 0 qn
r103 vp b 33k
r104 b b28 33k
q28 d b28 0 qn
r105 vp d 10k
* what remembers that it attacks: Q19, Q20
r91 d c1 33k
c11 c1 b19 1n
q19 c19 b19 0 qn
r93 c19 n 4.7k
r92 n vp 1k
q20 c20 b20 0 qn
r94 vp c20 10k
r96 c20 b19 10k
r95 c19 b20 33k
r100 b20 e5 47k
d5 b e5 ds
d6 m b20 ds
* up: Q21
q21 c21 n vp qp
r97 c21 t2 470
r_a t2 t3 {max(attack, 1)}
c12 t3 0 4.7u ic=.1
* down: Q22, Q25, to what the sustain knob holds
r99 c20 b22 47k
q22 b25 b22 0 qn
r98 vp b25 47k
q25 t6 b25 k qn
r_d t3 t6 {max(decay, 1)}
r110 vp k 33k
q26 0 b26 k qp
r112 b26 0 22k
r111 b26 w 7.5k
r_su vp w {max(50e3 * (1 - sustain), 1)}
r_sd w 0 {max(50e3 * sustain, 1)}
d7 k d ds
* the follower
r106 vp c23 1meg
q23 c23 t3 e qn
q24 e c23 vp qp
r107 e out 300
r108 out m 9.1k
r109 m vm 15k
"""
def envelope():
    """What the knobs do, on 20 k to 100 k, where a run is short: the times go with ohms by 4.7 uF."""
    print("attack ohms, decay ohms, sustain | rests, peak, ms to it, attack's time constant and where to; sustain's volts; decay's and release's time constants in ms, and where the release goes")
    def one(a, d, s):
        tau = max(d, 470) * 4.7e-6
        on = 5e-3; rise = 3 * (a + 470) * 4.7e-6 + 3 * tau + 8 * tau; end = on + rise + 6 * tau
        y = over(envelope_net(a, d, s, f"0 10 {on} 1u 1u {rise} 100"), end, f"tran {end / 4000} {end} 0 {end / 4000}", "v(out) v(t3)")
        t, v, c = y[:, 0], y[:, 1], y[:, 2]
        def law(x0, x1):
            """An exponential through three evenly spaced points."""
            at = np.interp([x0, (x0 + x1) / 2, x1], t, v); q = (at[2] - at[1]) / (at[1] - at[0])
            return (x1 - x0) / 2 / -np.log(q), at[0] + (at[1] - at[0]) / (1 - q)
        top = t[v[t < on + rise].argmax()]; off = on + rise
        up, down, out = law(on + .1 * (top - on), on + .9 * (top - on)), law(top + .05 * tau, top + 1.5 * tau), law(off + .05 * tau, off + 1.5 * tau)
        return f"{a:6g} {d:6g} {s:4} | {v[10]:.3f} {v.max():6.3f} {(top - on) * 1e3:7.2f} {up[0] * 1e3:7.2f} ({(a + 470) * 4.7e-3:.2f}) to {up[1]:.2f}; {np.interp(off, t, v):.3f}; {down[0] * 1e3:.1f} ({d * 4.7e-3:.1f}) {out[0] * 1e3:.1f} to {out[1]:.3f}, ends at {v[-1]:.3f}"
    for l in spice.together(one, [(20e3, 100e3, .5), (20e3, 100e3, 0), (20e3, 100e3, 1), (20e3, 100e3, .8), (20e3, 100e3, .25), (100e3, 20e3, .5), (0, 0, .5)]): print(l, flush=True)

def control():
    """The filter's current for the volts at the control's sum, in octaves above 0 V, and what the pair can give at most."""
    net = "* control\n" + HEAD + MODELS.format(vto=-2, beta=.5e-3, bend=0) + OTA + """
vp vp 0 15
vm vm 0 -15
vc cv 0 0
eamp o 0 0 cv 1
rt o x 5.35k
r171 x b 47k
r172 b 0 1k
q41 0 b e qn
r173 e vm 150k
q42 c e 0 qp
r146 c a1 15k
r152 c a2 15k
x1 0 0 a1 o1 vp vm ca3080
x2 0 0 a2 o2 vp vm ca3080
vo1 o1 0 0
vo2 o2 0 0
vs1 a1x 0 0
"""
    y = spice.run(net, "dc vc -8 7 .5", "v(c) v(a1) i(vm)")
    amps = (y[:, 1] - y[:, 2]) / 15e3
    for v, i in zip(y[:, 0], amps): print(f"{v:5.1f} V {i:.4e} A, {np.log2(i / np.interp(0, y[:, 0], amps)):7.3f} octaves")

def amplifier():
    """The amplifier: gain by the envelope's volts, and the harmonics of loud tones."""
    def net(env, source): return "* amplifier\n" + HEAD + MODELS.format(vto=-2, beta=.5e-3, bend=0) + OTA + f"""
vp vp 0 15
vm vm 0 -15
vin in 0 dc 0 {source}
c23 in i1 .15u
r174 i1 a 100k
r175 a 0 220
r177 bm 0 220
r176 bm 0 1meg
ve env 0 {env}
r178 env e 47k
q43 abc 0 e qp
x20 bm a abc s vp vm ca3080
r181 s o 100k
r182 o o1 2.2k
c24 o1 out 6.8u
r183 out 0 47k
""" + a741("a21", "0", "s", "o")
    print("envelope's volts: gain at 1 kHz")
    for e in (-.2, .3, .5, .7, 1, 2, 5, 8, 11): print(f"{e:5} {spice.run(net(e, 'AC 1'), 'ac lin 1 1000 1000', 'vm(out)')[0][1]:.5f}")
    print("volts in at 11 V: dBV, harmonics 2 to 5")
    for v in (1, 3, 6, 10, 13):
        y = over(net(11, f"sin(0 {v} 1000)"), .06, "tran 2u 60m 40m 2u\nlinearize v(out)", "v(out)"); t = .04 + np.arange(16 * 1024) / 1024e3
        x = np.interp(t, y[:, 0], y[:, 1]); h = [spice.part(x, 1000 * n, 1024e3) for n in range(1, 6)]
        print(f"{v:3} {spice.db(h[0]):6.2f}", *(f"{spice.db(k / h[0]):6.1f}" for k in h[1:]))

def lfo():
    """The LFO at the ends and the middle of its knob: hertz, the triangle's volts and the output's harmonics."""
    for knob, long in ((1, .5), (.5, 1), (.1, 5)):
        net = "* lfo\n" + HEAD + MODELS.format(vto=-2, beta=.5e-3, bend=0) + OTA + f"""
vp vp 0 15
vm vm 0 -15
c26 n o .15u ic=1
r192 p 0 390k
r199 o sp 10k
r200 sp sq 33k
r_a sq w {1e6 * (1 - knob) + 1}
r_b w g5 {1e6 * knob + 1}
r504 g5 0 4.7k
r201 w n 390k
r193 o m 47k
r194 m 0 1k
r195 pp 0 1k
r196 vp abc 150k
x23 pp m abc out vp vm ca3080
r197 out 0 22k
""" + a741("a22", "p", "n", "o") + a741("a25", "sp", "0", "sq")
        y = over(net, long, f"tran {long / 5000} {long} 0 {long / 5000} uic", "v(out) v(o) v(sq)")
        t = np.linspace(long * .2, long, 40001); v, o = np.interp(t, y[:, 0], y[:, 1]), np.interp(t, y[:, 0], y[:, 2])
        up = np.nonzero((o[1:] > 0) & (o[:-1] <= 0))[0]; hz = (len(up) - 1) / (t[up[-1]] - t[up[0]])
        a, b = up[0], up[-1]; x = v[a:b]; h = [2 * abs(np.mean(x * np.exp(-2j * pi * n * hz * (t[a:b] - t[a])))) for n in range(1, 8)]
        print(f"knob {knob}: {hz:.3f} Hz, triangle {o.min():.2f} to {o.max():.2f} V, out {v.min():.3f} to {v.max():.3f} V, square {y[:, 3].min():.2f} to {y[:, 3].max():.2f}; harmonics", *(f"{spice.db(k / h[0]):.1f}" for k in h[1:]))

def vco(amperes=10e-6, width=5.79, sync="0", knob=None, modulation=0):
    """An oscillator from its current on. `width`: volts at A5's output. `sync`: at SYNC IN. With `knob`, 0 to the left .. 1, A5 is there too, with `modulation` volts at
    its 47 k and its trimmer set for a square in the middle."""
    a5 = f"va5 w 0 {width}" if knob is None else f"""vpw pw 0 {-15 * knob}
r40 pw m5 180k
vmod mo 0 {modulation}
r34 mo m5 47k
vinit init 0 -6.32
r42 init m5 390k
r41 m5 w 100k""" + a741("a5", "0", "m5", "w")
    return "* oscillator\n" + HEAD + MODELS.format(vto=-2, beta=.5e-3, bend=0) + f"""
vp vp 0 15
vm vm 0 -15
vs vs 0 18.5
i1 g 0 {amperes}
c3 g vp 1000p ic=-3
j2 vs g x1 jf
r20 x1 x 1.5k
j3 x vm y jf
r21 y vm 1.5k
q4 0 x s qp
r22 vs s 2.7k
r23 s j 18.2k
r28 j vm 16.2k
r29 j c6 28.7k
d1 b5 j ds
r24 vp b5 59k
q5 b6 b5 0 qn
r25 vp b6 10k
q6 c6 b6 0 qn
r27 c6 b7 1k
r26 vp b7 470
q7 g b7 vp qp
r35 vp m9 1k
r36 m9 c6 1k
q9 so m9 vp qp
r37 so 0 10k
r39 b8 0 2.2k
r38 b8 si 10k
q8 c6 b8 0 qn
vsi si 0 {sync}
r30 s n 91k
r31 vm n 82k
r32 n saw 75k
{a5}
r43 w wp 33k
c5 wp po 300p
r44 po pd 1k
d2 pd pulse ds
r45 pulse 0 2.2k
""" + a301("a4", "0", "n", "saw", 10) + a301("a6", "wp", "saw", "po", 5)

def oscillator():
    """Hertz for amperes, where the two waves begin and end, and their harmonics against an ideal saw and pulse with the same ends."""
    print("amperes: Hz, and what it lacks of being in proportion, cents; saw from .. to V; pulse V and share of a turn; dB against the ideal waves at harmonics 1, 2, 4, 8 .. below 20 kHz")
    def one(i):
        about = i / 12.1e-9; turns = 8; end = turns / about; step = 1 / about / 20000
        y = over(vco(i), end, f"tran {step} {end} 0 {max(step, 5e-9)} uic", "v(saw) v(pulse)")
        t, a, b = y.T
        fall = np.nonzero((a[1:] < 5) & (a[:-1] >= 5))[0]
        at = [np.interp(-5, -a[k:k + 2], t[k:k + 2]) for k in fall]
        first, last = at[-5], at[-1]; hz = 4 / (last - first)
        grid = first + np.arange(4 << 16) / (4 << 16) * (last - first); saw, pulse = np.interp(grid, t, a), np.interp(grid, t, b)
        h = lambda x, n: 2 * abs(np.mean(x * np.exp(-2j * pi * 4 * n * np.arange(len(x)) / len(x))))
        low, high = saw.min(), saw.max(); top = pulse.max(); share = np.mean(pulse > top / 2)
        ns = [n for n in (1, 2, 4, 8, 16, 32, 64) if n * hz < 2e4]
        return hz, low, high, top, share, [spice.db(h(saw, n) / ((high - low) / pi / n)) for n in ns], [spice.db(h(pulse, n) / (2 * top / pi / n * max(1e-9, abs(np.sin(pi * n * share))))) if abs(np.sin(pi * n * share)) > .05 else None for n in ns]
    jobs = [.32e-6, 3.2e-6, 12.8e-6, 60e-6]
    rows = spice.together(one, [(i,) for i in jobs])
    for i, (hz, low, high, top, share, saw, pulse) in zip(jobs, rows):
        say = lambda x: " ".join("-" if v is None else f"{v:.2f}" for v in x)
        print(f"{i:.2e}: {hz:8.2f} {1200 * np.log2(hz / i / (rows[0][0] / jobs[0])):6.2f}; {low:.3f} .. {high:.3f}; {top:.2f} {share:.4f}; saw {say(saw)}; pulse {say(pulse)}", flush=True)
    print("synced: a pulse of 1 us at SYNC IN every 0.9 ms, own turn 1.21 ms: hertz", end=" ")
    y = over(vco(10e-6, sync="pulse(0 14 2m .1u .1u 1u .9m)"), 12e-3, "tran .1u 12m 0 .1u uic", "v(saw)"); a = y[:, 1]
    fall = y[1:, 0][(a[1:] < 5) & (a[:-1] >= 5)]; print(f"{1 / np.mean(np.diff(fall[-6:])):.1f}, reset from {a[y[:, 0] > 5e-3].max():.2f} V to {a[y[:, 0] > 5e-3].min():.2f}")

def pulse():
    """The share of a turn that the pulse is high, for the PULSE WIDTH knob and for volts from the modulation: A5 turns both over, and A6 is high while the saw is below."""
    def one(i, knob, volts):
        about = i / 12.1e-9; end = 5 / about; step = 1 / about / 5000
        t, a, b = over(vco(i, knob=knob, modulation=volts), end, f"tran {step} {end} 0 {max(step, 5e-9)} uic", "v(saw) v(pulse)").T
        fall = np.nonzero((a[1:] < 5) & (a[:-1] >= 5))[0]
        grid = np.linspace(t[fall[-3]], t[fall[-1]], 200001)[1:]; y = np.interp(grid, t, b)
        return 1 / (t[fall[-1]] - t[fall[-2]]), np.mean(y > 4)
    jobs = [(3.2e-6, k, v) for k, v in ((0, 0), (.25, 0), (.5, 0), (.75, 0), (1, 0), (.5, 1), (.5, -1))] + [(60e-6, .5, 0), (60e-6, .75, 0)]
    for j, (hz, share) in zip(jobs, spice.together(one, jobs)): print(f"knob {j[1]}, {j[2]:+} V: {hz:.0f} Hz, high for {share:.4f}", flush=True)

def depth():
    """What a volt at the modulation switch does with the knob right at either end: octaves at A2, whose 100 k inputs are an octave a volt, and volts at A5."""
    for end, left, right in (("pitch", END, 25e3), ("width", 25e3, END)):
        net = f"""* modulation
{HEAD}vs s 0 1
r501 s w 22k
* the track with its middle earthed: the wiper is at one end, or as far as its last ohms let it
ra w {"a" if end == "pitch" else "b"} {END}
rl a 0 25k
rr b 0 25k
r18 a 0 1meg
r34 b 0 47k
"""
        y = spice.run(net, "op", "i(vs) v(a) v(b)")[0]
        print(f"{end}: {y[-2] * 100 / 1000:.4f} octaves, {-y[-1] * 100 / 47:.3f} V at A5")

def lows():
    """What the capacitors between the stages leave of low notes, in dB: into the filter, and into the amplifier and out of it."""
    for hz in (16.35, 32.7, 65.4, 261.6):
        f = spice.run(vcf(amperes=900e-6), f"ac lin 1 {hz} {hz}", "vm(lpo)")[0][1]
        net = f"* out\n{HEAD}vin in 0 AC 1\nc23 in i1 .15u\nr174 i1 a 100k\nr175 a 0 220\n"
        a = spice.run(net, f"ac lin 1 {hz} {hz}", "vm(a)")[0][1] * 100220 / 220
        print(f"{hz} Hz: {spice.db(f * 2.2):.2f} and {spice.db(a):.2f}")

if __name__ == "__main__":
    for name in sys.argv[1:] or ["curves", "loud", "envelope", "control", "amplifier", "lfo", "oscillator", "pulse", "depth", "lows", "bends"]: globals()[name]()
