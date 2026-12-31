# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""The Deluxe Electric Mistress in ngspice: its sound path round a delay that stands for the chip, and what moves the clock. notes/flange-eh78.md has the sources. Needs `ngspice`
on the path (brew install ngspice).

  uv run scripts/mistress_circuit.py            all the tables but `wiring`
  uv run scripts/mistress_circuit.py NAME...    only these: aligned, tested, sweep, clock, wiring
"""
import sys
import numpy as np
import spice
spice.SECONDS = 180
from spice import db, run, together

# the chip's output, from its data sheet's curve of gain by load: 0.66 times into 1 k, 1.15 into 10 k, 1.25 into 20 k
CHIP_GAIN, CHIP_OHMS = 1.254, 900
# where its curve ends, fitted to its distortion in that data sheet
WINDOW = 1.886
# where the trimmers stand after the maker's alignment: `aligned` finds them
GAIN_TRIM, FEEDBACK_TRIM = 7.7e3, 18e3

def net(color=0.0, delay=2.44e-3, wet=1, c6=500e-12, gain=GAIN_TRIM, feedback=FEEDBACK_TRIM, hertz=(1e6, 3e6), source="AC 1", bends=False, breaks=1e9):
    """`color`: how far up its knob is, 0 to 1. `delay` in seconds. `hertz`: how fast the 741 and the 4558 are. The volts of the bias are left out. `bends`:
    with the chip's curve, which clips at 1.886 V; without it nothing here bends.
    `breaks`: from how sharp a bend on the line gets a step of its own. By ngspice's default, 1, each step made more of them, and two of ten tones never ended; the largest step is small enough without."""
    amp = lambda name, plus, minus, out, f: f"""G{name} 0 {name}x {plus} {minus} 1
R{name} {name}x 0 200k
C{name} {name}x 0 {1 / (2 * np.pi * f)}
E{name} {out} 0 {name}x 0 1"""
    top = max((1 - color) * 10e3, .01)
    chip = f"Bin 0 t1 I = ({WINDOW}*(v(x3)-v(x3)^3/3))/1000\nBx x3 0 V = max(-1,min(1,v(o2)/{WINDOW}))" if bends else "Bin 0 t1 I = v(o2)/1000"
    return f"""* what the sound goes through
Vin in 0 DC 0 {source}
R1 in 0 120k
C1 in a 27n
R2 a m1 390k
R3 m1 o1 390k
{amp("one", "p1", "m1", "o1", hertz[0])}
C2 o1 b 33n
R8 b m2 100k
R10 m2 o2 100k
C5 m2 o2 56p
R9 p2 0 100k
R11 p2 c 240k
C6 c o2 {c6}
{amp("two", "p2", "m2", "o2", hertz[1])}
{chip}
Rin t1 0 1000
Tline t1 0 t2 0 Z0=1000 TD={delay} REL={breaks} ABS={breaks}
Rend t2 0 1000
Echip chip 0 t2 0 {2 * CHIP_GAIN * wet}
Rchip chip w {CHIP_OHMS + 500}
R13 w 0 {gain}
R14 w m3 160k
R15 w p3 47k
C7 p3 0 4.7u
C18 o2 d 100n
R40 d m3 160k
R16 m3 o 100k
R17 m3 e 68k
C8 e o 1n
C9 m3 o 180p
{amp("three", "p3", "m3", "o", hertz[1])}
R39 o f 68k
C3 o f 33n
R5 f g {feedback}
Rtop g p1 {top}
Rbottom p1 h {max(color * 10e3, .01)}
C19 h 0 33u
C10 o out 4.7u
R18 out 0 47k"""

def level(hz, node="o", **knobs): return run(net(**knobs), f"ac lin 1 {hz} {hz}", f"vm({node})")[0][1]

def aligned():
    """The maker's alignment of March 1979, step by step."""
    print("COLOR down. From the 741 to the wiper of the balance trimmer, and from the jack to the output, dry alone:")
    for c6 in (300e-12, 500e-12):
        rows = [(level(hz, "w", c6=c6) / level(hz, "o1", c6=c6), level(hz, "o", c6=c6, wet=0)) for hz in (200, 1000, 3000, 6000, 10000)]
        print(f"  C6 {c6 * 1e12:.0f} p: at 200, 1000, 3000, 6000, 10000 Hz to the wiper " + ", ".join(f"{a:.2f}" for a, _ in rows) + "; dry at the output " + ", ".join(f"{b:.2f}" for _, b in rows))
    print("  the sheet: 1.0 at 200 Hz, 'almost x2 (about 0.9 V from 0.5)' at 3 kHz, and the output stays about 0.5 from 0.5")
    for gain in (3e3, 5e3, 5.5e3, 6e3, 1e4): print(f"  gain trimmer {gain / 1e3:g} k: {level(200, 'w', gain=gain) / level(200, 'o1', gain=gain):.3f} at 200 Hz")
    print("COLOR up, 400 Hz: the most over RANGE that comes out for 1 in; the sheet has 0.70 V from 0.20, 3.5 times")
    delays = np.arange(4.0e-3, 5.6e-3, .05e-3)
    for r in (1, 10e3, 15e3, 20e3, 25e3, 30e3, 50e3, 100e3):
        x = together(lambda d: level(400, color=1, feedback=r, delay=d), [(d,) for d in delays])
        print(f"  feedback trimmer {r / 1e3:5.1f} k: {max(x):5.2f} at {delays[int(np.argmax(x))] * 1e3:.2f} ms")


