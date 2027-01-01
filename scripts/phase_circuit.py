# /// script
# dependencies = ["numpy"]
# ///
"""The MXR Phase 90 in ngspice: its sound path, its oscillator, and what the values that no drawing settles do to both. notes/phase-mx74.md has the sources.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/phase_circuit.py            all the tables but `wiring`
  uv run scripts/phase_circuit.py NAME...    only these: rest, turns, wave, sweep, spread, firm, chips, tick, stops, tested
  uv run scripts/phase_circuit.py wiring     whether the circuits that the solver plays have the same parts at the same places as these, and the same gains
"""
import sys
import numpy as np
import spice
from spice import db, run, together

SUPPLY = 9
# The zener is a 5.1 V one at 20 mA, and gets 0.47. Two builders' units rest at 4.32 and about 4.4 V. The two points lie 0.78 V apart over a factor of 43 in current, so 0.208 V for each factor e
HALF, ZENER = 4.32, 0.208 / 0.47e-3
# what the mixer takes of that, so that half the supply is 4.32 V with it, as it was where it was measured
LOAD = 38.2e-6
# the transistor of the DAFx-14 paper's figure 5, within 0.6 V of its source: amperes for a volt squared, and the volts that shut it
BETA, SHUT = 1.21e-3, 2.18
# how low and how high a 741 goes: 1 V short of its supplies by its data sheet
LOW, HIGH = 1.0, 8.0
# how far above what shuts it the gate is at its lowest, by the trimmer
LEAST = 0.02
# from the trimmer's wiper to the gates: 1 M, and what the trimmer itself comes to where it is set
TO_WIPER = 1e6 + .2436 * 250e3
VERSIONS = {"script": dict(stage=22e3, feedback=None), "block": dict(stage=24e3, feedback=24e3)}
# between the oscillator's chip and its pot, which decides the fastest speed: read off photos of an early board and of a later one (the note's sources)
SERIES = {"script": 10e3, "block": 4.7e3}

def chip(name, plus, minus, out, ideal=False, hertz=1e6, slew=.5e6, low=LOW, high=HIGH, sharp=False):
    """An op-amp: without limits, or one that is as fast as a 741 and stops short of its supplies. Its stops give way over their last fiftieth, as the solver's `Curve::Limit` does, or `sharp`: over a millivolt."""
    if ideal: return f"Ex{name} {out} 0 {plus} {minus} 1e6\n"
    amps = 30e-12 * slew
    stops = (f"{1e3 * amps}*max(v(i{name})-{high},0)", f"{1e3 * amps}*max({low}-v(i{name}),0)") if sharp else (f"{amps}*max(1+(v(i{name})/{high}-1)*50,0)^2", f"{amps}*max(1+(({SUPPLY}-v(i{name}))/{SUPPLY - low}-1)*50,0)^2")
    return f"""Cx{name} i{name} 0 30p
Rx{name} i{name} 0 {2e5 / (2 * np.pi * hertz * 30e-12)}
Bx{name}a 0 i{name} I={amps}*tanh(v({plus},{minus})*{2 * np.pi * hertz * 30e-12 / amps})
Bx{name}b i{name} 0 I={stops[0]}
Bx{name}c 0 i{name} I={stops[1]}
Ex{name} {out} 0 i{name} 0 1
"""

