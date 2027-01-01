# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""The analogue drums of the TR-909 in ngspice, typed from its service notes of 15 June 1984. notes/drumr83.md has the sources and what was left open.

  uv run scripts/drumr83_circuits.py bass|snare|low|mid|high|rim|clap   the drawing in ngspice beside the plug-in's own code; without a name: all
  uv run scripts/drumr83_circuits.py twice clap                         a second stroke 30 to 120 ms after the first, in both
  uv run scripts/drumr83_circuits.py numbers                            ngspice's volts for the tests, into plugins/drumr83/src/kit/ngspice.txt
  uv run scripts/drumr83_circuits.py metal                              the same for hi-hats, crash and ride from their converters on, into plugins/drumr83/src/kit/metal/ngspice.txt

`PLAIN` and `ACCENT` are what the accent converter gives; every knob is 0..1 along its travel.
"""
import sys
import numpy as np
import spice

PLAIN, ACCENT = 1.65, 5.0
# small transistors (2SC2603-F, 2SA1115-F), diodes (1SS133), and the ones marked (S), 2SD1469-R, that turn the drums down
MODELS = """.options temp=26.826 tnom=26.826 reltol=1e-4 abstol=1e-13 method=gear
.model q npn(IS=1e-14 BF=300 BR=4)
.model p pnp(IS=1e-14 BF=300 BR=4)
.model s npn(IS=1e-14 BF=300 BR={br})
.model m npn(IS=1e-14 BF=600 BR={mute})
.model d d(IS=2.5e-9 N=1.75)
.model z d(IS=1e-14 N=1 BV=18 IBV=1m)
.subckt amp p m o
G1 0 x p m 1m
R1 x 0 100meg
C1 x 0 100p
E1 o 0 x 0 1
D1 x hi c
D2 lo x c
Vh hi 0 {swing}
Vl lo 0 -{swing}
.model c d(IS=1e-9 N=0.05)
.ends
Vcc vcc 0 15
Vee vee 0 -15
"""
# how far an M5218's output goes, for more than 10k
SWING = 14.0
def models(br=3.3, mute=60): return MODELS.replace("{br}", f"{br}").replace("{mute}", f"{mute}").replace("{swing}", f"{SWING}")
def mixed(r):
    """From a voice's output through its jack to the mixer, `r` ohms, whose input capacitor also sees all the other voices' resistors."""
    others = sum(1 / (1000 + x) for x in (12e3, 12e3, 8.2e3, 12e3, 15e3, 12e3, 12e3, 15e3, 12e3, 8.2e3)) - 1 / (1000 + r)
    return f"""Rj out jack 1k
Cj jack 0 0.01u
Rm1 jack mixin {r}
Rm2 mixin 0 {1 / others}
C154 mixin mixm 1u
X66 0 mixm mix66 amp
RVm mixm mix66 5k
"""
def pot(ohms, at): return ohms * at + 10
def audio(at):
    """A panel pot's (A) taper, 15 % at the middle, as `synth_dsp::taper` has it. The recorded tails ask for 0.09 and 0.35 of VR5 at 3 and 7 of 10."""
    return (32.1 ** at - 1) / 31.1

def trigger(at=0.0): return f"Vt trig 0 PULSE(0 5 {at + 1e-3} 1u 1u 2m)\n"

