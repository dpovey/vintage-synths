# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""The Mini Pops 7's voices in ngspice, from a netlist typed from Korg's sheet by itself, before the plug-in's lists were looked at. notes/drum-k66.md has the sources and what was left open.

  uv run scripts/drumk66_circuits.py [voice ...]          the drawing in ngspice beside the plug-in's own code, at the preamplifier's output; without a name: all
  uv run scripts/drumk66_circuits.py drawing [voice ...]  the drawing alone: pitch, loudness, and how long it rings
  uv run scripts/drumk66_circuits.py pitches              where each coil rings, for the pitches that the sheet prints
  uv run scripts/drumk66_circuits.py parts                the plug-in's lists beside this netlist, part by part
  uv run scripts/drumk66_circuits.py coils                the bass drum beside the sheet's own sketch of it, for several losses of the coil
  uv run scripts/drumk66_circuits.py rails                the supplies with the whole machine on them
  uv run scripts/drumk66_circuits.py bus                  what a small current into the bus and its two filters gives at the preamplifier, at six pitches
  uv run scripts/drumk66_circuits.py numbers              ngspice's volts for the tests, into plugins/drumk66/src/kit/ngspice.txt

  uv run scripts/drumk66_circuits.py recording FOLDER     the plug-in's own voices beside one unit's, recorded: notes/drum-k66.md says where those are

