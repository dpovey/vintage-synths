# /// script
# dependencies = ["numpy"]
# ///
"""The Synthi 100's low-pass filter in ngspice, to hold `plugins/deske71/src/circuits/low_pass.rs` against.

ngspice shares no code with ours, and here both columns of the ladder are there, diode by diode, where ours calculates their difference. It shares the
parts' values and what is assumed about them: notes/deske71.md. The transistors that set the ladder's current are left out here too: the current is given.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/synthi_lowpass_circuit.py            all the tables, about a minute
  uv run scripts/synthi_lowpass_circuit.py NAME...    only these: waves, sings and sweep, whose numbers the test in circuits/tests.rs holds; response, the gain at 50 Hz and at
                                                      the cutoff along the knob; limits, how far the output goes
"""
import pathlib, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from math import pi, sqrt
import numpy as np

VT, RATE = 0.02585, 96000
CELSIUS = VT / 8.617333e-5 - 273.15

def net(knob, level, hz, cutoff, kick, sweep):
    ladder = 2 * 100e-9 * 2 * pi * cutoff * sqrt(19 / 18) * 2 * 1.752 * VT
    lines = [f"""* RESPONSE {knob}, a sine of {level} V at {hz} Hz, cutoff {cutoff} Hz
.options temp={CELSIUS:.4f} tnom={CELSIUS:.4f} reltol=1e-5 abstol=1e-13 vntol=1e-8 method=trap maxord=2
.model dl D(is=2.52n n=1.752)
.model q0 NPN(is=1e-14 bf=200 br=2)
.model qa NPN(is=1e-14 bf=400 br=2)
.model qp PNP(is=1e-14 bf=200 br=2)
.model jr PJF(vto=-3 beta=0.5m is=1e-14)
vp p 0 12
vm m 0 -12
vk k 0 {24 * (knob - 0.5)}
vin in 0 dc 0 sin(0 {level} {hz})
* the follower that feeds the ladder
r80 p tb 1k
r79 tb m 4.7k
q23 p tb te q0
r81 te m 8.2k"""]
    for side in "lr":
        above = "te"
        for i in range(7):
            lines.append(f"d{side}{i} {above} {side}{i} dl")
            above = f"{side}{i}"
    lines += [f"c{33 + i} l{i + 2} r{i + 2} 100n" for i in range(4)]
    lines.append(f"""* the input pair
q22 l6 bl em q0
q25 r6 br em q0
{f"voct oct 0 pwl(0 0 {sweep[1]} 0 {sweep[1] + sweep[2]} {np.log2(sweep[0] / cutoff)} 1 {np.log2(sweep[0] / cutoff)})" if sweep else ""}
{f"bt em m i={ladder}*exp({np.log(2)}*v(oct))" if sweep else f"it em m {ladder}"}
r84 in h 8.2k
r85 h 0 220
c32 h bl 16u
r82 p bl 150k
r83 bl 0 27k
* the amplifier, with an Early voltage of 100 V as resistors
r92 p c1 10k
r94 p c2 10k
r93 e1 m 47k
r95 e2 m 47k
rpr12 e1 e2 2k
q27 c1 l2 e1 qa
q28 c2 r2 e2 qa
re27 c1 e1 {100 / .35e-3:.0f}
re28 c2 e2 {100 / .35e-3:.0f}
r96 p p1 2.7k
r98 p p2 2.7k
r97 p1 p2 470
q29 m c1 p1 qp
q30 o1 c2 p2 qp
re30 o1 p2 {100 / .95e-3:.0f}
r99 o1 m 15k
r101 p oc 470
q31 oc o1 out qa
r102 out m 2.7k
* back, past the response transistor
r88 out br 22k
r87 p br 100k
c37 br w 80u
r100 out t 68k
r91 t 0 1.8k
c38 t g 47n
r89 g 0 220k
r90 g k 47k
j26 0 g w jr
c39 out o 16u
rl o 0 10k""")
    if kick: lines.append(f"ik l2 r2 pulse(0 {kick} 0 1u 1u 20u 1)")
    return "\n".join(lines)

