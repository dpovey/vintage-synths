"""The part of scripts/fxmatch.py that compares a drum stroke or a single note of ours with recordings of a real one. Import it, or use that script.

Strokes of one machine differ among themselves, so each figure is the middle one of several, and a verdict counts how sure that middle is."""
import pathlib, re, sys
import numpy as np
import soundfile as sf
from scipy import signal, stats
import fxmatch_sound as sound

RATE, FEWEST = 48_000, 3
BANDS = sound.BANDS
TIMES = (10, 20, 40, 80, 160, 320, 640)   # ms after the start at which the pitch is looked at
FALL, BAND, PITCH, LOUD, LINE = 1.1, 3., 1.01, 2., 6.   # how far ours may be off: times, dB, times, dB, dB

def beware(found):
    """Each warning once a file: (file, stroke, what is wrong)."""
    by = {}
    for word, stroke, what in found: by.setdefault((word, what), []).append(stroke)
    for (word, what), which in by.items(): print(f"BEWARE: {word}{', stroke' + 's' * (len(which) > 1) + ' ' + ', '.join(map(str, which)) if which[0] else ''}: {what}")

def breaks_off(x, rate):
    """The sample from which a recording was faded or cut, where it was: what rang until then is gone within 4 ms, far faster than it had fallen, and hardly anything or the last bit's noise is left."""
    n = rate // 500
    p = 10 * np.log10(np.convolve(x ** 2, np.ones(n) / n, "valid")[::n] + 1e-14)   # one every 2 ms
    top = int(p.argmax()); after = np.convolve(10 ** (p[top:] / 10), np.ones(5) / 5, "valid")
    if len(after) < 10: return None
    loud = np.flatnonzero(p > 10 * np.log10(after.min()) + 6)
    if not len(loud): return None
    last = int(loud[-1])
    if last > len(p) - 6 or last < top + 5: return None
    fell, before = p[last - 2] - p[last + 1], p[last - 5] - p[last - 2]
    return max(1, (last - 6) * n) if fell > 20 and fell > 2.5 * max(before, 0) else None

def flat_tops(x):
    """Whether it was clipped: the same highest or lowest number three times in a row, and that at two places or more, which nothing that rings does."""
    for y in (x, -x):
        at = np.flatnonzero(np.convolve(y >= y.max() - 1e-5 * abs(y.max()), np.ones(3), "valid") > 2.5)
        if len(at) and at[-1] - at[0] > 10 and (np.diff(at) > 1).any(): return True
    return False

