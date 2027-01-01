#!/usr/bin/env python3
# /// script
# dependencies = ["numpy"]
# ///
"""The limiting amplifier after the UREI 1176LN, revision D, in ngspice: typed from the maker's drawing in its manual. notes/comp-ur70.md says where that is and what was
decided where it can't be read. Usage: fet_limiter_circuit.py [rest] [trims] [gain] ..., all without a name."""
import sys
import numpy as np
import spice

SOFT = 2 * .02585
# what the drawing doesn't say: the transistor that turns down (amperes for a volt squared, the volts that shut it), and the output transformer
GIVEN = dict(fet=(.5e-3, 1.8), henries=2.0, primary=40.0, secondary=40.0, third=40.0, fourth=.5, r28=27e3, r31=10e3, c9=.22e-6)
# what it leaves to a screwdriver or to picking a part: shares of a track, and ohms
TRIM = dict(bias=.409, linear=.2, pick_bias=1e-3, pick_phase=1e9, pick_line=1e9, zero=.465, null=.319, track=3e3)
LADDER = {4: (4, 4), 8: (8, 8), 12: (12, 12), 20: (20, 20)}
MODELS = """
.options temp=26.826 tnom=26.826 method=gear
.model n3391 npn(IS=1e-14 BF=400 BR=4 CJC=4p CJE=8p)
.model n3707 npn(IS=1e-14 BF=250 BR=4 CJC=4p CJE=8p)
.model n3053 npn(IS=1e-13 BF=150 BR=4 CJC=12p CJE=60p)
.model si d(IS=2.5e-9 N=1.75 CJO=2p)
"""
def soft(volts, shut):
    over = f"(({volts} + {shut}) / {SOFT})"
    return f"{SOFT} * ({over} > 30 ? {over} : ln(1 + exp({over} > 30 ? 30 : {over})))"
# what is left at the end of a track, as in the plug-in
END = 10
def pot(name, top, wiper, bottom, ohms, at): return f"{name}a {top} {wiper} {ohms * (1 - at) + END}\n{name}b {wiper} {bottom} {ohms * at + END}\n"

