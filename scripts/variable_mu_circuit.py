# /// script
# dependencies = ["numpy"]
# ///
"""One channel of the limiter after the Fairchild 670 in ngspice, typed from the maker's drawing A-96039 in its book of December 1959, against what the book prints.
notes/comp-fa59.md says what passes, written before the first run.

  uv run scripts/variable_mu_circuit.py [MILLIAMPERES] rest | straight | curves | times | low | others ...      24 first: the second run
"""
import sys
import numpy as np
import spice
from valve_stages import AX7, BH7, pentode, soft, triode
from variable_mu_valves import POWER, REMOTE, SHARE

# What neither the drawing nor the book says, and why it is so here. All of it was set before any curve was seen.
GIVEN = dict(
    idle=28e-3,      # amperes in each half with ZERO set, by the meter's zero. ZERO's track ends at 27.1, so that is what it gets. 24 was tried and dropped: the note
    tail=-7.,        # volts at C303: the -31 V before the choke L302, by the book's -17 V behind R301, through a choke of 85 ohms, as Sowter has one
    raw=435.,        # the supply ahead of the regulator: 420 to 450 V on the drawing
    bias=-13.75,     # of the 6973: -13 to -14.5 V on the drawing
    t102=(270, 20), t101=(30, 1500), t103=(40, 3000), t104=(200, 25, 50),   # windings' ohms. T102's from 230 V at the plates, on the redrawing; the others are usual ones
    # the transformers' turns, in `channel`: 1:9, 9:1, 1:17 and 4:1 with 9.5:1 are those of Sowter's present-day replacements. The drawing has only pins and colours, and no dots
    track=180e3,     # R115: 180 K three times in the book and 100 K once, and 100 K on the redrawing
    tap=.5,          # where R115's fixed tap is: nowhere given
    across=180.,     # R101 and R102: 180 in the book, 150 on the redrawing
)
# time constants: what hangs between the control line (c) and ZERO's wiper (z), beside R137 and C109
TIMES = {1: "R141 c z 68k", 2: "R138 c z 470k", 3: "C113 c z 2u", 4: "C113 c z 2u\nC111 c z 4u", 5: "C113 c z 2u\nR139 c m5 100k\nC110 m5 z 8u", 6: "R140 c m6 100k\nC112 m6 z 20u\nR139 c m5 100k\nC110 m5 z 8u"}

def ideal(name, henries, *windings):
    """A transformer without leakage: (top, bottom, turns, ohms) for each winding, and the iron's henries for one turn."""
    out = f"L{name} {name}m 0 {henries}\nR{name} {name}m 0 1e7\n"
    for i, (top, bottom, turns, ohms) in enumerate(windings):
        out += f"R{name}{i} {top} {name}{i}a {ohms}\nE{name}{i} {name}{i}a {name}{i}b {name}m 0 {turns}\nV{name}{i} {name}{i}b {bottom} 0\nF{name}{i} 0 {name}m V{name}{i} {turns}\n"
    return out
def remote(name, p, g, k, times):
    amps = "+".join(f"{times * a}*{soft(f'v({g},{k})+v({p},{k})/{mu}+({more})', volts)}^{power}" for a, mu, volts, more, power in REMOTE)
    return f"B{name} {p} {k} I={amps}\nBg{name} {g} {k} I={times / 1000}*{soft(f'v({g},{k})', .1)}\nCa{name} {g} {p} {1.2 * times}p\nCb{name} {g} {k} {2 * times}p\n"
def power(name, p, g, s, k):
    # the plate takes less within 30 V of the cathode: how is assumed
    return pentode(name, p, g, s, k, (POWER[0] * (1 - SHARE), *POWER[1:]), share=SHARE / (1 - SHARE), knee=(5e-3, 30, 4)) + f"Ca{name} {g} {p} .5p\nCb{name} {g} {k} 8p\n"
def half(d): return max(d, 1e-5)
def track(name, hot, wiper, at, g):
    """AC THRESHOLD: `at` from 0, all the way down, to 1. R113 hangs on the fixed tap."""
    tap, whole = g["tap"], g["track"]
    if at >= tap: return f"R{name}1 {hot} {wiper} {whole * (1 - at) + 1}\nR{name}2 {wiper} {name}t {whole * (at - tap) + 1}\nR{name}3 {name}t 0 {whole * tap}\nR{name}4 {name}t 0 24k\n"
    return f"R{name}1 {hot} {name}t {whole * (1 - tap)}\nR{name}2 {name}t {wiper} {whole * (tap - at) + 1}\nR{name}3 {wiper} 0 {whole * at + 1}\nR{name}4 {name}t 0 24k\n"

