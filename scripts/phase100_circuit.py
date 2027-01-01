# /// script
# dependencies = ["numpy"]
# ///
"""The MXR Phase 100's circuit in ngspice, typed from General Guitar Gadgets' drawing, and the one in `crates/synth-dsp/src/fx/hundred*.rs` against it. notes/phase-mx76.md has the sources.
`sound` is its path with the light sensors held, `sweep` what lights them.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/phase100_circuit.py NAME...   trims, centres, draws, lights, turns, curves; `tested` and `swept` for the rows in hundred_tests.rs; `wiring` for whether the lists of parts make the same circuits
"""
import sys
import numpy as np
import spice
from spice import db, together

LIMIT = ".options temp=26.826 tnom=26.826 cputime=900 reltol=1e-5 vntol=1e-8 abstol=1e-13\n"
def run(net, control, columns):
    """`spice.run`, and sure that it got to the end."""
    d = spice.run(net, control, columns)
    if control.startswith("tran") and d[-1, 0] < .9999 * float(control.split()[2]): sys.exit(f"ngspice stopped at {d[-1, 0]} s of {control}")
    return d

# a TL022 by its data sheet: 0.5 MHz, 0.5 V a microsecond, 80 dB, and an output that stays 2 V from each supply
def chip(hertz=.5e6, short=2.0):
    return f"""
.subckt tl022 plus minus out vp
B1 0 x I=.5e6*30p*tanh(v(plus,minus)*{2 * np.pi * hertz}/.5e6)
Cx x 0 30p
Rx x mid {1e4 / (2 * np.pi * hertz * 30e-12):.6g}
Bm mid 0 V=v(vp)/2
B2 x 0 I=1e-2*max(v(x)-v(vp)+{short},0)
B3 0 x I=1e-2*max({short}-v(x),0)
E1 o 0 x 0 1
Ro o out 100
.ends
"""
def sound(source="AC 1", ohms=10e3, back=0, hertz=.5e6, steady=0, load="Rl out 0 1Meg"):
    """`ohms`: of each of the six light sensors. `back`: whether the switch lets the sound go round. `steady`: half the supply from a source, not from two resistors."""
    cells = [ohms] * 6 if np.isscalar(ohms) else ohms
    # from the left of the upper row to its right, then the lower row from its right to its left: op-amp, its capacitor, its resistors to half the supply, the two beside it
    stages = (("5b", "C3", ("R14", "20k"), None, "R4", "R5"), ("6a", "C4", ("R15", "20k"), None, "R6", "R7"), ("6b", "C5", ("R16", "100k"), 0, "R8", "R9"), ("5a", "C6", ("R17", "100k"), 1, "R10", "R11"),
              ("4b", "C13", ("R38", "100k"), 2, "R31", "R30"), ("3a", "C12", ("R37", "100k"), 3, "R29", "R28"), ("2b", "C11", ("R36", "100k"), 4, "R27", "R26"), ("1a", "C10", ("R35", "100k"), 5, "R25", "R24"),
              ("2a", "C9", ("R34", "20k"), None, "R23", "R22"), ("3b", "C8", ("R33", "20k"), None, "R21", "R20"))
    net, at = "", "o4a"
    for ic, c, (r, value), cell, into, round_ in stages:
        net += f"{c} {at} p{ic} .01u\n{r} p{ic} half {value}\n{into} {at} m{ic} 10k\n{round_} m{ic} o{ic} 10k\nX{ic} p{ic} m{ic} o{ic} vp tl022\n"
        if cell is not None: net += f"Rcell{cell} p{ic} half {cells[cell]}\n"
        at = f"o{ic}"
    return f"""* the sound path
{LIMIT}{chip(hertz)}
Vp vp 0 9
{"Vh half 0 4.5" if steady else "R39 vp half 47k"}
R40 half 0 47k
C17 half 0 15u
Vi in 0 DC 0 {source}
R2 in a 10k
C1 a p4a .01u
R12 p4a half 470k
R13 m4a half 20k
R3 m4a o4a 10k
C2 m4a o4a 300p
X4a p4a m4a o4a vp tl022
{net}R1 m6b r1 15k
Rsw r1 {"o2a 1" if back else "0 1e12"}
R18 o4a mix 6.2k
R19 o3b mix 6.2k
C7 mix out 1u
R32 out 0 150k
{load}
"""
# the LED by the data sheet's curve: 1.48 V at 2 mA, 1.6 V at 20 mA. IS of the transistors: any small silicon one
def driver(narrow, centre):
    return f""".model led d(IS=4.8e-18 N=1.7 RS=2.6)
.model q npn(IS=1e-14 BF=210 BR=4)
Dv3 vp l1 led
Dv2 l1 l2 led
Dv1 l2 k led
Q1 k b1 e1 q
Q2 k b2 b1 q
R54 e1 0 20
R45 b2 k3 6.2k
Q3 k3 b3 0 q
R46 k3 t 47k
R47a t b3 {20e3 * (1 - centre) + 1}
R47b b3 u {20e3 * centre + 1}
R48 u w 39k
R49 vp w 120k
R50 w 0 6.2k
R43 vp k3 22k
R42 k3 s 3.9k
R41 vp s 150k
Rs s b2 {1 if narrow else 1e12}
R51 e4 b2 100k
Q4 vp c e4 q
"""
def sweep(pot=0., narrow=0, centre=.5, hertz=.5e6):
    return f"""* the sweep
{LIMIT}{chip(hertz)}
Vp vp 0 9
{driver(narrow, centre)}
C15 c 0 15u IC=4.5
R52 c m 150k
C16 m o .01u
R44 vp p 150k
R53 p 0 150k
R55 o p 150k
X1b p m o vp tl022
R56 o r 4.7k
R57 r c {pot + 1}
"""
def lights():
    """LED's mA against the volts of C15, by the trimmer and the switch."""
    volts = [3.4, 3.67, 4.0, 4.5, 5.0, 5.33, 5.6]
    print("trimmer  C15:", volts)
    for centre in (0, .25, .5, .75, 1):
        for narrow in (0, 1):
            d = run(f"* x\n{LIMIT}Vp vp 0 9\nVc c 0 0\n" + driver(narrow, centre), "dc Vc 3.4 5.6 .01", "i(Vp) v(e1) v(k)")
            print(centre, "narrow" if narrow else "wide  ", [round(float(np.interp(v, d[:, 0], d[:, 2])) / 20 * 1e3, 3) for v in volts])
