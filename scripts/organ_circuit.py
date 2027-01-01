# /// script
# dependencies = ["numpy"]
# ///
"""Organ-Vo66's circuit in ngspice, typed from the three sheets of the V301H's service manual: a generator card, the vibrato, and what follows the drawbars.
notes/organ-vo66.md says where each value is from. Needs ngspice.

  uv run scripts/organ_circuit.py card N H [D]   card N (0 is C) with a coil of H henries and D dividers: hertz and swing at every place
  uv run scripts/organ_circuit.py waves [N ...]  every card's seven outputs: harmonics, for plugins/organvo66/src/circuits/ngspice.rs, and how many cycles go into one of the lowest
  uv run scripts/organ_circuit.py pull           semitones that the vibrato's wire moves a card by
  uv run scripts/organ_circuit.py doubts         what the values change that no drawing gives: transistors, coil, supply, the keys' resistors
  uv run scripts/organ_circuit.py vibrato        the vibrato's oscillator over its trimmer
  uv run scripts/organ_circuit.py loaded         cents that the vibrato moves two cards by, with cards on its wire in place of 56 k each
  uv run scripts/organ_circuit.py tone           decibels from a drawbar to the swell pedal
  uv run scripts/organ_circuit.py loud           harmonics of loud tones in both amplifiers
  uv run scripts/organ_circuit.py wiring         whether the plug-in's preamplifier has the parts typed here
"""
import os, pathlib, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
import numpy as np

NOTES = "C C# D D# E F F# G G# A A# B".split()
# the sheet's table, in nF. B's C5 and C6 are printed as 0.0015 uF there, which no coil of that type tunes: 0.0056 follows the row before
TANK = [15, 15, 12, 12, 10, 10, 8.2, 8.2, 6.8, 6.8, 5.6, 5.6]
START = [3.3, 3.3, 2.7, 2.7, 2.2, 2.2, 1.8, 1.8, 1.8, 1.8, 1.5, 1.5]
TONE = lambda n: [START[n]] + ([4.7, 6.8, 15, 22, 47, 100] if n < 4 else [2.2, 4.7, 10, 22, 47, 100] if n < 8 else [1.5, 3.3, 6.8, 15, 33, 68])
WIRE = lambda n: (155, 190) if n < 6 else (100, 125)       # ohms, measured by others on such coils
SUPPLY = 7.5
ISOLATOR = 100e3
MASTER_HZ = lambda n: 440 * 2 ** ((108 + n - 69) / 12)

def isolators(midi):
    """How many keys' contacts hang on a generator's output: those of 16', 8', 4', 2 2/3', 2', 1 3/5' and 1'. The top C also stands in for the C above it."""
    b = 120 - midi
    count = sum(lo <= b <= hi for lo, hi in ((36, 84), (24, 72), (12, 60), (5, 53), (0, 48), (1, 44), (0, 36)))
    return count + (2 if midi == 108 else 0)

# what the transistors hold, as such small ones do
CHARGE = "CJE=8p CJC=6p TF=0.5n TR=50n"
def model(name, gain, extra=""): return f".model {name} npn(IS=1e-14 BF={gain} BR=4 {extra})\n"

