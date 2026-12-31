# /// script
# dependencies = ["numpy"]
# ///
"""The Synthi 100's ring modulator (EMS's drawing 32/00/2) in ngspice, to hold `plugins/deske71/src/circuits/ring.rs` against.

ngspice shares no code with ours, only the parts' values and what is assumed about them (notes/deske71.md): the transistors' current gains, either way round, and where the
four trimmers stand. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/synthi_ring_circuit.py            all the tables
  uv run scripts/synthi_ring_circuit.py NAME...    only these: rest, waves, levels
"""
import pathlib, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from math import pi
import numpy as np

VT, RATE = 0.02585, 96000
CELSIUS = VT / 8.617333e-5 - 273.15

# how far PR10, PR11, PR9 and PR8 stand from their middles, in ohms. The last two take an octave of A and of B away; the first two leave a little of A and of B
LEFT = (5.5, 120e3, -8e3, 2e3)

def net(a, ha, b, hb, gain=200, load=1e4, left=LEFT):
    return f"""* A: {a} V at {ha} Hz, B: {b} V at {hb} Hz
.options temp={CELSIUS:.4f} tnom={CELSIUS:.4f} reltol=1e-6 abstol=1e-14 vntol=1e-8 method=trap maxord=2
.model q0 NPN(is=1e-14 bf=100 br=2)
.model q1 NPN(is=1e-14 bf=200 br=2)
.model qp PNP(is=1e-14 bf={gain} br=2)
.model d0 D(is=2.5e-9 n=1.75)
vp p 0 12
vm m 0 -12
va a 0 dc 0 sin(0 {a} {ha})
vb b 0 dc 0 sin(0 {b} {hb})
r104 p c32 470
q32 c32 a ea q1
r105 ea m 6.8k
r109 p c33 470
q33 c33 b eb q1
r110 eb m 6.8k
c42 ea x42 2.5u
r108 x42 inner 6.8k
c44 eb x44 2.5u
r112 x44 left 6.8k
c41 ea x41 47n
r106 x41 w9 220k
r9a w9 left {50e3 + left[2]}
r9b w9 right {50e3 - left[2]}
c43 eb x43 47n
r111 x43 w8 220k
r8a w8 outer {50e3 + left[3]}
r8b w8 inner {50e3 - left[3]}
r121 p base 2.2k
d8 base 0 d0
r122 base outer 470
r123 base inner 470
r11a outer 0 {1.25e6 + left[1]}
r11b inner 0 {1.25e6 - left[1]}
r115 left 0 2.7k
r116 right 0 2.7k
q41 out2 outer e4 q0
q42 out6 inner e4 q0
q43 out2 inner e8 q0
q44 out6 outer e8 q0
ce4 e4 0 6p
ce8 e8 0 6p
r113 p out2 47k
r114 p out6 33k
q51 e4 left t4 q0
q52 e8 right t7 q0
r117 t4 u 1k
r118 t7 w 1k
r119 u w 220
r10a u tail {500 + left[0]}
r10b w tail {500 - left[0]}
q36 tail b36 e36 q1
r120 e36 m 10k
r62 0 b36 8.2k
r126 b36 y24 1.8k
d24 y24 m d0
r127 p e37 220
q37 o out2 e37 qp
r128 o m 680
c45 o out 16u
rl out 0 {load}
"""

def run(a, ha, b, hb, seconds, over=8, gain=200, left=LEFT, nodes=("out",)):
    """Volts from rest, 96,000 a second."""
    step = 1 / RATE / over
    v = " ".join(f"v({n})" for n in nodes)
    with tempfile.TemporaryDirectory() as d:
        d = pathlib.Path(d)
        (d / "a.cir").write_text(net(a, ha, b, hb, gain, left=left) + f"""
.control
tran {step} {seconds} 0 {step}
linearize {v}
set wr_singlescale
wrdata out.data {v}
quit
.endc
.end
""")
        done = subprocess.run(["ngspice", "-b", "a.cir"], cwd=d, capture_output=True, text=True)
        if not (d / "out.data").exists(): sys.exit(done.stdout[-3000:] + done.stderr[-2000:])
        y = np.loadtxt(d / "out.data")[::over, 1:]
        return y[:, 0] if len(nodes) == 1 else y

def part(y, hz): return 2 * abs(np.mean(y * np.exp(-2j * pi * hz * np.arange(len(y)) / RATE)))
def db(x): return 20 * np.log10(max(x, 1e-12))

def rest(p):
    names = ("ea", "left", "outer", "inner", "e4", "t4", "tail", "e36", "out2", "out6", "e37", "o")
    print("at rest:", " ".join(f"{n} {v:.3f}" for n, v in zip(names, run(0, 1000, 0, 300, .001, nodes=names)[-1])))

def levels(p):
    print("A at 1000 Hz, B at 300 Hz: volts of either; the transistor's gain; peaks; the sum in volts; in dB below it: A, B, the difference, 2A+B, 3A+B, A+2B, A+3B, 2A+2B")
    of = [(a, b, g) for g in (200,) for a, b in [(1, 0), (0, 1), (.05, .05), (.2, .2), (.4, .4), (.75, .75), (1, 1), (1.6, 1.6), (3, 3), (.05, 1), (.05, 2), (.05, 3), (1, .05), (3, .05), (5, 5)]] + [(1, 1, 80), (1, 1, 500)]
    def one(s):
        y = run(s[0], 1000, s[1], 300, .3, gain=s[2])[-RATE // 10:]
        y = y - y.mean(); top = part(y, 1300)
        return f"{y.min():.2f} {y.max():.2f}  {top:.4f}  " + " ".join(f"{db(part(y, hz) / top):.1f}" for hz in (1000, 300, 700, 2300, 3300, 1600, 1900, 2600))
    for s, line in zip(of, p.map(one, of)): print(*s, line)

def waves(p):
    print("A volts, Hz, B volts, Hz, and the volts at every 37th sample from the 7,200th")
    of = [(.2, 1000, .2, 300), (1, 1000, 1, 300), (3, 1000, 3, 300), (8, 1000, 8, 300), (1, 100, 2, 5000), (0, 1000, 2, 300), (2, 1000, 0, 300)]
    for s, y in zip(of, p.map(lambda s: run(*s, .08, over=16)[7200:7200 + 37 * 9:37], of)): print(*s, " ".join(f"{v:.4f}" for v in y))

if __name__ == "__main__":
    with ThreadPoolExecutor(6) as p:
        for name in sys.argv[1:] or ["rest", "waves", "levels"]: globals()[name](p)
