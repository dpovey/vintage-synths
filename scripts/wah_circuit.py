# /// script
# dependencies = ["numpy"]
# ///
"""The Cry Baby's sound path in ngspice, held against what was measured on a real one (`scripts/measured/wah-*.txt`), and `crates/synth-dsp/src/fx/wah_circuit.rs` against
that. notes/wah-du82.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/wah_circuit.py            all the tables but `wiring`; the tests in wah_tests.rs hold the numbers of `levels`, `harmonics` and `sweep`
  uv run scripts/wah_circuit.py NAME...    only these: rest, measured, coil, parts, loud, peaks, levels, harmonics, sweep
  uv run scripts/wah_circuit.py wiring     whether the circuit that the solver plays has the same parts at the same places as this one, and the same gains
"""
import pathlib, sys
import numpy as np
import spice
from spice import db, run, together

HERE = pathlib.Path(__file__).resolve().parent
# how much of the pot lies between its live end and its wiper, where the pedal was measured
SHARES = {"heel": .008, "middle": .57, "toe": .999}
def measured(name): return np.loadtxt(HERE / "measured" / f"wah-{name}.txt")

def net(source="AC 1", wiper=.57, supply=8.15, wire=55, coil=.5, loss=None, gain=1430, leak=20.3e-15, early="", junctions="", buffer=True, load=None):
    """The whole pedal. `wire`: the coil's resistance; `loss`: a resistor beside the coil, for its core; without `buffer` it is the part that the paper analyses."""
    first = """Ci1 in b0 10n
Ri1 b0 0 2.2meg
Ci2 b0 0 22p
Ri2 b0 c0 1.8meg
Ri3 vcc c0 1k
Q0a c0 b0 m0 half
Q0b c0 m0 e0 half
Ri4 e0 0 10k""" if buffer else "Rj in e0 1m"
    # the solver has every junction at 26.8 degrees; ngspice's usual 27 moves the peak by a hair
    return f"""* the wah
.options temp=26.826 tnom=26.826
.model q npn(IS={leak} BF={gain} BR=4 {early} {junctions})
.model half npn(IS=1e-14 BF=100 BR=4 {early})
Vs vcc 0 {supply}
Vi in 0 DC 0 {source}
{first}
R1 e0 j 68k
C1 j b 10n
Q1 k b e q
R2 vcc k 22k
R3 e 0 390
R4 k t 470k
C2 t 0 4.7u
R8 t 0 82k
L1 t w {coil}
Rw w x {max(wire, 1e-3)}
R7 t x 33k
R6 b x 1.5k
C3 x f 10n
Q2 h g f q
R10 vcc h 1k
R9 f 0 10k
R5 k g 470k
C4 k o 220n
Rp1 o p {1e5 * wiper}
Rp2 p 0 {1e5 * (1 - wiper)}
C5 p g 220n
{f"Rl t x {loss}" if loss else ""}
{f"Ro o 0 {load}" if load else ""}
"""

def rest():
    names = ["b0", "c0", "e0", "k", "t", "e", "g", "f"]
    print("volts at rest; the analysis at 9 V has c0 8.6, e0 3, k 4.9, t 0.6, e 0.06, g 4.3; a real Vox-type one, k 4.14 and g 3.64")
    for supply in (8.15, 9):
        d = run(net(supply=supply), "op", " ".join(f"v({n})" for n in names))[0][1:]
        print(f"  {supply} V:", " ".join(f"{n} {x:.2f}" for n, x in zip(names, d)))

def off(name, **changed):
    """By how many dB the circuit is louder than the measured one, at each of the frequencies that were measured."""
    at = measured(name)
    d = run(net(wiper=SHARES[name], **changed), "ac dec 300 10 22k", "vm(o)")
    return at[:, 0], np.interp(np.log(at[:, 0]), np.log(d[:, 0]), db(d[:, 1])) - at[:, 1]
def table(rows):
    """For each change: dB rms over all frequencies, and over the two octaves round the peak, for each curve."""
    jobs = [(changed, name) for changed in rows.values() for name in SHARES]
    found = iter(together(lambda changed, name: off(name, **changed), jobs))
    rms = lambda x: np.sqrt(np.mean(x ** 2))
    print(f"{'dB rms off the measured, all and near the peak':<58}" + "".join(f"{n:>14}" for n in SHARES))
    for row in rows:
        cells = []
        for name in SHARES:
            hz, e = next(found)
            top = measured(name); top = top[top[:, 1].argmax(), 0]
            cells.append(f"{rms(e):.2f} {rms(e[(hz > top / 2) & (hz < top * 2)]):.2f}")
        print(f"  {row:<56}" + "".join(f"{c:>14}" for c in cells))
def measured_():
    print("the circuit less the measured one, dB")
    for name in SHARES:
        hz, e = off(name)
        print(f"  {name}:", " ".join(f"{f:.0f}:{x:+.1f}" for f, x in list(zip(hz, e))[::9]), f"; at most {np.abs(e).max():.1f}")
def coil():
    print("the coil: what its wire or its core would have to be")
    table({f"wire {w} ohms": dict(wire=w) for w in (0, 15, 30, 45, 55, 65, 80, 110)} | {f"no wire, a core of {l // 1000} k": dict(wire=0, loss=l) for l in (30_000, 37_000, 50_000, 100_000)}
          | {"wire 55 and a core of 200 k": dict(loss=2e5), "0.512 H, wire 53": dict(coil=.512, wire=53)})
