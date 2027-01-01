# /// script
# dependencies = ["numpy"]
# ///
"""The Boss DC-2 in ngspice: its sound path round two delays that stand for the chips, and what moves the clocks. notes/chorus-bo85.md has the sources. Needs `ngspice` on the
path (brew install ngspice).

  uv run scripts/dimension_circuit.py            all the tables
  uv run scripts/dimension_circuit.py NAME...    only these: clock, sweep, small, tones
"""
import sys
import numpy as np
import spice
spice.SECONDS = 240
from spice import db, part, run, together
from compander_circuit import MODELS, compressor, expander

# the regulator's 6 V and a diode, and the op-amp of the modulator: BA718, by the data sheet of its sister BA728 (0.7 V/us, 0.7 MHz, stops 1.5 V under its supply), whose output is
# taken to reach ground, as the sheet's drawing of its inside suggests
VA = 6.7
HIGH, LOW = VA - 1.35, .02
SLEW, SPEED = .7e6, .7e6
# base to emitter of a 2SA733 at 1 mA, the typical one of NEC's data sheet
VBE = .62

def slow(n, plus, minus, out, slew):
    """An op-amp with its slew, speed and ends, in millivolts per microsecond on a nanofarad."""
    return f"""B1{n} 0 x{n} I = {SLEW * slew * 1e-9} * tanh((v({plus})-v({minus}))*{2 * np.pi * SPEED / SLEW})
C1{n} x{n} 0 1n IC=3
B2{n} x{n} 0 I = max(0, v(x{n})-{HIGH})*50m + min(0, v(x{n})-{LOW})*50m
E1{n} y{n} 0 x{n} 0 1
R1{n} y{n} {out} 100"""

def oscillator(volts, top, vbe=VBE, slew=1.0, farads=105e-12, threshold=.5):
    """`volts`: from the amplifier before it, through `top` ohms. `farads`: 100 pF and what is round them. The MN3102's gates are assumed: they turn at half their supply, 100 ns late."""
    return f"""* what makes the clock
Vva va 0 {VA}
Vc c 0 {volts}
Rt c p {top}
Rl p 0 4.7k
Rh p q 100k
Rb1 va b 1.5k
Rb2 b 0 10k
Re va e 8.2k
Q1 m b e qp
.model qp PNP(IS={1e-3 / np.exp(vbe / .02585)} BF=300)
Rm m k 6.8k
Cm m 0 5p
Ck k 0 {farads - 5e-12} IC=1
{slow("a", "p", "m", "q", slew)}
Bg g1 0 V = {VA}/(1+exp(-(v(q)-{threshold * VA})/20m))
Rg g1 g2 1k
Cg g2 0 100p
Bx g3 0 V = {VA}/(1+exp(-(v(g2)-{VA / 2})/20m))
Rx g3 x 500
Dk k x ds
.model ds D(IS=2.5n N=1.75 RS=1 CJO=2p)
.options temp=26.829 tnom=26.829"""

def period(volts, top, **parts):
    y = run(oscillator(volts, top, **parts), "tran 20n 200u 60u 20n uic", "v(g2)")
    t, v = y[:, 0], y[:, 1]
    ups = [t[i - 1] + (VA / 2 - v[i - 1]) / (v[i] - v[i - 1]) * (t[i] - t[i - 1]) for i in range(1, len(v)) if v[i - 1] < VA / 2 <= v[i]]
    return (ups[-1] - ups[0]) / (len(ups) - 1) if len(ups) > 2 else np.nan
def clock():
    """Milliseconds that 1024 stages take: 512 periods of the clock, each two of the oscillator's."""
    volts = (1.6, 1.8, 2.0, 2.2, 2.5, 2.8, 3.1, 3.4, 3.7, 4.0, 4.3, 4.6, 5.0)
    print("volts " + " ".join(f"{v:6.1f}" for v in volts))
    kinds = [("4.7 k", 4.7e3, {}), ("5.6 k", 5.6e3, {})] + [(f"5.6 k, {name}", 5.6e3, change) for name, change in
        (("base 30 mV less", dict(vbe=VBE - .03)), ("30 mV more", dict(vbe=VBE + .03)), ("amplifier 1.5 times faster", dict(slew=1.5)), ("slower", dict(slew=.67)), ("10 pF more", dict(farads=115e-12)), ("gate at 0.4", dict(threshold=.4)), ("gate at 0.6", dict(threshold=.6)))]
    found = iter(together(lambda v, top, parts: period(v, top, **parts), [(v, top, parts) for _, top, parts in kinds for v in volts]))
    for name, *_ in kinds: print("      " + " ".join(f"{1024e3 * next(found):6.2f}" for _ in volts) + f"  {name}")

