# /// script
# dependencies = ["numpy"]
# ///
"""The Electro-Harmonix Small Stone's circuit, issue J, in ngspice, and the one in `crates/synth-dsp/src/fx/stone_circuit.rs` against it. notes/phase-eh74.md has the sources.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/stone_circuit.py NAME...   sheet, turns, rest, curves, loud, limits; `tested` for the rows in stone_tests.rs; `wiring` for whether the solver's circuit has the same parts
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

LIMIT = ".options temp=26.826 tnom=26.826 cputime=120\n"
# A CA3094 from its transistors, by its data sheet's drawing: a CA3080 with two transistors after it. Its tail takes 1.14 times what goes into the bias pin, which gives the
# sheet's 2200 uS at 100 uA. `first`: where the collector of the first of the two goes, by 2 k to the supply as the sheet has it, or to the second's, as a repairer found in the pedal's own chip.
def chip(first="sheet", vaf=100):
    return f"""
.model n3094 npn(IS=2e-16 BF=250 VAF={vaf} CJE=.5p CJC=.6p TF=.35n)
.model p3094 pnp(IS=2e-16 BF=60 VAF=60 CJE=.5p CJC=1p TF=4n)
.model n12 npn(IS=2e-16 BF=140 VAF={vaf} CJE=.5p CJC=.6p TF=.35n)
.model n13 npn(IS=4e-15 BF=200 VAF={vaf} CJE=10p CJC=5p TF=.5n RC=2)
.model dn d(IS=2e-16 N=1)
.subckt ca3094 ext minus plus vn bias em vp col
D1 bias vn dn
Q3 tail bias vn n3094 1.14
Q1 a minus tail n3094
Q2 b plus tail n3094
Q4 a a4 vp p3094
Q5 a4 a4 vp p3094
Q6 m a a4 p3094
Q7 b b7 vp p3094
Q8 b7 b7 vp p3094
Q9 ext b b7 p3094
Q10 ext m c n3094
Q11 c c vn n3094
Q12x m c vn n3094
Q12 {"c12" if first == "sheet" else "col"} ext b13 n12
R1 vp c12 2k
R2 b13 em 47k
Q13 col b13 em n13
.ends
"""
def sweeper(color=1, rate=0., first="own", supply=9, more="", gain=200):
    """What sweeps the stages: one chip that charges 33 uF, with its output's own current telling two transistors when to turn round. `rate`: ohms of the pot."""
    return f"""* the sweep
{LIMIT}{chip(first)}
.model qp pnp(IS=6e-15 BF={gain} BR=4 VAF=45 CJE=8p CJC=5p TF=.5n)
Vs vs 0 {supply}
Rs vs vp 47
R15 vp e 4.7k
R17 e f 15k
R18 f p 1k
R20 p t 1.8k
C10 t 0 100n
Q3 f n e qp
Q4 n p e qp
R19 n 0 27k
{"Rc f t 1m" if color else "R16 e f 22k"}
X5 cap n p 0 b5 em vp p ca3094
C12 cap 0 33u IC=2
R22 vp r 27k
R23 r 0 7.5k
Rr r b5 {max(rate, 1)}
Vi em em2 0
R24 em2 bus 100
.model d4 d(IS=2e-16 N=1)
D1 bus 0 d4
D2 bus 0 d4
D3 bus 0 d4
D4 bus 0 d4
{more}"""
def turning(color, rate, first="own", **k):
    """Turns a second, least and most current for the four stages in uA, and the part of a turn that it rises."""
    slow = (rate + 5870) / 1.3 * 33e-6 * .25 * 2
    stop = 5 * slow
    d = run(sweeper(color, rate, first, **k), f"tran {slow/2000} {stop} 0 {slow/2000} uic", "i(vi) v(cap) v(p) v(e) v(n)")
    t, i = d[:, 0], d[:, 1] * 1e6
    half = t > .25 * stop
    low, high = i[half].min(), i[half].max(); mid = (low * high) ** .5
    # a turn is from one time that it passes the middle going up to the next, having been well below it
    up, below = [], False
    for when, x in zip(t[half], i[half]):
        if x < (low * mid) ** .5: below = True
        if below and x > mid: up.append(when); below = False
    return d, low, high, 1 / np.mean(np.diff(up)) if len(up) > 1 else 0
def turns():
    for first in ("own", "sheet"):
        for color in (0, 1):
            for rate in (0, 1e6):
                d, low, high, hz = turning(color, rate, first)
                h = d[d[:, 0] > .3 * d[-1, 0]]
                j = np.argmax(h[:, 1])
                print(f"{first:<6}color {color} pot {rate/1e3:5.0f}k: {hz:.4f} Hz, {low:.1f} to {high:.1f} uA, cap {h[:,2].min():.3f}-{h[:,2].max():.3f} V, rises {np.mean(np.gradient(h[:,1]) > 0):.0%} of a turn; at the top P {h[j,3]:.2f} E {h[j,4]:.2f} N {h[j,5]:.2f}", flush=True)

