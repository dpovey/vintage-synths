# /// script
# dependencies = ["numpy"]
# ///
"""One half of an NE570 in ngspice, with the transistors of its gain cell, as an expander and as a compressor: what crates/synth-dsp/src/compander.rs is compared with.
notes/compander.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/compander_circuit.py            both tables
  uv run scripts/compander_circuit.py NAME...    only these: tones, steps
"""
import sys
import numpy as np
import spice
spice.SECONDS = 180
from spice import db, part, run, together

DBM = .775 * 2 ** .5
def peak(dbm): return DBM * 10 ** (dbm / 20)

def half(n, into, summing, rectifier=.47e-6, offset=.9e-3, start=45e-9, input=10e-6):
    """The rectifier and the cell with `n` in their nodes' names, from `into` to the amplifier's input `summing`. `start`: amperes in the averaging at the beginning."""
    first = 2 * .02585 * np.log(start / 1e-15) + 1e4 * start
    return f"""Vp{n} vp{n} 0 5
Vn{n} vn{n} 0 -5
Cin{n} {into} x{n} {input}
* the rectifier's virtual ground, its bias, and the averaging behind a mirror of two diodes
R1{n} x{n} r{n} 10k
Vr{n} r{n} 0 0
Bav{n} 0 av{n} I = min(470u, abs(i(Vr{n}) + 45n)) * (1 - (min(470u, abs(i(Vr{n}) + 45n)) / 1.45m)^2)
Cav{n} av{n} 0 {rectifier} IC={first}
R5{n} av{n} d{n} 10k
Da{n} d{n} f{n} dx
Db{n} f{n} g{n} dx
Vg{n} g{n} 0 0
* the cell: an amplifier makes the first pair carry the sound, and the second pair does as the first. What it can't take goes through the two diodes
R2{n} x{n} a{n} 20k
I1{n} vp{n} a{n} 140u
Q1{n} a{n} a{n} e{n} qx
Q2{n} vp{n} b{n} e{n} qx
I2{n} e{n} vn{n} 280u
Bop{n} b{n} 0 V = 0.4*tanh(-2.5e4*v(a{n}))
Ca{n} a{n} 0 2p
Dp{n} a{n} 0 dx
Dn{n} 0 a{n} dx
Voff{n} b{n} b3{n} {-offset}
Q3{n} c3{n} b3{n} e3{n} qx
Q4{n} c4{n} 0 e3{n} qx
Bt{n} e3{n} vn{n} I = 2 * i(Vg{n})
V3{n} vp{n} c3{n} 0
V4{n} vp{n} c4{n} 0
Bout{n} 0 {summing} I = i(V4{n}) - i(V3{n})"""
MODELS = """.model dx D(IS=1e-15)
.model qx NPN(IS=1e-16 BF=1e5)
.options temp=26.829 tnom=26.829 reltol=1e-5 abstol=1e-13 vntol=1e-8"""
def amplifier(n, summing, out, down=2, up=5):
    """1 MHz, 2 V down and 5 V up from its rest, with the resistor to ground at its input."""
    return f"""R4{n} {summing} 0 30k
Gamp{n} 0 h{n} 0 {summing} 1
Rg{n} h{n} 0 1e5
Cg{n} h{n} 0 {1 / (2 * np.pi * 1e6)}
Bh{n} h{n} 0 I = max(0, v(h{n}) - {up}) * 1k + min(0, v(h{n}) + {down}) * 1k
Eout{n} {out} 0 h{n} 0 1"""
def expander(n, into, out, **parts): return f"{half(n, into, f'm{n}', **parts)}\nRf{n} m{n} {out} 20k\n{amplifier(n, f'm{n}', out)}"
def compressor(n, into, out, **parts):
    return f"{half(n, out, f'm{n}', **parts)}\nRf{n} {into} m{n} 20k\nRd1{n} {out} mid{n} 10k\nRd2{n} mid{n} m{n} 10k\nCd{n} mid{n} 0 10u\n{amplifier(n, f'm{n}', out)}"

def net(kind, source, **parts):
    """The volts are off the chip's reference; what sets the amplifier's rest is left out but for the compressor's two resistors."""
    return f"* half an NE570 as {kind}\nVin in 0 {source}\n{dict(expander=expander, compressor=compressor)[kind]('z', 'in', 'out', **parts)}\n{MODELS}"

def tone(kind, dbm, hz, **parts):
    # over whole turns, after the averaging has settled
    top = peak(dbm)
    share = dbm if kind == "expander" else dbm / 2
    start = peak(share) / 1e4 * 2 / np.pi
    n, turns, wait = 400, 8, round(.3 * hz) / hz
    y = run(net(kind, f"SIN(0 {top} {hz})", start=start, **parts), f"tran {1 / hz / n} {wait + turns / hz} {wait} {1 / hz / n} uic", "v(out)")
    t = np.arange(turns * n) / (n * hz) + wait
    v = np.interp(t, y[:, 0], y[:, 1])
    v -= v.mean()
    first, *rest = [part(v, k * hz, n * hz) for k in (1, 2, 3)]
    return first, *(db(x / first) for x in rest)

def tones():
    jobs = [("expander", dbm, hz) for dbm, hz in ((-30, 1000), (-10, 1000), (0, 1000), (0, 100), (-20, 100))] + [("compressor", dbm, hz) for dbm, hz in ((-40, 1000), (0, 1000), (6, 1000), (0, 100), (-20, 100))]
    for (kind, dbm, hz), (first, second, third) in zip(jobs, together(tone, jobs)): print(f'("{kind}", {dbm:.1f}, {hz:.1f}, {first:.5f}, [{second:.1f}, {third:.1f}]),')

def step(kind, from_, to):
    """The top of every wave of 2 kHz after a step: volts by milliseconds."""
    hz, at = 2000, .3
    share = from_ if kind == "expander" else from_ / 2
    wave = f"Bin in 0 V = sin(6.283185307179586*{hz}*time) * (time < {at} ? {peak(from_)} : {peak(to)})"
    text = net(kind, "DC 0", offset=0, start=peak(share) / 1e4 * 2 / np.pi).replace("Vin in 0 DC 0", wave)
    y = run(text, f"tran 5u {at + .03} {at - .001} 2.5u uic", "v(out)")
    return [max(np.abs(y[(y[:, 0] >= at + ms * 1e-3) & (y[:, 0] < at + ms * 1e-3 + .5e-3), 1])) for ms in (0, 1, 2, 5, 10, 25)]
def steps():
    jobs = [("compressor", -40, 0), ("compressor", 0, -40), ("expander", -20, 0), ("expander", 0, -20)]
    for (kind, a, b), y in zip(jobs, together(step, jobs)): print(f'("{kind}", {a:.1f}, {b:.1f}, [' + ", ".join(f"{x:.4f}" for x in y) + "]),")

if __name__ == "__main__":
    for name in sys.argv[1:] or ("tones", "steps"): {"tones": tones, "steps": steps}[name]()
