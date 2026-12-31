# /// script
# dependencies = ["numpy"]
# ///
"""The Uni-Vibe's sound path in ngspice, transistor by transistor, to hold `crates/synth-dsp/src/fx/throb_circuit.rs` against.

ngspice shares no code with ours: whole Gummel-Poon transistors, steps as small as it needs. It shares the parts' values and the transistors' gain. It
also has their Early effect, which ours leaves out (`early` has what that changes). Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/vibe_circuit.py            all the tables; the test in throb_tests.rs holds the numbers of `levels` and `harmonics`
  uv run scripts/vibe_circuit.py NAME...    only these: rest, gains, notches, levels, harmonics, early; and of the other half of the pedal
                                            oscillator (as drawn, and with parts changed) and lamp (as we play it: the numbers in throb_tests.rs)
  uv run scripts/vibe_circuit.py wiring     whether the circuits that the solver plays have the same parts at the same places as those here, and the same gains
"""
import sys
import numpy as np
import spice
from spice import run, together

# the paper's table 1: each sensor's mean and least, and how loud a stage is by way of the sensor and by way of the capacitor
MEAN = [.405e6, .233e6, .29e6, .240e6]
BRIGHT = [12.7e3, 6.86e3, 7.69e3, 6.22e3]
DARK = [2.79e6, 2.59e6, 3.32e6, 4.16e6]
SENSOR_SIDE, CAPACITOR_SIDE = np.array([1.01, .98, .97, .95]), np.array([1.11, 1.09, 1.10, 1.09])
FARADS = [.015e-6, .22e-6, 470e-12, .0047e-6]

def net(ohms=MEAN, source="AC 1", supply=16, gain=300, split=3.3e3, junctions="", vibrato=False, early="VAF=100"):
    lines = [f"""* the sound path
.model q npn(IS=1e-14 BF={gain} BR=4 {early} {junctions})
V1 vcc 0 {supply}
Vi in 0 DC 0 {source}
R1 in j 22k
R3 j 0 47k
C1 j b1 1u
R5 vcc d 100k
C3 d 0 1u
R7 d k1 1.2meg
Q1 k1 b1 f q
R4 b1 q2e 1.2meg
Q2 b3 k1 q2e q
R6 q2e 0 6.8k
C2 q2e 0 1u
R10 vcc b3 47k
C4 b3 0 330p
Q3 c0 b3 e0 q
R11 vcc c0 4.7k
R9 e0 f {split}
R8 f 0 1.2k
C18 e0 dry 1u"""]
    for i in range(4):
        n, last = i + 1, i == 3
        lines.append(f"""Cp{n} c{i} g{n} {FARADS[i]}
Cd{n} e{i} l{n} 1u
Rl{n} l{n} g{n} {ohms[i] + 4.7e3}
Rb{n} g{n} s{n} 100k
Rt{n} vcc s{n} {68e3 if last else 100e3}
Ru{n} s{n} 0 47k
Cb{n} s{n} e{n} 1u""")
        lines.append("Qf vcc g4 e4 q\nRe4 e4 0 22k" if last else
                     f"Qa{n} vcc g{n} m{n} q\nQb{n} c{n} m{n} e{n} q\nRk{n} vcc c{n} 4.7k\nRe{n} e{n} 0 4.7k")
    lines.append(f"C17 e4 wet 1u\nR35 dry o 100k\nR36 wet o 100k\nR37 wet v 47k\nR38 v 0 220k\nRvolume {'v' if vibrato else 'o'} 0 100k")
    return "\n".join(lines) + "\n"

def rest():
    names = ["b1", "k1", "q2e", "b3", "e0", "c0", "g1", "e1", "c1", "g4", "e4"]
    for v in (15, 16, 17):
        d = run(net(supply=v), "op", " ".join(f"v({n})" for n in names))[0][1:]
        print(f"at rest from {v} V:", " ".join(f"{n} {x:.2f}" for n, x in zip(names, d)))

def gains():
    print("each stage at 1 kHz: by way of the sensor, by way of the capacitor, and the second over the first")
    print("measured       ", SENSOR_SIDE, CAPACITOR_SIDE, np.round(CAPACITOR_SIDE / SENSOR_SIDE, 3))
    columns = " ".join(f"vm(e{i}) vm(c{i}) vm(g{i + 1})" for i in range(4)) + " vm(b3)"
    of = [(split, gain) for split in (3.3e3, 3.9e3) for gain in (100, 300, 500)]
    for (split, gain), d in zip(of, together(lambda split, gain: run(net(split=split, gain=gain), "ac lin 1 1k 1k", columns)[0][1:], of)):
        e, k, g = d[0:12:3], d[1:12:3], d[2:12:3]
        # the preamplifier's two sides, then three stages' two sides over their bases
        base = np.r_[e[0], g[:3]]
        print(f"R {split:.0f} gain {gain}: ", np.round(e / base, 3), np.round(k / base, 3), np.round(k / e, 3), f"preamplifier {e[0]:.3f}")