def bass(tune=.5, attack=.5, decay=.5, level=.5, accent=ACCENT, br=3.3, noise="0", c9=0.33e-6):
    return f"""* bass drum
{models(br)}{trigger()}Va a 0 {accent}
Bn noise 0 V={noise}
R1 trig b1 22k
R2 b1 0 10k
Q1 t b1 0 q
D4 k t d
R3 b2 k 100k
R4 vcc b2 47k
R11 k c6 4.7k
C6 c6 0 2200p
Q2 b b2 vcc p
R19 b 0 2.2k
C1 t c1 0.068u
R12 c1 b7 100k
R13 vcc b7 47k
Q7 s b7 vcc p
D7 b d7 d
R21 d7 e3 2.2k
C9 e3 0 {c9}
R57 e3 tune 22k
RV2 tune 0 {pot(100e3, audio(tune))}
R26 e3 m12a 330k
R27 vcc m12a 1.5meg
R28 m12a cv 150k
R25 p12a 0 100k
X12a p12a m12a cv amp
R29 cv m12b 100k
R31 cv p12b 100k
R30 m12b osc 100k
Q10 p12b b10 0 p
R23 sch b10 100k
R24 b10 0 22k
X12b p12b m12b osc amp
R59 osc mi 47k
X13a 0 mi tri amp
C14 mi tri 0.033u
Q11 c11 b11 mi q
R47 s b11 330k
R51 c11 tri 2.2k
X13b p13 tri sch amp
R49 sch p13 100k
R50 p13 0 47k
R48 s d12 22k
D12 d12 p13 d
R52 tri x 10k
D10 x 0 d
D11 0 x d
R53 x y 2.2k
R43 y 0 47
Q12 y b12 mo s
R54 b12 e1 470k
C8 e1 0 0.33u
RV5 e1 decay {pot(1e6, audio(decay))}
R58 decay 0 47k
D9 z e1 d
R35 z acc4 1.8k
D8 z w d
R36 vcc w 47k
R22 w 0 10k
X11b a m11 acc amp
R38 m11 0 4.7k
R37 m11 acc 10k
Q4 acc4 b4 acc p
R33 acc b4 1meg
R32 b4 c3 47k
Q3 c3 b3 0 q
R18 c7 b3 470k
R17 b3 0 470k
C7 c7 0 0.033u
R20 d6 c7 6.8k
D6 b d6 d
Q5 acc5 b5 acc p
R39 acc b5 1meg
R34 b5 k5 100k
D5 k5 t d
R41 acc5 e2 22k
C12 e2 0 0.033u
R42 e2 b6 470k
R495 b6 0 150k
R5 b b8 100k
R6 vcc b8 22k
Q8 vcc b8 p8 q
C5 p8 0 0.0068u
R14 p8 0 22k
C2 p8 c2 0.0033u
R7 c2 n 100k
R15 n 0 100k
R16 n b9 39k
C4 b9 0 100p
C3 n e9 0.0047u
Q9 vcc b9 e9 q
R8 e9 vee 10k
C11 e9 c11x 0.47u
R44 c11x mix 22k
R10 noise n1 12k
R9 n1 0 4.7k
C15 n1 c15 0.47u
R46 c15 n2 4.7k
C13 n2 0 0.1u
R45 n2 mix 4.7k
R56 mix 0 330
RV3 mix kk {pot(500, 1 - attack)}
R55 kk 0 47
Q6 kk b6 mo s
X11a 0 mo out amp
RV4 mo out {pot(100e3, level)}
{mixed(12e3)}"""
def oscillator(n, tri, r_in, farads, base="1meg", drive=3, minus=None, reset="10k"):
    """A Schmitt trigger, inverters on the moving supplies vdd and vss, and an integrator. `minus`: where the pulse goes, "p" in the snare and "m" in the toms."""
    pulse, other = ("p", "m") if minus is None else ("m", "p")
    return f"""Dp{n} b dp{n} d
Rp{n} dp{n} {pulse}{n} 10k
Rg{n} p{n} 0 100k
Rf{n} sch{n} p{n} 100k
Ri{n} {tri} m{n} 100k
Xs{n} p{n} m{n} sch{n} amp
* CMOS inverters: a switch to either supply, some hundreds of ohms for all in parallel
Bi{n} inv{n} 0 V=V(sch{n})>0 ? V(vss) : V(vdd)
Ro{n} inv{n} iv{n} {1500 / drive}
Rt{n} iv{n} i{n} {r_in}
Xi{n} 0 i{n} {tri} amp
Ct{n} i{n} {tri} {farads}
Qr{n} cr{n} br{n} i{n} q
Rb{n} b br{n} {base}
Rr{n} cr{n} {tri} {reset}
"""

