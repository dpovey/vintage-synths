# /// script
# dependencies = ["numpy"]
# ///
"""The Rat's sound path in ngspice, with all 29 transistors of its chip or with the simpler chip that `crates/synth-dsp/src/fx/rat_circuit.rs` has, and that circuit
against either. notes/drive-pc79.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/rat_circuit.py            all the tables but `changed` and `wiring`
  uv run scripts/rat_circuit.py NAME...    only these: rest, chip, swing, stage, speed, follower, tested
  uv run scripts/rat_circuit.py changed    the same circuit with some of its parts changed, as `breadboard/tests.rs` changes them
  uv run scripts/rat_circuit.py wiring     whether the circuit that the solver plays has the same parts at the same places as this one, and the same gains
"""
import sys
import numpy as np
import spice
from spice import db, run, together

# the LM308 from the schematic in National's data sheet of December 1994, with ordinary models for its transistors: `s` for those of very high gain, `p` for the slow PNPs
CHIP = """
.model n npn(IS=5e-16 BF=200 BR=2 VAF=100 TF=0.4n CJE=1p CJC=0.5p CJS=2p)
.model s npn(IS=5e-16 BF=3000 BR=2 VAF=15 TF=0.4n CJE=1p CJC=0.5p CJS=2p)
.model p pnp(IS=2e-16 BF=50 BR=2 VAF=50 TF=30n CJE=0.3p CJC=1p)
.model v pnp(IS=1e-15 BF=150 BR=2 VAF=50 TF=20n CJE=1p CJC=1p)
.model j njf(VTO=-2 BETA=2e-5 LAMBDA=0.01)
Q1 a1 im e1 s
Q2 a2 ip e2 s
Rx1 e1 tail 2k
Rx2 e2 tail 2k
Q3 r3 ip im n
Q4 r3 im ip n
Rx3 r3 cb 50k
Q5 k5 bb a1 n
Q6 pin1 bb a2 n
Q7 k5 k5 e7 p
Rx4 {vp} e7 20k
Q8 pin1 pin1 e8 p
Rx5 {vp} e8 20k
Q9 k9 k5 e9 p
Q10 k10 pin1 e9 p
Rx6 {vp} e9 10k
Q22 k9 k9 m n
Q21 k10 k9 m n
Rx8 k10 pin8 5.6k
Cx pin1 pin8 {farads}
Q11 bb pb e11 p
Rx7 {vp} e11 10k
Q12a pb pb {vp} p
Q12b h pb {vp} p
Q13 {vp} h c14 n
Q14 c14 k10 m s
Rx9 h h2 2k
Q15 h2 h e15 n
Q16 {vn} m e15 v
Q18 {vp} h2 e18 n 4
Q17 h2 e18 oo n
Rx10 e18 oo 90
Rx11 e18 e19 240
Q19 {vn} m e19 v
Q20 m b20 e20 n 3
Rx12 e20 {vn} 820
Rx13 q b20 20k
Q27 bb bb cb n
Q28 {vn} tail cb p
Q29 tail g29 e29 n
Rx19 e29 l1 {bias}
Rx18 g29 l1 60k
Q26 pb d24 g29 n
Rx17 l1 l2 500
Rx16 q l2 20k
Q25 pb u q n
Rx14 u d24 940
Q24 d24 q l2 s
Rx15 l2 {vn} 1k
J23 pb {vn} u j
"""
# As drawn, `bias` is 6.4 k. Our transistors then take less current than the real ones: the gain is 3 dB under the data sheet's curve and the speed about half the sheet's. 3 k was
# chosen to bring both nearer. The output's Q18 and Q20 are 4 and 3 times the size of the others, for the sheet's output swing; it gives no sizes.
def chip(vp="vcc", vn="0", bias=3e3, farads=30e-12): return CHIP.format(vp=vp, vn=vn, bias=bias, farads=farads)
def simple(hertz=400e3, up=.18e6, down=.25e6, low=1.3, high=8.35, ohms=90, most=5.6e-3):
    """As the solver has it: a pair that charges 30 pF, slower up than down, stops short of the supply, and has a resistor at its output that lets `most` amperes through."""
    charge, lean, siemens = 30e-12 * (up + down) / 2, 30e-12 * (down - up) / 2, 2 * np.pi * hertz * 30e-12
    return f"""Cx ins 0 30p
Rg ins 0 {3e5 / siemens}
Bx 0 ins I={charge}*tanh(v(ip,im)/{charge * (1 - (lean / charge) ** 2) / siemens})
Ix ins 0 {lean}
Bu ins 0 I={charge}*max(1+(v(ins)/{high}-1)*50,0)^2
Bd 0 ins I={charge}*max(1+((9-v(ins))/{9 - low}-1)*50,0)^2
Eo oi 0 ins 0 1
Bo oi oo I={most}*tanh(v(oi,oo)/{most * max(ohms, 1)})
Ro oi oo 1meg
Ri ip im 40meg
.model guard d(IS=5e-16)
Dg1 ip im guard
Dg2 im ip guard
"""
def net(source="AC 1", distortion=1e5, filter=15e3, hertz=400e3, whole=True, gate=0, idss=4e-3, shut=2.0, caps="CJO=4p TT=20n RS=0.568", **amp):
    """The whole pedal, to the live end of its volume pot. `distortion` and `filter`: the ohms that are left of their pots; `hertz`: where the chip amplifies once;
    `whole`: the chip with all its transistors; `gate`: the volts that the follower's gate rests at."""
    return f"""* the rat
.options temp=26.826 tnom=26.826
.model d d(IS=2.52n N=1.752 {caps})
.model jo njf(VTO=-{shut} BETA={idss / shut ** 2})
Vs vcc 0 9
Vb vb 0 4.5
Vi in 0 DC 0 {source}
R17 in 0 1meg
C1 in a 22n
R1 a vb 1meg
R2 a ip 1k
C2 ip 0 1n
{chip(farads=30e-12 * 400e3 / hertz, **amp) if whole else simple(hertz, **amp)}
R3 im oo {max(distortion, 1)}
C3 im oo 100p
R4 im s1 560
C5 s1 0 4.7u
R5 im s2 47
C6 s2 0 2.2u
R6 oo t 1k
C7 t k 4.7u
D1 0 k d
D2 k 0 d
R7 k f0 {max(filter, 1)}
R8 f0 f 1500
C8 f 0 3.3n
C9 f g 22n
{f"Vg vg 0 {gate}" if gate else ""}
R9 g {"vg" if gate else "0"} 1meg
J1 vcc g s jo
R10 s 0 10k
C10 s o 1u
R11 o 0 100k
"""
def tone(volts, hz, turns=12, wait=.3, steps=300, count=7, **changed):
    """Volts of the first harmonics that a sine of so many volts peak comes out with."""
    step = 1 / hz / steps
    d = run(net(source=f"SIN(0 {volts} {hz})", **changed), f"tran {step} {wait + turns / hz} {wait} {step}", "v(o)")
    at = d[0, 0] + np.arange(12000) / 12000 * turns / hz
    return np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * k for k in range(1, count + 1)]] / 6000