def card(n, henries, vibrato="DC 0", gains=(200, 130), dividers=6, extra=CHARGE, flops=None, isolator=ISOLATOR, supply=SUPPLY, k=0.99):
    """Card `n`. The coil's two halves, `henries` in all, joined as on one core. `flops`: the charge in the flip-flops' transistors, where it isn't that of all."""
    each = henries / (2 + 2 * k)
    t = model("q1", gains[0], extra) + model("q3", gains[1], extra if flops is None else flops)
    t += f"""Vb vcc 0 {supply}
Vv vib 0 {vibrato}
La vcc a1 {each}
Ra a1 a {WIRE(n)[0]}
Lb bb1 vcc {each}
Rb bb1 bb {WIRE(n)[1]}
Kc La Lb {k}
C5 a 0 {TANK[n]}n
C6 bb 0 {TANK[n]}n
R14 a m 10k
R17 m b 220k
C7 bb b {START[n]}n
R18 bb b 220k
R16 b vib 56k
Q1 m b 0 q1
R19 m b2 330k
Q2 k2 b2 0 q1
R21 vcc k2 5.6k
R20 k2 t0 10k
C8 t0 0 {TONE(n)[0]}n
C21 t0 o0 47n
RL0 o0 0 {isolator / isolators(108 + n)}
C22 m p1 3.3n
R15 rail 0 33k
C23 rail 0 0.1u
"""
    for i in range(1, dividers + 1):
        t += f"""R1_{i} vcc x{i} 2.7k
C3_{i} {'p1' if i == 1 else f'e{i-1}'} x{i} 2n
R2_{i} x{i} d{i} 4.7k
R3_{i} x{i} e{i} 4.7k
C1_{i} d{i} f{i} 2n
R4_{i} d{i} f{i} 33k
C2_{i} e{i} g{i} 2n
R5_{i} e{i} g{i} 33k
C4_{i} f{i} g{i} 1n
R6_{i} f{i} rail 3.3k
R7_{i} g{i} rail 3.3k
Qa{i} d{i} g{i} 0 q3
Qb{i} e{i} f{i} 0 q3
R8_{i} d{i} t{i} 10k
C9_{i} t{i} 0 {TONE(n)[i]}n
C15_{i} t{i} o{i} 47n
RL{i} o{i} 0 {isolator / isolators(108 + n - 12 * i)}
"""
    return t

def run(net, control, columns, seconds=100):
    with tempfile.TemporaryDirectory() as d:
        d = pathlib.Path(d)
        (d / "a.cir").write_text(f"* organ\n{net}\n.options reltol=1e-4 method=gear temp=26.826 tnom=26.826\n.control\nset wr_singlescale\n{control}\nwrdata out.data {columns}\nquit\n.endc\n.end\n")
        done = subprocess.run(["sh", "-c", f"ulimit -t {seconds}; exec ngspice -b a.cir"], cwd=d, capture_output=True, text=True)
        try: data = np.loadtxt(d / "out.data", ndmin=2)
        except (OSError, ValueError): sys.exit(done.stdout[-3000:] + done.stderr[-2000:])
    # ngspice can give up partway and still say that all went well
    for line in control.splitlines():
        if line.startswith("tran "):
            end = line.split()[2]; end = float(end[:-1]) * 1e-3 if end.endswith("m") else float(end)
            if data[-1, 0] < end * (1 - 1e-6): sys.exit(f"ngspice stopped at {data[-1, 0]} s of {end}")
    return data

def pitch(t, y):
    """Hertz, from where it rises through its middle."""
    mid = 0.5 * (y.max() + y.min())
    i = np.flatnonzero((y[:-1] < mid) & (y[1:] >= mid))
    at = t[i] + (mid - y[i]) / (y[i + 1] - y[i]) * (t[i + 1] - t[i])
    return (len(at) - 1) / (at[-1] - at[0]) if len(at) > 2 else 0

LADDER = [1e3, 330, 1e3, 1.5e3, 2.2e3, 3.3e3, 4.7e3, 5.6e3]     # ohms from the grounded end up: the taps are the drawbars' eight places

def vibrato(rate=3e3, on=True, gain=130, supply=SUPPLY):
    """The oscillator that moves the masters, with the twelve cards' 56 k on its wire. `rate`: R28, up to 6 k."""
    return model("q", gain) + f"""Vb vcc 0 PWL(0 0 1m {supply})
R23 vcc k 5.6k
R27 k b 390k
C30 k p 2u
R28 p 0 {max(rate, 1)}
C29 p s 2u
R26 s 0 5.6k
C28 s b 2u
Q17 k b 0 q
R24 k b2 220k
Q16 vcc b2 e q
R25 e 0 5.6k
C27 e w 25u
R22 w out {1e6 if not on else 0.1}
C31 out 0 0.1u
Rcards out 0 {56e3 / 12}
"""
def ladder(top, wipers, name):
    """The taps from ground to `top`; `wipers` maps a node to its place, 0 to 8."""
    t, node = "", ["0"] + [f"{name}{i}" for i in range(1, 8)] + [top]
    for i, r in enumerate(LADDER): t += f"R{name}{i} {node[i]} {node[i + 1]} {r}\n"
    for w, at in wipers.items(): t += f"R{name}{w} {w} {node[at]} 0.1\n"
    return t