def channel(source, ac=1., dc=1., loss=10., position=1, quick=True, zero=0., **other):
    """`source`: the generator's own volts, ahead of its 600 ohms. `loss`: the input attenuator in dB. `dc` from 0, all the way down, to 1. `quick`: two supply capacitors small, so
    that a slow supply has settled at each level; `False` for times."""
    g = GIVEN | other
    k = 10 ** (max(loss, .01) / 20)
    return f"""* one channel of the 670
Bi s 0 V={source}
Ri s i1 600
Rp1 i1 i2 {600 * (k - 1) / (k + 1) + .001}
Rp2 i2 i3 {600 * (k - 1) / (k + 1) + .001}
Rp3 i2 0 {600 * 2 * k / (k * k - 1)}
R101 i3 im {g['across']}
R102 im 0 {g['across']}
{ideal('t1', 3, ('i3', 'im', 1, g['t101'][0]), ('im', '0', 1, g['t101'][0]), ('ga', 'c', 9, g['t101'][1]), ('c', 'gb', 9, g['t101'][1]))}C114 ga gb 20p
{remote('1', 'pa', 'ga', 'ka', 4)}{remote('2', 'pb', 'gb', 'kb', 4)}R103 ka ba 680
R104 kb bb 680
Rb1 ba 0 50
Rb2 bb 0 50
Rb3 ba tail 50
Rb4 bb tail 50
Vt tail 0 {g['tail']}
C101 ka kb 8u
Vb b 0 240
R111 b bm 33
R107 bm ta 30
R108 bm tb 30
{ideal('t2', 2, ('pb', 'tb', 9, g['t102'][0]), ('ta', 'pa', 9, g['t102'][0]), ('o', 'oc', 1, g['t102'][1]), ('oc', 'on', 1, g['t102'][1]))}Ron on 0 1m
Rl o on 600
R145 o q1 150
R146 oc q2 150
R149 q1 q2 680
R147 oc q3 150
R148 on q4 150
R150 q3 q4 680
{ideal('t3', 3, ('q1', 'q2', 1, g['t103'][0]), ('q3', 'q4', 1, g['t103'][0]), ('ha', '0', 17, g['t103'][1]), ('0', 'hb', 17, g['t103'][1]))}{track('u', 'ha', 'wa', ac, g)}{track('w', 'hb', 'wb', ac, g)}R116 b dw 270k
R117a dw 0 {1e5 * (1 - dc) + 1}
R117b dw kk {1e5 * dc + 1}
R118 b kk 1meg
R119 kk 0 18k
{triode('5a', 'pc', 'wa', 'kk', AX7)}{triode('5b', 'pd', 'wb', 'kk', AX7)}C5a pc wa 1.7p
C5b pd wb 1.7p
R120 b pc 100k
R121 b pd 100k
C103 pc gc .05u
C104 pd gd .05u
R122 gc 0 1meg
R123 gd 0 1meg
{triode('6a', 'pe', 'gc', 'ke', BH7, ohms=1000)}{triode('6b', 'pf', 'gd', 'kf', BH7, ohms=1000)}C6a pe gc 2.6p
C6b pf gd 2.6p
Vr raw 0 {g['raw']}
R126 raw pe 100k
R127 raw pf 100k
R124 ke 0 1k
R125 kf 0 1k
C107 pe ge .1u
C108 pf gf .1u
R130 ge bias 150k
R131 gf bias 150k
RB bias bb0 7.3k
Vbias bb0 0 {g['bias']}
C308 bias 0 {'1u' if quick else '25u'}
{power('7', 'pg', 'ge', 'sa', '0')}{power('8', 'ph', 'gf', 'sb', '0')}C105 pg r143 20p
R143 r143 ge 47k
C106 ph r144 20p
R144 r144 gf 47k
R315 b scr 27k
R316 scr 0 100k
C307 scr 0 {'1u' if quick else '60u'}
R132 scr sa 560
R133 scr sb 560
{ideal('t4', 3.75, ('pg', 'raw', 2, g['t104'][0]), ('raw', 'ph', 2, g['t104'][0]), ('da', 'db', 1, g['t104'][1]), ('fa', 'fb', 4 / 9.5, g['t104'][2]))}R128 fa ke 2.7k
R129 fb kf 2.7k
R134 fa 0 560
R135 fb 0 560
R136 da db 3.9k
Rda da 0 10meg
Da da z rect
Db db z rect
Dc c da rect
Dd c db rect
.model rect d(IS=1e-9 N=1.8 RS=.1 CJO=20p)
R137 c z 220k
C109 c z 2u
{TIMES[position]}
R142 z zz 600
Vz zz 0 {zero}
C115 z 0 .1u
.options reltol=1e-4 method=gear
"""
def dbm(volts): return spice.db(np.asarray(volts) / .7746)
def volts(level): return .7746 * 2 ** .5 * 10 ** (np.asarray(level) / 20)

