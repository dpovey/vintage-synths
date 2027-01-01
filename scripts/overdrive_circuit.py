# /// script
# dependencies = ["numpy"]
# ///
"""The Tube Screamer's whole sound path in ngspice, as TS808 and as TS9, and the Boss SD-1, which is the same circuit with other values; with all the transistors of its chip,
with a simpler chip or with a perfect one. And the circuit in `crates/synth-dsp/src/fx/overdrive_circuit.rs` against it. notes/drive-ib79.md has the sources. Needs `ngspice` on
the path (brew install ngspice).

  uv run scripts/overdrive_circuit.py            all the tables but `wiring`
  uv run scripts/overdrive_circuit.py NAME...    only these: chip, rest, chips, loud, doubts, tested; `chips_ts`, `chips_sd`, `doubts_ts` and `doubts_sd` are halves
  uv run scripts/overdrive_circuit.py wiring     whether the circuit that the solver plays has the same parts at the same places as this one, and the same gains
"""
import resource, sys
import numpy as np
import spice
from spice import db, run, together

# no run of ngspice here needs a tenth of these seconds of a processor: one that does hangs
resource.setrlimit(resource.RLIMIT_CPU, (120, 120))

VERSIONS = ["ts808", "ts9", "sd1"]
# Each part by its number in kanengomibako's trace of a TS9. The SD-1 has 10 nF beside R10, which it calls C6, and two diodes where the output goes up
PARTS = dict(
    C1=("22n", "22n", "47n"), R1=("1k", "1k", "10k"), R2=("510k", "510k", "470k"), R3=("10k",) * 3,
    C2=("1u", "1u", "18n"), R5=("10k", "10k", "100k"), R4=("4.7k",) * 3, C3=("47n",) * 3, C4=("51p", "51p", None), R6=("51k", "51k", "33k"),
    R7=("1k", "1k", "10k"), C5=(".22u", ".22u", "18n"), R9=("10k", "10k", None), C6=(".22u", ".22u", "27n"), R8=("220", "220", "470"),
    R10=("1k", "1k", "10k"), CB=(None, None, "10n"), C7=("1u",) * 3, R11=("1k", "1k", "4.7k"),
    R17=("510k", "510k", None), RS=(None, None, "22k"), C8=("100n", "100n", "47n"), R12=("510k", "510k", "1meg"), R13=("10k",) * 3,
    R14=("100", "470", "1k"), C9=("10u", "10u", "1u"), R15=("10k", "100k", "100k"), UP=("1", "1", "2"), DIV=("10k", "10k", "33k"),
)
POTS = [(500e3, 20e3, 100e3)] * 2 + [(1e6, 20e3, 10e3)]
HALF = 4.5