def run(knob, level, hz, cutoff, seconds, over=8, kick=0, sweep=None):
    """Volts at the output from rest, 96,000 a second; `over` steps for each. `sweep`: to which cutoff it goes, from when, and in how many seconds."""
    step = 1 / RATE / over
    with tempfile.TemporaryDirectory() as d:
        d = pathlib.Path(d)
        (d / "a.cir").write_text(net(knob, level, hz, cutoff, kick, sweep) + f"""
.control
tran {step} {seconds} 0 {step / 2}
linearize v(o)
set wr_singlescale
wrdata out.data v(o)
quit
.endc
.end
""")
        done = subprocess.run(["ngspice", "-b", "a.cir"], cwd=d, capture_output=True, text=True)
        if not (d / "out.data").exists(): sys.exit(done.stdout[-3000:] + done.stderr[-2000:])
        return np.loadtxt(d / "out.data")[::over, 1]

def part(y, hz):
    return 2 * abs(np.mean(y * np.exp(-2j * pi * hz * np.arange(len(y)) / RATE)))

def waves(p):
    print("RESPONSE, volts, Hz, cutoff, and the volts at every 37th sample from the 7,200th")
    of = [(0, .3, 100, 1000), (0, .3, 1000, 1000), (.3, 3, 500, 1000), (.5, .3, 1000, 1000), (.54, .3, 200, 1000), (.55, 3, 500, 1000), (.55, .3, 100, 100)]
    for s, y in zip(of, p.map(lambda s: run(*s, .08, over=16)[7200:7200 + 37 * 9:37], of)): print(*s, " ".join(f"{v:.4f}" for v in y))

def sing(of):
    knob, cutoff = of
    y = run(knob, 0, 1000, cutoff, 600 / cutoff, over=32 if cutoff > 3000 else 16, kick=1e-5)
    y = y[len(y) // 2:]
    y = y - y.mean()
    up = [i - y[i] / (y[i + 1] - y[i]) for i in np.flatnonzero((y[:-1] <= 0) & (y[1:] > 0))]
    hz = (len(up) - 1) * RATE / (up[-1] - up[0])
    one = y[int(np.ceil(up[0])):int(up[-1])]
    first, second, third = (part(one, hz * n) for n in (1, 2, 3))
    return f"{knob} {cutoff}: {one.std():.3f} V, {hz / cutoff:.4f} of the cutoff, second {20 * np.log10(second / first):.1f} dB, third {20 * np.log10(third / first):.1f} dB"

def sings(p):
    print("how it sings: RESPONSE, cutoff")
    for line in p.map(sing, [(.575, 1000), (.6, 1000), (.7, 1000), (1, 1000), (1, 100), (1, 5000)]): print(line)

def response(p):
    print("RESPONSE, and the gain in dB at 50 Hz and at 1 kHz, where the cutoff is")
    def gain(s):
        y = run(s[0], .03, s[1], 1000, .3, over=4)[-RATE // 10:]
        return 20 * np.log10(part(y, s[1]) / .03)
    of = [(k, hz) for k in (0, .1, .2, .3, .4, .45, .5, .525, .55) for hz in (50, 1000)]
    all_ = list(p.map(gain, of))
    for i in range(0, len(of), 2): print(f"{of[i][0]:5} {all_[i]:6.1f} {all_[i + 1]:6.1f}")

def sweep(p):
    print("nothing played, RESPONSE at 3, the cutoff goes from 20 to 1000 Hz in 20 ms from 5 ms on: volts at every 480th sample from the 960th")
    print(" ".join(f"{v:.4f}" for v in run(.3, 0, 1000, 20, .06, sweep=(1000, .005, .02))[960:960 + 480 * 9:480]))

def limits(p):
    y = run(0, 8, 100, 1000, .06)[-RATE // 50:]
    print(f"a sine of 8 V: from {y.min():.2f} to {y.max():.2f} V")

if __name__ == "__main__":
    with ThreadPoolExecutor(6) as p:
        for name in sys.argv[1:] or ["waves", "sings", "response", "sweep", "limits"]: globals()[name](p)
