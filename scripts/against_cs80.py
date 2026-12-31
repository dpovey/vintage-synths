#!/usr/bin/env python3
"""Twin-Y77 beside recordings of a CS-80, measured in the same way. notes/recordings.md has the results and where the recordings are from.

  uv run --with numpy --with scipy --with soundfile scripts/against_cs80.py PACKS [BUNDLES ...]

PACKS holds the Freesound packs, each unpacked in a folder named by its number. BUNDLES are builds as scripts/check.sh leaves them in
target/bundle, the default. Each line is the CS-80 and then every build: the mean over the keys and their standard deviation.
"""
import os, re, sys, tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.signal import welch

from cores import AT_ONCE
from against_recording import SETTLE, db, harmonics, pitch
from render import render

KEYS = 48, 55, 60, 65, 72, 76
# a fixed tone's pack, layer and button; then what is read from it
TONES = {"String 1": (29625, 1, 0), "String 3": (29610, 1, 1), "Flute": (29627, 1, 3), "String 4": (29609, 2, 1), "Brass 1": (29620, 1, 2), "Brass 2": (29634, 2, 2),
         "E piano": (29622, 1, 4), "Clavi 1": (29616, 1, 5), "Harpsi 1": (29630, 1, 6), "Bass": (29628, 2, 4), "Clavi 2": (29633, 2, 5), "Harpsi 2": (29619, 2, 6),
         "Organ 2": (29629, 2, 7), "Guitar 2": (29621, 2, 8)}
RISES = "String 1", "String 3", "Flute", "String 4", "Brass 1", "Brass 2"
FALLS = "E piano", "Clavi 1", "Harpsi 1", "Bass", "Clavi 2", "Harpsi 2", "Organ 2", "Guitar 2"
OPEN = {"i_saw": 0, "i_lpf": 10, "i_al": 0, "i_a": 0, "i_s": 10, "i_level": 10}
WAVES = {"Sine": (29632, {**OPEN, "i_sine": 10}), "Noise": (29626, {**OPEN, "i_noise": 10}), "Saw": (29608, {**OPEN, "i_saw": 1}), "PWM": (29607, {**OPEN, "i_square": 1, "i_pwm": 10, "i_speed": 3})}


