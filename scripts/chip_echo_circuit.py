# /// script
# dependencies = ["numpy"]
# ///
"""The Electro-Harmonix Deluxe Memory Man of 1978 (EH-7850) in ngspice: what moves its clock, and its sound path round a delay that stands for its two chips.
notes/echo-eh78.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/chip_echo_circuit.py            all the tables
  uv run scripts/chip_echo_circuit.py NAME...    only these: clock, doubts, slow, small, tones, repeats, blend
"""
import sys
import numpy as np
import spice
spice.SECONDS = 240
from spice import db, part, run, together
from compander_circuit import MODELS, amplifier, half

# ground is the positive end of the supply
SUPPLY = -15.7
# the drawing has 240 pF, and the maker's calibration says to change it until the longest period is 120 to 140 us: with this it is 127
FARADS = 280e-12
MODULE = ".options temp=26.829 tnom=26.829"

def clock_net(ohms, volts, farads=FARADS, lag=100e-9, drive=250, diode="CJO=25.89p M=.44 VJ=.3245 TT=5.7u", stray=8e-12, low=-8.9):
    """The CD4047's oscillator: pin 1 follows the timing node (pin 3) and pin 2 goes against it, and both turn when it passes half the supply. `ohms`: 5.6 k and the DELAY pot.
    `volts`: at the 2.2 uF, over the rail that the slow oscillator stands on. The gates' `lag` and `drive` are typical ones of the data sheet."""
    half = SUPPLY / 2
    return f"""* the clock
Bs s0 0 V = {half} + {-half}*tanh((v(p3)-{half})*200)
Rl s0 s1 1k
Cl s1 0 {lag / .693e3} IC={SUPPLY}
Bh h 0 V = {half} + {-half}*tanh((v(s1)-{half})*20)
Bn n 0 V = {SUPPLY} - v(h)
R1 h p1 {drive}
R2 n p2 {drive}
Rt p2 p3 {ohms}
Ct p1 p3 {farads} IC=0
Cs p3 0 {stray}
Ca p1 a 1n IC={SUPPLY - low}
Ck p3 k 1n IC={SUPPLY - low - volts}
D1 a k d4001
Ra a l 27k
Rk k m 27k
Vl l 0 {low}
Vm m l {volts}
.model d4001 D(IS=14.11n N=1.984 RS=33.89m {diode} BV=75)
{MODULE}"""
def period(ohms, volts, **parts):
    """Microseconds of one period at the chips' clock pins, which is two of the oscillator's, and the microamperes that the diode sends into the 2.2 uF."""
    about = 4.4 * ohms * 280e-12 + 1e-6
    stop = 400e-6 + 24 * about
    step = about / 800
    y = run(clock_net(ohms, volts, **parts), f"tran {step:.4g} {stop:.6g} {stop - 20 * about:.6g} {step:.4g} uic", "v(h) i(Vm)")
    t, v = y[:, 0], y[:, 1] - SUPPLY / 2
    ups = [t[i - 1] - v[i - 1] / (v[i] - v[i - 1]) * (t[i] - t[i - 1]) for i in range(1, len(v)) if v[i - 1] < 0 <= v[i]]
    if len(ups) < 5: return np.nan, np.nan
    n = (len(ups) - 1) // 2 * 2
    i = (t >= ups[0]) & (t <= ups[n])
    return 1e6 * (ups[n] - ups[0]) / (n / 2), 1e6 * np.trapezoid(y[i, 2], t[i]) / (ups[n] - ups[0])
VOLTS = (0, .4, .8, 1.2, 1.7, 2.3, 3.0, 3.6)
# DELAY's pot ends at 105.6 k; ours goes on for the longest delays with much DEPTH
OHMS = (5.6e3, 10e3, 20e3, 40e3, 70e3, 105.6e3, 130e3)
def clock():
    """What crates/synth-dsp/src/chip_echo/clock.rs has: for each of `OHMS`, microseconds of the chips' clock and microamperes, by the volts at the 2.2 uF."""
    found = iter(together(period, [(o, v) for o in OHMS for v in VOLTS]))
    for o in OHMS:
        row = [next(found) for _ in VOLTS]
        print(f"({o:.0f}.0, [" + ", ".join(f"{t:.3f}" for t, _ in row) + "], [" + ", ".join(f"{i:.2f}" for _, i in row) + "]),", flush=True)