Noise is a tone here, for two noises can't be compared, but with a recording it is the plug-in's own.
"""
# The sheet numbers no part, so these names are this script's. Coils have their wire's resistance behind them, which the sheet doesn't give: {ohms a henry}, or this share of that
WIRE = {"d": .5, "m": .25}
GATE = """Rg{v} {v}t 0 100k
C1{v} {v}t {v}1 22n
R1{v} {v}1 {v}b 33k
R2{v} {s} {v}b 220k
R3{v} {s} {v}c 10k
Q1{v} {v}c {v}b 0 q828
D1{v} {v}c {v}h dsg
"""
def gate(v, s="v15"): return GATE.format(v=v, s=s)
def coil(name, a, b, henries): return f"L{name} {a} {name}_w {henries}\nRw{name} {name}_w {b} {{{henries}*ohms{f"*{WIRE[name]}" if name in WIRE else ""}}}\n"
# 250 mH on a laminated core: for its sheets a chain of coils with a resistor each, of 8/pi^2 of it, a ninth of that, a 25th..., here as two that come to the same within 0.4 dB
def laminated(name, a, b): return f"L{name} {a} {name}_k 203m\nRk{name} {a} {name}_k {{core}}\nL{name}2 {name}_k {name}_w 47m\nRk{name}2 {name}_k {name}_w {{1.9*core}}\nRw{name} {name}_w {b} {{.25*ohms}}\n"
BLOCKS = {
"cy1": gate("y") + """C2y yh 0 33n
R5y yh yk 2.2meg
C5y yh yk 15n
R6y yk yg 820k
C3y yg hiss 33n
Q2y yo yg tge q828
R7y yv yo 2.2k
Ry v15 yv {trim*5k+10}
C4y yo yp 3.3n
R8y yp tank 33k
""",
"cy2": gate("z") + """C2z zh 0 18n
R5z zh zg 2.2meg
C3z zg hiss 22n
Q2z zo zg tge q828
R7z zv zo 2.2k
Rz v15 zv {trim*5k+10}
C4z zo zp 3.3n
R8z zp tank 47k
""",
"tank": coil("t", "tank", "0", "100m") + """Ct tank 0 6.8n
Rt1 tank 0 22k
Rt2 tank ct 47k
""",
"hh": gate("i") + """Ri ic 0 {trim*50k+10}
C2i ih 0 4.7n
R5i ih ik 820k
C5i ik 0 6.8n
R6i ik ig 820k
R9i ig 0 2.2meg
C3i ig hiss 10n
Q2i io ig tge q828
R7i v15 io 6.8k
C6i v15 io 3.3n
C4i io ip 1n
R8i ip ct 330k
""" + coil("i", "v15", "io", "100m"),
"sd1": gate("r") + """Rr rc 0 {trim*50k+10}
C2r rh 0 33n
R5r rh rk 820k
C5r rh rk 10n
R6r rk rg 820k
C3r rg hiss 4.7n
Q2r ro rg tge q828
C6r v15 ro 10n
C4r ro rp 4.7n
R8r rp bus 680k
""" + laminated("r", "v15", "ro"),
"sd2": gate("s") + """Rs sc 0 {trim*50k+10}
C2s sh 0 10n
R5s sh sk 2.2meg
C5s sh sk 15n
R6s sk sg 2.2meg
C3s sg hiss 6.8n
Q2s so sg tge q828
C6s v15 so 10n
C4s so sp 4.7n
R8s sp bus 470k
""" + laminated("s", "v15", "so"),
"tam": gate("j") + """Rj jc 0 {trim*50k+10}
C2j jh 0 6.8n
R5j jh jg 2.2meg
C3j jg hiss 10n
Q2j jo jg tge q828
R7j v15 jo 100k
C4j jo jt 1n
C5j jt v15 10n
C6j jt je 4.7n
C7j je v15 4.7n
Q3j v15 jt je q828
R9j je 0 47k
C8j je tamout 10n
""" + coil("j", "v15", "jt", "100m"),
"quijada": gate("q", "vr") + """Ra1 vr q1c 68k
Qa1 q1c q1b 0 q828
Ra2 vr qv {trim*500k+10}
Ra3 qv q2b 100k
Ca1 q1c q2b 47n
Ra4 vr q1b 220k
Ca2 q2c q1b 1u
Ra5 vr q2c 68k
Qa2 q2c q2b 0 q828
Ra6 q2c qp 100k
Ra7a qp qw {(1-tone)*100k+10}
Ra7b qw 0 {tone*100k+10}
Cq3 qw qg 22n
C2q qh 0 15n
R5q qh qg 2.2meg
Q2q qo qg tge q828
R7q vr qo 100k
C4q qo qt 2.2n
C5q qt 0 10n
C6q qt quiout 3.3n
""" + coil("q", "qt", "0", "300m"),
# its pulse from the clock's board: two diodes of an OR, of which one is open, a transistor and its 4.7k
"guiro": """Ru1 vr um 22k
Ru2 um 0 15k
Ru3 um uv {trim*500k+10}
Ru4 uv ue 470k
Cu1 ue 0 22n
Q1u ul upin ue q564
Q2u upin ul 0 q828
Cu2 ue ut 4.7n
Ru5 ut 0 10k
Cu3 ut 0 10n
Cu4 ut guiout 2.2n
Ru6 vpg uo 68k
Du1 uo guit dsg
Du2 uo ub dsg
Cu5 ub pge 10n
Ru7 ub pge 10k
Q3u uc ub pge q828
Ru8 uc upin 4.7k
Ru9 upin vpg 22k
""" + coil("u", "ut", "0", "100m"),
"cowbell": """C1b bt 0 3.3n
R1b bt b1 4.7k
R2b b1 0 470k
D1b b2 b1 dsg
C2b b2 0 15n
R3b b2 0 1meg
C3b b2 b3 6.8n
C4b b3 v13 330n
C5b b3 b4 15n
C6b b4 v13 15n
R4b b4 b5 6.8k
Q1b v13 b3 b5 q828
R5b b5 0 10k
C7b b5 b6 4.7u
R6b b6 bus 82k
C8b b2 b7 3.3n
C9b b7 0 6.8n
Cb1 b7 b8 3.3n
Cb2 b8 0 3.3n
Rb1 b8 bus 68k
""" + coil("b", "b3", "v13", "100m") + coil("bh", "b7", "0", "100m"),
"conga": """C1o ot 0 3.3n
R1o ot o1 10k
R2o o1 0 470k
D1o o2 o1 dsg
C2o o2 0 15n
R3o o2 0 1meg
C3o o2 o3 4.7n
C4o o3 v13 150n
C5o o3 o4 22n
C6o o4 v13 22n
R4o o4 o5 47k
Q1o v13 o3 o5 q828
R5o o5 0 10k
C7o o5 o6 4.7u
R6o o6 bus 100k
""" + coil("o", "o3", "v13", "4"),
"small": """C1m mt 0 3.3n
R1m mt m1 10k
R2m m1 0 470k
D1m m2 m1 dsg
C2m m2 0 4.7n
R3m m2 0 1meg
C3m m2 m3 1.5n
C4m m3 0 15n
C5m m3 m4 1.5n
R4m m4 bus 330k
""" + coil("m", "m3", "0", "4"),
"large": """C1l lt 0 3.3n
R1l lt l1 10k
R2l l1 0 470k
D1l l2 l1 dsg
C2l l2 0 10n
R3l l2 0 1meg
C3l l2 l3 3.3n
C4l l3 0 33n
R5l l3 0 820k
C5l l3 l4 3.3n
C6l l4 0 10n
R4l l4 bus 82k
""" + coil("l", "l3", "0", "4"),
"claves": """C1c clt 0 3.3n
R1c clt c1 10k
R2c c1 0 470k
D1c c2 c1 dsg
C2c c2 0 6.8n
R3c c2 0 1meg
C3c c2 c3 4.7n
C4c c3 0 47n
C5c c3 c4 4.7n
C6c c4 0 4.7n
R4c c4 bus 33k
""" + coil("c", "c3", "0", "100m"),
"rim": """R1k kt k1 47k
R2k k1 0 33k
D1k k2 k1 dsg
R3k k2 0 1meg
C3k k2 k3 1.5n
C4k k3 0 1n
R5k k3 0 330k
C5k k3 k4 2.2n
C6k k4 0 3.3n
R4k k4 bus 47k
""" + coil("k", "k3", "0", "4"),
"bass": """R0d dt 0 100k
C1d d1 dt 1u
R1d d1 db 15k
R2d vr db 220k
R3d vr dc 4.7k
Q1d dc db 0 q828
D1d dc dh dsg
C2d dh 0 100n
R4d dh d3 47k
C3d d3 0 1.5u
R5d d3 d4 47k
C4d d4 0 10n
R6d d4 bass 15k
""" + coil("d", "d3", "0", "4"),
"hiss": """Rn1 vtg ne 820k
Cn1 ne nb 47n
Rn2 nc nb 1.5meg
Qn2 nc nb nf q828
Rn3 nf 0 470
Rn4a nu nw {(1-noise)*10k+10}
Rn4b nw nc {noise*10k+10}
Rn5 vtg nu 4.7k
Cn2 nu 0 100u
Rn6 nw nx 1k
Qn3 vtg nx hiss q828
Rn7 hiss 0 10k
""",
"pre": """Rp1a bus pw {(1-gain)*10k+10}
Rp1b pw 0 {gain*10k+10}
Cp1 pw p1 100n
Rp2 p1 pv 470k
Qp1 pc p1 pe q644
Rp3 p10 pc 47k
Cp2 p10 0 47u
Rp4 p15 p10 33k
Cp3 p15 0 100u
Rp5 vtg p15 3.3k
Rp6 pe 0 1k
Qp2 pd pc pf q644
Rp7 p15 pd 10k
Rp8 pf pv 100
Rp9 pv 0 1.5k
Cp4 pv 0 10u
Cp5 pd pg 4.7u
Rp10 pg pe 180k
Cp6 pd out 4.7u
""",
# BALANCE in the middle, the three volumes up, VOLUME up, and the two jacks
"knobs": """Rk1a ct bus {(1-balance)*50k+10}
Rk1b bus bass {balance*50k+10}
Rk2a quiout qx {(1-up)*50k+10}
Rk2b qx 0 {up*50k+10}
Rk3 qx bus 33k
Rk4a guiout ux {(1-up)*50k+10}
Rk4b ux 0 {up*50k+10}
Rk5 ux bus 68k
Rk6a tamout jx {(1-up)*50k+10}
Rk6b jx 0 {up*50k+10}
Rk7 jx bus 100k
Rk8a out high {(1-up)*50k+10}
Rk8b high 0 {up*50k+10}
Rk9 high low 47k
Rk10 low 0 4.7k
""",
# its supplies as the machine loads them. One voice alone would leave them some 3 V higher, so they are held at the volts that the sheet prints (`rails` has what they are with everything on them)
"supply": """Vtg vtg 0 19
Vs1 v15 0 15
Vs2 v13 0 13.5
Vs3 vr 0 13.5
Rs2 v15 tge 10k
Ds1 tge ts dsg
Ds2 ts 0 dsg
Vpg vpg 0 15
Vpge pge 0 0.6
""",
"filters": """Vtg vtg 0 19
Rs1 vtg v15 330
Cs1 v15 0 220u
Rs2 v15 tge 10k
Ds1 tge ts dsg
Ds2 ts 0 dsg
Rs3 vtg v13 2.2k
Cs2 v13 0 100u
Rs4 vtg vr 1k
Cs3 vr 0 100u
Vpg vpg 0 15
Vpge pge 0 0.6
""",
}

import re, sys
import numpy as np
import spice

RATE, T0, LENGTH = 192_000, .05, .005   # ours, samples a second; when the stroke comes in ngspice; how long its flip-flop stays down
MODELS = """.model q828 npn(IS=1e-14 BF=250 BR=4 VAF=100 CJE=10p CJC=4p TF=0.5n)
.model q644 npn(IS=1e-14 BF=250 BR=4 VAF=100 CJE=10p CJC=4p TF=0.5n)
.model q564 pnp(IS=1e-14 BF=120 BR=4 VAF=100 CJE=10p CJC=5p TF=0.5n)
.model dsg d(IS=2.5n N=1.75 RS=0.6 CJO=3p TT=4n)
"""
# the same without what a small transistor has inside, for what that makes
PLAIN = re.sub(r" (VAF|CJE|CJC|TF|RS|CJO|TT)=[\w.]+", "", MODELS)
# what the plug-in assumes of every coil: notes/drum-k66.md
OHMS_A_HENRY, CORE = 100, 2000
TRIMS = dict(ohms=OHMS_A_HENRY, core=CORE, trim=.5, tone=.5, noise=.5, gain=.1, balance=.5, up=1)
# in the plug-in's order of drums: the blocks, the trigger's net, and the hertz of the tone in place of the hiss
VOICES = {
    "bass": (["bass"], "dt", None), "snare1": (["sd1"], "rt", 3e3), "snare2": (["sd2"], "st", 3e3), "rim": (["rim"], "kt", None), "hat": (["hh"], "it", 8e3),
    "cymbal1": (["cy1", "tank"], "yt", 6e3), "cymbal2": (["cy2", "tank"], "zt", 6e3), "cowbell": (["cowbell"], "bt", None), "conga": (["conga"], "ot", None),
    "large": (["large"], "lt", None), "small": (["small"], "mt", None), "claves": (["claves"], "clt", None),
    "quijada": (["quijada"], "qt_", None), "guiro": (["guiro"], "guit", None), "tambourine": (["tam"], "jt_", 4600),
}
VOLTS = .1   # of that tone, at the noise amplifier's output

# what a silent voice still hangs on the bus, by the names of its parts here; an emitter that drives it is 100 ohms to ground
TAILS = {
    "conga": "C7o R6o", "cowbell": "C7b R6b C9b Cb1 Cb2 Rb1 Lbh Rwbh", "small": "C4m C5m R4m Lm Rwm", "large": "C4l R5l C5l C6l R4l Ll Rwl", "claves": "C4c C5c C6c R4c Lc Rwc", "rim": "C4k R5k C5k C6k R4k Lk Rwk",
    "sd1": "C6r C4r R8r Lr Rkr Lr2 Rkr2 Rwr", "sd2": "C6s C4s R8s Ls Rks Ls2 Rks2 Rws", "hh": "R7i C6i C4i R8i Li Rwi", "cy1": "R7y Ry C4y R8y", "cy2": "R7z Rz C4z R8z", "tam": "C8j", "quijada": "C5q C6q Lq Rwq", "guiro": "Ru5 Cu3 Cu4 Lu Rwu",
    "bass": "C3d R5d C4d R6d Ld Rwd",
}
EMITTERS = {"conga": "o5", "cowbell": "b5", "tam": "je"}
def tail(name):
    kept = [l for l in block(name).splitlines() if l.split()[0] in TAILS[name].split()]
    return "\n".join(kept + [f"Rx{n} {e} 0 100" for n, e in EMITTERS.items() if n == name]) + "\n"

def block(name):
    # a gate's trigger has the letter and t, which the tambourine's and the quijada's coils have too
    text = BLOCKS[name]
    return re.sub(r"^(Rg|C1)([jq]) \w+", r"\1\2 \2t_", text, flags=re.M)
def net(names, strokes=(), source=None, models=MODELS, **trims):
    """These voices on their bus with all the rest of the machine behind them. `strokes`: nets that are struck, with the seconds after T0. `source`: what `hiss` is."""
    t = {**TRIMS, **trims}; start = t.pop("start", T0)
    blocks = [b for n in names for b in VOICES[n][0]]
    blocks = list(dict.fromkeys(blocks))
    drive = ""
    for i, n in enumerate(names):
        pin = VOICES[n][1]
        at = dict(strokes).get(n)
        if n == "guiro":
            drive += f"Vt{i} {pin} 0 " + ("0.2\n" if at is None else f"PULSE(0.2 15 {start + at} 5u 5u {t.get('length', .1)})\n")
            continue
        # both transistors that swing could stay on for ever, which is where ngspice begins. A real one is set off as its supply comes up
        if n == "quijada": drive += "Ikick q2b 0 PULSE(0 1m 1m 10u 10u 300u)\n"
        # a row of the matrix: a flip-flop, 0.068, 33k and a diode
        drive += f"Vt{i} f{i} 0 " + ("15\n" if at is None else f"PULSE(15 0.2 {start + at} 5u 5u {t.get('length', LENGTH)})\n")
        drive += f"Cr{i} f{i} w{i} 68n\nRr{i} w{i} 0 33k\nDr{i} {pin} w{i} dsg\n"
    used = "\n".join(block(b) for b in blocks)
    text = used + "\n" + BLOCKS["pre"] + BLOCKS["knobs"] + BLOCKS[t.pop("supply", "supply")]
    if "tank" not in blocks: text += BLOCKS["tank"]
    ends = "".join(tail(b) for b in TAILS if b not in blocks)
    return f"* {' '.join(names)}\n{models}.param " + " ".join(f"{k}={v}" for k, v in t.items() if k != "length") + f"\n{text}{ends}{drive}Vhiss hiss 0 {source or 0}\n.options method=trap rshunt=1e12 reltol=1e-4 abstol=1e-12 vntol=1e-6\n"
def drawn(voice, ms, tone=True, node="v(out)", step="2u", **how):
    """Volts at the preamplifier's output from the stroke on, at RATE, and without what it has at rest."""
    hz = VOICES[voice][2]
    start = T0 if voice != "quijada" else LATER
    end = start + ms / 1e3
    if voice == "guiro": step = "1u"
    x = spice.run(net([voice], {voice: 0}, f"SIN(4.5 {VOLTS} {hz})" if tone and hz else "4.5", start=start, **how), f"tran {step} {end} 0 {step}", node)
    t = start + np.arange(int(ms * RATE / 1e3)) / RATE
    y = np.interp(t, x[:, 0], x[:, 1]); return y - np.interp(start - 1e-4, x[:, 0], x[:, 1])