def sound(source, name, key):
    """A note from its start, and its rate and pitch. The packs sound an octave below their names."""
    pack = (TONES.get(name) or WAVES[name])[0]
    if source.name != "packs":
        if name in TONES:
            _, layer, button = TONES[name]
            values = {f"tone_{layer}": button, "mix": layer - 1}
        else:
            values = {**WAVES[name][1], "mix": 0}
        with tempfile.TemporaryDirectory() as d:
            render("twiny77", {"name": name, "values": {**values, "feet_1": 0, "feet_2": 0, "spread": 0, "volume": 0.4}}, f"{key}@127:{12 if name == 'Guitar 2' else 8}", "run", 0.1,
                   "wav", f"{d}/x.wav", bundles=source.resolve(), settle=SETTLE)
            x, sr = sf.read(f"{d}/x.wav")
        x = x[:-int(0.3 * sr), 0]
        floor = 0.0
    else:
        file = next(f for f in Path(os.environ["CS80_PACKS"], str(pack)).glob("*.wav") if re.search(rf"-{key}-[a-g]b?\d-vel", f.name))
        x, sr = sf.read(file)
        floor = np.sqrt(np.median(x[: int(0.35 * sr)] ** 2) * 2.2)
    n = int(0.004 * sr)
    e = np.sqrt(np.convolve(x * x, np.ones(n) / n, "same"))
    top = e[int(0.4 * sr) if floor else 0:].max()
    return x[max(0, np.argmax(e > max(0.02 * top, 3 * floor)) - n // 2):], sr, 440 * 2 ** ((key - 81) / 12), floor


def envelope(x, sr, hz, floor, least):
    """Level over whole periods, every 4 ms, without the hum and hiss under it. 1 at the top."""
    n = round(sr / hz) * int(np.ceil(least * hz))
    c = np.cumsum(np.r_[0, x * x])
    at = np.arange(0, len(x) - n, int(0.004 * sr))
    e = np.sqrt(np.maximum((c[at + n] - c[at]) / n - floor**2, 0))
    return e / e.max()


def measure(job):
    source, name, key = job
    x, sr, hz, floor = sound(source, name, key)
    if name == "Sine":
        s = x[int(0.4 * sr):int(1.4 * sr)]
        h = db(harmonics(s, sr, pitch(s, sr), 4))
        return {"Sine, 2nd harmonic, dB": h[1] - h[0], "Sine, 3rd harmonic, dB": h[2] - h[0]}
    if name == "Noise":
        f, p = welch(x[int(0.2 * sr):-int(0.1 * sr)], sr, nperseg=8192)
        band = lambda c: 10 * np.log10(p[(f > c / 2**0.25) & (f < c * 2**0.25)].mean())
        return {f"Noise at {c} Hz against 1 kHz, dB": band(c) - band(1000) for c in (200, 400, 3200)}
    if name == "PWM":
        n = round(3 * sr / hz)
        t, w = np.arange(n) / sr, np.hanning(n)
        s = x[int(0.2 * sr):-int(0.1 * sr)]
        saw, rate, *_ = sound(source, "Saw", key)
        saw = saw[int(0.4 * rate):int(1.4 * rate)]
        k = np.arange(1, 7)
        saw = np.abs(harmonics(saw, rate, pitch(saw, rate), 6)) * k  # what the filters do to the six is in it
        seen = np.array([[abs((s[a:a + n] * w * np.exp(-2j * np.pi * m * hz * t)).sum()) * m for m in k] for a in range(0, len(s) - n, sr // 100)]) / saw
        widths = np.arange(0.02, 0.501, 0.005)
        shapes = np.abs(np.sin(np.pi * widths[:, None] * k))
        shapes /= np.linalg.norm(shapes, axis=1, keepdims=True)
        return {"Narrowest pulse as it is modulated, %": 100 * np.percentile(widths[(seen @ shapes.T / np.linalg.norm(seen, axis=1, keepdims=True)).argmax(1)], 2)}
    e = envelope(x, sr, hz, floor, 0.008 if name in RISES else 0.02)
    s = 0.004
    if name in RISES:
        return {f"{name}: attack to 80 %, ms": 1000 * s * (np.argmax(e > 0.8) - np.argmax(e > 0.02))}
    fall = e[int(0.03 / s):]  # the filters have settled
    fall = fall[fall.argmax():] / fall.max()
    end = np.median(fall[int(0.6 * len(fall)):]) if name in ("Clavi 1", "Clavi 2", "Organ 2") else 0.0
    under = lambda level: s * np.argmax(fall < level) if (fall < level).any() else np.nan
    return {f"{name}: falls half way, s": under((1 + end) / 2), f"{name}: falls nine tenths, s": under(end + (1 - end) / 10), **({f"{name}: settles at": end} if end else {})}


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    os.environ["CS80_PACKS"] = str(Path(sys.argv[1]).resolve())
    builds = [Path(a).resolve() for a in sys.argv[2:]]
    os.chdir(Path(__file__).resolve().parent.parent)
    sources = [Path("packs"), *(builds or [Path("target/bundle").resolve()])]
    jobs = [(s, n, k) for n in ["Sine", "Noise", "PWM", *RISES, *FALLS] for s in sources for k in KEYS]
    seen = {}
    with ProcessPoolExecutor(AT_ONCE) as pool:
        for (source, _, _), got in zip(jobs, pool.map(measure, jobs)):
            for what, v in got.items():
                seen.setdefault(what, {}).setdefault(source, []).append(v)
    for what, by in seen.items():
        print(f"{what:46}", " | ".join(f"{np.nanmean(by[s]):8.3g} ± {np.nanstd(by[s]):<7.2g}" for s in sources))