# One half of a 4558, from the equivalent circuit in the data sheet of the NJM4558, which gives no values. A pair that shares 10 uA and 10 pF beside the second stage are what its
# gain-bandwidth of 3 MHz and its speed of 1 V/us ask for, both at once.
CHIP = """
.model {x}n npn(IS=5e-16 BF=200 BR=2 VAF=100 TF=0.4n CJE=1p CJC=0.5p)
.model {x}p pnp(IS=2e-16 BF=190 BR=4 VAF=50 TF=5n CJE=0.3p CJC=0.5p)
.model {x}d d(IS=5e-16)
I{x}b {x}pb {vn} 200u
Q{x}m {x}pb {x}pb {vp} {x}p 4
R{x}t {vp} {x}t1 3.9k
Q{x}t {x}tail {x}pb {x}t1 {x}p
Q{x}1 {x}a {im} {x}tail {x}p
Q{x}2 {x}b {ip} {x}tail {x}p
Q{x}3 {x}a {x}a {x}e3 {x}n
Q{x}4 {x}b {x}a {x}e4 {x}n
R{x}3 {x}e3 {vn} 5k
R{x}4 {x}e4 {vn} 5k
Q{x}5 {vp} {x}b {x}e5 {x}n
R{x}5 {x}e5 {vn} 50k
Q{x}6 {x}low {x}e5 {vn} {x}n 4
C{x} {x}b {x}low {farads}
D{x} {x}b {x}low {x}d
Q{x}7 {x}hi {x}pb {vp} {x}p 8
Q{x}8 {x}hi {x}hi {x}mid {x}n
Q{x}9 {x}hi {x}mid {x}low {x}n
R{x}9 {x}mid {x}low 10k
Q{x}10 {vp} {x}hi {x}o1 {x}n 4
Q{x}11 {vn} {x}low {x}o2 {x}p 4
R{x}10 {x}o1 {x}o 25
R{x}11 {x}o2 {x}o 25
R{x}12 {x}o {out} 50
"""
# Without transistors: a pair that charges 10 pF, whose volts stop short of the supply
LIMITED = """
B{x} 0 {x}i I={amperes}*tanh((V({ip})-V({im}))/{volts})
C{x} {x}i 0 10p ic={half}
R{x} {x}i 0 {leak}
B{x}l {x}i 0 I={amperes}*(max(0,1+(V({x}i)/{high}-1)/0.02)^2-max(0,1+((9-V({x}i))/(9-{low})-1)/0.02)^2)
B{x}o {out} 0 V=V({x}i)
"""
# As the solver has it: the same gain for a small sound as for a loud one
STRAIGHT = """
G{x} 0 {x}i {ip} {im} {siemens}
C{x} {x}i 0 10p ic={half}
R{x} {x}i {x}h {leak}
V{x}h {x}h 0 {half}
E{x} {out} 0 {x}i 0 1
"""
PERFECT = "E{x} {out} 0 {ip} {im} 1e6\n"
# What each input gives off: the data sheet's usual 25 nA. The chip with transistors takes it by itself
DRAWS = "I{x}p 0 {ip} {draws}\nI{x}m 0 {im} {draws}\n"
STOPS = (1.4, 8.2)
def amplifier(kind, x, ip, im, out, vp="vcc", vn="0", farads="10p", hertz=3e6, slew=1e6, low=STOPS[0], high=STOPS[1], leak=5e8, draws=25e-9):
    amperes = slew * 10e-12
    siemens = 2 * np.pi * hertz * 10e-12
    text = dict(whole=CHIP, limited=LIMITED, straight=STRAIGHT, perfect=PERFECT)[kind] + (DRAWS if kind != "whole" and draws else "")
    return text.format(x=x, ip=ip, im=im, out=out, vp=vp, vn=vn, farads=farads, half=HALF, low=low, high=high, leak=leak, amperes=amperes, volts=amperes / siemens, siemens=siemens, draws=draws)

def ohms(version, drive, tone, level):
    """What the pots' positions are, from 0 to 1, in shares of their ohms: DRIVE an audio taper in the Tube Screamers and linear in the SD-1, TONE two audio tapers back to back, LEVEL linear."""
    taper = lambda x: (32.1 ** x - 1) / 31.1
    middle = 0.5 * taper(2 * tone) if tone < .5 else 1 - 0.5 * taper(2 - 2 * tone)
    return [drive if version == 2 else taper(drive), middle, level]