def cell(t, g):
    """From T1's second coil (sec) to OUTPUT's top (pre). k is the line that holds the gate's volts."""
    b, shut = g["fet"]
    return f"""* T1's ohms, the transistor that turns down, and the preamplifier
Rt1 sec r4 240
R4 r4 0 270
R5 r4 d 27k
Bq1 d s i = {b} * (({soft('v(g) - v(s)', shut)}) ^ 2 - ({soft('v(g) - v(d)', shut)}) ^ 2)
Dg1 g d gate
Dg2 g s gate
.model gate d(IS=1e-14)
R10 s 0 10k
R7 g k 2.2meg
C6 g k 200p
R6 g n6 2.2meg
C3 g n6 200p
C9 n6 fb {g['c9']}
C1 d c1 1u
R8 c1 b2 1k
C2 b2 0 27p
R9 b2 e3r 560k
Q2 c2 b2 e2 n3391
R13 vp c2 1meg
R18 e2 mid 180
R84 mid 0 180
C28 mid s 50u
R85 e2 r86 150
R86 r86 fb {100 * t['linear'] + END}
R15 fb em 6.8k
R17 v30 vp 6.8k
C4 vp 0 80u
Q3 c3 c2 e3 n3391
R14 vp c3 22k
R11 e3 e3r 82
R12 e3r 0 910
C5 e3r 0 80u
Q14 v30 c3 em n3391
C7 em pre 1u
"""
def line(t, g, load):
    """From OUTPUT's wiper (w) to the terminals (out)."""
    turns = (1.3 / 600) ** .5
    return f"""* the line amplifier
C8 w b4 .15u
R24 c4 b4 2.7meg
R25 b4 0 2.7meg
R26 vl c4 68k
Q4 c4 b4 e4 n3391
R27 e4 0 1.5k
C10 c4 b5 1u
R29 b5 brn 1.2meg
C11 b5 brn 10p
R30 b5 cr1 150k
R30x b5 cr1 {t['pick_line']}
D1 cr1 0 si
Q5 vl b5 b6 n3707
R34 v30 vl 8.2k
C12 vl 0 80u
Q6 brn b6 e6 n3053
C14 e6 0 .033u
R32 wred 0 39
R31 e4 r31 {g['r31']}
C13 r31 wred 270p
R28 e4 slt {g['r28']}
R33 brn r33 560
C15 r33 slt .0047u
* T2: 600 to 150 + 150, 600 and 1.3 ohms, as one coil and ideal windings. v(m) is what stands on the primary
Rp1 v30 pp {g['primary']}
Lp pp brn {g['henries']}
Bm m 0 v = v(brn) - v(pp)
Bp brn pp i = i(Vs2) + i(Vs3) + {turns} * i(Vs4)
Es2 s2 0 m 0 1
Vs2 s2 s2a 0
Rs2 s2a out {g['secondary']}
Es3 s3 0 m 0 1
Vs3 s3 s3a 0
Rs3 s3a slt {g['third']}
Es4 s4 wred m 0 {-turns}
Vs4 s4 s4a 0
Rs4 s4a e6 {g['fourth']}
Rload out 0 {load}
"""
def side(t, attack, release, taps, off):
    """The ratio's two ladders, the amplifier that gives the sound both ways up, the rectifier, and the capacitor c22 on k."""
    tap = {4: "a4", 8: "a8", 12: "a12", 20: "a20"}
    out = """* the side chain
R78 pre a20 56k
R19 a20 a12 68k
R20 a12 a8 56k
R21 a8 a4 56k
R22 a4 0 47k
R58 wip d4 150
R61 d4 d8 470
R62 d8 d12 560
R63 d12 d20 1.5k
R64 d20 v10 1.5k
"""
    for n in taps: out += f"Rx{n} {tap[n]} tapped .01\nRy{n} {tap[n].replace('a', 'd')} thr .01\n"
    return out + f"""{'Rs9 0 s9 .01' if off else 'Rs9 tapped s9 .01'}
C17 s9 b7 1u
R36 c7 b7 1meg
R37 b7 0 470k
Q7 c7 b7 e7 n3707
R38 vg c7 47k
R51 v30 vg 4.7k
C18 vg 0 50u
Q8 v30 c7 down n3707
R39 e7 j8 4.7k
R40 down j8 2.4k
R41 j8 0 270
R46 e7 up 47k
R42 down b9 180k
R43 b9 j10 47k
R45 b9 j10 390k
R45x b9 j10 {t['pick_phase']}
Q9 c9 b9 e9 n3707
R47 vg c9 47k
R48 e9 j10 8.2k
Q10 v30 c9 up n3707
R49 up j10 2.4k
R50 j10 0 180
C19 up r1 6.8u
C20 down r2 6.8u
R52 r1 thr 47k
R53 r2 thr 47k
C21 0 thr 80u
D2 r1 y si
D3 r2 y si
R54 y wa 470
C27 y wa .022u
R55a y wa {25e3 * (1 - attack) + END}
R55b wa k {25e3 * attack + END}
C22 k 0 .22u
R56a k wr {5e6 * release + END}
R56b wr wip {5e6 * (1 - release) + END}
R57 wr wip 270k
R83 0 q1 {t['pick_bias']}
{pot('R59', 'q2', 'wip', 'q1', 2e3, t['bias'])}R35 q2 v10 10k
R60 q2 0 3.9k
"""
def meter(t):
    """What the needle shows in its position GR: the amperes of Vmet, through a VU meter of 3.9 k with no resistor of its own."""
    return f"""* the meter's amplifier
Jq11 m1 gm m0 j
.model j njf(BETA=.5m VTO=-1.8)
R65 k gm 3.9meg
R66 m0 v10 10k
R79 v30 m1 15k
R67 m1 m2 3.9k
Q12 m2 m0 me1 n3707
R74 m2 m3 2.7meg
Q13 m3 mb me2 n3707
R44 me1 me2 {t['track']}
R68 me1 mt 1.5k
R69 me2 mt 1.5k
R70 mt mw 4.7k
{pot('R71', 'mz1', 'mw', 'mz2', 2e3, t['zero'])}R72 v10 mz1 1.5k
R73 mz2 0 680
{pot('R75', '0', 'mb', 'mb2', 2e3, t['null'])}R76 mb2 v10 8.2k
Vmet m1 mm 0
Rmet mm m3 3.9k
"""
def whole(source="AC 1", attack=0, release=0, taps=(4,), outlet=1., load=600., off=False, trim={}, given={}):
    """`source` is what stands on T1's first coil, behind INPUT, when what comes before has 600 ohms. `attack`, `release`: 0 is the fastest, 1 the slowest."""
    t, g = TRIM | trim, GIVEN | given
    return "* the whole unit\n" + MODELS + f"V30 v30 0 30\nV10 v10 0 -10\nVi in 0 DC 0 {source}\nEt1 sec 0 in 0 {(240 + 270) / 270 / 1.58}\n" + cell(t, g) + pot("R23", "pre", "w", "0", 250e3, outlet) + line(t, g, load) + side(t, attack, release, taps, off) + meter(t)