def rest():
    print("volts at rest; a builder's, with another chip and 9.42 V: out 4.66, source 1.61")
    names = "ip im oo k g s".split()
    for name, k in (("all transistors", {}), ("the simple chip", dict(whole=False)), ("a gate at 2.8 V", dict(gate=2.8))):
        print(f"  {name}:", " ".join(f"{n} {x:.2f}" for n, x in zip(names, run(net(**k), "op", " ".join(f"v({n})" for n in names))[0][1:])))
def follower_bench(rail, extra, **k): return f"* chip\nVp vp 0 {rail}\nVn vn 0 -{rail}\n{extra}\n{chip('vp', 'vn', **k)}"
def chip_():
    """The transistors' version against the data sheet's curves."""
    hz = [10, 100, 1e3, 1e4, 1e5]
    def one(rail, **k):
        bench = lambda extra: follower_bench(rail, extra, **k)
        d = run(bench("Rl oo 0 10k\nVi ip 0 DC 0 AC 1\nLf oo im 1e9\nCg im 0 1"), "ac dec 1 10 100k", "vdb(oo)")
        top = 5 if rail > 6 else 2
        p = run(bench(f"Rl oo 0 10k\nVi i0 0 PULSE({top} -{top} 5u 10n 10n 100u 400u)\nRs i0 ip 10k\nR im oo 10k"), "tran 0.05u 190u", "v(oo)")
        t, y = p.T; half = top * .5
        when = lambda rising: np.diff([t[np.argmax((t > (1.051e-4 if rising else 5e-6)) & ((y > v) if rising else (y < v)))] for v in ((-half, half) if rising else (half, -half))])[0]
        amps = -run(bench("Rl oo 0 10k\nVi ip 0 0\nR im oo 10"), "op", "i(Vp)")[0][1]
        return f"  at +-{rail} V{''.join(f', {n} {v:.0f} ohms' for n, v in k.items())}: gain {' '.join(f'{x:.0f}' for x in d[:, 1])} dB; falls {top * 1e-6 / when(False):.2f} and rises {top * 1e-6 / when(True):.2f} V/us; {1e6 * amps:.0f} uA"
    print(f"the chip; its data sheet at +-15 V: gain 92 73 52 33 15 dB at {hz} Hz; falls .29 and rises .20 V/us; 300 uA")
    for line in together(lambda rail, bias: one(rail, bias=bias), [(15, 3e3), (4.5, 3e3), (15, 6.4e3)]): print(line)