# The chip as the solver has it: a pair, what its bases take, stops for its output, and one transistor for the two of the follower.
SIMPLE = """
.model q94 npn(IS=4e-15 BF=4000)
.subckt ca3094 ext minus plus vn bias em vp col
D1 bias z dn
Vz z vn 0
.model dn d(IS=2e-16 N=1)
B1 0 ext I=1.14*i(Vz)*tanh(v(plus,minus)/.0517)
B2 plus 0 I=.57*i(Vz)*(1+tanh(v(plus,minus)/.0517))/250
B3 minus 0 I=.57*i(Vz)*(1-tanh(v(plus,minus)/.0517))/250
B4 ext 0 I=1e-3*max(v(ext)-6.9,0)
B5 0 ext I=1e-3*max(.2-v(ext),0)
Q1 col ext em q94
.ends
"""
def sound(source="AC 1", amps=300e-6, color=0, ota=None, C8="6.8n", supply=9, load="Rl o 0 1Meg", gain=400):
    """The sound path, with `amps` for the four chips together."""
    stages = "".join(f"""
Cs{i} {a} x{i} 6.8n
Rs{i}a {a} m{i} {"30k" if i == 1 else "27k"}
Rs{i}b m{i} bias 1k
Rs{i}c m{i} s{i} 27k
Rs{i}d s{i} 0 10k
X{i} x{i} m{i} bias 0 p{i} s{i} vp vp ca3094
I{i} 0 p{i} {amps / 4}""" for i, a in ((1, "s0"), (2, "s1"), (3, "s2"), (4, "s3")))
    return f"""* the sound path
{LIMIT}.model qn npn(IS=1e-14 BF={gain} BR=4 VAF=100)
.model qp pnp(IS=6e-15 BF=200 BR=4 VAF=45)
{ota or chip()}
Vs vs 0 {supply}
Rs vs vp 47
R48 vp bias 15k
R49 bias 0 10k
C13 bias 0 33u
Vi in 0 DC 0 {source}
R1 in a 100k
C1 a b 6.8n
R2 b bias 470k
R3 vp c 10k
Q1 c b e qn
Q2 d c vp qp
R5 d e 4.7k
R4 e 0 4.7k
C2 d s0 10u
{stages}
R27 a f 270k
{"Rc a f 1m" if color else "Rc f 0 1m"}
C8 f g {C8}
R28 g h 27k
R29 h 0 4.7k
R30 h s4 3.3k
R25 s4 mix 27k
R24 d mix 30k
C7 mix o 100n
R26 o 0 470k
{load}
"""
def rest():
    for name, ota in (("transistors", None), ("simple", SIMPLE)):
        for amps in (40e-6, 300e-6, 862e-6):
            d = run(sound(amps=amps, ota=ota), "op", "v(vp) v(bias) v(d) v(x1) v(s1) v(s2) v(s3) v(s4)")[0]
            print(f"{name:<12}{amps*1e6:4.0f} uA: supply, bias, input stage, pin 1, the four outputs", " ".join(f"{x:.3f}" for x in d[1:]))
def curve(**k):
    d = run(sound(**k), "ac dec 200 20 20k", "vdb(o)"); return d[:, 0], d[:, 1]
def curves():
    for color, amps in ((0, 63.5e-6), (0, 200e-6), (0, 570e-6), (1, 40.5e-6), (1, 200e-6), (1, 862e-6)):
        got = []
        for ota in (None, SIMPLE):
            f, y = curve(color=color, amps=amps, ota=ota); got.append(y)
            low = [k for k in range(1, len(y) - 1) if y[k] < y[k-1] and y[k] <= y[k+1]]; high = [k for k in range(1, len(y) - 1) if y[k] > y[k-1] and y[k] >= y[k+1]]
            print(f"color {color} {amps*1e6:5.1f} uA {'simple' if ota else 'chip':<7} notches " + ", ".join(f"{f[k]:.0f} Hz {y[k]:.1f} dB" for k in low) + "; peaks " + ", ".join(f"{f[k]:.0f} Hz {y[k]:.1f}" for k in high))
        both = np.minimum(*got) > -25
        print(f"    apart at most {abs(got[0]-got[1])[both].max():.2f} dB, above -25 dB")
def loudly(job, color, amps, volts, hz, ota):
    stop, step = .3, 1 / (hz * 400)
    d = run(sound(f"SIN(0 {volts} {hz})", amps=amps, color=color, ota=ota), f"tran {step} {stop} {stop-.1} {step}", "v(o)")
    t = np.linspace(stop - .1, stop, 2 ** 15, endpoint=False); y = np.interp(t, d[:, 0], d[:, 1])
    return [spice.part(y, n * hz, 2 ** 15 / .1) for n in range(1, 6)]
LOUD = [(c, a, v, hz) for c, a in ((0, 63.5e-6), (0, 300e-6), (1, 300e-6)) for v in (.1, .5, 1.5) for hz in (200, 1000)]
def loud():
    got = together(loudly, [(0, *j, ota) for j in LOUD for ota in (None, SIMPLE)])
    for j, a, b in zip(LOUD, got[::2], got[1::2]):
        print(f"color {j[0]} {j[1]*1e6:5.1f} uA {j[2]:3.1f} V {j[3]:4} Hz  chip " + " ".join(f"{x:6.1f}" for x in db(np.array(a))) + "   simple " + " ".join(f"{x:6.1f}" for x in db(np.array(b))))

UNIT = None
if __name__ == "__main__":
    for name in sys.argv[1:]: globals()[name]()
