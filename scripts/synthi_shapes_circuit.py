# /// script
# dependencies = ["numpy"]
# ///
"""The wave shapers of the Synthi 100's oscillators (EMS's drawing 32/06, sheets 1 and 2) in ngspice, to hold `plugins/deske71/src/circuits/shapes.rs` against.

ngspice shares no code with ours, only the parts' values and what is assumed about them (notes/deske71.md): the ramp's ends, the transistors' current gains, the diodes and
the select-on-test resistors. The ramp itself is given. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/synthi_shapes_circuit.py            all the tables
  uv run scripts/synthi_shapes_circuit.py NAME...    only these: sines, triangles, further, even
"""
import pathlib, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
import numpy as np

VT = 0.02585
CELSIUS = VT / 8.617333e-5 - 273.15
LOW, HIGH = 0.6, 6.62
# select-on-test, from the SHAPE pins to +12 V, or to -12 V if below 0: the usual values that make the waves most even with the knob in the middle
SOT = 22e3, -18e3

# what either output drives: the log modulator's PR1 (32/15), 10 k and half way, and what hangs on its wiper
LOAD = 7.9e3
# cycles at 1 kHz until C53, which charges through 22 k and 15 k, is at rest: nine times 0.45 s
SETTLED = 4000

MODELS = f""".options temp={CELSIUS:.4f} tnom={CELSIUS:.4f} reltol=1e-6 abstol=1e-13 vntol=1e-7 method=gear maxord=2
.model qn NPN(is=1e-14 bf=200 br=2)
.model qp PNP(is=1e-14 bf=200 br=2)
.model ds D(is=2e-9 n=1.8)
.model dg D(is=1e-6)
vp p 0 12
vm m 0 -12
"""
def pot(knob):
    """The knob's 10 k between the supplies, -1..1."""
    f = (knob + 1) / 2
    return f"rpa p w {10e3 * (1 - f) + 1}\nrpb m w {10e3 * f + 1}\n"

def chosen(ohms, pin):
    return f"rsot {'p' if ohms > 0 else 'm'} {pin} {abs(ohms)}"

def sine(knob, hz, top=True):
    """C62, 100 pF across R207, is left out as it is there: 3 us and 0.2 dB at 10 kHz."""
    return f"""* sine, SHAPE {knob}
{MODELS}{pot(knob)}vs w sh 0
{chosen(SOT[0], 'sh')}
vr ramp 0 pulse({LOW} {HIGH} 0 {(1 - 1e-4) / hz} {1e-4 / hz} 0 {1 / hz})
d30 ramp b69 ds
r185 b69 m 4.7k
r168 p a54 3.3k
c54 a54 0 50u ic=10.5
r198 a54 e69 9.1k
q69 c69 b69 e69 qp
r199 c69 a53 22k
c53 a53 0 50u ic=-3
r167 a53 m 15k
r200 c69 s 15k
r201 s m 82k
r197 sh s 68k
q70 p s e70 qn
q71 b72 b71 e70 qn
r204 b71 0 10k
r202 e70 m 5.6k
r203 p b72 1k
q72 o b72 p qp
r205 o m 2.7k
r207 o s 33k
d34 o x1 ds
d35 x1 x2 ds
d36 x2 x3 ds
d37 x3 s ds
d41 s x3 ds
d40 x3 x2 ds
d39 x2 x1 ds
d38 x1 o ds
r206 o x2 68k
r208 o out 2.7k
r153 out sh 18k
rload out 0 {LOAD}
{"c52 out 0 4.7n" if top else ""}
"""

def triangle(knob, hz, high=HIGH):
    return f"""* triangle, SHAPE {knob}
{MODELS}{pot(knob)}vr ramp 0 pulse({LOW} {high} 0 {(1 - 1e-4) / hz} {1e-4 / hz} 0 {1 / hz})
{chosen(SOT[1], 'w')}
r165 w sh 1k
r163 0 sh 2.7k
r233 p e86 18k
q86 c86 ramp e86 qp
r164 c86 sh 22k
r234 c86 m 82k
r235 p c87 470
q87 c87 c86 e87 qn
r236 e87 m 2.7k
r161 e87 out 2.2k
r158 p b85 10k
r159 b85 sh 100k
q85 out b85 e85 qp
r157 p e85 680
d27 p y dg
r156 y e85 470
r160 out m 6.8k
rload out 0 {LOAD}
"""