def tone(volts, hz, turns=20, wait=1.2, steps=400, count=5, **knobs):
    """Volts of the first harmonics that a sine of so many volts peak comes out with."""
    step = 1 / hz / steps
    d = run(net(source=f"SIN(0 {volts} {hz})", bends=True, hertz=IDEAL, **knobs), f"tran {step} {wait + turns / hz} {wait} {step}", "v(out)")
    at = d[0, 0] + np.arange(16000) / 16000 * turns / hz
    return np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * k for k in range(1, count + 1)]] / 8000

# the solver has ideal amplifiers
IDEAL = (1e9, 1e9)
def tested():
    """The rows that `flange_tests.rs` holds ours to: gains in dB by COLOR and delay, then harmonics."""
    hz = (50, 100, 205, 410, 1000, 3000, 8000, 15000)
    for color, delay in ((0, 2.44e-3), (.5, 2.44e-3), (1, 2.44e-3), (1, .16e-3), (.6, 7.3e-3)):
        row = lambda f: [round(float(db(level(x, "out", color=color, delay=delay, hertz=f))), 2) for x in hz]
        print(f"  ({color}, {delay}, {row(IDEAL)}), // {row((1e6, 3e6))} with a 741 and 4558s")
    rows = [(c, d, f, v) for c, d in ((0, 2.44e-3), (1, 1e-3)) for f, v in ((110, .3), (110, 1), (410, 1), (1000, .3), (1000, 1))]
    for (c, d, f, v), y in zip(rows, together(lambda c, d, f, v: tone(v, f, color=c, delay=d), rows)):
        print(f"  ({c}, {d}, {f}, {v}, [{y[0]:.4f}, {', '.join(f'{db(x / y[0]):.1f}' for x in y[1:])}]),")

def wiring():
    mine = spice.ours("synth-dsp", "fx::flange::tests::netlist")
    print("\n".join(spice.differences(drawn(), mine, inputs=("in", "chip", "p1"))) or "the same parts at the same places")
def drawn():
    """The drawing for `wiring`: with the chip, its delay and COLOR's wiper taken out, as ours gets them from elsewhere."""
    keep = [l for l in net(color=0).splitlines() if not l.startswith(("Bin", "Rin", "Tline", "Rend", "Echip", "G", "Rone", "Rtwo", "Rthree", "C1one", "Cone", "Ctwo", "Cthree", "E", "Rtop", "Rbottom"))]
    return "\n".join(keep + ["Vchip chip 0 0", "Vwiper p1 0 0", "Rcolor g h 10k"])

# ---- what moves the clock

SUPPLY = 14.4   # 15 V less what about 22 mA lose in 27 ohms
# how far an LM324 goes: 1.3 V from its supply, and 0.65 V from ground once it has to take more than some 50 uA, by its data sheet
HIGH, LOW = SUPPLY - 1.3, .65
def modulator(rate=1.0, range_=1.0, matrix=False, start=6.0):
    """`rate`: ohms left of its pot, as a share of 1 M; `range_`: how far up."""
    lm = lambda name, plus, minus, out: f"""B{name} {name}x 0 V = {HIGH + LOW}/2 + {HIGH - LOW}/2 * tanh(2e4*(v({plus})-v({minus})))
R{name} {name}x {out} 10
C{name} {out} 0 1n"""
    return f"""* a triangle, how much of it, and two filters
Vcc vcc 0 {SUPPLY}
R22 vcc va 3.9k
R23 va vb 2.4k
R24 vb 0 820
{lm("a", "pa", "va", "sq")}
R25 sq pa 30k
R27 pa tri 10k
R26 sq r {max(rate * 1e6, .1)}
R28 r mc 3.9k
C13 mc tri 16.5u
{lm("c", "va", "mc", "tri")}
R29 tri lfo 47k
R30 lfo 0 27k
R31 vb park 10k
Rsel {"park" if matrix else "lfo"} pb 1
{lm("b", "pb", "mb", "cv")}
R32 cv mb {max(range_ * 1e5, .1)}
C15 cv mb 220n
R41 mb ref 22k
Rref ref {"0" if matrix else "vb"} 1
R33 cv ctl 33k
C16 ctl 0 1u
.ic v(tri)={start} v(mc)=6.5"""