def preamp(source, ohms=1.5e3, feet=8, flute=8, reed=8, swell=1.0, trimmer=125e3, gain=200, supply=SUPPLY, load=1e9):
    """From a bus on to the swell pedal. `source` is behind `ohms`, on the drawbar at `feet`. C36 and the rest are as on the sheet."""
    t = model("q", gain) + ladder("pink", {"bus": feet}, "a") + ladder("white", {"blue": flute, "green": reed}, "b")
    def stage(n, inp, out, collector, feed, cap_in, cap_out):
        return f"""Ci{n} {inp} ba{n} {cap_in}
Rb{n} ba{n} co{n} 1meg
Rc{n} co{n} su{n} 4.7k
Rs{n} su{n} vcc 470
Cs{n} su{n} 0 50u
Q{n} co{n} ba{n} 0 q
Co{n} co{n} {out} {cap_out}
Rf{n} {out} {inp} {feed}
"""
    t += stage(18, "pink", "white", "", "6.8k", "10u", "10u") + stage(19, "yellow", "last", "", trimmer + 4.7e3, "10u", "10u")
    pot = 100e3
    return t + f"""Vb vcc 0 {supply}
Vin in 0 {source}
Rin in bus {ohms}
R52 blue f1 10k
C40 f1 0 .05u
R51 f1 f2 10k
C39 f2 0 .05u
R50 f2 yellow 10k
R49 green g1 10k
R46 g1 0 47k
R48 g1 g2 10k
R45 g2 0 47k
R47 g2 yellow 10k
R33 last sw 56k
R32 sw 0 68k
R31a sw out {pot * (1 - swell) + 1}
R31b out 0 {pot * swell + 1}
Rload out 0 {load}
"""
def harmonics(t, y, hz, count=5):
    """The first ones, over whole cycles at the end of what was simulated."""
    turns = np.floor((t[-1] - t[0]) * hz / 2)
    at = np.linspace(t[-1] - turns / hz, t[-1], 40001)[:-1]
    v = np.interp(at, t, y)
    return [2 * abs(np.mean(v * np.exp(-2j * np.pi * hz * k * at))) for k in range(1, count + 1)]
db = lambda x: 20 * np.log10(max(x, 1e-12))

def show_vibrato():
    for rate in (0, 1e3, 2e3, 3e3, 4e3, 5e3, 6e3):
        d = run(vibrato(rate), "tran 1m 6 3 1m uic", "v(out) v(e) v(k)")
        f = pitch(d[:, 0], d[:, 1])
        h = harmonics(d[:, 0], d[:, 1], f) if f else [0, 0, 0]
        off = run(vibrato(rate, False), "tran 1m 6 3 1m uic", "v(out)")
        print(f"R28 {rate / 1e3:.0f} k: {f:.3f} Hz, {h[0]:.4f} V on the wire, 2nd {db(h[1] / max(h[0], 1e-9)):.1f} dB, 3rd {db(h[2] / max(h[0], 1e-9)):.1f} dB; the emitter {d[:, 2].min():.2f} to {d[:, 2].max():.2f} V; switched off {1e3 * np.ptp(off[:, 1]) / 2:.2f} mV")

def show_tone():
    want = [50, 100, 200, 400, 800, 1600, 3200, 6400, 12800]
    for name, kw in {"flute": dict(reed=0), "reed": dict(flute=0), "both": {}, "both at 4": dict(flute=4, reed=4), "feet at 4": dict(feet=4), "feet at 1": dict(feet=1)}.items():
        d = run(preamp("DC 0 AC 1", **kw), "op\nac dec 40 20 20k", "vm(white) vm(last) vm(out)", 30)
        for k, node in enumerate(("first", "second")): print(f"{name:10} {node:6}", " ".join(f"{db(np.interp(f, d[:, 0], d[:, k + 1])):7.2f}" for f in want))
    d = run(preamp("DC 0"), "op", "v(co18) v(co19) v(su18)", 30)
    print("collectors and the supply at rest:", d[0, 1:])

def many(work, cases):
    """Several ngspice at a time, as many as the queue gives."""
    with ThreadPoolExecutor(int(os.environ.get("SYNTH_CORES", 1))) as pool: yield from pool.map(work, cases)

