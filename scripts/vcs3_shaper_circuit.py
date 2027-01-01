# /// script
# dependencies = ["numpy"]
# ///
"""The VCS3's envelope shaper (EMS's drawing "Envelope shaper", board B) in ngspice, to hold `plugins/gride71/src/shaper.rs` against.

ngspice shares no code with ours, only the parts' values and what is assumed about them (notes/gride71.md). Needs `ngspice` on the path.

  uv run scripts/vcs3_shaper_circuit.py          all the tables
  uv run scripts/vcs3_shaper_circuit.py NAME...  only these: round, zero, loud, bend, pitch
"""
import os, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
import numpy as np
from spice import cut_short, number

# Q45 shuts at 3.75 V (EMS: 3.5 to 4), Q48 at 2.75 (2.5 to 3); what Q48 conducts wide open; the volts at which Q40's emitter breaks down
# R148 is 12 k on the sheet; EMS picked it from 10 to 18 k so that both times end
R148 = 18e3
SHUT45, SHUT48, OPEN48, BREAKS = 3.75, 2.75, 1.5e-3, 6.7
MODELS = f""".options reltol=1e-4 abstol=1e-12 vntol=1e-6 method=gear
.model n NPN(is=1e-14 bf=200 br=2)
.model z NPN(is=1e-14 bf=200 br=2)
.model q PNP(is=1e-14 bf=200 br=2)
.model c D(is=2.5e-9 n=1.75)
.model k D(is=1e-6 n=1.3)
.model b D(is=1e-14 bv={BREAKS} ibv=1e-4)
.model j NJF(vto={-SHUT45} beta={5e-3 / (2 * SHUT45)} is=1e-14)
.model p PJF(vto={-SHUT48} beta={OPEN48 / (2 * SHUT48)} is=1e-14)
vp p 0 12
vm m 0 -9
"""
def spice(net, out, tran):
    with tempfile.TemporaryDirectory() as f:
        path = os.path.join(f, "y")
        text = f"* shaper\n{MODELS}{net}\n.control\ntran {tran}\nwrdata {path} {out}\n.endc\n.end\n"
        said = subprocess.run(["ngspice", "-b"], input=text, capture_output=True, text=True, timeout=280)
        made = path + ".data" if os.path.exists(path + ".data") else path
        if not os.path.exists(made): sys.exit(said.stdout[-1500:] + said.stderr[-1500:])
        y = np.loadtxt(made)
        if why := cut_short(said.stdout + said.stderr, y[-1, 0], number(tran.split()[1])): sys.exit(f"ngspice stopped before its end: {why}")
    return y[:, 0], [y[:, i] for i in range(1, y.shape[1], 2)]

def timer(attack, on, decay, off, cv=0, trim=.5, press=None):
    """Attack, on and off in ohms of their potentiometers; decay as VR8's place, 1 for the +12 V end. `press`: seconds at which S5 closes for 5 ms."""
    push = f"vs s 0 pulse(0 1 {press} 1u 1u 5m 1000)\nss b29 s21 s 0 w\n.model w SW(vt=.5 ron=1 roff=1e12)\nr146 p s21 1k\n" if press is not None else ""
    return f"""vd d0 0 {-9 + 21 * decay}
r131 d0 b38 56k
vt t0 0 {-9 + 21 * trim}
r129 t0 b38 47k
vc cv 0 {cv}
r132 cv b38 10k
r130 b38 0 1k
q38 0 b38 t1 n
q39 x 0 t1 n
r134 t1 m 2.7k
r133 t1 l 2.7k
c46 t x 1u ic=0
d40 x t b
rx x 0 1e10
r10 l a {attack + 100}
d25 a a2 c
r135 a2 x 2.2k
q41 p x e41 n
q42 b43 0 e41 n
r136 e41 m 47k
r137 p b43 15k
q43 t b43 p q
c47 b43 t 1n
r138 t b44 470
r139 b44 m 1.8k
r142 t m 2.2k
q44 c44 b44 o n
r140 p c44 470
r141 o m 2.7k
r12 o 0 5k
r306 o w 1k
r7 w w7 {off + 100}
r9 w w9 {on + 100}
d50 {{D50}}
d51 {{D51}}
c48 p b29 2.5u
r143 b29 0 1meg
j45 p b29 s45 j
r144 s45 m 8.2k
r145 s45 b46 8.2k
r148 b46 m {R148}
r147 b46 l 33k
q46 b47 b46 e46 n
d26 0 e46 c
r149 e46 m 8.2k
q47 l b47 p q
r150 l m 8.2k
d27 0 l k
rl l m 1.2k
cl l 0 1n
cb b46 0 100p
ca b47 p 100p
{push}""".replace("{D50}", "w7 b29 k").replace("{D51}", "b29 w9 k")

