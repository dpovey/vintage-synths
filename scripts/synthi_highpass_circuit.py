# /// script
# dependencies = ["numpy"]
# ///
"""The Synthi 100's high-pass filter (EMS's drawing 32/01) in ngspice, to hold `plugins/deske71/src/circuits/high_pass.rs` against.

ngspice shares no code with ours. It shares the parts' values, what is assumed about them (notes/deske71.md) and the picture of an op-amp: 1 MHz, 0.5 V a
microsecond, 10.5 V either way. The transconductance amplifiers are pairs of whole transistors here, with perfect mirrors, whose output stops at 11 V. The transistors that make the
frequency's current are left out: the current is given. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/synthi_highpass_circuit.py            all the tables, about a minute
  uv run scripts/synthi_highpass_circuit.py NAME...    only these: waves, sings, response
"""
import pathlib, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from math import pi
import numpy as np

VT, RATE = 0.02585, 96000
CELSIUS = VT / 8.617333e-5 - 273.15
# the output amplifier's gain times the input's: what brings the pass band to 1
PASS = (1 + 10 / 3.3) * 0.27

def net(knob, level, hz, cutoff, kick=0, fast=False):
    current = 2 * pi * cutoff * 330e-12 * 2 * VT * 27220 / 220
    speed = 100 if fast else 1
    def opamp(name, plus, minus, out):
        return f"""b{name} 0 {name}x i={15e-6 * speed}*tanh(v({plus},{minus})/{15e-6 / (2 * pi * 1e6 * 30e-12)})
c{name} {name}x 0 30p
d{name}p {name}x railp dr
d{name}m railm {name}x dr
e{name} {out} 0 {name}x 0 1
"""
    def ota(name, plus, out):
        return f"""q{name}1 {name}a {plus} {name}t q0
q{name}2 {name}b 0 {name}t q0
i{name} {name}t m {current}
v{name}a p {name}a 0
v{name}b p {name}b 0
f{name}a 0 {out} v{name}a 1
f{name}b {out} 0 v{name}b 1
d{name}p {out} topp dr
d{name}m topm {out} dr
"""
    # the gate's 1 M from RESPONSE, 1 M from +12 V and the trimmer, 100 k: singing begins in the middle for a transistor that shuts at 1 V
    return f"""* RESPONSE {knob}, a sine of {level} V at {hz} Hz, cutoff {cutoff} Hz
.options temp={CELSIUS:.4f} tnom={CELSIUS:.4f} reltol=1e-5 abstol=1e-14 vntol=1e-8 method=trap maxord=2
.model q0 NPN(is=1e-14 bf=125 br=2)
.model dr D(is=1e-12 n=0.1)
.model jn NJF(vto=-2.75 beta={6e-3 / 2.75 ** 2} is=1e-14)
.model jp PJF(vto=-1 beta=2m is=1e-14)
vp p 0 12
vm m 0 -12
vrp railp 0 10.45
vrm railm 0 -10.45
vtp topp 0 10.95
vtm topm 0 -10.95
vk k 0 {24 * (knob - 0.5)}
vin in 0 dc 0 sin(0 {level} {hz})
r11 in neg 100k
r14 low neg 27k
r15 high neg 27k
r17 band pos 100k
r16 pos 0 1k
r29 band s3 15k
j3 neg g3 s3 jp
r27 k g3 1meg
r28 p g3 1meg
rpr2 g3 0 100k
{opamp("a3", "pos", "neg", "high")}
r18 high o5 27k
r19 o5 0 220
{ota("a5", "o5", "c2")}
c2 c2 0 330p
j4 p c2 band jn
r20 band m 10k
r21 band o6 27k
r22 o6 0 220
{ota("a6", "o6", "c3")}
c3 c3 0 330p
j5 p c3 low jn
r23 low m 10k
{opamp("a4", "high", "fb", "o")}
r25 o fb 10k
r26 fb 0 3.3k
""" + (f"ik 0 c2 pulse(0 {kick} 0 1u 1u 20u 1)\n" if kick else "")

def run(knob, level, hz, cutoff, seconds, over=8, kick=0, fast=False, nodes=("o",)):
    """Volts at the output from rest, 96,000 a second; `over` steps for each."""
    step = 1 / RATE / over
    v = " ".join(f"v({n})" for n in nodes)
    with tempfile.TemporaryDirectory() as d:
        d = pathlib.Path(d)
        (d / "a.cir").write_text(net(knob, level, hz, cutoff, kick, fast) + f"""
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

def part(y, hz):
    return 2 * abs(np.mean(y * np.exp(-2j * pi * hz * np.arange(len(y)) / RATE)))

def waves(p):
    print("RESPONSE, volts, Hz, cutoff, and the volts at every 37th sample from the 7,200th")
    of = [(0, .3, 1000, 1000), (0, 3, 300, 1000), (.45, 1, 1000, 1000), (.5, 1, 1000, 1000), (.48, 5, 700, 1000), (.3, 1, 4000, 5000), (.5, .3, 100, 100)]
    for s, y in zip(of, p.map(lambda s: run(*s, .08, over=16)[7200:7200 + 37 * 9:37], of)): print(*s, " ".join(f"{v:.4f}" for v in y))

def sing(of):
    knob, cutoff = of
    y = run(knob, 0, 1000, cutoff, max(.15, 100 / cutoff), over=32 if cutoff > 7000 else 16 if cutoff > 500 else 8, kick=2e-6 * max(cutoff, 1000) / 1000)
    y = y[-len(y) // 3:]
    y = y - y.mean()
    up = [i - y[i] / (y[i + 1] - y[i]) for i in np.flatnonzero((y[:-1] <= 0) & (y[1:] > 0))]
    hz = (len(up) - 1) * RATE / (up[-1] - up[0])
    one = y[int(np.ceil(up[0])):int(up[-1])]
    first, second, third = (part(one, hz * n) for n in (1, 2, 3))
    return f"{knob} {cutoff}: {one.std():.3f} V, {hz / cutoff:.4f} of the cutoff, second {20 * np.log10(second / first):.1f} dB, third {20 * np.log10(third / first):.1f} dB"

def sings(p):
    print("how it sings: RESPONSE, cutoff")
    for line in p.map(sing, [(.52, 1000), (.6, 1000), (.8, 1000), (1, 1000), (.6, 100), (.6, 5000), (1, 5000), (.6, 10000), (1, 10000), (.52, 10000), (1, 15000)]): print(line)

def response(p):
    print("a sine of 0.3 V, trimmed to sing at its dial: RESPONSE, Hz, dial, and the gain in dB against the pass band's")
    of = [(k, 1000, 1000) for k in (0, .25, .4, .45, .48, .5)] + [(0, hz, 1000) for hz in (125, 250, 500, 2000, 8000)] + [(0, hz, 100) for hz in (10000, 15000, 20000)]
    def gain(s):
        return 20 * np.log10(part(run(s[0], .3, s[1], s[2] / .9164, .15, over=32 if s[1] > 8000 else 8)[-RATE // 20:], s[1]) / .3 / PASS)
    for s, g in zip(of, p.map(gain, of)): print(*s, f"{g:.3f}")

if __name__ == "__main__":
    with ThreadPoolExecutor(6) as p:
        for name in sys.argv[1:] or ["waves", "sings", "response"]: globals()[name](p)
