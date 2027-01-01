# /// script
# dependencies = ["numpy"]
# ///
"""The Boss DM-2 in ngspice: what makes its clock, its sound path round a delay that stands for its chip, and its foot switch.
Typed from the first edition of the service notes, apart from circuits/echobo81, which is from the second. notes/echo-bo81.md has the sources. Needs `ngspice` on the path
(brew install ngspice).

  uv run scripts/pedal_echo_circuit.py            all the tables
  uv run scripts/pedal_echo_circuit.py NAME...    only these: clock, doubts, small, tones, dry, knobs, repeats, foot, followers
"""
import sys
import numpy as np
import spice
spice.SECONDS = 240
from spice import db, part, run, together
from compander_circuit import MODELS, amplifier, half

SUPPLY = 9.0
MODULE = ".options temp=26.829 tnom=26.829"

def clock_net(knob, trimmer, farads=100e-12, lag=60e-9, inside=5e-12, drive=500, threshold=.5, supply=SUPPLY - .6):
    """The MN3102's two inverters as an oscillator: pin 7 goes in, pin 5 comes out of the second and pin 6 of the first. `knob`: ohms of REPEAT RATE; `trimmer`: those of VR3. The gates are
    assumed: they turn at half their supply, which a diode takes from the pedal's, `lag` late together, and pin 7 has `inside`."""
    turn = threshold * supply
    return f"""* the clock
Bin s0 0 V = {supply / 2} + {supply / 2}*tanh((v(pin7)-{turn})*200)
Rl s0 s1 1k
Cl s1 0 {lag / .693e3} IC=0
B5 d5 0 V = {supply / 2} + {supply / 2}*tanh((v(s1)-{supply / 2})*20)
B6 d6 0 V = {supply} - v(d5)
R5 d5 pin5 {drive}
R6 d6 pin6 {drive}
C39 pin5 node {farads} IC=0
R49 node pin7 22k
Cin pin7 0 {inside} IC=0
D1 pin7 vdd guard
D2 0 pin7 guard
Vdd vdd 0 {supply}
VR3 pin6 t {trimmer}
R47 t node 100k
R48 pin6 k 18k
VR6 k node {max(knob, 1)}
.model guard D(IS=1e-14)
{MODULE}""".replace("\nVR3 ", "\nR3 ").replace("\nVR6 ", "\nR6k ")
def period(knob, trimmer, **parts):
    """Microseconds of the chip's clock: two of the oscillator's, as the chip halves it."""
    ohms = 1 / (1 / (trimmer + 100e3) + 1 / (18e3 + knob))
    about = 2.3 * ohms * 1e-10 + .6e-6
    stop = 24 * about
    y = run(clock_net(knob, trimmer, **parts), f"tran {about / 1000:.4g} {stop:.6g} {stop / 4:.6g} {about / 1000:.4g} uic", "v(d5)")
    t, v = y[:, 0], y[:, 1] - 4
    ups = [t[i - 1] - v[i - 1] / (v[i] - v[i - 1]) * (t[i] - t[i - 1]) for i in range(1, len(v)) if v[i - 1] < 0 <= v[i]]
    return 2e6 * (ups[-1] - ups[0]) / (len(ups) - 1) if len(ups) > 2 else np.nan
def trimmed(**parts):
    """Where VR3 stands for the service notes' 146 us with REPEAT RATE at its slowest."""
    low, high = 1.0, 1e6
    for _ in range(14):
        ohms = (low + high) / 2
        if period(1e6, ohms, **parts) < 146: low = ohms
        else: high = ohms
    return (low + high) / 2
def clock():
    """Ohms of the trimmer; then microseconds of the clock by kilohms of REPEAT RATE, and the milliseconds that 4096 stages take."""
    ohms = trimmed()
    print(f"VR3 at {ohms:.0f} ohms")
    knobs = (1e6, 750e3, 500e3, 250e3, 100e3, 50e3, 20e3, 0)
    for k, t in zip(knobs, together(lambda k: period(k, ohms), [(k,) for k in knobs])): print(f"({k:.0f}.0, {t:.3f}),   {2.048 * t:.1f} ms")