def net(source="AC 1", version=0, drive=0.5, tone=0.5, level=1.0, chip="straight", chip2="perfect", gain=300, early="VAF=100", caps="CJE=5p CJC=3p TF=0.5n", diode="CJO=4p TT=5n RS=0.568",
        IS="2.52n", N=1.752, supply=9, bias="47u", load=None, fast={}, shares=None, **parts):
    """`shares`: of the pots' ohms, in place of the knobs. `bias`: farads at the half supply, or None for a steady one. `load`: what is plugged in. `fast`: arguments of `amplifier`."""
    version = int(version)
    p = {name: values[version] for name, values in PARTS.items()} | parts
    d, t, l = (min(max(float(x), 1e-4), 1 - 1e-4) for x in (shares or ohms(version, drive, tone, level)))
    pots = POTS[version]
    lines = [f"* the tube screamer, {VERSIONS[version]}", ".options temp=26.826 tnom=26.826", f".model q npn(IS=1e-14 BF={gain} BR=4 {early} {caps})",
             f".model du d(IS={IS} N={float(p['UP']) * N} {diode if p['UP'] == '1' or not diode else 'CJO=2p TT=5n RS=1.136'})", f".model dd d(IS={IS} N={N} {diode})", f"Vs vcc 0 {supply}", f"Vi in 0 DC 0 {source}"]
    if bias: lines += [f"Rh1 vcc h {p['DIV']}", f"Rh2 h 0 {p['DIV']}", f"Ch h 0 {bias} ic={HALF}"]
    else: lines += [f"Vh h 0 {HALF}"]
    def two(name, a, b, value, start=None):
        if p.get(name): lines.append(f"{name} {a} {b} {p[name]}" + (f" ic={start}" if start is not None else ""))
    two("C1", "in", "a", 0); two("R1", "a", "b1", 0); two("R2", "b1", "h", 0)
    lines.append("Q1 vcc b1 e1 q")
    two("R3", "e1", "0", 0); two("C2", "e1", "p1", 0); two("R5", "p1", "h", 0)
    two("R4", "h", "g", 0); two("C3", "g", "m1", 0); two("C4", "m1", "o1", 0); two("R6", "m1", "r", 0)
    lines.append(f"RVd r o1 {pots[0] * d}")
    lines += ["D1 o1 m1 du", "D2 m1 o1 dd"]
    lines.append(amplifier(chip, "x", "p1", "m1", "o1", **fast))
    two("R7", "o1", "p2", 0); two("C5", "p2", "h" if version == 2 else "0", 0); two("R9", "p2", "h", 0)
    lines += [f"RVt1 p2 w {pots[1] * t}", f"RVt2 w m2 {pots[1] * (1 - t)}"]
    two("C6", "w", "w2", 0); two("R8", "w2", "0", 0); two("R10", "m2", "o2", 0); two("CB", "m2", "o2", 0)
    lines.append(amplifier(chip2 or chip, "y", "p2", "m2", "o2", **fast))
    two("C7", "o2", "v1", 0); two("R11", "v1", "v2", 0)
    lines += [f"RVl1 v2 v3 {pots[2] * (1 - l)}", f"RVl2 v3 h {pots[2] * l}"]
    two("R17", "v3", "h", 0)
    if p["RS"]: two("RS", "v3", "v4", 0); two("C8", "v4", "b3", 0)
    else: two("C8", "v3", "b3", 0)
    two("R12", "b3", "h", 0)
    lines.append("Q3 vcc b3 e3 q")
    two("R13", "e3", "0", 0); two("R14", "e3", "s", 0); two("C9", "s", "o", 0); two("R15", "o", "0", 0)
    if load: lines.append(f"RL o 0 {load}")
    return "\n".join(l for l in lines if l) + "\n"

HERTZ = (30, 100, 300, 1000, 3000, 8000)
def gains(hertz=HERTZ, **k):
    got = run(net(**k), "ac dec 100 10 20k", "vdb(o)")
    return np.interp(np.log(hertz), np.log(got[:, 0]), got[:, 1])
def till(net, step, end, start, at):
    """The wave up to `end`. ngspice can give up on the way and say that all went well."""
    d = run(net, f"tran {step} {end} {start} {step}", at)
    if d[-1, 0] < end - 2 * step: sys.exit(f"ngspice stopped at {d[-1, 0]} s of {end}")
    return d
def tone(volts, hz, turns=8, wait=None, steps=300, count=7, at="v(o)", **changed):
    """Volts of the first harmonics that a sine of so many volts peak comes out with. The waiting is for the volts that the clipping moves."""
    if wait is None: wait = .25 if hz < 300 else .1
    step, wait = 1 / hz / steps, np.ceil(wait * hz) / hz
    d = till(net(source=f"SIN(0 {volts} {hz})", **changed), step, wait + turns / hz, wait, at)
    x = d[0, 0] + np.arange(8000) / 8000 * turns / hz
    return np.abs(np.fft.rfft(np.interp(x, d[:, 0], d[:, 1])))[[turns * k for k in range(1, count + 1)]] / 4000