def run(net, hz, cycles, skip, node="out", points=400):
    """The last cycle's volts, `points` of them from the ramp's start on."""
    step = 1 / hz / (500 if skip else 2000)
    with tempfile.TemporaryDirectory() as d:
        d = pathlib.Path(d)
        (d / "a.cir").write_text(net + f"""
.control
tran {step} {cycles / hz} {(cycles - 1) / hz} {step} {"uic" if skip else ""}
linearize v({node})
set wr_singlescale
wrdata out.data v({node})
quit
.endc
.end
""")
        done = subprocess.run(["ngspice", "-b", "a.cir"], cwd=d, capture_output=True, text=True)
        if not (d / "out.data").exists(): sys.exit(done.stdout[-3000:] + done.stderr[-2000:])
        t, y = np.loadtxt(d / "out.data").T
    return np.interp((np.arange(points) + .5) / points / hz + t[0], t, y)

PLACES = -1, -.97, -.6, -.25, 0, .3, .7, .97, 1
def show(rows, less, over):
    """24 moments of a cycle, from its first 48th on, and the harmonics in dB below 1."""
    for knob, y in zip(PLACES, rows):
        a = 2 * np.abs(np.fft.rfft(y))[1:8] / len(y) / over
        at = np.interp((np.arange(24) + .5) / 24 * len(y) - .5, np.arange(len(y)), y)
        print(f"({float(knob)}, [{', '.join(f'{(v - less) / over:.4f}' for v in at)}]),  // {np.round(20 * np.log10(a), 1)}, {y.min():.3f} to {y.max():.3f} V")

def middle(y):
    return (y.max() + y.min()) / 2, (y.max() - y.min()) / 2

def sines(p):
    print("sine at 1 kHz: less its mean, over its first harmonic, both without C52 and with the knob in the middle")
    plain = run(sine(0, 1000, False), 1000, SETTLED, True)
    less, over = plain.mean(), 2 * abs(np.fft.rfft(plain)[1]) / len(plain)
    print(f"{less:.4f} V, {over:.4f} V")
    show(list(p.map(lambda k: run(sine(k, 1000), 1000, SETTLED, True), PLACES)), less, over)

def triangles(p):
    print("triangle at 100 Hz: less the middle of its ends, over half its height, both with the knob in the middle")
    rows = list(p.map(lambda k: run(triangle(k, 100), 100, 2, False, points=4000), PLACES))
    print("%.4f V, %.4f V" % middle(rows[PLACES.index(0)]))
    show(rows, *middle(rows[PLACES.index(0)]))

def further(p):
    print("the triangle where another oscillator holds the ramp back until it is 1.3 times as high")
    rows = list(p.map(lambda k: run(triangle(k, 100, LOW + 1.3 * (HIGH - LOW)), 100, 2, False, points=4000), PLACES))
    show(rows, *middle(run(triangle(0, 100), 100, 2, False, points=4000)))

def even(p):
    """How far below the first the second harmonic is with the knob in the middle, for the usual values of the select-on-test resistors."""
    def sines(ohms):
        return run(sine(0, 1000, False).replace(chosen(SOT[0], "sh"), chosen(ohms, "sh")), 1000, SETTLED, True)
    def triangles(ohms):
        return run(triangle(0, 100).replace(chosen(SOT[1], "w"), chosen(ohms, "w")), 100, 2, False, points=4000)
    for f in sines, triangles:
        tried = [s * v * 1e3 for s in (1, -1) for v in (10, 12, 15, 18, 22, 27, 33, 39, 47, 68, 100)]
        for ohms, y in zip(tried, p.map(f, tried)):
            a = np.abs(np.fft.rfft(y))
            print(f.__name__, ohms, "second %.1f dB, third %.1f dB" % tuple(20 * np.log10(a[2:4] / a[1])))

if __name__ == "__main__":
    with ThreadPoolExecutor(6) as p:
        for name in sys.argv[1:] or ["sines", "triangles", "further", "even"]: globals()[name](p)
