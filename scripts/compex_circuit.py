#!/usr/bin/env python3
# /// script
# dependencies = ["numpy"]
# ///
"""The compressor, limiter and expander after the Audio Design F760X, in ngspice: typed from the maker's drawings of its boards A, B and C and of its wiring (ADR-760-GR-010,
25 November 1974). notes/comp-ad72.md says where they are and what was decided. Usage: compex_circuit.py [rest] [gain] [curve] ..., all without a name."""
import sys
import numpy as np
import spice

MODELS = """
.options temp=26.826 tnom=26.826
.model bc182 npn(IS=1.8e-14 BF=300 BR=5)
.model bc184 npn(IS=1.8e-14 BF=500 BR=5)
.model bc212 pnp(IS=1.8e-14 BF=250 BR=5)
.model si d(IS=2.5e-9 N=1.75)
"""
RATIOS = {1: None, 2: 1, 3: 56e3, 5: 120e3, 10: 1e6, 20: 2.2e6}
THRESHOLDS = {0: 1, -2: 680, -4: 1.5e3, -6: 2.2e3, -8: 3.9e3, -10: 5.6e3, -12: 8.2e3, -14: 12e3, -16: 22e3, -18: 39e3, -20: 100e3}
RELEASES = {.025: 15e3, .05: 33e3, .1: 68e3, .2: 120e3, .4: 220e3, .8: 560e3, 1.6: 1e6, 3.2: 2.2e6}
ATTACKS = dict(F=220, M=1e3, S=10e3)
E_ATTACKS = dict(F=470, M=4.7e3, S=47e3)
# what the drawings leave to a screwdriver, each as a share of its track, and the two transistors that differ from unit to unit
TRIM = dict(control=.5, curve=.6, inverter=.5, bias=.75, null=.73, peak=.26, balance=.64, limiter_balance=.83, gate=0, span=.85, law=0, select=1.6e3)
# amperes for a volt squared, and the volts that shut them. The cell opens softly, as a junction does at 27 degrees; that and .1 V from where its gate rests make the meter's printed scale
FETS = dict(cell=(1.25e-3, 2.02), follower=(1.5e-3, 2.0))

def pot(name, top, wiper, bottom, ohms, at):
    """`at`: the wiper's share of the way from the bottom."""
    return f"{name}a {top} {wiper} {ohms * (1 - at) + 1}\n{name}b {wiper} {bottom} {ohms * at + 1}\n"
def both(slow, fast): return slow * fast / (slow + fast) if fast != slow else slow

