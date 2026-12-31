"""The half of scripts/fxmatch.py that listens: a recording of a real unit against the dry sound that went in, and against ours. Import it, or use that script."""
import io, os, pathlib, sys, time, urllib.request, zipfile
import numpy as np
import soundfile as sf
from scipy import signal
import spice

def level(x): return 20 * np.log10(np.abs(x) + 1e-7)

def load(file, start=0., seconds=None):
    """One channel of a sound, as the mean of all, and its rate."""
    try: rate = sf.info(file).samplerate
    except (OSError, RuntimeError) as e: sys.exit(f"{file}: {e}")
    x, _ = sf.read(file, start=int(start * rate), stop=int((start + seconds) * rate) if seconds else None, always_2d=True)
    if len(x) < rate / 2: sys.exit(f"{file}: less than half a second there")
    return x.mean(1), rate

def loads(files, **where):
    got = [load(f, **where) for f in files]
    if len({r for _, r in got}) > 1: sys.exit("the files have different sample rates: " + ", ".join(f"{f} {r}" for f, (_, r) in zip(files, got)))
    return [x for x, _ in got], got[0][1]

# ---- pair

def delay(x, y, rate, most=.05):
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
    """x later by so many samples, and as long as this."""
    out = np.zeros(length)
    a, b = max(0, by), min(length, len(x) + by)
    if b > a: out[a:b] = x[a - by:b - by]
    return out

