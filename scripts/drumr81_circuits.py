# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""The TR-606's voices in ngspice, from a netlist typed from Roland's service notes by itself, before the plug-in's lists were written. notes/drum-r81.md has the sources and what was left open.

  uv run scripts/drumr81_circuits.py [drum ...]           the plug-in's circuits beside it, plain and with an accent
  uv run scripts/drumr81_circuits.py drawing [drum ...]   the drawing alone: pitch, loudness, and how it dies away
  uv run scripts/drumr81_circuits.py parts                what is soldered to what, in this netlist and in the plug-in's lists
  uv run scripts/drumr81_circuits.py recording FOLDER    the plug-in beside recorded hits, named as in the set that notes/drum-r81.md names
  uv run scripts/drumr81_circuits.py clock               what a tick of the tempo's clock brings to C41, by page 4, for the thresholds that an HD14584 may have
  uv run scripts/drumr81_circuits.py supply              the trigger's volts if the logic had 5.9 V for 5
  uv run scripts/drumr81_circuits.py level               each drum's volts at the jack, set as Roland's table on page 1 has it
  uv run scripts/drumr81_circuits.py numbers              writes what the plug-in's tests compare with

Noise and the six oscillators are a tone here, for two noises can't be compared.
"""
# names of parts are the notes' own. What strikes a voice: its data line, while the common trigger's line is up, by two transistors
def gate(x, d, out, r1, r2, r3, r4, q1, q2, c=""):
    return f"R{r1} {d} {x}1 22k\nR{r2} {x}1 0 10k\nQ{q1} {x}2 {x}1 0 qn\nR{r3} {x}2 {x}3 10k\nR{r4} {x}3 trig 4.7k\nQ{q2} {out} {x}3 trig qp\n" + (f"C{c} {x}3 trig 1n\n" if c else "")
BLOCKS = {
# the common trigger and what an accent adds to it
"trigger": """Vpi pi 0 {pulse}
D7 ac1 pi dsi
Vac ac 0 {accent*logic}
D12 ac1 ac dsi
R41 v5 ac1 47k
Vcc v5 0 {logic}
R42 ac1 0 33k
Q10 ac2 ac1 0 qn
R40 ac2 ac3 22k
R39 ac3 v15 4.7k
Q9 ac4 ac3 v15 qp
RVR2 ac4 tb {(1-level)*10k+1}
R43 tb 0 4.7k
D6 pi tb dsi
R53 v15 tc 100
C14 tc 0 47u
Q11 tc tb trig qn
R44 trig 0 4.7k
""",
"bass": gate("bd", "dbd", "bdp", 69, 68, 67, 62, 14, 15) + """R63 bdp bdq 10k
R64 bdq 0 1k
C25 bin bdq 0.47u
R52 v15 bb 10k
C18 bb 0 47u
R51 bb bin 22k
R65 bin 0 47k
R59 bi1 bo1 680k
C20 bi1 bt1 56n
C19 bt1 bo1 56n
R58 bt1 0 3.3k
XIC5a bin bi1 bo1 v15 o2904
R61 bi2 bo2 560k
C24 bi2 bt2 15n
C23 bt2 bo2 15n
R66 bt2 0 12k
XIC5b bin bi2 bo2 v15 o2904
R56 bo1 bm1 10k
C16 bm1 bpot 1u
R60 bo2 bm2 18k
C22 bm2 bpot 1u
C21 bpot 0 10n
RVR3a bpot bw {(1-up)*50k+1}
RVR3b bw 0 {up*50k+1}
R57 bw mix 47k
""",
"snare": gate("sd", "dsd", "sdp", 91, 96, 95, 97, 19, 18, 110) + """R98 sdp sdq 10k
R99 sdq 0 1k
C34 sdq sin 3.3n
R101 v15 sb 100k
C28 sb 0 47u
R113 sb sin 22k
R118 sin 0 47k
R112 si so 820k
C33 si st 27n
C32 st so 27n
R107 st sl 330
R115 sl 0 680
Q17 sl sx 0 qn
R114 sx 0 47k
R105 sx se 27k
C31 se 0 0.47u
Q16 sc sg se qn
R106 sdp sg 100k
R104 v15 sc 18k
XIC10a sin si so v15 o2904
R110 so sm 68k
C30 sm spot 1u
R100 sdp sh 1k
D26 sh s1 dsi
C35 s1 0 0.47u
R120 s1 s2 27k
C37 s2 0 56n
R121 s2 s3 15k
C38 s3 0 1.5n
D27 s3 s4 dsi
C39 s4 0 2.2n
Q30 s4 s5 s6 qn
R146 s6 0 100
R147 v15 s5 1meg
C51 s5 white 47n
C52 s3 s7 1.8n
C58 s7 s8 1.8n
R153 s7 s9 22k
R155 v15 s8 100k
R152 s8 0 100k
Q32 v15 s8 s9 qn
R154 s9 0 22k
C57 s9 s10 10n
R111 s10 spot 10k
RVR4a spot sw {(1-up)*50k+1}
RVR4b sw 0 {up*50k+1}
R102 sw mix 10k
""",
"toms": gate("lt", "dlt", "ltp", 303, 306, 307, 308, 303, 304, 329) + gate("ht", "dht", "htp", 301, 302, 304, 305, 301, 302, 330) + """R312 ltp ltq 10k
R311 ltq 0 1k
C301 ltq lin 4.7n
R322 v15 tb1 10k
C306 tb1 0 47u
R320 tb1 lin 22k
R329 lin 0 47k
R324 li lz 1meg
R325 lz lo 1meg
C304 li lt_ 27n
C305 lt_ lo 27n
R323 lt_ ll 180
R318 ll 0 820
Q307 ll lx 0 qn
R319 lx 0 39k
R317 lx swell 680k
XIC9a lin li lo v15 o2904
R326 lo lm 15k
C308 lm tpot 1u
R309 htp htq 10k
R310 htq 0 1k
C307 htq hin 3.9n
R328 tb1 hin 22k
R330 hin 0 47k
R335 hi hz 1meg
R336 hz ho 1meg
C310 hi ht_ 18n
C311 ht_ ho 18n
R334 ht_ hl 100
R333 hl 0 820
Q308 hl hx 0 qn
R332 hx 0 22k
R331 hx swell 680k
XIC9b hin hi ho v15 o2904
R327 ho hm 15k
C309 hm tpot 1u
R313 ltp on 100k
R314 htp on 100k
Q305 on2 on 0 qn
R315 on2 tc3 100k
R316 on2 on3 10k
Q306 swell on3 tc3 qp
R321 v15 tc3 100
C302 tc3 0 47u
C303 swell 0 0.47u
D302 ltp t1 dsi
D301 htp t1 dsi
R337 t1 t2 2.2k
C313 t2 0 68n
R338 t2 t3 1meg
R339 t3 t4 33k
R341 white n1 22k
R342 n1 n2 22k
C315 n2 0 18n
Q309 v15 n2 n3 qn
C314 n3 n1 39n
R346 n3 n4 10k
R347 n4 0 4.7k
C312 n4 t3 47n
Q310 t5 t4 0 qn
R350 t5 t6 4.7k
R351 v15 t6 10k
C318 t6 0 47u
C316 t5 t7 47n
R340 t7 0 22k
R348 t7 t8 10k
C317 t8 0 10n
R349 t8 tpot 100k
RVR5a tpot tw {(1-up)*50k+1}
RVR5b tw 0 {up*50k+1}
R108 tw mix 22k
""",
"cymbal": gate("cy", "dcy", "cyp", 89, 125, 126, 127, 28, 29) + """R141 cyp cy4 220
D28 cy4 c1 dsi
C49 c1 0 1u
R163 c1 c1b 1meg
R164 c1b 0 1meg
Q35 v15 c1 c2 qn
R183 c2 c3 15k
R184 c3 0 15k
R185 c2 c4 33k
C61 c4 0 2.2u
R186 c4 c5 33k
D35 c5 c6 dsi
C77 c6 0 2.2n
Q39 c6 c7 c8 qn
R201 c8 0 100
R202 v15 c7 1meg
C76 c7 low 47n
C59 c5 c9 2.2n
C60 c9 c10 2.2n
R159 c9 c11 22k
R196 v15 c10 100k
R195 c10 0 100k
Q40 v15 c10 c11 qn
R197 c11 0 22k
C79 c11 c12 10n
R198 c12 c13 47k
C78 c13 0 3.3n
R200 c13 cpot 22k
D29 cy4 c14 dsi
C47 c14 0 1u
R165 c14 c15 68k
C48 c15 0 2.2u
R166 c14 c16 22k
R181 c3 c16 33k
D34 c16 c17 dsi
C64 c17 0 2.2n
Q38 c17 c18 c19 qn
R179 c19 0 100
R180 v15 c18 1meg
C65 high c18 1u
C62 c16 c20 2.2n
C63 c20 c21 1n
C73 c21 c22 1n
R207 v15 c22 39k
R208 c22 0 39k
R203 c21 co 18k
XIC12b c22 c23 co v15 o2904
R205 c23 co 39k
R206 c23 c24 39k
C71 c24 0 1u
R204 co c25 5.6k
C75 cpot c25 1u
RVR6a cpot cw {(1-up)*50k+1}
RVR6b cw 0 {up*50k+1}
R109 cw mix 10k
""",
"hats": gate("oh", "doh", "ohp", 88, 128, 129, 130, 26, 27) + gate("ch", "dch", "chp", 84, 85, 86, 87, 21, 22) + """R138 ohp o1 22k
R139 o1 0 10k
Q23 o2 o1 0 qn
Vclock clock 0 {clock}
D1 clock o2a dsi
R6 o2a o2 15k
C41 o2 0 56n
R131 o2 o3 100k
Q24 o4 o3 0 qn
Q25 o4 o5 0 qn
D30 ohp o6 dsi
R140 o6 o7 220
C45 o7 0 1u
R167 o7 0 1meg
R137 o7 o4 100k
C46 o4 o8 0.47u
R136 o8 0 100k
R168 o7 o9 33k
Q36 v15 o9 o10 qn
R169 o10 0 33k
R170 o10 o11 33k
D33 o11 h1 dsi
R133 chp h2 220
R132 chp 0 22k
D31 h2 h3 dsi
C42 h3 0 0.47u
R135 h3 o5 330k
R134 h3 h4 33k
D32 h4 h1 dsi
C43 h1 0 2.2n
Q37 h1 h5 h6 qn
R171 h6 0 100
R173 v15 h5 1meg
C66b high h5 1u
C67 o11 h7 2.2n
C44 h4 h7 2.2n
R172 h7 0 12k
C69 h7 h8 1n
C70 h8 h9 1n
R175 v15 h9 39k
R176 h9 0 39k
R174 h8 hho 18k
XIC12a h9 h10 hho v15 o2904
R177a h10 h11 39k
C66 h11 0 1u
R177 h10 hho 39k
C74 hho hpot 1u
RVR7a hpot hw {(1-up)*50k+1}
RVR7b hw 0 {up*50k+1}
R149 hw mix 22k
""",
# the two bands of the six oscillators' sum. They stand in as one source behind 150k six times over
"metal": """Vmetal m0 0 {metal}
R227 m0 sum 25k
R210 sum 0 1k
C92 sum m1 3.3n
R221 m1 m2 33k
R220 m2 low 82k
C91 m2 m3 6.8n
C90 m3 low 6.8n
R222 m3 0 560
R214 v15 m4 100k
R213 m4 0 100k
XIC15b m4 m2 low v15 o4558
C96 sum m5 1n
R211 m5 m6 22k
R212 m6 high 82k
C95 m6 m7 3.3n
C94 m7 high 3.3n
R223 m7 0 560
R215 v15 m8 100k
R209 m8 0 100k
XIC15a m8 m6 high v15 o4558
""",
# the mixer, VOLUME and the amplifier behind it
"output": """C56 mix x1 2.2u
R189 x1 x2 47k
C86 x1 x2 220p
R188 v15 x3 100k
R187 x3 0 100k
C85 x3 0 1u
XIC14a x3 x1 x2 v15 o2904
C87 x2 x4 2.2u
RVR8a x4 x5 {(1-volume)*50k+1}
RVR8b x5 0 {volume*50k+1}
C327 x5 p1 2.2u
R354 p1 p2 33k
Ric13 p2 0 15k
R191 x5 x6 22k
C83 x6 x7 2.2u
R190 x7 x8 33k
C88 x7 x8 220p
R194 v15 x9 100k
R192 x9 0 100k
C84 x9 0 1u
C82 x9 v15 1u
XIC14b x9 x7 x8 v15 o2904
D36 x8 v15 dsi
D37 0 x8 dsi
C89 x8 x10 2.2u
R219 x10 0 47k
R218 x10 jack 1k
""",
}
import re, sys
import numpy as np
import spice

RATE, T0 = 192_000, .03   # samples a second; when the stroke comes
# 2SC945 and 2SA733 of rank P have a gain of 200 to 400. An op-amp: one pole, and an output that ends 1.5 V under the supply
MODELS = """.model qn npn(IS=1e-14 BF=300 BR=4 VAF=100 CJE=10p CJC=3p TF=0.5n)
.model qp pnp(IS=1e-14 BF=300 BR=4 VAF=100 CJE=10p CJC=4p TF=0.5n)
.model dsi d(IS=2.5n N=1.75 RS=0.6 CJO=3p TT=4n)
.subckt o2904 p m o s
Bg 0 g I=V(p,m)*{6.2832*700k*1n}
Cg g 0 1n
Rg g 0 22.7meg
Bo x 0 V=min(max(V(g),0.02),V(s)-1.5)
Rx x o 50
.ends
.subckt o4558 p m o s
Bg 0 g I=V(p,m)*{6.2832*3meg*1n}
Cg g 0 1n
Rg g 0 5.3meg
Bo x 0 V=min(max(V(g),1),V(s)-1)
Rx x o 50
.ends
"""
# its blocks, its data line, and the hertz of the tone in place of hiss or metal
VOICES = {"bass": ("bass", "dbd", None), "snare": ("snare", "dsd", ("white", 2500)), "low": ("toms", "dlt", ("white", 150)), "high": ("toms", "dht", ("white", 150)),
          "cymbal": ("cymbal", "dcy", ("metal", 5000)), "open": ("hats", "doh", ("metal", 7000)), "closed": ("hats", "dch", ("metal", 7000))}
# VOLUME at three quarters, where its audio taper leaves this much
KNOB = .75
SHARE = (32.1 ** KNOB - 1) / 31.1
USUAL = dict(accent=0, logic=5, level=.5, up=.5, volume=SHARE, length=1.17e-3)
def net(names, tone=True, white=None, metal=None, models=MODELS, strokes=None, clock="0", **how):
    t = {**USUAL, **how}; length = t.pop("length")
    strokes = strokes or {n: [0] for n in names}
    wave = lambda n: "0" if not strokes.get(n) else "PWL(0 0 " + " ".join(f"{T0+a-2e-6} 0 {T0+a} 5 {T0+a+length} 5 {T0+a+length+2e-6} 0" for a in sorted(strokes[n])) + ")"
    all_ = sorted({a for s in strokes.values() for a in s})
    kinds = {VOICES[n][2] for n in names if tone and VOICES[n][2]}
    for kind, hz in kinds:
        if kind == "white": white = white or f"SIN(7.5 0.1 {hz})"
        else: metal = metal or f"SIN(0 1.3 {hz})"
    # all five hang on the mixer, whatever is struck
    text = "\n".join(BLOCKS[b] for b in ["trigger", *dict.fromkeys(v[0] for v in VOICES.values()), "metal", "output"])
    text = text.replace("{pulse}", "PWL(0 0 " + " ".join(f"{T0+a-2e-6} 0 {T0+a} 5 {T0+a+length} 5 {T0+a+length+2e-6} 0" for a in all_) + ")").replace("{metal}", metal or "0").replace("{clock}", clock)
    data = "".join(f"V{d} {d} 0 {wave(n)}\n" for n, (_, d, _) in VOICES.items())
    return f"* {' '.join(names)}\n{models}.param " + " ".join(f"{k}={v}" for k, v in t.items()) + f"\n{text}{data}V15 v15 0 15\nVwhite white 0 {white or 7.5}\n.options method=trap rshunt=1e12 reltol=1e-4 abstol=1e-12 vntol=1e-6\n"
def drawn(names, ms, node="v(jack)", **how):
    """Volts from the stroke on, at RATE, without what it has at rest."""
    if isinstance(names, str): names = [names]
    # at some steps ngspice gets stuck in the stroke's edge, and at others not
    for step in ("2u", "1.9u", "1.7u", "1.5u"):
        x = spice.run(net(names, **how), f"tran {step} {T0 + ms / 1e3} 0 {step}", node)
        if x[-1, 0] > T0 + ms / 1e3 - 1e-5: break
    else: sys.exit(f"ngspice stopped at {x[-1, 0]} s: {names}, {how}")
    t = T0 + np.arange(int(ms * RATE / 1e3)) / RATE
    return np.array([np.interp(t, x[:, 0], x[:, i]) - np.interp(T0 - 1e-4, x[:, 0], x[:, i]) for i in range(1, x.shape[1])]).squeeze()

def drawing(names):
    names = names or list(VOICES)
    for v, y in zip(names, spice.together(lambda v: drawn(v, 300), [(v,) for v in names])):
        k = int(np.argmax(np.abs(y))); z = np.nonzero(np.sign(y[1:]) * np.sign(y[:-1]) < 0)[0]
        at = lambda ms: [int(m * RATE / 1e3) for m in ms]
        levels = [spice.db(np.sqrt(np.mean(y[a:b] ** 2))) for a, b in [at((0, 10)), at((10, 20)), at((20, 40)), at((40, 80)), at((80, 160)), at((160, 300))]]
        hz = [.5 * RATE / np.diff(z[(z > a) & (z < b)]).mean() if ((z > a) & (z < b)).sum() > 2 else np.nan for a, b in [at((3, 30)), at((60, 200))]]
        print(f"{v:8} {np.abs(y).max():.3f} V at {k / RATE * 1e3:5.1f} ms, {hz[0]:7.1f} Hz and later {hz[1]:7.1f}; dB", *(f"{x:6.1f}" for x in levels), flush=True)

# the drums in the plug-in's order, and what stands in for hiss or metal there: volts at the noise's output, or at the sum of the six
DRUMS = {"bass": 0, "snare": 1, "low": 2, "high": 3, "cymbal": 4, "open": 5, "closed": 6}
def size(voice): return {None: 0, "white": .1, "metal": 1.3 / 26}[(VOICES[voice][2] or (None,))[0]]
class Unit: plays = ("drumr81", "kit::tests::plays_for_a_script")
def ours(jobs):
    """The same from the plug-in's own code. Each job: voice, ms, and what differs from a plain stroke."""
    asked = []
    for voice, ms, how in jobs:
        before, n = int(T0 * RATE), int(ms * RATE / 1e3); hz = (VOICES[voice][2] or (0, 0))[1]
        knobs = dict(voice=DRUMS[voice], before=before, accent=how.get("accent", 0), at=how.get("at", .5), own=how.get("own", 0), ticks=how.get("ticks", 0), up=how.get("up", .5), volume=how.get("knob", KNOB))
        asked.append(({k: float(v) for k, v in knobs.items()}, size(voice) * np.sin(2 * np.pi * hz * np.arange(before + n) / RATE), RATE))
    return [y[int(T0 * RATE):] for y in spice.played(Unit(), asked)]
