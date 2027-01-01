"""The half of scripts/fxmatch.py that listens: a recording of a real unit against the dry sound that went in, and against ours. Import it, or use that script."""
import io, os, pathlib, re, sys, time, urllib.request, zipfile
import numpy as np
import soundfile as sf
from scipy import linalg, signal
import spice

def level(x): return 20 * np.log10(np.abs(x) + 1e-7)

KINDS = {"PCM_16": "<i2", "PCM_24": "<i3", "PCM_32": "<i4", "FLOAT": "<f4", "DOUBLE": "<f8"}
NAMES = {"i2": "16 bits", "i3": "24 bits", "i4": "32 bits", "f4": "32-bit floats", "f8": "64-bit floats"}
def foretold(x):
    """By how many dB the samples before it foretell each sample: much in a sound, little in a hiss, and next to nothing in numbers that were read as another kind."""
    x = x - x.mean()
    r = np.array([x[:len(x) - k] @ x[k:] for k in range(17)])
    if not np.isfinite(r).all() or r[0] <= 0: return None
    r[0] *= 1 + 1e-9
    try: return float(-10 * np.log10(max(1e-12, 1 - linalg.solve_toeplitz(r[:-1], r[1:]) @ r[1:] / r[0])))
    except np.linalg.LinAlgError: return None
