# /// script
# dependencies = ["numpy"]
# ///
"""The Electro-Harmonix Small Stone's circuit, issue J, in ngspice, and the one in `crates/synth-dsp/src/fx/stone_circuit.rs` against it. notes/phase-eh74.md has the sources.
`swept` has the whole pedal on one supply, `swept_alone` what sweeps it.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/stone_circuit.py NAME...   sheet, turns, rest, curves, swept; `tested` for the rows in stone_tests.rs; `leaks` for what of the sweep comes out; `wiring` for whether the solver's circuit has the same parts
"""
import re, sys
import numpy as np
import spice
from spice import db, together

def run(net, control, columns):
    """`spice.run`, and sure that it got to the end: ngspice can stop partway and call it a success."""
    d = spice.run(net, control, columns)
    if control.startswith("tran") and d[-1, 0] < .9999 * float(control.split()[2]): sys.exit(f"ngspice stopped at {d[-1, 0]} s of {control}")
    return d

LIMIT = ".options temp=26.826 tnom=26.826 cputime=900\n"
# A CA3094 from its transistors, by its data sheet's drawing: a CA3080 with two transistors after it. Its tail takes 1.14 times what goes into the bias pin, which gives the
# sheet's 2200 uS at 100 uA. `first`: where the collector of the first of the two goes, by 2 k to the supply as the sheet has it, or to the second's, as a repairer found in the pedal's own chip.
def chip(first="sheet", vaf=100):
    return f"""
.model n3094 npn(IS=2e-16 BF=250 VAF={vaf} CJE=.5p CJC=.6p TF=.35n)
.model p3094 pnp(IS=2e-16 BF=60 VAF=60 CJE=.5p CJC=1p TF=4n)
.model n12 npn(IS=2e-16 BF=140 VAF={vaf} CJE=.5p CJC=.6p TF=.35n)
.model n13 npn(IS=4e-15 BF=200 VAF={vaf} CJE=10p CJC=5p TF=.5n RC=2)
.model dn d(IS=2e-16 N=1)
.subckt ca3094 ext minus plus vn bias em vp col
D1 bias vn dn
Q3 tail bias vn n3094 1.14
Q1 a minus tail n3094
Q2 b plus tail n3094
Q4 a a4 vp p3094
Q5 a4 a4 vp p3094
Q6 m a a4 p3094
Q7 b b7 vp p3094
Q8 b7 b7 vp p3094
Q9 ext b b7 p3094
Q10 ext m c n3094
Q11 c c vn n3094
Q12x m c vn n3094
Q12 {"c12" if first == "sheet" else "col"} ext b13 n12
R1 vp c12 2k
R2 b13 em 47k
Q13 col b13 em n13
.ends
"""
def sweeper(color=1, rate=0., first="own", supply=9, more="", gain=200, reltol=1e-6):
    """What sweeps the stages: one chip that charges 33 uF, with its output's own current telling two transistors when to turn round. `rate`: ohms of the pot.
    With ngspice's usual method and `reltol` its own errors turn the two over, long before the circuit does."""
    return f"""* the sweep
{LIMIT.strip()} reltol={reltol} vntol=1e-9 abstol=1e-15
{chip(first)}
.model qp pnp(IS=6e-15 BF={gain} BR=4 VAF=45 CJE=8p CJC=5p TF=.5n)
Vs vs 0 {supply}
Rs vs vp 47
R15 vp e 4.7k
R17 e f 15k
R18 f p 1k
R20 p t 1.8k
C10 t 0 100n
Q3 f n e qp
Q4 n p e qp
R19 n 0 27k
{"Rc f t 1m" if color else "R16 e f 22k"}
X5 cap n p 0 b5 em vp p ca3094
C12 cap 0 33u IC=2
R22 vp r 27k
R23 r 0 7.5k
Rr r b5 {max(rate, 1)}
Vi em em2 0
R24 em2 bus 100
.model d4 d(IS=2e-16 N=1)
D1 bus 0 d4
D2 bus 0 d4
D3 bus 0 d4
D4 bus 0 d4
{more}"""
def whole(color, rate, first="own", **k):
    """The sweep with the sound path on the same supply, which that lowers, and the four chips' own pins in place of four diodes."""
    path = sound("DC 0", 4, color)[len("* the sound path\n") + len(LIMIT):].replace(chip(), "").replace("Vs vs 0 9\nRs vs vp 47\n", "")
    path = re.sub(r"^I(\d) 0 (p\d) 1.0$", r"Vj\1 bus \2 0", path, flags=re.M)
    assert path.count("Vj") == 4 and "Vs" not in path
    sheet = "" if first == "sheet" else chip()   # the stages' chips are as the sheet has them
    # by the trapezoidal rule, and without a little capacitance at each node, it can't get past where the two turn over
    sweep = sweeper(color, rate, first, **k).replace("vntol=1e-9 abstol=1e-15", "vntol=1e-7 abstol=1e-13 cshunt=1e-13 method=gear")
    return re.sub(r"^D\d bus 0 d4\n", "", sweep, flags=re.M) + f"Xs vp bus stages\n.subckt stages vp bus\n{sheet}{path}.ends\n.ic v(cap)=2\n"