def net(source="AC 1", above=.1, stage=22e3, feedback=None, beta=BETA, shut=SHUT, gain=100, zener=ZENER, farads=47e-9, shuts=None, ideal=False, first=False, **amp):
    """From the jack to the socket, with the gates held `above` what shuts the transistors. `shuts`: what shuts each of the four, if they aren't alike. `ideal`: the stages' op-amps have no limits; `first`: nor has the follower before them."""
    text = f"""* the sound
.options temp=26.826 tnom=26.826
.model q pnp(IS=1e-14 BF={gain} BR=4)
Vs vcc 0 {SUPPLY}
Vi in 0 DC 0 {source}
Vz z 0 {HALF - ((SUPPLY - HALF) / 10e3 - LOAD) * zener}
Rz z half {zener}
R16 vcc half 10k
C6 half 0 10u
Vw w 0 {HALF + above - shut}
Vc c 0 {HALF + above - shut}
R17 w gate {TO_WIPER}
R18 c gate 3.9meg
C10 gate half 47n
R1 in a 10k
C1 a b 10n
R2 b half 470k
{chip('1', 'b', 's0', 's0', first, **amp)}"""
    for i in range(4):
        text += f"""Ra{i} s{i} m{i} 10k
Rb{i} m{i} s{i + 1} 10k
Cs{i} s{i} p{i} {farads}
Rs{i} p{i} half {stage}
.model j{i} njf(VTO=-{shuts[i] if shuts else shut} BETA={beta})
J{i} p{i} gate half j{i}
{chip(str(i + 2), f'p{i}', f'm{i}', f's{i + 1}', ideal, **amp)}"""
    if feedback: text += f"R15 s4 m1 {feedback}\n"
    return text + f"""R24 s4 base 150k
R27 s0 base 150k
R26 base k 150k
Q5 k base half q
R28 k 0 56k
C9 k o 47n
R29 o 0 150k
"""

def turning(speed=4.7e3, least=LEAST, swing=(LOW, HIGH), farads=15e-6, series=4.7e3, amp="", half=HALF, zener=0, like=dict(sharp=True)):
    """The oscillator and what it does to the gates. `speed`: ohms of the pot; `least`: how far above what shuts the transistors the gates' lowest is at the slowest speed."""
    return f"""* the oscillator
Vs vcc 0 {SUPPLY}
{f"""Vz z 0 {half - (SUPPLY - half) / 10e3 * zener}
Rz z half {zener}
R16 vcc half 10k
C6 half 0 10u""" if zener else f"Vh half 0 {half}"}
R20 out r {series}
R21 r c {max(speed, 1)}
C7 c 0 {farads} IC=3
R19 c m 150k
C8 m out 10n IC=0
R25 out p 470k
R23 p half 150k
{chip('6', 'p', 'm', 'out', low=swing[0], high=swing[1], **like)}
Vw w 0 {wiper(least)}
R17 w gate {TO_WIPER}
R18 c gate 3.9meg
C10 gate half 47n IC=-2
"""
# the capacitor's lowest volts at the slowest speed
LOWEST = 3.51
def wiper(least):
    """Volts of the trimmer without its load, that let the gates down to so far above what shuts the transistors."""
    gate = HALF - SHUT + least
    return gate - (LOWEST - gate) * TO_WIPER / 3.9e6
def one_turn(speed, steps=1024, made=None, rough=None, fine=1, **k):
    """Turns a second, and a turn of the capacitor's volts and the gates', from the capacitor's lowest. `made`: another pedal's oscillator, and `rough` about how long its turn takes; `fine`: ngspice's steps so many times as short."""
    rough = rough or 2 * 15e-6 * (4.7e3 + speed) * .5 + .15
    end = 4 * rough + .5
    d = run((made or turning)(speed, **k), f"tran {rough / 4000} {end} 0 {rough / 2000 / fine} uic", "v(c) v(gate,half) v(out)")
    t = np.linspace(end - 2.7 * rough, end, 40000); c, g, o = (np.interp(t, d[:, 0], y) for y in d.T[1:])
    m = c - (c.max() + c.min()) / 2; up = np.flatnonzero((m[:-1] < 0) & (m[1:] >= 0))
    if len(up) < 2: return 0, None, None, None
    a, b = t[up[-2]], t[up[-1]]; at = a + np.arange(steps) / steps * (b - a)
    c, g, o = (np.interp(at, t, y) for y in (c, g, o)); i = -int(np.argmin(c))
    return 1 / (b - a), np.roll(c, i), np.roll(g, i), np.roll(o, i)

def notches(made=None, **k):
    d = run((made or net)(**k), "ac dec 400 20 20k", "vdb(o)")
    y = d[:, 1]; i = [n for n in range(1, len(y) - 1) if y[n] < y[n - 1] and y[n] < y[n + 1]]
    return [(float(d[n, 0]), float(y[n])) for n in i], float(y.max())