# the quijada's two transistors swing long before its stroke, and what it sounds like hangs on where in a swing that comes
LATER = .25
def swing(**how):
    """How many samples before the quijada's stroke its right collector last fell through a volt, and how long one swing is."""
    x = spice.run(net(["quijada"], {"quijada": 0}, "4.5", start=LATER, **how), f"tran 2u {LATER + .1} 0 2u", "v(q2c)")
    t, v = x[:, 0], x[:, 1]
    falls = t[1:][(v[1:] < 1) & (v[:-1] >= 1)]
    return (LATER - falls[falls < LATER][-1]) * RATE, np.diff(falls).mean() * RATE

def rails(names):
    """The supplies' volts with all voices on them and nothing struck."""
    net_ = net(list(VOICES), source="4.5", supply="filters")
    for n, printed in (("v15", 15), ("v13", 13.5), ("vr", 13.5), ("tge", None)):
        print(f"{n}: {spice.run(net_, 'op', f'v({n})')[0][-1]:.2f} V" + (f", printed {printed}" if printed else ""))

def bus(names):
    """Kilohms: what comes out at the preamplifier for a small current into CT, BT and the bus, at each pitch."""
    at = net(["conga"], {}, "4.5")
    for to in ("ct", "bass", "bus"):
        print(to, [round(float(spice.run(f"{at}Itest 0 {to} dc 0 ac 1\n", f"ac lin 1 {h} {h}", "vm(out)")[0][1]) / 1e3, 2) for h in (63, 200, 400, 1000, 3000, 8000)])