def snare(tune=.5, tone=.5, snappy=.5, level=.5, accent=ACCENT, br=3.3, noise="0", c73="470p", mute=60):
    return f"""* snare drum
{models(br, mute)}{trigger()}Va a 0 {accent}
Bn noise 0 V={noise}
R239 trig b39 22k
R242 b39 0 10k
Q39 t b39 0 q
R246 t b40 22k
R244 vcc b40 10k
Q40 b b40 e40 p
R245 vcc e40 100
D56 b d56 d
R247 d56 env1 47k
C66 env1 0 0.01u
R248 env1 cv 470k
R287 vcc tt 100k
RVt1 tt tw {pot(10e3, 1 - tune)}
RVt2 tw tb {pot(10e3, tune)}
R284 tb 0 10k
R249 tw cv 100k
X35a cv vdd o35a amp
R250 o35a vdd 1k
D57 vss vdd z
X35b 0 m35 o35b amp
R251 vdd m35 100k
R252 vss m35 100k
R253 o35b vss 1k
{oscillator(1, "tri1", "47k", "0.01u")}{oscillator(2, "tri2", "47k", "0.0068u")}
X34b a m34 acc amp
R240 m34 0 4.7k
R241 m34 acc 10k
Q42 c42 b42 acc p
R256 b42 k42 1meg
C68 acc k42 0.0068u
D61 k42 t d
D60 c42 env4 d
C67 env4 0 0.47u
D59 0 env4 d
RV7 env4 tn {pot(500e3, tone)}
R254 tn neg 100k
X34a 0 m34a neg amp
R255 acc m34a 100k
R243 m34a neg 10k
Q41 g b41 acc p
R257 b41 k41 100k
D58 k41 t d
Rg g 0 1g
R286 noise la 10k
R285 la 0 3.3k
C85 la lb 0.015u
R302 lb 0 220k
R301 lb lc 22k
R300 lc ld 22k
C84 ld 0 220p
X40a ld lpf lpf amp
C81 lc lpf 0.0033u
C80 lpf l80 0.022u
R299 l80 ly 4.7k
R298 ly 0 47
Q48 ly b48 n39 m
R297 env4 b48 220k
C76 lpf ha 0.0022u
C75 ha hb 0.0022u
R277 hb 0 47k
X39a hb hpf hpf amp
R276 ha hpf 6.8k
R278 hpf hz 2.2k
R279 hz 0 47
Q47 hz b47 n39 m
D64 g env5 d
C73 env5 0 {c73}
R280 env5 b47 220k
Q43 b47 b43 0 q
R266 b b43 100k
R265 b43 0 22k
X39b 0 n39 o39 amp
RV9 n39 o39 {pot(10e3, snappy)}
C77 n39 o39 10p
C78 o39 s78 0.47u
R294 s78 mo 47k
D68 g env3 d
C83 env3 0 0.1u
R291 env3 f3 220k
C70 f3 0 0.0047u
Q46 f3 b46 0 q
R281 b b46 100k
R282 b46 0 22k
R290 f3 b50 22k
D67 g env2 d
C82 env2 0 0.047u
R295 env2 g2 220k
C79 g2 0 0.01u
Q49 g2 b49 0 q
R292 b b49 100k
R296 b49 0 22k
R293 g2 b51 220k
R283 tri1 x1 10k
D65 0 x1 d
D66 x1 0 d
R288 x1 y1 1.5k
R289 y1 0 47
Q50 y1 b50 mo s
R305 tri2 x2 10k
D69 0 x2 d
D70 x2 0 d
R304 x2 y2 2.2k
R303 y2 0 47
Q51 y2 b51 mo s
X40b 0 mo out amp
RV8 mo out {pot(50e3, level)}
{mixed(12e3)}"""

# integrators' capacitors of the three oscillators, C24, ENV1, ENV3, and the two of DECAY, for each tom
TOMS = {"low": ("0.022u", "0.033u", "0.012u", "0.01u", "0.22u", "0.056u", "0.68u"), "mid": ("0.018u", "0.027u", "0.01u", "0.0068u", "0.15u", "0.056u", "0.47u"),
        "high": ("0.015u", "0.022u", "0.0082u", "0.0056u", "0.15u", "0.047u", "0.47u")}
