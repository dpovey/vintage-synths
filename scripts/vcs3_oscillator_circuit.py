# /// script
# dependencies = ["numpy"]
# ///
"""The VCS3's oscillators (EMS's drawings "Oscillator 1", "2" and "3", board C) in ngspice, to hold `plugins/gride71/src/oscillators.rs` against.

Integrator, hysteretic switch and wave shapers, with all their transistors; the current that the frequency's transistor draws is given. ngspice shares no code with ours, only
the parts' values and what is assumed about them (notes/gride71.md). Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/vcs3_oscillator_circuit.py            all the tables
  uv run scripts/vcs3_oscillator_circuit.py NAME...    only these: ramp, waves, even, beside (which runs our own against it)
"""
import subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import spice

VT = 0.02585
CELSIUS = VT / 8.617333e-5 - 273.15
# PR17, which sets how high oscillator 1's ramp goes, where the sine is most even with SHAPE in the middle
TRIM = 3.5e3
# what the sheet's 27 k of R227 becomes with the resistor across it that makes oscillator 2's triangle even with SHAPE in the middle
PADDED = 18.3e3
# a knob's 5 k, which hangs on each output
LEVEL = 5e3

MODELS = f""".options temp={CELSIUS:.4f} tnom={CELSIUS:.4f} reltol=1e-5 abstol=1e-13 vntol=1e-7 method=gear maxord=2
.model qn NPN(is=1e-14 bf=200 br=2 cje=4p cjc=3p tf=0.5n)
.model qh NPN(is=1e-14 bf=400 br=2 cje=4p cjc=3p tf=0.5n)
.model qp PNP(is=1e-14 bf=200 br=2 cje=4p cjc=3p tf=0.5n)
.model ds D(is=2.5e-9 n=1.75 cjo=2p)
.model dg D(is=1e-6 cjo=2p)
vp p 0 12
vm m 0 -9
"""
def pot(knob):
    """SHAPE's 10 k between the supplies, 0..1."""
    return f"rpa p w {10e3 * (1 - knob) + 1}\nrpb m w {10e3 * knob + 1}\n"

def ramp(amps, farads, low):
    """The integrator and its switch; `low`: from the switch's base to -9 V."""
    return f"""ifreq b 0 {amps}
c59 r b {farads} ic=3
q64 k b 0 qh
r183 p k 120k
c58 p k 33p
q65 p k r qh
q62 r g b qn
r186 g y 8.2k
q68 y x p qp
r194 p x 2.7k
dcl y x ds
q67 x h e67 qn
d32 0 e67 ds
r195 e67 m 5.6k
d33 0 y dg
r196 y m 8.2k
r192 y h 22k
r191 r h 10k
r193 h m {low}
"""

def one(knob, amps):
    return f"""* oscillator 1, SHAPE {knob}
{MODELS}{pot(knob)}{ramp(amps, "15n", 10e3 + TRIM)}r184 r m 8.2k
d30 r x1 dg
r185 x1 m 4.7k
r187 x1 b66 10k
r188 b66 m 47k
r189 p c66 470
q66 c66 b66 saw qn
r190 saw m 2.7k
rl13 saw 0 {LEVEL}
r198 p e69 9.1k
q69 c69 x1 e69 qp
c1 c69 x1 33p
r199 c69 m 22k
r200 c69 s 15k
r201 s m 47k
r197 w s 68k
q70 p s e70 qn
q71 b72 b71 e70 qn
r204 b71 0 10k
r202 e70 m 5.6k
r203 p b72 1k
q72 o b72 p qp
r205 o m 2.7k
r207 o s 27k
c62 o s 1n
d34 o d1 ds
d35 d1 d2 ds
d36 d2 d3 ds
d37 d3 s ds
d41 s d3 ds
d40 d3 d2 ds
d39 d2 d1 ds
d38 d1 o ds
r206 o d2 68k
r208 o out 220
rl11 out 0 {LEVEL}
"""

def two(knob, amps, third=False):
    """Oscillator 2, or 3: two resistors and the capacitor of the integrator differ."""
    into, down, farads = ("12k", "15k", "1u") if third else ("15k", PADDED, "15n")
    return f"""* oscillator {3 if third else 2}, SHAPE {knob}
{MODELS}{pot(knob)}{ramp(amps, farads, 12e3)}r217 r m 4.7k
r225 r s {into}
r227 s m {down}
r226 s w 36k
q83 p s e83 qn
q84 b85 0 e83 qn
r229 e83 m 8.2k
r230 p b85 1.8k
q85 v b85 p qp
c66 v b85 330p
r228 v s 18k
r231 v m 2.7k
r233 p e86 15k
q86 c86 v e86 qp
r234 c86 m 33k
r232 c86 0 27k
r235 p c87 470
q87 c87 c86 out qn
r236 out m 2.7k
rl16 out 0 {LEVEL}
r237 v b88 10k
r238 b88 m 36k
q88 c88 b88 0 qn
r239 p c88 3.9k
r240 c88 b89 2.2k
r241 b89 m 8.2k
r242 p c89 470
q89 c89 b89 sq qn
r243 sq m 2.7k
rl17 sq 0 {LEVEL}
"""