def notches():
    for name, ohms in (("dark", DARK), ("mean", MEAN), ("bright", BRIGHT)):
        d = run(net(ohms), "ac dec 400 5 20k", "vm(o)"); f, x = d[:, 0], 20 * np.log10(d[:, 1] / 2.52 * 3 / 2)
        at = [i for i in range(20, len(x) - 20) if x[i] < -6 and x[i] == x[i - 20:i + 21].min()]
        print(f"notches, {name}:", ", ".join(f"{f[i]:.1f} Hz {x[i]:.1f} dB" for i in at))

HERTZ = [30, 100, 300, 1000, 3000, 8000]
def answers(ohms=MEAN, vibrato=False, **changed):
    """How loud a small sine is at each of `HERTZ`."""
    circuit = net(ohms, vibrato=vibrato, **changed)
    return [y[0][1] for y in together(run, [(circuit, f"ac lin 1 {f} {f}", "vm(v)" if vibrato else "vm(o)") for f in HERTZ])]
def levels():
    for junctions in ("", "CJE=10p CJC=3.5p"):
        for name, ohms in (("mean", MEAN), ("bright", BRIGHT)):
            print(f"dB at {HERTZ} Hz, {name}, {junctions or 'no junctions'}:")
            for vibrato in (False, True):
                y = answers(ohms, vibrato, junctions=junctions)
                print("   VIBRATO" if vibrato else "   CHORUS ", np.round(20 * np.log10(y), 2).tolist())

VOLTS = [.2, .5, 1, 1.5, 2, 4]
def harmonic(volts, vibrato, hz=1000, turns=20, **changed):
    step = 1 / hz / 400
    d = run(net(source=f"SIN(0 {volts} {hz})", vibrato=vibrato, **changed), f"tran {step} {3 + turns / hz} 3 {step}", "v(v)" if vibrato else "v(o)")
    at = d[0, 0] + np.arange(8000) / 8000 * turns / hz
    return np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * n for n in range(1, 6)]] / 4000
def harmonics():
    print("a tone of 1 kHz, sensors at their mean: volts, and harmonics 2 to 5 in dB below the first")
    of = [(volts, vibrato) for vibrato in (False, True) for volts in VOLTS]
    for (volts, vibrato), x in zip(of, together(harmonic, of)):
        print(f"  {volts} V in, {'VIBRATO' if vibrato else 'CHORUS'}: {x[0]:.4f}", np.round(20 * np.log10(x[1:] / x[0]), 1).tolist())

def early():
    print("what the Early effect changes: dB with it less without it")
    of = [(volts, vibrato, e) for vibrato in (False, True) for volts in (.5, 1, 2) for e in ("VAF=100", "")]
    bent = iter(together(lambda volts, vibrato, e: 20 * np.log10(harmonic(volts, vibrato, early=e)[:3]), of))
    for vibrato in (False, True):
        y = [answers(vibrato=vibrato, early=e) for e in ("VAF=100", "")]
        print("   VIBRATO" if vibrato else "   CHORUS ", np.round(20 * np.log10(np.divide(*y)), 2).tolist(), "at", HERTZ, "Hz")
        for volts in (.5, 1, 2):
            print(f"     {volts} V in: tone, 2nd and 3rd harmonic", np.round(next(bent) - next(bent), 2).tolist())

# a 1N4148, as the clone has, and one that drops 0.5 V at 10 uA. The original's are not known
SIGNAL_DIODE, DIODE = "IS=4e-9 N=1.9", "IS=1e-12 N=1.2"
# what we play: throb_oscillator.rs says why
PLAYED = {"series": 2.2e3, "gain": 300, "early": "", "diode": DIODE}
def oscillator_net(pot, farads=1e-6, bias=2.2e6, supply=21, gain=200, series=4.7e3, early="VAF=100", diode=SIGNAL_DIODE, knob=1, lamp_gain=None, upper=3.3e3, lower=4.7e3):
    """Two transistors, three capacitors and a double 100 k pedal; what it drives is the intensity knob and the lamp's transistor."""
    return f"""* the oscillator
.model q npn(IS=1e-14 BF={gain} BR=4 {early} CJE=8p CJC=4p ISE=1e-14 NE=1.8)
.model lit npn(IS=1e-14 BF={lamp_gain or gain} BR=4 {early})
.model d d({diode})
V1 vcc 0 {supply}
R1 vcc bias {upper}
R2 bias 0 {lower}
R3 bias x {bias}
C1 x b {farads}
C2 b c {farads}
C3 c 0 {farads}
D1 b c d
D2 c b d
R4 b e 220k
R5 b e {series + pot}
R6 c e 220k
R7 c e {series + pot}
Q1 vcc x m q
Q2 vcc m e q
R8 e 0 4.7k
C4 e p 10u
R9 p w {max(1, 50e3 * (1 - knob))}
R10 w 0 {max(1, 50e3 * knob)}
C5 w y 10u
R11 y z 4.7k
Rl lamp vcc 400
R12 lamp z 100k
R13 z 0 47k
Q3 lamp z f lit
R14 f 0 150
.ic v(b)=9
"""
def turns(changed, pot, end=30):
    d = run(oscillator_net(pot, **changed), f"tran 1m {end} 0 1m", "v(e)")
    t = np.arange(.6 * end, end, 1e-3); e = np.interp(t, d[:, 0], d[:, 1]); m = e - e.mean()
    up = np.flatnonzero((m[:-1] < 0) & (m[1:] >= 0))
    if len(up) < 2 or np.ptp(e) < .05: return "doesn't swing"
    return f"{(len(up) - 1) / (t[up[-1]] - t[up[0]]):.2f} Hz, {np.ptp(e):.2f} V"