def show_loud():
    """After 2 s, because the coupling capacitors take more than one to settle under a loud tone."""
    def one(case):
        (name, hz, kw), v = case
        d = run(preamp(f"SIN(0 {v} {hz})", **kw), f"tran {0.01 / hz} 2 {2 - 8 / hz} {0.01 / hz}", "v(white) v(last)", 90)
        a, b = (harmonics(d[:, 0], d[:, k], hz) for k in (1, 2))
        return f"{name:10} {hz} Hz {v:5} V: first {a[0]:.4f} V " + " ".join(f"{db(x / a[0]):6.1f}" for x in a[1:4]) + f"; second {b[0]:.4f} V " + " ".join(f"{db(x / b[0]):6.1f}" for x in b[1:4])
    tones = ("both", 400, {}), ("flute", 200, dict(reed=0)), ("reed", 1000, dict(flute=0)), ("both at 4", 400, dict(flute=4, reed=4))
    for line in many(one, [(t, v) for t in tones for v in (0.05, 0.2, 0.5, 1.0, 2.0)]): print(line, flush=True)

# what our own solver tunes the cards with, and volts of the vibrato's wire, which all twelve share, with the vibrato off
COILS = (pathlib.Path(__file__).parent.parent / "plugins/organvo66/src/circuits/coils.rs").read_text()
HENRIES = [float(x) for x in re.search(r"HENRIES: .*= \[(.*)\]", COILS)[1].split(",")]
REST = float(re.search(r"REST: f64 = (.*);", COILS)[1])
def solved(n, end=125, **kw):
    """Hertz of the highest output, and the first harmonics of all seven, from 45 ms after switching on to `end`."""
    net = card(n, HENRIES[n], vibrato=f"DC {REST}", **kw)
    d = run(net, f"tran 1u {end}m 45m 0.5u uic", " ".join(["v(k2)"] + [f"v(o{i})" for i in range(7)] + ["v(d6)"]), 150)
    t, y = d[:, 0], d[:, 1:].T
    top, low = pitch(t, y[0]), pitch(t, y[8])
    return top, top / low, [harmonics(t, y[1 + i], low * 2 ** (6 - i), 8) for i in range(7)]
def show_waves():
    """Writes what the tests compare the cards with: volts of each first harmonic, and the next seven in decibels below it."""
    which = [int(n) for n in sys.argv[2:]] or range(12)
    def one(n):
        hz, count, waves = solved(n, end=105 if n < 2 else 85)
        rows = "".join(f"        [{w[0]:.4f}, " + ", ".join(f"{db(x / w[0]):.1f}" for x in w[1:len(w)]) + "],\n" for w in waves)
        return f"    // {NOTES[n]}: {1200 * np.log2(hz / MASTER_HZ(n)):+.1f} cents; {count:.3f} cycles of the oscillator in one of the lowest flip-flop\n    [\n{rows}    ],\n"
    for text in many(one, which): print(text, end="", flush=True)
def show_doubts():
    cases = {"as in the plug-in": {}, "gains 90 and 90": dict(gains=(90, 90)), "gains 300 and 180": dict(gains=(300, 180)), "no charge in the transistors": dict(extra=""), "ten times slower ones": dict(extra="CJE=25p CJC=15p TF=5n TR=500n"),
             "halves of the coil joined by 0.5": dict(k=0.5), "by 0.9": dict(k=0.9), "47 k to the keys": dict(isolator=47e3), "220 k": dict(isolator=220e3), "8 V": dict(supply=8.0), "9 V": dict(supply=9.0)}
    results = many(lambda kw: solved(9, end=90, **kw), cases.values())
    hz, _, usual = next(results)
    for name, (now, count, waves) in zip(list(cases)[1:], results):
        # the harmonics from the second to the eighth that are within 40 dB of the first: how far each moves against it
        far = [[abs(db(a / w[0]) - db(b / u[0])) for a, b in zip(w[1:], u[1:]) if db(b / u[0]) > -40] for w, u in zip(waves, usual)]
        first = [db(w[0] / u[0]) for w, u in zip(waves, usual)]
        print(f"{name:34} pitch {1200 * np.log2(now / hz):+4.0f} cents; firsts {min(first):+.2f} to {max(first):+.2f} dB; harmonics of the highest output within {max(far[0]):.2f} dB, of the other six {max(max(f) for f in far[1:]):.2f}; {count:.0f} cycles to one of the lowest", flush=True)
