# /// script
# dependencies = ["numpy", "scipy", "soundfile"]
# ///
"""Holds Comp-Te65 against a real leveling amplifier: a dry sound and the same through the unit, with where its knobs were. notes/comp-te65.md has what came out.

  uv run scripts/leveler_match.py DRY COMPRESSED --reduction 0.65 [--limit]       ours with PEAK REDUCTION there (0 to 1)
  uv run scripts/leveler_match.py DRY COMPRESSED --reduction fit [--limit]        looks for the place of ours that comes closest, as no two pots are alike
  uv run scripts/leveler_match.py pairs.txt --reduction ...                       a line for each pair: DRY COMPRESSED REDUCTION [limit], paths from where the list is

Any file that soundfile reads, at 44.1 or 48 kHz. `--volts`: the peak volts of digital full scale where the pair was recorded, if known. The unit's own gain is
unknown too, so a steady difference in level is taken out: what is compared is how the gain moves, in dB, and what is left of the sound."""
import argparse, pathlib, sys
import numpy as np
import soundfile
from scipy.optimize import minimize_scalar
from scipy.signal import correlate
import spice

UNIT = spice.Unit(net=None, out="", settings={}, plays=("synth-dsp", "fx::leveler::tests::plays_the_unit"))
BLOCK_S = .01

def read(file):
    x, rate = soundfile.read(file, always_2d=True)
    return x.mean(1), rate
def aligned(dry, wet):
    """Both from where they start together, up to a tenth of a second apart; also turned over, if the unit does that."""
    n = min(len(dry), len(wet)); dry, wet = dry[:n], wet[:n]
    size = min(n, 1 << 19)
    c = correlate(wet[:size], dry[:size], "full", "fft"); middle = size - 1
    near = c[middle - 4800:middle + 4801]; lag = int(np.argmax(np.abs(near))) - 4800
    turned = np.sign(near[lag + 4800])
    dry, wet = (dry[:n - lag], wet[lag:]) if lag >= 0 else (dry[-lag:], wet[:lag])
    return dry, wet * turned, lag, turned < 0
def gains(dry, wet, rate):
    """dB of the unit's gain in each block, and how much each block counts: those that are near silent don't."""
    m = int(BLOCK_S * rate); n = len(dry) // m
    a, b = (np.sqrt((x[:n * m].reshape(n, m) ** 2).mean(1)) for x in (dry, wet))
    good = (a > 3e-4) & (b > 1e-4)
    return spice.db(np.maximum(b, 1e-9) / np.maximum(a, 1e-9)), good
def lined_up(y, like):
    """y moved to where it fits best, to a sixteenth of a sample: the filters round ours delay it by a few."""
    size = 1 << int(np.ceil(np.log2(len(y) + 64))); Y = np.fft.rfft(y, size); c = np.fft.rfft(like, size) * np.conj(Y); turns = np.arange(len(Y)) / size
    # 200 Hz to 8 kHz decide: the bass turns in the transformers
    share = (turns > .004) & (turns < .17); lags = np.arange(-256, 257) / 16
    few = np.add.reduceat(np.where(share, c, 0), np.arange(0, len(c), 64)); at = turns[::64]
    best = lags[np.argmax([(few * np.exp(2j * np.pi * at * lag)).sum().real for lag in lags])]
    return np.fft.irfft(Y * np.exp(-2j * np.pi * turns * best), size)[:len(y)], best
def ours(jobs): return spice.played(UNIT, jobs)
def knobs(reduction, a): return dict(reduction=reduction, gain=a.gain, limit=float(a.limit), emphasis=a.emphasis, full=a.volts, c4=a.c4 * 1e-12, r7=a.r7)
def far(theirs, mine, good):
    d = (theirs - mine)[good]; d = d - np.median(d)
    return np.sqrt((d ** 2).mean()), np.percentile(np.abs(d), 95)

def pair(dry_file, wet_file, reduction, a):
    (dry, rate), (wet, other) = read(dry_file), read(wet_file)
    if rate != other: sys.exit(f"{dry_file} has {rate} samples a second and {wet_file} {other}")
    dry, wet, lag, turned = aligned(dry, wet)
    theirs, good = gains(dry, wet, rate)
    if reduction == "fit":
        # first all over, then around the best: each go plays a handful at once
        places = np.linspace(.1, 1, 10)
        for width in (.1, .02):
            found = [far(theirs, gains(dry, y, rate)[0], good)[0] for y in ours([(knobs(p, a), dry, rate) for p in places])]
            best = places[int(np.argmin(found))]
            reduction, places = best, np.clip(best + width / 5 * np.arange(-4, 5), 0, 1)
    y = ours([(knobs(float(reduction), a), dry, rate)])[0]
    mine, _ = gains(dry, y, rate)
    rms, most = far(theirs, mine, good)
    flat = theirs[good] - np.median(theirs[good])
    y, _ = lined_up(y, wet)
    y = y * (wet @ y) / (y @ y)
    print(f"{pathlib.Path(wet_file).name}: PEAK REDUCTION {float(reduction):.2f}{', LIMIT' if a.limit else ''}: the gain moves {np.percentile(flat, 95) - np.percentile(flat, 5):.1f} dB in theirs, "
          f"{np.percentile(mine[good], 95) - np.percentile(mine[good], 5):.1f} in ours; {rms:.2f} dB rms apart, 95 % within {most:.2f}; without any leveling it would be {np.sqrt((flat ** 2).mean()):.2f}; "
          f"what is left of the sound {spice.db(np.sqrt(((wet - y) ** 2).sum() / (wet ** 2).sum())):.1f} dB{f'; shifted by {lag} samples' if lag else ''}{', turned over' if turned else ''}")
    if a.write: soundfile.write(a.write, np.stack([wet, y], 1) / max(1, np.abs(wet).max(), np.abs(y).max()), rate); print(f"theirs left, ours right: {a.write}")
    return rms

if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("files", nargs="+"); p.add_argument("--reduction", default="fit"); p.add_argument("--limit", action="store_true"); p.add_argument("--gain", type=float, default=.4)
    p.add_argument("--emphasis", type=float, default=0); p.add_argument("--volts", type=float, default=13.8); p.add_argument("--c4", type=float, default=100, help="picofarads of the trimmer C4"); p.add_argument("--r7", type=float, default=2700, help="ohms of R7, which LIMIT puts in the way"); p.add_argument("--write", help="a file for both, to listen to")
    a = p.parse_args()
    if len(a.files) == 2: pair(*a.files, a.reduction, a)
    elif len(a.files) == 1:
        home = pathlib.Path(a.files[0]).parent
        rows = [l.split() for l in open(a.files[0]) if l.strip() and l[0] != "#"]
        found = []
        for dry, wet, reduction, *limit in rows:
            a.limit = "limit" in limit
            found.append(pair(home / dry, home / wet, reduction, a))
        print(f"{len(found)} pairs: {np.mean(found):.2f} dB rms apart in the middle, at worst {max(found):.2f}")
    else: p.error("a dry and a compressed file, or one list")
