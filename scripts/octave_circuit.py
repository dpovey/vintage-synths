# /// script
# dependencies = ["numpy"]
# ///
"""The Tycobrahe Octavia in ngspice, and the circuit in `crates/synth-dsp/src/fx/octave_circuit.rs` against it. notes/fuzz-ty75.md has the sources.
Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/octave_circuit.py            all the tables but `wiring`
  uv run scripts/octave_circuit.py NAME...    only these: rest, doubts (doubts_low: only those at a low BOOST), peaks, neck, fine, tested (small and loud);
                                              traced_rest, traced_beside, traced_octave and traced_tested for the older pedal
  uv run scripts/octave_circuit.py wiring     whether the circuit that the solver plays has the same parts at the same places as this one
"""
import sys
import numpy as np
import spice
from spice import db, run, together

POT, TONE, TONE_F = 250e3, 250e3, 22e-9
# Q1's gain the wrong way round, which is how the maker's drawing has it: fitted to the four voltages on it
BACK = 12
# and the gain of the older pedal's, fitted to the volts on its tracing
LOW = 8
# Saturation current, gain, gain the wrong way round; collector to base and base to emitter, farads
def mpsa18(gain=850, back=BACK): return dict(IS=7.6e-14, BF=gain, BR=back), 1.7e-12, 9e-12
def pnp(gain): return dict(IS=2e-14, BF=gain, BR=4), 4e-12, 10e-12
DIODE = dict(IS=2e-7, N=1.3)
# The transformer: turns of the whole centre-tapped winding for one of the other, henries and ohms of the other, ohms of the centre-tapped one
DRAWN = dict(turns=3, henries=1, ohms=(180, 1600))
XICON = dict(turns=1.725, henries=.3, ohms=(45, 65))

