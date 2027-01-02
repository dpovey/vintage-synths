# /// script
# dependencies = ["numpy"]
# ///
"""The Boss CE-2 in ngspice: its triangle, what makes its clock, and its sound path round a delay that stands for its chip. Typed from ElectroSmash's redraw, apart from circuits/chorusbo79,
which is from the factory's drawing. notes/chorus-bo79.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/pedal_chorus_circuit.py            all the tables
  uv run scripts/pedal_chorus_circuit.py NAME...    only these: clock, doubts, sweep, rest, small, tones, both, dry, foot, guesses
"""
import sys
import numpy as np
import spice
spice.SECONDS = 240
from spice import db, part, run, together

SUPPLY = 9.0
MODULE = ".options temp=26.829 tnom=26.829"

def clock_net(volts, farads=5e-12, lag=100e-9, storage=300e-9, threshold=.475, beta=300, supply=SUPPLY):
    """The MN3101's two inverters with the transistor that empties the capacitor. `volts`: DEPTH's wiper. The gates turn at `threshold` of their supply, which is
    fitted to the 110 kHz that somebody measured with DEPTH down. Assumed: they are `lag` late together; pin 7 has `farads`; the transistor stays on `storage` longer than it is told to, for its saturation."""
    turn = threshold * supply
    return f"""* the clock
Vcc vcc 0 {supply}
Vw wiper 0 {volts}
R35 wiper b4 220k
Q4 vcc b4 e4 q945
R36 e4 half 4.7k
R37 half 0 4.7k
D1 half pin7 dx
R38 vcc pin7 150k
C22 pin5 pin7 47p
Cin pin7 0 {farads}
Dg1 pin7 vcc guard
Dg2 0 pin7 guard
Bs s0 0 V = {supply / 2} + {supply / 2}*tanh((v(pin7)-{turn})*200)
Rs s0 s1 1k
Cs s1 0 {lag / .693e3}
B5 d5 0 V = {supply / 2} + {supply / 2}*tanh((v(s1)-{supply / 2})*20)
R5 d5 pin5 500
R39 pin5 b5 33k
D2 pin7 c5 dx
R40 vcc c5 2.7k
Q5 c5 b5 0 q5
.model q945 NPN(IS=1e-14 BF={beta} BR=4)
.model q5 NPN(IS=1e-14 BF={beta} BR=4 TF=.5n TR={storage} CJC=3p CJE=8p)
.model dx D(IS=2.5n N=1.75)
.model guard D(IS=1e-14)
.ic v(pin7)=1 v(pin5)=0
.options temp=26.829 tnom=26.829"""
def period(volts, **parts):
    """Microseconds of the chip's clock: two of the oscillator's, as the chip halves it."""
    y = run(clock_net(volts, **parts), "tran 2n 90u 30u 4n uic", "v(d5)")
    t, v = y[:, 0], y[:, 1] - 4
    ups = [t[i - 1] - v[i - 1] / (v[i] - v[i - 1]) * (t[i] - t[i - 1]) for i in range(1, len(v)) if v[i - 1] < 0 <= v[i]]
    return 2e6 * (ups[-1] - ups[0]) / (len(ups) - 1) if len(ups) > 2 else np.nan
VOLTS = (2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0, 6.5, 7.0)
def clock():
    """DEPTH's wiper in volts, and microseconds of the chip's clock."""
    for v, t in zip(VOLTS, together(period, [(v,) for v in VOLTS])): print(f"({v}, {t:.3f}),", flush=True)
def doubts():
    """The same with other guesses, as kilohertz."""
    kinds = [("ours", {}), ("no storage", dict(storage=1e-9)), ("600 ns", dict(storage=600e-9)), ("gates twice as slow", dict(lag=200e-9)), ("half as slow", dict(lag=50e-9)), ("10 pF at pin 7", dict(farads=10e-12)),
             ("1 pF", dict(farads=1e-12)), ("gates at 0.45", dict(threshold=.45)), ("at 0.5", dict(threshold=.5)), ("a gain of 200", dict(beta=200)), ("400", dict(beta=400)), ("8.7 V", dict(supply=8.7))]
    found = iter(together(lambda v, parts: period(v, **parts), [(v, parts) for _, parts in kinds for v in VOLTS[::2]]))
    print("volts " + " ".join(f"{v:6.1f}" for v in VOLTS[::2]))
    for name, _ in kinds: print("      " + " ".join(f"{1e3 / next(found):6.1f}" for _ in VOLTS[::2]) + f"  {name}", flush=True)