def pitches(names):
    """Where each coil rings with what hangs on it while its voice is at rest: a small current into it, and the pitch at which the most volts stand there."""
    for v, node in (("bass", "d3"), ("conga", "o3"), ("large", "l3"), ("small", "m3"), ("claves", "c3"), ("rim", "k3"), ("cowbell", "b3"), ("cowbell", "b7"), ("snare1", "ro"), ("snare2", "so"), ("cymbal1", "tank"), ("hat", "io"),
                    ("tambourine", "jt"), ("quijada", "qt"), ("guiro", "ut")):
        x = spice.run(net([v], {}, "4.5") + f"Itest 0 {node} dc 0 ac 1u\n", "ac dec 2000 30 15000", f"vm({node})"); k = int(x[:, 1].argmax())
        wide = x[x[:, 1] > x[k, 1] / 2 ** .5, 0]; print(f"{v:11} {x[k, 0]:6.0f} Hz, half as strong from {wide[0]:.0f} to {wide[-1]:.0f}")
def rings(y):
    """Hertz, and ms until it stays below a tenth."""
    big = np.abs(y).max(); k = int(np.argmax(np.abs(y)))
    z = np.nonzero(np.sign(y[1:]) * np.sign(y[:-1]) < 0)[0]; z = z[(z > k) & (z < len(y) - 1)]
    used = [i for i in z if np.abs(y[i:]).max() > big / 20]
    hz = .5 * RATE / np.mean(np.diff(used)) if len(used) > 3 else np.nan
    above = np.nonzero(np.abs(y) > big / 10)[0]
    return hz, above[-1] / RATE * 1e3