def show_pull():
    volts = (0, -2, -1, 1, 2)
    for n in (3, 9):
        f = list(many(lambda v: pitch(*run(card(n, HENRIES[n], vibrato=f"DC {REST + v}"), "tran 1u 40m 20m 0.5u uic", "v(k2)", 60).T), volts))
        print(NOTES[n], " ".join(f"{v:+d} V: {12 * np.log2(x / f[0]):+.4f}" for v, x in zip(volts[1:], f[1:])), "semitones")
def show_loaded():
    """A card without its flip-flops on the vibrato's oscillator. All parts of that have twelve times the impedance, so that one card stands for all twelve."""
    s = 12
    def one(n):
        net = card(n, HENRIES[n], dividers=0).replace("Vv vib 0 DC 0\n", "") + model("qv", 130).replace("IS=1e-14", f"IS={1e-14 / s}") + f"""R23 vcc vk {5.6e3 * s}
R27 vk vb {390e3 * s}
C30 vk vp {2e-6 / s}
R28 vp 0 {3e3 * s}
C29 vp vs {2e-6 / s}
R26 vs 0 {5.6e3 * s}
C28 vs vb {2e-6 / s}
Q17 vk vb 0 qv
R24 vk vb2 {220e3 * s}
Q16 vcc vb2 ve qv
R25 ve 0 {5.6e3 * s}
C27 ve vib {25e-6 / s}
C31 vib 0 {0.1e-6 / s}
.ic v(vk)=3 v(vb)=0.6 v(vp)=0.5 v(vs)=0 v(ve)=2.4 v(vib)={REST}
"""
        d = run(net, "tran 2u 0.9 0.55 2u uic", "v(k2) v(vib)", 100)
        t, y = d[:, 0], d[:, 1]
        i = np.flatnonzero((y[:-1] < 3) & (y[1:] >= 3))
        at = t[i] + (3 - y[i]) / (y[i + 1] - y[i]) * (t[i + 1] - t[i])
        cents = 1200 * np.log2(16 / (at[16:] - at[:-16]) / MASTER_HZ(n))
        return f"{NOTES[n]}: {np.ptp(cents) / 2:.1f} cents either way; the wire from {d[:, 2].min():.2f} to {d[:, 2].max():.2f} V"
    for line in many(one, [int(n) for n in sys.argv[2:]] or (3, 9)): print(line, flush=True)
def show_wiring():
    """The rows of resistors are the same as six resistances in ours, so those are listed as different parts: the gains below say whether they do the same."""
    import spice
    mine = spice.ours("organvo66", "circuits::preamp::tests::netlist")
    net = "* the organ's preamplifiers\n.options temp=26.826 tnom=26.826\n" + preamp("DC 0").replace("Vin in 0 DC 0\nRin in bus 1500.0\n", "Iin 0 pink DC 0 AC 1\n")
    spice.compare(net, mine, ("v(last)", spice.outputs(mine)[0]), inputs=("pink", "vcc"))

if __name__ == "__main__" and sys.argv[1] in ("waves", "pull", "doubts", "vibrato", "tone", "loud", "loaded", "wiring"):
    dict(waves=show_waves, pull=show_pull, doubts=show_doubts, vibrato=show_vibrato, tone=show_tone, loud=show_loud, loaded=show_loaded, wiring=show_wiring)[sys.argv[1]]()
elif __name__ == "__main__":
    n, h = int(sys.argv[2]), float(sys.argv[3])
    div = int(sys.argv[4]) if len(sys.argv) > 4 else 2
    cols = "v(m) v(b) v(k2) v(t0) v(a) v(rail) " + " ".join(f"v(d{i}) v(o{i})" for i in range(1, div + 1))
    d = run(card(n, h, dividers=div), "tran 1u 30m 10m 1u uic", cols)
    t = d[:, 0]
    print(NOTES[n], h, "want", round(MASTER_HZ(n), 1))
    for name, y in zip(cols.split(), d[:, 1:].T): print(f"{name:8} {pitch(t, y):9.1f} Hz  {y.min():7.3f} .. {y.max():7.3f} mean {y.mean():6.3f}")