def share(x, whole): return whole * min(max(x, 1e-4), 1 - 1e-4)
def played(source, guitar, tone, bare):
    """A guitar at the node `j`. Its sound as a high-impedance input takes it down is what its jack would give with nothing in it, so the coil is only in the way; what the pots and the cable draw with both pots all the way up was in that sound too, and the currents make up for it."""
    return f"Vj j 0 DC 0 {source}" if bare else f"""Vi in 0 DC 0 {source}
Rcoil in l 6k
Lcoil l top 2.5
Cturns in top 130p
Bpot 0 top I=V(in)/{POT:.0f}
Cas in as 500p
Vas as 0 0
Fcable 0 top Vas 1
Rat in at {TONE:.0f}
Cat at au {TONE_F}
Vau au 0 0
Ftone 0 top Vau 1
Rt top t {share(tone, TONE)}
Ct t 0 {TONE_F}
Rg1 top j {share(1 - guitar, POT)}
Rg2 j 0 {share(guitar, POT)}
Ccable j 0 500p"""
def coils(turns, henries, ohms, leak, farads, solved, apart=0):
    """The transformer, from `p` to `x` and `y`. `apart`: by what share the turns of the two halves differ."""
    half = henries * (turns / 2) ** 2
    k = 1 - leak / 2
    # coils that share all of their field, as the solver has them: one coil, and sources behind ohms, which are symmetric and so can be resistors, some of them below zero
    if solved:
        n, g = turns / 2, 2 / ohms[1]
        return f"""Rw p m {ohms[0]}
L1 m 0 {henries}
Rn m 0 {1 / (2 * n * n * g)}
Rmx m x {1 / (n * g)}
Rx x 0 {1 / (g - n * g)}
Rmy m y {-1 / (n * g)}
Ry y 0 {1 / (g + n * g)}"""
    return f"""Rw p p1 {ohms[0]}
L1 p1 0 {henries}
L2 x1 0 {half * (1 + apart / 2) ** 2}
L3 0 y1 {half * (1 - apart / 2) ** 2}
K12 L1 L2 {k}
K13 L1 L3 {k}
K23 L2 L3 {k}
Rx x1 x {ohms[1] / 2}
Ry y1 y {ohms[1] / 2}
{f"Cx x y {farads}" if farads else ""}"""
def small_ones(i, m, c, b, e): return f"Ccb{i} {c} {b} {m[1]}\nCbe{i} {b} {e} {m[2]}"
def older(source="AC 1", boost=1, octave=1, guitar=1, tone=1, q1=None, q2=None, q3=None, diode=None, turns=3, henries=1, ohms=(180, 1600), leak=0, farads=0, load="400k", solved=0, bare=0, caps=1, supply=-9, backwards=0, apart=0, extra="", **parts):
    """The pedal that came to Tycobrahe for repair, typed from its tracing and not from circuits/fuzzty75/traced.txt. Values as in `net`; `backwards`: its first transistor the way
    round that Tycobrahe's own has it. The tracing has no types and no numbers at the transformer, so those are Tycobrahe's."""
    one, two, three = q1 or mpsa18(LOW, 4), q2 or pnp(350), q3 or pnp(350)
    p = dict(Cin=".1u", Cb="150p", Rb="680k", Ru="820k", Rs="180k", Cs="16u", Rc="220k", Ct="1000p", Rt="220", Re="1k", Cf="5u", Rf="4.7k", Cg="125u", Rl="47k", Rq="22k", Cq="200u", Rr="470", Rk="1.2k", Cp="25u") | parts
    q = ("e1 b1 c1" if backwards else "c1 b1 e1").split()
    models = "\n".join(f".model q{i} {kind}({' '.join(f'{k}={v}' for k, v in m[0].items())})" for i, kind, m in ((1, "npn", one), (2, "pnp", two), (3, "pnp", three)))
    return f"""* the older pedal
.options temp=26.826 tnom=26.826
{models}
.model da d({' '.join(f'{k}={v}' for k, v in (diode or DIODE).items())})
Vs vcc 0 {supply}
{played(source, guitar, tone, bare)}
Cin j b1 {p['Cin']}
Cb b1 0 {p['Cb']}
Rb b1 0 {p['Rb']}
Ru b1 h {p['Ru']}
Rs h vcc {p['Rs']}
Cs h 0 {p['Cs']}
Q1 {' '.join(q)} q1
Rc c1 0 {p['Rc']}
Ctr c1 tr {p['Ct']}
Rtr tr 0 {p['Rt']}
Re e1 f {p['Re']}
Cf f f5 {p['Cf']}
Rf f5 0 {p['Rf']}
Cg f w {p['Cg']}
Rw5 w 0 {5e3 * (1 - boost) + 1}
Rl f c3 {p['Rl']}
Q2 vcc c1 b3 q2
Rq b3 0 {p['Rq']}
Q3 c3 b3 e3 q3
Cq e3 0 {p['Cq']}
Rr e3 0 {p['Rr']}
Rk c3 vcc {p['Rk']}
Cp c3 p {p['Cp']}
{coils(turns, henries, ohms, leak, farads, solved, apart)}
D1 x o da
Rsw y y2 {1 if octave else '1g'}
D2 y2 o da
Rv o 0 {load}
{chr(10).join([small_ones(1, one, *q), small_ones(2, two, 'vcc', 'c1', 'b3'), small_ones(3, three, 'c3', 'b3', 'e3')]) if caps else ""}
{extra}
"""