def swing():
    print("how far from the supply its output stops, at 0, 1, 2, 3, 4 and 5 mA; the data sheet, either way: .4 .6 .9 1.3 1.6 2.3 V")
    def one(side, ma): return 15 - side * run(follower_bench(15, f"Vi i0 0 {side * .3}\nRi i0 ip 1k\nRm im 0 1k\nIl oo 0 {side * ma * 1e-3}"), "op", "v(oo)")[0][1]
    found = together(one, [(side, ma) for side in (1, -1) for ma in (.01, 1, 2, 3, 4, 5)])
    for name, row in (("up", found[:6]), ("down", found[6:])): print(f"  {name}:", " ".join(f"{x:.2f}" for x in row))

LOUD = [(d, v, hz) for d in (1.5e4, 1e5) for v, hz in ((.1, 110), (.1, 1000), (.5, 330), (1, 2500))]
def against_whole(rows):
    """dB rms by which harmonics 2 to 7, taken from the first, are off those with all transistors: apart for the tones of 1 V, for which the chip draws nothing but ramps."""
    one = lambda k: np.array([tone(v, hz, filter=0, distortion=d, **k) for d, v, hz in LOUD])
    found = together(one, [({},), *((dict(whole=False) | k,) for k in rows.values())])
    levels = [db(x[:, 1:] / x[:, :1]) for x in found]
    print("harmonics with all transistors:", *(f"  {int(d)} ohms, {v} V, {hz} Hz: {x[0]:.3f} V, {' '.join(f'{y:.1f}' for y in l)}" for (d, v, hz), x, l in zip(LOUD, found[0], levels[0])), sep="\n")
    print("dB rms off them, up to 0.5 V: even, odd; at 1 V: even, odd")
    loud = np.array([v == 1 for d, v, hz in LOUD])
    for name, l in zip(rows, levels[1:]):
        e = l - levels[0]
        print(f"  {name}:", " ".join(f"{np.sqrt((e[which, first::2] ** 2).mean()):.2f}" for which in (~loud, loud) for first in (0, 1)))
def stage():
    against_whole({"as played": {}} | {f"{o} ohms, {l} to {h} V": dict(ohms=o, low=l, high=h) for o, l, h in ((0, 1.35, 8.05), (0, 1.55, 8.05), (90, 1.2, 8.3), (200, 1.0, 8.65), (330, .7, 9.0))})
def speed():
    against_whole({f"{up / 1e6} V/us up, {down / 1e6} down": dict(up=up, down=down) for up, down in ((.18e6, .25e6), (.13e6, .17e6), (.3e6, .3e6), (1e6, 1e6), (13e6, 13e6))} | {"600 kHz": dict(hertz=6e5), "4 MHz and 13 V/us, a TL071's": dict(hertz=4e6, up=13e6, down=13e6)})
def follower():
    print("the follower's gate at 0 V, as two drawings have it, or 2.8 V, as one: dB at 1 kHz, and harmonics 2 and 3 of a clipped tone, dB")
    for gate in (0, 2.8):
        y = tone(.1, 1000, gate=gate, whole=False)
        print(f"  {gate} V: {db(run(net(gate=gate, whole=False), 'ac lin 1 1000 1000', 'vm(o)')[0][1]):.2f}; {db(y[0]):.2f}, {db(y[1] / y[0]):.1f} {db(y[2] / y[0]):.1f}")