def slow_net(rate, depth, stop=1.0):
    """The triangle's two op-amps, 0.5 MHz, which stop `stop` volts from either end of the supply, with both pots as shares of their turn, and what hangs on DEPTH's
    wiper. Its middle is its own, as on the factory's drawing: the redraw joins it to the sound's."""
    def chip(n, plus, minus, out): return f"G{n} 0 x{n} {plus} {minus} 1m\nRx{n} x{n} 0 1e7\nCx{n} x{n} 0 318p\nBx{n} x{n} 0 I = max(0, v(x{n})-{SUPPLY - stop})*1 + min(0, v(x{n})-{stop})*1\nE{n} y{n} 0 x{n} 0 1\nRo{n} y{n} {out} 100"
    return f"""* the triangle
Vcc vcc 0 {SUPPLY}
R33 vcc m 10k
R34 m 0 10k
C20 m 0 47u IC={SUPPLY / 2}
{chip(1, "p2", "m", "sq")}
R30 p2 sq 47k
R29 p2 tri 33k
VR1a sq w1 {max((1 - rate) * 100e3, 1)}
VR1b w1 low {max(rate * 100e3, 1)}
R31 low m 10k
R32 w1 n2 1meg
C19 n2 tri .1u IC=0
{chip(2, "m", "n2", "tri")}
VR2a tri wiper {max((1 - depth) * 100e3, 1)}
VR2b wiper m {max(depth * 100e3, 1)}
R35 wiper b4 220k
C21 b4 0 .01u IC=4
Q4 vcc b4 e4 q945
R36 e4 half 4.7k
R37 half 0 4.7k
.model q945 NPN(IS=1e-14 BF=300 BR=4)
{MODULE}""".replace("\nVR", "\nRV")
def sweep():
    """By RATE and DEPTH: hertz, the triangle's ends in volts, and those of DEPTH's wiper."""
    def one(rate, depth):
        hz = 3.56 * (10 + 100 * rate) / 110
        y = run(slow_net(rate, depth), f"tran {1 / hz / 2000} {7.2 / hz} {4.6 / hz} {1 / hz / 2000} uic", "v(tri) v(wiper)")
        t, v = y[:, 0], y[:, 1] - SUPPLY / 2
        ups = [t[i - 1] - v[i - 1] / (v[i] - v[i - 1]) * (t[i] - t[i - 1]) for i in range(1, len(v)) if v[i - 1] < 0 <= v[i]]
        return (len(ups) - 1) / (ups[-1] - ups[0]), *(f(y[:, k]) for k in (1, 2) for f in (np.min, np.max))
    jobs = [(0, 0), (0, 1), (.25, .5), (.5, .5), (1, 1), (1, .25)]
    for job, y in zip(jobs, together(one, jobs)): print(f"({job[0]:.2f}, {job[1]:.2f}, [" + ", ".join(f"{x:.4f}" for x in y) + "]),", flush=True)

# volts at which its input rests: `rest` prints them
REST = 3.711
# the chip as in crates/synth-dsp/src/bucket.rs, without the treble that it loses: where it clips at 9 V
WINDOW, LEAN, GAIN = 1.893, .0058, 1.04
def ideal(n, plus, minus, out):
    """Half a 4558: 3 MHz, and it stops a volt from either end of the supply."""
    return f"G{n} 0 x{n} {plus} {minus} 1\nRx{n} x{n} 0 1e5\nCx{n} x{n} 0 53n IC=4.5\nBx{n} x{n} 0 I = max(0, v(x{n})-8)*100 + min(0, v(x{n})-1)*100\nE{n} {out} 0 x{n} 0 1"