def parts():
    print("what else could be wrong")
    table({"as played": {}, "without the input's follower": dict(buffer=False), "supply 9 V": dict(supply=9), "gain 500": dict(gain=500), "Early effect, 100 V": dict(early="VAF=100"),
           "junctions of 6 and 3 pF": dict(junctions="CJE=6p CJC=3p"), "an input of 1 M after it": dict(load=1e6)})

def tone(volts, hz, wiper, turns=20, wait=.6, **changed):
    """Volts of the first ten harmonics that a sine of so many volts peak comes out with, and the most milliamperes through the coil."""
    step = 1 / hz / 400
    d = run(net(source=f"SIN(0 {volts} {hz})", wiper=wiper, **changed), f"tran {step} {wait + turns / hz} {wait} {step}", "v(o) i(L1)")
    at = d[0, 0] + np.arange(8000) / 8000 * turns / hz
    y = np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * n for n in range(1, 11)]] / 4000
    return y, 1e3 * np.abs(d[:, 2]).max()
def loud():
    at = measured("loud")
    print("719 Hz, the pot at 0.770: dB in, dB out and distortion as measured, and by how much the circuit's are more; its coil's milliamperes")
    levels = at[[0, 25, 50, 62, 75, 87, 99]]
    for name, changed in (("as played", {}), ("supply 9 V", dict(supply=9))):
        for (x, y, t), (h, ma) in zip(levels, together(lambda x: tone(2 ** .5 * 10 ** (x / 20), 719, .77, **changed), [(x,) for x, _, _ in levels])):
            rms = np.sqrt((h ** 2).sum() / 2)
            print(f"  {name}, {x:6.1f}: {y:6.1f} {t:6.1f}; {db(rms) - y:+.1f} {db(np.sqrt((h[1:] ** 2).sum()) / h[0]) - t:+.1f}; {ma:.2f} mA")

def peaks():
    """Where the peak is, how high, and how narrow (its frequency over its width at 3 dB down)."""
    def one(wiper):
        d = run(net(wiper=wiper), "ac dec 2000 200 6000", "vm(o)"); f, x = d[:, 0], db(d[:, 1]); i = x.argmax()
        wide = f[x > x[i] - 3]
        return f"  {wiper:.3f}: {f[i]:.0f} Hz, {x[i]:.1f} dB, Q {f[i] / (wide[-1] - wide[0]):.1f}"
    # the pedal's travel by a pot that has a quarter left at the middle, as in wah.rs
    share = lambda x: .008 + .991 * (9 - 9 ** (1 - x)) / 8
    travel = np.arange(0, 1.01, .125)
    print("the peak, by the pedal's travel from the heel, with the pot's share:")
    for x, y in zip(travel, together(one, [(share(x),) for x in travel])): print(f"  {x:.3f}{y}")

HERTZ = [30, 100, 300, 1000, 3000, 8000]
def levels():
    print(f"dB at {HERTZ} Hz:")
    for name, wiper in SHARES.items():
        print(f"  {name}", [round(float(db(run(net(wiper=wiper), f"ac lin 1 {f} {f}", "vm(o)")[0][1])), 2) for f in HERTZ])
def harmonics():
    print("the pot, hertz, volts in: volts of the first harmonic out, and the second and third in dB below it")
    jobs = [(volts, hz, wiper) for wiper, hz in ((.008, 414), (.77, 720), (.999, 2200), (.77, 200)) for volts in (.05, .2, .5, 1, 3)]
    for (volts, hz, wiper), (h, ma) in zip(jobs, together(tone, jobs)):
        print(f"  ({wiper}, {hz}.0, {volts}, [{h[0]:.4f}, {db(h[1] / h[0]):.1f}, {db(h[2] / h[0]):.1f}]), // {ma:.2f} mA in the coil")

def sweep():
    """The pedal from heel to toe in a tenth of a second under a tone, with a pot that moves in ngspice too: volts out at some moments."""
    share = "(0.008+0.991*(9-pow(9,1-min(1,max(0,(time-1)*10))))/8)"
    moving = net(source="SIN(0 0.3 440)").replace(f"Rp1 o p {1e5 * .57}", f"Rp1 o p R='1e5*{share}'").replace(f"Rp2 p 0 {1e5 * (1 - .57)}", f"Rp2 p 0 R='1e5*(1-{share})'")
    assert moving.count("time") == 2
    d = run(moving, "tran 2u 1.2 0.99 2u", "v(o)")
    at = np.array([1.0, 1.013, 1.021, 1.032, 1.043, 1.054, 1.065, 1.076, 1.087, 1.098, 1.103, 1.111, 1.15])
    print("a tone of 440 Hz and 0.3 V, heel to toe from 1 to 1.1 s: seconds, volts out")
    print("  ", ", ".join(f"({t}, {y:.4f})" for t, y in zip(at, np.interp(at, d[:, 0], d[:, 1]))))

def wiring():
    mine = spice.ours("synth-dsp", "fx::wah::tests::netlist")
    spice.compare(net(), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in", "vcc"))

# for `scripts/fxmatch.py`. `wiper` is the share of the pot between its live end and its wiper
UNIT = spice.Unit(net=net, out="v(o)", settings={name: {"wiper": share} for name, share in SHARES.items()}, plays=("synth-dsp", "fx::wah::tests::plays"), listen=2)

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "measured", "coil", "parts", "loud", "peaks", "levels", "harmonics", "sweep"]: globals()["measured_" if name == "measured" else name]()