SOFT = 2 * .02585
def soft(volts, shut): return f"{SOFT} * ln(1 + exp(({volts} + {shut}) / {SOFT}))"
def cell(trim=TRIM, fet=FETS["cell"]):
    """Board B, left: the transistor that turns down, and the amplifier behind it. From b16 to b11, turned down by what is at b13."""
    return f"""* the gain cell
Rb1 v24 vb 100
Cb1 vb 0 220u
Rb2 vb vb2 33k
Cb2 vb2 0 15u
Rb3 b16 x1 47k
Cb3 x1 x 0.47u
Cb4 x 0 100p
Rb4 x 0 560k
Bb1 x 0 i = {fet[0]} * (({soft('v(x) - v(b13)', fet[1])}) ^ 2 - ({soft('-v(b13)', fet[1])}) ^ 2)
Cb5 b13 0 100p
Cb6 x bb1 15u
Qb1 cb1 bb1 eb1 bc184
Rb5 vb2 cb1 180k
Rb6 eb1 b11e 33k
Rb7 eb1 eb1r 560
Rb8 eb1r 0 4.7k
Cb7 eb1r 0 100u
Rb9 bb1 eb2r 220k
Qb2 cb2 cb1 eb2 bc184
Rb10 vb cb2 47k
Rb11 eb2 eb2r 1.5k
Rb12 eb2r 0 18k
Cb8 eb2r 0 100u
Qb3 vb cb2 b11e bc182
Rb13 b11e 0 6.8k
Cb9 b11e b11 15u
Rb14 b11 nt 33k
{pot("Rb15", "nt", "nw", "0", 10e3, trim["null"])}Rb16 nw nc 680k
Cb10 nc b13 0.1u
"""
def limiter(trim=TRIM):
    """Board B, middle: from b14 to b5."""
    return f"""* the peak limiter
Rl1 v24 vl 33
Cl1 vl 0 220u
{pot("Rl2", "b14", "lw", "0", 1e6, trim["peak"])}Cl2 lw lb1 15u
Rl3 vl lb1 330k
Rl4 lb1 0 82k
Ql1 lc1 lb1 le1 bc184
Rl5 vl lc1 33k
Rl6 le1 0 10k
Ql2 lc2 lc1 le2 bc182
Rl7 vl lc2 3.3k
Rl8 le2 0 6.8k
Rl9 le2 lr {15e3 * (1 - trim["limiter_balance"]) + 1}
Rl10 lr lr2 3.9k
Cl3 lr2 0 15u
Ql3 vl lc2 le3 bc182
Rl11 le3 0 12k
Cl4 le3 lp1 15u
Rl12 vl lp1 22k
Rl13 le2 lb4 2.7k
Ql4 vl lb4 le4 bc182
Rl14 le4 0 12k
Cl5 le4 lp2 15u
Rl15 vl lp2 22k
Ql5 lh lp1 vl bc212
Ql6 lh lp2 vl bc212
Cl6 vl lh 5000p
Cl7 lh 0 4.7u
Rl16 lh 0 15k
Ql7 vl lh le7 bc182
Rl17 le7 la 10k
Rl18 la 0 10k
Dl1 le7 b5 si
"""
def compressor(trim=TRIM, follower=FETS["follower"]):
    """Board A, left and middle: from a6 to its diode at the mix point a14; a11 and a13 go to RATIO, a16 by ATTACK to a15, and that to RELEASE."""
    def amplify(n, into): return f"""Q{n}1 {n}c {into} {n}e bc182
R{n}1 v18 {n}c 22k
R{n}2 {n}e 0 2.7k
C{n}1 {n}e 0 100u
R{n}3 {into} 0 56k
R{n}4 {into} {n}o 220k
Q{n}2 v18 {n}c {n}o bc182
R{n}5 {n}o 0 4.7k
C{n}2 {n}o {n}r 8u
R{n}6 {n}r 0 33k
D{n}1 0 {n}r si
Q{n}3 rc {n}r {n}d bc182
D{n}2 {n}d a11 si
"""
    return f"""* the compressor's side chain
Rs1 v24 v23 100
Cs1 v23 0 220u
Rs2 v183 v18 33
Cs2 v18 0 220u
Ca1 a6 ab1 15u
Ra1 v18 ab1 330k
Ra2 ab1 0 120k
Qa1 ac1 ab1 ae1 bc182
Ra3 v18 ac1 5.6k
Ra4 ae1 0 5.6k
Ca2 ac1 ai1 15u
Ra5 ai1 ub 15k
{amplify("u", "ub")}Ca3 ae1 ai2 15u
Ra6 ai2 wb {4.7e3 * trim["balance"] + 12e3}
{amplify("w", "wb")}Ra7 a11 0 22k
Ra8 rc tpa 5.6k
Ra9 v23 tpa 39k
Qa2 ah tpa v23 bc212
Ca4 ah 0 5000p
Ra10 ah ahb 1k
Ra11 ahb 0 33k
Qa3 ahc ahb a13 bc182
Ra12 v23 ahc 47
Ra13 a13 0 4.7k
Da1 a13 a16 si
Ca5 v23 a15 2.2u
Ja1 v23 a15 as nch
.model nch njf(BETA={follower[0]} VTO={-follower[1]} LAMBDA=0 IS=1e-16)
{pot("Ra14", "as", "aw", "ax", 4.7e3, trim["control"])}Ra15 ax 0 27k
Qa4 v23 aw am bc182
Da2 am a14 si
Ra16 am ame 8.2k
Ra17 a14 ame 8.2k
Ra18 ame 0 10k
"""
def inverter(trim=TRIM):
    """Board A, right: from the mix point a14 to a3, which is the transistor's gate."""
    return f"""* the inverter
Rs3 v24 rb 4.7k
Qs1 v24 rb v183 bc182
Qs2 rb rs rz bc182
Rs4 v183 rs 10k
Rs5 rs 0 6.8k
Rs6 v183 rz 2.2k
Ds1 0 rz z6v8
Ri1 a14 ib {both(39e3, 22e3 * trim["curve"] + 1)}
Ri2 ib 0 470
Qi1 0 ib ie bc212
Di1 ie iz z6v8
Ri3 iz it1 2.2k
Ri4 it1 it2 2.2k
{pot("Ri5", "it2", "iw", "it1", 4.7e3, trim["inverter"])}Ri6 it2 v183 2.2k
Di2 i15 v183 z3v3
Ri7 i15 0 2.2k
Ri8 i15 ie2 3.3k
Qi2 ic iw ie2 bc212
Ri9 ic ig 22
Ri10 ic ig {1e5 * (1 - trim["bias"]) + 1}
Ri11 ig 0 {1e5 * trim["bias"] + 1}
Ri12 ig 0 10k
Ri13 ig a3 47k
Ri14 a3 0 100k
.model z6v8 d(IS=2.5e-9 N=1.75 BV=6.8 IBV=5m RS=5)
.model z3v3 d(IS=2.5e-9 N=1.75 BV=3.3 IBV=5m RS=50)
"""
def expander(trim=TRIM, follower=FETS["follower"]):
    """Board C: from c9 to its diode at c2. c6 is RANGE's wiper, c5 goes by ATTACK to c4, and RELEASE is between c4 and c6."""
    def amplify(n, into): return f"""Q{n}1 {n}c {into} {n}e bc184
R{n}1 vc {n}c 22k
R{n}2 {n}e 0 2.7k
C{n}1 {n}e 0 100u
R{n}3 {into} 0 56k
R{n}4 {into} {n}o 220k
Q{n}2 vc {n}c {n}o bc184
R{n}5 {n}o 0 4.7k
C{n}2 {n}o {n}r 15u
R{n}6 {n}r c6 33k
D{n}1 {n}r c5 si
"""
    return f"""* the expander's side chain
Rc1 v24 vc 47
Cc1 vc 0 220u
Rc2 c9 0 1meg
Rc3 c9 cn 220k
Cc2 cn xb1 15u
Qc1 xc1 xb1 xe1 bc184
Rc4 vc xc1 100k
Rc5 xe1 0 1k
Rc6 xe1 ct {5e3 * (1 - trim["gate"]) + 1}
Cc3 ct 0 100u
Rc7 xe1 xc2 33k
Qc2 xc2 xc1 xe2 bc184
Rc8 vc xc2 5.6k
Rc9 xe2 0 5.6k
Rc10 xe2 cm 180k
Cc4 cm 0 15u
Rc11 cm xb1 180k
Cc5 xc2 ci1 15u
Rc12 ci1 yb 5.6k
{amplify("y", "yb")}Cc6 xe2 ci2 15u
Rc13 ci2 zb 5.6k
{amplify("z", "zb")}{pot("Rc14", "vc", "c6", "cr", 10e3, trim["span"])}Rc15 cr 0 15k
Cc7 c6 0 22u
Cc8 c6 c4 0.47u
Jc1 vc c4 cs nch
.model nch njf(BETA={follower[0]} VTO={-follower[1]} LAMBDA=0 IS=1e-16)
Rc16 cs 0 33k
Qc3 cf cs cl bc212
Rc17 vc cl {22e3 * (1 - trim["law"]) + 1}
Rc18 cf 0 56k
Qc4 cfc cf c1 bc184
Rc19 vc cfc 47
Dc1 c1 c2 si
Rc20 c1 cla 10k
Qc5 clc cla clb bc184
Cc9 cla 0 0.1u
Rc21 vc clc 23k
Dc2 clb cld si
Rc22 cld 0 2.2k
"""
def line():
    """Board B, right: from b3 to b2."""
    return """* the line amplifier
Ro1 v24 vo 18k
Co1 vo 0 15u
Ro2 vo ob 47k
Ro3 ob 0 56k
Co2 b3 ob 15u
Qo1 oc1 ob oe bc212
Ro4 oc1 0 12k
Ro5 oe oo 4.7k
Co3 oe of 15u
Ro6 of 0 3.3k
Ro7 of b2 4.7k
Qo2 od oc1 0 bc182
Co4 oc1 od 3.3p
Ro8 od ou 470
Ro9 ou om 1k
Ro10 om v24 1k
Co5 om oo 15u
Co6 ou od 15u
Qo3 v24 ou op bc182
Ro11 op oo 68
Ro12 oo oq 68
Qo4 0 od oq bc212
Co7 oo os 2000p
Ro13 os 0 2.2k
Co8 oo b2 47u
Ro14 b2 0 1k
"""
def panel(ratio=1, threshold=0, attack="M", release=.2, expand="off", e_threshold=1, e_attack="M", e_release=1e6, span=0, peak=True, inlet=1, outlet=1, trim=TRIM):
    """The wiring. `inlet`, `outlet`, `e_threshold`, `span`: each wiper's share of its track from the 0 V end."""
    out = "* the panel\n" + pot("Rp1", "in", "b16", "0", 10e3, inlet) + pot("Rp2", "b11", "b3", "0", 10e3, outlet) + "Rp3 b11 a6 68k\n"
    if ratio == 1: out += "Rp4 a6 0 1\n"
    else: out += f"Rp4 a6 0 {trim['select'] + THRESHOLDS[threshold]}\nRp5 a13 a11 {RATIOS[ratio]}\n"
    out += f"Rp6 a16 a15 {ATTACKS['S'] if attack == 'S' else both(ATTACKS['S'], ATTACKS[attack])}\n"
    out += "Rp7 a15 0 120k\nRp8 a15 pa 33k\nCp1 pa v24 10u\n" if release == "auto" else f"Rp7 a15 0 {RELEASES[release]}\n"
    out += "Rp9 b11 b14 1\n" if peak else ""
    if expand != "off":
        out += "Rp10 in et 1\n" if expand == "expand" else "Rp10 b11 et 47k\n"
        out += pot("Rp11", "et", "c9", "0", 47e3, e_threshold) + "Rp12 c2 a14 1\n"
        out += f"Rp13 c5 c4 {E_ATTACKS['S'] if e_attack == 'S' else both(E_ATTACKS['S'], E_ATTACKS[e_attack])}\nRp14 c4 c6 {e_release}\n"
        out += "Rp15 v24 c6 8.2k\n" + pot("Rp16", "v24", "c6", "pr", 10e3, span) + "Rp17 pr 0 4.7k\n"
    return out + "Rp18 b5 a14 1\nRp19 a3 b13 1\n"