def tone(volts, hz=1000, turns=12, wait=.3, steps=300, count=5, made=None, **changed):
    """Volts of the first harmonics that a sine of so many volts peak comes out with."""
    step = 1 / hz / steps
    d = run((made or net)(source=f"SIN(0 {volts} {hz})", **changed), f"tran {step} {wait + turns / hz} {wait} {step}", "v(o)")
    at = d[0, 0] + np.arange(12000) / 12000 * turns / hz
    return np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * k for k in range(1, count + 1)]] / 6000

def rest():
    print("volts at rest; a builder's with 9.24 V: half 4.32, base 3.77, collector 2.65")
    names = "half base k s0 s4".split()
    for gain in (50, 100, 300): print(f"  gain {gain}:", " ".join(f"{n} {x:.2f}" for n, x in zip(names, run(net(gain=gain), "op", " ".join(f"v({n})" for n in names))[0][1:])))

def say(speed, **k):
    hz, c, g, o = one_turn(speed, **k)
    if not hz: return "doesn't turn"
    rise = np.argmax(c) / len(c)
    return f"{hz:.3f} Hz; capacitor {c.min():.2f} to {c.max():.2f} V, rising {100 * rise:.0f} % of a turn; gates {g.min():.3f} to {g.max():.3f} V, {1e3 * np.ptp(g):.0f} mV"
def turns():
    print("the pot's ohms: how it turns. The paper's clone: 0.18 and 4.8 to 5.2 turns a second at its ends")
    speeds = (500e3, 200e3, 50e3, 20e3, 5e3, 0)
    for s, x in zip(speeds, together(say, [(s,) for s in speeds])): print(f"  {s:8.0f}: {x}")
    changes = {"chip to 0.5 and 8.5 V": dict(swing=(.5, 8.5)), "chip to 1.5 and 7.5 V": dict(swing=(1.5, 7.5)), "half at 5.0 V": dict(half=5.0), "10 uF for 15": dict(farads=10e-6), "10 k for the 4.7 k, as on the early board": dict(series=1e4), "a half that gives way, with its 10 uF": dict(zener=ZENER)}
    jobs = [(s, k) for k in changes.values() for s in (500e3, 0)]
    found = together(lambda s, k: say(s, **k), jobs)
    for i, n in enumerate(changes): print(f"  {n}:\n    500 k: {found[2 * i]}\n    0:     {found[2 * i + 1]}")

def stops(made=None, rough=None, quick=dict(hertz=1e6)):
    """What the chip's model does to the sweep: with stops that give way over their last fiftieth, and with sharp ones, as slow as the solver's chip is and as quick as a real one."""
    speeds = (0, 20e3, 100e3, 500e3)
    chips = {"gives way, slow": dict(hertz=2e4), "gives way, quick": quick, "sharp, slow": dict(hertz=2e4, sharp=True), "sharp, quick": dict(quick, sharp=True)}
    jobs = [(s, n, fine) for s in speeds for n in chips for fine in ((1, 4) if n == "sharp, quick" else (1,))]
    found = dict(zip(jobs, together(lambda s, n, fine: one_turn(s, fine=fine, like=chips[n], **{k: v for k, v in dict(made=made, rough=rough and rough(s)).items() if v}), jobs)))
    print("the pot's ohms and the chip: turns a second and how far from the sharp, quick one; the capacitor's and the gates' least and most volts, and the harmonics 2 to 5 of the gates', dB")
    for (s, n, fine), (hz, c, g, o) in found.items():
        if not hz: print(f"  {s:6.0f} {n}: doesn't turn"); continue
        h = np.abs(np.fft.rfft(g))[1:6]; true = found[s, "sharp, quick", 1][0]
        print(f"  {s:6.0f} {n:16} {'finer' if fine > 1 else '':5} {hz:8.4f} {100 * (hz / true - 1):+6.2f} %  {c.min():.3f} {c.max():.3f}  {g.min():.4f} {g.max():.4f}  {' '.join(f'{x:.1f}' for x in db(h[1:] / h[0]))}  out {o.min():.3f} {o.max():.3f}")