def net(source="AC 1", boost=1, octave=1, guitar=1, tone=1, q1=None, q2=None, q3=None, diode=None, turns=3, henries=1, ohms=(180, 1600), leak=0, farads=0, load="500k", solved=0, bare=0, caps=1, early="", extra="", supply=-9, forward=0, **parts):
    """`boost`: 0 to 1, what its pot lacks of its kilohm. `guitar`: what its volume pot lets through; `tone`: the share of the tone pot that is in. `octave`: whether the second
    diode is connected. `leak`: the share of the coils' henries that they don't have in common. `bare`: a source with no ohms in place of the guitar. `forward`: Q1 the way round that the redraws have it, its emitter at R6 and not at R4."""
    one, two, three = q1 or mpsa18(), q2 or pnp(350), q3 or pnp(350)
    p = dict(C1="0.1u", C2="150p", R1="680k", R2="820k", R3="180k", C3="33u", R4="220k", R5="220", C4="1n", R6="1k", C5="100u", R7="47k", R8="22k", R9="470", C6="220u", R10="1.2k", C7="33u") | parts
    models = "\n".join(f".model q{i} {kind}({' '.join(f'{k}={v}' for k, v in m[0].items())} {early})" for i, kind, m in ((1, "npn", one), (2, "pnp", two), (3, "pnp", three)))
    small = lambda *x: small_ones(*x) if caps else ""
    return f"""* octavia
.options temp=26.826 tnom=26.826
{models}
.model da d({' '.join(f'{k}={v}' for k, v in (diode or DIODE).items())})
Vs vcc 0 {supply}
{played(source, guitar, tone, bare)}
C1 j b1 {p['C1']}
C2 b1 0 {p['C2']}
R1 b1 0 {p['R1']}
R2 b1 h {p['R2']}
R3 h vcc {p['R3']}
C3 h 0 {p['C3']}
Q1 {'d1 b1 f1' if forward else 'f1 b1 d1'} q1
R4 d1 0 {p['R4']}
R5 d1 s {p['R5']}
C4 s 0 {p['C4']}
R6 f1 f {p['R6']}
C5 f w {p['C5']}
Rb w 0 {1e3 * (1 - boost) + 1}
R7 f c3 {p['R7']}
Q2 vcc d1 b3 q2
R8 b3 0 {p['R8']}
Q3 c3 b3 e3 q3
R9 e3 0 {p['R9']}
C6 e3 0 {p['C6']}
R10 c3 vcc {p['R10']}
C7 c3 p {p['C7']}
{coils(turns, henries, ohms, leak, farads, solved)}
D1 x o da
Rs y y2 {1 if octave else '1g'}
D2 y2 o da
Rv o 0 {load}
{small(1, one, *(('d1', 'b1', 'f1') if forward else ('f1', 'b1', 'd1')))}
{small(2, two, 'vcc', 'd1', 'b3')}
{small(3, three, 'c3', 'b3', 'e3')}
{extra}
"""
HERTZ = (30, 100, 300, 1000, 2000, 3000, 4000, 5000, 8000)
def gains(hertz=HERTZ, at="p", make=net, **k):
    """What a small sound comes to before the transformer. After it there is nothing small: the diodes fold whatever comes."""
    got = run(make(**k), "ac dec 300 10 20k", f"vdb({at})")
    return np.interp(np.log(hertz), np.log(got[:, 0]), got[:, 1])
def tone(volts, hz, waves=8, wait=.4, steps=200, count=7, at="o", make=net, **changed):
    """The steady volts, and those of the first harmonics, that a sine of so many volts peak comes out with."""
    step = 1 / hz / steps
    end = wait + waves / hz
    d = run(make(source=f"SIN(0 {volts} {hz})", **changed), f"tran {step} {end} {wait} {step}", f"v({at})")
    assert d[-1, 0] > end * .9999, "ngspice stopped on the way"
    at = d[0, 0] + np.arange(12000) / 12000 * waves / hz
    y = np.abs(np.fft.rfft(np.interp(at, d[:, 0], d[:, 1])))[[waves * k for k in range(count + 1)]] / 6000
    y[0] /= 2
    return y
def bias(**k): return run(net(**k), "op", "v(b1) v(f1) v(d1) v(b3) v(e3) v(c3)")[0][1:]
TRIES = {"as built": {}, "2N6519, gain 100": dict(q2=pnp(100), q3=pnp(100)), "MPS6519 250": dict(q2=pnp(250), q3=pnp(250)), "MPS6519 500": dict(q2=pnp(500), q3=pnp(500)), "MPSA18 500": dict(q1=mpsa18(500)), "MPSA18 1150": dict(q1=mpsa18(1150)), "9.4 V": dict(supply=-9.4), "Q1 forward": dict(forward=1), "Q1 forward, 9.4 V": dict(forward=1, supply=-9.4)} | {f"Q1's gain backwards {b}": dict(q1=mpsa18(back=b)) for b in (4, 5.8, 8, 10, 14, 20)}
def rest():
    print("volts at rest: base of Q1, its collector at R6 and emitter at R4, base, emitter and collector of Q3")
    print("  on the maker's drawing: -4.1 . -2.8 -2.2 -1.6 .")
    for (name, k), v in zip(TRIES.items(), together(lambda n: bias(**TRIES[n]), [(n,) for n in TRIES])): print(f"  {name}:", " ".join(f"{x:.3f}" for x in v))
