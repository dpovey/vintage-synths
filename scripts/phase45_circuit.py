# /// script
# dependencies = ["numpy"]
# ///
"""The MXR Phase 45 in ngspice, as phase_circuit.py has the Phase 90: its sound path, its oscillator, and what the values that no drawing settles do to both.
notes/phase-mx75.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/phase45_circuit.py            all the tables but `wiring`
  uv run scripts/phase45_circuit.py NAME...    only these: rest, turns, wave, sweep, spread, bend, chips, stops, tested
  uv run scripts/phase45_circuit.py wiring     whether the circuits that the solver plays have the same parts at the same places as these, and the same gains
"""
import sys
import numpy as np
import phase_circuit as ninety
import spice
from phase_circuit import SHUT, SUPPLY, chip
from spice import db, run, together

# The zener is a 4.7 V one at 20 mA, and gets half a milliampere. Two builders' units rest at 4.0 and 3.6 V; the first has the drawing's zener. From its two points, 0.194 V for each factor e
HALF, ZENER = 4.0, 0.194 / 0.5e-3
# how low and how high a TL072 goes on 9 V with 10 k on it: 1 V short of its supplies, by figure 5-44 of TI's data sheet, whose line is 1.5 V short at +-15 V
LOW, HIGH = 1.0, 8.0
# what the transistors conduct, amperes for a volt squared, and how far above what shuts them the gates are at their lowest, by the trimmer: as fitted to one real pedal by
# scripts/phase45_recording.py. phase_circuit.py's transistor is from another's
BETA, LEAST = .41e-3, -.03
# from the trimmer's wiper to the gates: 1 M, and what the trimmer itself comes to where it is set
TO_WIPER = 1e6 + 60e3
# the capacitor's lowest volts at the slowest speed
LOWEST = 3.328

def wiper(least, half=HALF, shut=SHUT, lowest=LOWEST):
    """Volts of the trimmer without its load, that let the gates down to so far above what shuts the transistors."""
    gate = half - shut + least
    return gate - (lowest - gate) * TO_WIPER / 3.9e6

def net(source="AC 1", above=.1, beta=BETA, shut=SHUT, shuts=None, zener=ZENER, fed=True, farads=47e-9, ideal=False, first=False, half=HALF, **amp):
    """From the jack to the socket, with the gates held `above` what shuts the transistors. `fed`: whether half of what each transistor sees goes to its gate, as drawn.
    `ideal`: the stages' op-amps have no limits; `first`: nor has the one before them."""
    amp = dict(hertz=3e6, slew=13e6, low=LOW, high=HIGH) | amp
    text = f"""* the sound
.options temp=26.826 tnom=26.826
Vs vcc 0 {SUPPLY}
Vi in 0 DC 0 {source}
Vz z 0 {half - (SUPPLY - half) / 10e3 * zener}
Rz z half {zener}
R16 vcc half 10k
C7 half 0 10u
Vw w 0 {half + above - shut}
Vc c 0 {half + above - shut}
R19 w bus {TO_WIPER}
R25 c bus 3.9meg
C8 bus half 47n
C1 in a 10n
R1 a b 10k
R3 b half 470k
R4 n s0 10k
R2 n half 20k
{chip('1', 'b', 'n', 's0', first, **amp)}"""
    for i in range(2):
        text += f"""Ra{i} s{i} m{i} 10k
Rb{i} m{i} s{i + 1} 10k
Cs{i} s{i} p{i} {farads}
Rc{i} p{i} t{i} 10k
Rd{i} t{i} half 10k
Cg{i} {f't{i}' if fed else 'half'} g{i} 10n
Rg{i} bus g{i} 470k
.model j{i} njf(VTO=-{shuts[i] if shuts else shut} BETA={beta})
J{i} p{i} g{i} half j{i}
{chip(str(i + 2), f'p{i}', f'm{i}', f's{i + 1}', ideal, **amp)}"""
    return text + """R9 s2 k 10k
R10 s0 k 10k
C4 k o 47n
R11 o 0 150k
"""

def turning(speed=5e3, least=LEAST, swing=(LOW, HIGH), farads=10e-6, series=7.5e3, half=HALF, like=dict(hertz=3e6, slew=13e6, sharp=True)):
    """The oscillator and what it does to the gates. `speed`: ohms of the pot. The two gates' own resistors and capacitors hang on it too."""
    return f"""* the oscillator
Vs vcc 0 {SUPPLY}
Vh half 0 {half}
R24 out r {series}
R27 r c {max(speed, 1)}
C10 c 0 {farads} IC=3.6
R20 c m 150k
C9 m out 10n IC=0
R21 vcc p 150k
R23 p 0 150k
R22 out p 150k
{chip('6', 'p', 'm', 'out', low=swing[0], high=swing[1], **like)}
Vw w 0 {wiper(least, half)}
R19 w bus {TO_WIPER}
R25 c bus 3.9meg
C8 bus half 47n IC=-2
R17 bus g0 470k
C5 g0 half 10n IC=-2
R18 bus g1 470k
C6 g1 half 10n IC=-2
R99 gate g0 1
"""
def one_turn(speed, **k):
    return ninety.one_turn(speed, made=turning, rough=1.4 * 10e-6 * (7.5e3 + speed) + .12, **k)