def sound_net(source, delay=512 * 9.108e-6, gate="V4 gate 0 9", beta=300, shut=1.6, amperes=2e-3, window=WINDOW, dry="R21 lift mix 47k", stray=10):
    """From the jack to the jack. `m` is half the supply, and the chip rests in the middle of its window, where VR3 puts it."""
    return f"""* the sound
Vs vcc 0 {SUPPLY}
Vin in 0 {source}
Vm m 0 {SUPPLY / 2}
* in, and the treble up
C1 in a1 .047u IC=-4.4
R1 a1 a2 1k
R2 a2 m 470k
Q1 vcc a2 a3 q732
R3 a3 0 10k
C2 a3 a4 .47u IC=-.7
R4 a4 a6 47k
C3 a4 a5 .0068u IC=0
R5 a5 a6 10k
C4 a6 lift 100p IC=0
R6 a6 lift 47k
R7 a7 m 10k
{ideal(1, "a7", "a6", "lift")}
* to the chip
C5 lift b1 .033u IC=0
R8 b1 m 100k
R9 b1 b2 10k
C6 b2 0 .0033u IC=4.5
R10 b2 b3 10k
C7 b3 b5 .0082u IC=.6
R11 b3 b4 10k
C8 b4 0 470p IC=4.5
Q2 vcc b4 b5 q732
R12 b5 0 10k
R13 b5 chip 4.7k
* the chip, whose delay is a line. Its middle is where its input rests
Rc chip 0 1e9
Bu u 0 V = max(-1, min(1, (v(chip)-{REST})/{window}))
Bt 0 t I = {GAIN}*({window}*(v(u)-v(u)^5/5)+{LEAN}*({window}*v(u))^2)/1000
Rt t 0 1000
T t 0 o 0 Z0=1000 TD={delay} REL=1e9 ABS=1e9
Ro o 0 1000
Eo out o1 o 0 2
Vo o1 0 4.5
R14 vcc out 56k
* and after it
C10 out c1 .033u IC=0
R15 c1 m 330k
R16 c1 c2 10k
C11 c2 0 .0033u IC=4.5
R17 c2 c3 10k
C12 c3 c5 .0082u IC=.6
R18 c3 c4 10k
C13 c4 0 470p IC=4.5
Q3 vcc c4 c5 q732
R19 c5 0 10k
C14 c5 d1 .033u IC=-.6
R20 d1 m 1meg
R22 d1 d2 47k
J9 d2 g9 mix k30
D4 g9 gate dx
{gate}
* strays, without which it has no first step
Csa a2 0 {stray}p IC=4.4
Csb b3 0 {stray}p IC=4.5
Csc c3 0 {stray}p IC=4.5
Csd d2 0 {stray}p IC=4.5
* both together, and the treble back down
{dry}
C16 mix d3 100p IC=0
R24 mix d3 47k
C15 mix d4 .0068u IC=0
R23 d4 d3 10k
{ideal(2, "m", "mix", "d3")}
R25 d3 d5 470
C17 d5 jack 1u IC={SUPPLY / 2}
R26 jack 0 100k
.model q732 NPN(IS=1e-14 BF={beta} CJE=5p CJC=2p RB=100 RC=10)
.model k30 NJF(CGS=4p CGD=4p VTO={-shut} BETA={amperes / shut ** 2:.5g})
.model dx D(IS=2.5n N=1.75)
{MODULE} reltol=1e-4 abstol=1e-12 vntol=1e-7"""
ALONE = "Rnone lift 0 47k"   # the chorus without the dry sound
OFF = "V4 gate 0 .6"
def play(volts, hz, turns=8, wait=.5, columns="v(jack)", **parts):
    n = 200 if hz <= 1000 else 120
    wait = round(wait * hz) / hz
    y = run(sound_net(f"SIN(0 {volts} {hz})", **parts), f"tran {1 / hz / n} {wait + turns / hz} {wait} {1 / hz / n} uic", columns)
    t = np.arange(turns * n) / (n * hz) + wait
    return [[part(np.interp(t, y[:, 0], y[:, k]), m * hz, n * hz) for m in (1, 2, 3)] for k in range(1, y.shape[1])]
def rest():
    """Volts at the chip's input with nothing at the jack."""
    print(f"{run(sound_net('0'), 'tran 1m 3 2.9 1m uic', 'v(chip)')[-1, 1]:.4f}, for {REST}")
def small():
    """By frequency, for 50 mV: volts after the first amplifier, at the chip's input, after the second low-pass, and of the chorus alone at the jack."""
    jobs = [(.05, hz) for hz in (40, 120, 400, 1000, 2500, 4000, 6000, 9000)]
    for (volts, hz), y in zip(jobs, together(lambda v, hz: play(v, hz, columns="v(lift) v(chip) v(c5) v(jack)", dry=ALONE), jobs)): print(f"({hz:.1f}, [" + ", ".join(f"{h[0]:.5f}" for h in y) + "]),", flush=True)