LOUD = [(110, .1), (330, .01), (330, .1), (330, .5), (1000, .1), (1000, .01)]
def harmonics(tries):
    """Small sounds before the transformer, and tones after it: volts of the strongest harmonic, and dB of the first five against it."""
    jobs = [(n, None) for n in tries] + [(n, t) for n in tries for t in LOUD]
    got = together(lambda n, t: gains(**tries[n]) if t is None else tone(t[1], t[0], **tries[n]), jobs)
    for i, n in enumerate(tries):
        print(f"  {n}: small", " ".join(f"{x:.1f}" for x in got[i]))
        for j, (hz, v) in enumerate(LOUD):
            y = got[len(tries) + i * len(LOUD) + j][1:]
            print(f"     {hz} Hz {v} V: {y.max():.3f} V;", " ".join(f"{db(x / y.max()):.1f}" for x in y[:6]))
DOUBTS = {"as built": {}, "boost 0": dict(boost=0), "a copy's transformer": XICON, "1:1.725 only": dict(turns=1.725), "0.3 H": dict(henries=.3), "0.5 H": dict(henries=.5), "4 H": dict(henries=4), "leaks 1 %": dict(leak=.01), "300 pF across": dict(farads=300e-12, leak=.01), "no ohms": dict(ohms=(1, 1)),
    "gain 100": dict(q2=pnp(100), q3=pnp(100)), "diode 2 uA": dict(diode=dict(IS=2e-6, N=1.3)), "diode 20 nA": dict(diode=dict(IS=2e-8, N=1.3)), "silicon diodes": dict(diode=dict(IS=2.5e-9, N=1.75)), "Early": dict(early="VAF=100"), "no capacitors": dict(caps=0), "load 250k": dict(load="250k"), "bare": dict(bare=1),
    "boost 20 %, 1 H": dict(boost=.488), "boost 20 %, 0.3 H": dict(boost=.488, henries=.3), "boost 20 %, 4 H": dict(boost=.488, henries=4), "boost 20 %, a copy's transformer": dict(boost=.488, **XICON), "boost 20 %, gain 100": dict(boost=.488, q2=pnp(100), q3=pnp(100)), "boost 20 %, bare": dict(boost=.488, bare=1),
    "forward": dict(forward=1), "boost 20 %, forward": dict(boost=.488, forward=1), "gain backwards 5.8": dict(q1=mpsa18(back=5.8)), "boost 20 %, gain backwards 5.8": dict(boost=.488, q1=mpsa18(back=5.8)), "boost 20 %, gain backwards 20": dict(boost=.488, q1=mpsa18(back=20))}
DOUBTS |= {f"boost 20 %, {h} H": dict(boost=.488, henries=h) for h in (.1, 3, 10)}
def doubts(only=""): harmonics({k: v for k, v in DOUBTS.items() if only in k})
def doubts_low(): doubts("boost 20 %")

def peaks():
    """What the ideal coil lets out, and how far Q1's junctions are pushed backwards: its sheet promises 6.5 V for the emitter's."""
    jobs = [(hz, v, b, h) for b in (.488, 1) for h in (.1, .3, 1, 3) for hz, v in ((110, .1), (110, .5), (330, 1))]
    jobs += [(hz, v, b, 1) for b in (.488, 1) for hz, v in ((110, 1), (110, 2), (110, 3))]
    def most(hz, v, b, h):
        end = .5
        d = run(net(source=f"SIN(0 {v} {hz})", boost=b, henries=h), f"tran 10u {end} 0 10u", "v(o) v(c3) v(d1,b1) v(f1,b1)")
        assert d[-1, 0] > end * .9999, "ngspice stopped on the way"
        return d[:, 1].max(), d[:, 2].min(), d[:, 2].max(), d[:, 3].max(), d[:, 4].max()
    for (hz, v, b, h), y in zip(jobs, together(most, jobs)): print(f"  {hz} Hz {v} V, boost {b}, {h} H: out {y[0]:.1f} V, Q3's collector {y[1]:.1f} to {y[2]:.1f}; backwards, Q1's emitter to its base {y[3]:.1f} V, its collector {y[4]:.1f}", flush=True)