BANDS = np.array([63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000])
SIZE = 2048
def levels(x, rate):
    """dB in each octave (rows) over time, 10 ms apart."""
    f, _, z = signal.stft(x, rate, nperseg=SIZE, noverlap=SIZE - rate // 100, boundary=None)
    p = np.abs(z) ** 2
    return np.array([10 * np.log10(p[(f >= b / 2 ** .5) & (f < b * 2 ** .5)].sum(0) + 1e-14) for b in BANDS if b * 2 ** .5 < rate / 2 + 1])

def heard(y, floor=10, span=60):
    """Where a band is above its own noise by so many dB, and not further than `span` below its loudest."""
    quiet = np.percentile(y, 2, axis=1, keepdims=True)
    top = y.max(1, keepdims=True)
    return (y > np.where(top - quiet > 20, quiet + floor, -np.inf)) & (y > top - span) & (y > y.max() - 80)

def compared(dry, wet, other, rate):
    """`wet` against `other`, both in step: the gain between them, and dB by band, by how loud the dry sound is there and by time, with that gain taken out. None where nothing is to be heard."""
    d, w, o = (levels(x, rate) for x in (dry, wet, other))
    use = heard(w) | heard(o)
    use &= (w > w.max() - 80) | (o > o.max() - 80)
    # whoever has nothing in a band counts as being at the bottom of what can be heard
    low = lambda y: np.maximum(y, y.max() - 80)
    off = low(o) - low(w)
    loud = 10 * np.log10((10 ** (d / 10)).sum(0))
    playing = loud > loud.max() - 60
    use &= playing
    # by energy, as an ear would set it
    gain = 10 * np.log10((10 ** (o / 10))[:, playing].sum() / (10 ** (w / 10))[:, playing].sum())
    off = off - gain
    def over(which): return [float(np.median(row[u & which])) if (u & which).sum() > 5 else None for row, u in zip(off, use)]
    everywhere = np.ones(len(loud), bool)
    parts = np.percentile(loud[playing], [0, 33, 67, 100])
    by_level = {name: over((loud >= a) & (loud <= b)) for name, a, b in zip(("softest third", "middle third", "loudest third"), parts, parts[1:])}
    t = np.flatnonzero(playing); cuts = np.linspace(t[0], t[-1] + 1, 5).astype(int)
    by_time = {f"{a / 100:.1f} to {b / 100:.1f} s": over((np.arange(len(loud)) >= a) & (np.arange(len(loud)) < b)) for a, b in zip(cuts, cuts[1:])}
    # a note that dies is soft when it is late
    ranks = lambda x: np.argsort(np.argsort(x))
    same = abs(np.corrcoef(ranks(loud[playing]), ranks(t))[0, 1])
    return {"gain": float(gain), "rms": float(np.sqrt(np.mean(off[use] ** 2))), "bands": over(everywhere), "level": by_level, "time": by_time, "same": float(same)}

def row(name, x): return f"  {name:15}" + "".join(f"{'.' if v is None else f'{v:+.1f}':>7}" for v in x)

def step(dry, x, rate, name):
    by, upside, clear = delay(dry, x, rate)
    if clear < 1.2: print(f"{name}: can't tell how late it is (the best place is {clear:.2f} times as good as another), so it is taken as it is"); by = 0
    else: print(f"{name}: {f'{abs(by)} samples ({1e3 * abs(by) / rate:.2f} ms) ' + ('behind' if by > 0 else 'ahead of') if by else 'in step with'} the dry sound, {clear:.1f} times as clear as any other place{'; upside down' if upside else ''}")
    return shifted(x, -by, len(dry))

def pair(a):
    files = [a.dry, a.wet] + ([a.ours] if a.ours else [])
    (dry, wet, *ours), rate = loads(files)
    if a.unit:
        from fxmatch import knobs_of, unit_of
        unit = unit_of(a.unit); name, *settings = a.setting or [next(iter(unit.settings))]
        if settings: sys.exit("one --setting")
        knobs, volts = knobs_of(unit, name), a.volts
        up = round(unit.rate / rate) or 1
        if abs(up * rate / unit.rate - 1) > .1: sys.exit(f"a file at {rate} Hz can't be played at about {unit.rate:g}")
        x = signal.resample_poly(dry, up, 1) / np.abs(dry).max()
        ours = [signal.resample_poly(y, 1, up) for y in spice.played(unit, [(knobs, v * x, up * rate) for v in volts])]
    n = min(map(len, (dry, wet)))
    dry, wet = dry[:n], step(dry[:n], wet, rate, "the real one")
    alone = compared(dry, wet, dry, rate)
    if ours:
        ours = [step(dry, y, rate, f"ours with peaks of {v:g} V" if a.unit else "ours") for y, v in zip(ours, a.volts)]
        found = [compared(dry, wet, y, rate) for y in ours]
        best = int(np.argmin([f["rms"] for f in found]))
        if len(found) > 1:
            print("the recording doesn't say how many volts went in. Tried: " + ", ".join(f"{v:g} V {f['rms']:.1f} dB off" for v, f in zip(a.volts, found)))
            all_alike = np.ptp([f["rms"] for f in found]) < .3
            print(f"below: {a.volts[best]:g} V" + ("; but it makes no difference, so nothing here says how loud it went in" if all_alike else "; the best is the last that was tried, so try further" if best in (0, len(found) - 1) else ""))
        f = found[best]
        print(f"ours against the real one: {f['rms']:.1f} dB rms off over all bands and moments; the dry sound itself would be {alone['rms']:.1f} off")
        if f["rms"] > .8 * alone["rms"]: print("so ours is hardly nearer to it than no effect at all")
    else:
        # what the unit does: the real one over the dry sound
        f = {k: (-v if k == "gain" else v) for k, v in alone.items()}
        turn = lambda x: [None if v is None else -v for v in x]
        f |= {"bands": turn(f["bands"]), "level": {k: turn(v) for k, v in f["level"].items()}, "time": {k: turn(v) for k, v in f["time"].items()}}
        print(f"the real one against the dry sound: it changes it by {f['rms']:.1f} dB rms over all bands and moments")
    if a.levels_kept: print(f"{'ours' if ours else 'the real one'} is {f['gain']:+.1f} dB louder, which is taken out below")
    else: print("one gain is taken out. How loud it is can't be told unless the files kept their levels (--levels-kept; EGFxSet's didn't)")
    print(f"dB by which {'ours has more than the real one' if ours else 'the real one has more than the dry sound'}\n" + f"  {'octave round Hz':15}" + "".join(f"{b:7}" for b in BANDS[:len(f['bands'])]))
    print(row("all", f["bands"]))
    for name, x in {**f["level"], **f["time"]}.items(): print(row(name, x))
    if f["same"] > .8: print("the sound dies away all the time, so what comes from being soft and what from being late can't be told apart here")
    return a.within is None or f["rms"] <= a.within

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

def speed(t, y, low=.8, high=8):
    def left(hz):
        a = np.stack([g(2 * np.pi * k * hz * t) for k in (1, 2, 3, 4) for g in (np.cos, np.sin)], 1)
        return np.sum((y.T - a @ np.linalg.lstsq(a, y.T, rcond=None)[0]) ** 2)
    rough = min(np.arange(low, high, .02), key=left)
    # half the speed has all of its overtones too
    while 2 * rough < high and left(2 * rough) < 1.1 * left(rough): rough *= 2
    return min(np.arange(rough - .02, rough + .02, .002), key=left)

def folded(t, y, hz, which=None):
    """All turns laid over each other: the median at each moment. `which`: only every other turn."""
    turns = t * hz
    moment = (turns % 1 * MOMENTS).astype(int)
    use = np.ones(len(t), bool) if which is None else turns.astype(int) % 2 == which
    m = np.array([[np.median(e[(moment == k) & use]) for k in range(MOMENTS)] for e in y])
    return m - m.mean(1, keepdims=True)

def match(ours, real):
    """dB rms off and correlation, with the turn started where it is nearest."""
    off, k = min((np.sqrt(np.mean((np.roll(ours, k, 1) - real) ** 2)), k) for k in range(MOMENTS))
    return off, np.corrcoef(np.roll(ours, k, 1).ravel(), real.ravel())[0, 1]

def controls(models, real):
    """The best correlation that wrong models get with the same freedom: run backwards, and with their partials exchanged at random, a hundred times."""
    most = lambda ys: max(match(y, real)[1] for y in ys)
    dice = np.random.default_rng(0)
    return most(y[:, ::-1] for y in models), [most(y[p] for y in models) for p in (dice.permutation(len(real)) for _ in range(100))]

def rms(e): return np.sqrt(np.nanmean(e ** 2))
def turns_of(x, sr, f, dry=None, low=.8):
    """Its speed, one turn of it, and how far its odd turns are from its even ones."""
    t, y = movement(x, sr, f, dry)
    hz = speed(t, y, low)
    return hz, folded(t, y, hz), rms(folded(t, y, hz, 1) - folded(t, y, hz, 0))

def move(a):
    files = [a.real] + ([a.ours] if a.ours else []) + ([a.dry] if a.dry else [])
    got, sr = loads(files, start=a.start, seconds=a.seconds)
    dry = got.pop()[:min(map(len, got))] if a.dry else None
    if dry is not None: got = [step(dry, x, sr, name) for x, name in zip(got, ("the real one", "ours"))]
    f = partials(got[0] if dry is None else dry, sr)
    if len(f) < 3: sys.exit(f"only {len(f)} partials stand apart: a chord or a low note that rings on is needed")
    low = max(.1, 3 / (len(got[0]) / sr - .4))
    print(f"partials at {np.round(f).astype(int).tolist()} Hz")
    known = []
    for x, name in zip(got, ("the real one", "ours")):
        hz, y, apart = turns_of(x, sr, f, dry, low)
        steady = apart < .55 * rms(y)
        print(f"{name}: {hz:.2f} turns a second; the partials move by {rms(y):.1f} dB rms, and odd turns differ from even ones by {apart:.1f}" if steady else
              f"{name}: can't tell. Nothing repeats clearly at any speed from {low:.1f} to 8 a second: at the best one the partials move by {rms(y):.1f} dB rms, and odd turns differ from even ones by {apart:.1f}")
        known.append((hz, y, steady))
    if len(known) == 1: return known[0][2]
    (hz, real, a_turns), (ours_hz, ours, b_turns) = known
    off, alike = match(ours, real)
    backwards, mixed = controls([ours], real)
    # a sweep that is as quick up as down is itself backwards
    even = match(ours[:, ::-1], ours)[1] > .9
    print(f"one turn of ours against one of the real one: {off:.1f} dB off, correlation {alike:.2f}. Ours backwards {backwards:.2f}{', which says nothing as it goes up as it goes down' if even else ''}; its partials exchanged {np.median(mixed):.2f}, at most {max(mixed):.2f} of 100")
    if not (a_turns and b_turns): print("can't tell, as one of them doesn't repeat"); return False
    good = alike > max(-1 if even else backwards, *mixed) + .05
    print("they move alike" if good else "can't tell: a wrong movement would do about as well")
    if abs(ours_hz / hz - 1) > .03: print(f"but ours is {ours_hz / hz:.2f} times as fast")
    return good

# ---- EGFxSet

EGFXSET = "https://zenodo.org/api/records/7044411/files/{}.zip/content"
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
                if again == 7: sys.exit(f"{self.url}: {e}")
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
    folder = pathlib.Path(a.folder); folder.mkdir(parents=True, exist_ok=True)
    for effect in ("Clean", a.effect):
        if all((folder / f"{effect}-{n.replace('/', '-')}.wav").exists() for n in a.notes): continue
        archive = zipfile.ZipFile(io.BufferedReader(Far(EGFXSET.format(effect)), 1 << 17))
        for n in a.notes:
            if f"{effect}/{n}.wav" not in archive.namelist(): sys.exit(f"no {effect}/{n}.wav: a note is Bridge/6-3, which is the pickup, the string and the fret")
            (folder / f"{effect}-{n.replace('/', '-')}.wav").write_bytes(archive.read(f"{effect}/{n}.wav"))
    print(f"{len(a.notes)} dry and as many through the {a.effect} in {folder}. EGFxSet, CC BY 4.0: Pedroza, Meza-de la Rosa, Roman and others, 2022; name it where you use it")
    return True