def zero_for(**other):
    """ZERO's volts for the wanted current without a signal: at most its top end, 0 V."""
    want, lo, hi = (GIVEN | other)["idle"], -17., 0.
    amps = lambda z: spice.run(channel("0", zero=z, **other), "op", "i(vt20)")[0][-1]
    if abs(amps(0.)) < want: return 0.
    for _ in range(9):
        at = (lo + hi) / 2
        lo, hi = (lo, at) if abs(amps(at)) > want else (at, hi)
    return hi
STEP = .06
def stairs(levels, **how):
    """The output and the control voltage at each of some rising input levels, a tone of 1 kHz."""
    edge = 2e-3
    points = [f"0 {volts(levels[0])}"]
    for i, l in enumerate(levels[1:], 1): points.append(f"{i * STEP} {volts(levels[i - 1])} {i * STEP + edge} {volts(l)}")
    net = channel("2*v(env)*sin(6283.185307*time)", **how) + f"Venv env 0 PWL({' '.join(points)})\n"
    end = len(levels) * STEP
    got = spice.run(net, f"tran 5u {end} 0 10u", "v(o) v(c,z) v(pa) v(scr)")
    t, rows = got[:, 0], []
    for i in range(len(levels)):
        u = (i + 1) * STEP - 10e-3 + np.arange(5000) * 2e-6
        y = np.interp(u, t, got[:, 1])
        h = [spice.part(y, 1000 * n, 5e5) for n in range(1, 8)]
        rows.append((dbm(h[0] / 2 ** .5), np.interp(u, t, got[:, 2]).mean(), 100 * np.hypot.reduce(h[1:]) / h[0]))
    return np.array(rows)

def rest(**other):
    z = zero_for(**other)
    got = spice.run(channel("0", zero=z, **other), "op", "i(vt20) v(pa) v(ka) v(kk) v(pc) v(pe) v(ke) v(scr) i(vt40)")[0]
    print("ZERO at", round(z, 2), "V; amperes in half, volts at plate, cathode, 12AX7 cathodes, its plate, 12BH7 plate, cathode, screens, 6973 amperes\n ", np.round(got[-9:], 4))
    return z
# read off the book's chart "Input vs. output curves", December 1959: dBm in, dBm out
CHART = {2: {0: -1.2, 5: 2.5, 10: 5.9, 15: 8.4, 20: 10., 25: 10.9}, 3: {5: 3.1, 10: 4.4, 15: 5.2, 20: 5.9, 25: 6.}, 4: {-5: -8.2, 0: -5.45, 5: -3.3, 10: -1.6, 15: -.5, 20: 0., 25: 0.}, 5: {10: 9.0, 15: 9.8, 20: 10., 25: 10.}}
def straight(**other):
    """Curve 1, through the attenuator as on the chart."""
    z = zero_for(**other)
    gain = stairs([-10], ac=0., loss=0., zero=z, **other)[0, 0] + 10
    x = [0, 5, 10, 15, 18, 20, 25]
    got = stairs(x, ac=0., loss=gain + .45, zero=z, **other)
    off = got[:, 0] - got[0, 0] - x
    print(f"B1 gain without limiting {gain:.2f} dB, {'passes' if 6 <= gain <= 11 else 'FAILS'}\nB2 in {x}\n   off a straight line {np.round(off, 2)}, {'passes' if abs(off[:6]).max() < .3 else 'FAILS'} up to 20\n   distortion % {np.round(got[:, 2], 2)}", flush=True)