def doubts():
    """What no drawing gives, and the drawn 240 pF: the shortest and the longest period with CHORUS at rest, and the one in the middle with CHORUS all the way up, at either end of its swing."""
    usual = "CJO=25.89p M=.44 VJ=.3245 TT=5.7u"
    places = [(5.6e3, .42), (105.6e3, .45), (55.6e3, 1.05), (55.6e3, 2.75)]
    kinds = [("ours", {}), ("240 pF, as drawn", dict(farads=240e-12)), ("a diode that stores nothing", dict(diode=usual.replace("5.7u", "0"))), ("one of 40 pF", dict(diode="CJO=40p M=.45 VJ=.7 TT=2u")),
             ("gates twice as slow", dict(lag=200e-9)), ("half as slow", dict(lag=50e-9)), ("15 pF more of wiring", dict(stray=23e-12))]
    found = iter(together(lambda o, v, parts: period(o, v, **parts), [(o, v, parts) for _, parts in kinds for o, v in places]))
    for name, _ in kinds: print(" ".join(f"{next(found)[0]:8.2f}" for _ in places) + f"  {name}", flush=True)

def slow_net(farads):
    """The slow oscillator, with the CHORUS/VIBRATO pot all the way up. The 4558 stops a volt from either end."""
    amp = lambda n, p, m, o: f"G{n} 0 x{n} {p} {m} 1m\nRx{n} x{n} 0 1e9\nCx{n} x{n} 0 30p IC=-7\nBh{n} x{n} 0 I = max(0, v(x{n})+1)*10 + min(0, v(x{n})+14.7)*10\nE{n} {o} 0 x{n} 0 1"
    return f"""* what moves the clock
Vs s 0 {SUPPLY}
R1 s l 13k
C1 l 0 1u IC=-9
R2 0 ref 15k
R3 ref l 3.3k
{amp(1, "plus", "ref", "square")}
R4 square plus 910k
R5 plus tri 120k
R6 square m 910k
C2 m tri {farads} IC=0
{amp(2, "ref", "m", "tri")}
Rp tri l 100k
R7 tri node 7.5k
C3 node l 2.2u IC=1
Gd l node node l -11.7u
Id l node 60.2u
{MODULE}"""
def slow():
    print("the switch, hertz, the triangle's volts over its rail, lowest and highest, and those at the 2.2 uF")
    def one(farads, stop):
        y = run(slow_net(farads), f"tran {stop / 20000} {stop} {stop / 3} {stop / 20000} uic", "v(tri)-v(l) v(node)-v(l)")
        t, x = y[:, 0], y[:, 1] - np.mean(y[:, 1])
        ups = t[1:][(x[:-1] < 0) & (x[1:] >= 0)]
        return [(len(ups) - 1) / (ups[-1] - ups[0]), *(f(y[:, k]) for k in (1, 2) for f in (np.min, np.max))]
    for name, row in zip(("chorus", "vibrato"), together(one, [(2.82e-6, 9), (.47e-6, 2)])): print(name, " ".join(f"{x:.4f}" for x in row))

# the chip as in crates/synth-dsp/src/bucket.rs: where it clips at 15 V, and its even harmonics; the trimmers after both take its gain back
WINDOW, LEAN = 2.487, .0052
bend = lambda n, into, out: f"Bu{n} u{n} 0 V = max(-1, min(1, v({into})/{WINDOW}))\nB{n} {out} 0 V = {WINDOW}*(v(u{n})-v(u{n})^11/11)+{LEAN}*({WINDOW}*v(u{n}))^2"
def ideal(n, plus, minus, out):
    """An amplifier of a 4558 that stops a volt from either end of the supply, in whose middle it rests."""
    return f"G{n} 0 x{n} {plus} {minus} 1\nRx{n} x{n} 0 1e5\nCx{n} x{n} 0 53n\nBx{n} x{n} 0 I = max(0, v(x{n})-6.85)*100 + min(0, v(x{n})+6.85)*100\nE{n} {out} 0 x{n} 0 1"