def doubts():
    """What no drawing gives: the trimmer's ohms, and the shortest delay and the one at half the knob in milliseconds, once the longest is set."""
    kinds = [("ours", {}), ("gates twice as slow", dict(lag=120e-9)), ("half as slow", dict(lag=30e-9)), ("twice the farads at pin 7", dict(inside=10e-12)), ("gates of 1 k", dict(drive=1000)),
             ("a gate that turns at 0.4", dict(threshold=.4)), ("8 V, as it is calibrated", dict(supply=7.4)), ("10 pF more of wiring", dict(farads=110e-12))]
    def one(parts):
        ohms = trimmed(**parts)
        return ohms, 2.048 * period(0, ohms, **parts), 2.048 * period(5e5, ohms, **parts)
    for (name, _), row in zip(kinds, together(one, [(p,) for _, p in kinds])): print("{:8.0f} {:7.1f} {:7.1f}".format(*row) + f"  {name}", flush=True)

# the chip as in crates/synth-dsp/src/bucket.rs, without the treble that it loses: where it clips at 9 V, and its even harmonics
WINDOW, LEAN, GAIN = 1.846, .0476, 1.113
def ideal(n, plus, minus, out):
    """Half a 4558: 3 MHz, and it stops a volt from either end of the supply."""
    return f"G{n} 0 x{n} {plus} {minus} 1\nRx{n} x{n} 0 1e5\nCx{n} x{n} 0 53n IC=4.5\nBx{n} x{n} 0 I = max(0, v(x{n})-8)*100 + min(0, v(x{n})-1)*100\nE{n} {out} 0 x{n} 0 1"