def run(net, hz, nodes, cycles=6, points=4000):
    """`points` moments of one cycle, from the ramp's lowest on, of each node; and hertz."""
    step = 1 / hz / 4000
    v = " ".join(f"v({n})" for n in ("r", *nodes))
    d = spice.run(net, f"tran {step} {cycles / hz} 0 {step} uic\nlinearize {v}", v)
    t, r = d[:, 0], d[:, 1]
    middle = (r[len(r) // 3:].min() + r[len(r) // 3:].max()) / 2
    down = [i for i in range(len(r) // 4, len(r) - 1) if r[i] > middle >= r[i + 1]]
    starts = [i + int(np.argmin(r[i:i + 200])) for i in down]
    a, b = t[starts[-2]], t[starts[-1]]
    at = a + (b - a) * (np.arange(points) + .5) / points
    return [np.interp(at, t, d[:, 1 + i]) for i in range(1 + len(nodes))], 1 / (b - a)

# amperes for about 262 Hz: 15 nF by some 5.5 V
def amps(hz, farads=15e-9): return hz * farads * 5.5

def rampends(p):
    print("oscillator, wanted Hz, Hz, the ramp's ends in volts, and the share of a cycle that it takes to fall")
    of = [(o, hz) for o in (1, 2, 3) for hz in ((30, 262, 5000, 15000) if o < 3 else (1, 60, 500))]
    def job(o, hz):
        a = amps(hz, 1e-6 if o == 3 else 15e-9)
        y, got = run(one(.5, a) if o == 1 else two(.5, a, o == 3), hz, ())
        r = y[0]
        return f"{got:9.2f}  {r.min():.3f} {r.max():.3f}  {1 - np.argmax(r) / len(r):.4f}"
    for s, line in zip(of, p.map(lambda s: job(*s), of)): print(*s, line)

def waves(p):
    print("SHAPE; the wave's ends and mean in volts; harmonics 1 to 8 in volts")
    for o in (1, 2, 3):
        places = (0, .1, .25, .4, .5, .6, .75, .9, 1)
        def job(k):
            hz = 20 if o == 3 else 262
            a = amps(hz, 1e-6 if o == 3 else 15e-9)
            return run(one(k, a) if o == 1 else two(k, a, o == 3), hz, ("out", "saw" if o == 1 else "sq"))[0]
        for k, y in zip(places, p.map(job, places)):
            for name, w in zip(("sine", "saw") if o == 1 else ("triangle", "square"), y[1:]):
                a = 2 * np.abs(np.fft.rfft(w))[1:9] / len(w)
                more = f"  up {np.mean(w > (w.min() + w.max()) / 2):.3f}" if name == "square" else ""
                print(f"{o} {k:4} {name:8} {w.min():6.2f} {w.max():6.2f} {w.mean():6.2f} | " + " ".join(f"{x:.3f}" for x in a) + more)

def even(p):
    print("SHAPE in the middle: the second harmonic in volts, for oscillator 1's PR17, oscillator 2's R227 and oscillator 3's R261")
    global TRIM, PADDED
    for t in (1e3, 1.5e3, 2e3, 2.5e3, 3e3, 4e3):
        TRIM = t; w = run(one(.5, amps(262)), 262, ("out",))[0]
        print("PR17", t, f"ramp {w[0].min():.2f} {w[0].max():.2f}", 2 * np.abs(np.fft.rfft(w[1]))[1:4] / len(w[1]))
    TRIM = 3.5e3
    for t in (17e3, 17.5e3, 18e3, 18.2e3, 18.5e3, 19e3):
        PADDED = t; w = run(two(.5, amps(262)), 262, ("out", "sq"))[0]
        print("R227", t, 2 * np.abs(np.fft.rfft(w[1]))[1:4] / len(w[1]), "up", np.mean(w[2] > 0))
    for k in (.45, .47, .5): 
        w = run(two(k, amps(20, 1e-6), True), 20, ("out", "sq"))[0]
        print("oscillator 3, SHAPE", k, 2 * np.abs(np.fft.rfft(w[1]))[1:4] / len(w[1]), "up", np.mean(w[2] > 0))

def beside(p):
    """Ours, from the listing that a test makes, against the whole circuit here: 48 moments of a cycle."""
    said = subprocess.run(["cargo", "test", "-q", "--release", "-p", "gride71", "--lib", "print_the_waves", "--", "--ignored", "--nocapture"], cwd=spice.ROOT, capture_output=True, text=True).stdout
    ours = {}
    for w in (l.split()[1:] for l in said.splitlines() if l.startswith("wave ")): ours.setdefault((int(w[0]), float(w[1]), float(w[2])), []).append(np.array(w[4:], float))
    if not ours: sys.exit("the test print_the_waves gave no waves")
    def job(o, hz, k):
        # as fast as ours, whatever the current gives
        a = amps(hz, 1e-6 if o == 3 else 15e-9)
        for _ in range(2):
            y, got = run(one(k, a) if o == 1 else two(k, a, o == 3), hz, ("out", "saw" if o == 1 else "sq"), points=4800)
            a *= hz / got
        return [w.reshape(48, -1).mean(1) for w in y[1:]]
    print("oscillator, hertz, SHAPE, wave: height in ngspice; the worst and the mean difference in volts, and in percent of the height; first harmonics in volts, ngspice and ours; second")
    for key, there in zip(ours, p.map(lambda s: job(*s), ours)):
        for name, a, b in zip(("sine", "saw") if key[0] == 1 else ("triangle", "square"), there, ours[key]):
            high, off = np.ptp(a), b - a
            f, g = (2 * np.abs(np.fft.rfft(x))[1:3] / 48 for x in (a, b))
            print(*key, f"{name:8} {high:5.2f} | {np.abs(off).max():.3f} {off.mean():+.3f} | {100 * np.abs(off).max() / max(high, 1):5.1f} % | {f[0]:.3f} {g[0]:.3f} | {f[1]:.3f} {g[1]:.3f} | worst at {np.abs(off).argmax()}")

if __name__ == "__main__":
    with ThreadPoolExecutor(spice.AT_ONCE) as p:
        for name in sys.argv[1:] or ["ramp", "waves"]: {"ramp": rampends, "waves": waves, "even": even, "beside": beside}[name](p)