def sound_net(source, level=78e3, back=0.0, delay=40e-3, start=(1e-5, 1e-5), offset=-.9e-3):
    """From the jack to `dry`, the first amplifier's output, and `wet`, the last one's. `level`: ohms of the LEVEL pot; `back`: FEEDBACK's share of its pot. Volts are off each
    stage's rest. The amplifiers that hold the sound further from their ends are perfect."""
    return f"""* the sound
Vin in 0 {source}
C1 in a 100n
R1 a m1 100k
R2 m1 dry {22e3 + level}
C2 m1 dry 27p
{ideal(1, "0", "m1", "dry")}
R3 dry p2 100k
C3 dry p2 1.2n
R4 p2 b 100k
C4 b wiper 22n
R5 m2 up 200k
R6 m2 c 200k
C5 c 0 1u
{ideal(2, "p2", "m2", "up")}
C6 up d 220n
R7 d mc 20k
R8 d mc 68k
{half("c", "small", "mc", rectifier=1e-6, offset=offset, start=start[0], input=5e-6)}
R9 small e 68k
R10 e mc 68k
C7 e 0 10u
{amplifier("c", "mc", "small", 8.96, 3.74)}
R11 small f 24k
R12 f 0 51k
C8 f g 2.7n
R13 f h 16k
C9 h 0 2.7n
E3 g 0 h m3 1e6
R14 g m3 33k
R15 m3 0 33k
R16 g i 1k
C10 i 0 33n
C11 i chip 1.1u
R17 chip 0 108k
{bend("1", "chip", "one")}
Em two 0 one 0 -1
{bend("2", "two", "late")}
Bt 0 t I = v(late)*1.13/1000
Rt t 0 1000
T t 0 o 0 Z0=1000 TD={delay} REL=1e9 ABS=1e9
Ro o 0 1000
Eo k 0 o 0 2
C12 k n1 220n
R18 n1 m4 680k
R19 m4 q 135k
E4 q 0 0 m4 1e6
R20 q r 16k
R21 r s1 16k
C13 s1 0 2.7n
C14 r w 2.7n
E5 w 0 s1 m5 1e6
R22 w m5 33.2k
R23 m5 m5a 24.3k
C15 m5a 0 5u
R24 w lp 470
C16 lp 0 47n
R25 lp y1 15k
R26 y1 z1 16k
C17 z1 0 2.7n
C18 y1 aa 2.7n
E6 aa 0 z1 m6 1e6
R27 aa m6 15k
R28 m6 m6a 39k
C19 m6a 0 5u
{half("x", "aa", "mx", rectifier=1e-6, offset=offset, start=start[1], input=4.7e-6)}
R29 big mx 27.5k
{amplifier("x", "mx", "big", 6.95, 5.75)}
C20 big fb1 470n
R30 fb1 fb2 1k
C21 fb2 0 47n
R31 fb2 wiper {max(1 - back, 1e-4) * 10e3}
R32 wiper 0 {max(back, 1e-4) * 10e3}
R33 big m7 240k
R34 m7 wet 180k
R35 m7 de1 330k
C22 de1 wet 120p
C23 m7 wet 150p
R36 big p7 100k
C24 p7 0 1u
E7 wet 0 p7 m7 1e6
{MODELS}"""
def starts(volts):
    """Where the averaging ends up, roughly, so that little has to settle."""
    small = (volts * 1.29 * .775 * 2 ** .5) ** .5
    return (small / 1e4 * 2 / np.pi,) * 2
def play(volts, hz, turns=8, wait=2.0, columns="v(dry) v(d) v(small) v(chip) v(aa) v(big) v(wet)", **knobs):
    # the compressor's two 68 k and 10 uF take a second and more to come to rest
    n = 400 if hz <= 1000 else 150
    wait = round(wait * hz) / hz
    y = run(sound_net(f"SIN(0 {volts} {hz})", start=starts(volts), **knobs), f"tran {1 / hz / n} {wait + turns / hz} {wait} {1 / hz / n} uic", columns)
    t = np.arange(turns * n) / (n * hz) + wait
    return [[part(np.interp(t, y[:, 0], y[:, k]), m * hz, n * hz) for m in (1, 2, 3)] for k in range(1, y.shape[1])]