def times():
    """D and E, with the knobs where curve 3 has them."""
    z = zero_for()
    loss = stairs([-10], ac=0., loss=0., zero=z)[0, 0] + 10.45
    lo, hi = .3, .9
    for _ in range(6):
        dc = (lo + hi) / 2
        lo, hi = (dc, hi) if stairs([0, 10], loss=loss, zero=z, dc=dc)[1, 0] > CHART[3][10] else (lo, dc)
    print(f"ZERO at {z:.2f} V, attenuator {loss:.2f} dB, DC THRESHOLD {dc:.3f}")
    k = np.array([0, 2, 4, 6, 8, 12, 16, 20, 25, 30, 36, 42, 50, 58, 66, 74.])
    gain = spice.db([spice.run(channel("0", zero=z - v, ac=0., loss=loss).replace("Bi s 0 V=0", "Vi s 0 DC 0 AC 1"), "ac lin 1 1000 1000", "vm(o)")[0][1] for v in k])
    turned = gain[0] - gain
    print("control volts", k, "\nturn it down by", np.round(turned, 1), "dB")
    ten, one = np.interp([10, 1], turned, k)
    print(f"10 dB of limiting: {ten:.1f} V (the redrawing says 38); 1 dB: {one:.1f} V")
    for position, want in ((1, .2), (3, .4)):
        # a jump of a 10 kHz tone from -10 dBm to where 10 dB of limiting is
        net = channel(f"2*(time<1m ? {volts(-10)} : {volts(15.2)})*sin(62831.85307*time)", position=position, zero=z, loss=loss, dc=dc, quick=False)
        got = spice.run(net, "tran 1u 21m 0 1u", "v(z,c)")
        t, v = got[:, 0], got[:, 1]
        end = v[t > 20e-3].mean()
        took = 1e3 * (t[np.argmax(v > .63 * end)] - 1e-3)
        print(f"D position {position}: {took:.2f} ms to 63 % of {end:.1f} V; the book {want}; {'passes' if want / 2 <= took <= 2 * want else 'FAILS'}", flush=True)
    # the same for a small jump, 1 dB more where it limits already: the time constant, without what the valves can give at most
    for position in (1, 3, 4):
        net = channel(f"2*(time<25m ? {volts(14.2)} : {volts(15.2)})*sin(62831.85307*time)", position=position, zero=z, loss=loss, dc=dc, quick=False)
        got = spice.run(net, "tran 1u 40m 15m 1u", "v(z,c)")
        t, v = got[:, 0], got[:, 1]
        a, b = v[(t > 24e-3) & (t < 25e-3)].mean(), v[t > 39e-3].mean()
        print(f"  position {position}, 1 dB more: {1e3 * (t[np.argmax((t > 25e-3) & (v > a + .63 * (b - a)))] - 25e-3):.2f} ms from {a:.1f} to {b:.1f} V", flush=True)
    for position, want, held in ((1, .3, 60), (2, .8, 60), (3, 2, 60), (4, 5, 60), (5, 2, .02), (6, .3, .02), (5, 10, 60), (6, 10, 2), (6, 25, 60)):
        # the control amplifier gives nothing once the sound is soft: what is left is what hangs on the line. Before, it is held there so many seconds
        net = f"* release\nVh h 0 PWL(0 {ten} {held} {ten} {held * 1.0001} -100)\nDh h c ideal\n.model ideal d(IS=1e-9 N=.01)\nR137 c 0 220k\nC109 c 0 2u\n" + TIMES[position].replace(" z ", " 0 ")
        net += "\n.ic v(c)=0 v(m5)=0 v(m6)=0\n" if position > 4 else "\n"
        got = spice.run(net, f"tran {min(held, 1) / 100} {held + 60} uic", "v(c)")
        t, v = got[:, 0] - held * 1.0001, got[:, 1]
        after = t > 0
        took = t[after][np.argmax(v[after] < one)]
        print(f"E position {position}, held {held} s: {took:.2f} s; the book {want}; {('passes' if abs(took / want - 1) < .3 else 'FAILS') if position < 5 or held == .02 else 'no part of the pass'}", flush=True)
def curves(**other):
    z = zero_for(**other)
    gain = stairs([-10], ac=0., loss=0., zero=z, **other)[0, 0] + 10
    loss = gain + .45   # curve 1 lies so much under a gain of one
    for curve, chart in CHART.items():
        free, fixed = ("ac", dict(dc=1.)) if curve == 2 else ("dc", dict(ac=1.))
        lo, hi = 0., 1.
        for _ in range(7):
            at = (lo + hi) / 2
            out = stairs([0, 10], loss=loss, zero=z, **fixed, **{free: at}, **other)[1, 0]
            lo, hi = (at, hi) if out > chart[10] else (lo, at)
        knob = (lo + hi) / 2
        x = sorted(chart)
        got = stairs(x, loss=loss, zero=z, **fixed, **{free: knob}, **other)
        off = got[:, 0] - [chart[i] for i in x]
        print(f"curve {curve}: {free} at {knob:.3f}; in {x}\n   out {np.round(got[:, 0], 2)}\n   off {np.round(off, 2)}  {'passes' if abs(off).max() < 1 else 'FAILS'}\n   control V {np.round(got[:, 1], 1)}\n   distortion % {np.round(got[:, 2], 2)}", flush=True)