def drawing(names):
    names = names or list(VOICES)
    for v, y in zip(names, spice.together(lambda v: drawn(v, 250), [(v,) for v in names])):
        hz, ms = rings(y); print(f"{v:11} {np.abs(y).max():.3f} V, {hz:7.1f} Hz, {ms:5.1f} ms to a tenth", flush=True)
def coils(names):
    """Peaks of the bass drum at BT for each loss, in shares of the largest. The sketch under BT has, in pixels, 29 up, 38 down, 15 up, 5 down, 6 up."""
    jobs = [(o,) for o in (20, 50, 100, 200, 300, 500)]
    for (o,), y in zip(jobs, spice.together(lambda o: drawn("bass", 120, node="v(d4)", ohms=o / WIRE["d"]), jobs)):
        z = np.r_[0, np.nonzero(np.sign(y[1:]) * np.sign(y[:-1]) < 0)[0] + 1, len(y)]
        peaks = [y[a:b][np.argmax(np.abs(y[a:b]))] for a, b in zip(z[:-1], z[1:]) if b - a > 200]
        print(f"{o:4} ohms a henry: " + " ".join(f"{p / max(np.abs(peaks)):+.2f}" for p in peaks[:8]))
    print("  the sketch:      " + " ".join(f"{p / 38:+.2f}" for p in (29, -38, 15, -5, 6)))