def sweep():
    """How far and how fast the control voltage goes. Metzger measured 1.2 to 9.55 V at the slowest, falling for 11.3 s and rising for 12.8; and about 4.6 to 6 V at the fastest."""
    for rate, name, end, step in ((1.0, "slowest", 60, 5e-3), (.1, "R 100 k", 8, 1e-3), (0.0, "fastest", 3, 2e-4)):
        for up in (1.0, .5, 0.0):
            d = run(modulator(rate, up), f"tran {step} {end} 0 {step} uic", "v(ctl) v(sq)")
            t, v, q = d[len(d) // 3:].T
            cross = lambda s: t[1:][(s * (q[1:] - 7) > 0) & (s * (q[:-1] - 7) <= 0)]
            u, w = cross(1), cross(-1)
            falls = np.mean([w[w > x][0] - x for x in u if (w > x).any()]); rises = np.mean([u[u > x][0] - x for x in w if (u > x).any()])
            print(f"  {name:8} RANGE {up:.1f}: {v.min():.3f} to {v.max():.3f} V, falls {falls:.4f} s, rises {rises:.4f} s, {1 / (falls + rises):.4f} Hz")
    for up in (0.0, .5, 1.0): print(f"  FILTER MATRIX, RANGE {up:.1f}: {run(modulator(1, up, True), 'tran 5m 3 0 5m uic', 'v(ctl)')[-1][1]:.3f} V")

def clock(volts=(1.2, 1.4, 1.7, 2.5, 4, 6, 9.19), slow=30e-9, trim=11.22e3, farads=52e-12):
    """The clock's oscillator: a current that charges 47 pF, and a comparator, here `slow` seconds late, that empties them through a diode. 512 stages are 512 of its periods, as a
    flip-flop halves it. Metzger's curve of a real one, read at five places, has 0.55 ms at 1.7 V, 1.27 at 2.5, 2.6 at 4, 3.95 at 5.5 and 5.3 at 7."""
    def one(v):
        d = run(f"""* a relaxation oscillator
Vcc vcc 0 {SUPPLY}
Vc c 0 {v}
.model d4 d(IS=14n N=1.98 RS=.03)
.model d5 d(IS=2.52n N=1.752 RS=.57 CJO=1p TT=4n)
.model q pnp(IS=6.7f BF=250 VAF=45 CJC=3p CJE=6p)
D4 vcc b1 d4
R34 b1 base 62k
R35 base 0 1.2meg
R36 vcc e1 {trim}
R37 e1 e 3.9k
Q1 ramp base e q
C17 ramp 0 {farads}
D5 ramp out d5
Bd x 0 V = tanh(300*(v(ramp)-v(c)))
Rx x y 50
Ty y 0 z 0 Z0=50 TD={slow}
Rz z 0 50
.model sw sw(VT=.5 VH=.3 RON=60 ROFF=1g)
S1 out sat z2 0 sw
Ez z2 0 z 0 2
Vsat sat 0 .2
R38 vcc out 3.3k
Cout out 0 12p
.ic v(ramp)=.5""", "tran 5n 80u 8u 5n uic", "v(out)")
        t, o = d.T
        up = t[1:][(o[1:] > 7) & (o[:-1] <= 7)]
        return np.diff(up).mean() if len(up) > 2 else float("nan")
    T = together(one, [(v,) for v in volts])
    for v, x in zip(volts, T): print(f"  {v:5.2f} V: {x * 1e6:6.3f} us, so a delay of {512 * x * 1e3:.3f} ms and a clock of {.5e-3 / x:.1f} kHz")
    return T

# for `scripts/fxmatch.py`
UNIT = spice.Unit(net=net, out="v(out)", settings={"down": dict(color=0, delay=2.44e-3), "half": dict(color=.5, delay=2.44e-3), "up": dict(color=1, delay=2.44e-3), "short": dict(color=1, delay=.2e-3)},
                  plays=("synth-dsp", "fx::flange::tests::plays"), alike={"bends": True, "hertz": IDEAL}, volts=(.03, .1, .3, 1))

if __name__ == "__main__":
    for name in sys.argv[1:] or ["aligned", "tested", "sweep", "clock"]: print(name); globals()[name]()
