"""The part of scripts/fxmatch.py that compares a drum stroke or a single note of ours with recordings of a real one. Import it, or use that script.

Strokes of one machine differ among themselves, so each figure is the middle one of several, and a verdict counts how sure that middle is."""
import pathlib, re, sys
import numpy as np
import soundfile as sf
from scipy import signal, stats
import fxmatch_sound as sound

RATE, FEWEST = 48_000, 3
BANDS = sound.BANDS
TIMES = (10, 20, 40, 80, 160, 320)   # ms after the start at which the pitch is looked at
FALL, BAND, PITCH, LOUD = 1.1, 3., 1.01, 2.   # how far ours may be off: times, dB, times, dB

def beware(found):
    """Each warning once a file: (file, stroke, what is wrong)."""
    by = {}
    for word, stroke, what in found: by.setdefault((word, what), []).append(stroke)
    for (word, what), which in by.items(): print(f"BEWARE: {word}{', stroke' + 's' * (len(which) > 1) + ' ' + ', '.join(map(str, which)) if which[0] else ''}: {what}")

def strokes(words, every, channel, recorded):
    """Each FILE, or FILE@FROM-TO in seconds, cut into pieces of `every` seconds if that is given: (name, sound at RATE, the file's own rate)."""
    out, spans, short = [], [], []
    for word in words:
        found = re.fullmatch(r"(.+)@([\d.]+)-([\d.]+)", word)
        file, a, b = (found[1], float(found[2]), float(found[3])) if found else (word, 0., None)
        source, rate, long = sound.opened(file)
        b = long / rate if b is None else b
        if not a < b <= long / rate + .001: sys.exit(f"{word}: the file is {long / rate:.2f} s long")
        real = pathlib.Path(file).resolve()
        if any(real == f and a < q and p < b for f, p, q in spans): sys.exit(f"{word} is given twice: a stroke counts once")
        spans.append((real, a, b))
        n = max(1, int((b - a) / every + .01)) if every else 1
        for i in range(n):
            from_, to = (a + i * every, min(b, a + (i + 1) * every)) if every else (a, b)
            x, _ = sf.read(source, start=round(from_ * rate), stop=round(to * rate), always_2d=True)
            if hasattr(source, "seek"): source.seek(0)
            x = sound.one_channel(x, word, channel)
            name = word + (f" stroke {i + 1}" if n > 1 else "")
            sound.is_sound(x, name)
            if np.abs(x).max() < 1e-4: sys.exit(f"{name} is silent")
            end = int(np.flatnonzero(x)[-1]) + 1
            # what was filled up with nothing would pass for a drum that stops dead. In ours nothing is silence
            if recorded and end < len(x) - rate // 100 and np.abs(x[max(0, end - rate // 200):end]).max() > .01 * np.abs(x).max():
                short.append((word, i + 1 if n > 1 else 0, "breaks off while it can still be heard, and is nothing at all from there on: taken as its end")); x = x[:end]
            g = np.gcd(RATE, rate)
            out.append((name, signal.resample_poly(x, RATE // g, rate // g) if rate != RATE else x, rate))
    beware(short)
    return out

def power(x, window, hop=RATE // 1000):
    """Mean power over so many samples, one a millisecond, the first from the start."""
    c = np.r_[0, np.cumsum(x ** 2)]
    i = np.arange(0, max(1, len(x) - window), hop)
    return (c[np.minimum(i + window, len(x))] - c[i]) / window + 1e-20

def falls(p):
    """ms until it stays 10, 20 and 30 dB below its peak: infinite where the file ends before that, or something that doesn't fall lies less than 5 dB lower."""
    y = 10 * np.log10(p); top = y.max()
    rest = 10 * np.log10(np.mean(p[-max(5, len(p) // 10):]))
    out = []
    for d in (10, 20, 30):
        last = np.flatnonzero(y > top - d)[-1]
        out.append(np.inf if last >= len(y) - 2 or rest > top - d - 5 else float(last + 1))
    return out

# a sine over three turns that dies away not at all, a little or much, at 81 places: the same for every pitch, as the places are as far apart as its turns are long
PLACES = np.linspace(-1, 1, 81)
SINES = [np.linalg.qr(np.stack([np.exp(-d * PLACES) * w(3 * np.pi * PLACES) for w in (np.cos, np.sin)], 1))[0] for d in (0, .5, 1.5)]
def sine_at(x, at):
    """The hertz of the one dying sine that fits best round a moment, over three turns of it, and the share of the sound that it is."""
    def best(hz):
        n = 1.5 * RATE / hz
        y = np.interp(at + n[:, None] * PLACES, np.arange(len(x)), x)
        share = np.max([np.sum((y @ q) ** 2, 1) for q in SINES], 0) / np.maximum(np.sum(y ** 2, 1), 1e-30)
        return np.where((at - n < 0) | (at + n > len(x) - 1), 0, share)
    grid = np.geomspace(30, 4000, 170)
    i = int(np.argmax(best(grid)))
    around = np.geomspace(grid[max(0, i - 1)], grid[min(len(grid) - 1, i + 1)], 25)
    y = best(around); k = int(np.argmax(y))
    if 0 < k < 24 and (bend := y[k - 1] - 2 * y[k] + y[k + 1]) < 0: return float(around[k] * (around[1] / around[0]) ** (.5 * (y[k - 1] - y[k + 1]) / bend)), float(y[k])
    return float(around[k]), float(y[k])

def measure(x, top):
    """All figures of one stroke."""
    x = signal.sosfiltfilt(signal.butter(2, 20, "high", fs=RATE, output="sos"), np.r_[np.zeros(RATE // 20), x, np.zeros(RATE // 100)])[RATE // 20:-RATE // 100]
    peak = np.abs(x).max()
    on = int(np.argmax(np.abs(x) > .05 * peak))
    begins_inside = np.abs(x[:3]).max() > .2 * peak
    y = x[max(0, on - RATE // 2000):]
    # from the loudness of 2 ms at a time: the highest single sample of a noise comes anywhere
    size = power(np.r_[np.zeros(RATE // 500), y], RATE // 500, RATE // 10_000)
    m = {"peak": 20 * np.log10(peak), "attack": np.nan if begins_inside else .1 * (np.argmax(size > size.max() / 4) + 1)}
    whole = power(y, RATE // 50)
    m["falls"], m["long"] = falls(whole), len(y) * 1e3 / RATE
    # another stroke, or an echo as loud
    db = 10 * np.log10(whole); after = db[60:]
    low = np.minimum.accumulate(after) if len(after) else after
    m["again"] = bool(len(after) and np.any((after > low + 12) & (after > db.max() - 15)))
    m["bands"], m["band falls"], m["hiss"] = [], [], []
    padded = np.r_[np.zeros(RATE // 5), y, np.zeros(RATE // 5)]
    for b in BANDS:
        lo, hi = b / 2 ** .5, b * 2 ** .5
        if lo > .8 * top: break
        z = signal.sosfiltfilt(signal.butter(3, (lo, min(hi, top)), "band", fs=RATE, output="sos"), padded)[RATE // 5:-RATE // 5]
        p = power(z, int(max(.005, 1.5 / b) * RATE))
        first = 10 * np.log10(np.mean(z[:RATE // 10] ** 2) + 1e-20)
        m["bands"].append(first); m["band falls"].append(falls(p)); m["hiss"].append(first < 10 * np.log10(np.mean(p[-max(5, len(p) // 10):])) + 6)
    loud = whole / whole.max()
    m["pitch"] = [sine_at(y, int(t * RATE / 1000)) if t < len(loud) and loud[t] > 1e-4 else (np.nan, np.nan) for t in TIMES]
    z = y[RATE // 100:RATE * 13 // 100]
    m["lines"] = np.abs(np.fft.rfft(z * np.hanning(len(z)), 1 << 16)) ** 2 if len(z) > RATE // 30 else None
    return m

HERTZ = np.fft.rfftfreq(1 << 16, 1 / RATE)
def lines(all_, top):
    """The hertz of the lines that stand out in every stroke, strongest first."""
    if any(m["lines"] is None for m in all_): return []
    s = [m["lines"] / m["lines"].max() for m in all_]
    mean = np.mean(s, 0)
    f, found = HERTZ, []
    at, _ = signal.find_peaks(mean, distance=int(25 / f[1]), height=.01)
    near = int(6 / f[1])
    for i in at:
        if not 40 < f[i] < min(top, 12_000): continue
        round_ = slice(*np.searchsorted(f, (f[i] / 1.4 - 30, f[i] * 1.4 + 30)))
        if all(x[i - near:i + near + 1].max() > 10 * np.median(x[round_]) for x in s): found.append((mean[i], f[i]))
    return [float(hz) for _, hz in sorted(found)[::-1][:6]]

def unsure(x):
    """How far the middle one of these may be from the middle of all strokes there could be, 19 times in 20."""
    return float(stats.t.ppf(.975, len(x) - 1) * 1.2533 * np.std(x, ddof=1) / len(x) ** .5) if len(x) > 1 else np.inf
def judged(real, ours, limit):
    """agrees, differs or can't tell; for the last how many strokes of each it would take."""
    off, doubt = abs(np.median(ours) - np.median(real)), float(np.hypot(unsure(real), unsure(ours)))
    if off + doubt <= limit: return "agrees", 0
    if off - doubt > limit: return "differs", 0
    spread, room = np.hypot(np.std(real, ddof=1), np.std(ours, ddof=1)), abs(limit - off)
    need = next((n for n in range(4, 101) if stats.t.ppf(.975, n - 1) * 1.2533 * spread / n ** .5 < room), 0)
    return "can't tell", need

def hit(a):
    real, ours = strokes(a.real, a.real_every, a.channel, True), strokes(a.ours, a.ours_every, a.channel, False)
    top = .45 * min(r for *_, r in real + ours)
    for xs, who in ((real, "the real one"), (ours, "ours")):
        same = [(n, m) for i, (n, x, _) in enumerate(xs) for m, y, _ in xs[:i] if len(x) == len(y) and np.allclose(x, y, atol=1e-6)]
        if same and who == "ours": print("BEWARE: strokes of ours are the same to the sample. That is right only for a voice that starts afresh with each: let one that runs on be struck at other moments")
        elif same: sys.exit(f"{same[0][0]} and {same[0][1]} are the same recording: a stroke counts once")
    r, o = ([measure(x, top) for _, x, _ in xs] for xs in (real, ours))
    enough = min(len(r), len(o)) >= FEWEST
    found = []
    for ms, xs in ((r, real), (o, ours)):
        for m, (name, x, _) in zip(ms, xs):
            word, _, i = name.partition(" stroke ")
            if m["again"]: found.append((word, i, "grows loud again after it had fallen. If that is a second stroke, cut it off: FILE@FROM-TO, or --real-every, --ours-every"))
            flat = np.abs(x) > .999 * np.abs(x).max()
            if (flat[3:] & flat[2:-1] & flat[1:-2] & flat[:-3]).any(): found.append((word, i, "its tops are flat: it was clipped, so its attack and level are doubtful"))
    beware(found)
    rows, said, open_, most = [], [], [], 0
    kinds = set()
    show = lambda v, form: f"{form(np.median(v)):>7} ({form(np.min(v))} to {form(np.max(v))})"
    def row(name, x, y, limit, form, times=False, kind=None):
        """One figure: both sides' middle and range, how far apart, and what follows."""
        nonlocal most
        x, y = np.asarray(x, float), np.asarray(y, float)
        verdict = ""
        u, v = (np.log(x), np.log(y)) if times else (x, y)
        off = np.median(v) - np.median(u)
        if enough:
            verdict, need = judged(u, v, np.log(limit) if times else limit)
            if verdict == "differs": said.append(name)
            elif verdict == "can't tell": open_.append(name); most = max(most, need or 100)
            else: kinds.add(kind or name)
            # strokes that vary far more on one side than on the other
            a_, b_ = np.std(u, ddof=1), np.std(v, ddof=1)
            if max(a_, b_) > (np.log(limit) if times else limit) and max(a_, b_) > 2 * min(a_, b_):
                p = stats.f.sf((max(a_, b_) / max(min(a_, b_), 1e-9)) ** 2, len(u if a_ > b_ else v) - 1, len(v if a_ > b_ else u) - 1)
                if p < .001: verdict += f"; {'ours vary' if b_ > a_ else 'the real ones vary'} far more"; said.append(f"how much strokes differ in {name}")
        rows.append((name, show(x, form), show(y, form), f"x{np.exp(off):.2f}" if times else f"{off:+.1f}", verdict))
    ms = lambda v: f"{v:.0f}" if v >= 10 else f"{v:.1f}"
    dB = lambda v: f"{v:.1f}"
    def fall(name, x, y, kind):
        """The deepest fall that every real stroke shows."""
        for k, d in ((2, 30), (1, 20), (0, 10)):
            u, v = [f[k] for f in x], [f[k] for f in y]
            if not np.isfinite(u).all(): continue
            full = f"{name}, ms to {-d} dB"
            limit = max(FALL, 1 + 5 / np.median(u))
            if np.isfinite(v).all(): return row(full, u, v, limit, ms, True, kind)
            if not np.isfinite(v).any() and enough:
                least = np.log(min(m["long"] for m in o)) - np.log(np.median(u)) - unsure(np.log(u))
                rows.append((full, show(u, ms), "doesn't fall so far", "", "differs" if least > np.log(limit) else "can't tell"))
                (said if least > np.log(limit) else open_).append(full + ("" if least > np.log(limit) else ": ours ends too soon")); return
        rows.append((f"{name}, how it dies away", "-", "-", "", "can't tell" if enough else "")); open_.append(f"{name}, how it dies away: a file ends, or hisses, before every stroke has fallen by 10 dB")
    if a.levels_kept: row("peak, dB", [m["peak"] for m in r], [m["peak"] for m in o], LOUD, dB)
    if np.isfinite([m["attack"] for m in r + o]).all():
        x = [m["attack"] for m in r]; row("attack, ms to within 6 dB of its loudest", x, [m["attack"] for m in o], max(2., .25 * float(np.median(x))), dB)
    else: open_.append("attack: a file begins inside its stroke")
    fall("all of it", [m["falls"] for m in r], [m["falls"] for m in o], "fall")
    # pitch, where one sine is most of the sound
    clear = lambda ms_, i: (lambda s: "none" if np.isnan(s).all() else "tone" if np.nanmin(s) > .8 and not np.isnan(s).any() else "none" if np.nanmax(s) < .5 else "?")([m["pitch"][i][1] for m in ms_])
    for i, t in enumerate(TIMES):
        x, y = clear(r, i), clear(o, i)
        if x == y == "tone":
            # where the pitch falls fast, starts that are taken a millisecond apart are no fault
            k = i + 1 if i + 1 < len(TIMES) and clear(r, i + 1) == "tone" else i
            slide = abs(np.log(np.median([m["pitch"][k][0] for m in r]) / np.median([m["pitch"][i][0] for m in r]))) / max(1, TIMES[k] - t)
            row(f"pitch after {t} ms, Hz", [m["pitch"][i][0] for m in r], [m["pitch"][i][0] for m in o], PITCH * np.exp(slide), dB, True, "pitch")
        elif {x, y} == {"tone", "none"} and np.isfinite([m["pitch"][i][0] for m in r + o]).all():
            name = f"pitch after {t} ms"; rows.append((name, *(show([m["pitch"][i][0] for m in ms_], dB) if c == "tone" else "no one tone" for ms_, c in ((r, x), (o, y))), "", "differs" if enough else ""))
            if enough: said.append(name)
        elif "tone" in (x, y): open_.append(f"pitch after {t} ms: it isn't one clear tone in every stroke")
    # lines that every stroke has, for what is several tones or noise with tones in it
    p, q = lines(r, top), lines(o, top)
    near = lambda f, others: min(others, key=lambda g: abs(g - f), default=0)
    lost = [(f, w, z) for w, z, one, other in (("the real one", "ours", p, q), ("ours", "the real one", q, p)) for f in one[:4] if abs(near(f, other) - f) > max(8, .015 * f)]
    if enough:
        for f, w, z in lost: said.append(f"the line at {f:.0f} Hz of {w}, which {z} hasn't within {max(8, .015 * f):.0f} Hz")
        if p and q and not lost: kinds.add("pitch")
    # how the octaves are balanced: each stroke less the middle of its own
    n = min(len(m["bands"]) for m in r + o)
    x, y = (np.array([m["bands"][:n] for m in ms_]) for ms_ in (r, o))
    hiss = np.array([m["hiss"][:n] for m in r]).mean(0) > .3
    mine, his = np.median(y, 0), np.median(x, 0)
    use = [i for i in range(n) if his[i] > his.max() - 30 and not hiss[i]]
    if len(use) >= 3:
        x, y = (z - np.median(z[:, use], 1, keepdims=True) for z in (x, y))
        for i in range(n):
            if i in use: row(f"round {BANDS[i]} Hz, dB in the first 100 ms", x[:, i], y[:, i], BAND, dB, kind=f"band {i}")
            # where the real one has next to nothing, only more counts
            elif enough and np.median(y[:, i]) - np.median(x[:, i]) - np.hypot(unsure(x[:, i]), unsure(y[:, i])) > BAND and mine[i] > mine.max() - 30: row(f"round {BANDS[i]} Hz, dB in the first 100 ms", x[:, i], y[:, i], BAND, dB)
    else: open_.append("how its octaves are balanced: fewer than three can be heard over the recording's hiss")
    # what is fainter is mostly the foot of a louder neighbour
    for i in [i for i in use if his[i] > his.max() - 20]: fall(f"round {BANDS[i]} Hz", [m["band falls"][i] for m in r], [m["band falls"][i] for m in o], f"band fall {i}")
    print(f"{len(r)} stroke{'s' * (len(r) > 1)} of the real one, {len(o)} of ours. The middle one of each, and from the least to the most")
    wide = max(len(x[0]) for x in rows)
    for name, u, v, off, verdict in [("", "the real one", "ours", "", "")] + rows: print(f"  {name:{wide}}  {u:>26}  {v:>26}  {off:>6}  {verdict}".rstrip())
    print("lines that stand out in every stroke, Hz: the real one " + (", ".join(f"{f:.0f}" for f in p) or "none") + "; ours " + (", ".join(f"{f:.0f}" for f in q) or "none"))
    if not a.levels_kept: print("how loud it is as a whole isn't compared: --levels-kept if the recordings kept that")
    if not enough: print(f"can't tell: there have to be {FEWEST} strokes of each. One may be half or twice as long as the next, so what differs here may be chance"); return False
    for x in dict.fromkeys(said): print(f"differs: {x}")
    for x in dict.fromkeys(open_): print(f"can't tell: {x}")
    if most: print(f"about {most if most < 100 else '100 or more'} strokes of each would settle the figures")
    if said: print("they aren't alike"); return False
    if open_: print("nothing differs for sure, but not all can be told"); return False
    if "fall" not in kinds or not ("pitch" in kinds or sum(k.startswith("band ") and "fall" not in k for k in kinds) >= 3): print("can't tell: too little could be compared"); return False
    print("they are alike in all that was compared"); return True
