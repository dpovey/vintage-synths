#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy", "soundfile"]
# ///
"""A recording through a real Big Muff against Fuzz-Eh70's four versions, for notes/fuzz-eh70.md, which names the recording and says what was left open.

  uv run scripts/muff_recording.py DRY.wav WET.wav [START SECONDS]

The recording doesn't say which version it is, where TONE stood, how loud the dry sound went in, or what the pedal was plugged into. So all of these are tried: each version with
SUSTAIN at 0.4 to 0.6, TONE at half, three quarters and full, five peaks from 0.3 to 3 V, and behind it nothing or a high-pass of 100 to 400 Hz, as a line input makes with the
pedal's output capacitor. It prints the best of each version, with and without that high-pass: dB rms off over octaves and moments, as `fxmatch.py pair` counts them, and by octave
from 63 Hz to 8 kHz.
"""
import itertools, sys
import numpy as np
from scipy import signal
import fxmatch_sound as sound
import spice
from muff_circuit import UNIT, VERSIONS

RAISED = 4
def main(dry, wet, start=0, seconds=8):
    (dry, wet), rate = sound.loads([dry, wet], start=float(start), seconds=float(seconds))
    x = signal.resample_poly(dry, RAISED, 1) / np.abs(dry).max()
    tries = list(itertools.product(range(4), (.4, .5, .6), (.5, .75, 1), (.3, .6, 1, 1.7, 3)))
    found = []
    for (version, sustain, tone, volts), y in zip(tries, spice.played(UNIT, [(dict(version=i, sustain=s, tone=t), v * x, RAISED * rate) for i, s, t, v in tries])):
        y = signal.resample_poly(y, 1, RAISED)[:len(wet)]
        for hz in (0, 100, 160, 250, 400):
            z = signal.sosfilt(signal.butter(1, hz, "high", fs=rate, output="sos"), y) if hz else y
            c = sound.compared(dry, wet, z, rate)
            found.append((c["rms"], version, hz, f"SUSTAIN {sustain}, TONE {tone}, {volts} V, " + (f"high-pass {hz} Hz" if hz else "nothing behind it"), c["bands"]))
    print(f"the dry sound: {sound.compared(dry, wet, dry, rate)['rms']:.1f} dB off")
    for (i, name), behind in itertools.product(enumerate(VERSIONS), (True, False)):
        rms, _, _, how, bands = min((f for f in found if f[1] == i and bool(f[2]) == behind), key=lambda f: f[0])
        print(sound.row(f"{name}", bands) + f"   {rms:.1f} dB off: {how}")

if __name__ == "__main__":
    if len(sys.argv) not in (3, 5): sys.exit(__doc__)
    main(*sys.argv[1:])
