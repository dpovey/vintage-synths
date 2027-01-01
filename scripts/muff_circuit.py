# /// script
# dependencies = ["numpy"]
# ///
"""The Big Muff's whole sound path in ngspice, in four versions, and the circuit in `crates/synth-dsp/src/fx/muff_circuit.rs` against it.
notes/fuzz-eh70.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/muff_circuit.py            all the tables but `wiring`
  uv run scripts/muff_circuit.py NAME...    only these: rest, doubts, tested
  uv run scripts/muff_circuit.py wiring     whether the circuit that the solver plays has the same parts at the same places as this one, and the same gains
"""
import sys
import numpy as np
import spice
from spice import db, run, together

VERSIONS = ["triangle", "rams head", "late 1970s", "green russian"]
# Each part by the number that it has on the original's board, where the transistors count from the output back: Q4 is the input's, Q3 and Q2 clip, Q1 recovers.
PARTS = dict(
    R2=("33k", "39k", "39k", "39k"), C1=(".1u", "10u", "10u", ".1u"), R14=("82k", "47k", "47k", "100k"), R9=("390k", "470k", "470k", "470k"),
    C10=("560p", "560p", "470p", "470p"), R13=("22k", "10k", "15k", "12k"), R22=("82", "120", "100", "390"),
    C4=(".1u", ".1u", "1u", ".1u"), R23=("820", "1k", "1k", "1k"),
    C5=(".1u",) * 4, R19=("8.2k", "10k", "10k", "10k"), R20=("82k", "100k", "100k", "100k"), R17=("390k", "470k", "470k", "470k"),
    C12=("560p", "560p", "470p", "470p"), C6=(".05u", "1u", "1u", ".047u"), R18=("12k", "10k", "15k", "12k"), R21=("150", "150", "150", "390"),
    C13=(".1u",) * 4, R12=("8.2k", "10k", "10k", "10k"), R16=("82k", "100k", "100k", "100k"), R15=("390k", "470k", "470k", "470k"),
    C11=("560p", "560p", "470p", "470p"), C7=(".05u", "1u", "1u", ".047u"), R11=("22k", "15k", "15k", "12k"), R10=("82", "150", "150", "390"),
    C9=("4n", "3.9n", "4n", "3.9n"), R5=("39k", "22k", "22k", "22k"), R8=("39k", "39k", "39k", "20k"), C8=("10n",) * 4,
    C3=(".1u",) * 4, R7=("390k", "430k", "430k", "470k"), R3=("100k",) * 4, R6=("12k", "15k", "15k", "10k"), R4=("2.7k", "3.3k", "3.3k", "2.7k"),
    C2=(".1u", "1u", ".1u", ".1u"),
)
def net(source="AC 1", version=0, sustain=0.5, tone=0.5, gain=600, early="VAF=62", caps="CJE=5p CJC=4p TF=0.8n", diode="CJO=4p TT=20n RS=0.568", ohms=0, supply=9, **parts):
    """To the live end of the volume pot. The knobs are shares of linear pots. `gain`, `early`, `caps`: of the transistors; `ohms`: of what plays into it; `parts`: other values, by name."""
    p = {name: values[int(version)] for name, values in PARTS.items()} | parts
    share = lambda x: 1e5 * min(max(x, 1e-4), 1 - 1e-4)
    return f"""* the big muff
.options temp=26.826 tnom=26.826
.model q npn(IS=5.9e-15 BF={gain} BR=1.3 {early} {caps})
.model d d(IS=2.52n N=1.752 {diode})
Vs vcc 0 {supply}
Vi in 0 DC 0 {source}
{f"Rs in jack {ohms}" if ohms else ""}
R2 {"jack" if ohms else "in"} a {p['R2']}
C1 a b4 {p['C1']}
R14 b4 0 {p['R14']}
R9 b4 c4 {p['R9']}
C10 b4 c4 {p['C10']}
R13 vcc c4 {p['R13']}
Q4 c4 b4 e4 q
R22 e4 0 {p['R22']}
C4 c4 s1 {p['C4']}
Rs1 s1 s2 {share(1 - sustain)}
Rs2 s2 s3 {share(sustain)}
R23 s3 0 {p['R23']}
C5 s2 f {p['C5']}
R19 f b3 {p['R19']}
R20 b3 0 {p['R20']}
R17 b3 c3 {p['R17']}
C12 b3 c3 {p['C12']}
C6 b3 g3 {p['C6']}
D4 g3 c3 d
D3 c3 g3 d
R18 vcc c3 {p['R18']}
Q3 c3 b3 e3 q
R21 e3 0 {p['R21']}
C13 c3 h {p['C13']}
R12 h b2 {p['R12']}
R16 b2 0 {p['R16']}
R15 b2 c2 {p['R15']}
C11 b2 c2 {p['C11']}
C7 b2 g2 {p['C7']}
D2 g2 c2 d
D1 c2 g2 d
R11 vcc c2 {p['R11']}
Q2 c2 b2 e2 q
R10 e2 0 {p['R10']}
C9 c2 hi {p['C9']}
R5 hi 0 {p['R5']}
R8 c2 lo {p['R8']}
C8 lo 0 {p['C8']}
Rt1 hi t {share(1 - tone)}
Rt2 t lo {share(tone)}
C3 t b1 {p['C3']}
R7 vcc b1 {p['R7']}
R3 b1 0 {p['R3']}
R6 vcc c1 {p['R6']}
Q1 c1 b1 e1 q
R4 e1 0 {p['R4']}
C2 c1 o {p['C2']}
Rv o 0 100k
"""
# what gives ngspice the models that ours has
ALIKE = dict(early="", caps="", diode="")
HERTZ = (30, 100, 300, 1000, 3000, 8000)
def gains(hertz=HERTZ, **k):
    got = run(net(**k), "ac dec 100 10 20k", "vdb(o)")
    return np.interp(np.log(hertz), np.log(got[:, 0]), got[:, 1])