def tested():
    """The rows that `rat_tests.rs` holds the solver to, with the models that it has: gains, then harmonics at `filter` 15 k."""
    alike = dict(whole=False, caps="")
    for d in (1, 15e3, 1e5):
        got = run(net(distortion=d, **alike), "ac dec 100 10 20k", "vdb(o)")
        print(f"  ({d:.0f}.0, {[float(round(np.interp(np.log(f), np.log(got[:, 0]), got[:, 1]), 2)) for f in (30, 100, 300, 1000, 3000, 8000)]}),")
    rows = [(d, hz, v) for d in (1, 15e3, 1e5) for hz, v in ((110, .01), (110, .3), (1000, .003), (1000, .1), (1000, 1), (2500, .3))]
    for (d, hz, v), y in zip(rows, together(lambda d, hz, v: tone(v, hz, wait=1.0, steps=1000, distortion=d, **alike), rows)):
        print(f"  ({d:.0f}.0, {hz:.0f}.0, {v}, [{y[0]:.4f}, {', '.join(f'{db(x / y[0]):.1f}' for x in y[1:5])}]),")

CHANGED = {   # what `breadboard/tests.rs` does to the list of parts, done to this netlist: lines that go, and lines that come. The D1 of the list is the D2 here
    "D1 = red-LED, D2 = red-LED": (["D1", "D2"], ["D1 0 k x", "D2 k 0 x", ".model x d(IS=4e-18 N=2)"]),
    "D1 = 1N34A, D2 = 1N34A": (["D1", "D2"], ["D1 0 k x", "D2 k 0 x", ".model x d(IS=2.4u N=2.58414)"]),
    "D1 = red-LED": (["D2"], ["D2 k 0 x", ".model x d(IS=4e-18 N=2)"]),
    "D1 out": (["D2"], []),
    "D1 out, D2 out": (["D1", "D2"], ["Rl k 0 1g"]),
    "C8 = 10n": (["C8"], ["C8 f 0 10n"]),
    "R5 out": (["R5"], ["Rl s2 0 1g"]),
    "C3 out": (["C3"], []),
    "R8 bridged": (["R8"], ["R8 f0 f 0.1"]),
    "U1 = OP07": ([], []),
    "J1 = J201": (["J1"], ["J1 vcc g s x", ".model x njf(VTO=-0.8 BETA=0.9375m)"]),
    "X1 + capacitor 47n clipped ground": ([], ["Cx1 k 0 47n"]),
    "D1.1 > x, X1 + diode 1N914 clipped x": (["D2"], ["D2 y 0 d", "Dx1 k y d"]),
}
def changed():
    """The rows that `breadboard/tests.rs` holds the changed circuits to: volts of the first harmonic and dB of the next four, at 15 k of both pots."""
    def one(change, hz, volts):
        away, new = CHANGED[change]
        k = dict(hertz=6e5, up=.3e6, down=.3e6) if "OP07" in change else {}
        whole = net(source=f"SIN(0 {volts} {hz})", distortion=15e3, whole=False, caps="", **k)
        lines = [l for l in whole.splitlines() if l.split(" ")[0] not in away]
        if len(lines) != len(whole.splitlines()) - len(away): sys.exit(f"{change}: not all of {away} are there")
        step, turns = 1 / hz / 1000, 12
        d = run("\n".join(lines + new), f"tran {step} {1 + turns / hz} 1 {step}", "v(o)")
        at = d[0, 0] + np.arange(12000) / 12000 * turns / hz
        return np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * n for n in range(1, 6)]] / 6000
    rows = [(change, hz, volts) for change in CHANGED for hz, volts in ((110, .3), (1000, .1))]
    for (change, hz, volts), y in zip(rows, together(one, rows)):
        print(f'  ("{change}", {hz:.0f}.0, {volts}, [{y[0]:.4f}, {", ".join(f"{db(x / y[0]):.1f}" for x in y[1:])}]),')

def wiring():
    mine = spice.ours("synth-dsp", "fx::rat::tests::netlist")
    spice.compare(net(whole=False), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in", "vcc", "vb"))

# for `scripts/fxmatch.py`. The pots by their ohms: at half they have 15 k. `later`: with a chip that is half as fast again, as an OP07 is
UNIT = spice.Unit(net=net, out="v(o)", settings={"low": dict(distortion=1, filter=15e3, hertz=400e3), "half": dict(distortion=15e3, filter=15e3, hertz=400e3), "full": dict(distortion=1e5, filter=15e3, hertz=400e3),
                                                 "bright": dict(distortion=1e5, filter=1, hertz=400e3), "later": dict(distortion=1e5, filter=15e3, hertz=600e3)},
                  plays=("synth-dsp", "fx::rat::tests::plays"), alike={"whole": False, "caps": ""}, volts=(.003, .01, .03, .1, .3, 1))

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "chip", "swing", "stage", "speed", "follower", "tested"]: globals()["chip_" if name == "chip" else name]()