def tom(which="low", tune=.5, decay=.5, level=.5, accent=ACCENT, br=3.3, noise="0", r194="100k", c54="0.0047u", mix=12e3):
    c18, c19, c20, c24, c22, c25, c21 = TOMS[which]
    return f"""* a tom and the noise that all three share
{models(br)}{trigger()}Vacc acc 0 {min(accent * (1 + 10 / 4.7) + 15 * 10 / 220, SWING)}
Bn noise 0 V={noise}
R93 trig b16 22k
R94 b16 0 10k
Q16 t b16 0 q
R92 t b15 22k
R90 vcc b15 10k
Q15 b b15 e15 p
R91 e15 vcc 100
R95 acc k18 100k
D18 k18 t d
R97 k18 b17 100k
Q17 g b17 e17 p
R96 e17 acc 100
D15 b env16 d
C16 env16 0 0.1u
R60 env16 m14 2.2meg
D14 b env17 d
C17 env17 0 0.047u
R61 env17 m14 470k
R113 vcc tt 68k
RVt1 tt vdd1 {pot(10e3, 1 - tune)}
RVt2 vdd1 tb {pot(10e3, tune)}
R112 tb 0 10k
X14a vdd1 vdd o14a amp
R68 o14a vdd 1k
D16 vss vdd z
X14b 0 m14 o14b amp
R66 vdd m14 100k
R64 vss m14 100k
R65 o14b vss 1k
{oscillator(1, "tri1", "47k", c18, drive=2, minus=1)}{oscillator(2, "tri2", "47k", c19, drive=2, minus=1)}{oscillator(3, "tri3", "47k", c20, drive=2, minus=1)}
D17 b e24 d
C24 e24 0 {c24}
R101 e24 b18 1meg
R103 tri1 x1 10k
D20 0 x1 d
D21 x1 0 d
R102 tri1 c18 1k
Q18 c18 b18 x1 q
R104 x1 y1 2.2k
R99 y1 0 47
Q19 y1 b19 mo s
R107 env1 b19 470k
R108 env2 b19 220k
D24 g env1 d
C22 env1 0 {c22}
R117 tri3 x3 10k
D27 0 x3 d
D28 x3 0 d
R116 x3 y3 2.2k
R115 y3 0 47
R114 tn y3 22k
Q21 y3 b21 mo s
R110 env3 b21 470k
D25 g env3 d
C25 env3 0 {c25}
R105 tri2 x2 10k
D22 0 x2 d
D23 x2 0 d
R106 x2 y2 2.2k
R98 y2 0 47
Q20 y2 b20 mo s
R109 env2 b20 220k
D19 g e21 d
C21 e21 0 {c21}
RV11 e21 r111 {pot(500e3, decay)}
R111 r111 0 56k
R100 e21 env2 100k
C23 env2 0 {c21}
X18a 0 mo out amp
RV12 mo out {pot(50e3, level)}
R190 noise na 22k
C161 na 0 0.0047u
C51 na nb 0.0047u
C52 nb nc 0.0047u
R192 nc 0 220k
X27b nc hn hn amp
R191 nb hn 10k
C53 hn h53 0.047u
R195 h53 nd 1k
R199 nd 0 47
Q33 nd b33 nn s
R194 hn nn {r194}
X27a 0 nn tn amp
R193 nn tn 22k
D26 g ng d
C54 ng 0 {c54}
R198 ng c34 100k
Q34 c34 b34 0 q
R200 c34 b33 100k
D1 trig b34d d
R196 b34d b34 22k
R197 b34 0 10k
{mixed(mix)}"""