def strokes(words, every, channel, recorded):
    """Each FILE, or FILE@FROM-TO in seconds, cut into pieces of `every` seconds if that is given: (name, sound at RATE, the file's own rate, whether it was clipped)."""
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
            # what was filled up with nothing would pass for a drum that stops dead. In ours nothing is silence
            clipped = flat_tops(x)
            if recorded and (end := breaks_off(x, rate)):
                short.append((word, i + 1 if n > 1 else 0, "breaks off while it can still be heard, and is nothing, or next to nothing, from there on: taken as its end")); x = x[:end]
            g, x = np.gcd(RATE, rate), x - np.median(x)
            out.append((name, signal.resample_poly(x, RATE // g, rate // g) if rate != RATE else x, rate, clipped))
    beware(short)
    return out

def power(x, window, hop=RATE // 1000):
    """Mean power over so many samples, one a millisecond, the first from the start."""
    c = np.r_[0, np.cumsum(x ** 2)]
    i = np.arange(0, max(1, len(x) - window), hop)
    return (c[np.minimum(i + window, len(x))] - c[i]) / window + 1e-20

def falls(p):
    """ms until it stays 10, 20 and 30 dB below its peak: infinite where the file ends before that, or something that doesn't fall lies less than 10 dB lower, which would stretch it."""
    y = 10 * np.log10(p); top = y.max()
    rest = 10 * np.log10(np.mean(p[-max(5, len(p) // 10):]))
    out = []
    for d in (10, 20, 30):
        last = np.flatnonzero(y > top - d)[-1]
        out.append(np.inf if last >= len(y) - 2 or rest > top - d - 10 else float(last + 1))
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

def still_there(x):
    """How many dB below its loudest lies what doesn't die away, a hiss or a hum: infinite where it falls to the end of the file."""
    p = power(x - x.mean(), RATE // 50); n = len(p) // 10
    if n < 3: return np.inf
    last, before = (10 * np.log10(np.mean(q)) for q in (p[-n:], p[-2 * n:-n]))
    return 10 * np.log10(p.max()) - last if before - last < 1.5 else np.inf

def measure(x, top, quiet=np.inf):
    """All figures of one stroke. `quiet`: how many dB below the loudest the hiss or hum of the recordings lies, so that both sides begin where it can be heard in neither."""
    x = signal.sosfiltfilt(signal.butter(2, 20, "high", fs=RATE, output="sos"), np.r_[np.zeros(RATE // 20), x, np.zeros(RATE // 100)])[RATE // 20:-RATE // 100]
    peak = np.abs(x).max()
    on = int(np.argmax(np.abs(x) > max(.05, 10 ** ((14 - quiet) / 20)) * peak))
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
    loud = whole / whole.max(); least = max(1e-4, 10 ** ((30 - still_there(y)) / 10))
    m["pitch"] = [sine_at(y, int(t * RATE / 1000)) if t < len(loud) and loud[t] > least else (np.nan, np.nan) for t in TIMES]
    # the longer the piece, the finer its lines stand apart
    m["y"] = y
    return m

def spectrum(y, a, long):
    z = y[a:a + long]
    return np.abs(np.fft.rfft(z * np.hanning(len(z)), 1 << 16)) ** 2

HERTZ = np.fft.rfftfreq(1 << 16, 1 / RATE)
def lines(all_, top):
    """The hertz of the lines that stand out in every stroke, strongest first."""
    s = [m["lines"] / m["lines"].max() for m in all_]
    mean = np.mean(s, 0)
    f, found = HERTZ, []
    at, _ = signal.find_peaks(mean, distance=int(25 / f[1]), height=.01)
    near = int(6 / f[1])
    for i in at:
        if not 40 < f[i] < min(top, 12_000): continue
        round_ = slice(*np.searchsorted(f, (f[i] / 1.4 - 30, f[i] * 1.4 + 30)))
        if mean[i] > 5 * np.median(mean[round_][::4]) and all(x[i - near:i + near + 1].max() > 10 * np.median(x[round_]) for x in s): found.append((mean[i], f[i]))
    return [float(hz) for _, hz in sorted(found)[::-1]]
def level_at(m, hz):
    """dB of the line nearest to `hz`, against all of the stroke's lines together."""
    a, b = np.searchsorted(HERTZ, (hz - reach(hz), hz + reach(hz)))
    return float(10 * np.log10(m["lines"][a:b + 1].max() / m["sum"] + 1e-12))
def reach(hz): return max(8, .015 * hz)
def pitch_at(m, hz):
    """The hertz of that line's own top, which may lie further off than the place where it was looked for."""
    s = m["lines"]; a, b = np.searchsorted(HERTZ, (hz - reach(hz), hz + reach(hz)))
    i = a + int(s[a:b + 1].argmax())
    while i < len(s) - 2 and s[i + 1] > s[i]: i += 1
    while i > 1 and s[i - 1] > s[i]: i -= 1
    x, y, z = np.log(s[i - 1:i + 2] + 1e-30)
    return float((i + (.5 * (x - z) / (x - 2 * y + z) if x - 2 * y + z < 0 else 0)) * HERTZ[1])

def unsure(x, sure=.95):
    """How far the middle one of these may be from the middle of all strokes there could be, 19 times in 20."""
    return float(stats.t.ppf(.5 + sure / 2, len(x) - 1) * 1.2533 * np.std(x, ddof=1) / len(x) ** .5) if len(x) > 1 else np.inf
def judged(real, ours, limit, many=False):
    """agrees, differs or can't tell; for the last how many strokes of each it would take. `many`: one of dozens of figures, of which a few would differ by chance at 19 in 20, so that it takes 999 in 1000."""
    off, doubt = abs(np.median(ours) - np.median(real)), float(np.hypot(unsure(real), unsure(ours)))
    if off + doubt <= limit: return "agrees", 0
    if off - (float(np.hypot(unsure(real, .999), unsure(ours, .999))) if many else doubt) > limit: return "differs", 0
    spread, room = np.hypot(np.std(real, ddof=1), np.std(ours, ddof=1)), abs(limit - off)
    need = next((n for n in range(4, 101) if stats.t.ppf(.975, n - 1) * 1.2533 * spread / n ** .5 < room), 0)
    return "can't tell", need

def hit(a):
    real, ours = strokes(a.real, a.real_every, a.channel, True), strokes(a.ours, a.ours_every, a.channel, False)
    top = .45 * min(rate for _, _, rate, _ in real + ours)
    for xs, who in ((real, "the real one"), (ours, "ours")):
        same = [(n, m) for i, (n, x, *_) in enumerate(xs) for m, y, *_ in xs[:i] if len(x) == len(y) and x @ y > (1 - 1e-7) * np.sqrt((x @ x) * (y @ y))]
        if same and who == "ours": print("BEWARE: strokes of ours are the same to the sample, but for how loud they are. That is right only for a voice that starts afresh with each: let one that runs on be struck at other moments")
        elif same: sys.exit(f"{same[0][0]} and {same[0][1]} are the same recording: a stroke counts once")
    quiet = min(still_there(x) for _, x, *_ in real)
    r, o = ([measure(x, top, max(quiet, 20)) for _, x, *_ in xs] for xs in (real, ours))
    # lines stand apart better in a longer piece; both sides get the same
    long = min(len(m["y"]) for m in r + o) - RATE // 100
    for m in r + o: m["lines"] = spectrum(m["y"], RATE // 100, min(long, RATE // 4)) if long > RATE // 30 else None; m["sum"] = m["lines"][slice(*np.searchsorted(HERTZ, (40, min(top, 12_000))))].sum() if m["lines"] is not None else 0
    enough = min(len(r), len(o)) >= FEWEST
    found = []
    for ms, xs in ((r, real), (o, ours)):
        for m, (name, x, _, clipped) in zip(ms, xs):
            word, _, i = name.partition(" stroke ")
            if m["again"]: found.append((word, i, "grows loud again after it had fallen. If that is a second stroke, cut it off: FILE@FROM-TO, or --real-every, --ours-every"))
            if clipped: found.append((word, i, "its tops are flat: it was clipped, so its attack and level are doubtful"))
    beware(found)
    rows, said, open_, most = [], [], [], 0
    kinds, left = set(), []
    some = sum(c for *_, c in real)
    if some: enough = False
    show = lambda v, form: f"{form(np.median(v)):>7} ({form(np.min(v))} to {form(np.max(v))})"
    def row(name, x, y, limit, form, times=False, kind=None, small=False, unseen=False):
        """One figure: both sides' middle and range, how far apart, and what follows. `small`: one of many, which says something only where it differs, or may well. `unseen`: then it isn't printed either."""
        nonlocal most
        x, y = np.asarray(x, float), np.asarray(y, float)
        verdict = ""
        u, v = (np.log(x), np.log(y)) if times else (x, y)
        off = np.median(v) - np.median(u)
        if enough:
            verdict, need = judged(u, v, np.log(limit) if times else limit, bool(kind and kind.startswith("band")))
            if verdict == "can't tell" and small and abs(off) <= (np.log(limit) if times else limit): left.append(name); verdict = "varies too much to compare"
            if unseen and verdict in ("agrees", "varies too much to compare"): return
            if verdict == "differs": said.append(name)
            elif verdict == "can't tell": open_.append(name); most = max(most, need or 100)
            elif verdict == "agrees": kinds.add(kind or name)
            # strokes that vary far more on one side than on the other
            a_, b_ = np.std(u, ddof=1), np.std(v, ddof=1)
            if not small and max(a_, b_) > (np.log(limit) if times else limit) and max(a_, b_) > 2 * min(a_, b_):
                p = stats.f.sf((max(a_, b_) / max(min(a_, b_), 1e-9)) ** 2, len(u if a_ > b_ else v) - 1, len(v if a_ > b_ else u) - 1)
                # a hiss or hum changes how much the real ones vary, whatever the drum does
                if p < .001 and np.isfinite(quiet): left.append(f"how much strokes differ in {name}, as the recordings hiss or hum")
                elif p < .001: verdict += f"; {'ours vary' if b_ > a_ else 'the real ones vary'} far more"; said.append(f"how much strokes differ in {name}")
        rows.append((name, show(x, form), show(y, form), f"x{np.exp(off):.2f}" if times else f"{off:+.1f}", verdict))
    ms = lambda v: f"{v:.0f}" if v >= 10 else f"{v:.1f}"
    dB = lambda v: f"{v:.1f}"
    def fall(name, x, y, kind, one_of_many=False):
        """Each fall that every real stroke shows. The deepest has to be settled; those above it tell two shapes apart that end together."""
        deepest = True
        for k, d in ((2, 30), (1, 20), (0, 10)):
            u, v = [f[k] for f in x], [f[k] for f in y]
            if not np.isfinite(u).all(): continue
            full = f"{name}, ms to {-d} dB"
            limit = max(FALL, 1 + 5 / np.median(u))
            if np.isfinite(v).all(): row(full, u, v, limit, ms, True, kind, small=not deepest, unseen=one_of_many and not deepest)
            elif not np.isfinite(v).any() and enough:
                least = np.log(min(m["long"] for m in o)) - np.log(np.median(u)) - unsure(np.log(u))
                rows.append((full, show(u, ms), "doesn't fall so far", "", "differs" if least > np.log(limit) else "can't tell"))
                (said if least > np.log(limit) else open_).append(full + ("" if least > np.log(limit) else ": ours ends too soon"))
            elif enough: open_.append(f"{full}: only some strokes of ours fall so far")
            if deepest and d < 30: left.append(f"how {name} dies away below {-d} dB, where a file of the real one ends, hisses or hums")
            deepest = False
        if deepest: rows.append((f"{name}, how it dies away", "-", "-", "", "can't tell" if enough else "")); open_.append(f"{name}, how it dies away: a file ends, or hisses or hums, before every stroke has fallen by 10 dB")
    if a.levels_kept: row("peak, dB", [m["peak"] for m in r], [m["peak"] for m in o], LOUD, dB)
    if quiet < 38: open_.append(f"attack: what doesn't die away in a recording lies only {quiet:.0f} dB below the stroke")
    elif np.isfinite([m["attack"] for m in r + o]).all():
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
        elif (x, y) == ("none", "none"):
            if any(not np.isnan(m["pitch"][i][1]) for m in r + o): left.append(f"pitch after {t} ms, as it isn't one tone")
        elif "tone" in (x, y): open_.append(f"pitch after {t} ms: it isn't one clear tone in every stroke")
    # lines that every stroke has, for what is several tones or noise with tones in it
    p, q = (lines(ms_, top) if all(m["lines"] is not None for m in ms_) else [] for ms_ in (r, o))
    wanted = [(f, True) for f in p[:40]] + [(f, False) for f in q[:40] if all(abs(f - g) > reach(f) for g in p)]
    steady, unsteady, told, met = [], [], [], []
    for f, his_ in wanted if enough else []:
        x, y = ([level_at(m, f) for m in ms_] for ms_ in (r, o))
        verdict, off = judged(x, y, LINE, True)[0], float(np.median(y) - np.median(x))
        u, v = (np.log([pitch_at(m, f) for m in ms_]) for ms_ in (r, o))
        tune, sharp = judged(u, v, np.log(PITCH), True)[0], 100 * (np.exp(np.median(v) - np.median(u)) - 1)
        if verdict == tune == "agrees": kinds.add("pitch"); told.append(float(np.hypot(unsure(u, .999), unsure(v, .999)))); continue
        # a hum doesn't die away as a drum does
        end = min(RATE // 4, long)
        hums = [10 * np.log10(level[0] / level[1]) for m in r if len(m["y"]) > 2 * end for level in [[spectrum(z, 0, end)[slice(*np.searchsorted(HERTZ, (f - 8, f + 8)))].max() for z in (m["y"][RATE // 100:], m["y"][-end:])]]]
        if his_ and hums and np.median(hums) < 10: steady.append(f); continue
        words = f"the line at {f:.0f} Hz of {'the real one' if his_ else 'ours'}, which is {abs(off):.0f} dB {'softer' if off < 0 else 'louder'} in {'ours' if his_ else 'ours than in the real one'}"
        if verdict == "differs": said.append(words)
        elif abs(off) > LINE: open_.append(words)
        elif verdict != "agrees": unsteady.append(f)
        # a line that is elsewhere, or hardly there, has no pitch to compare
        if abs(off) > LINE: continue
        # named from the real one's side already
        if not his_ and any(abs(f - g) < 3 for g in met): continue
        if tune != "agrees": met.append(float(np.exp(np.median(v))))
        if tune == "differs": said.append(f"the line at {f:.0f} Hz of {'the real one' if his_ else 'ours'}: ours is {abs(sharp):.1f} % {'sharp' if sharp > 0 else 'flat'}")
        elif tune == "can't tell": open_.append(f"pitch of the line at {f:.0f} Hz, which these strokes give only to within {100 * np.expm1(np.hypot(unsure(u), unsure(v))):.1f} %")
        else: told.append(float(np.hypot(unsure(u, .999), unsure(v, .999))))
    if steady: left.append(f"lines of the recordings that don't die away, as a hum does: {', '.join(f'{f:.0f}' for f in steady)} Hz")
    if unsteady: left.append(f"how loud {len(unsteady)} of {len(wanted)} lines are, which varies too much")
    # how the octaves are balanced: each stroke less the middle of its own
    n = min(len(m["bands"]) for m in r + o)
    x, y = (np.array([m["bands"][:n] for m in ms_]) for ms_ in (r, o))
    hiss = np.array([m["hiss"][:n] for m in r]).mean(0) > .3
    if hiss.any(): left.append(f"the octaves round {', '.join(str(BANDS[i]) for i in range(n) if hiss[i])} Hz, where the recordings hiss, hum or end too soon")
    mine, his = np.median(y, 0), np.median(x, 0)
    use = [i for i in range(n) if his[i] > his.max() - 30 and not hiss[i]]
    if len(use) >= 3:
        x, y = (z - np.median(z[:, use], 1, keepdims=True) for z in (x, y))
        for i in range(n):
            if i in use: row(f"round {BANDS[i]} Hz, dB in the first 100 ms", x[:, i], y[:, i], BAND, dB, kind=f"band {i}")
            # where the real one has next to nothing, only more counts
            elif enough and np.median(y[:, i]) - np.median(x[:, i]) - np.hypot(unsure(x[:, i]), unsure(y[:, i])) > BAND and mine[i] > mine.max() - 30: row(f"round {BANDS[i]} Hz, dB in the first 100 ms", x[:, i], y[:, i], BAND, dB)
    elif hiss.any(): open_.append("how its octaves are balanced: fewer than three can be heard over the recording's hiss")
    else: left.append("how its octaves are balanced, as fewer than three are within 30 dB of the loudest")
    # what is fainter is mostly the foot of a louder neighbour
    for i in [i for i in use if his[i] > his.max() - 20]: fall(f"round {BANDS[i]} Hz", [m["band falls"][i] for m in r], [m["band falls"][i] for m in o], f"band fall {i}", True)
    print(f"{len(r)} stroke{'s' * (len(r) > 1)} of the real one, {len(o)} of ours. The middle one of each, and from the least to the most")
    wide = max(len(x[0]) for x in rows)
    for name, u, v, off, verdict in [("", "the real one", "ours", "", "")] + rows: print(f"  {name:{wide}}  {u:>26}  {v:>26}  {off:>6}  {verdict}".rstrip())
    print("lines that stand out in every stroke, Hz: the real one " + (", ".join(f"{f:.0f}" for f in p[:6]) or "none") + "; ours " + (", ".join(f"{f:.0f}" for f in q[:6]) or "none"))
    if max(len(p), len(q)) > 40: left.append("lines fainter than the 40 loudest")
    left.append("what lies 30 dB or more below the loudest, and single lines 20 dB or more below the loudest line")
    if told: print(f"pitch of {len(told)} lines compared: one shows if it is {100 * (PITCH * np.exp(max(told)) - 1):.1f} % or more out of tune; lines less than {max(25, 4 * RATE / min(long, RATE // 4)):.0f} Hz apart count as one")
    if not a.levels_kept: print("how loud it is as a whole isn't compared: --levels-kept if the recordings kept that")
    if some: print(f"can't tell: {some} of the real one's strokes {'are' if some > 1 else 'is'} clipped, and that alone changes how a stroke begins, sounds and falls"); return False
    if not enough: print(f"can't tell: there have to be {FEWEST} strokes of each. One may be half or twice as long as the next, so what differs here may be chance"); return False
    for x in dict.fromkeys(said): print(f"differs: {x}")
    for x in dict.fromkeys(open_): print(f"can't tell: {x}")
    if most: print(f"about {most if most < 100 else '100 or more'} strokes of each would settle the figures")
    out = "not compared: " + "; ".join(dict.fromkeys(left))
    if said: print("they aren't alike"); return False
    if open_: print(f"{out}\nnothing differs for sure, but not all can be told"); return False
    if "fall" not in kinds or not ("pitch" in kinds or sum(k.startswith("band ") and "fall" not in k for k in kinds) >= 3): print("can't tell: too little could be compared"); return False
    print(f"they are alike in all that was compared, and {out}"); return True
