# /// script
# dependencies = ["numpy"]
# ///
"""The VCS3's reverberation mixer (EMS's drawing "Reverberation", board A) in ngspice, to hold `DRY`, `LEFT` and `OPENS` in `plugins/gride71/src/voice.rs` against.

ngspice shares no code with ours, only the parts' values and what is assumed about them (notes/gride71.md).
By the drawing a positive voltage makes it drier; `volts` below is counted as EMS's specification has it, positive for more of the springs.
Needs `ngspice` on the path.

  uv run scripts/vcs3_reverb_circuit.py
"""
import os, subprocess, sys, tempfile
import numpy as np

# both 2N5163 (N-channel; 0.4 to 8 V): what Q10 conducts wide open and the volts at which it shuts, then Q9's
OPEN, SHUT, OPEN9, SHUT9 = 3.7e-3, 3.5, 3e-3, 2.5

def gains(drawn, knob, drive=1.0, coil=0.0, open10=OPEN):
    """Out at R32 for 1 V before R16 and for 1 V from the pickup, with `drawn` volts at PB29 and the knob's slider at `knob` volts; and Q10's gate."""
    with tempfile.TemporaryDirectory() as f:
        path = os.path.join(f, "y")
        net = f"""* reverberation's mixer
.model p PNP(is=1e-14 bf=200)
.model j NJF(vto={-SHUT} beta={open10 / (2 * SHUT)})
.model i NJF(vto={-SHUT9} beta={OPEN9 / (2 * SHUT9)})
vp p 0 12
vm m 0 -9
* the amplifier, ideal: Q8's emitter takes the current of R16 and R18
vi i 0 dc 0 ac {drive}
ea a 0 i 0 {-100 / 15}
c11 a a1 2.5u
r20 a1 s 22k
r21 a t 5.6k
r22 t 0 68
vw g t dc 0 ac {coil}
j9 d g s i
r23 p d 6.8k
c13 p d 10n
q11 o d p p
c12 s s1 16u
rs s1 0 10meg
j10 s1 h 0 j
r24 s m 68k
r25 s o 10k
r26 o m 2.7k
c15 o o1 16u
r32 o1 out 220
rl out 0 1meg
q7 h b 0 p
r28 h b 27k
c14 h b 10n
r29 h m 10k
r30 p b 150k
r14 b pr 110k
vpr pr m 0
vk k 0 {knob}
r27 k b 68k
vc c 0 {drawn}
r31 c b 10k
.control
op
print v(h)
ac lin 1 1000 1000
print vr(out)
.endc
.end
"""
        r = subprocess.run(["ngspice", "-b"], input=net, capture_output=True, text=True, timeout=60)
    got = {k.strip(): float(v) for k, v in (l.split("=") for l in r.stdout.splitlines() if l.startswith(("v(h) =", "vr(out) =")))}
    if len(got) != 2: sys.exit(r.stdout[-1500:] + r.stderr[-1500:])
    return got["vr(out)"], got["v(h)"]

if __name__ == "__main__":
    print("volts at PB29  gate   dry     wet")
    for v in np.arange(-2.5, 2.01, .25):
        d, h = gains(v, 1.5); w, _ = gains(v, 1.5, 0, 1)
        print(f"{v:+.2f}         {h:+.2f}  {d:+.3f}  {w:+.2f}")
    for o in 2.5e-3, 3.7e-3, 5e-3: print("wide open", o, "dry", gains(-3, 1.5, open10=o)[0], "wet", gains(-3, 1.5, 0, 1, open10=o)[0])