def clap(level=.5, accent=ACCENT, br=3.3, noise="0", trim=0.468):
    """`trim`: volts that TM leaves at the second base of the pair, below ground."""
    return f"""* hand clap
{models(br)}{trigger()}Vacc acc 0 {min(accent * (1 + 10 / 4.7) + 1.5, SWING)}
Bn noise 0 V={noise}
R215 trig b35 22k
R216 b35 0 10k
Q35 c35 b35 0 q
R210 c35 b36 22k
R211 acc b36 10k
Q36 g b36 acc p
R213 g p4 22k
R218 p4 vee 22k
R219 0 v1 4.7k
R217 v1 v2 4.7k
R214 v2 vee 4.7k
* AN6912: open collectors to -15 V
.subckt cmp p m o
B1 x 0 V=0.5-0.5*tanh((V(p)-V(m))*2000)
R1 x y 1k
C1 y 0 300p
S1 o vm y 0 sw
Vm vm 0 -14.9
.model sw sw(VT=0.5 VH=0 RON=60 ROFF=1g)
.ends
Xa v2 p4 n1 cmp
R229 n1 0 1meg
C62 n1 0 0.027u
Xb n1 v1 n2 cmp
R227 n2 p10 2.7k
R228 p10 0 5.6k
C64 n2 n3 0.001u
D55 vee n3 d
* drawn with a dot where this crosses the line from d to R222, which would short R221; then the last clap, which every recording has, can't come
R226 n3 b40 68k
R221 n5 b40 18k
Xc v1 n2 n4 cmp
R220 n4 0 82k
D54 n4 env1 d
Xd n6 p10 n5 cmp
R225 env1 n6 1meg
C63 n6 n5 220p
R222 n5 0 10k
C65 env1 0 0.47u
R223 env1 c40 330
Q40 c40 b40 vee q
R224 c40 b38a 470k
R238 b38a 0 15k
R235 acc e38 15k
Q38a cc b38a e38 p
Vtrim b38b 0 -{trim}
Q38b vee b38b e38 p
* BA662A: what flows into its control pin, a junction above -15 V, times the tanh of its input
Vctl cc vctl 0
Dctl vctl vee d
Bota 0 ota I=I(Vctl)*tanh((V(ip)-V(im))/0.0517)
R236 ip 0 1k
R208 noise bm 47k
R209 bm 0 10k
C42 bm bi 0.0047u
C43 bm bp 0.0047u
R207 bi bp 150k
X26b 0 bi bp amp
C56 bp c56 0.022u
R202 c56 im 39k
R201 im 0 1k
R237 ota 0 82k
C58 ota mo 0.001u
C55 bp c55 0.47u
R204 c55 q 1k
C57 q 0 0.47u
R205 q s 3.3k
R203 s 0 47
Q37 s b37 mo s
R234 b37 w 470k
C61 w 0 0.1u
D53 0 w d
R233 w v 470k
C59 v 0 0.1u
D52 g v d
X28a 0 mo out amp
RV20 mo out {pot(50e3, level)}
{mixed(12e3)}"""

def rim(level=.5, accent=ACCENT, br=3.3, r417="3.3k"):
    def ring(n, r, c, leg, out): return f"X{n} b m{n} o{n} amp\nRa{n} m{n} o{n} {r}\nCa{n} m{n} t{n} {c}\nCb{n} t{n} o{n} {c}\nRl{n} t{n} 0 {leg}\nRo{n} o{n} x {out}\n"
    return f"""* rim shot
{models(br)}{trigger()}Vacc acc 0 {min(accent * (1 + 10 / 4.7), SWING)}
C111 trig a 0.018u
D89 a a2 d
R396 a2 b 22k
R395 b 0 22k
R399 a b63 22k
R398 b63 0 10k
Q63 c63 b63 0 q
D90 k90 c63 d
R400 k90 b64 47k
R402 acc b64 1meg
Q64 c64 b64 acc p
R401 c64 env 2.7k
C119 env 0 0.047u
R403 env b65 1meg
{ring(1, "470k", "0.01u", "2.2k", "12k")}{ring(2, "330k", "0.027u", "2.2k", "12k")}{ring(3, "470k", "0.0047u", "2.2k", r417)}D91 0 x d
D92 x 0 d
R423 x y 12k
R418 y 0 680
Q65 y b65 mo s
X50a 0 mo o50 amp
RV19 mo o50 {pot(100e3, level)}
C120 mo o50 220p
C121 o50 h 0.01u
C122 h i 0.01u
R420 i 0 220k
X50b i n out amp
R419 n 0 4.7k
R421 n out 4.7k
R422 h n 22k
{mixed(12e3)}"""

VOICES = {"bass": 0, "snare": 1, "low": 2, "mid": 3, "high": 4, "rim": 5, "clap": 6}
RATE = 192_000
def noise(ms, seed=1):
    """The shift register's bits, 0 or 15 V, as means over 8 us."""
    v = 15 * np.random.default_rng(seed).binomial(4, .5, int(ms / 8e-3)) / 4
    return "PWL(" + "\n+ ".join(" ".join(f"{i * 8e-6:.7g} {x:.4g}" for i, x in list(enumerate(v))[k:k + 8]) for k in range(0, len(v), 8)) + ")"
