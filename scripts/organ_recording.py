# /// script
# dependencies = ["numpy"]
# ///
"""The one recording of a Vox Continental that was found against Organ-Vo66, for notes/organ-vo66.md, which names it.

  ffmpeg -i Vox_Continental.ogg -ac 1 -c:a pcm_f32le -f f32le -ar 48000 RECORDING.f32
  uv run scripts/organ_recording.py RECORDING.f32

Run scripts/check.sh organvo66 first: our side is the plug-in itself, through the offline host. The A that is held from 20 to 24 s is taken here as the key A3.
"""
import os, sys, tempfile
from pathlib import Path
import numpy as np
from render import render

RATE = 48000
theirs = np.fromfile(Path(sys.argv[1]).resolve(), dtype="<f4").astype(float)
os.chdir(Path(__file__).resolve().parent.parent)
db = lambda x: 20 * np.log10(max(x, 1e-9))

def line(y, hz):
    """The loudest within 1 % of `hz`, as the recorded one isn't quite at 440."""
    t, w = np.arange(len(y)) / RATE, np.hanning(len(y))
    return max(abs(np.mean(y * w * np.exp(-2j * np.pi * hz * k * t))) * 4 for k in np.linspace(0.994, 1.006, 25))

def ours(seconds=1.5, **values):
    with tempfile.TemporaryDirectory() as d:
        raw = Path(d, "x")
        render("organvo66", {"name": "x", "values": dict(volume=1, **values)}, "57:3", "run", 0.1, "raw", raw)
        y = np.fromfile(raw, dtype="<f4").astype(float)[::2]
    return y[RATE:int((1 + seconds) * RATE)]

def vibrato(y, hz):
    """Times a second, and cents either way, of the partial at `hz`."""
    t = np.arange(len(y)) / RATE
    z = y * np.exp(-2j * np.pi * hz * t)
    w = np.hanning(int(0.03 * RATE)); z = np.convolve(z, w / w.sum(), "same")
    f = np.diff(np.unwrap(np.angle(z))) * RATE / 2 / np.pi
    cents = 1200 * np.log2(1 + np.clip(f, -60, 60) / hz)[int(0.05 * RATE):-int(0.05 * RATE)]
    cents = np.clip(cents - np.median(cents), -60, 60) * np.hanning(len(cents))
    s = abs(np.fft.rfft(cents, 1 << 20)) * 4 / len(cents); at = np.fft.rfftfreq(1 << 20, 1 / RATE)
    i = np.argmax(np.where((at > 3) & (at < 12), s, 0))
    return at[i], s[i]

AT = 110, 330, 550, 770
print("the lowest note's harmonics against its first, dB:   ", *(f"{hz:6} Hz" for hz in AT[1:]))
piece = theirs[int(22.4 * RATE):int(23.2 * RATE)]
print(f"{'the recording':54}", *(f"{db(line(piece, hz) / line(piece, 110)):9.1f}" for hz in AT[1:]))
for name, flutes, reeds in (("Flutes alone", 8, 0), ("both", 8, 8), ("Flutes 8, Reeds 2", 8, 2), ("Reeds alone", 0, 8)):
    y = ours(feet16=8, feet8=8, feet4=8, mixture=8, flutes=flutes, reeds=reeds)
    print(f"{'Organ-Vo66, ' + name:54}", *(f"{db(line(y, hz) / line(y, 110)):9.1f}" for hz in AT[1:]))
for a, b in ((24.6, 28), (28, 32), (32, 36)): print(f"the recording's vibrato from {a} to {b} s: {'%.2f Hz, %.1f cents either way' % vibrato(theirs[int(a * RATE):int(b * RATE)], 880)}")
for speed in (0.3, 0.37, 0.5): print(f"ours with VIBRATO SPEED at {speed}: {'%.2f Hz, %.1f cents either way' % vibrato(ours(1.9, feet16=8, feet8=8, feet4=8, mixture=8, flutes=8, reeds=0, vibrato=1, speed=speed), 880)}")