def far(a, b):
    """What differs, how much louder ours is, and how much its middle third, in dB against the drawing `a`; of that third only what is less than 40 dB below the whole counts."""
    third = lambda y: np.sum(y[len(y) // 3:2 * len(y) // 3] ** 2) + 1e-4 * np.sum(a ** 2)
    return [10 * np.log10(x) for x in (np.sum((a - b) ** 2) / np.sum(a ** 2), np.sum(b ** 2) / np.sum(a ** 2), third(b) / third(a))]
MS = {"bass": 250, "snare": 150, "low": 300, "high": 250, "cymbal": 500, "open": 500, "closed": 100}
def compare(names):
    names = names or list(VOICES); jobs = [(v, a) for v in names for a in (0, 1)]
    got = ours([(v, MS[v], dict(accent=a)) for v, a in jobs])
    for (v, a), x, y in zip(jobs, spice.together(lambda v, a: drawn(v, MS[v], accent=a), jobs), got):
        d, louder, middle = far(x, y)
        print(f"{v:7} {'accent' if a else 'plain ':6} what differs is {d:6.1f} dB, louder by {louder:+.2f} dB, in the middle third by {middle:+.2f}; peaks {np.abs(x).max():.3f} and {np.abs(y).max():.3f} V", flush=True)

def numbers(names):
    """What the tests compare with: every n-th sample of a plain stroke and of an accented one. 41 keeps clear of the tones."""
    jobs = [(v, a) for v in VOICES for a in (0, 1)]
    with open(spice.ROOT / "plugins/drumr81/src/kit/ngspice.txt", "w") as f:
        for (v, a), x in zip(jobs, spice.together(lambda v, a: drawn(v, MS[v], accent=a), jobs)):
            f.write(f"{v} {DRUMS[v]} {a} {size(v):.6g} {(VOICES[v][2] or (0, 0))[1]} 41: " + " ".join(f"{y:.4g}" for y in x[::41]) + "\n")

# the plug-in's lists that make up each block, with the nets that go by another name in the one beside it
LISTS = {"trigger": {"trigger": {}}, "bass": {"bass": {}}, "snare": {"snare": {}}, "toms": {"toms": {}, "swell": {"low": "low-struck", "high": "high-struck"}}, "cymbal": {"cymbal": {}}, "hats": {"hats": {}}, "output": {"output": {}}}
MODEL = {"npn": "qn", "pnp": "qp", "diode": "dsi"}
def listed(name, other):
    """One of the plug-in's lists as lines for ngspice: each pot as the two halves that it has, or the one. Without op-amps, which `spice.differences` can't tell."""
    lines, rails = [], {}
    def at(n):
        n = other.get(n, n)
        if n[0] == "+": rails[n.replace("+", "p")] = float(n[1:])
        return "0" if n == "ground" else n.replace("+", "p")
    for l in (spice.ROOT / f"circuits/drumr81/{name}.txt").read_text().splitlines():
        w = l.split("#")[0].split()
        if len(w) < 4 or w[0] in ("input", "output"): continue
        who, kind, value, *pins = w; pins = [at(x) for x in pins if x != "falls"]; value = value.replace("M", "meg")
        if kind in ("resistor", "capacitor"): lines.append(f"{kind[0]}{who} {pins[0]} {pins[1]} {value}")
        elif kind == "pot": lines += [f"r{who}{i} {a} {b} {value[:-1]}" for i, (a, b) in enumerate(zip(pins[:-1], pins[1:]))]
        elif kind == "diode": lines.append(f"d{who} {pins[0]} {pins[1]} dsi")
        # a list has base, collector, emitter
        elif kind in MODEL: lines.append(f"q{who} {pins[1]} {pins[0]} {pins[2]} {MODEL[kind]}")
        elif kind != "op-amp": sys.exit(f"{name}: what is {l}")
    return lines, rails
def parts(names):
    """Each block of this netlist beside the plug-in's lists of it: what is soldered to what. A pot counts by its ohms. What the op-amps are soldered to isn't compared."""
    for block, lists in LISTS.items():
        text = "\n".join(l for l in BLOCKS[block].splitlines() if l[0] not in "XV"); text = re.sub(r"\{[^}]*?\*([\d.]+k)\+1\}", r"\1", text)
        used = set(text.split()); text += "\n" + "".join(f"V{n} {n} 0 {v}\n" for n, v in (("v15", 15), ("v5", 5)) if n in used)
        lines, rails = [], {}
        for name, other in lists.items(): l, r = listed(name, other); lines += l; rails |= r
        models = "\n".join(l for l in MODELS.splitlines() if l.startswith(".model"))
        found = spice.differences(text + models, "\n".join(lines + [f"v{n} {n} 0 {v}" for n, v in rails.items()]) + "\n" + models)
        print(f"{block}: " + ("the same" if not found else "\n  " + "\n  ".join(found)))

# the tempo's clock on page 4, typed from there: two of IC1's inverters, and Q2, which charges C8 again. An inverter is two switches that turn where its thresholds are, behind its delay
CLOCK = """V5 p5 0 5
C8 a 0 39n IC=2.3
Rtempo a 0 {tempo}
D4 d c dsi
C10 d 0 1n IC=5
R13 d q 47k
R22 p5 q 47k
Q2 a q p5 qp
D1 b e dsi
R6 e f 15k
V41 f 0 {c41}
"""
def inverter(n, x, y): return f"R{n}d {x} {n}d 10k\nC{n}d {n}d 0 {{delay/10k}}\nS{n}n {y} 0 {n}d 0 low\nS{n}p p5 {y} 0 {n}d high\n"
def clock(names):
    """The thresholds are typical, then the data sheet's limits; gain is Q2's. What the plug-in has is TICK_S and TICK_V in its kit.rs."""
    def tick(up, down, delay, gain, c41):
        wide = (up - down) / 2; middle = (up + down) / 2
        models = MODELS.replace("BF=300", f"BF={gain}") + f".model low sw(vt={middle} vh={wide} ron=450 roff=1e9)\n.model high sw(vt={-middle} vh={wide} ron=450 roff=1e9)\n"
        x = spice.run(f"* clock\n{models}.param tempo=150k c41={c41} delay={delay}\n{CLOCK}{inverter('u', 'a', 'b')}{inverter('v', 'b', 'c')}.options method=gear reltol=1e-4\n", "tran 20n 12m 0 20n uic", "v(b) i(V41)")
        t, b, i = x[:, 0], x[:, 1], x[:, 2]; begins = t[1:][(b[1:] > 2.5) & (b[:-1] <= 2.5) & (t[1:] > 1e-3)]
        # one tick, and nothing of the next
        k = (t > begins[0] - 1e-6) & (t < begins[0] + 1e-4); return np.trapezoid((b[k] > 2.5).astype(float), t[k]), np.trapezoid(i[k], t[k])
    jobs = [(up, down, delay, gain, c41) for up, down, delay, gain in ((2.7, 2.1, 125e-9, 300), (2.7, 2.1, 125e-9, 200), (2.7, 2.1, 250e-9, 300), (2.4, 2.1, 125e-9, 400), (3.1, 2.1, 250e-9, 200)) for c41 in (0, .6)]
    for (up, down, delay, gain, c41), (w, q) in zip(jobs, spice.together(tick, jobs)):
        print(f"up at {up} V, down at {down}, {delay * 1e9:.0f} ns late, gain {gain}, C41 at {c41} V: {w * 1e6:.2f} us, {q * 1e9:.2f} nC", flush=True)
def supply(names):
    """The trigger on 10k, about what one drum is to it."""
    for volts in (5, 5.9):
        def high(accent, level):
            pulse = f"PWL(0 0 {T0 - 2e-6} 0 {T0} {volts} {T0 + 1.17e-3} {volts} {T0 + 1.172e-3} 0)"
            x = spice.run(f"* trigger\n{MODELS}.param accent={accent} level={level} logic={volts}\n{BLOCKS['trigger'].replace('{pulse}', pulse)}V15 v15 0 15\n", "tran 2u 32m 0 2u", "v(trig)"); return np.interp(T0 + 8e-4, x[:, 0], x[:, 1])
        print(f"logic at {volts} V: a plain step {high(0, 0):.2f} V; an accented one, ACCENT at 0, a half and 1: " + ", ".join(f"{high(1, a):.2f}" for a in (0, .5, 1)), flush=True)
def level(names):
    """Roland: 2 V from peak to peak with ACCENT lowest and 6 with it highest, VOLUME full, the drums' knobs in the middle."""
    jobs = [(v, a) for a in (0, 1) for v in VOICES]; got = ours([(v, MS[v], dict(own=1, accent=1, at=a, knob=1)) for v, a in jobs])
    for a in (0, 1): print(f"ACCENT {'highest' if a else 'lowest'}, volts from peak to peak: " + ", ".join(f"{v} {np.ptp(y):.2f}" for (v, b), y in zip(jobs, got) if b == a), flush=True)

# the recordings' names of the drums
RECORDED = {"bass": "bass", "snare": "snare", "low": "ltom", "high": "htom", "cymbal": "cymbal", "open": "ohat", "closed": "chat"}
THIRDS = [200, 252, 317, 400, 504, 635, 800, 1000, 1260, 1587, 2000, 2520, 3175, 4000, 5040, 6350, 8000, 10080, 12700]
def thirds(y, rate):
    """What is in each third of an octave, in dB."""
    n = int(rate * .046) // 2 * 2; y = np.r_[y, np.zeros(n)]
    p = sum(np.abs(np.fft.rfft(y[i:i+n] * np.hanning(n))) ** 2 for i in range(0, len(y) - n, n // 2)); f = np.fft.rfftfreq(n, 1 / rate)
    return np.array([10 * np.log10(p[(f >= c / 2 ** (1/6)) & (f < c * 2 ** (1/6))].sum() + 1e-30) for c in THIRDS])
def fades(y, rate, db):
    """Milliseconds from its loudest 5 to so many dB below them."""
    b = int(.005 * rate); e = np.array([np.sqrt(np.mean(y[i:i+b] ** 2)) for i in range(0, len(y) - b, b)]); k = int(e.argmax()); under = np.nonzero(e[k:] < e[k] * 10 ** (-db / 20))[0]
    return 5 * under[0] if len(under) else np.nan
def recording(names):
    import wave
    folder, *names = names
    jobs = [(v, a) for v in names or RECORDED for a in (0, 1)]
    # its accented strokes die away as its plain ones do, so its ACCENT stood near its lowest
    for (v, a), y in zip(jobs, ours([(v, 1400 if v in ("cymbal", "open") else 500, dict(own=1, accent=a, at=0)) for v, a in jobs])):
        with wave.open(f"{folder}/606{RECORDED[v]}{'acc' if a else ''}.wav") as w: x, rate = np.frombuffer(w.readframes(w.getnframes()), "<i2") / 32768, w.getframerate()
        x = x[np.argmax(np.abs(x) > np.abs(x).max() / 50):]; what = f"{v:7} {'accent' if a else 'plain ':6}"
        if v in ("bass", "low", "high"):
            say = lambda y, rate: ", ".join(f"{hz:.0f} Hz {ms:.1f} ms" for hz, ms in spice.tones(y, rate, 2 if v == "bass" else 1))
            print(f"{what} recorded {say(x, rate)}; ours {say(y, RATE)}", flush=True)
        else:
            p, q = thirds(x, rate), thirds(y, RATE); near = p > p.max() - 20; off = q - p; off -= np.mean(off[near])
            print(f"{what} ours less the recording in thirds from 200 Hz to 12.7 kHz: {' '.join(f'{o:+.0f}' if n else '.' for o, n in zip(off, near))}, {np.sqrt(np.mean(off[near] ** 2)):.1f} dB; "
                  f"ms to -10, -20 and -30 dB: recorded {' '.join(f'{fades(x, rate, d):.0f}' for d in (10, 20, 30))}, ours {' '.join(f'{fades(y, RATE, d):.0f}' for d in (10, 20, 30))}", flush=True)

if __name__ == "__main__":
    does = {"drawing": drawing, "numbers": numbers, "parts": parts, "recording": recording, "clock": clock, "supply": supply, "level": level}
    names = sys.argv[1:]
    if names[:1] and names[0] in does: does[names[0]](names[1:])
    else: compare(names)