def tran(net, step, ms, columns):
    """`spice.run` from rest for `ms`, which also fails if ngspice stopped before the end: its exit code doesn't tell."""
    r = spice.run(net, f"tran {step} {ms}m 0 {step}", columns)
    if r[-1, 0] < (ms - .1) * 1e-3: sys.exit(f"ngspice stopped at {r[-1, 0] * 1e3:.2f} of {ms} ms: {net[:60]}")
    return r
def drawn(voice, ms, loud, accent=ACCENT, **knobs):
    """Volts at the voice's output with LEVEL open, `ms` from the trigger on."""
    net = {"bass": bass, "snare": snare, "rim": rim, "clap": clap}.get(voice) or (lambda **k: tom(voice, **k))
    net = net(level=1, accent=accent, **knobs)
    if loud: net = net.replace("Bn noise 0 V=0", "Vn noise 0 " + noise(ms + 1))
    r = tran(net, "10u", ms + 1, "v(out)")
    return np.interp(np.arange(int(ms * RATE / 1000)) / RATE + 1e-3, r[:, 0], r[:, 1])
def played(jobs):
    """The same from the plug-in's own code."""
    import os, pathlib, subprocess, tempfile
    with tempfile.TemporaryDirectory() as d:
        for i, (voice, ms, loud, knobs) in enumerate(jobs):
            k = dict(voice=VOICES[voice], noise=int(loud), accent=ACCENT, again=0) | knobs
            pathlib.Path(d, f"{i}.job").write_text(f"{RATE}.0\n" + "".join(f"{n} {x}\n" for n, x in k.items()))
            np.zeros(int(ms * RATE / 1000)).tofile(f"{d}/{i}.in")
        subprocess.run(["cargo", "test", "-q", "-p", "drumr83", "plays_for_a_script", "--", "--nocapture"], cwd=spice.ROOT, env=os.environ | {"PLAY": d}, check=True, stdout=subprocess.DEVNULL)
        return [np.fromfile(f"{d}/{i}.out") for i in range(len(jobs))]
def bands(y, edges=(40, 150, 400, 1000, 2500, 6000, 15000)):
    p, f = np.abs(np.fft.rfft(y * np.hanning(len(y)))) ** 2, np.fft.rfftfreq(len(y), 1 / RATE)
    return np.array([10 * np.log10(p[(f >= a) & (f < b)].sum() + 1e-12) for a, b in zip(edges, edges[1:])])
SETTINGS = {"bass": [dict(tune=t, attack=a, decay=d) for t, a, d in ((.5, .5, .5), (1, 1, .3), (0, 0, 1), (.8, 1, 0))],
            "snare": [dict(tune=t, tone=o, snappy=s) for t, o, s in ((.5, .5, .5), (1, 0, 1), (0, 1, .2))], "rim": [{}], "clap": [{}]}
def settings_of(voice): return SETTINGS.get(voice, [dict(tune=t, decay=d) for t, d in ((.5, .5), (1, 0), (0, 1))])
# in place of the noise, so that both get the same: its mean, and a tone that every filter lets through
TONE = 1100
def numbers():
    """One line for each stroke: voice, knobs, and the volts at each half millisecond from the trigger on, for 60 ms."""
    jobs = [(v, k | dict(accent=a)) for v in VOICES for k in settings_of(v) for a in (ACCENT, PLAIN) if v != "clap" or a == ACCENT]
    def stroke(voice, k):
        net = {"bass": bass, "snare": snare, "rim": rim, "clap": clap}.get(voice) or (lambda **k: tom(voice, **k))
        net = net(level=1, **k).replace("Bn noise 0 V=0", f"Bn noise 0 V=7.5+7.5*sin({2 * np.pi * TONE}*(time-1m))")
        r = tran(net, "5u", 61, "v(out)")
        return np.interp(np.arange(120) * .5e-3 + 1e-3, r[:, 0], r[:, 1])
    lines = [f"{v} {' '.join(f'{n}={x}' for n, x in k.items())}: {' '.join(f'{x:.4g}' for x in y)}\n" for (v, k), y in zip(jobs, spice.together(stroke, jobs))]
    (spice.ROOT / "plugins/drumr83/src/kit/ngspice.txt").write_text("".join(lines))