def chip():
    """The chip with all its transistors, beside its data sheet."""
    for v in (15, 4.5):
        supply = f".options temp=26.826\nVp p 0 {v}\nVn n 0 {-v}\n"
        loop = supply + "Vi ip 0 DC 0 AC 1\nLf out im 1e6\nCf im 0 1\nRl out 0 2k\n" + amplifier("whole", "x", "ip", "im", "out", "p", "n")
        got = run("* open loop\n" + loop, "ac dec 20 1 10meg", "vdb(out)")
        at = lambda hz: np.interp(np.log(hz), np.log(got[:, 0]), got[:, 1])
        print(f"+-{v} V, dB at 1 Hz, 100, 10 k, 100 k: {at(1):.0f} {at(100):.0f} {at(1e4):.0f} {at(1e5):.0f}; once at {np.exp(np.interp(0, -got[:, 1], np.log(got[:, 0]))) / 1e6:.2f} MHz")
        step = supply + f"Vi ip 0 PULSE({-v / 3} {v / 3} 5u 1n 1n 20u 60u)\nRl out 0 2k\n" + amplifier("whole", "x", "ip", "out", "out", "p", "n")
        w = till("* steps\n" + step, 1e-8, 5e-5, 0, "v(out)")
        def slope(a, b):
            part = w[(w[:, 0] > a) & (w[:, 0] < b)]; inner = np.abs(part[:, 1]) < v / 6
            return np.abs(np.polyfit(part[inner, 0], part[inner, 1], 1)[0]) / 1e6
        print(f"  V/us up {slope(5e-6, 24e-6):.2f}, down {slope(25.1e-6, 45e-6):.2f}")
        for load in ("10k", "2k"):
            swing = supply + f"Vi ip 0 0\nR1 im 0 10k\nR2 im out 90k\nRl out 0 {load}\n" + amplifier("whole", "x", "ip", "im", "out", "p", "n")
            w = run("* swing\n" + swing, f"dc Vi {-v / 5} {v / 5} {v / 50}", "v(out)")
            print(f"  with {load} its output goes from {w[:, 1].min():.2f} to {w[:, 1].max():.2f} V")

def rest():
    names = ["b1", "e1", "p1", "o1", "o2", "b3", "e3"]
    for i, name in enumerate(VERSIONS):
        for c in ("whole", "straight"): print(f"{name}, {c} chip, volts at rest:", " ".join(f"{n} {x:.3f}" for n, x in zip(names, run(net(version=i, chip=c), "op", " ".join(f"v({n})" for n in names))[0][1:])))
        for k in (0, .5, 1):
            grid = np.geomspace(20, 2e4, 600); y = gains(grid, version=i, drive=k)
            print(f"  DRIVE {k}, TONE half: most {y.max():.1f} dB at {grid[y.argmax()]:.0f} Hz;", " ".join(f"{x:.1f}" for x in gains(version=i, drive=k)), f"at {HERTZ} Hz")

LOUD = [(110, .1), (110, 1), (440, .03), (440, .3), (1000, .1), (1000, 1), (3000, .1), (3000, 1)]
def beside(usual, others, of=LOUD, **knobs):
    """What each change makes of small sounds and of tones."""
    jobs = [k for k in (usual, *others.values())]
    small = together(lambda k: gains(**knobs, **k), [(k,) for k in jobs])
    loud = np.array(together(lambda k, hz, v: tone(v, hz, **knobs, **k), [(k, hz, v) for k in jobs for hz, v in of])).reshape(len(jobs), len(of), -1)
    for name, g, h in zip(others, small[1:], loud[1:]):
        a, b = (db(x[:, 1:5] / x[:, :1]) for x in (h, loud[0]))
        near = np.maximum(a, b) > -60
        rms = lambda which: np.sqrt(((a - b)[:, which][near[:, which]] ** 2).mean()) if near[:, which].any() else 0
        print(f"  {name}: small {' '.join(f'{x:+.2f}' for x in g - small[0])}; first {' '.join(f'{x:+.2f}' for x in db(h[:, 0] / loud[0][:, 0]))}; odd {rms([1, 3]):.2f}, even {rms([0, 2]):.2f}, loudest even {a[:, [0, 2]].max():.0f} against {b[:, [0, 2]].max():.0f}", flush=True)
def chips(which=(0, 2)):
    print(f"dB more than with all transistors: small sounds at {HERTZ} Hz; the first harmonic of tones of {LOUD} (Hz, V); harmonics 3 and 5 against the first, dB rms, and 2 and 4, where within 60 dB")
    for i in which:
        print(f"{VERSIONS[i]}, DRIVE 1, TONE 1", flush=True)
        beside(dict(chip="whole", chip2="whole"), {"limited, both": dict(chip="limited", chip2="limited"), "straight, then perfect (ours)": {}, "the same without what the inputs draw": dict(fast=dict(draws=0)),
                                    "perfect": dict(chip="perfect"), "straight, a quarter as fast": dict(fast=dict(hertz=.75e6)), "limited, a quarter of the slew rate": dict(chip="limited", fast=dict(slew=.25e6))}, version=i, drive=1, tone=1)