def tone(volts, hz, turns=12, wait=1.0, steps=600, count=7, **changed):
    """Volts of the first harmonics that a sine of so many volts peak comes out with."""
    step = 1 / hz / steps
    d = run(net(source=f"SIN(0 {volts} {hz})", **changed), f"tran {step} {wait + turns / hz} {wait} {step}", "v(o)")
    at = d[0, 0] + np.arange(12000) / 12000 * turns / hz
    return np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * k for k in range(1, count + 1)]] / 6000

def rest():
    print("volts at rest: collector, base and emitter of Q4, Q3, Q2 and Q1")
    names = [x + n for n in "4321" for x in "cbe"]
    for i, name in enumerate(VERSIONS): print(f"  {name}:", " ".join(f"{x:.2f}" for x in run(net(version=i), "op", " ".join(f"v({n})" for n in names))[0][1:]))
    print("most that a small sound is amplified, dB, with SUSTAIN at 0, half and full, TONE at half")
    for i, name in enumerate(VERSIONS):
        for s in (0, .5, 1):
            y = gains(np.geomspace(20, 2e4, 400), version=i, sustain=s)
            print(f"  {name}, {s}: {y.max():.1f} at {np.geomspace(20, 2e4, 400)[y.argmax()]:.0f} Hz;", " ".join(f"{x:.1f}" for x in gains(version=i, sustain=s)), f"at {HERTZ} Hz")