def notches(**k): return ninety.notches(made=net, **k)
def tone(*a, **k): return ninety.tone(*a, made=net, **k)

def rest():
    print("volts at rest. Two builders': half 4.0 and the input's (+) 3.8, with 9.4 V; 3.6 and 3.46, with 9.16")
    print(" ", " ".join(f"{n} {x:.2f}" for n, x in zip("half b s0 s2 o".split(), run(net(), "op", "v(half) v(b) v(s0) v(s2) v(o)")[0][1:])))
def say(speed, **k):
    hz, c, g, o = one_turn(speed, **k)
    if not hz: return "doesn't turn"
    return f"{hz:.3f} Hz; capacitor {c.min():.3f} to {c.max():.3f} V, rising {100 * np.argmax(c) / len(c):.0f} % of a turn; gates {g.min():.3f} to {g.max():.3f} V, {1e3 * np.ptp(g):.0f} mV"
def turns():
    print("the pot's ohms: how it turns")
    speeds = (500e3, 200e3, 50e3, 20e3, 5e3, 0)
    for s, x in zip(speeds, together(say, [(s,) for s in speeds])): print(f"  {s:8.0f}: {x}")
    changes = {"chip to 1.5 and 7.5 V": dict(swing=(1.5, 7.5)), "to 0.5 and 8.5 V": dict(swing=(.5, 8.5)), "to 1.5 and 8.5 V": dict(swing=(1.5, 8.5)), "half at 3.6 V": dict(half=3.6), "8 uF for 10": dict(farads=8e-6)}
    jobs = [(s, k) for k in changes.values() for s in (500e3, 0)]
    found = together(lambda s, k: say(s, **k), jobs)
    for i, n in enumerate(changes): print(f"  {n}:\n    500 k: {found[2 * i]}\n    0:     {found[2 * i + 1]}")
def stops(): ninety.stops(turning, lambda s: 1.4 * 10e-6 * (7.5e3 + s) + .12, dict(hertz=3e6, slew=13e6))

def wave():
    print("one turn of the oscillator, from its lowest: the capacitor's volts and the gates' above what shuts them, at 16 moments; the first five harmonics of the gates', dB")
    speeds = (500e3, 30e3, 0)
    for hz, c, g, _ in together(one_turn, [(s,) for s in speeds]):
        h = np.abs(np.fft.rfft(g))[1:6]
        print(f"  {hz:.3f} Hz:", " ".join(f"{x:.2f}" for x in c[::64])); print("            ", " ".join(f"{x + SHUT:.3f}" for x in g[::64])); print("            ", " ".join(f"{x:.1f}" for x in db(h / h[0])))
def ends(speed=500e3, **k):
    """The notch at the ends of a sweep: hertz and dB."""
    swept = {n: k[n] for n in ("half", "least", "swing") if n in k}; path = {n: k[n] for n in ("shut", "beta", "shuts", "farads", "half") if n in k}
    _, _, g, _ = one_turn(speed, **swept)
    return [[(round(hz), round(y)) for hz, y in notches(above=x + SHUT, ideal=True, first=True, **path)[0]] for x in (g.min(), g.max())]
def sweep():
    print("the notch at the ends of a turn: hertz and dB")
    speeds = (500e3, 30e3, 0)
    for s, e in zip(speeds, together(ends, [(s,) for s in speeds])): print(f"  {s:.0f} ohms: {e[0]} to {e[1]}")
def spread():
    """What one step either way of each uncertain value does, at the slowest speed. With other transistors the trimmer is set anew."""
    print("the notch at the ends of a turn, with one value changed")
    rows = {"as played": {}, "shut by 1.3 V (least by the data sheet)": dict(shut=1.3), "shut by 3.5 V (most)": dict(shut=3.5), "a volt squared gives 0.33 mA": dict(beta=.33e-3), "0.75 mA": dict(beta=.75e-3), "1.21 mA, as in the Phase 90's clone": dict(beta=1.21e-3),
            "the trimmer 20 mV lower": dict(least=LEAST - .02), "20 mV higher": dict(least=LEAST + .02), "100 mV higher": dict(least=LEAST + .1), "two that differ by 25 mV": dict(shuts=[SHUT - .0125, SHUT + .0125]),
            "by 100 mV": dict(shuts=[SHUT - .05, SHUT + .05]), "the chip to 1.5 and 7.5 V, the trimmer as it is": dict(swing=(1.5, 7.5)), "half at 3.6 V": dict(half=3.6)}
    for n, e in zip(rows, together(lambda k: ends(**k), [(k,) for k in rows.values()])): print(f"  {n}: {e[0]} to {e[1]}")