def wave():
    print("one turn of the oscillator, from its lowest: the capacitor's volts and the gates' above what shuts them, at 16 moments; the first five harmonics of the gates', dB")
    for s in (500e3, 50e3, 0):
        hz, c, g, _ = one_turn(s); h = np.abs(np.fft.rfft(g))[1:6]
        print(f"  {hz:.3f} Hz:", " ".join(f"{x:.2f}" for x in c[::64])); print("            ", " ".join(f"{x + SHUT:.3f}" for x in g[::64])); print("            ", " ".join(f"{x:.1f}" for x in db(h / h[0])))
def ends(speed=500e3, **k):
    """The two notches at the ends of a sweep, hertz."""
    swept = {n: k[n] for n in ("half", "least", "swing", "zener", "series") if n in k}; path = {n: k[n] for n in ("shut", "beta", "stage", "feedback", "shuts", "farads") if n in k}
    _, _, g, _ = one_turn(speed, **swept)
    # the trimmer is set anew for other transistors, but not for four that differ
    return [[(round(hz), round(y)) for hz, y in notches(above=x + SHUT, ideal=True, **path)[0]] for x in (g.min(), g.max())]
def sweep():
    print("notches at the ends of a turn: hertz and dB")
    jobs = [(v, s) for v in VERSIONS for s in (500e3, 50e3, 0)]
    for (v, s), e in zip(jobs, together(lambda v, s: ends(s, series=SERIES[v], **VERSIONS[v]), jobs)): print(f"  {v}, {s:.0f} ohms: {e[0]} to {e[1]}")
def spread():
    """What one step either way of each uncertain value does, at the slowest speed. With other transistors the trimmer is set anew."""
    print("the older version's notches at the ends of a turn, with one value changed")
    rows = {"as played": {}, "shut by 1.3 V (least by the data sheet)": dict(shut=1.3), "shut by 3.5 V (most)": dict(shut=3.5), "a volt squared gives 0.8 mA": dict(beta=.8e-3), "1.6 mA": dict(beta=1.6e-3),
            "the trimmer 20 mV lower": dict(least=0.0), "20 mV higher": dict(least=.04), "100 mV higher": dict(least=.12), "four that differ by 25 mV from one to the next": dict(shuts=[SHUT + x for x in (-.0375, .0125, -.0125, .0375)]),
            "by 100 mV": dict(shuts=[SHUT + x for x in (-.15, .05, -.05, .15)]), "the chip to 0.5 and 8.5 V": dict(swing=(.5, 8.5)), "to 1.5 and 7.5 V": dict(swing=(1.5, 7.5)), "24 k in the stages": dict(stage=24e3)}
    for n, e in zip(rows, together(lambda k: ends(**k), [(k,) for k in rows.values()])): print(f"  {n}: {e[0]} to {e[1]}")
def chips():
    print("harmonics 2 to 5 of a tone of 1 kHz, dB, with chips as fast and as short of the supply as a 741, and with ideal stages behind the first")
    jobs = [(v, a, x, i) for v in VERSIONS for a in (.02, .15) for x in (.3, 1, 2, 3) for i in (False, True)]
    found = together(lambda v, a, x, i: tone(x, above=a, ideal=i, **VERSIONS[v]), jobs)
    for (v, a, x, i), y in zip(jobs, found): print(f"  {v}, gates {a} V, {x} V, {'ideal' if i else '741s '}: {y[0]:.3f} V, {' '.join(f'{z:.1f}' for z in db(y[1:] / y[0]))}")
def tick():
    """The oscillator's chip pulls at half the supply through 620 k each time it turns over; the plug-in leaves that out."""
    d = run(net(above=.1) + f"Vo lfo 0 PULSE({LOW} {HIGH} 1 5m 5m 1 2)\nRo lfo half 620k\n", "tran 0.1m 3 0.5", "v(o)")
    print(f"at the output, each time that the oscillator turns over: {1e6 * np.abs(d[:, 1]).max():.0f} uV")