def sound_net(source, intensity=0.0, echo=1.0, delay=40e-3, start=(1e-5, 1e-5), offset=-.9e-3, gate="V5 gate 0 9", beta=300, rds="", bias=4.5):
    """From the jack to the jack. INTENSITY and ECHO as shares of their pots. `m` is half the supply. The NE570's halves rest at ground here and at 3 V in the pedal."""
    share = lambda x: (max(1 - x, 2e-4) * 50e3, max(x, 2e-4) * 50e3)
    (i1, i2), (e1, e2) = share(intensity), share(echo)
    return f"""* the sound
Vs vcc 0 {SUPPLY}
Vin in 0 {source}
R10 vcc m 10k
R33 m 0 10k
C26 m 0 47u IC={SUPPLY / 2}
* in, and the treble up
R1 in i1 10k
C1 i1 i2 47n IC=-4.4
R4 i2 m 470k
Q1 vcc i2 i3 qs
R5 i3 0 10k
C2 i4 i3 1u IC=.7
R7 i4 i6 47k
C3 i4 i5 6.8n IC=0
R6 i5 i6 10k
R8 i6 up 47k
C4 i6 up 100p IC=0
R9 m i7 10k
{ideal(1, "i7", "i6", "up")}
* the compressor
C6 up n6 10u IC={SUPPLY / 2}
R3c n6 mc 20k
R11 small n7 10k
R12 n7 mc 10k
C7 n7 0 10u IC=0
{half("c", "small", "mc", rectifier=.22e-6, offset=offset, start=start[0], input=10e-6)}
{amplifier("c", "mc", "small", 2, 5)}
C8 wi n5 100n IC=0
R13 n5 mc 22k
* to the chip
Esmall a0 b0 small 0 1
Vsmall b0 0 3
R14 a0 a1 10k
C11 a1 0 6.8n IC=3
R15 a1 a2 10k
C13 a2 a4 82n IC=.6
R16 a2 a3 10k
C14 a3 0 330p IC=3
Q2 vcc a3 a4 qs
R17 a4 0 10k
C15 chip a4 1u IC={bias - 2.4}
R18 chip vb 100k
Vb vb 0 {bias}
* the chip, whose delay is a line
Bu u 0 V = max(-1, min(1, (v(chip)-{bias})/{WINDOW}))
Bt 0 t I = {GAIN}*({WINDOW}*(v(u)-v(u)^5/5)+{LEAN}*({WINDOW}*v(u))^2)/1000
Rt t 0 1000
T t 0 o 0 Z0=1000 TD={delay} REL=1e9 ABS=1e9
Ro o 0 1000
Eo out1 b1 o 0 2
Vo b1 0 {bias}
* and after it: both its outputs give the same, each through half of CANCEL
R2a out1 c0 5k
R2b out1 c0 5k
R21 c0 c1 10k
C17 c1 0 2.2n IC={bias}
R22 c1 c2 10k
C19 c2 c4 33n IC=.6
R23 c2 c3 10k
C18 c3 0 1n IC={bias}
Q3 vcc c3 c4 qs
R25 c4 0 10k
R24 c4 d1 10k
C20 d1 d3 39n IC=.6
R26 d1 d2 10k
C21 d2 0 330p IC={bias - .6}
Q4 vcc d2 d3 qs
R28 d3 0 10k
* the expander
{half("x", "d3", "mx", rectifier=.22e-6, offset=offset, start=start[1], input=10e-6).replace("Cinx d3 xx 1e-05", f"C22 d3 xx 10u IC={bias - 1.26}")}
R3x big mx 20k
{amplifier("x", "mx", "big", 2, 5)}
* the foot switch
C23 big f1 1u IC={-SUPPLY / 2}
R31 f1 m 1meg
{rds or '''J5 f1 g5 f2 jf
D2 g5 gate ds'''}
{gate}
R30 f2 m 1meg
C27 f2 top 1u IC={SUPPLY / 2}
* strays, without which it has no first step
Csi2 i2 0 10p IC=4.4
Csa2 a2 0 10p IC=3
Csc2 c2 0 10p IC={bias}
Csd1 d1 0 10p IC={bias - .6}
Csxx xx 0 10p IC=0
Csf1 f1 0 10p IC=4.5
Csf2 f2 0 10p IC=4.5
* INTENSITY and ECHO
R4a top wi {i1}
R4b wi 0 {i2}
R5a top we {e1}
R5b we 0 {e2}
* out
C31 e1 we 1u IC={SUPPLY / 2}
R37 e1 h1 47k
R32 up h1 47k
R35 h1 h2 47k
C28 h1 h2 100p IC=0
R36 h1 h3 10k
C29 h3 h2 6.8n IC=0
{ideal(2, "m", "h1", "h2")}
R34 h2 h4 470
C30 h4 jack 1u IC={SUPPLY / 2}
R3 jack 0 100k
.model qs NPN(IS=1e-14 BF={beta} CJE=5p CJC=2p RB=100 RC=10)
.model jf NJF(CGS=4p CGD=4p VTO=-1.6 BETA={2e-3 / 1.6 ** 2:.5g})
.model ds D(IS=2.5n N=1.75)
{MODELS.replace('reltol=1e-5 abstol=1e-13 vntol=1e-8', 'reltol=1e-4 abstol=1e-12 vntol=1e-7')}"""
SHOWN = "v(up) v(small) v(chip) v(d3) v(big) v(wi) v(jack)"
def starts(volts):
    """Where the averaging ends up, roughly, so that little has to settle."""
    small = (volts * .775 * 2 ** .5) ** .5
    return (small / 1e4 * 2 / np.pi,) * 2