LOUD = [(110, .03), (110, .3), (1000, .003), (1000, .1), (1000, 1), (2500, .3)]
def doubts():
    """What each doubtful value changes: gains, and harmonics of tones."""
    tries = {f"{name}: {what}": (i, k) for i, name in enumerate(VERSIONS) for what, k in {
        "gain 300": dict(gain=300), "gain 1100": dict(gain=1100), "no Early effect": dict(early=""), "no capacitances": dict(caps="", diode=""), "as ours": ALIKE,
        "a guitar's 10 k before it": dict(ohms=1e4), "8 V": dict(supply=8)}.items()}
    tries |= {"triangle: C6, C7 47 n, C9 3.9 n": (0, dict(C6="47n", C7="47n", C9="3.9n")), "rams head: C6 0.1 u, as the redraw": (1, dict(C6=".1u")), "rams head: C1 1 u": (1, dict(C1="1u")),
              "late: C1 1 u": (2, dict(C1="1u")), "late: 10 k collectors, as ElectroSmash": (2, dict(R13="10k", R18="10k", R11="10k", C1="1u")),
              "late: the redraw's": (2, dict(C1=".1u", R14="100k", C10="500p", C5="1u", R19="8.2k", C12="500p", C6=".1u", R21="100", C13="1u", R12="8.2k", C11="500p", C7=".1u", R10="100", R5="100k", R7="390k", R6="10k", R4="2.2k", C9="3.9n")),
              "green: R4 2 k, as the redraw": (3, dict(R4="2k")), "green: 500 p": (3, dict(C10="500p", C12="500p", C11="500p"))}
    def one(i, k): return gains(version=i, **k), np.array([tone(v, hz, version=i, **k) for hz, v in LOUD])
    usual = together(one, [(i, {}) for i in range(4)])
    print(f"dB more than usual: small sounds at {HERTZ} Hz; then the first harmonic of tones of {LOUD} (Hz, V); then harmonics 3 and 5 against the first, dB rms, and 2 and 4 where within 60 dB")
    for (name, (i, _)), (g, h) in zip(tries.items(), together(one, list(tries.values()))):
        g0, h0 = usual[i]
        a, b = (db(x[:, 1:5] / x[:, :1]) for x in (h, h0))
        near = np.maximum(a, b) > -60
        rms = lambda which: np.sqrt(((a - b)[:, which][near[:, which]] ** 2).mean())
        print(f"  {name}: {' '.join(f'{x:+.2f}' for x in g - g0)}; {' '.join(f'{x:+.2f}' for x in db(h[:, 0] / h0[:, 0]))}; odd {rms([1, 3]):.2f}, even {rms([0, 2]):.2f}")

def tested():
    """The rows that `muff_tests.rs` holds the solver to, with the models that it has."""
    knobs = [(i, s, t) for i in range(4) for s, t in ((0, 1), (.5, .5), (1, 0))]
    for (i, s, t), g in zip(knobs, together(lambda i, s, t: gains(version=i, sustain=s, tone=t, **ALIKE), knobs)): print(f"  ({i}, {s:.1f}, {t:.1f}, {[round(float(x), 2) for x in g]}),")
    rows = [(i, s, hz, v) for i in range(4) for s, hz, v in ((0, 1000, .3), (.5, 110, .3), (.5, 1000, .01), (1, 110, .03), (1, 1000, .1), (1, 1000, 1), (1, 2500, .3))]
    for (i, s, hz, v), y in zip(rows, together(lambda i, s, hz, v: tone(v, hz, wait=1.0, steps=500, version=i, sustain=s, **ALIKE), rows)):
        print(f"  ({i}, {s:.1f}, {hz:.1f}, {v}, [{y[0]:.4f}, {', '.join(f'{db(x / y[0]):.1f}' for x in y[1:5])}]),")

def wiring():
    for i, name in enumerate(VERSIONS):
        print(name)
        mine = spice.ours("synth-dsp", f"fx::muff::tests::netlist_{i}")
        spice.compare(net(version=i, **ALIKE), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in", "vcc"))

# for `scripts/fxmatch.py`
UNIT = spice.Unit(net=net, out="v(o)", settings={f"{name.split()[0]}{end}": dict(version=i, sustain=s, tone=.5) for i, name in enumerate(VERSIONS) for end, s in (("", .5), ("-full", 1))},
                  plays=("synth-dsp", "fx::muff::tests::plays"), alike=ALIKE, rate=192e3, volts=(.003, .01, .03, .1, .3, 1))

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "doubts", "tested"]: globals()[name]()