def small():
    """By frequency, for 0.25 V: the first amplifier, the NE570's pins 6 and 7, the first chip's input, pins 14 and 15, pin 10, and the last amplifier."""
    jobs = [(.25, hz) for hz in (55, 110, 250, 900, 2500, 3200, 3800, 5000)]
    for (volts, hz), y in zip(jobs, together(lambda v, hz: play(v, hz, wait=2.0 if hz < 2000 else 1.2), jobs)): print(f"({hz:.1f}, [" + ", ".join(f"{h[0]:.5f}" for h in y) + "]),", flush=True)
def tones():
    """Loud and soft ones: the echo's volts and its second and third harmonic below them in dB, then the dry sound's."""
    jobs = [(volts, hz) for volts in (.01, .1, .5) for hz in (110, 410, 1000)] + [(1.5, 110), (1.5, 410)]
    for (volts, hz), y in zip(jobs, together(lambda v, hz: play(v, hz, level=500e3 if v > 1 else 78e3, columns="v(wet) v(dry)"), jobs)):
        print(f"({volts}, {hz:.1f}, " + ", ".join(f"[{h[0]:.5f}, {db(h[1] / h[0]):.1f}, {db(h[2] / h[0]):.1f}]" for h in y) + "),", flush=True)
def repeats():
    """A burst of 410 Hz, 20 ms long, 60 ms between echoes, at four places of FEEDBACK: how loud each of the first eight is, as volts rms at the last amplifier, without what is slower than the sound.
    It begins at rest, as ngspice finds it: from typed volts the capacitors would still be settling."""
    def one(back):
        y = run(sound_net("PWL(0 0 1 0)", back=back, delay=60e-3).replace("Vin in 0 PWL(0 0 1 0)", "Bin in 0 V = .4*sin(2*pi*410*time)*(time < 20/1000 ? 1 : 0)"), "tran 20u .56 0 20u", "v(wet)")
        # the capacitors that hold the chip's amplifiers at rest settle meanwhile: that slow part is no echo
        t = np.arange(0, .06, 2e-5)
        def loud(k):
            v = np.interp(k * .06 + t, y[:, 0], y[:, 1])
            return np.sqrt(np.mean((v - np.polyval(np.polyfit(t, v, 3), t)) ** 2))
        return [loud(k) for k in range(1, 9)]
    for back, row in zip((.2, .45, .65, 1.0), together(one, [(b,) for b in (.2, .45, .65, 1.0)])): print(f"({back}, [" + ", ".join(f"{x:.5f}" for x in row) + "]),", flush=True)
def blend():
    """By hertz and BLEND: how many dB the jack gives of the dry sound and of the echo, each alone. The jack carries no load."""
    def one(hz, turn):
        found = []
        for dry, wet in ((1, 0), (0, 1)):
            net = f"""* from both amplifiers to the jack
Vd dry 0 SIN(0 {dry} {hz})
Vw wet 0 SIN(0 {wet} {hz})
C1 dry top 22u
R1 top 0 47k
C2 wet low 10u
R2 top wiper {max(10e3 * turn, .01)}
R3 wiper low {max(10e3 * (1 - turn), .01)}
R4 wiper jack 150
C3 jack 0 4.7n
"""
            n, turns = 400, 20
            y = run(net, f"tran {1 / hz / n} {2 * turns / hz} {turns / hz} {1 / hz / n}", "v(jack)")
            t = np.arange(turns * n) / (n * hz) + turns / hz
            found.append(db(part(np.interp(t, y[:, 0], y[:, 1]), hz, n * hz)))
        return found
    jobs = [(hz, turn) for hz in (1000, 2500, 3200, 5000, 10000, 15000) for turn in (0, .25, .5, .75, 1)]
    found = iter(together(one, jobs))
    for hz in (1000, 2500, 3200, 5000, 10000, 15000): print(f"({hz}.0, [" + ", ".join("[{:.2f}, {:.2f}]".format(*next(found)) for _ in range(5)) + "]),", flush=True)

if __name__ == "__main__":
    tables = dict(clock=clock, doubts=doubts, slow=slow, small=small, tones=tones, repeats=repeats, blend=blend)
    for name in sys.argv[1:] or tables: tables[name]()