def play(volts, hz, turns=8, wait=.7, columns=SHOWN, **knobs):
    n = 200 if hz <= 1000 else 120
    wait = round(wait * hz) / hz
    y = run(sound_net(f"SIN(0 {volts} {hz})", start=starts(volts), **knobs), f"tran {1 / hz / n} {wait + turns / hz} {wait} {1 / hz / n} uic", columns)
    t = np.arange(turns * n) / (n * hz) + wait
    return [[part(np.interp(t, y[:, 0], y[:, k]), m * hz, n * hz) for m in (1, 2, 3)] for k in range(1, y.shape[1])]
def small():
    """By frequency, for 50 mV, INTENSITY down and ECHO up: IC1's pin 7, the NE570's pins 7, 2 of the chip, pin 15, pin 10, and the jack, where the echo and the dry sound add up as they fall."""
    jobs = [(.05, hz) for hz in (60, 120, 250, 1000, 2000, 2800, 3600, 5000)]
    for (volts, hz), y in zip(jobs, together(lambda v, hz: play(v, hz, columns="v(up) v(small) v(chip) v(d3) v(big)"), jobs)): print(f"({hz:.1f}, [" + ", ".join(f"{h[0]:.5f}" for h in y) + "]),", flush=True)
def tones():
    """Soft and loud: volts at pin 10, and its second and third harmonic below them in dB."""
    jobs = [(volts, hz) for volts in (.005, .05, .25) for hz in (120, 400, 1000)] + [(1.0, 120), (1.0, 400)]
    for (volts, hz), y in zip(jobs, together(lambda v, hz: play(v, hz, columns="v(big)"), jobs)):
        print(f"({volts}, {hz:.1f}, " + ", ".join(f"[{h[0]:.5f}, {db(h[1] / h[0]):.1f}, {db(h[2] / h[0]):.1f}]" for h in y) + "),", flush=True)
def dry():
    """The dry sound alone at the jack, ECHO down: volts, and its second and third harmonic."""
    jobs = [(.1, 60), (.1, 400), (.1, 2000), (.1, 5000), (.1, 10000), (1.0, 400), (1.0, 2000), (2.0, 400), (2.0, 2000), (3.0, 1000)]
    for (volts, hz), y in zip(jobs, together(lambda v, hz: play(v, hz, columns="v(jack)", echo=0.0), jobs)):
        print(f"({volts}, {hz:.1f}, " + ", ".join(f"[{h[0]:.5f}, {db(h[1] / h[0]):.1f}, {db(h[2] / h[0]):.1f}]" for h in y) + "),", flush=True)
def knobs():
    """By share of both pots, for 50 mV at 400 Hz and INTENSITY open at the far end: volts at INTENSITY's wiper, through 22 k, and of the echo after the last amplifier."""
    def one(a, b):
        # the echo alone: the dry sound's resistor is out
        net = sound_net("SIN(0 .05 400)", start=starts(.05), intensity=a, echo=b).replace("R32 up h1 47k", "").replace("R13 n5 mc 22k", "R13 n5 mcx 22k\nVz mcx 0 0")
        y = run(net, "tran 12.5u .72 .7 12.5u uic", "v(n5) v(h2)")
        t = np.arange(8 * 200) / (200 * 400) + .7
        return [part(np.interp(t, y[:, 0], y[:, k]), 400, 200 * 400) for k in (1, 2)]
    jobs = [(a, a) for a in (0, .25, .5, .75, 1)] + [(1, 0), (0, 1)]
    for (a, b), row in zip(jobs, together(one, jobs)): print(f"({a}, {b}, [{row[0]:.5f}, {row[1]:.5f}]),", flush=True)