def whole(source="AC 1", trim={}, cell_fet=FETS["cell"], follower=FETS["follower"], **knobs):
    trim = TRIM | trim
    parts = [MODELS, f"Vs v24 0 24\nVi in 0 DC 0 {source}\n", panel(trim=trim, **knobs), cell(trim, cell_fet), limiter(trim), compressor(trim, follower), inverter(trim), line()]
    if knobs.get("expand", "off") != "off": parts.append(expander(trim, follower).replace(".model nch", "*.model nch"))
    return "* the whole unit\n" + "".join(parts)

def rest():
    print("volts at rest; the drawing's in brackets. Those of the side chains are drawn with a sound, by what they are")
    marked = dict(cb1=4, eb1=2.9, cb2=15, eb2=3.8, b11e=14.8, lc1=10, le1=4.2, lc2=18.5, le2=10.5, le3=18, le4=10, ac1=14, ae1=4.2, uc=9, ue=1.1, uo=8.6, wo=8.6, v18=18, v183=18.3, rb=19, rs=7.4,
                  i15=15, ie=1, ib=.36, am=3.8, a13=4, ic=3.1, ob=11, oe=12, oo=12, ou=13.6, od=11, oc1=.6)
    for name, knobs in (("nothing on", {}), ("expander", dict(expand="expand", span=1)), ("expander at its deepest", dict(expand="expand", span=0))):
        extra = dict(xc1=2.5, xe1=.72, xc2=18.5, xe2=2.2, yc=11.5, ye=1.5, yo=11) if knobs else {}
        names = [*marked, "a3", "a14", "x", "a15", "as"] if not knobs else ["xc1", "xe1", "xc2", "xe2", "yc", "ye", "yo", "c6", "c4", "cs", "cf", "c1", "a14", "a3"]
        got = spice.run(whole("", **knobs), "op", " ".join(f"v({n})" for n in names))[0][-len(names):]
        print(name + ":", ", ".join(f"{n} {v:.2f}" + (f" ({(marked | extra)[n]})" if n in marked | extra else "") for n, v in zip(names, got)))