def firm():
    print("what half the supply's give does: notches with it as it is, and as firm as a wire")
    jobs = [(v, a, z) for v in VERSIONS for a in (.02, .15) for z in (ZENER, 1e-3)]
    for (v, a, z), (n, top) in zip(jobs, together(lambda v, a, z: notches(above=a, zener=z, ideal=True, **VERSIONS[v]), jobs)): print(f"  {v}, gates {a} V, zener {z:.0f} ohms: {[(round(x), round(y, 1)) for x, y in n]}, most {top:.2f} dB")

def tested():
    """What crates/synth-dsp/src/fx/ninety_tests.rs holds the solver against. No op-amp has limits here: up to 2 V the first one doesn't come near its own, whose hard corners can bring ngspice to a halt."""
    where = [(v, a) for v in VERSIONS for a in (.02, .15)]
    curves = together(lambda v, a: run(net(above=a, ideal=True, first=True, **VERSIONS[v]), "ac dec 100 10 100k", "vdb(o)"), where)
    print("// the later version or not, the gates' volts above what shuts, and dB at 30, 100, 300, 1000, 3000 and 8000 Hz")
    for (v, a), d in zip(where, curves): print(f"    ({str(v == 'block').lower()}, {a}, {[round(float(np.interp(np.log(f), np.log(d[:, 0]), d[:, 1])), 2) for f in (30, 100, 300, 1000, 3000, 8000)]}),")
    jobs = [(v, a, hz, x) for v, a in where for hz, x in ((200, .3), (1000, .1), (1000, .5), (1000, 1), (1000, 2), (3000, 1))]
    print("// the same, hertz and volts in; volts of the first harmonic, and the second to the fifth below it")
    for (v, a, hz, x), y in zip(jobs, together(lambda v, a, hz, x: tone(x, hz, wait=.4, turns=6, above=a, ideal=True, first=True, **VERSIONS[v]), jobs)):
        print(f"    ({str(v == 'block').lower()}, {a}, {hz}.0, {float(x)}, [{y[0]:.4f}, {', '.join(f'{z:.1f}' for z in db(y[1:] / y[0]))}]),")
    speeds_()
def speeds_():
    print("// the pot's ohms, turns a second, and the least and most volts of the capacitor and of the gates")
    speeds = (0, 5e3, 5.3e3, 20e3, 100e3, 500e3)   # 5.3 k more is the older version's fastest
    for s, (hz, c, g, _) in zip(speeds, together(one_turn, [(s,) for s in speeds])): print(f"    ({float(s)}, {hz:.4f}, [{c.min():.3f}, {c.max():.3f}, {g.min():.4f}, {g.max():.4f}]),")

def wiring():
    for name, test in (("script", "older"), ("block", "later")):
        mine = spice.ours("synth-dsp", f"fx::ninety::tests::netlist_of_the_{test}_version")
        print(f"\n{name}:"); spice.compare(net(above=.1, ideal=True, first=True, **VERSIONS[name]), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in", "vcc", "z", "w", "c"))
    print("\nthe oscillator:"); mine = spice.ours("synth-dsp", "fx::ninety::tests::netlist_of_the_oscillator")
    spice.compare(turning(500e3, like=dict(hertz=2e4)), mine, inputs=("vcc", "half", "w"))

def played(above=.1, block=0, shut=SHUT, beta=BETA, source="AC 1", **k):
    return net(source=source, above=above, shut=shut, beta=beta, **VERSIONS["block" if block else "script"], **k)
# for `scripts/fxmatch.py`, with the gates held
UNIT = spice.Unit(net=played, out="v(o)", settings={f"{v}{n}": dict(above=a, block=b, shut=SHUT, beta=BETA) for v, b in (("script", 0), ("block", 1)) for n, a in (("low", .02), ("", .1), ("high", .3))},
                  plays=("synth-dsp", "fx::ninety::tests::plays"), alike={"ideal": True}, volts=(.03, .1, .3, 1, 2))

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "turns", "wave", "sweep", "spread", "firm", "chips", "tick", "stops", "tested"]: globals()[name]()