def chips_ts(): chips((0,))
def chips_sd(): chips((2,))
def loud():
    """How loud it can get before the chip and the first transistor run out of supply."""
    of = [(440, 1.5), (440, 2), (440, 3), (3000, 2)]
    for i in (0, 2):
        print(f"{VERSIONS[i]}: ours against the whole chip, tones of {of}")
        beside(dict(chip="whole", chip2="whole"), {"limited, both": dict(chip="limited", chip2="limited"), "straight": {}}, of, version=i, drive=1, tone=1)
def doubts(which=(0, 1, 2)):
    of = [(110, .3), (440, .03), (1000, .3), (3000, .3)]
    print(f"dB more than usual, as in `chips`, tones of {of}")
    for i in which:
        print(VERSIONS[i], flush=True)
        beside({}, {"transistors' gain 150": dict(gain=150), "600": dict(gain=600), "without the transistors' capacitances and Early effect": dict(early="", caps=""), "without the diodes' capacitances": dict(diode=""), "half the supply steady": dict(bias=None), "9.6 V": dict(supply=9.6), "C1 20 n": dict(C1="20n"),
                    "the inputs draw 80 nA": dict(fast=dict(draws=80e-9)), "none": dict(fast=dict(draws=0)), "without R17": dict(R17=None), "C9 1 u": dict(C9="1u"), "into 10 k": dict(load="10k"),
                    "diodes IS 4.35 n N 1.906": dict(IS="4.35n", N=1.906)} | ({"C4 47 p": dict(C4="47p"), "R1 1.22 k": dict(R1="1.22k"), "ts9": dict(version=1)} if i == 0 else {}), of, **(dict(drive=.7) | dict(version=i) if i else dict(drive=.7)))
def doubts_ts(): doubts((0,))
def doubts_sd(): doubts((2,))

def tested():
    """The rows that `overdrive_tests.rs` holds the solver to."""
    knobs = [(i, d, t, l) for i in range(3) for d, t, l in ((0, 1, 1), (.5, .5, .5), (1, 0, 1))]
    for (i, d, t, l), g in zip(knobs, together(lambda i, d, t, l: gains(version=i, drive=d, tone=t, level=l), knobs)): print(f"        ({i}, {d:.1f}, {t:.1f}, {l:.1f}, {[round(float(x), 2) for x in g]}),")
    rows = [(i, d, t, hz, v) for i in range(3) for d, t, hz, v in ((0, 1, 440, .3), (.5, .5, 110, .3), (.5, 1, 1000, .1), (1, 1, 440, .03), (1, 1, 1000, 1), (1, .5, 3000, .3), (1, 1, 5000, 1))]
    for (i, d, t, hz, v), y in zip(rows, together(lambda i, d, t, hz, v: tone(v, hz, wait=.4, version=i, drive=d, tone=t), rows)):
        print(f"        ({i}, {d:.1f}, {t:.1f}, {hz:.1f}, {v:.2f}, [{y[0]:.4f}, {', '.join(f'{db(x / y[0]):.1f}' for x in y[1:5])}]),")

def wiring():
    for i, name in enumerate(VERSIONS):
        print(name)
        mine = spice.ours("synth-dsp", f"fx::overdrive::tests::netlist_{i}")
        spice.compare(net(version=i), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in", "vcc"))

# for `scripts/fxmatch.py`
UNIT = spice.Unit(net=net, out="v(o)", settings={f"{name}{end}": dict(version=i, drive=d, tone=.5) for i, name in enumerate(VERSIONS) for end, d in (("", .5), ("-full", 1))},
                  plays=("synth-dsp", "fx::overdrive::tests::plays"), alike={}, rate=192e3, volts=(.01, .03, .1, .3, 1))

if __name__ == "__main__":
    for name in sys.argv[1:] or ["chip", "rest", "chips", "loud", "doubts", "tested"]: globals()[name]()