def as_kind(data, kind, channels):
    """The first channel of these bytes, read as one kind of number."""
    if kind[1:] == "i3":
        b = np.frombuffer(data[:len(data) // 3 * 3], "u1").reshape(-1, 3)[:, ::1 if kind[0] == "<" else -1].astype(np.int32)
        x = ((b[:, 0] << 8 | b[:, 1] << 16 | b[:, 2] << 24) / 2 ** 31)
    else:
        n = int(kind[2]); x = np.frombuffer(data[:len(data) // n * n], kind)
        with np.errstate(all="ignore"): x = x.astype(float) / (1 if kind[1] == "f" else 2. ** (8 * n - 1))
    return x[::channels]
def meant(data, kind, channels):
    """Another kind of number as which these bytes are a far smoother sound than as the one that the header names, or nothing."""
    had = foretold(as_kind(data, kind, channels))
    for other in (e + k for k in NAMES for e in "<>"):
        x = as_kind(data, other, channels)
        if other == kind or len(x) < 400 or not np.isfinite(x).all() or other[1] == "f" and not 1e-4 < np.abs(x).max() < 50: continue
        got = foretold(x)
        if None not in (had, got) and got > had + 12: return NAMES[other[1:]] + (", the high byte first" if other[0] == ">" else "")

def opened(file):
    """What to read a sound from, its rate and its length: the file, unless its sound is a file by itself. Says so, and stops at what isn't sound."""
    source = file
    try:
        with open(file, "rb") as f: head = f.read(1 << 16)
        size = pathlib.Path(file).stat().st_size
    except OSError as e: sys.exit(f"{file}: {e.strerror}")
    if head[:4] == b"RIFF" and head[8:12] == b"WAVE":
        at = 12
        while at + 8 <= len(head) and head[at:at + 4] != b"data": at += 8 + int.from_bytes(head[at + 4:at + 8], "little") + (head[at + 4] & 1)
        if at + 8 <= len(head):
            if at + 8 + (long := int.from_bytes(head[at + 4:at + 8], "little")) > size + 1 and long < 0xFFFFFF00: print(f"BEWARE: {file} says that it has {long} bytes of sound, and has {size - at - 8}: it was cut short")
            # the start of the sound is another file's header, which would be a click at full scale
            inner = re.search(rb"RIFF.{4}WAVE", head[at + 8:], re.S)
            if inner:
                print(f"BEWARE: {file} has a second header where its sound begins, and is read from there on")
                with open(file, "rb") as f: f.seek(at + 8 + inner.start()); source = io.BytesIO(f.read())
    try: about = sf.info(source)
    except (OSError, RuntimeError, TypeError) as e: sys.exit(f"{file} isn't a sound file that can be read: {e}. Numbers without a header need one first")
    if hasattr(source, "seek"): source.seek(0)
    if not about.frames: sys.exit(f"{file} has no sound in it")
    if about.format in ("WAV", "WAVEX") and about.subtype in KINDS:
        with sf.SoundFile(source) as s: data = s.buffer_read(min(about.frames, 1 << 20), {"PCM_16": "int16", "FLOAT": "float32", "DOUBLE": "float64"}.get(about.subtype, "int32"))
        if about.subtype == "PCM_24": data = np.frombuffer(data, "u1").reshape(-1, 4)[:, 1:].tobytes()
        if hasattr(source, "seek"): source.seek(0)
        if other := meant(bytes(data), KINDS[about.subtype], about.channels): sys.exit(f"{file} isn't sound as its header has it, {NAMES[KINDS[about.subtype][1:]]}: read as {other} it is far smoother")
    return source, about.samplerate, about.frames
def one_channel(x, file, channel=None):
    """One channel of frames by channels, or the mean of all."""
    if channel is not None:
        if not 1 <= channel <= x.shape[1]: sys.exit(f"{file} has {x.shape[1]} channels")
        return x[:, channel - 1]
    if x.shape[1] > 1 and np.ptp(x, 1).std() > .03 * x.std(): print(f"BEWARE: {file} isn't the same on both sides, and this is their mean, which may hide what the effect does: --channel 1 or 2")
    return x.mean(1)
def is_sound(x, file):
    """Stops at numbers that no sound has: what isn't finite, and bytes that were taken for samples of another kind, which are noise at full scale, as loud at the end as at the start."""
    if not np.isfinite(x).all(): sys.exit(f"{file} holds what is no number")
    if len(x) < 400: return
    y, top = x - x.mean(), np.abs(x).max()
    quarters = [q.std() for q in np.array_split(y, 4)]
    if top > .9 and .45 < y.std() / top < .65 and abs(np.mean(y[1:] * y[:-1])) < .1 * y.var() and max(quarters) < 1.15 * min(quarters):
        sys.exit(f"{file} isn't sound: it is even noise at full scale from start to end, as when samples of one kind are read as another")

def load(file, start=0., seconds=None, channel=None):
    """One channel of a sound, or the mean of all, and its rate."""
    source, rate, _ = opened(file)
    x, _ = sf.read(source, start=int(start * rate), stop=int((start + seconds) * rate) if seconds else None, always_2d=True)
    if len(x) < rate / 2: sys.exit(f"{file}: less than half a second there")
    x = one_channel(x, file, channel)
    is_sound(x, file)
    return x, rate

def loads(files, **where):
    got = [load(f, **where) for f in files]
    if len({r for _, r in got}) > 1: sys.exit("the files have different sample rates: " + ", ".join(f"{f} {r}" for f, (_, r) in zip(files, got)))
    for f, (x, _) in zip(files, got):
        if np.abs(x).max() < 1e-6: sys.exit(f"{f} is silent")
    return [x for x, _ in got], got[0][1]

# ---- pair

MOST = .5
def delay(x, y, rate, most=MOST):
    """Samples by which y is behind x, whether it is upside down, and how far the best place stands above any other that isn't next to it. Every frequency counts the same,
    or the note's own turns would do as well as the right place."""
    size = 1 << int(np.ceil(np.log2(len(x) + len(y))))
    a, b, f = np.fft.rfft(x, size), np.fft.rfft(y, size), np.fft.rfftfreq(size, 1 / rate)
    both = b * np.conj(a)
    both *= ((f > 80) & (f < 12_000) & (np.abs(a) > 1e-4 * np.abs(a).max())) / np.maximum(np.abs(both), 1e-30)
    c, n = np.fft.irfft(both, size), int(most * rate)
    c = np.r_[c[-n:], c[:n + 1]]
    i = int(np.argmax(np.abs(c)))
    other = np.abs(c); other = np.r_[other[:max(0, i - rate // 1000)], other[i + rate // 1000:]]
    return i - n, bool(c[i] < 0), float(np.abs(c[i]) / other.max())

def shifted(x, by, length):
    """x later by so many samples, and as long as this, with NaN where it has nothing."""
    out = np.full(length, np.nan)
    a, b = max(0, by), min(length, len(x) + by)
    if b > a: out[a:b] = x[a - by:b - by]
    return out

def where_all_play(*sounds):
    """Without the ends that one of them hasn't: a file that is late stops early."""
    there = np.flatnonzero(~np.isnan(sum(sounds)))
    if not len(there): sys.exit("they don't overlap")
    return [x[there[0]:there[-1] + 1] for x in sounds]

BANDS = np.array([63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000])
SIZE, LONG = 2048, 8192
def levels(x, rate):
    """dB in each octave (rows) over time, 10 ms apart, and where nothing but hiss is to be heard: hiss fills an octave evenly, and notes don't."""
    f, _, z = signal.stft(x, rate, nperseg=SIZE, noverlap=SIZE - rate // 100, boundary=None)
    p, y, hiss = np.abs(z) ** 2 + 1e-20, [], []
    # the overtones of a low note stand closer than the short look can tell apart, and would pass for hiss: so four times as long a one, about the same moments
    g, _, z = signal.stft(np.pad(x, (LONG - SIZE) // 2), rate, nperseg=LONG, noverlap=LONG - rate // 100, boundary=None, padded=False)
    fine = np.abs(z[:, :p.shape[1]]) ** 2 + 1e-20
    fine = np.pad(fine, ((0, 0), (0, p.shape[1] - fine.shape[1])), "edge")
    for b in BANDS:
        if b * 2 ** .5 > rate / 2 + 1: continue
        q = p[(f >= b / 2 ** .5) & (f < b * 2 ** .5)]
        y.append(10 * np.log10(q.sum(0) + 1e-14))
        # white noise has 0.56 here, the overtones of a low E less than 0.1. Fewer than eight lines can't say
        q = fine[(g >= b / 2 ** .5) & (g < b * 2 ** .5)]
        flat = np.exp(np.log(q).mean(0)) / q.mean(0) if len(q) >= 8 else np.zeros(q.shape[1])
        noisy = signal.medfilt(flat, 9) > .4
        quiet = np.median(y[-1][noisy]) if noisy.mean() > .1 else -np.inf
        hiss.append(y[-1] < quiet + 6)
    return np.array(y), np.array(hiss)

def compared(dry, wet, other, rate):
    """`wet` against `other`, both in step: the gain between them, and dB by band, by how loud the dry sound is there and by time, with that gain taken out. None where nothing is to be heard."""
    (d, d_hiss), (w, w_hiss), (o, o_hiss) = (levels(x, rate) for x in (dry, wet, other))
    # noise that was sent in loud is the sound itself
    sent = d_hiss & (d > d.max() - 40)
    w_hiss, o_hiss = w_hiss & ~sent, o_hiss & ~sent
    # what is 60 dB below the loudest of its octave, or 80 below the loudest of all, isn't looked at
    heard = lambda y, hiss: ~hiss & (y > y.max(1, keepdims=True) - 60) & (y > y.max() - 80)
    use = heard(w, w_hiss) | heard(o, o_hiss)
    low = lambda y: np.maximum(y, y.max() - 80)
    off = low(o) - low(w)
    loud = 10 * np.log10((10 ** (d / 10)).sum(0))
    playing = loud > loud.max() - 60
    use &= playing
    if not use.any(): sys.exit("nothing but hiss is to be heard in them at the same time")
    # how much louder it is as a whole, and what most octaves and moments share: a fault in the loudest octave moves the first and would be laid to all the others
    gain = 10 * np.log10((10 ** (o / 10))[:, playing].sum() / (10 ** (w / 10))[:, playing].sum())
    shared = float(np.median([np.median(row[u]) for row, u in zip(off, use) if u.sum() > 5] or [0]))
    off = off - shared
    # hiss against hiss counts only where ours has more
    for row, u, both in zip(off, use, w_hiss & o_hiss & playing & (o > o.max() - 80)):
        if both.sum() > 5 and np.median(row[both]) > 6: u |= both
    hissing = [int(b) for b, h in zip(BANDS, w_hiss) if h[playing].mean() > .5]
    def over(which): return [float(np.median(row[u & which])) if (u & which).sum() > 5 else None for row, u in zip(off, use)]
    everywhere = np.ones(len(loud), bool)
    parts = np.percentile(loud[playing], [0, 33, 67, 100])
    by_level = {name: over((loud >= a) & (loud <= b)) for name, a, b in zip(("softest third", "middle third", "loudest third"), parts, parts[1:])}
    t = np.flatnonzero(playing); cuts = np.linspace(t[0], t[-1] + 1, 5).astype(int)
    by_time = {f"{a / 100:.1f} to {b / 100:.1f} s": over((np.arange(len(loud)) >= a) & (np.arange(len(loud)) < b)) for a, b in zip(cuts, cuts[1:])}
    # a note that dies is soft when it is late
    ranks = lambda x: np.argsort(np.argsort(x))
    same = abs(np.corrcoef(ranks(loud[playing]), ranks(t))[0, 1])
    return {"gain": float(gain), "shared": shared, "hiss": hissing, "rms": float(np.sqrt(np.mean(off[use] ** 2))), "bands": over(everywhere), "level": by_level, "time": by_time, "same": float(same)}

def row(name, x): return f"  {name:15}" + "".join(f"{'.' if v is None else f'{v:+.1f}':>7}" for v in x)

def step(dry, x, rate, name, late=None):
    """x moved to where the dry sound is, and whether it is upside down: None if that can't be told."""
    by, upside, clear = delay(dry, x, rate)
    if late is not None: print(f"{name}: taken as {late} samples behind the dry sound, as you say"); return shifted(x, -late, len(dry)), upside if clear >= 2 and by == late else None
    where = f"{abs(by)} samples ({1e3 * abs(by) / rate:.2f} ms) {'behind' if by > 0 else 'ahead of'}" if by else "in step with"
    if clear < 1.2: print(f"{name}: can't tell how late it is (the best place within {MOST:g} s is {clear:.2f} times as clear as another), so it is taken as it is"); return shifted(x, 0, len(dry)), None
    print(f"{name}: {where} the dry sound, {clear:.1f} times as clear as any other place within {MOST:g} s" + (". DOUBTFUL below 2: sounds that don't belong together get there too. If you know it, say --late" if clear < 2 else "; upside down" if upside else ""))
    return shifted(x, -by, len(dry)), upside if clear >= 2 else None

def pair(a):
    if not a.unit and (a.setting or a.volts): sys.exit("--setting and --volts are for --unit")
    if a.unit and a.ours: sys.exit("ours is a file or a --unit, not both")
    files = [a.dry, a.wet] + ([a.ours] if a.ours else [])
    (dry, wet, *ours), rate = loads(files, channel=a.channel)
    volts = a.volts or [.03, .1, .3, 1]
    if a.unit:
        from fxmatch import knobs_of, unit_of
        unit = unit_of(a.unit)
        knobs = knobs_of(unit, a.setting or next(iter(unit.settings)))
        up = round(unit.rate / rate) or 1
        if abs(up * rate / unit.rate - 1) > .1: sys.exit(f"a file at {rate} Hz can't be played at about {unit.rate:g}")
        x = signal.resample_poly(dry, up, 1) / np.abs(dry).max()
        ours = [signal.resample_poly(y, 1, up) for y in spice.played(unit, [(knobs, v * x, up * rate) for v in volts])]
        if min(np.abs(y).max() for y in ours) < 1e-9: sys.exit("ours is silent")
    n = min(map(len, (dry, wet)))
    dry = dry[:n]
    wet, upside = step(dry, wet, rate, "the real one", a.late)
    if ours:
        ours, turns = zip(*[step(dry, y, rate, f"ours with peaks of {v:g} V" if a.unit else "ours") for y, v in zip(ours, volts)])
    dry, wet, *ours = where_all_play(dry, wet, *ours)
    alone, turned, unknown = compared(dry, wet, dry, rate), False, False
    if ours:
        found = [compared(dry, wet, y, rate) for y in ours]
        best = int(np.argmin([f["rms"] for f in found]))
        if len(found) > 1:
            print("the recording doesn't say how many volts went in. Tried: " + ", ".join(f"{v:g} V {f['rms']:.1f} dB off" for v, f in zip(volts, found)))
            all_alike = np.ptp([f["rms"] for f in found]) < .3
            print(f"below: {volts[best]:g} V" + ("; but it makes no difference, so nothing here says how loud it went in" if all_alike else "; the best is the last that was tried, so try further" if best in (0, len(found) - 1) else ""))
        f = found[best]
        # a distorted sound is more like another distorted one than like the dry one, so the two against each other can say what neither says against that
        _, straight, clear = delay(wet, ours[best], rate)
        if clear >= 2: turned = straight
        elif upside is not None and turns[best] is not None: turned = upside != turns[best]
        else: unknown = True
        if a.levels_kept: f["rms"] = float(np.hypot(f["rms"], f["shared"]))
        print(f"ours against the real one: {f['rms']:.1f} dB rms off over all bands and moments; the dry sound itself would be {alone['rms']:.1f} off" + (". But ours is UPSIDE DOWN against it" if turned else ""))
        if unknown: print("can't tell whether ours is upside down against it")
        if f["rms"] > .8 * alone["rms"]: print("so ours is hardly nearer to it than no effect at all")
    else:
        # what the unit does: the real one over the dry sound
        f = {k: (-v if k in ("gain", "shared") else v) for k, v in alone.items()}
        turn = lambda x: [None if v is None else -v for v in x]
        f |= {"bands": turn(f["bands"]), "level": {k: turn(v) for k, v in f["level"].items()}, "time": {k: turn(v) for k, v in f["time"].items()}}
        print(f"the real one against the dry sound: it changes it by {f['rms']:.1f} dB rms over all bands and moments")
    if a.levels_kept: print(f"{'ours' if ours else 'the real one'} is {f['gain']:+.1f} dB louder as a whole. Below, {f['shared']:+.1f} dB that most octaves share are taken out")
    else: print("the gain that most octaves share is taken out. How loud it is can't be told unless the files kept their levels (--levels-kept; EGFxSet's didn't)")
    if f["hiss"]: print(f"the recording has little but hiss round {', '.join(map(str, f['hiss']))} Hz: that isn't compared, unless ours is louder than it there")
    print(f"dB by which {'ours has more than the real one' if ours else 'the real one has more than the dry sound'}\n" + f"  {'octave round Hz':15}" + "".join(f"{b:7}" for b in BANDS[:len(f['bands'])]))
    print(row("all", f["bands"]))
    for name, x in {**f["level"], **f["time"]}.items(): print(row(name, x))
    few = sum(v is not None for v in f["bands"]) < 3
    if few: print("can't tell: fewer than three octaves could be compared")
    if f["same"] > .8: print("the sound dies away all the time, so what comes from being soft and what from being late can't be told apart here")
    return a.within is None or (f["rms"] <= a.within and not turned and not few)

# ---- movement

MOMENTS, HOP, WINDOW = 64, 128, 4096
def partials(x, sr):
    """The strong ones that stand apart, 70 to 2000 Hz."""
    size = 1 << 19
    y, f = level(np.fft.rfft(x * np.hanning(len(x)), size)), np.fft.rfftfreq(size, 1 / sr)
    at, _ = signal.find_peaks(y, distance=int(35 / f[1]), prominence=15)
    at = [i for i in at if 70 < f[i] < 2000 and y[i] > y.max() - 58]
    # not in the foot of a much louder neighbour
    return np.array([f[i] for i in at if all(y[j] - y[i] < 25 or abs(f[j] - f[i]) > 90 for j in at)])

def movement(x, sr, hz, dry=None):
    """Each partial's level in dB over time, without its decay; over that in the dry sound, if there is one."""
    w, t = np.hanning(WINDOW) / np.hanning(WINDOW).sum(), np.arange(len(x)) / sr
    follow = lambda x: np.array([level(signal.fftconvolve(x * np.exp(-2j * np.pi * f * t), w, "same")[::HOP]) for f in hz])
    y = follow(x) - (0 if dry is None else follow(dry))
    t = t[::HOP]
    keep = (t > .3) & (t < t[-1] - .1)
    t, y = t[keep], y[:, keep]
    return t, np.array([e - np.polyval(np.polyfit(t, e, 3), t) for e in y])

FASTEST = 30
def speed(t, y, low=.8, high=8):
    # five looks a turn at the fastest overtone are enough to find it
    few = max(1, round(1 / (t[1] - t[0]) / (5 * 4 * high)))
    def left(hz, t=t[::few], y=y[:, ::few]):
        a = np.stack([g(2 * np.pi * k * hz * t) for k in (1, 2, 3, 4) for g in (np.cos, np.sin)], 1)
        return np.sum((y.T - a @ np.linalg.lstsq(a, y.T, rcond=None)[0]) ** 2)
    # a long sound tells speeds apart that a short one can't
    step = min(.02, .1 / (t[-1] - t[0]))
    whole = lambda hz: left(hz, t, y)
    fine = lambda hz: min(hz + step * np.arange(-1, 1, .1), key=whole)
    hz = fine(min(np.arange(low, high, step), key=left))
    # half and a third of the speed have its overtones too
    while more := [k * hz for k in (2, 3, 4) if k * hz < FASTEST and whole(fine(k * hz)) < 1.1 * whole(hz)]: hz = fine(more[-1])
    return hz

def folded(t, y, hz, which=None):
    """All turns laid over each other: the median at each moment. `which`: only every other turn."""
    turns = t * hz
    moment = (turns % 1 * MOMENTS).astype(int)
    use = np.ones(len(t), bool) if which is None else turns.astype(int) % 2 == which
    # where a turn is a round number of hops, some moments are never looked at
    seen = np.array([k for k in range(MOMENTS) if ((moment == k) & use).any()])
    if not len(seen): return np.full((len(y), MOMENTS), np.nan)
    m = np.array([np.interp(range(MOMENTS), seen, [np.median(e[(moment == k) & use]) for k in seen], period=MOMENTS) for e in y])
    return m - m.mean(1, keepdims=True)

def match(ours, real):
    """dB rms off and correlation, with the turn started where it is nearest."""
    off, k = min((np.sqrt(np.mean((np.roll(ours, k, 1) - real) ** 2)), k) for k in range(MOMENTS))
    return off, np.corrcoef(np.roll(ours, k, 1).ravel(), real.ravel())[0, 1]

def controls(models, real, all_move=False):
    """The best correlation that wrong models get with the same freedom: run backwards, and with their partials exchanged at random, a hundred times. `all_move`: none stays in its place,
    as with few partials half of them often would."""
    most = lambda ys: max(match(y, real)[1] for y in ys)
    dice, n, orders = np.random.default_rng(0), len(real), []
    while len(orders) < 100:
        p = dice.permutation(n)
        if not (all_move and (p == np.arange(n)).any()): orders.append(p)
    return most(y[:, ::-1] for y in models), [most(y[p] for y in models) for p in orders]

def rms(e): return np.sqrt(np.nanmean(e ** 2))
STEADY = .55
def turns_of(x, sr, f, dry=None, low=.8):
    """Its speed, one turn of it, and how far its odd turns are from its even ones."""
    t, y = movement(x, sr, f, dry)
    hz = speed(t, y, low)
    return hz, folded(t, y, hz), rms(folded(t, y, hz, 1) - folded(t, y, hz, 0))

def move(a):
    files = [a.real] + ([a.ours] if a.ours else []) + ([a.dry] if a.dry else [])
    got, sr = loads(files, start=a.start, seconds=a.seconds, channel=a.channel)
    dry = got.pop()[:min(map(len, got))] if a.dry else None
    if dry is not None: dry, *got = where_all_play(dry, *[step(dry, x, sr, name)[0] for x, name in zip(got, ("the real one", "ours"))])
    f = partials(got[0] if dry is None else dry, sr)
    if len(f) < 5: sys.exit(f"only {len(f)} partials stand apart, and 5 are needed: a chord or a low note that rings on")
    long = min(map(len, got)) / sr - .4
    if long < 1: sys.exit("too short: it takes 1.4 s, and three turns")
    low = max(.05, 3 / long)
    print(f"partials at {np.round(f).astype(int).tolist()} Hz")
    known = []
    for x, name in zip(got, ("the real one", "ours")):
        hz, y, apart = turns_of(x, sr, f, dry, low)
        steady = apart < STEADY * rms(y)
        print(f"{name}: {hz:.2f} turns a second; the partials move by {rms(y):.1f} dB rms, and odd turns differ from even ones by {apart:.1f}" if steady else
              f"{name}: can't tell. Nothing repeats clearly at any speed from {low:.2f} to 8 a second: at the best one the partials move by {rms(y):.1f} dB rms, and odd turns differ from even ones by {apart:.1f}")
        if steady and dry is not None:
            # strings that beat do it with the dry sound too, and an effect that only bends changes how deep they beat
            t, own = movement(dry, sr, f)
            if rms(folded(t, own, hz)) > rms(y) / 4 and rms(folded(t, own, hz, 1) - folded(t, own, hz, 0)) < STEADY * rms(folded(t, own, hz)):
                steady = False
                print(f"  but the dry sound repeats at that speed too, by {rms(folded(t, own, hz)):.1f} dB: can't tell whether the effect moves or the strings beat")
        known.append((hz, y, steady))
    if dry is None: print("without the dry sound (--dry), strings that beat with each other pass for an effect that moves")
    if len(known) == 1: return known[0][2]
    (hz, real, a_turns), (ours_hz, ours, b_turns) = known
    if not (a_turns and b_turns): print("can't tell whether they move alike"); return False
    off, alike = match(ours, real)
    backwards, mixed = controls([ours], real, all_move=True)
    # sweeps that are as quick up as down are their own backwards
    even = min(match(y[:, ::-1], y)[1] for y in (ours, real)) > .9
    print(f"one turn of ours against one of the real one: {off:.1f} dB off, correlation {alike:.2f}. Ours backwards {backwards:.2f}{', which says nothing as both go up as they go down' if even else ''}; its partials exchanged {np.median(mixed):.2f}, at most {max(mixed):.2f} of 100")
    if alike < max(-1 if even else backwards, *mixed) + .05: print("can't tell: a wrong movement would do about as well"); return False
    depth, fast = rms(ours) / rms(real), ours_hz / hz
    but = [f"ours is {depth:.2f} times as deep"] * (not bool(.75 < depth < 1.33)) + [f"ours is {fast:.2f} times as fast"] * bool(abs(fast - 1) > .03) + [f"one turn is {off:.1f} dB off where the real one moves by {rms(real):.1f}"] * bool(off > .5 * rms(real))
    print("they move alike" if not but else "they have something in common, but " + "; ".join(but))
    return not but

# ---- EGFxSet

EGFXSET = "https://zenodo.org/api/records/7044411/files/{}.zip/content"
EFFECTS = "RAT", "TubeScreamer", "BluesDriver", "Chorus", "Phaser", "Flanger", "TapeEcho", "Sweep-Echo", "Digital-Delay", "Plate-Reverb", "Hall-Reverb", "Spring-Reverb"
class Far(io.RawIOBase):
    """A file on a server that gives parts of it. This one fails now and then."""
    def __init__(self, url):
        self.url, self.at = url, 0
        self.size = int(self.ask("0-0")[1]["Content-Range"].split("/")[1])
    def ask(self, part):
        for again in range(8):
            try:
                with urllib.request.urlopen(urllib.request.Request(self.url, headers={"Range": f"bytes={part}"}), timeout=20) as r:
                    if r.status != 206: raise OSError("the server gives only the whole file")
                    return r.read(), r.headers
            except Exception as e:
                if getattr(e, "code", None) == 404 or again == 7: sys.exit(f"{self.url}: {e}")
                time.sleep(1 + 2 * again)
    def seekable(self): return True
    def readable(self): return True
    def tell(self): return self.at
    def seek(self, to, how=0): self.at = (0, self.at, self.size)[how] + to; return self.at
    def readinto(self, b):
        n = min(len(b), self.size - self.at)
        if n <= 0: return 0
        got = self.ask(f"{self.at}-{self.at + n - 1}")[0]
        b[:len(got)] = got; self.at += len(got)
        return len(got)

def fetch(a):
    """Single notes out of archives of 430 MB each."""
    if a.effect not in EFFECTS: sys.exit(f"no {a.effect}: there are {', '.join(EFFECTS)}")
    folder = pathlib.Path(a.folder); folder.mkdir(parents=True, exist_ok=True)
    for effect in ("Clean", a.effect):
        if all((folder / f"{effect}-{n.replace('/', '-')}.wav").exists() for n in a.notes): continue
        archive = zipfile.ZipFile(io.BufferedReader(Far(EGFXSET.format(effect)), 1 << 17))
        for n in a.notes:
            if f"{effect}/{n}.wav" not in archive.namelist(): sys.exit(f"no {effect}/{n}.wav: a note is Bridge/6-3, which is the pickup, the string and the fret")
            (folder / f"{effect}-{n.replace('/', '-')}.wav").write_bytes(archive.read(f"{effect}/{n}.wav"))
    print(f"{len(a.notes)} dry and as many through the {a.effect} in {folder}. EGFxSet, CC BY 4.0: Pedroza, Meza-de la Rosa, Roman and others, 2022; name it where you use it")
    return True