def bend():
    print("harmonics 2 to 5, dB, as drawn and with the gates' capacitors at half the supply instead")
    jobs = [(a, hz, x, f) for a in (.05, .15, .4) for hz, x in ((200, .3), (1000, .3), (1000, 1)) for f in (True, False)]
    for (a, hz, x, f), y in zip(jobs, together(lambda a, hz, x, f: tone(x, hz, above=a, fed=f, ideal=True, first=True), jobs)): print(f"  gates {a} V, {hz} Hz, {x} V, {'as drawn' if f else 'not fed '}: {y[0]:.3f} V, {' '.join(f'{z:.1f}' for z in db(y[1:] / y[0]))}")
def chips():
    print("harmonics 2 to 5 of a tone of 1 kHz, dB, with chips as fast and as short of the supply as a TL072, and with ideal ones")
    jobs = [(a, x, i) for a in (.05, .2) for x in (.3, 1, 1.5) for i in (False, True)]
    for (a, x, i), y in zip(jobs, together(lambda a, x, i: tone(x, above=a, ideal=i, first=i), jobs)): print(f"  gates {a} V, {x} V, {'ideal' if i else 'TL072'}: {y[0]:.3f} V, {' '.join(f'{z:.1f}' for z in db(y[1:] / y[0]))}")

def tested():
    """What crates/synth-dsp/src/fx/fortyfive_tests.rs holds the solver against. No op-amp has limits here, as in phase_circuit.py."""
    where = (.02, .1, .3)
    print("// the gates' volts above what shuts, and dB at 30, 100, 300, 1000, 3000 and 8000 Hz")
    for a, d in zip(where, together(lambda a: run(net(above=a, ideal=True, first=True), "ac dec 100 10 100k", "vdb(o)"), [(a,) for a in where])): print(f"    ({a}, {[round(float(np.interp(np.log(f), np.log(d[:, 0]), d[:, 1])), 2) for f in (30, 100, 300, 1000, 3000, 8000)]}),")
    jobs = [(a, hz, x) for a in where for hz, x in ((200, .3), (1000, .1), (1000, .5), (1000, 1), (3000, 1))]
    print("// the same, hertz and volts in; volts of the first harmonic, and the second to the fifth below it")
    for (a, hz, x), y in zip(jobs, together(lambda a, hz, x: tone(x, hz, wait=.4, turns=6, above=a, ideal=True, first=True), jobs)): print(f"    ({a}, {hz}.0, {float(x)}, [{y[0]:.4f}, {', '.join(f'{z:.1f}' for z in db(y[1:] / y[0]))}]),")
    print("// 3 V with the gates 0.3 V above what shuts, where the input's chip stops at once: hertz, volts of the first harmonic, and the second and third below it")
    for hz, y in zip((200, 1000), together(lambda hz: tone(3, hz, wait=.4, turns=6, above=.3, ideal=True, sharp=True), [(200,), (1000,)])): print(f"    ({hz}.0, [{y[0]:.4f}, {', '.join(f'{z:.1f}' for z in db(y[1:3] / y[0]))}]),")
    print("// the pot's ohms, turns a second, and the least and most volts of the capacitor and of the gates")
    speeds = (0, 5e3, 20e3, 100e3, 500e3)
    for s, (hz, c, g, _) in zip(speeds, together(one_turn, [(s,) for s in speeds])): print(f"    ({float(s)}, {hz:.4f}, [{c.min():.3f}, {c.max():.3f}, {g.min():.4f}, {g.max():.4f}]),")

def wiring():
    mine = spice.ours("synth-dsp", "fx::fortyfive::tests::netlist_of_the_sound_path")
    spice.compare(net(above=.1, ideal=True, first=True), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in", "vcc", "z", "w", "c"))
    print("\nthe oscillator:"); mine = spice.ours("synth-dsp", "fx::fortyfive::tests::netlist_of_the_oscillator")
    spice.compare(turning(500e3, like=dict(hertz=2e4)), mine, inputs=("vcc", "half", "w"))

# for `scripts/fxmatch.py`, with the gates held
UNIT = spice.Unit(net=lambda above=.1, shut=SHUT, beta=BETA, **k: net(above=above, shut=shut, beta=beta, **k), out="v(o)", settings={n: dict(above=a, shut=SHUT, beta=BETA) for n, a in (("low", .02), ("mid", .1), ("high", .3))},
                  plays=("synth-dsp", "fx::fortyfive::tests::plays"), alike={"ideal": True}, volts=(.03, .1, .3, 1))

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "turns", "wave", "sweep", "spread", "bend", "chips", "stops", "tested"]: globals()[name]()
