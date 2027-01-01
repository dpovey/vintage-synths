# /// script
# dependencies = ["numpy"]
# ///
"""The RE-301's amplifiers in ngspice, typed from the drawings in its service notes (serial numbers from 764800 on), to hold `crates/synth-dsp/src/tape_echo/circuits.rs`
against. notes/echo-r77.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/tape_echo_circuit.py           all the tables; the tests in tape_echo/tests.rs hold the numbers of `levels` and `harmonics`
  uv run scripts/tape_echo_circuit.py NAME...   only these: levels, harmonics, followers, clock, treble
"""
import sys
import numpy as np
from spice import db, run, together

HERTZ = [30, 100, 300, 1000, 3000, 8000, 15000]
HEAD = """* part of an RE-301
.model d1s2473 D(IS=2.5n N=1.8)
.model c732 npn(IS=10f BF=300)
Vp vp 0 14.5
Vm vm 0 -14.5
"""
def amp(name, plus, minus, out): return f"E{name} {out} 0 {plus} {minus} 1e6\n"
def pot(name, top, wiper, bottom, ohms, up): return f"R{name}a {top} {wiper} {ohms * (1 - up) + 1}\nR{name}b {wiper} {bottom} {ohms * up + 1}\n"
def follower(name, base, out, real, load="10k"):
    """An emitter follower to the negative supply; or only what it is there for."""
    return f"Q{name} vp {base} {out} c732\nRe{name} {out} vm {load}\n" if real else f"E{name} {out} 0 {base} 0 1\n"

def record(amperes, source="AC 1", back="0"):
    """IC5b and IC7, from the mixer to the recording head's resistor. IC7 is a pair of transistors whose difference goes out."""
    return HEAD + f"Vin in 0 DC 0 {source}\nVb plus 0 {back}\n" + amp("5b", "plus", "m", "o") + f"""R12 in m 68k
R13 m n 27k
R14 n o 27k
C3 n o 250p
R19 n s1 2.2k
C6 s1 s2 3300p
R20 s2 0 220
B7 n 0 I={amperes}*tanh(v(s2)/0.0517)
C4 o h 1u
R15 h 0 6.8k
"""
def play():
    """From the tape's magnetism to IC13a's output: a head gives volts by how fast that changes."""
    return HEAD + "Vin in 0 AC 1\n" + amp("13", "p", "m", "o") + """C37 in d 470p
Rd d 0 24k
C39 d p .1u
R121 p 0 220k
R122 m l 4.7k
C80 l 0 10u
R123 m o 1meg
C40 m o 2200p
"""
def board(source, intensity=.5, echo=.5, reverb=.5, gates=False, real=False):
    """All that meets at Q9 and Q10. `source`: which of the four amplifiers gives the sound."""
    inputs = "".join(f"V{n} {n} 0 {'AC 1' if n == source else '0'}\n" for n in ("echo", "sos", "chorus", "spring"))
    gate = 300 if gates else 1e9
    return HEAD + inputs + "C41 echo t .47u\n" + pot("6", "t", "w6", "0", 1e4, intensity) + pot("18", "w6", "back", "0", 5e4, .82) + "R164 back 0 100k\n" \
        + pot("7", "t", "w7", "0", 1e4, echo) + f"""R147 w7 b 22k
R125 w7 0 470k
C44 sos s .1u
R171 s b 22k
R172 s 0 100k
C22 chorus c 1u
R144 c a 100k
R145 c b 47k
C73 spring r 1u
""" + pot("8", "r", "w8", "0", 1e4, reverb) + f"""R146 w8 a 27k
R130 w8 0 100k
R148 a 0 100k
R149 b 0 220k
C85 b 0 470p
C78 a ga .01u
Rga ga 0 {gate}
C79 b gb .027u
Rgb gb 0 {gate}
""" + follower("9", "a", "ea", real, "27k") + follower("10", "b", "eb", real, "27k")
def tone(bass, treble):
    return HEAD + "Vin in 0 AC 1\n" + amp("16", "0", "m", "o") + "C64 in i .47u\nR300 i l 10k\nR301 o r 10k\n" + pot("10", "l", "wb", "r", 1e5, bass) \
        + "C201 l wb .022u\nC202 wb r .022u\nR303 wb m 47k\n" + pot("9", "i", "wt", "o", 1e5, treble) + "C200 wt m .0015u\nC66 m o 100p\n"
def jacks(source, joined):
    inputs = "".join(f"V{n} {n} 0 {'AC 1' if n == source else '0'}\n" for n in ("fa", "fb", "direct"))
    return HEAD + inputs + f"""R156 fa x 1.8k
C94 x 0 1500p
R169 x y 8.2k
C68 y ja 1u
R157 fb u 1.8k
C95 u 0 1500p
R170 u v 8.2k
C69 v jb 1u
R159 jb 0 10k
C2 direct z .47u
R163 z 0 100k
R158 z ja 10k
Rj ja jb {1e-3 if joined else 1e12}
"""
def before(real=False):
    return HEAD + "Vin in 0 AC 1\nR30 in p 22k\nC7 in p 6800p\nR31 p 0 10k\nR32 p q 10k\nR33 q r 10k\nC9 q e 3300p\nC10 r 0 1500p\n" + follower("5", "r", "e", real) + "C11 e k 1u\nR48 k 0 100k\n"
def after(real=False):
    return HEAD + "Vin in 0 AC 1\nR52 in 1 22k\nC16 1 g 3300p\nR56 g 0 10k\nR53 1 2 10k\nR54 2 3 10k\nR55 3 4 15k\nC17 2 e 1500p\nC18 3 e 1500p\nC19 4 0 470p\n" \
        + follower("7", "4", "e", real) + "C20 e k .47u\nR59 k 0 10k\nR124 k 0 470k\n"