NECK = [(hz, tone, v) for tone in (1, .008, 1e-4) for v in (.3, .03) for hz in (82.4, 196, 330, 660, 1047)]
def neck():
    """The octave up the neck, with the tone pot at 10, at 2 and at 0, for a loud note and a soft one: dB of the second harmonic over the first and over the rest."""
    got = together(lambda hz, tone_pot, v: tone(v, hz, tone=tone_pot, boost=.875, count=20), NECK)
    for (hz, t, v), y in zip(NECK, got):
        h = y[1:]
        print(f"  {hz} Hz, {v} V, tone {t}: the octave is {db(h[1] / h[0]):.1f} dB over the note and {db(h[1] / np.sqrt((h[2:] ** 2).sum())):.1f} over all above it; {h[1]:.3f} V", flush=True)
def fine():
    """Whether the steps and the wait of `tone` are enough, and whether coupled coils come to the same as what the solver has in their place."""
    jobs = [(hz, v, k) for hz, v in ((330, .1), (1000, .03)) for k in ({}, dict(steps=600), dict(wait=.8), dict(solved=1))]
    for (hz, v, k), y in zip(jobs, together(lambda hz, v, k: tone(v, hz, **k), jobs)): print(f"  {hz} Hz {v} V {k}: {y[2]:.4f}", " ".join(f"{db(x / y[2]):.2f}" for x in y[1:6]))

# boost (the share of its ohms that is out of the way), the guitar's volume and tone
KNOBS = [(1, 1, 1), (0, 1, 1), (.875, 1, 1), (.875, .125, 1), (.875, 1, .125), (.875, 1, 1e-4), (.5, .125, 1e-4)]
ROWS = [(b, 1, 1, 1, hz, v) for b, hz, v in ((1, 330, .01), (1, 330, .1), (1, 330, 1), (0, 330, .1), (0, 330, 1), (.875, 110, .1), (.875, 1000, .03), (1, 1000, .3), (1, 5000, .03), (0, 5000, .3))] + [(.875, .125, 1, 1, 330, .3), (.875, 1, 1e-4, 1, 660, .1), (.875, 1, 1, 0, 330, .1), (1, 1, 1, 0, 1000, .1)]
def small(make=net):
    """The rows for small sounds that `octave_tests.rs` holds the solver to, which are taken before the transformer."""
    for k, g in zip(KNOBS, together(lambda b, g, t: gains(boost=b, guitar=g, tone=t, make=make), KNOBS)): print(f"    ({', '.join(f'{float(x)}' for x in k)}, {[round(float(x), 2) for x in g]}),", flush=True)
def loud(make=net):
    """The rows for tones, after it: the strongest harmonic in volts, and dB of the first six against it."""
    got = together(lambda b, g, t, o, hz, v: tone(v, hz, boost=b, guitar=g, tone=t, octave=o, steps=400, make=make), ROWS)
    for k, y in zip(ROWS, got): print(f"    ({', '.join(f'{float(x)}' for x in k)}, {y[1:].max():.4f}, [{', '.join(f'{db(x / y[1:].max()):.1f}' for x in y[1:7])}]),", flush=True)
def tested(): small(); loud()
def traced_tested(): small(older); loud(older)
NODES = "v(h) v(b1) v(e1) v(f) v(c1) v(b3) v(e3) v(c3)"
FIRSTS = {"gain 8, as built": {}, "gain 850": dict(q1=mpsa18(850, 4)), "gain 12": dict(q1=mpsa18(12, 4)), "gain 6": dict(q1=mpsa18(6, 4)), "the other way round, gain backwards 8": dict(q1=mpsa18(850, 8), backwards=1), "gain 850, 300 k from base to emitter": dict(q1=mpsa18(850, 4), extra="Rleak b1 e1 300k"), "gain 850, the 680 k aged to 910 k": dict(q1=mpsa18(850, 4), Rb="910k"),
    "gain 6, with a meter of 10 M at the base": dict(q1=mpsa18(6, 4), extra="Rmeter b1 0 10meg"), "gain 8, with that meter": dict(extra="Rmeter b1 0 10meg"), "Q2 and Q3 100": dict(q2=pnp(100), q3=pnp(100)), "190 k": dict(Rs="190k")}