def turned(gate, fet=FETS["cell"]):
    """dB that the cell takes from a small sound, for the volts at its gate: 47 k into the transistor's channel, beside what always loads it."""
    over = (fet[1] - gate) / SOFT
    channel = 2 * fet[0] * SOFT * np.logaddexp(0, over) / (1 + np.exp(-over))
    return spice.db(1 + 47e3 * channel / (1 + 47e3 / 560e3 + 47e3 / 220e3))
def gates(volts, **trim):
    """The gate's volts for those at the mix point: what the inverter makes of them."""
    got = spice.run(whole("", trim=trim) + "Vm a14 0 0\n", "dc Vm 0 15 .05", "v(a3)")
    return np.interp(volts, got[:, 0], got[:, -1])
METER = {4: .262, 8: .460, 12: .653, 16: .822, 20: 1}   # where the brochure's picture of the meter has its marks, as shares of the needle's whole swing
def law():
    """What the cell does for the volts at A15, and where that puts the meter's marks."""
    got = spice.run(whole("").replace("Rp7 a15 0", "Rp7 a15x 0") + "Vm a15 0 0\n", "dc Vm 0 14 .02", "v(ame) v(a3) v(a14)")
    meter, gate, mix = got[:, -3:].T
    less = turned(gate); print(f"at rest the gate is at {gate[0]:.3f} V, and the cell takes {less[0]:.2f} dB"); less = less - less[0]
    full = np.interp(20, less, meter) - meter[0]
    for mark, at in METER.items(): print(f"  {mark} dB: {np.interp(mark, less, got[:, 0]):.2f} V at A15, {np.interp(mark, less, mix):.2f} at the mix point; the needle at {(np.interp(mark, less, meter) - meter[0]) / full:.3f} of its swing, printed {at}")
