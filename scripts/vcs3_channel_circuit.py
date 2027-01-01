# /// script
# dependencies = ["numpy"]
# ///
"""The VCS3's output channel (EMS's drawing "Output channel amplifiers", board A) in ngspice, to hold `plugins/gride71/src/channel.rs` against.

ngspice shares no code with ours, only the parts' values and what is assumed about them (notes/gride71.md). The 741 and its two germanium transistors are an ideal amplifier that
stops 1.3 V short of either supply; its bias, which the drawing has at the minus supply, stands where the output rests at the 1.8 V of EMS's service manual. The trimmer PR4 is
set as that manual says: least sound with LEVEL at 0. C16 and C19 are the 22 uF of its board, where the sheet has 16. Needs `ngspice` on the path.

  uv run scripts/vcs3_channel_circuit.py          all the tables
  uv run scripts/vcs3_channel_circuit.py NAME...  only these: rest, level, loud, pitch
"""
import os, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
import numpy as np
from spice import cut_short

# the FET's pinch-off, and its conductance when it is fully open
PINCH, OPEN = 3.5, 1.0e-3
WIDE = OPEN / (2 * PINCH)

def run(sine, hz=1000, level=.5, cv=0, trim=None, tone=.5, pinch=PINCH, wide=WIDE):
    """A sine of `sine` volts at the column; LEVEL as the share that its wiper gives of 12 V; `cv` volts at the column CHANNEL 1 LEVEL. Returns the output and its mean."""
    trim = SET if trim is None else trim
    net = f"""* channel
.options reltol=1e-5 abstol=1e-12 vntol=1e-7 method=trap
.model n NPN(is=1e-14 bf=300 br=2)
.model q PNP(is=1e-14 bf=200 br=2)
.model j NJF(vto={-pinch} beta={wide} lambda=0 is=1e-14)
.model d D(is=2.5e-9 n=1.75)
vp p 0 12
vm m 0 -9
vs in 0 sin(0 {sine} {hz})
rin in b12 1
r33 b12 0 10k
q12 c12 b12 e12 n
r34 p c12 470
r35 e12 m 2.7k
c16 e12 x 22u
r37 x a 2.7k
r36 x d2 2.7k
c18 a 0 47n
r38 a t 2.7k
c17 d2 t 47n
rva a 0 {1e4 * (1 - tone) + 30}
rvd d2 0 {1e4 * tone + 30}
r39 t s 220k
vl w 0 {12 * level}
r303 w s 56k
vc cv 0 {cv}
r302 cv s 12.7k
q13 g13 k s q
d8 0 k d
r41 k m 10k
r40 g13 m 47k
pra 0 g {2.5e6 * trim}
prb g g13 {2.5e6 * (1 - trim)}
.model dummy R
j14 dr g 0 j
r42 t dr 470k
c19 dr e 22u ic=0
r46 t b15 15k
r45 b15 0 3k
q15 i b15 e q
r48 e out 100k
r47 i m 150k
c20 i m 1n
c81 i out 10p
* the amplifier: its other input stands at REF
eop oo 0 value={{ max(-7.7, min(10.7, 1e4*(v(ref)-v(i)))) }}
rop oo out 47
vref ref 0 {REF}
.tran {1 / hz / 400} {(.6 + 4 / hz)} {.6} {1 / hz / 400} uic
.control
run
wrdata OUT v(out) v(t) v(g)
.endc
.end""".replace("pra ", "rpra ").replace("prb ", "rprb ").replace(" uic", "").replace(" ic=0", "").replace(".model dummy R\n", "")
    with tempfile.TemporaryDirectory() as f:
        Path = os.path.join(f, "y")
        said = subprocess.run(["ngspice", "-b"], input=net.replace("OUT", Path), capture_output=True, text=True, timeout=300)
        y = np.loadtxt(Path + ".data") if os.path.exists(Path + ".data") else np.loadtxt(Path)
    if why := cut_short(said.stdout + said.stderr, y[-1, 0], .6 + 4 / hz): sys.exit(f"ngspice stopped before its end: {why}")
    at = np.linspace(y[-1, 0] - 2 / hz, y[-1, 0], 512, endpoint=False)
    return [np.interp(at, y[:, 0], y[:, i]) for i in (1, 3, 5)]

def parts(y):
    a = 2 * np.abs(np.fft.rfft(y)) / len(y); return a[2], a[4], a[6]
REF = -9 + 1.7
SET = None

def rest(p):
    global SET
    print("the trimmer's share, for the least sound at LEVEL 0 with 1 V at 261 Hz: harmonics at the output in volts")
    SET = 0
    t = np.arange(.404, .414, .0007)
    got = list(p.map(lambda t: (lambda y: (*parts(y[0]), y[2].mean()))(run(1, 261, 0, trim=t)), t))
    for a, b in zip(t, got): print(f"{a:.4f}", " ".join(f"{x:.4f}" for x in b[:3]), f" gate {b[3]:.4f}")
    SET = float(t[int(np.argmin([g[0] for g in got]))]); print("set to", SET, flush=True)

def level(p):
    print("LEVEL's share of 12 V, volts at CHANNEL LEVEL; out over in at 1 kHz with 0.1 V; the gate's volts; the output's mean")
    jobs = [(l, c) for l in (0, .02, .05, .1, .25, .5, .75, 1) for c in (0,)] + [(l, c) for l in (0, .1) for c in (-1, .25, .5, 1, 1.5)]
    for (l, c), y in zip(jobs, p.map(lambda j: run(.1, 1000, *j), jobs)): print(f"{l:5} {c:5} {parts(y[0])[0] / .1:8.4f} {y[2].mean():6.2f} {y[0].mean():6.2f}")

def loud(p):
    print("volts in, LEVEL: harmonics out, lowest and highest")
    jobs = [(v, l) for l in (0, .05, .25, .5) for v in (.3, 1, 2, 4, 8)]
    for (v, l), y in zip(jobs, p.map(lambda j: run(j[0], 1000, j[1]), jobs)): print(f"{v:4} {l:5} " + " ".join(f"{x:7.4f}" for x in parts(y[0])) + f"  {y[0].min():6.2f} {y[0].max():6.2f}")

def pitch(p):
    print("hertz, output filter; out over in with 0.1 V at LEVEL's share 0.25")
    jobs = [(f, t) for t in (0, .5, 1) for f in (20, 100, 1000, 8000)]
    for (f, t), y in zip(jobs, p.map(lambda j: run(.1, j[0], .25, tone=j[1]), jobs)): print(f"{f:5} {t:4} {parts(y[0])[0] / .1:8.4f}")

if __name__ == "__main__":
    with ThreadPoolExecutor(3) as p:
        rest(p)
        for n in sys.argv[1:] or ["level", "loud", "pitch"]:
            if n != "rest": {"level": level, "loud": loud, "pitch": pitch}[n](p)