def rest():
    names = "vp c2 e2 c3 em c4 e4 vl b5 b6 e6 wred brn c7 down up c9 vg thr wip k g s i(Vmet)".split()
    for taps in ((4,), (8,), (12,), (20,), (4, 8, 12, 20)):
        got = spice.run(whole("", taps=taps), "op", " ".join(n if "(" in n else f"v({n})" for n in names))[0][-len(names):]
        print(taps, ", ".join(f"{n} {v:.3f}" if "(" not in n else f"{n} {v * 1e6:.0f}u" for n, v in zip(names, got)))
def gain():
    hz = (20, 50, 100, 1000, 10000, 20000, 50000)
    for name, given in (("27k, 10k", {}), ("22k, 10k", dict(r28=22e3)), ("27k, none", dict(r31=1e12)), ("27k, a wire", dict(r31=1e-2))):
        got = spice.run(whole(given=given, off=True), "ac dec 20 5 200k", "vdb(pre) vdb(out) vdb(up) vdb(tapped)")
        for i, n in enumerate(("pre", "out")): print(f"{name:>12} {n}:", np.round(np.interp(np.log(hz), np.log(got[:, 0]), got[:, 1 + i]), 2))
DBM = .7746 * 2 ** .5
def tone(level, hz=1000, settle=.6, turns=10, fine=100, out="v(out)", **knobs):
    """A tone of so many dBm on T1's first coil, settled: the last turns of these, evenly in time, `fine` * 4 to a turn."""
    got = spice.run(whole(f"SIN(0 {DBM * 10 ** (level / 20)} {hz})", **knobs), f"tran {1 / hz / fine} {settle + turns / hz} {settle} {1 / hz / fine}", out)
    if got[-1, 0] < (settle + turns / hz) * .999: sys.exit("ngspice stopped early")
    t = np.linspace(settle, settle + turns / hz, 4 * fine * turns, endpoint=False)
    return [np.interp(t, got[:, 0], got[:, i]) for i in range(got.shape[1] - len(out.split()), got.shape[1])]
def harmonics(y, turns=10, most=5): return [spice.part(y, turns * n, len(y)) for n in range(1, most + 1)]
def dbm(y): return float(spice.db(harmonics(y)[0] / DBM))
def bias_for(**more):
    """BIAS by the manual's procedure: where the sound at rest drops by 1 dB from a shut transistor. `more`: another `given` or `trim`."""
    at = np.linspace(0, 1, 21); trim = more.get("trim", {}); given = more.get("given", {})
    def got_at(at): return spice.together(lambda a: spice.run(whole(off=True, given=given, trim=trim | dict(bias=a)), "ac lin 1 1000 1000", "vdb(pre)")[0][1], [(a,) for a in at])
    shut = spice.run(whole(off=True, given=given | dict(fet=(given.get("fet", GIVEN["fet"])[0], -50)), trim=trim), "ac lin 1 1000 1000", "vdb(pre)")[0][1]
    for _ in range(2):
        got = got_at(at); i = int(np.clip(np.searchsorted(got, shut - 1), 1, len(at) - 1)); first, last = at[i - 1], at[i]
        at = np.linspace(first, last, 11)
    got = got_at(at); return float(np.interp(shut - 1, got, at)), shut, got