def others():
    """What hangs on each thing that had to be assumed: gain, and how far curves 2 and 3 are off at worst, each knob set again at 10 dBm in."""
    for name, other in {"as assumed": {}, "R115 of 100 k": dict(track=100e3), "its tap at a quarter": dict(tap=.25), "at three quarters": dict(tap=.75), "R101 of 150": dict(across=150.), "24 mA in a half": dict(idle=24e-3),
                        "C303 at -12 V": dict(tail=-12.), "windings of twice the ohms": dict(t102=(540, 40), t103=(80, 6000), t104=(400, 50, 100))}.items():
        z = zero_for(**other)
        gain = stairs([-10], ac=0., loss=0., zero=z, **other)[0, 0] + 10
        said = []
        for curve, free, fixed, start in ((2, "ac", dict(dc=1.), .36), (3, "dc", dict(ac=1.), .6)):
            chart, a, b = CHART[curve], start - .05, start + .05
            miss = lambda at: stairs([0, 10], loss=gain + .45, zero=z, **fixed, **{free: at}, **other)[1, 0] - chart[10]
            ya, yb = miss(a), miss(b)
            for _ in range(2):
                c = min(max(b - yb * (b - a) / (yb - ya), 0.), 1.)
                a, ya, b, yb = b, yb, c, miss(c)
                if abs(yb) < .05: break
            off = stairs(sorted(chart), loss=gain + .45, zero=z, **fixed, **{free: b}, **other)[:, 0] - [chart[x] for x in sorted(chart)]
            said.append(f"curve {curve} {free} {b:.2f} off {np.round(off, 1)}")
        print(f"{name:27} gain {gain:5.2f}; " + "; ".join(said), flush=True)
def charge():
    """How fast the line can be charged: into an empty C109, by a tone that drives the control amplifier as hard as it goes."""
    z = zero_for()
    for level in (15.2, 25, 35):
        got = spice.run(channel(f"2*(time<1m ? 0 : {volts(level)})*sin(62831.85307*time)", zero=z, loss=11.53 + .5, dc=.598, quick=False), "tran 1u 5m 0 1u", "v(z,c)")
        t, v = got[:, 0], got[:, 1]
        print(f"a jump to {level} dBm: after 0.2, 0.4, 1 and 2 ms", np.round(np.interp([1.2e-3, 1.4e-3, 2e-3, 3e-3], t, v), 1), "V")
def second():
    """Curve 2 with DC THRESHOLD a little under its end."""
    z = zero_for()
    for dc in (1., .95, .9, .8):
        a, b = .36, .45
        miss = lambda at: stairs([0, 10], loss=12.1, zero=z, dc=dc, ac=at)[1, 0] - 5.9
        ya, yb = miss(a), miss(b)
        for _ in range(3):
            c = min(max(b - yb * (b - a) / (yb - ya), 0.), 1.); a, ya, b, yb = b, yb, c, miss(c)
            if abs(yb) < .05: break
        x = sorted(CHART[2]); off = stairs(x, loss=12.1, zero=z, dc=dc, ac=b)[:, 0] - [CHART[2][i] for i in x]
        print(f"DC at {dc}: AC at {b:.2f}, off {np.round(off, 2)}", flush=True)

def low():
    """Low tones, limited and not: level, and the second to fifth harmonics in dB below the tone."""
    z = zero_for()
    for hz, level, ac in ((40, 15, 1.), (40, 20, 0.), (100, 15, 1.)):
        end = .4
        got = spice.run(channel(f"2*{volts(level)}*sin({2 * np.pi * hz}*time)", zero=z, loss=12.1, dc=.598, ac=ac), f"tran 10u {end} 0 20u", "v(o) v(c,z)")
        u = end - .1 + np.arange(50000) * 2e-6
        y = np.interp(u, got[:, 0], got[:, 1])
        h = [spice.part(y, hz * n, 5e5) for n in range(1, 6)]
        print(f"{hz} Hz at {level} dBm, AC {ac}: {dbm(h[0] / 2 ** .5):.2f} dBm, harmonics {np.round(spice.db(np.array(h[1:]) / h[0]), 1)}, control {np.interp(u, got[:, 0], got[:, 2]).mean():.2f} V", flush=True)

if __name__ == "__main__":
    names = sys.argv[1:]
    if names and names[0].isdigit(): GIVEN["idle"] = int(names.pop(0)) * 1e-3
    for x in names or ["rest", "curves"]: globals()[x]()