def modulator(mode):
    """The triangle and the two volts made of it, for the mode's switches."""
    ohms = {1: 510e3, 2: 510e3, 3: 180e3 + 1 / (1 / 330e3 + 1 / 82e3), 4: 180e3}[mode]
    into = {1: 22e3, 2: 1, 3: 1 / (1 / 22e3 + 1 / 470e3), 4: 1 / (1 / 22e3 + 1 / 220e3)}[mode] + 33e3
    # fast enough for a triangle of a second, and with its ends
    amp = lambda n, p, m, o: f"B1{n} 0 x{n} I = 50m*tanh((v({p})-v({m}))*1k)\nC1{n} x{n} 0 1u IC={VA / 2}\nB2{n} x{n} 0 I = max(0, v(x{n})-{HIGH})*10 + min(0, v(x{n})-{LOW})*10\nE1{n} {o} 0 x{n} 0 1"
    return f"""* what moves the clocks
Vh h 0 {VA / 2}
{amp("a", "p", "m", "sq")}
R34 h m 100k
C37 sq m 10n
R35 sq p 100k
R33 tri p 33k
Rr sq n {ohms}
{amp("b", "h", "n", "tri")}
C29 tri n 5u IC=0
Ri tri c {into}
{amp("d", "h", "c", "va")}
R45 c va 47k
R48 va d 47k
{amp("e", "h", "d", "vb")}
R51 d vb 47k"""
def sweep():
    print("mode, hertz, the triangle's volts, its share of rising, volts at the first clock's amplifier (R45) and at the second's (R51)")
    def one(mode):
        y = run(modulator(mode), "tran 1m 16 4 1m uic", "v(tri) v(va) v(vb)")
        t, tri = y[:, 0], y[:, 1]
        mid = (tri.min() + tri.max()) / 2
        ups = t[1:][(tri[:-1] < mid) & (tri[1:] >= mid)]
        even = np.interp(np.arange(ups[0], ups[-1], 1e-3), t, tri)
        return [mode, (len(ups) - 1) / (ups[-1] - ups[0]), tri.min(), tri.max(), np.mean(np.diff(even) > 0), *(f(y[:, k]) for k in (2, 3) for f in (np.min, np.max))]
    for row in together(one, [(m,) for m in (1, 2, 3, 4)]): print(row[0], " ".join(f"{x:.4f}" for x in row[1:]))

# the chip as in crates/synth-dsp/src/bucket.rs: what it lifts, where it clips at 6.7 V, and its even harmonics
GAIN, WINDOW, LEAN = 1.2, 1.3, .0166