RATIOS = {"4": (4,), "8": (8,), "12": (12,), "20": (20,), "all": (4, 8, 12, 20)}
# how a tone ends up is the same with a smaller C9, and is there ten times sooner: it lets only half of what k does through to the gate at first
SOON = dict(c9=.022e-6)
# the maker's printed curves (figure 3-1 of the manual): dB out for what would come out without limiting, read off the grid to about .15 dB
PRINTED_IN = (0, 5, 10, 15, 20)
PRINTED = {"4": (-1.0, 0.0, 1.1, 2.2, 3.4), "8": (0, 1.5, 2.1, 2.75, 3.45), "12": (0, 2.25, 2.7, 3.15, 3.6), "20": (0, 3.4, 3.6, 3.85, 4.1)}
FETS = ((.4e-3, 1.8), (.5e-3, 1.5), (.5e-3, 1.8), (.5e-3, 2.1), (.7e-3, 1.8))
def fets():
    """What hangs on the transistor that the drawing only calls selected, beside the maker's printed curves."""
    levels = np.arange(-32, -2, 3)
    def one(amperes, shut):
        given = SOON | dict(fet=(amperes, shut)); bias, flat, _ = bias_for(given=given)
        got = spice.together(lambda taps, l: tone(l, settle=.6, turns=2, fine=50, given=given, trim=dict(bias=bias), taps=taps, out="v(pre)")[0], [(RATIOS[r], l) for r in PRINTED for l in levels])
        y = np.array([float(spice.db(harmonics(x, 2)[0] / DBM)) for x in got]).reshape(len(PRINTED), -1)
        def miss(shift):
            at = np.array(PRINTED_IN) + shift    # dB out without limiting, that the print calls 0 to 20
            return np.array([np.interp(at, levels + flat - 1, line) - shift - PRINTED[r] for r, line in zip(PRINTED, y)])
        shift = min(np.arange(-16, 0, .1), key=lambda s: (miss(s) ** 2).sum())
        print((amperes, shut), f"bias {bias:.3f}, the print's 0 dB is {shift:.1f} dBm before OUTPUT, {((miss(shift) ** 2).mean()) ** .5:.2f} dB off:", *np.round(miss(shift), 1).tolist())
    for fet in FETS: one(*fet)
def trims():
    """Where the screwdriver leaves the trimmers, by the manual's procedures for a later revision (5.3.2, 5.3.3 and 5.3.5), which has the same ones."""
    bias, shut, _ = bias_for(); print(f"BIAS, R59: {bias:.3f} of its track takes 1 dB")
    at = np.linspace(0, 1, 6)
    got = spice.together(lambda a: harmonics(tone(-30, hz=500, settle=.1, fine=400, trim=dict(bias=bias, linear=a), off=True)[0]), [(a,) for a in at])
    for a, h in zip(at, got): print(f"  R86 at {a:.1f}: harmonics 2 and 3 {spice.db(h[1] / h[0]):.1f} and {spice.db(h[2] / h[0]):.1f} dB")
    # how far down the needle is at 10 dB: k rises until the sound is 10 dB less
    def small(k, **trim): return spice.run(whole(off=True, trim=dict(bias=bias) | trim).replace("C22 k 0", f"Vk k 0 {k}\nC22 k 0"), "ac lin 1 1000 1000", "vdb(pre)")[0][1]
    ks = np.r_[np.arange(-2, -1.5, .02), np.arange(-1.5, .01, .1)]; less = np.array(spice.together(small, [(k,) for k in ks])); ten = float(np.interp(shut - 11, less[::-1], ks[::-1]))
    print("  k's volts and dB less:", *(f"{k:.1f}: {shut - 1 - l:.1f}," for k, l in zip(ks, less)))
    def needle(k, **trim): return spice.run(whole("", off=True, trim=dict(bias=bias) | trim).replace("C22 k 0", f"Vk k 0 {k}\nC22 k 0"), "op", "i(Vmet)")[0][-1] * 1e6
    rest_ = float(np.interp(shut - 1, less[::-1], ks[::-1])); print(f"  1 dB at {rest_:.3f} V, 10 dB more at {ten:.3f}")
    print("  needle, uA, with 147.4 as 0 VU and 46.6 as -10:", *(f"k {k:.3f}: {needle(k):.1f}," for k in (rest_, -1.75, -1.7, -1.65, ten, -1.5, -1.3)))