def turning(color, rate, first="own", steps=2000, all=False, **k):
    """Time, the four stages' amperes together, and the volts of the capacitor, P, E and N."""
    slow = (rate + 5870) / 1.3 * 33e-6 * .25 * 2
    if all: return run(whole(color, rate, first, **k), f"tran {slow / steps} {4.5 * slow} 0 {slow / steps}", "i(vi) v(cap) v(p) v(e) v(n)")
    return run(sweeper(color, rate, first, **k), f"tran {slow / steps} {3.5 * slow} 0 {slow / steps} uic", "i(vi) v(cap) v(p) v(e) v(n)")
def turns():
    """The sweep's ends. The current jumps for some microseconds as it turns round, so the ends are a hundredth of a turn away from that. The pedal's own chip with the sound path, and the sheet's without."""
    for first in ("own", "sheet"):
        for color in (0, 1):
            for rate in (1, 20e3, 1e6):
                hz, up, _, d, (a, peak, b) = one(color, rate, first=first, **({"all": True, "steps": 1000} if first == "own" else {}))
                at = lambda t, k: float(np.interp(t, d[:, 0], d[:, k]))
                near = .002 * (b - a)
                print(f"{first:<6}color {color} pot {rate/1e3:5.0f}k: {hz:.4f} Hz, up {up:.3f}; {1e6*at(a + near, 1):.1f} to {1e6*at(peak - near, 1):.1f} uA, {at(a, 2):.4f} to {at(peak, 2):.4f} V; before the top P {at(peak - near, 3):.2f} E {at(peak - near, 4):.2f} N {at(peak - near, 5):.2f}")
def simple(i, amps):
    """The chip as the solver has it: a pair, what its bases take, stops for its output, and one transistor for the two of the follower."""
    return f"""
B{i}1 0 x{i} I={1.1374 * amps}*tanh(v(bias,m{i})/.0517)
B{i}2 bias 0 I={.5 * 1.1374 / 284.35 * amps}*tanh(v(bias,m{i})/.0517)
B{i}3 0 m{i} I={.5 * 1.1374 / 284.35 * amps}*tanh(v(bias,m{i})/.0517)
B{i}4 x{i} 0 I=1e-3*max(v(x{i})-6.7,0)
B{i}5 0 x{i} I=1e-3*max(-.45-v(x{i}),0)
Q{i}9 vp x{i} s{i} q94"""
def sound(source="AC 1", amps=300e-6, color=0, alike="", C8="6.8n", supply=9, load="Rl o 0 1Meg", gain=400):
    """The sound path, with `amps` for the four chips together. `alike`: with the chips as the solver has them, and its steady supply."""
    stages = "".join(f"""
Cs{i} {a} x{i} 6.8n
Rs{i}a {a} m{i} {"30k" if i == 1 else "27k"}
Rs{i}b m{i} bias 1k
Rs{i}c m{i} s{i} 27k
Rs{i}d s{i} 0 10k{simple(i, amps / 4) if alike else f"""
X{i} x{i} m{i} bias 0 p{i} s{i} vp vp ca3094
I{i} 0 p{i} {amps / 4}"""}""" for i, a in ((1, "s0"), (2, "s1"), (3, "s2"), (4, "s3")))
    return f"""* the sound path
{LIMIT}.model qn npn(IS=1e-14 BF={gain} BR=4 {"" if alike else "VAF=100"})
.model qp pnp(IS=6e-15 BF=200 BR=4 {"" if alike else "VAF=45"})
{".model q94 npn(IS=4e-15 BF=4000)" if alike else chip()}
{"Vp vp 0 8.85" if alike else f"""Vs vs 0 {supply}
Rs vs vp 47"""}
R48 vp bias 15k
R49 bias 0 10k
C13 bias 0 33u
Vi in 0 DC 0 {source}
R1 in a 100k
C1 a b 6.8n
R2 b bias 470k
R3 vp c 10k
Q1 c b e qn
Q2 d c vp qp
R5 d e 4.7k
R4 e 0 4.7k
C2 d s0 10u
{stages}
R27 a f 270k
{"Rc a f 50m" if color else "Rc f 0 50m"}
C8 f g {C8}
R28 g h 27k
R29 h 0 4.7k
R30 h s4 3.3k
R25 s4 mix 27k
R24 d mix 30k
C7 mix o 100n
R26 o 0 470k
{load}
"""
def rest():
    for name, alike in (("transistors", ""), ("simple", 1)):
        for amps in (40e-6, 300e-6, 862e-6):
            d = run(sound(amps=amps, alike=alike), "op", "v(vp) v(bias) v(d) v(x1) v(s1) v(s2) v(s3) v(s4)")[0]
            print(f"{name:<12}{amps*1e6:4.0f} uA: supply, bias, input stage, pin 1, the four outputs", " ".join(f"{x:.3f}" for x in d[1:]))