def steady(level, hz=1000, settle=.5, turns=10, out="v(b11) v(b2) v(a3) v(a14) v(a15)", **knobs):
    """A tone of so many dBm (0.775 V) at the input, settled: dBm at the output with OUTPUT full up, the gate's volts, those at the mix point and at A15."""
    volts = .7746 * 2 ** .5 * 10 ** (level / 20)
    got = spice.run(whole(f"SIN(0 {volts} {hz})", **knobs), f"tran {1 / hz / 50} {settle + turns / hz} {settle} {1 / hz / 50}", out)
    if got[-1, 0] < (settle + turns / hz) * .999: sys.exit("ngspice stopped early")
    t = np.linspace(settle, settle + turns / hz, 200 * turns, endpoint=False)
    y = [np.interp(t, got[:, 0], got[:, i]) for i in range(1, got.shape[1])]
    return [float(spice.db(spice.part(y[1], hz, 200 * hz) / 2 ** .5 / .7746)), *(float(v.mean()) for v in y[2:])]
def curve():
    levels = np.arange(-48, 4, 4)
    sets = [("nothing", dict(peak=False))] + [(f"{r}:1 from -10", dict(ratio=r, threshold=-10, peak=False)) for r in (2, 3, 5, 10, 20)] + [("the limiter", {})]
    got = spice.together(lambda knobs, level: steady(level, **knobs), [(k, l) for _, k in sets for l in levels])
    print("dBm out for dBm in:", levels)
    for i, (name, _) in enumerate(sets): print(f"{name:>14}", np.round([y[0] for y in got[i * len(levels):][:len(levels)]], 1))
def below():
    """What EXP and GATE take away, by the level at the input."""
    levels = np.arange(-72, -19, 4)
    sets = [("EXP, RANGE 20", dict(expand="expand")), ("EXP, RANGE half", dict(expand="expand", span=.5)), ("EXP, THRESHOLD half", dict(expand="expand", e_threshold=.15)), ("GATE, RANGE 20", dict(expand="gate")), ("GATE, THRESHOLD half", dict(expand="gate", e_threshold=.15))]
    got = spice.together(lambda knobs, level: steady(level, settle=1.2, peak=False, e_attack="F", **knobs), [(k, l) for _, k in sets for l in levels])
    print("dB taken, for dBm in:", levels)
    for i, (name, _) in enumerate(sets): print(f"{name:>22}", np.round([l + 37.12 - y[0] for l, y in zip(levels, got[i * len(levels):][:len(levels)])], 1))