# volts that are held at rest and for 10 dB, by `trims`
REST, TEN = -1.827, -1.604
def null():
    """The meter's trimmers by the manual's page for it: without R44, ZERO for 0 VU with NULL for 0 V across R74; then R44 for the needle at 10 dB."""
    def at(k, **trim):
        r = spice.run(whole("", off=True, trim=trim).replace("C22 k 0", f"Vk k 0 {k}\nC22 k 0"), "op", "i(Vmet) v(m2) v(m3)")[0]; return r[-3] * 1e6, r[-2] - r[-1]
    zeros = np.linspace(.3, .6, 13)
    def zero(**trim): c = np.array([at(REST, zero=z, **trim) for z in zeros]); z = float(np.interp(147.4, c[:, 0], zeros)); return z, float(np.interp(z, zeros, c[:, 1]))
    for n in (.25, .29, .3, .31, .32, .33, .35): print(f"NULL {n}: ZERO at {zero(null=n, track=1e9)[0]:.3f} leaves {zero(null=n, track=1e9)[1]:.3f} V across R74")
    for r44 in (1e9, 8.2e3, 4.3e3, 3.9e3, 3.6e3, 3.3e3, 3e3, 2.7e3): z = zero(null=.319, track=r44)[0]; print(f"R44 {r44:.0f}: {at(TEN, zero=z, null=.319, track=r44)[0]:.1f} uA at 10 dB")

# what the plug-in's tests hold it to. INPUT and OUTPUT are full up, and the times the shortest, where nothing else is said
STATIC = (-40, -30, -25, -20, -15, -10)
def static():
    """dBm out for dBm in, settled, at each ratio."""
    got = spice.together(lambda taps, l: float(spice.db(harmonics(tone(l, settle=2, turns=4, fine=50, given=SOON, taps=taps)[0], 4)[0] / DBM)), [(t, l) for t in RATIOS.values() for l in STATIC])
    print("in", STATIC)
    for (name, _), line in zip(RATIOS.items(), np.array(got).reshape(len(RATIOS), -1)): print(f"{name:>4}:", np.round(line, 2).tolist())
def jump(first, then, before, after, hz=4000, fine=200, **knobs):
    """k, the volts that are held, from when a tone jumps from one level in dBm to another."""
    a, b = (DBM * 10 ** (l / 20) for l in (first, then))
    net = whole("", **knobs).replace("Vi in 0 DC 0 ", f"Vi in between SIN(0 {a} {hz})\nVj between 0 SIN(0 {b - a} {hz} {before})")
    got = spice.run(net, f"tran {1 / hz / fine} {before + after} 0 {1 / hz / fine}", "v(k)")
    if got[-1, 0] < (before + after) * .999: sys.exit("ngspice stopped early")
    t = np.arange(0, after, 1 / 96e3); return t, np.interp(before + t, got[:, 0], got[:, -1])
JUMPS = {
    "4:1, fastest": (-50, -15, .02, .03, dict()), "4:1, ATTACK in the middle": (-50, -15, .02, .05, dict(attack=.5)), "4:1, slowest": (-50, -15, .02, .05, dict(attack=1)),
    "20:1, fastest": (-50, -15, .02, .03, dict(taps=(20,))), "all, fastest": (-50, -15, .02, .2, dict(taps=(4, 8, 12, 20))),
    "release, fastest": (-15, -60, .1, .5, dict()), "release after 20 ms": (-15, -60, .02, .5, dict()), "release, in the middle": (-15, -60, .1, 2, dict(release=.5, fine=50)), "release of all": (-15, -60, .2, .5, dict(taps=(4, 8, 12, 20))),
}
def times():
    """How k goes after a jump: milliseconds to 63 and to 90 % of the way, and where it was and where it got to."""
    for (name, _), (t, k) in zip(JUMPS.items(), spice.together(lambda a, b, c, d, more: jump(a, b, c, d, **more), list(JUMPS.values()))):
        end = k[-24:].mean(); way = (k - k[0]) / (end - k[0])
        print(f"{name}: {', '.join(f'{1e3 * t[np.argmax(way >= s)]:.3f}' for s in (.632, .9))} ms, {k[0]:.3f} to {end:.3f} V")