def curve(**k):
    d = run(sound(**k), "ac dec 200 20 20k", "vdb(o)"); return d[:, 0], d[:, 1]
def curves():
    for color, amps in ((0, 63.5e-6), (0, 200e-6), (0, 570e-6), (1, 40.5e-6), (1, 200e-6), (1, 862e-6)):
        got = []
        for alike in ("", 1):
            f, y = curve(color=color, amps=amps, alike=alike); got.append(y)
            low = [k for k in range(1, len(y) - 1) if y[k] < y[k-1] and y[k] <= y[k+1]]; high = [k for k in range(1, len(y) - 1) if y[k] > y[k-1] and y[k] >= y[k+1]]
            print(f"color {color} {amps*1e6:5.1f} uA {'simple' if alike else 'chip':<7} notches " + ", ".join(f"{f[k]:.0f} Hz {y[k]:.1f} dB" for k in low) + "; peaks " + ", ".join(f"{f[k]:.0f} Hz {y[k]:.1f}" for k in high))
        both = np.minimum(*got) > -25
        print(f"    apart at most {abs(got[0]-got[1])[both].max():.2f} dB, above -25 dB")
def tone(volts, hz=1000, wait=.3, turns=6, steps=250, **changed):
    """Volts of the first five harmonics that a sine of so many volts peak comes out with."""
    step = 1 / hz / steps
    d = run(sound(f"SIN(0 {volts} {hz})", **changed), f"tran {step} {wait + turns / hz} {wait} {step}", "v(o)")
    at = d[0, 0] + np.arange(12000) / 12000 * turns / hz
    return np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[turns * k for k in range(1, 6)]] / 6000
PLACES = ((0, 63.5e-6), (0, 300e-6), (1, 63.5e-6), (1, 600e-6))
TONES = ((200, .3), (1000, .1), (1000, 1), (3000, 1))
def tested():
    """What crates/synth-dsp/src/fx/stone_tests.rs holds the solver against: with the chips from their transistors, and as ours has them."""
    for alike in ("", 1):
        print("// color, amperes, and dB at 30, 100, 300, 1000, 3000 and 8000 Hz", "with our chip" if alike else "with the chip's transistors")
        for (c, a), (f, y) in zip(PLACES, together(lambda c, a: curve(color=c, amps=a, alike=alike), PLACES)): print(f"    ({c}.0, {a:.2e}, {[round(float(np.interp(np.log(x), np.log(f), y)), 2) for x in (30, 100, 300, 1000, 3000, 8000)]}),")
        jobs = [(c, a, hz, x) for c, a in PLACES for hz, x in TONES]
        print("// the same, hertz and volts in; volts of the first harmonic, and the second to the fifth below it")
        for (c, a, hz, x), y in zip(jobs, together(lambda c, a, hz, x: tone(x, hz, color=c, amps=a, alike=alike), jobs)): print(f"    ({c}.0, {a:.2e}, {hz}.0, {float(x)}, [{y[0]:.4f}, {', '.join(f'{z:.1f}' for z in db(y[1:] / y[0]))}]),", flush=True)