def loud(jobs, **parts):
    for (volts, hz), y in zip(jobs, together(lambda v, hz: play(v, hz, **parts), jobs)):
        print(f"({volts}, {hz:.1f}, " + ", ".join(f"[{h[0]:.5f}, {db(h[1] / h[0]):.1f}, {db(h[2] / h[0]):.1f}]" for h in y) + "),", flush=True)
def tones():
    """Soft and loud: volts of the chorus alone at the jack, and its second and third harmonic below them in dB."""
    loud([(.05, 400), (.3, 120), (.3, 400), (.3, 2000), (1.0, 120), (1.0, 400), (1.0, 1000), (2.0, 400)], dry=ALONE)
def both():
    """By frequency: the dry sound and the chorus together for 50 mV at the jack, DEPTH down, where they add and where they cancel."""
    jobs = [(.05, hz) for hz in (100, 130, 210, 300, 420, 740, 1000, 1500, 2030, 3010)]
    for (volts, hz), y in zip(jobs, together(lambda v, hz: play(v, hz), jobs)): print(f"({hz:.1f}, {y[0][0]:.5f}),", flush=True)
def dry():
    """The dry sound alone, with the foot switch off."""
    loud([(.1, 40), (.1, 400), (.1, 2000), (.1, 10000), (1.0, 400), (1.0, 2000), (2.0, 400), (3.0, 1000)], gate=OFF)
def foot():
    """Milliseconds after the foot switch is pressed at which the chorus is 1, 6 and 20 dB below what it is when on; going off, then coming on. Its transistor's gate hangs on 47 nF and 1 M."""
    def one(on):
        # both emitters of the flip-flop stand on D3; its other transistor is held through 100 k
        flip = f"""V6 drive 0 PWL(0 {1 if on else 0} .3 {1 if on else 0} .300001 {0 if on else 1})
R44 vcc q7 56k
R46 q7 b6 100k
R47 b6 0 56k
Q6 c6 b6 em q945
R43 vcc c6 56k
Bq7 b7 0 V = v(em) + .75*v(drive)
R48 b7 b7x 1k
Q7 q7 b7x em q945
D3 em 0 dx
R49 q7 gate 1meg
C28 gate 0 .047u IC={.65 if on else 6}
.model q945 NPN(IS=1e-14 BF=300 BR=4)"""
        y = run(sound_net("SIN(0 .05 1000)", dry=ALONE, gate=flip), "tran 10u .6 .1 10u uic", "v(d3)")
        t = np.arange(0, .5, 1e-5) + .1
        v = np.interp(t, y[:, 0], y[:, 1]) * np.exp(-2j * np.pi * 1000 * t)
        loud = np.abs(np.convolve(v, np.ones(100) / 50, "same"))
        full = np.median(loud[-5000:-500] if on else loud[12000:19000])
        return [next((1e3 * (t[i] - .3) for i in range(20000, len(t)) if (loud[i] >= full * 10 ** (-d / 20)) == on), np.nan) for d in ((20, 6, 1) if on else (1, 6, 20))]
    for on, row in zip((False, True), together(one, [(False,), (True,)])): print("on " if on else "off", " ".join(f"{x:.1f}" for x in row) + (" ms: 20, 6 and 1 dB below" if on else " ms: 1, 6 and 20 dB below"))
def guesses():
    """What the transistors' gain is worth, and the foot switch's transistor: the chorus alone for 50 mV, in dB against ours, at 120, 1000 and 4000 Hz."""
    kinds = [("ours", {}), ("gain 200", dict(beta=200)), ("gain 400", dict(beta=400)), ("the lower class of Q9", dict(shut=1.3, amperes=1e-3)), ("strays of 20 pF", dict(stray=20))]
    jobs = [(hz, k) for _, k in kinds for hz in (120, 1000, 4000)]
    found = [y[0][0] for y in together(lambda hz, k: play(.05, hz, dry=ALONE, **k), jobs)]
    for i, (name, _) in enumerate(kinds): print(" ".join(f"{db(found[3 * i + j] / found[j]):6.2f}" for j in range(3)) + f"  {name}")

if __name__ == "__main__":
    tables = dict(clock=clock, doubts=doubts, sweep=sweep, rest=rest, small=small, tones=tones, both=both, dry=dry, foot=foot, guesses=guesses)
    for name in sys.argv[1:] or tables: print(f"{name}:"); tables[name]()