# with the limited ones OUTPUT is 6 dB down: full up, the line amplifier is about to clip, and its own capacitors move, which the plug-in hasn't got
DIRT = {
    "nothing limited": (-45, 1000, dict(off=True)), "nothing limited, 15 dB more": (-30, 1000, dict(off=True)), "4:1, 1 kHz": (-15, 1000, dict(outlet=.5)), "4:1, 50 Hz": (-15, 50, dict(outlet=.5)), "20:1, 1 kHz": (-15, 1000, dict(outlet=.5, taps=(20,))),
    "20:1, 50 Hz": (-15, 50, dict(outlet=.5, taps=(20,))), "all, 1 kHz": (-15, 1000, dict(outlet=.5, taps=(4, 8, 12, 20))), "all, 50 Hz": (-15, 50, dict(outlet=.5, taps=(4, 8, 12, 20))),
}
def dirt():
    """Harmonics 2 to 5 of a tone at the terminals, in dB below it. A low one hears C9, so that stays as it is."""
    for (name, _), y in zip(DIRT.items(), spice.together(lambda l, hz, more: tone(l, hz, settle=5 if hz < 100 else 3, turns=4, fine=200, given={} if hz < 100 else SOON, **more)[0], list(DIRT.values()))):
        h = harmonics(y, 4); print(f"{name}: {float(spice.db(h[0] / DBM)):.2f} dBm,", ", ".join(f"{float(spice.db(x / h[0])):.1f}" for x in h[1:]))
def clip():
    """Out of volts, with nothing limited: dBm out, harmonics 2 and 3, and how far it goes."""
    levels = (-26, -23, -20, -17, -10)
    for l, y in zip(levels, spice.together(lambda l: tone(l, settle=.5, turns=4, fine=200, off=True)[0], [(l,) for l in levels])):
        h = harmonics(y, 4); print(f"{l}: {float(spice.db(h[0] / DBM)):.2f} dBm, {float(spice.db(h[1] / h[0])):.1f} and {float(spice.db(h[2] / h[0])):.1f} dB, {y.max():.2f} and {y.min():.2f} V")
# what happens in the first tenths of a millisecond, and how it lets go after long
EARLY = {"4:1": dict(), "20:1": dict(taps=(20,)), "4:1, ATTACK at a tenth": dict(attack=.1), "all": dict(taps=(4, 8, 12, 20))}
EARLY_US = (20, 40, 60, 100, 200, 500)
LONG = {"20:1": dict(taps=(20,)), "all": dict(taps=(4, 8, 12, 20))}
LONG_MS = (-1, 20, 50, 100, 200, 400)
def early():
    """k after a tone of 4 kHz jumped from -50 to -15 dBm."""
    for name, (t, k) in zip(EARLY, spice.together(lambda more: jump(-50, -15, .02, .001, fine=400, **more), [(m,) for m in EARLY.values()])):
        print(f"{name}: {np.round(np.interp(np.array(EARLY_US) * 1e-6, t, k), 4).tolist()} V")
def long():
    """k after 1.5 s of 4 kHz at -10 dBm fell to -60, with the fastest times: the rectifiers' threshold has followed by then."""
    def one(more):
        net = whole("", **more).replace("Vi in 0 DC 0 ", f"Vi in between SIN(0 {DBM * 10 ** -.5} 4000)\nVj between 0 SIN(0 {DBM * (10 ** -3 - 10 ** -.5)} 4000 1.5)")
        got = spice.run(net, "tran 5u 1.95 1.49 5u", "v(k) v(thr)")
        return [np.interp(1.5 + np.array(LONG_MS) * 1e-3, got[:, 0], got[:, i]) for i in (-2, -1)]
    for name, (k, thr) in zip(LONG, spice.together(one, [(m,) for m in LONG.values()])): print(f"{name}: k {np.round(k, 4).tolist()}, threshold {np.round(thr, 4).tolist()} V")