# two sensors beside one LED: milliamperes and microsiemens in the long run, as crates/synth-dsp/src/led_cell.rs has them
RESTS = np.array([(0.15, 2.17), (0.2, 3.85), (0.3, 7.7), (0.5, 17.6), (1.0, 48.5), (2.0, 99.0), (5.0, 236.0), (10.0, 418.0), (20.0, 730.0), (40.0, 1090.0)]).T
def conducts(ma):
    x, y = np.log(RESTS); u = np.log(ma)
    return np.exp(np.where(u < x[0], y[0] + (u - x[0]) * (y[1] - y[0]) / (x[1] - x[0]), np.interp(u, x, y)))
def centres():
    """How far a slow sweep moves the stages, by where the trimmer CENTER stands: kilohertz at which a stage has turned by a quarter, at both ends of each width."""
    for centre in np.arange(0, 1.01, .1):
        said = []
        for narrow in (0, 1):
            d = run(f"* x\n{LIMIT}Vp vp 0 9\nVc c 0 0\n" + driver(narrow, centre), "dc Vc 3.6 5.4 .01", "i(Vp) v(e1)")
            ma = np.interp([3.664, 5.336], d[:, 0], d[:, 2]) * 50
            ohms = 1e6 / (10 + conducts(ma)); said.append(f"{ma[0]:.3f} to {ma[1]:.3f} mA, {ohms[0]/1e3:.1f} to {ohms[1]/1e3:.1f} k, {ohms[0]/ohms[1]:.2f} times")
        print(f"{centre:.2f}  wide " + "; narrow ".join(said))
def draws():
    """What the whole pedal takes from its battery in a slow wide sweep, by where CENTER stands. Effects Database lists 1.6 mA."""
    # six packages by the TL022's data sheet; what makes half the supply; and the oscillator's two dividers, about
    others = 6 * .13 + 9 / 94 + .04
    for centre in np.arange(.1, 1, .1):
        d = run(f"* x\n{LIMIT}Vp vp 0 9\nVc c 0 0\n" + driver(0, centre), "dc Vc 3.664 5.336 .01", "i(Vp)")
        print(f"{centre:.1f}: {others - 1e3 * d[:, 1].mean():.2f} mA")
def turns():
    def one(pot, narrow):
        t = 3.5 * (pot + 5e3) * 2 * .7 * 15e-6
        d = run(sweep(pot, narrow), f"tran {t/4000} {t} {t/3.5} {t/4000} uic", "v(c) v(o) v(e1)")
        up = [np.interp(0, *zip((a[1] - 4.5, a[0]), (b[1] - 4.5, b[0]))) for a, b in zip(d, d[1:]) if a[1] < 4.5 <= b[1]]
        return 1 / (up[-1] - up[-2]), d[:, 1].min(), d[:, 1].max(), d[:, 2].min(), d[:, 2].max(), d[:, 3].min() * 50, d[:, 3].max() * 50
    jobs = [(p, n) for p in (0, 1e3, 1e4, 1e5, 5e5) for n in (0, 1)]
    for j, x in zip(jobs, together(one, jobs)): print(j, "Hz %.4f, C15 %.3f to %.3f, chip %.2f to %.2f, mA %.3f to %.3f" % x)
def curve(**k):
    d = run(sound(**k), "ac dec 200 20 20k", "vdb(out)"); return d[:, 0], d[:, 1]
