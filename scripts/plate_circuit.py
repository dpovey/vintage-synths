# /// script
# dependencies = ["numpy"]
# ///
"""The EMT 140's valve amplifier V 54 in ngspice, typed from EMT's drawing of the mono one (its stereo sister prints .08 uF where this one has 70 nF, which makes up to 0.8 dB), to hold `out_of_plate` and
`into_plate` of `crates/synth-dsp/src/fx/plate_steel.rs` against. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/plate_circuit.py           dB over 1 kHz, by frequency: the numbers in plate_tests.rs; and the bass switch

Ours is a sum for valves that only amplify. Here each valve is a current that follows its grid's volts, with its own inner resistance, its cathode's parts and its
couplings as drawn, so what the valves lack is in it. The pickup is a source behind its own 500 pF. Small signals only: EMT promises under 1 % of distortion at full drive.
"""
import numpy as np
from spice import run

# the pickup, V1 and V2 (EF 804 S), then V3a and V3b (E 80 CC)
OUT = """* V 54, the way out
Vi in 0 AC 1
Cm in g1 500p
C68 g1 0 1n
Cx g1 0 330p
R58 g1 0 3meg
* V1: cathode on 1 k and the feedback; anode 220 k
G1 a1 k1 g1 k1 1.4m
Ra1 a1 k1 2.5meg
R57 k1 0 1k
C66 k1 n66 30n
R52 n66 0 200
C64 k1 0 1n
R54 a1 0 220k
C43 a1 g2 10n
R50 g2 0 1meg
G2 a2 k2 g2 k2 1.4m
Ra2 a2 k2 2.5meg
R49 k2 0 1.8k
C48 k2 0 50u
R45 a2 0 220k
* the feedback
C22 a2 m 7n
R40 a2 q 300k
C49 q m 0.1u
R51 m k1 50k
C67 m k1 100p
* to the level control and the second valve
C39 a2 g3 0.1u
R41 g3 0 100k
G3 a3 k3 g3 k3 2.7m
Ra3 a3 k3 10k
R38 k3 0 4k
C37 k3 0 50u
R36 a3 0 220k
C35 a3 s 10n
R31 s 0 1meg
R34 s g4 300k
R33 g4 b4 0.5meg
C32 g4 b4 30p
C18 b4 a4 50n
G4 a4 k4 g4 k4 2.7m
Ra4 a4 k4 10k
R28 k4 0 1k
C27 k4 0 50u
L26 a4 0 85
C25 a4 o 2u
* the transformer, 9:1, into 600 ohms
Rl o 0 48.6k
"""
def into(switch):
    c = [None, "35n", "18n", "10n"][switch]
    return f"""* V 54, the way in
Vs top n AC 1
{'Rs top p 1m' if c is None else f'Cs top p {c}'}
* the level control, all the way up
R15 p n 50k
R65 p g 1k
R13 n 0 4k
C14 n 0 70n
R20 n f 40k
C19 f a 0.5u
G1 a k g k 11m
Ra a k 300k
R11 k 0 100
C12 k 0 50u
* the coil's 12.5 ohms through 26:1; the transformer's own coil is taken as large
Rl a 0 8.45k
"""
HZ = [50, 100, 200, 500, 1000, 2000, 5000, 10000, 15000]
def level(net, node):
    d = np.array([run(net, f"ac lin 1 {f} {f}", f"vm({node})")[0][1] for f in HZ])
    return 20 * np.log10(d)
if __name__ == "__main__":
    show = lambda name, y: print(f"{name:30}", ", ".join(f"{x:.2f}" for x in y))
    show("Hz", HZ)
    way_out = level(OUT, "a2"); show("out of the plate, to V2", way_out - way_out[4]); print(f"   at 1 kHz {way_out[4]:.2f} dB")
    whole = level(OUT, "o"); show("   to the output", whole - whole[4])
    way_in = level(into(0), "a"); show("into the plate", way_in - way_in[4]); print(f"   at 1 kHz {way_in[4]:.2f} dB")
    for s in (1, 2, 3): show(f"   switch at {s}, over 0", level(into(s), "a") - way_in)