LOW = {"4:1": dict(), "20:1": dict(taps=(20,)), "all": dict(taps=(4, 8, 12, 20))}
def low():
    """A tone of 20 Hz, limited, with OUTPUT 6 dB down and RELEASE in the middle: dBm and harmonics 2 to 5."""
    for name, y in zip(LOW, spice.together(lambda more: tone(-15, 20, settle=4, turns=4, fine=400, outlet=.5, release=.5, **more)[0], [(m,) for m in LOW.values()])):
        h = harmonics(y, 4); print(f"{name}: {float(spice.db(h[0] / DBM)):.2f} dBm,", ", ".join(f"{float(spice.db(x / h[0])):.1f}" for x in h[1:]))
def held():
    """20 Hz at -10 dBm through the cell while k is held: dBm before OUTPUT, and the second harmonic."""
    def one(k):
        got = spice.run(whole(f"SIN(0 {DBM * 10 ** -.5} 20)", off=True, outlet=.5).replace("C22 k 0 .22u", f"Vk k 0 {k}"), "tran 125u 1.7 1.5 125u", "v(pre)")
        h = harmonics(np.interp(np.linspace(1.5, 1.7, 3200, endpoint=False), got[:, 0], got[:, -1]), 4, 2); return float(spice.db(h[0] / DBM)), float(spice.db(h[1] / h[0]))
    for k, (level, second) in zip((-1.6, -1.3, -.5), spice.together(one, [(-1.6,), (-1.3,), (-.5,)])): print(f"{k}: {level:.2f} dBm, {second:.1f} dB")
def bass():
    """Nothing limited: dB out at low tones, beside 1 kHz."""
    hz = (10, 20, 30, 50, 100); got = spice.run(whole(off=True, outlet=.5), "ac dec 40 5 2000", "vdb(pre) vdb(out)"); at = lambda i, f: np.interp(np.log(f), np.log(got[:, 0]), got[:, i])
    print(hz, "before OUTPUT", np.round(at(1, hz) - at(1, 1000), 2).tolist(), "behind the transformer", np.round(at(2, hz) - at(2, 1000), 2).tolist())
SWITCHES = (("20", "4"), ("4", "20"), ("all", "4"), ("4", "all"), ("20", "all"))
SWITCH_MS = (-10, 2, 6, 10, 20, 50, 100, 200, 400, 800)
def switch():
    """A tone of 1 kHz at -8 dBm while the buttons change within 4 ms: the peaks in 2 ms, in dB against those before."""
    def one(a, b):
        net = whole(f"SIN(0 {DBM * 10 ** -.4} 1000)", taps=(), attack=.5, release=.25, outlet=.2) + "Vgo go 0 PWL(0 0 1 0 1.004 1)\n"
        for n in (4, 8, 12, 20):
            is_, will = n in RATIOS[a], n in RATIOS[b]
            if is_ or will:
                share = "1" if is_ and will else "(1 - v(go))" if is_ else "v(go)"
                for pole, x, y in (("a", f"a{n}", "tapped"), ("d", f"d{n}", "thr")): net += f"Bw{pole}{n} {x} {y} i = v({x}, {y}) * (100 * {share} + 1n)\n"
        got = spice.run(net, "tran 10u 1.81 .98 10u", "v(out)"); t, y = got[:, 0] - 1, abs(got[:, -1])
        top = [spice.db(y[(t >= m / 1e3) & (t < m / 1e3 + .002)].max()) for m in SWITCH_MS]
        return np.round(np.array(top) - top[0], 2).tolist(), float(spice.db(y[t < 0].max() / DBM))
    for (a, b), (line, first) in zip(SWITCHES, spice.together(one, SWITCHES)): print(f"{a} to {b}: {line}, from {first:.2f} dBm")
if __name__ == "__main__":
    for name in sys.argv[1:] or ["rest", "gain"]: globals()[name]()