def one_turn(pot, **changed):
    """The speed that the pedal gives, and one turn of the oscillator's emitter in 256 steps, with INTENSITY at its most."""
    end = 6 + 6e-4 * pot
    d = run(oscillator_net(pot, **{**PLAYED, **changed}), f"tran 1m {end} 0 1m", "v(e)")
    t = np.arange(end / 2, end, 1e-3); e = np.interp(t, d[:, 0], d[:, 1]); m = e - e.mean()
    up = np.flatnonzero((m[:-1] < 0) & (m[1:] >= 0)); up = up - m[up] / (m[up + 1] - m[up])
    return 1e3 * (len(up) - 1) / (up[-1] - up[0]), np.interp(up[-2] + np.arange(256) / 256 * (up[-1] - up[-2]), np.arange(len(e)), e)
def oscillator():
    print("the oscillator, pedal up and pedal down (measured on one unit: up to 7.6 Hz), and how far it swings:")
    changes = {"as drawn": {}, "2.2 k for the two 4.7 k beside the pedal": dict(series=2.2e3), "and diodes that drop 0.5 V at 10 uA for 0.37": dict(series=2.2e3, diode=DIODE), "those diodes alone": dict(diode=DIODE), "1 k beside the pedal": dict(series=1e3), "0.57 uF for the three 1 uF": dict(farads=.57e-6),
               "1 M for the bias resistor of 2.2 M": dict(bias=1e6), "supply of 17 V": dict(supply=17), "transistors with a gain of 50": dict(gain=50)}
    jobs = [(c, pot) for c in changes.values() for pot in (100e3, 0)]
    found = together(turns, jobs)
    for i, name in enumerate(changes): print(f"  {name}: {found[2 * i]}; {found[2 * i + 1]}")
def lamp():
    """The lamp held at 400 ohms, so that only the circuit is compared."""
    print("pedal ohms, INTENSITY's travel: turns a second, the lamp's least, mean and most mA")
    def one(pot, knob):
        end = 6 + 6e-4 * pot
        d = run(oscillator_net(pot, knob=knob, lamp_gain=514, **PLAYED), f"tran .5m {end} 0 .5m", "v(e) v(lamp)")
        t = np.arange(end / 2, end, 5e-4); e, x = (np.interp(t, d[:, 0], y) for y in (d[:, 1], (21 - d[:, 2]) / .4))
        m = e - e.mean(); up = np.flatnonzero((m[:-1] < 0) & (m[1:] >= 0)); at = up - m[up] / (m[up + 1] - m[up])
        x = x[up[0]:up[-1]]
        return f"  ({pot}, {knob}, {2e3 * (len(up) - 1) / (at[-1] - at[0]):.3f}, [{x.min():.2f}, {x.mean():.2f}, {x.max():.2f}]),"
    print(*together(one, [(p, k) for p in (0, 1e3, 4e3, 16e3, 100e3) for k in (.3, .7, 1)]), sep="\n")

def wiring():
    print("the sound path:")
    mine = spice.ours("synth-dsp", "fx::throb::tests::netlist_of_the_sound_path")
    spice.compare(net(early=""), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in", "vcc"))
    print("the oscillator, pedal at 100 k:")
    spice.compare(oscillator_net(100e3, lamp_gain=514, **PLAYED), spice.ours("synth-dsp", "fx::throb::tests::netlist_of_the_oscillator"))

UNIT = spice.Unit(net=net, out=lambda vibrato=False, **_: "v(v)" if vibrato else "v(o)", settings={name: {"ohms": ohms, "vibrato": 0} for name, ohms in (("dark", DARK), ("mean", MEAN), ("bright", BRIGHT))},
                  plays=("synth-dsp", "fx::throb::tests::plays"), alike={"early": ""}, settle=3, volts=tuple(VOLTS))

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "gains", "notches", "levels", "harmonics", "early"]: globals()[name]()