# Hi-hats, crash and ride, from the printed values. Their memory has dice in it here, so that no sound of the plug-in's is in what its test expects.
def dice(count):
    """Six bits for each address."""
    s, all = 1, []
    for _ in range(count):
        s = (s * 1103515245 + 12345) % 2 ** 31
        all.append(s >> 16 & 63)
    return all
def steps(volts, hz):
    """A converter's staircase, a step at each tick of `hz` from 1 ms on. The first of `volts` is what it has before."""
    at = [f"0 {volts[0]:.6g}"]
    for i, (a, b) in enumerate(zip(volts, volts[1:])): at.append(f"{1e-3 + i / hz - 5e-8:.9g} {a:.6g} {1e-3 + i / hz + 5e-8:.9g} {b:.6g}")
    return "PWL(" + "\n+ ".join(at) + ")"
def turned_down(hz, accent, hold, current):
    """What the three have alike: a converter of 5 V behind 5k, the transistor that turns it down, the pair that makes its current, two low-passes and LEVEL. `current`: the parts that lead to `mi`.
    The op-amps are a thousand times faster than an M5218, as the plug-in takes them for ideal: a real one is some 50 kHz wide behind Q85, which shows in the crash above 8 kHz."""
    return f"""* memory voice
{models().replace("C1 x 0 100p", "C1 x 0 0.2p")}Vlo five 0 5
Vdac dac0 0 {steps([2.5] + [5 * n / 64 for n in dice(int(.061 * hz))], hz)}
Rdac dac0 dac 5k
Cin dac k 10u
Rin k 0 22
Vacc acc0 0 {accent}
Racc acc0 acc 5k
Ra acc ba 4.7k
Rh five ba {hold}
Rrun five ba 2.2k
Rb five bb 100
Qa mi ba ee p
Xi five mi oi amp
Ci mi oi 1n
Re oi ee 2.2k
{current}
Xo 0 me t amp
Rf me t 47k
R1 t f1 5.6k
R2 f1 g1 5.6k
C1 g1 0 1000p
C2 f1 e1 1200p
Q1 vcc g1 e1 q
Rq1 e1 vee 10k
R3 e1 f2 5.6k
R4 f2 g2 5.6k
C3 g2 0 390p
C4 f2 e2 2700p
Q2 vcc g2 e2 q
Rq2 e2 vee 10k
Xl 0 mo out amp
RVl mo out {pot(50e3, 1)}
"""
def hat(accent, open, closed=None):
    """`open` and `closed`: how much of VR23's and VR21's track is in; without `closed` the open one sounds. The trigger has just ended."""
    return turned_down(30e3, accent, 150, f"""Vt trig 0 PULSE(5 0 1m 1u 1u 1 2)
R454 trig b74 22k
R455 b74 0 10k
Q74 d b74 0 q
C135 d 0 1u
R452 five r452 100k
RV23 r452 d {pot(1e6, open)}
Vch ch 0 {0 if closed is None else 5}
R447 ch b72 22k
R448 b72 0 10k
Q72 c72 b72 0 q
R449 c72 b73 22k
R450 b73 five 10k
Q73 c73 b73 five p
R451 c73 r451 10k
RV21 r451 d {pot(100e3, closed or 0)}
R453 d mi 220k
Qb cb bb ee p
R485 cb b85 10k
Q85 k b85 me s
C134 e2 c134 0.01u
R444 c134 mo 22k""")
def cymbal(accent, tune, envelope):
    """`tune`: how much of VR25's track is out. The clock is 1 / 2.2 RC, halved, which gives the notes' 28.8 to 71 kHz. `envelope`: 270k in the crash, 470k in the ride."""
    hz = 1 / (2.2 * (6.8e3 + 10e3 * (1 - tune)) * 470e-12) / 2
    return turned_down(hz, accent, 220, f"""Vfall fall0 0 {steps([5 * n / 64 for n in [0, *range(64)]], hz / 512)}
Rfall fall0 fall 5k
R432 fall mi {envelope}
Qb b71 bb ee p
Q71 k b71 me s
C132 e2 c132 10u
R445 c132 mo 22k""")
def metal():
    """One line for each stroke, as in `numbers`, from the first address on."""
    jobs = [("hat", hat, dict(accent=5.0, open=.3)), ("hat", hat, dict(accent=4.04, open=1.0, closed=.5)), ("hat", hat, dict(accent=5.0, open=0.0, closed=0.0)),
            ("crash", cymbal, dict(accent=5.0, tune=1.0, envelope="270k")), ("ride", cymbal, dict(accent=4.04, tune=.25, envelope="470k"))]
    def stroke(name, net, k):
        r = tran(net(**k), "1u", 61, "v(out)")
        return np.interp(np.arange(120) * .5e-3 + 1e-3, r[:, 0], r[:, 1])
    lines = [f"{v} {' '.join(f'{n}={x}' for n, x in k.items() if n != 'envelope')}: {' '.join(f'{x:.5g}' for x in y)}\n" for (v, _, k), y in zip(jobs, spice.together(stroke, jobs))]
    (spice.ROOT / "plugins/drumr83/src/kit/metal/ngspice.txt").write_text("".join(lines))