LISTS = {"cy1": "cymbal-1", "cy2": "cymbal-2", "tank": "cymbals-coil", "hh": "hi-hat", "sd1": "snare-1", "sd2": "snare-2", "tam": "tambourine", "quijada": "quijada", "guiro": "guiro", "cowbell": "cow-bell", "conga": "conga",
         "small": "small-bongo", "large": "large-bongo", "claves": "claves", "rim": "rim", "bass": "bass", "hiss": "noise", "pre knobs": "amplifier"}
RAILS = {"v15": 15, "v13": 13.5, "vr": 13.5, "vtg": 19, "vpg": 15, "pge": .6}
def types():
    """What the plug-in's own table says of each type of transistor and diode."""
    found = {}
    for l in (spice.ROOT / "circuits/types.txt").read_text().splitlines():
        w = l.split("#")[0].split()
        if len(w) > 2 and w[1] in ("2SC828", "2SC644", "2SA564", "SG9150"): found[w[1]] = w[0], dict(x.split("=") for x in w[2:] if "=" in x)
    return found
def listed(name):
    """One of the plug-in's lists as lines for ngspice: each pot as the two halves that it has, or the one."""
    lines, sizes, rails = [], types(), {}
    def at(n):
        if n[0] == "+": rails[n.replace("+", "p").replace(".", "_")] = float(n[1:].rstrip("b"))
        return "0" if n == "ground" else n.replace("+", "p").replace(".", "_")
    for l in (spice.ROOT / f"circuits/drumk66/{name}.txt").read_text().splitlines():
        w = l.split("#")[0].split()
        if len(w) < 4 or w[0] in ("input", "output", "supply"): continue
        who, kind, value, *pins = w
        cut = [i for i, x in enumerate(pins) if x in ("at", "falls", "printed")]
        pins = [at(x) for x in pins[:cut[0] if cut else None]]
        value = value.replace("M", "meg")
        if kind in ("resistor", "capacitor", "coil"): lines.append(f"{dict(resistor='r', capacitor='c', coil='l')[kind]}{who} {pins[0]} {pins[1]} {value}")
        elif kind == "pot": lines += [f"r{who}{i} {a} {b} {value[:-1]}" for i, (a, b) in enumerate(zip(pins[:-1], pins[1:]))]
        elif kind == "diode": lines.append(f"d{who} {pins[0]} {pins[1]} t{value}")
        # a list has base, collector, emitter
        elif kind in ("npn", "pnp"): lines.append(f"q{who} {pins[1]} {pins[0]} {pins[2]} t{value}")
        else: sys.exit(f"{name}: what is {l}")
    for t, (kind, k) in sizes.items():
        lines.append(f".model t{t} d(IS={k['is']} N={k['slope']})" if kind == "diode" else f".model t{t} {kind}(IS={k.get('is', '1e-14')} BF={k['gain']})")
    return "\n".join(lines + [f"v{n} {n} 0 {v}" for n, v in rails.items()])