def swept(all=True):
    """The sweep for the tests: microamperes at eight moments of a turn, from the lowest."""
    print("// the pot's ohms, color, turns a second, the part of a turn that it rises, and microamperes at eight moments of it from the lowest")
    jobs = [(c, r) for c in (0, 1) for r in (1, 2e4, 1e6)]
    for (c, r), x in zip(jobs, together(lambda c, r: one(c, r, all=all, **({"steps": 1000} if all else {})), jobs)): print(f"    ({float(r)}, {c}.0, {x[0]:.4f}, {x[1]:.3f}, {[round(float(y), 1) for y in x[2]]}),")
def swept_alone(): swept(False)
def one(color, rate, **k):
    d = turning(color, rate, **k)
    t, i, v = d[:, 0], d[:, 1] * 1e6, d[:, 2]
    # the capacitor's volts have no spikes, and tell where it turns round: where they come back by a tenth of the way
    far, ends, best, up = .1 * np.ptp(v[t > .3 * t[-1]]), [], 0, True
    for k in range(len(t)):
        if (v[k] > v[best]) == up: best = k
        elif abs(v[k] - v[best]) > far: ends.append((t[best], up)); best, up = k, not up
    a, peak, b = [x for x, _ in ends[-3:]] if not ends[-1][1] else [x for x, _ in ends[-4:-1]]
    grid = a + (b - a) * (np.arange(8) + .5) / 8
    return 1 / (b - a), (peak - a) / (b - a), list(np.interp(grid, t, i)), d, (a, peak, b)
def leaks():
    """How much of the sweep itself comes out in silence, peak volts, and how much of that is above 100 Hz: the sweep's current, as a triangle between the logarithms of its ends, into all four chips."""
    def one(alike, color, hz, least, most):
        low, span = round(np.log(least), 4), round(np.log(most / least), 4)
        wave = f"exp({low}+{span}*abs(2*({hz}*time-floor({hz}*time))-1))"
        net = re.sub(r"^I(\d) 0 (p\d) 1.0$", lambda m: f"Bi{m[1]} 0 {m[2]} I=.25*{wave}", sound(amps=4, color=color, alike=alike), flags=re.M)
        net = re.sub(r"(B\d[123] .* I=)([\d.e-]+)\*", lambda m: f"{m[1]}{float(m[2])/4}*{wave}*", net)
        d = run(net.replace("cputime", "reltol=1e-5 vntol=1e-8 method=gear cputime"), f"tran {.0005/hz} {3/hz+.3} {1/hz+.3} {.0005/hz}", "v(o)")
        t = np.linspace(d[0, 0], d[-1, 0], 2 ** 16); y = np.interp(t, d[:, 0], d[:, 1]); y = y - y.mean()
        z = np.fft.rfft(y); z[np.fft.rfftfreq(len(y), t[1] - t[0]) < 100] = 0
        return np.abs(y).max(), np.abs(np.fft.irfft(z))[3000:-3000].max()
    jobs = [(alike, *place) for alike in ("", 1) for place in ((0, .7, 64.6e-6, 576e-6), (1, .7, 41.3e-6, 858.5e-6), (0, 19., 57.4e-6, 590.9e-6), (1, 13.3, 36e-6, 858.6e-6))]
    for (alike, color, hz, *_), (whole, high) in zip(jobs, together(one, jobs)):
        print(f"{'our chip' if alike else 'the chip'}, color {color}, {hz} Hz: {whole:.1e} V, above 100 Hz {high:.1e}")
def wiring():
    for color in (0, 1):
        mine = spice.ours("synth-dsp", f"fx::stone::tests::netlist_with_color_{'on' if color else 'off'}")
        spice.compare(sound(amps=200e-6, color=color, alike=1), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in", "vp"))

# for `scripts/fxmatch.py`, with the sweep held at `ua` microamperes for the four chips
UNIT = spice.Unit(net=lambda source="AC 1", ua=200, color=0, **k: sound(source, amps=ua * 1e-6, color=color, **k), out="v(o)", settings={f"{n}{'color' if c else ''}": {"ua": ua, "color": c} for c, n, ua in ((0, "low", 63.5), (0, "high", 563), (1, "low", 40.5), (1, "high", 862))},
    plays=("synth-dsp", "fx::stone::tests::plays"), alike={"alike": 1}, volts=(.03, .1, .3, 1, 2))
if __name__ == "__main__":
    for name in sys.argv[1:]: globals()[name]()