def traced_rest():
    print("volts at rest, behind R3, base, emitter, feedback, Q1's collector, Q3's base, emitter and collector\n  on the tracing: -8 -4.3 -4.? -4.8 -2.6 or -3.6, ? or -3.0, -1.3 or -2.3, -5.3")
    for n, k in FIRSTS.items(): print(f"  {n}:", " ".join(f"{x:.2f}" for x in run(older(**k), "op", NODES)[0][1:]))
BOOSTS = {"0": 0, "20 %": .488, "50 %": .875, "full": 1}
def traced_beside():
    """The older pedal beside Tycobrahe's own, and what its doubts come to: small sounds before the transformer, and tones, all harmonics in volts and the octave against the note."""
    tries = {"Tycobrahe's own": dict(make=net)} | {n: dict(make=older, **k) for n, k in FIRSTS.items()}
    for h in (.1, .3, 3): tries |= {f"{h} H": dict(make=older, henries=h)}
    tones = [(110, .1), (330, .03), (330, .1), (330, .3), (1000, .1)]
    jobs = [(n, b, t) for n in tries for b in BOOSTS for t in [None, *tones]]
    got = dict(zip(jobs, together(lambda n, b, t: gains(boost=BOOSTS[b], **tries[n]) if t is None else tone(t[1], t[0], boost=BOOSTS[b], **tries[n]), jobs)))
    print("dB at", HERTZ, "Hz; then", tones)
    for n in tries:
        for b in BOOSTS: print(f"  {n}, boost {b}:", " ".join(f"{x:.1f}" for x in got[n, b, None]), "|", "  ".join(f"{np.sqrt((y[1:] ** 2).sum() / 2):.2f} V {db(y[2] / y[1]):+.1f} dB" for y in (got[n, b, t] for t in tones)), flush=True)
def traced_octave():
    """How far the octave stands over the note: as the sound gets louder, as the transformer's halves differ, and up the neck with BOOST and TONE at 0, the manual's first setting."""
    jobs = [("BOOST 20 %, 330 Hz", v, dict(hz=330, boost=.488, make=m)) for m in (net, older) for v in (.1, .15, .2, .3, .5, 1)]
    jobs += [(f"halves {a:.0%} apart", .1, dict(hz=330, boost=.488, make=older, apart=a)) for a in (.01, .03, .1)]
    jobs += [(f"BOOST 0, TONE 0, {hz} Hz", v, dict(hz=hz, boost=0, tone=1e-4, make=older)) for v in (.1, .2, .3, .5, 1) for hz in (82.4, 110, 196, 330, 660, 1046)]
    def over(name, volts, k):
        k = dict(k); hz, make, pot = k.pop("hz"), k.pop("make"), k.pop("tone", 1)
        y = tone(volts, hz, make=lambda **j: make(tone=pot, **j), **k)
        return db(y[2] / y[1])
    for (name, v, k), x in zip(jobs, together(over, jobs)): print(f"  {'older' if k['make'] is older else 'Tycobrahe'}, {name}, {v} V: {x:+.1f} dB", flush=True)
# the solver's netlist has no way to follow the sound with a current, so what makes up for the pots and the cable is left out of both
def without_currents(text): return text.replace(f"I=V(in)/{POT:.0f}", "I=0").replace("Cas in as 500p\nVas as 0 0\nFcable 0 top Vas 1\n", "").replace(f"Rat in at {TONE:.0f}\nCat at au {TONE_F}\nVau au 0 0\nFtone 0 top Vau 1\n", "")
def wiring():
    for test, make in ("netlist", net), ("netlist_of_the_older", older):
        # the parts only: a small sound all but cancels at the output. `small` has the gains, before the transformer
        spice.compare(without_currents(make(boost=WIPER[make], guitar=.5, tone=.5, solved=1)), spice.ours("synth-dsp", f"fx::octave::tests::{test}"), inputs=("in",))
# where the solver's netlist has BOOST, half of its ohms in all, with the one that is left when it is all the way up
WIPER = {net: .501, older: .5002}

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "doubts", "neck", "fine", "tested", "traced_rest", "traced_beside", "traced_octave", "traced_tested"]: globals()[name]()