def table(voice):
    """Without noise: how much of the drawing's sound is left when ours is taken away, and peaks. With it, the bands' levels, for no two bursts are the same."""
    settings = settings_of(voice)
    jobs = [(voice, 150, False, k | dict(accent=a)) for k in settings for a in (ACCENT, PLAIN)] if voice != "clap" else []
    loud = [(voice, 150, True, k) for k in settings] if voice != "rim" else []
    theirs = spice.together(lambda v, ms, loud, k: drawn(v, ms, loud, **k), jobs + loud)
    for (_, _, n, k), a, b in zip(jobs + loud, theirs, played(jobs + loud)):
        said = " ".join(f"{x} {y}" for x, y in k.items())
        if n: print(f"{voice}, noise; {said}: ours less the drawing's in dB, 40 Hz to 15 kHz, first 40 ms", (bands(b[:RATE // 25]) - bands(a[:RATE // 25])).round(1), "then", (bands(b[RATE // 25:]) - bands(a[RATE // 25:])).round(1), f"peak {np.abs(a).max():.2f} {np.abs(b).max():.2f} V")
        else: print(f"{voice}; {said}: peak {np.abs(a).max():.3f} V, ours {np.abs(b).max():.3f}; what differs {spice.db(np.std(a - b) / np.std(a)):.1f} dB")

def twice(voice):
    """How much louder a second stroke is than the first, in dB for each 3 ms from the stroke on."""
    knobs, gaps = settings_of(voice)[0], (30, 50, 80, 120)
    def stroke(gap):
        net = {"bass": bass, "snare": snare, "rim": rim, "clap": clap}.get(voice) or (lambda **k: tom(voice, **k))
        pulses = f"Vt trig 0 PWL(0 0 1m 0 1.001m 5 3.001m 5 3.002m 0 {gap + 1}m 0 {gap + 1.001}m 5 {gap + 3.001}m 5 {gap + 3.002}m 0)\n"
        net = net(level=1, **knobs).replace(trigger(), pulses).replace("Bn noise 0 V=0", "Vn noise 0 " + noise(gap + 42))
        r = tran(net, "10u", gap + 41, "v(out)")
        return np.interp(np.arange((gap + 40) * RATE // 1000) / RATE + 1e-3, r[:, 0], r[:, 1])
    def more(y, gap):
        loud = lambda at: np.array([10 * np.log10(np.mean(y[(at + k) * RATE // 1000:(at + k + 3) * RATE // 1000] ** 2) + 1e-9) for k in range(0, 36, 3)])
        return (loud(gap) - loud(0)).round(1)
    for gap, a, b in zip(gaps, spice.together(stroke, [(g,) for g in gaps]), played([(voice, g + 40, True, knobs | dict(again=g)) for g in gaps])):
        print(f"{voice}, {gap} ms later: the drawing", more(a, gap), "ours", more(b, gap))

if __name__ == "__main__":
    import os
    spice.AT_ONCE = int(os.environ.get("SYNTH_CORES", 4))
    if sys.argv[1:] == ["numbers"]: numbers()
    elif sys.argv[1:] == ["metal"]: metal()
    elif sys.argv[1:2] == ["twice"]:
        for v in sys.argv[2:] or VOICES: twice(v)
    else:
        for v in sys.argv[1:] or VOICES: table(v)
