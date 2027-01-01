# /// script
# dependencies = ["numpy"]
# ///
"""The VCS3's filter (EMS's drawing "Filter", board B) in ngspice, to hold Grid-E71's against.

ngspice shares no code with ours, only the parts' values and what is assumed about them: notes/gride71.md. Both columns of the ladder are there, diode by diode. The
transistors that set the ladder's current are left out: the current is given. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/vcs3_filter_circuit.py            all the tables, about two minutes; each by itself takes less than one
  uv run scripts/vcs3_filter_circuit.py NAME...    only these: rest, waves, sings, response, sweep, limits
"""
import pathlib, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from math import pi, sqrt
import numpy as np
from cores import AT_ONCE
import synthi_lowpass_circuit as tools

VT, RATE, CELSIUS = tools.VT, tools.RATE, tools.CELSIUS

def net(knob, level, hz, cutoff, kick, sweep):
    ladder = 2 * 100e-9 * 2 * pi * cutoff * sqrt(19 / 18) * 2 * 1.752 * VT
    lines = [f"""* RESPONSE {knob}, a sine of {level} V at {hz} Hz, cutoff {cutoff} Hz
.options temp={CELSIUS:.4f} tnom={CELSIUS:.4f} reltol=1e-5 abstol=1e-13 vntol=1e-8 method=trap maxord=2
.model dl D(is=2.52n n=1.752)
.model q0 NPN(is=1e-14 bf=200 br=2)
.model qa NPN(is=1e-14 bf=400 br=2)
.model qp PNP(is=1e-14 bf=200 br=2)
.model jr NJF(vto=-3 beta=0.5m is=1e-14)
vp p 0 12
vm m 0 -9
vk k 0 {-9 * knob}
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
    lines.append(f"""* the input pair, and what flows past the frequency's transistor
q22 l6 bl em q0
q25 r6 br em q0
r288 em 0 1meg
{f"voct oct 0 pwl(0 0 {sweep[1]} 0 {sweep[1] + sweep[2]} {np.log2(sweep[0] / cutoff)} 1 {np.log2(sweep[0] / cutoff)})" if sweep else ""}
{f"bt em m i={ladder}*exp({np.log(2)}*v(oct))" if sweep else f"it em m {ladder}"}
r84 in h 8.2k
r85 h 0 2.2k
c32 h bl 16u
r82 p bl 150k
r83 bl 0 27k
* the amplifier, with an Early voltage of 100 V as resistors
r92 p c1 15k
r94 p c2 15k
r93 e1 m 68k
r95 e2 m 68k
r93x e1 e2 10k
q27 c1 l2 e1 qa
q28 c2 r2 e2 qa
re27 c1 e1 {100 / .22e-3:.0f}
re28 c2 e2 {100 / .22e-3:.0f}
r96 p p1 2.7k
r98 p p2 2.7k
r97 p1 p2 470
q29 m c1 p1 qp
q30 o1 c2 p2 qp
re30 o1 p2 {100 / .95e-3:.0f}
r99 o1 m 15k
r101 p oc 470
q31 oc o1 out q0
r102 out m 2.7k
* back, past the response transistor
r88 out br 22k
r87 p br 100k
c37 br w 100u
r100 out t 68k
r91 t 0 1.8k
c38 t g 47n
r89 g 0 220k
r90 g k 220k
j26 0 g w jr
c39 out o 16u
rl o 0 5k""")
    if kick: lines.append(f"ik l2 r2 pulse(0 {kick} 0 1u 1u 20u 1)")
    return "\n".join(lines)
tools.net = net
run, part = tools.run, tools.part

def rest(p):
    print("volts at rest, cutoff 261 Hz, RESPONSE at 5, against the sheet's")
    for name, node, sheet in [("Q23 base", "tb", "9"), ("Q23 emitter", "te", "7.5"), ("Q22 collector", "l6", "4.75"), ("Q25 collector", "r6", "4.6"), ("Q22 base", "bl", "1.5"), ("Q25 base", "br", "1.75"),
                              ("Q27 collector", "c1", "8.5"), ("Q28 collector", "c2", "8.5"), ("Q27 emitter", "e1", "5.75"), ("Q29 emitter", "p1", "9.25"), ("Q30 emitter", "p2", "9.25"),
                              ("Q31 base", "o1", "0.1 or 1"), ("Q31 collector", "oc", "10.2"), ("Q31 emitter", "out", "0")]:
        with tempfile.TemporaryDirectory() as d:
            f = pathlib.Path(d) / "a.cir"
            f.write_text(net(.5, 0, 1000, 261, 0, None) + f"\n.control\nop\nprint v({node})\nquit\n.endc\n.end\n")
            out = subprocess.run(["ngspice", "-b", f], stdin=subprocess.DEVNULL, capture_output=True, text=True)
        if f"v({node}) =" not in out.stdout: sys.exit(f"ngspice found no volts at rest\n{out.stdout[-900:]}{out.stderr[-900:]}")
        out = out.stdout
        print(f"{name:14} {float(out.split(f'v({node}) =')[1].split()[0]):6.2f}   sheet {sheet}")

def waves(p):
    print("RESPONSE, volts, Hz, cutoff, and the volts at every 37th sample from the 7,200th")
    of = [(0, .3, 100, 1000), (0, .3, 1000, 1000), (.3, 3, 500, 1000), (.5, .3, 1000, 1000), (.6, .3, 200, 1000), (.6, 3, 500, 1000), (.6, .3, 100, 100)]
    for s, y in zip(of, p.map(lambda s: run(*s, .08, over=8)[7200:7200 + 37 * 9:37], of)):
        assert abs(y).max() > 0, "ngspice stood still"
        print(*s, " ".join(f"{v:.4f}" for v in y))

def sings(p):
    print("how it sings: RESPONSE, cutoff")
    for line in p.map(tools.sing, [(.56, 1000), (.575, 1000), (.6, 1000), (.65, 1000), (.7, 1000), (1, 1000), (1, 100), (1, 5000)]): print(line)

def response(p):
    print("RESPONSE, and the gain in dB at 50 Hz and at 1 kHz, where the cutoff is")
    def gain(s):
        y = run(s[0], .005, s[1], 1000, .3, over=4)[-RATE // 10:]
        return 20 * np.log10(part(y, s[1]) / .005)
    of = [(k, hz) for k in (0, .1, .2, .3, .4, .45, .5, .52, .54, .55) for hz in (50, 1000)]
    all_ = list(p.map(gain, of))
    for i in range(0, len(of), 2): print(f"{of[i][0]:5} {all_[i]:6.1f} {all_[i + 1]:6.1f}")

def sweep(p):
    print("nothing played, RESPONSE at 3, the cutoff goes from 20 to 1000 Hz in 20 ms from 5 ms on: volts at every 480th sample from the 960th")
    print(" ".join(f"{v:.4f}" for v in run(.3, 0, 1000, 20, .06, sweep=(1000, .005, .02))[960:960 + 480 * 9:480]))

def limits(p):
    y = run(0, 8, 100, 1000, .06)[-RATE // 50:]
    print(f"a sine of 8 V: from {y.min():.2f} to {y.max():.2f} V")

if __name__ == "__main__":
    with ThreadPoolExecutor(AT_ONCE) as p:
        for name in sys.argv[1:] or ["rest", "waves", "sings", "response", "sweep", "limits"]: globals()[name](p)
