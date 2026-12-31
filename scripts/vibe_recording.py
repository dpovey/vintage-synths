#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy", "soundfile", "numba"]
# ///
"""The model of the Uni-Vibe's lamp and stages against a recording of an original: a chord that rings on while the effect moves it.

  scripts/vibe_recording.py FILE.wav [START SECONDS]

Each partial of the chord is followed on its own, its slow decay taken away, and the turns laid over each other. The model gets the speed that is found
in the recording and is tried at each INTENSITY; only the moment at which its turn starts is free. That and the choice of INTENSITY can make anything agree
a little, so three controls get the same freedom: the model run backwards, its partials exchanged at random, and a plain sweep, as quick up as down. For notes/phase-se68.md, which names the recordings.
"""
import sys
import numpy as np
import fxmatch_sound as sound
import vibe_lamp as lamp
import vibe_notches as notch
from fxmatch_sound import MOMENTS, WINDOW, level


def model(hz, intensity, f, sr):
    ohms = lamp.sensors(lamp.pack(*lamp.IN_USE), hz, intensity, 2 * MOMENTS)[0] * 1e6
    y = np.array([np.abs(1 + notch.wet(r, f)) for r in ohms.T]).T
    # as blurred as the recording is by the window that looks at it
    blur = np.hanning(max(1, round(WINDOW * hz / sr * 2 * MOMENTS)) + 2)
    y = np.array([np.convolve(np.tile(e, 3), blur / blur.sum(), "same")[2 * MOMENTS:4 * MOMENTS:2] for e in y])
    return level(y) - level(y).mean(1, keepdims=True), ohms


def even_sweep(ohms, f):
    y = np.array([level(1 + notch.wet(np.full(4, r), f)) for r in ohms]).T
    return y - y.mean(1, keepdims=True)


def main(file, start=0., seconds=None):
    x, sr = sound.load(file, start, seconds)
    f = sound.partials(x, sr)
    hz, real, apart = sound.turns_of(x, sr, f)
    print(f"{hz:.2f} turns a second; partials at {np.round(f).astype(int).tolist()} Hz")
    print(f"they move by {sound.rms(real):.1f} dB rms, and odd turns differ from even ones by {apart:.1f}")
    ours = {i: model(hz, i, f, sr) for i in (3, 4, 5, 6, 7, 8, 8.5, 9, 9.5, 10)}
    for intensity, (y, ohms) in ours.items():
        off, alike = sound.match(y, real)
        print(f"INTENSITY {intensity:4}: {off:.1f} dB off, correlation {alike:.2f}; sensor 1 from {ohms[0].min() / 1e3:.0f} k to {ohms[0].max() / 1e6:.2f} M")
    backwards, mixed = sound.controls([y for y, _ in ours.values()], real)
    turn = .5 + .5 * np.cos(2 * np.pi * np.arange(MOMENTS) / MOMENTS)
    plain = max(sound.match(even_sweep(low * (high / low) ** turn, f), real)[1] for low in (8e3, 18e3, 40e3, 80e3) for high in (.3e6, .8e6, 2e6, 4e6))
    print(f"controls, the best correlation of each: backwards {backwards:.2f}; partials exchanged {np.median(mixed):.2f}, at most {max(mixed):.2f} of 100; a plain sweep {plain:.2f}")


if __name__ == "__main__":
    main(sys.argv[1], *map(float, sys.argv[2:4]))