def moved(before, after, at, end, hz=4000, **knobs):
    """A tone that jumps from `before` to `after` dBm at `at` seconds: the times from there, and the dB that the cell takes more than at rest. They are from the
    mix point, because some of the sound itself is on the gate."""
    a, b = (.7746 * 2 ** .5 * 10 ** (l / 20) for l in (before, after))
    net = whole("0", **knobs).replace("Vi in 0 DC 0 0\n", f"Bi in 0 v = (time < {at} ? {a} : {b}) * sin({2 * np.pi * hz} * time)\n")
    got = spice.run(net, f"tran 10u {end} 0 10u", "v(a14)")
    if got[-1, 0] < end * .999: sys.exit("ngspice stopped early")
    less = turned(gates(got[:, -1]))
    return got[:, 0] - at, less - less[np.searchsorted(got[:, 0], .0005)]
def reached(t, y, share):
    """When `y`, from what it is at 0 to what it ends at, has gone that share of the way."""
    from_, to = np.interp(0, t, y), y[-200:].mean()
    return t[np.flatnonzero((t > 0) & ((y - from_) / (to - from_) > share))[0]]
def times():
    """Attack: 20 dB up, to 63 % of the change in dB. Release: the same 20 dB down."""
    jobs = [("limiter", "attack", dict(), (-40, -10, .02, .06))]
    jobs += [(f"compressor {a}", "attack", dict(ratio=5, threshold=-10, peak=False, attack=a), (-40, -10, .02, .02 + e)) for a, e in (("F", .01), ("M", .03), ("S", .15))]
    jobs += [(f"compressor {r}", "release", dict(ratio=5, threshold=-10, peak=False, attack="F", release=r), (-10, -45, max(.05, .0), .05 + 7 * r)) for r in (.025, .05, .1, .2, .4, .8)]
    jobs += [("limiter", "release", dict(), (-10, -45, .1, 1.1)), ("auto", "release", dict(ratio=5, threshold=-10, peak=False, attack="F", release="auto"), (-10, -45, 1.5, 4.5))]
    jobs += [(f"1.7:1's nearest, {a}", "attack", dict(ratio=2, threshold=-10, peak=False, attack=a, release=.025), (-40, -18, .02, .1)) for a in "FM"]
    for (name, what, *_), (t, y) in zip(jobs, spice.together(lambda _, __, knobs, step: moved(*step, **knobs), jobs)):
        print(f"{name:>22} {what}: {1000 * reached(t, y, .632):.2f} ms to 63 %, {1000 * reached(t, y, .9):.2f} to 90 %; {np.interp(0, t, y):.1f} dB before, {y[-200:].mean():.1f} after")
def threshold():
    """What each of THRESHOLD's positions lets through at 20:1, beside the limiter by itself: dBm out for -16 dBm."""
    jobs = [(f"{at} dB", dict(ratio=20, threshold=at, peak=False)) for at in THRESHOLDS] + [("the limiter", {})]
    for (name, _), y in zip(jobs, spice.together(lambda _, knobs: steady(-16, settle=1.5, **knobs), jobs)): print(f"{name:>12}: {y[0]:.1f} dBm out")
def doors():
    """How long the expander takes to open and to shut, and what its capacitor holds while the sound is loud."""
    jobs = [(f"opens, {a}", dict(e_attack=a), (-65, -30, .25, .25 + e)) for a, e in (("F", .03), ("M", .05), ("S", .15))] + [("shuts", dict(e_attack="F"), (-30, -65, .25, .7))]
    def one(name, knobs, step): return moved(*step, hz=1000, peak=False, expand="expand", e_release=6.8e3 + 4.7e6 * (200 ** .35 - 1) / 199, **knobs)
    for (name, *_), (t, y) in zip(jobs, spice.together(one, jobs)): print(f"{name:>10}: {1000 * reached(t, y, .632):.2f} ms to 63 %, {1000 * reached(t, y, .9):.2f} to 90 %; from {np.interp(0, t, y):.1f} dB to {y[-200:].mean():.1f}")