def shaper(volts, height, hz=1000, zero=None):
    """The modulator alone: a sine at the column, the trapezoid's inner volts at `height`, PR13 as SET, PR7 in megohms."""
    zero = ZERO if zero is None else zero
    net = f"""vs in 0 sin(0 {volts} {hz})
r152 in b49 10k
c52 in b49 330p
r151 b49 0 220
rpr7 in e49 {zero}meg
q49 c49 b49 e49 n
r154 e49 m 120k
r155 e49 o 47k
c50 e49 d 16u
r153 p c49 15k
c49 p c49 1n
q50 o c49 p q
r156 o m 2.7k
vt t 0 {height}
rt1 t g {1e5 * (1 - SET)}
rt2 g 0 {1e5 * SET}
d28 0 g k
j48 0 g d p
r157 o oc 220
c51 oc out 16u
r11 out 0 5k
"""
    x, (y,) = spice(net, "v(out)", f"{1 / hz / 200} {.6 + 4 / hz} .6 {1 / hz / 200}")
    at = np.linspace(x[-1] - 2 / hz, x[-1], 512, endpoint=False)
    a = 2 * np.abs(np.fft.rfft(np.interp(at, x, y))) / 512
    return a[2], a[4], a[6], y.min(), y.max()
# PR13 so that Q48 has just shut when the trapezoid rests, at 6.75 V; PR7 for the least sound there, in megohms
SET, ZERO = .415, 1.55

def round_(p):
    print("ohms of ATTACK, ON; DECAY's place; ohms of OFF; volts in the decay column; when S5 is pressed: the row's lowest and highest, the inner one's, the timer's gate, the lamp on for, off for")
    jobs = [(0, 0, 0, 0, 0, None), (1e5, 1e5, .5, 1e5, 0, None), (1e6, 0, .5, 0, 0, None), (0, 1e6, 0, 0, 0, None), (0, 1e6, 0, 1e6, 0, .5), (0, 3e5, 0, 2e5, 0, None), (0, 0, 1, 0, 0, None),
        (0, 0, .25, 0, 0, None), (0, 0, .75, 0, 0, None), (0, 0, .5, 0, 0, None), (0, 0, .5, 0, .5, None), (0, 0, .5, 0, 1, None), (0, 0, .5, 0, -1, None), (0, 0, 0, 3e5, 0, None), (0, 0, 0, 4e5, 0, None)]
    def one(j):
        a, n, d, f, cv, press = j
        x, (t, o, l, g) = spice(timer(a, n, d, f, cv, press=press), "v(t) v(o) v(l) v(b29)", "1m 25 0 1m uic")
        up = l > 5; k = np.flatnonzero(np.diff(up.astype(int))); turns = x[1:][k]; y = x > (turns[0] if len(turns) else 0)
        spans = np.diff(turns)
        return j, o[y], t[y], g[y], [(("off" if up[k[i]] else "on"), round(float(s), 3)) for i, s in enumerate(spans[:4])] + [("pressed", round(float(turns[0]), 3))]
    for j, o, t, g, spans in p.map(one, jobs): print(j, f"row {o.min():.2f} {o.max():.2f} inner {t.min():.2f} {t.max():.2f} gate {g.min():.2f} {g.max():.2f}", *(f"{n} {s}" for n, s in spans), flush=True)
def zero(p):
    print("PR7, megohms: 0.1 V at rest, out over in")
    Z = [1.3, 1.4, 1.45, 1.5, 1.55, 1.6, 1.8, 2.2]
    for z, y in zip(Z, p.map(lambda z: shaper(.1, 6.75, zero=z), Z)): print(f"{z:5} {y[0] / .1:.5f}")
def loud(p):
    print("the inner trapezoid's volts; out over in for 0.1 V at 1 kHz")
    H = [-.7, -.35, 0, .5, 1, 2, 3, 4, 5, 6, 6.4, 6.6, 6.75]
    for h, y in zip(H, p.map(lambda h: shaper(.1, h), H)): print(f"{h:5} {y[0] / .1:.4f}")
def bend(p):
    print("volts at the peak, inner volts: the first three harmonics, lowest and highest")
    J = [(v, h) for h in (-.7, 2, 5, 6.4, 6.75) for v in (1, 2, 4, 8)]
    for (v, h), y in zip(J, p.map(lambda j: shaper(*j), J)): print(f"{v:3} {h:5} " + " ".join(f"{x:.4f}" for x in y))
def pitch(p):
    print("hertz: out over in, open and half open")
    J = [(f, h) for f in (20, 100, 1000, 5000, 10000, 20000) for h in (-.7, 4)]
    for (f, h), y in zip(J, p.map(lambda j: shaper(.1, j[1], hz=j[0]), J)): print(f"{f:6} {h:5} {y[0] / .1:.4f}")

if __name__ == "__main__":
    with ThreadPoolExecutor(3) as p:
        for n in sys.argv[1:] or ["round", "zero", "loud", "bend", "pitch"]: print(n); {"round": round_, "zero": zero, "loud": loud, "bend": bend, "pitch": pitch}[n](p)
