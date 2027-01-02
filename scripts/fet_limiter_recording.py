#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy", "soundfile"]
# ///
"""Recordings through a real 1176LN against Comp-Ur70, for notes/comp-ur70.md, which names them and says what was left open.

  uv run scripts/fet_limiter_recording.py FOLDER [NAME:START ...]     after scripts/check.sh compur70 has built the plug-in

FOLDER is the unpacked set. NAME is one of its dry sounds, such as gtr6, and START a second in it; ten seconds are compared. The real one had ATTACK and RELEASE at their slowest
and all four buttons in, with INPUT at 4 and OUTPUT at 7. How loud the sound is in volts isn't said, so INPUT is tried from -42 to -18 dB for each ratio,
and how loud it came out is taken out of the comparison. Then, at the INPUT that fits best, the times and OUTPUT elsewhere, and by how much ours is louder in each octave. Each line: dB rms off over octaves and moments as `fxmatch.py pair` counts them, and how the loudness moves: dB rms
between the two in blocks of 50 ms.
"""
import concurrent.futures as pool, os, pathlib, subprocess, sys, tempfile
import numpy as np
from scipy import signal
from scipy.io import wavfile
import fxmatch_sound as sound

HOST = ["target/auhost", "target/bundle/Comp-Ur70.component/Contents/MacOS/Comp-Ur70", "aufx:Cu70"]
SECONDS, RATE = 10, 48_000
# dB that INPUT takes away
LEVELS = [-42, -39, *range(-36, -25), -24, -21, -18]
MARKS = [48, 36, 30, 24, 18, 12, 6, 0]
REAL = dict(Ratio=4, Attack=.05, Release=0, Output=.5)

def knob(db):
    """Where INPUT stands for so many dB less."""
    return float(np.interp(db, [-m for m in MARKS], np.arange(1, 9) / 8))

def played(folder, file, settings):
    out = tempfile.mktemp(dir=folder, suffix=".raw")
    what = [x for k, v in settings.items() for x in ("set", f"{k}={v}")]
    subprocess.run([*HOST, *what, "feed", file, "run", str(SECONDS), "raw", out], check=True, capture_output=True)
    return np.fromfile(out, np.float32).reshape(-1, 2)[:, 0].astype(float)

def moves(x):
    n = RATE // 20
    return 10 * np.log10(np.mean(x[:len(x) // n * n].reshape(-1, n) ** 2, 1) + 1e-9)

def off(dry, wet, ours):
    d, w, o = (moves(x) for x in (dry, wet, ours))
    use = d > d.max() - 45
    gap = (o - w)[use]
    return sound.compared(dry, wet, ours, RATE)["rms"], float(np.std(gap))

def octaves(x, size=2048):
    """Power by blocks and octaves."""
    f = np.fft.rfftfreq(size, 1 / RATE)
    p = np.abs(np.fft.rfft(np.lib.stride_tricks.sliding_window_view(x, size)[::size // 2] * np.hanning(size), axis=1)) ** 2
    return np.stack([p[:, (f >= b / 2 ** .5) & (f < b * 2 ** .5)].sum(1) for b in sound.BANDS], 1)

def one(root, name, start, run, folder):
    dry, = root.glob(f"DRY/*/idmt-afx-{name}.input.wav"); wet, = root.glob(f"1176LN-Limiter/*/*/*idmt-afx-{name}.target.wav")
    (dry, wet), rate = sound.loads([dry, wet], start=start, seconds=SECONDS)
    full = np.abs(wet) >= .9999
    dry, wet = (signal.resample_poly(x, 160, 147) for x in (dry, wet))
    by, _, _ = sound.delay(dry, wet, RATE)
    wet = np.roll(wet, -by); full = np.roll(full[np.minimum(np.arange(len(wet)) * 147 // 160, len(full) - 1)], -by)
    file = f"{folder}/{name}-{start}.wav"
    wavfile.write(file, RATE, np.round(np.clip(dry, -1, 1) * 32767).astype(np.int16))
    def tried(settings):
        ours = played(folder, file, settings)[:len(dry)]
        late, _, _ = sound.delay(dry, ours, RATE)
        return off(dry, wet, np.roll(ours, -late))
    say = lambda what, got: print(f"  {what:44} {got[0]:5.2f} {got[1]:5.2f}")
    print(f"{name} from {start:g} s: the real one is {by} samples behind"); say("the dry sound", off(dry, wet, dry))
    def best_of(what, **change):
        settings = [{**REAL, "Input": knob(db), **change} for db in LEVELS]
        got = list(run.map(tried, settings))
        i = int(np.argmin([g[0] for g in got]))
        say(f"{what}, INPUT {LEVELS[i]} dB", got[i])
        j = int(np.argmin([g[1] for g in got]))
        say(f"  by loudness, INPUT {LEVELS[j]} dB", got[j])
        return settings[i], LEVELS[i], got
    at, best, got = best_of("all buttons")
    print("    by INPUT: " + ", ".join(f"{db} {g[0]:.1f} {g[1]:.1f}" for db, g in zip(LEVELS, got)))
    for i, ratio in enumerate(("4:1", "8:1", "12:1", "20:1")): best_of(ratio, Ratio=i)
    others = {"ATTACK at 7": dict(Attack=1), "RELEASE at 3": dict(Release=.333), "RELEASE at 5": dict(Release=.667), "RELEASE at 7": dict(Release=1), "OUTPUT 12 dB": dict(Output=.75), "OUTPUT 0 dB": dict(Output=1)}
    best_of("all buttons, RELEASE at 5", Release=.667)
    for what, g in zip(others, run.map(lambda c: tried({**at, **c}), others.values())): say(f"all buttons, INPUT {best} dB, {what}", g)
    ours = played(folder, file, at)[:len(dry)]
    c = sound.compared(dry, wet, np.roll(ours, -sound.delay(dry, ours, RATE)[0]), RATE)
    print(sound.row("octaves, Hz", []) + "".join(f"{b:>7.0f}" for b in sound.BANDS))
    print(sound.row("ours - real", c["bands"]))
    # the recording stands at digital full scale in some blocks, and that makes treble
    w, o = octaves(wet), octaves(np.roll(ours, -sound.delay(dry, ours, RATE)[0])); cut = np.lib.stride_tricks.sliding_window_view(full, 2048)[::1024].any(1)
    third = w.sum(1) >= np.quantile(w.sum(1), 2 / 3); gap = lambda k: 10 * np.log10(w.sum() / o.sum() * o[k].sum(0) / w[k].sum(0))
    print(f"  {(cut & third).sum()} of {third.sum()} blocks of the loudest third stand at full scale"); print(sound.row("with them", gap(third))); print(sound.row("without them", gap(third & ~cut)))
    for k, v in (*c["level"].items(), *c["time"].items()): print(sound.row(k, v))

if __name__ == "__main__":
    if len(sys.argv) < 2: sys.exit(__doc__)
    picks = sys.argv[2:] or ["gtr6:40", "gtr7:100", "bass1:40", "bass2:100"]
    with tempfile.TemporaryDirectory() as folder, pool.ThreadPoolExecutor(min(4, int(os.environ.get("SYNTH_CORES", 2)))) as run:
        for p in picks:
            name, _, start = p.partition(":")
            one(pathlib.Path(sys.argv[1]), name, float(start or 0), run, folder)