def ends(f, y):
    return ("notches " + ", ".join(f"{f[k]:.0f} Hz {y[k]:.1f}" for k in range(1, len(y) - 1) if y[k] < y[k-1] and y[k] <= y[k+1]) + "; peaks " + ", ".join(f"{f[k]:.0f} Hz {y[k]:.1f}" for k in range(1, len(y) - 1) if y[k] > y[k-1] and y[k] >= y[k+1]))
def curves():
    for back in (0, 1):
        for ohms in (1e3, 3e3, 1e4, 3e4, 1e5):
            base = None
            for name, k in (("TL022", {}), ("quick chips", dict(hertz=50e6)), ("quick, steady half", dict(hertz=50e6, steady=1))):
                f, y = curve(back=back, ohms=ohms, **k); base = y if base is None else base
                print(back, int(ohms), f"{name:<20}", ends(f, y), f"  apart {abs(y-base)[np.minimum(y, base) > -25].max():.2f} dB")
PLACES = ((0, 1e3), (0, 1e4), (0, 1e5), (1, 1e3), (1, 1e4), (1, 1e5))
TONES = ((200, 1), (1000, .1), (1000, 1), (1000, 2), (3000, 1))
def tone(volts, hz=1000, wait=.25, turns=8, steps=400, **changed):
    """Volts of the first five harmonics that a sine of so many volts peak comes out with. The last capacitor has settled as soon as it can by then, as it starts empty at half the supply."""
    step = 1 / hz / steps
    d = run(sound(f"SIN(0 {volts} {hz})", **changed), f"tran {step} {wait + turns / hz} {wait} {step}", "v(out)")
    at = d[0, 0] + np.arange(16000) / 16000 * turns / hz
    return np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * k for k in range(1, 6)]] / 8000
def tested():
    """What crates/synth-dsp/src/fx/hundred_tests.rs holds the formulas against."""
    print("// feedback, a sensor's ohms, and dB at 30, 100, 300, 1000, 3000 and 8000 Hz")
    for (b, o), (f, y) in zip(PLACES, together(lambda b, o: curve(back=b, ohms=o), PLACES)): print(f"    ({b}.0, {o:.0e}, {[round(float(np.interp(np.log(x), np.log(f), y)), 2) for x in (30, 100, 300, 1000, 3000, 8000)]}),")
    jobs = [(b, o, hz, x) for b, o in PLACES for hz, x in TONES]
    print("// the same, hertz and volts in; volts of the first harmonic, and the second to the fifth below it")
    for (b, o, hz, x), y in zip(jobs, together(lambda b, o, hz, x: tone(x, hz, back=b, ohms=o), jobs)): print(f"    ({b}.0, {o:.0e}, {hz}.0, {float(x)}, [{y[0]:.4f}, {', '.join(f'{z:.1f}' for z in db(y[1:] / y[0]))}]),", flush=True)
def swept():
    """Ohms of the pot, whether the sweep is narrow, turns a second, and milliamperes at eight moments of one, from C15's lowest."""
    def one(pot, narrow):
        t = 2.6 * (pot + 5e3) * 2 * .75 * 15e-6 + .1
        d = run(sweep(pot, narrow, .3), f"tran {t/6000} {t} 0 {t/6000} uic", "v(c) v(e1)")
        at, c, ma = d[:, 0], d[:, 1], d[:, 2] * 50
        low = [k for k in range(3, len(c) - 3) if c[k] < 4 and c[k] == c[max(0, k - 300):k + 301].min()]
        low = [k for i, k in enumerate(low) if i == 0 or k - low[i-1] > 300][-2:]
        a, b = at[low[0]], at[low[1]]
        return 1 / (b - a), [round(float(np.interp(a + (b - a) * (i + .5) / 8, at, ma)), 3) for i in range(8)]
    jobs = [(p, n) for n in (0, 1) for p in (1, 2e4, 5e5)]
    for (p, n), (hz, ma) in zip(jobs, together(one, jobs)): print(f"    ({float(p)}, {'true' if n else 'false'}, {hz:.4f}, {ma}),")
def wiring():
    for back in (0, 1):
        mine = spice.ours("synth-dsp", f"fx::hundred::tests::netlist_{'with' if back else 'without'}_feedback")
        print("feedback", back); spice.compare(sound(back=back, steady=1), mine, ("v(out)", spice.outputs(mine)[0]), inputs=("in", "vp", "half"))

# for `scripts/fxmatch.py`, with the sensors held at so many ohms
UNIT = spice.Unit(net=lambda source="AC 1", ohms=1e4, back=0, **k: sound(source, ohms=ohms, back=back, **k), out="v(out)", settings={f"{n}{'back' if b else ''}": {"ohms": o, "back": b} for b in (0, 1) for n, o in (("dark", 1e5), ("middle", 1e4), ("bright", 1e3))},
    plays=("synth-dsp", "fx::hundred::tests::plays"), alike={"steady": 1}, volts=(.03, .1, .3, 1, 2))
if __name__ == "__main__":
    for name in sys.argv[1:]: globals()[name]()