def spring():
    return HEAD + "Vin in 0 AC 1\n" + amp("15", "p", "m", "o") + "R153 in p 1k\nC72 p 0 47p\nR152 m l 1.5k\nC70 l 0 1u\nR154 m o 100k\nC71 m o 250p\n"

def gains(net, out): return [round(float(db(run(net, f"ac lin 1 {f} {f}", f"vm({out})")[0][1])), 2) for f in HERTZ]
def levels():
    print(f"dB at {HERTZ} Hz")
    rows = {f"record {1e3 * i:g} mA": (record(i), "h") for i in (.84e-3, .3e-3, .05e-3)} | {"play": (play(), "o"), "before": (before(), "k"), "after": (after(), "k"), "spring": (spring(), "o")}
    rows |= {f"board {s} {k}, {o}": (board(s, *k), o) for s, k, o in (
        ("echo", (.5, .5, 0), "b"), ("echo", (.2, 1, 0), "b"), ("echo", (.5, .5, 0), "back"), ("echo", (1, 0, 0), "back"), ("echo", (.5, .5, 0), "w7"),
        ("sos", (.5, .5, 0), "b"), ("chorus", (.5, .5, .5), "a"), ("chorus", (.5, .5, .5), "b"), ("spring", (0, 0, 1), "a"), ("spring", (0, 0, .5), "a"))}
    rows |= {"gates, a": (board("spring", 0, 0, 1, True), "a"), "gates, b": (board("echo", 0, 1, 0, True), "b")}
    rows |= {f"tone {b} {t}": (tone(b, t), "o") for b, t in ((.5, .5), (1, 1), (0, 0), (.75, .25))}
    rows |= {f"jacks {s} {'one' if j else 'two'} {o}": (jacks(s, j), o) for s, j, o in (("fa", 1, "ja"), ("direct", 1, "ja"), ("fa", 0, "ja"), ("fb", 0, "jb"), ("direct", 0, "ja"))}
    for name, x in zip(rows, together(gains, rows.values())): print(f"  {name:<34} {x}")
def harmonics():
    print("the recording amplifier: control current, hertz, volts in: volts of the first harmonic out, and the third in dB below it")
    def one(amperes, hz, volts):
        step = 1 / hz / 400
        d = run(record(amperes, f"SIN(0 {volts} {hz})"), f"tran {step} {.3 + 20 / hz} .3 {step}", "v(h)")
        at = d[0, 0] + np.arange(8000) / 8000 * 20 / hz
        assert d[-1, 0] > .2999 + 20 / hz
        y = np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[20, 60]] / 4000
        return f"  ({amperes}, {hz}.0, {volts}, [{y[0]:.4f}, {db(y[1] / y[0]):.1f}]),"
    for l in together(one, [(i, f, v) for i in (.84e-3, .3e-3) for f in (1000, 5000) for v in (.1, 1, 3)]): print(l)
def followers():
    print("what real transistors change where ours has perfect followers, dB")
    for name, one, two in (("before", (before(), "k"), (before(True), "k")), ("after", (after(), "k"), (after(True), "k")),
                           ("Q10", (board("echo"), "eb"), (board("echo", real=True), "eb")), ("Q9", (board("spring"), "ea"), (board("spring", real=True), "ea"))):
        print(f"  {name:<8}", [round(b - a, 2) for a, b in zip(gains(*one), gains(*two))])
def clock():
    print("the chorus's oscillator, IC9: kilohertz at the chip, by the volts behind C24; the drawing says 25 to 125 for -2.5 to -11.5 V")
    def one(volts):
        # gates that turn at half the supply within 0.2 V, 60 ns after their input
        gate = lambda name, i, o: f"B{name} {o}x 0 V=-7.25-7.25*tanh((v({i})+7.25)/0.2)\nRg{name} {o}x {o} 1k\nCg{name} {o} 0 60p\n"
        net = HEAD + f"Vc c 0 {volts}\n" + gate("c", "x", "y") + gate("d", "y", "z") + gate("a", "i", "t") + "R63 x t 56k\nC82 x z 5p\nR64 x j 120k\nR65 j z 22k\nD26 j c d1s2473\nR73 z i 120k\nC23 i t 100p\n.ic v(t)=-5 v(z)=0\n"
        d = run(net, "tran 20n 400u 100u 20n uic", "v(z)")
        up = np.flatnonzero((d[:-1, 1] < -7.25) & (d[1:, 1] >= -7.25))
        hz = (len(up) - 1) / (d[up[-1], 0] - d[up[0], 0])
        swing = 2.861 + 56 / 120 * (min(volts + .6, -1.12) + 7.25)
        return f"  {volts:6.1f} V: {hz / 2e3:6.1f} kHz; by the sum that is played {1e3 / (4 * swing / .604 + 1.2):6.1f}"
    for l in together(one, [(v,) for v in (-2.5, -4, -6, -8, -10, -11.5)]): print(l)
def treble():
    print("the recording amplifier's lift at 2, 5 and 10 kHz against 100 Hz, dB, by the time to the third head")
    for ms in (210, 250, 320, 450, 720):
        speed = 85.33 / ms
        control = max(-150 / 56 * (2 + 5.5 * (speed - 85.33 / 720) / (85.33 / 210 - 85.33 / 720)), -13.3)
        i = (control + 13.8) / 1e4
        d = [float(db(run(record(i), f"ac lin 1 {f} {f}", "vm(h)")[0][1])) for f in (100, 2000, 5000, 10000)]
        print(f"  {ms} ms: {1e3 * i:.3f} mA,", [round(x - d[0], 1) for x in d[1:]])

if __name__ == "__main__":
    for name in sys.argv[1:] or ["levels", "harmonics", "followers", "clock", "treble"]: globals()[name]()