def clip():
    """Nothing on and both knobs full up: how high and how low the output goes, and its second and third harmonic."""
    def one(level):
        got = spice.run(whole(f"SIN(0 {.7746 * 2 ** .5 * 10 ** (level / 20)} 1000)", peak=False), "tran 2u .31 .3 2u", "v(b2) v(b11)")
        if got[-1, 0] < .30999: sys.exit("ngspice stopped early")
        t = np.linspace(.3, .31, 5000, endpoint=False); y = np.interp(t, got[:, 0], got[:, -2]); b = got[:, -1]; h = [spice.part(y, 1000 * n, 500e3) for n in (1, 2, 3)]
        return f"{level:>4} dBm: {y.max():.2f} and {y.min():.2f} V, {spice.db(h[0] / 2 ** .5 / .7746):.2f} dBm, harmonics {spice.db(h[1] / h[0]):.1f} and {spice.db(h[2] / h[0]):.1f}; before OUTPUT {b.max():.2f} and {b.min():.2f}"
    for line_ in spice.together(one, [(l,) for l in (-20, -17, -14, -10, 0)]): print(line_)
def screws():
    """How much hangs on where a trimmer stands: 5:1 from -10, a tone of 1 kHz, soft and at -20 dBm."""
    def one(name, trim, level):
        got = spice.run(whole(f"SIN(0 {.7746 * 2 ** .5 * 10 ** (level / 20)} 1000)", trim=trim, ratio=5, threshold=-10, peak=False), "tran 2u .51 .5 2u", "v(b2)")
        if got[-1, 0] < .50999: sys.exit("ngspice stopped early")
        t = np.linspace(.5, .51, 5000, endpoint=False); y = np.interp(t, got[:, 0], got[:, -1]); h = [spice.part(y, 1000 * n, 500e3) for n in (1, 2, 3)]
        return f"{name:>15}, {level} dBm: {spice.db(h[0] / 2 ** .5 / .7746):6.2f} dBm out, harmonics {spice.db(h[1] / h[0]):.1f} and {spice.db(h[2] / h[0]):.1f}"
    sets = [("as ours", {})] + [(f"{name} {at}", {name: at}) for name, at in (("null", .6), ("inverter", .4), ("inverter", .6), ("bias", .5), ("bias", 1))]
    for line_ in spice.together(one, [(n, t, l) for n, t in sets for l in (-40, -20)]): print(line_)
def dirt():
    """The harmonics at the output for a tone of 1 kHz, in dB below it."""
    def one(name, level, outlet, knobs):
        net = whole(f"SIN(0 {.7746 * 2 ** .5 * 10 ** (level / 20)} 1000)", outlet=outlet, **knobs)
        got = spice.run(net, "tran 2u .61 .6 2u", "v(b2)"); t = np.linspace(.6, .61, 5000, endpoint=False); y = np.interp(t, got[:, 0], got[:, -1])
        h = [spice.part(y, 1000 * n, 500e3) for n in range(1, 6)]
        return f"{name:>30} {spice.db(h[0] / 2 ** .5 / .7746):6.2f} dBm out, harmonics 2 to 5: {np.round(spice.db(np.array(h[1:]) / h[0]), 1)}"
    jobs = [("nothing on", -l, 1, dict(peak=False)) for l in (40, 27, 24, 20, 19, 18, 17)]
    jobs += [("5:1 from -10", l, 1, dict(peak=False, ratio=5, threshold=-10)) for l in (-30, -20, -10)] + [("the limiter", l, 1, {}) for l in (-24, -20, -10)]
    for line_ in spice.together(one, jobs): print(line_)
def gain():
    hz = (20, 50, 100, 1000, 10000, 20000)
    for name, out in (("to b11", "b11"), ("to the output", "b2")):
        got = spice.run(whole(), "ac dec 20 10 40k", f"vdb({out})"); print(name, np.round(np.interp(np.log(hz), np.log(got[:, 0]), got[:, 1]), 2), "dB at", hz)

if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "gain"]: globals()[name]()