def net(source="AC 1", delays=(5e-3, 7e-3), mono=False, start=(1e-5, 1e-5), offset=0, bends=True):
    """The whole path. `start`: amperes in the averaging of the compressor and the expanders at the beginning. The biases are left out, so volts are off each stage's rest."""
    ideal = lambda n, minus, out: f"E{n} {out} 0 0 {minus} 1e6"
    def smooth(n, into, out):
        # three poles round a follower, whose transistor is at 0.39 mA
        return f"""Ra{n} {into} s1{n} 10k
Ca{n} s1{n} 0 470p
Rb{n} s1{n} s2{n} 10k
Cb{n} s2{n} {out} 1.8n
Rc{n} s2{n} s3{n} 10k
Cc{n} s3{n} 0 220p
{follower(n, f"s3{n}", out)}"""
    follower = lambda n, base, out: f"Gf{n} 0 {out} {base} {out} {.39e-3 / .02585}\nRf{n} {base} {out} {300 * .02585 / .39e-3}\nRe{n} {out} 0 10k"
    def line(n, delay):
        curve = f"{GAIN}*({WINDOW}*(v(u{n})-v(u{n})^5/5)+{LEAN}*({WINDOW}*v(u{n}))^2)" if bends else f"{GAIN}*v(i{n})"
        return f"""Rq{n} lp q{n} 10k
{follower("q" + n, f"q{n}", f"w{n}")}
Cw{n} w{n} i{n} 1u
Rw{n} i{n} 0 125k
Bu{n} u{n} 0 V = max(-1, min(1, v(i{n})/{WINDOW}))
Bt{n} 0 t{n} I = {curve}/1000
Rt{n} t{n} 0 1000
T{n} t{n} 0 o{n} 0 Z0=1000 TD={delay} REL=1e9 ABS=1e9
Ro{n} o{n} 0 1000
Eo{n} k{n} 0 o{n} 0 2
Ck{n} k{n} j{n} 22n
Rj{n} j{n} 0 340k
{smooth("r" + n, f"j{n}", f"v{n}")}
{expander("x" + n, f"v{n}", f"wet{n}", start=start[1], offset=offset)}"""
    def output(n, own, other):
        return f"""R71{n} dry s{n} 33k
C50{n} s{n} out{n} 47p
R75{n} s{n} out{n} 47k
C51{n} s{n} z{n} 4.7n
R74{n} z{n} out{n} 10k
{ideal("o" + n, f"s{n}", f"out{n}")}
R87{n} low s{n} 220k
C59{n} {own} c{n} 18n
R82{n} c{n} s{n} 47k
C55{n} {other} d{n} 3.3n
R80{n} d{n} s{n} 180k
C56{n} d{n} e{n} 1.2n
R84{n} e{n} s{n} 33k
C49{n} out{n} f{n} 1u
R73{n} f{n} 0 100k"""
    return f"""* the pedal, with the effect on
Vin in 0 {source}
R6 in a1 10k
C4 a1 a2 47n
R5 a2 0 1meg
E1a a 0 a2 0 1
R7 a m1 47k
C5 a a3 4.7n
R8 a3 m1 10k
R10 m1 dry 33k
C8 m1 dry 100p
R9 m1 a4 100k
C7 a4 dry 1u
{ideal("1b", "m1", "dry")}
R12 dry b1 68k
C11 b1 0 22n
R11 b1 b2 2.2k
{follower("2", "b2", "b3")}
C6 b3 low 1u
R89 low 0 1meg
C9 dry sq 10u
{compressor("c", "sq", "small", start=start[0], offset=offset)}
* two 3 V Zener diodes back to back, taken to give in at 2 V where only microamperes flow
C16 small zn 1n
Bz zn mc I = 1m * (max(0, v(zn)-v(mc)-2) + min(0, v(zn)-v(mc)+2))
C17 small g1 1u
R16 g1 0 100k
{smooth("5", "g1", "lp")}
{line("1", delays[0])}
{line("2", delays[1])}
Rm wet2 c62 {500 if mono else 1e12}
R90 c62 0 1meg
C62 c62 c86 18n
R86 c86 sA 39k
{output("A", "wet1", "outB")}
{output("B", "wet2", "outA")}
{MODELS}"""

def starts(volts, hz):
    """Where the averaging ends up, roughly, so that little has to settle."""
    dry = volts * .71 * (1 if hz < 1000 else 2)
    small = (dry * 1.1) ** .5
    return [x / 1e4 * 2 / np.pi for x in (small, min(1.2 * small, 1.5))]
def play(volts, hz, turns=8, wait=.35, **knobs):
    n = 400 if hz <= 1000 else 200
    wait = round(wait * hz) / hz
    y = run(net(f"SIN(0 {volts} {hz})", start=starts(volts, hz), **knobs), f"tran {1 / hz / n} {wait + turns / hz} {wait} {1 / hz / n} uic", "v(fA) v(fB) v(small) v(wet1)")
    t = np.arange(turns * n) / (n * hz) + wait
    return [[part(np.interp(t, y[:, 0], y[:, k]), m * hz, n * hz) for m in (1, 2, 3)] for k in (1, 2, 3, 4)]
def small():
    """The path at -20 dB, by frequency: the first harmonic at both outputs, the compressor's and one expander's."""
    jobs = [(.1, hz, mono) for mono in (False, True) for hz in (110, 220, 410, 1000, 2510, 5010)]
    for (volts, hz, mono), y in zip(jobs, together(lambda v, hz, mono: play(v, hz, mono=mono), jobs)):
        print(f"({str(mono).lower()}, {hz:.1f}, [" + ", ".join(f"{h[0]:.5f}" for h in y) + "]),", flush=True)
def tones():
    """Loud tones: the output A, and its harmonics below the first in dB. The offset has the sign that crates/synth-dsp/src/compander.rs gives it; a real cell may lean either way."""
    jobs = [(volts, hz) for volts in (.01, .3, 1) for hz in (110, 410, 1000)]
    for (volts, hz), y in zip(jobs, together(lambda v, hz: play(v, hz, offset=-.9e-3), jobs)):
        print(f"({volts}, {hz:.1f}, [{y[0][0]:.5f}, {db(y[0][1] / y[0][0]):.1f}, {db(y[0][2] / y[0][0]):.1f}], [{y[3][0]:.5f}, {db(y[3][1] / y[3][0]):.1f}, {db(y[3][2] / y[3][0]):.1f}]),", flush=True)

if __name__ == "__main__":
    tables = dict(clock=clock, sweep=sweep, small=small, tones=tones)
    for name in sys.argv[1:] or tables: tables[name]()
