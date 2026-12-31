"""The VCS3's noise generator (EMS's drawing "Noise generator", board C) in ngspice, to hold Grid-E71's noise against: decibels from the noise of the transistor in breakdown
to the amplifier's output, and from there to the level knob, at places of COLOUR.

ngspice shares no code with ours, only the parts' values. Faded on the scan are the trimmer after C71 and R282, so both are tried from end to end. Needs `ngspice` on the path.

  python3 scripts/vcs3_noise_circuit.py
"""
import subprocess

HERTZ = (30, 100, 300, 1000, 3000, 8000, 16000)

def run(trim=2e3, r282=4.7e3, breakdown=7, gain=200, knob=.5):
    net = f"""* noise generator
.model n NPN(is=1e-14 bf={gain} br=2 cje=5p cjc=3p tf=0.5n)
.model q PNP(is=1e-14 bf={gain} br=2 cje=5p cjc=3p tf=0.5n)
vp p 0 12
vm m 0 -9
* Q106 in breakdown: a steady voltage, some resistance, and its noise
vz z 0 dc {breakdown} ac 1
rz z e 300
q107 c7 b e n
r279 c7 b8 2.7k
r278 p b8 47k
q108 c8 b8 p q
r281 c8 b9 1k
r282 b9 m {r282}
c72 c8 o 330p
q109 o b9 m n
r283 p f 330
r284 f o 1k
r280 f b 470k
c71 b t 16u
rt t 0 {trim}
r285 o a 2.7k
r286 o d 2.7k
c73 a 0 47n
c74 d w 47n
r287 a w 2.7k
ra a 0 {10e3 * (1 - knob) + 30}
rd d 0 {10e3 * knob + 30}
c75 w l 100u
rl l 0 10k
.control
""" + "\n".join(f"ac lin 1 {f} {f}\nprint db(v(o)) db(v(l))" for f in HERTZ) + "\n.endc\n.end"
    said = subprocess.run(["ngspice", "-b"], input=net, capture_output=True, text=True, timeout=60).stdout
    y = [float(l.split("=")[1]) for l in said.splitlines() if l.startswith("db(")]
    assert len(y) == 2 * len(HERTZ), said[-600:]
    return y[::2], y[1::2]

print("hertz                              " + " ".join(f"{f:6}" for f in HERTZ))
for trim, r282, breakdown, gain in ((500, 4.7e3, 7, 200), (2e3, 4.7e3, 7, 200), (10e3, 4.7e3, 7, 200), (2e3, 1e3, 7, 200), (2e3, 47e3, 7, 200), (2e3, 4.7e3, 8, 200), (2e3, 4.7e3, 7, 100)):
    print(f"amplifier {trim:6.0f} {r282:6.0f} {breakdown} V {gain:4}     " + " ".join(f"{y:6.1f}" for y in run(trim, r282, breakdown, gain)[0]))
for knob in (0, .25, .5, .75, 1):
    o, l = run(knob=knob)
    print(f"COLOUR {10 * knob:4.1f}: knob over amplifier  " + " ".join(f"{b - a:6.2f}" for a, b in zip(o, l)))
