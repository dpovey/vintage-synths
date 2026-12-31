#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""The guitar in the pedals' demos, and the amplifier after them.

  uv run scripts/guitar.py amp IN.wav OUT.wav [--drive DB] [--gain DB]    without --drive the amplifier stays clean
  uv run scripts/guitar.py cut FOLDER       makes demo/guitar-*.wav and scripts/measured/guitar-amp.txt again, from P3_music.zip of the source unpacked in FOLDER

Guitar and amplifier are from Guitar-TECHS (Pedroza Villalobos, Taheri, Abreu, Corey and Roman, 2025), CC BY 4.0, https://zenodo.org/records/14963133: a Sire T7, recorded at its output and, at the same time, by
a microphone at the Orange CR-12 it played through. The phrases are cut from that output, before the amplifier, as a pedal hears it; only their last 50 ms are faded.

The clean amplifier is that Orange's tone: how much louder the microphone heard each pitch than the guitar gave it, averaged over an octave. That fills two narrow
gaps at 1.3 and 4 kHz, probably reflections on the way to the microphone, which would lie in the wah's range. The overdrive isn't a model of any amplifier: less bass, one valve-like curve that bends one side sooner than the other, then the same tone.
"""
import argparse
from pathlib import Path
import numpy as np
from scipy import signal
from scipy.io import wavfile

SR = 48000
CURVE = Path("scripts/measured/guitar-amp.txt")
# name, the piece in the source, seconds in it
PHRASES = [("chords", 6, 0), ("lead", 8, 0)]
LONG_S = 8
FINER = 8       # the curve's harmonics up to 192 kHz are kept from folding back


def read(path):
    sr, x = wavfile.read(path)
    assert sr == SR, f"{path} is at {sr} Hz"
    full = 1 if x.dtype.kind == "f" else np.iinfo(x.dtype).max + 1
    return (x if x.ndim == 1 else x[:, 0]) / full


def tone():
    """The amplifier's tone as a filter with as little delay as that tone allows."""
    hz, level = np.loadtxt(CURVE).T
    n = 8192
    f = np.fft.rfftfreq(n, 1 / SR)
    y = np.interp(np.log(np.maximum(f, 1)), np.log(hz), level, left=np.nan)
    y = np.where(np.isnan(y), level[0] - 12 * np.log2(hz[0] / np.maximum(f, 5)), y)     # 12 dB an octave below what was measured
    c = np.fft.irfft(y * np.log(10) / 20, n)
    c[1:n // 2] *= 2; c[n // 2 + 1:] = 0
    h = np.fft.irfft(np.exp(np.fft.rfft(c, n)), n)[:2048]
    return h * np.hanning(4096)[2048:]


def amp(x, drive, gain):
    if drive is not None:
        x = signal.sosfilt(signal.butter(1, 120, "high", fs=SR, output="sos"), x)
        x = signal.resample_poly(x, FINER, 1)
        lean = .25
        x = np.tanh(10 ** (drive / 20) * x + lean) - np.tanh(lean)
        x = signal.resample_poly(x, 1, FINER)
        x = signal.sosfilt(signal.butter(1, 20, "high", fs=SR, output="sos"), x)
    return signal.fftconvolve(x, tone())[:len(x)] * 10 ** (gain / 20)


def cut(folder):
    curves, n = [], 8192
    f = np.fft.rfftfreq(n, 1 / SR)
    at = 50 * 2 ** (np.arange(0, 25) / 3)
    for i in range(1, 13):
        a, b = (read(next(Path(folder).rglob(f"{k}_{i:02}.wav"))) for k in ("directinput", "micamp"))
        m = min(len(a), len(b))
        late = int(np.argmax(np.abs(signal.correlate(b[:m], a[:m], method="fft")))) - (m - 1)
        a, b = a[:m - late], b[late:m]
        _, both = signal.csd(a, b, SR, nperseg=n)
        _, own = signal.welch(a, SR, nperseg=n)
        gain = np.abs(both / own) ** 2
        curves.append([10 * np.log10(np.mean(gain[(f > c / 2 ** .5) & (f < c * 2 ** .5)])) for c in at if c < 12800])
    y = np.mean(curves, 0)
    y -= y[np.argmin(np.abs(at - 800))]
    lines = [f"{h:.0f} {v:.1f}" for h, v in zip(at, y)]
    CURVE.write_text("# source: Guitar-TECHS, CC BY 4.0, https://zenodo.org/records/14963133: the microphone against the guitar's own output, the mean of twelve pieces, by scripts/guitar.py\n"
                     "# hertz, dB against 800 Hz\n" + "\n".join(lines) + "\n")
    for name, i, start in PHRASES:
        x = read(next(Path(folder).rglob(f"directinput_{i:02}.wav")))[int(start * SR):int((start + LONG_S) * SR)]
        x[-2400:] *= np.linspace(1, 0, 2400)
        wavfile.write(f"demo/guitar-{name}.wav", SR, np.round(x * 32767).astype(np.int16))


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="do", required=True)
    a = s.add_parser("amp"); a.add_argument("source"); a.add_argument("to"); a.add_argument("--drive", type=float); a.add_argument("--gain", type=float, default=0)
    s.add_parser("cut").add_argument("folder")
    o = p.parse_args()
    if o.do == "cut":
        cut(o.folder)
    else:
        y = amp(read(o.source), o.drive, o.gain)
        top = np.abs(y).max()
        assert top < 1, f"{o.to} would clip: its peak is {top:.2f}"
        print(f"{o.to}: peak {top:.2f}, {20 * np.log10(np.sqrt(np.mean(y ** 2))):.1f} dB rms")
        wavfile.write(o.to, SR, np.round(np.repeat(y[:, None], 2, 1) * 32767).astype(np.int16))