def repeats():
    """A burst of 400 Hz, 20 ms long, 60 ms between echoes, at four places of INTENSITY: how loud each of the first eight is, as volts rms at pin 10, without what is slower than the sound.
    It begins at rest, as ngspice finds it: from the volts given above, the capacitors would still be settling."""
    def one(share):
        y = run(sound_net("PWL(0 0 1 0)", intensity=share, delay=60e-3).replace("Vin in 0 PWL(0 0 1 0)", "Bin in 0 V = .2*sin(2*pi*400*time)*(time < 20/1000 ? 1 : 0)"), "tran 20u .56 0 20u", "v(big)")
        t = np.arange(0, .06, 2e-5)
        def loud(k):
            v = np.interp(k * .06 + t, y[:, 0], y[:, 1])
            return np.sqrt(np.mean((v - np.polyval(np.polyfit(t, v, 3), t)) ** 2))
        return [loud(k) for k in range(1, 9)]
    shares = (.3, .6, .85, 1.0)
    for s, row in zip(shares, together(one, [(s,) for s in shares])): print(f"({s}, [" + ", ".join(f"{x:.5f}" for x in row) + "]),", flush=True)
def foot():
    """The foot switch: milliseconds after it is pressed at which the echo is 1, 6 and 20 dB below what it is when on; going off, then coming on. Its transistor's gate hangs on 47 nF and 1 M."""
    def one(on):
        # Q6 is shut behind 56 k, with the other transistor's base at 0.65 V behind 100 k, or holds the node at 0.05 V
        a, b = (".05", "1k"), (f"{(SUPPLY / 56 + .65 / 100) / (1 / 56 + 1 / 100)}", f"{1e3 / (1 / 56 + 1 / 100)}")
        (v0, _), (v1, r1) = (a, b) if on else (b, a)
        gate = f"V6 q6 0 {v1}\nR6q q6 q7 {r1}\nR29 q7 gate 1e6\nC24 gate 0 47n IC={v0}"
        net = sound_net("SIN(0 .05 1000)", start=starts(.05), gate=gate).replace("R32 up h1 47k", "")
        # the echo of a steady tone begins after the delay, so the switch is pressed once that is there: the node is held until then
        net = net.replace(gate, f"V6 q6 0 PWL(0 {v0} .6 {v0} .600001 {v1})\nR6q q6 q7 {r1 if on else '1k'}\nR29 q7 gate 1e6\nC24 gate 0 47n IC={v0}")
        y = run(net, "tran 10u .8 .5 10u uic", "v(h2)")
        t = np.arange(0, .3, 1e-5) + .5
        v = np.interp(t, y[:, 0], y[:, 1]) * np.exp(-2j * np.pi * 1000 * t)
        loud = np.abs(np.convolve(v, np.ones(100) / 50, "same"))
        full = np.median(loud[-3000:-500] if on else loud[500:9000])
        past = [next((1e3 * (t[i] - .6) for i in range(10000, len(t)) if (loud[i] >= full * 10 ** (-d / 20)) == on), np.nan) for d in ((20, 6, 1) if on else (1, 6, 20))]
        return past
    for on, row in zip((False, True), together(one, [(False,), (True,)])): print("on " if on else "off", " ".join(f"{x:.1f}" for x in row) + (" ms: 20, 6 and 1 dB below" if on else " ms: 1, 6 and 20 dB below"))
def followers():
    """What the transistors' gain and the foot switch's are worth: volts at pin 10 for 50 mV, in dB against ours, at 250, 1000 and 2800 Hz."""
    kinds = [("ours", {}), ("gain 200", dict(beta=200)), ("gain 400", dict(beta=400)), ("the chip's rest at 3.5 V", dict(bias=3.5))]
    jobs = [(hz, k) for _, k in kinds for hz in (250, 1000, 2800)]
    found = [y[0][0] for y in together(lambda hz, k: play(.05, hz, columns="v(big)", **k), jobs)]
    for i, (name, _) in enumerate(kinds): print(" ".join(f"{db(found[3 * i + j] / found[j]):6.2f}" for j in range(3)) + f"  {name}")

if __name__ == "__main__":
    tables = dict(clock=clock, doubts=doubts, small=small, tones=tones, dry=dry, knobs=knobs, repeats=repeats, foot=foot, followers=followers)
    for name in sys.argv[1:] or tables: print(f"{name}:"); tables[name]()