def parts(names):
    """Each block of this netlist beside the plug-in's list of it: what is soldered to what. A pot counts by its ohms."""
    for blocks, name in LISTS.items():
        text = "\n".join(block(b) for b in blocks.split())
        text = re.sub(r"\{([\d.]+)(m?)\*ohms(?:\*([\d.]+))?\}", lambda m: f"{float(m[1]) * (1e-3 if m[2] else 1) * OHMS_A_HENRY * float(m[3] or 1)}", text)
        text = text.replace("{.25*ohms}", f"{.25 * OHMS_A_HENRY}").replace("{core}", f"{CORE}").replace("{1.9*core}", f"{1.9 * CORE}")
        text = re.sub(r"\{[^}]*?\*([\d.]+k)\+10\}", r"\1", text)
        used = set(text.split())
        text += PLAIN + "\n".join(f"V{n} {n} 0 {v}" for n, v in RAILS.items() if n in used)
        found = spice.differences(text, listed(name))
        print(f"{name}: " + ("the same" if not found else "\n  " + "\n  ".join(found)))

def ours(jobs):
    """The same from the plug-in's own code. Each job: voice, ms, and what differs from a plain stroke."""
    asked = []
    for voice, ms, how in jobs:
        before = int(T0 * RATE); n = int(ms * RATE / 1e3); hz = VOICES[voice][2] or 0
        knobs = dict(voice=list(VOICES).index(voice), before=before, length=how.get("length", .1 if voice == "guiro" else LENGTH), since=how.get("since", 0), hiss=how.get("hiss", 0), speed=how.get("speed", .5))
        asked.append(({k: float(v) for k, v in knobs.items()}, VOLTS * np.sin(2 * np.pi * hz * np.arange(before + n) / RATE), RATE))
    return [y[int(T0 * RATE):] for y in spice.played(Unit(), asked)]
class Unit: plays = ("drumk66", "kit::tests::plays_for_a_script")
def far(a, b):
    """What differs, and how much louder ours is, in dB against the drawing `a`."""
    return 10 * np.log10(np.sum((a - b) ** 2) / np.sum(a ** 2)), 10 * np.log10(np.sum(b ** 2) / np.sum(a ** 2))
def bands(y):
    """Shares of its power in octaves from 125 Hz to 8 kHz, in dB, for what can't be laid wave on wave."""
    f, p = np.fft.rfftfreq(len(y), 1 / RATE), np.abs(np.fft.rfft(y)) ** 2
    return np.array([10 * np.log10(p[(f >= m / 2 ** .5) & (f < m * 2 ** .5)].sum() + 1e-30) for m in 125 * 2. ** np.arange(7)])
def compare(names, ms=150):
    names = names or list(VOICES)
    since, _ = swing() if "quijada" in names else (0, 0)
    got = ours([(v, ms, {"since": since}) for v in names])
    for v, x, y in zip(names, spice.together(lambda v: drawn(v, ms), [(v,) for v in names]), got):
        d, louder = far(x, y); off = bands(y) - bands(x); loud = bands(x) > bands(x).max() - 25
        print(f"{v:11} what differs is {d:6.1f} dB, louder by {louder:+.2f} dB; peaks {np.abs(x).max():.3f} and {np.abs(y).max():.3f} V; octaves {' '.join(f'{o:+.1f}' if l else '.' for o, l in zip(off, loud))}", flush=True)
# the recording's names of our voices. Its first cymbal is the short one
RECORDED = {"bass": "Kickdrum", "conga": "Bongo3", "large": "Bongo2", "small": "Bongo1", "claves": "Clave", "rim": "Rimshot", "cowbell": "Cow", "snare1": "Snare1", "snare2": "Snare2", "cymbal1": "Cymbal2", "cymbal2": "Cymbal1",
            "hat": "Maracas", "tambourine": "Tambourine", "quijada": "Quijada", "guiro": "Guira"}
