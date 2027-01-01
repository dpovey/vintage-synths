# /// script
# dependencies = ["numpy"]
# ///
"""The Electro-Harmonix Deluxe Memory Man of 1978 (EH-7850) in ngspice: what moves its clock, and its sound path round a delay that stands for its two chips.
notes/echo-eh78.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/chip_echo_circuit.py            all the tables
  uv run scripts/chip_echo_circuit.py NAME...    only these: clock, slow
"""
import sys
import numpy as np
import spice
spice.SECONDS = 240
from spice import run, together

# ground is the positive end of the supply
SUPPLY = -15.7
MODULE = ".options temp=26.829 tnom=26.829"

def clock_net(ohms, volts, farads=240e-12, lag=100e-9, drive=250, diode="CJO=25.89p M=.44 VJ=.3245 TT=5.7u", stray=8e-12, low=-8.9):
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
VOLTS = (0, .3, .7, 1.2, 1.8, 2.5)
def clock():
    print("microseconds of the chips' clock by volts at the 2.2 uF; microamperes into it\nohms    " + " ".join(f"{v:14.1f}" for v in VOLTS))
    for name, parts in [("", {}), ("no storage in the diode", dict(diode="CJO=25.89p M=.44 VJ=.3245 TT=0")), ("another maker's", dict(diode="CJO=40p M=.45 VJ=.7 TT=2u"))]:
        print(name)
        jobs = [(ohms, v) for ohms in (5.6e3, 15e3, 55.6e3, 105.6e3) for v in VOLTS]
        found = iter(together(lambda o, v: period(o, v, **parts), jobs))
        for ohms in (5.6e3, 15e3, 55.6e3, 105.6e3): print(f"{ohms:8.0f}" + " ".join("{:8.3f}{:6.2f}".format(*next(found)) for _ in VOLTS), flush=True)

if __name__ == "__main__":
    tables = dict(clock=clock)
    for name in sys.argv[1:] or tables: tables[name]()