THIRDS = [1000, 1260, 1587, 2000, 2520, 3175, 4000, 5040, 6350, 8000, 10080, 12700]
def thirds(y, rate):
    """What is in each third of an octave, in dB."""
    n = int(rate * .046) // 2 * 2; y = np.r_[y, np.zeros(n)]
    p = sum(np.abs(np.fft.rfft(y[i:i+n] * np.hanning(n))) ** 2 for i in range(0, len(y) - n, n // 2)); f = np.fft.rfftfreq(n, 1 / rate)
    return np.array([10 * np.log10(p[(f >= c / 2 ** (1/6)) & (f < c * 2 ** (1/6))].sum() + 1e-30) for c in THIRDS])
def fades(y, rate, db):
    """Milliseconds from its loudest 5 to so many dB below them."""
    b = int(.005 * rate); e = np.array([np.sqrt(np.mean(y[i:i+b] ** 2)) for i in range(0, len(y) - b, b)]); k = int(e.argmax()); under = np.nonzero(e[k:] < e[k] * 10 ** (-db / 20))[0]
    return 5 * under[0] if len(under) else np.nan
def tones(y, rate, many):
    """Its strongest tones, at least a third of an octave apart: hertz, and the milliseconds in which each falls to a third, from 2 to 20 dB below its top."""
    from scipy.signal import butter, hilbert, sosfiltfilt
    n = 1 << 19; f = np.fft.rfftfreq(n, 1 / rate); p = np.abs(np.fft.rfft(y * np.hanning(2 * len(y))[len(y):], n)); p[f < 40] = 0; found = []
    for _ in range(many):
        hz = f[int(p.argmax())]; p[(f > hz / 1.26) & (f < hz * 1.26)] = 0
        e = 20 * np.log10(np.abs(hilbert(sosfiltfilt(butter(2, [hz * .75, min(hz * 1.25, .49 * rate)], "band", fs=rate, output="sos"), np.r_[y, np.zeros(2000)])))[:len(y)] + 1e-9)
        k = int(e.argmax()); t = np.arange(len(y)) / rate; end = k + np.argmax(np.r_[e[k:], -999] < e[k] - 20); used = np.arange(len(y)); used = (used > k + rate / hz) & (used < end) & (e < e[k] - 2)
        found.append((hz, -8686 / np.polyfit(t[used], e[used], 1)[0] if used.sum() > 20 else np.nan))
    return sorted(found)
def recording(names):
    import wave
    folder, *names = names
    for v in names or RECORDED:
        with wave.open(f"{folder}/{RECORDED[v]}.wav") as w: x, rate = np.frombuffer(w.readframes(w.getnframes()), "<i2") / 32768, w.getframerate()
        y, = ours([(v, 900, dict(hiss=1, length=.46 if v == "guiro" else .005, speed=.65 if v == "guiro" else .5))])
        if v in ("snare1", "snare2", "cymbal1", "cymbal2", "hat", "tambourine", "quijada", "guiro"):
            a, b = thirds(x, rate), thirds(y, RATE); off = b - a; off -= np.mean(off[a > a.max() - 20])
            print(f"{v:11} ours less the recording in thirds from 1 to 12.7 kHz: {' '.join(f'{o:+.0f}' if q > a.max() - 20 else '.' for o, q in zip(off, a))}, {np.sqrt(np.mean(off[a > a.max() - 20] ** 2)):.1f} dB; "
                  f"ms to -10 and -20 dB: recorded {fades(x, rate, 10):.0f} {fades(x, rate, 20):.0f}, ours {fades(y, RATE, 10):.0f} {fades(y, RATE, 20):.0f}", flush=True)
        else:
            many = 2 if v == "cowbell" else 1
            say = lambda y, rate: ", ".join(f"{hz:.0f} Hz {ms:.1f} ms" for hz, ms in tones(y, rate, many))
            print(f"{v:11} recorded {say(x, rate)}; ours {say(y, RATE)}", flush=True)
def numbers(names):
    """What the tests compare with: every n-th sample. 187 keeps clear of the tones."""
    how = {"rim": (10, 1), "claves": (40, 4), "cymbal1": (300, 187), "cymbal2": (200, 187), "guiro": (100, 16), "quijada": (80, 16)}
    since, _ = swing()
    jobs = [(v, how.get(v, (120, 37 if VOICES[v][2] else 64))) for v in VOICES]
    with open(spice.ROOT / "plugins/drumk66/src/kit/ngspice.txt", "w") as f:
        for (v, (_, each)), x in zip(jobs, spice.together(lambda v, ms: drawn(v, ms), [(v, h[0]) for v, h in jobs])):
            f.write(f"{v} {list(VOICES).index(v)} {VOLTS if VOICES[v][2] else 0} {VOICES[v][2] or 0} {round(since) if v == 'quijada' else 0} {each}: " + " ".join(f"{y:.4g}" for y in x[::each]) + "\n")

if __name__ == "__main__":
    what = sys.argv[1:]
    does = {"drawing": drawing, "coils": coils, "parts": parts, "numbers": numbers, "rails": rails, "bus": bus, "recording": recording, "pitches": pitches}
    if what[:1] and what[0] in does: does[what[0]](what[1:])
    else: compare(what)
