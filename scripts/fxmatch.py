#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy", "soundfile", "pillow", "pypdfium2"]
# ///
"""Holds an effect against its circuit and against a real one: `fxmatch.py -h` lists the commands, `fxmatch.py curve -h` the options of one. notes/fxmatch.md says which answers what,
and what each can't tell.

UNIT is a circuit script's name without `_circuit.py`: `vibe` is scripts/vibe_circuit.py, whose `UNIT` says what there is. A SETTING is one of the names there, with knobs changed
after commas: `bright` or `bright,vibrato=1`. Needs ngspice (brew install ngspice) for `curve`, `drive`, `fit` and most `wiring`.
"""
import argparse, importlib, inspect, pathlib, sys
import numpy as np
from scipy.optimize import least_squares
from scipy.signal import find_peaks
import fxmatch_hit
import fxmatch_readings
import fxmatch_sheet
import fxmatch_sound as sound
import spice
from spice import db

def unit_of(name):
    try: return importlib.import_module(f"{name}_circuit").UNIT
    except ModuleNotFoundError as e:
        if e.name != f"{name}_circuit": raise
        sys.exit(f"no scripts/{name}_circuit.py")
    except AttributeError: sys.exit(f"scripts/{name}_circuit.py has no UNIT")

def knobs_of(unit, setting):
    name, *changes = setting.split(",")
    if name not in unit.settings: sys.exit(f"no setting {name}: there are {', '.join(unit.settings)}")
    knobs = dict(unit.settings[name])
    for change in changes:
        knob, _, value = change.partition("=")
        if knob not in knobs: sys.exit(f"no knob {knob}: {name} has {', '.join(knobs)}")
        try: value = [float(v) for v in value.split("/")]
        except ValueError: sys.exit(f"{change}: a knob is changed as {knob}=1.5, a list of them as {knob}=1/2/3")
        if len(value) != np.size(knobs[knob]): sys.exit(f"{knob} is {np.size(knobs[knob])} numbers, not {len(value)}")
        knobs[knob] = value if np.ndim(knobs[knob]) else value[0]
    return knobs

# ---- curve

HZ = 10, 20_000
def measured(file):
    """Points read off a paper: lines of hertz and dB. `# level: relative` says that their 0 dB isn't volts out over volts in."""
    try: text = pathlib.Path(file).read_text()
    except OSError as e: sys.exit(f"{file}: {e.strerror}")
    if "source:" not in text: sys.exit(f"{file} doesn't say where it is from: a line `# source: ...`")
    try: hz, level = np.loadtxt(text.splitlines(), ndmin=2).T
    except ValueError: sys.exit(f"{file}: lines of hertz and dB, with a space between them")
    keep = (hz >= HZ[0]) & (hz <= HZ[1])
    if keep.sum() < 3: sys.exit(f"{file}: {keep.sum()} of {len(hz)} points are from {HZ[0]} to {HZ[1]} Hz, too few to compare. Are they in hertz?")
    if not keep.all(): print(f"{(~keep).sum()} of {len(hz)} measured points are left out: they aren't from {HZ[0]} to {HZ[1]} Hz")
    order = np.argsort(hz[keep])
    return hz[keep][order], level[keep][order], "level: relative" in text

def drawing_curve(net, out, a_decade=200):
    """Hertz, and by how much and with what turn a small sound gets through a netlist."""
    v = out[2:-1]
    d = spice.run(net, f"ac dec {a_decade} {HZ[0]} {HZ[1]}", f"vr({v}) vi({v})")
    return d[:, 0], d[:, 1] + 1j * d[:, 2]

CLICKS, FINER = (1e-5, 1e-4, 1e-3, 1e-2), 4
def our_curves(unit, settings, hz):
    """For each setting the same from ours, once in steps `FINER` times as fine, and what to beware of. It comes from what follows a small click: one up and one down, as half of the
    difference leaves out what is there at rest. Too large a click bends, and too small a one gets lost in what the solver leaves open; so of four sizes it takes the two that agree
    best, and the larger of them: the bass of a click is weak, and weaker for the solver in finer steps."""
    def answers(clicks, rate):
        """For each (setting, volts): what follows, and its spectrum at `hz`."""
        def click(volts):
            x = np.zeros(int(unit.listen * rate)); x[0] = volts * rate / unit.rate
            return x
        y = spice.played(unit, [(k, click(s * v), rate) for k, v in clicks for s in (1, -1)])
        for (_, v), up, down in zip(clicks, y[::2], y[1::2]):
            h = (up - down) / 2 / v * unit.rate / rate
            size = 1 << int(np.ceil(np.log2(16 * len(h))))
            yield h, np.interp(hz, np.fft.rfftfreq(size, 1 / rate), np.fft.rfft(h, size))
    found, all_sizes = [], answers([(k, v) for k in settings for v in CLICKS], unit.rate)
    for _ in settings:
        sizes = [next(all_sizes) for _ in CLICKS]
        apart = [against(hz, db(np.abs(a[1])), db(np.abs(b[1])))[0] for a, b in zip(sizes, sizes[1:])]
        i, beware = int(np.argmin(apart)), []
        h, y = sizes[i + 1]
        if apart[i] > .1: beware.append(f"clicks of {CLICKS[i] * 1e3:g} and {CLICKS[i + 1] * 1e3:g} mV give curves {apart[i]:.2f} dB apart, and other sizes more: it bends even a small sound, so this curve is a guess")
        if np.abs(h[-len(h) // 10:]).sum() > .01 * np.median(np.abs(y)): beware.append(f"it still rings {unit.listen:g} s after a click, so this curve is wrong: raise `listen` in the UNIT")
        found.append((CLICKS[i + 1], y, beware))
    fine = answers([(k, v) for k, (v, *_) in zip(settings, found)], FINER * unit.rate)
    return [(y, f, beware) for (_, y, beware), (_, f) in zip(found, fine)]

def turning(hz, level, least=1.0):
    """Peaks and dips that stand out by at least so many dB: (peak or dip, hertz, dB, Q). Q is a peak's hertz over what lies within 3 dB of it: None where a neighbour or the end comes first, or fewer
    than three points lie there. A dip has none, as it would follow from the depth."""
    f, found = np.log(hz), []
    for kind, y in (("peak", level), ("dip", -level)):
        for i in find_peaks(y, prominence=least)[0]:
            at, top, q = f[i], y[i], None
            # the top of a parabola through three points, unless they are too far apart for one
            if min(y[i - 1], y[i + 1]) > y[i] - 3:
                a, b, c = np.polyfit(f[i - 1:i + 2] - f[i], y[i - 1:i + 2], 2)
                at, top = f[i] - b / (2 * a), c - b * b / (4 * a)
            ends = []
            for side in (-1, 1) if kind == "peak" else ():
                k, low = i, y[i]
                while 0 <= k < len(y) and y[k] > top - 3 and y[k] < low + .5: low, k = min(low, y[k]), k + side
                if 0 <= k < len(y) and y[k] <= top - 3: ends.append((k, np.interp(top - 3, [y[k], y[k - side]], [f[k], f[k - side]])))
            if len(ends) == 2 and ends[1][0] - ends[0][0] > 3: q = float(np.exp(at) / (np.exp(ends[1][1]) - np.exp(ends[0][1])))
            found.append((kind, float(np.exp(at)), float(top if kind == "peak" else -top), q))
    return sorted(found, key=lambda x: x[1])
def in_words(found):
    return "; ".join(f"{kind} {hz:.4g} Hz {level:.1f} dB" + (f" Q {q:.2f}" if q else "") for kind, hz, level, q in found) or "no peak or dip of 1 dB"

def against(hz, one, other):
    """The greatest difference, and where."""
    i = np.argmax(np.abs(one - other))
    return float(abs(one[i] - other[i])), float(hz[i])

def curve(a):
    unit, off = unit_of(a.unit), []
    settings = [knobs_of(unit, s) for s in a.settings]
    if a.measured and len(settings) > 1: sys.exit("one setting at a time against a measurement")
    points = measured(a.measured) if a.measured else None
    if a.within is not None and not (unit.plays or points): sys.exit("nothing to compare: the UNIT has no `plays`, and there is no --measured")
    ways = [k | more for k in settings for more in ([{}, unit.alike] if unit.plays and unit.alike else [{}])]
    drawn = spice.together(lambda k: drawing_curve(unit.net(**k), unit.output(k)), [(k,) for k in ways])
    hz = drawn[0][0]
    drawn = [[x for _, x in drawn[i:i + len(ways) // len(settings)]] for i in range(0, len(ways), len(ways) // len(settings))]
    ours = our_curves(unit, settings, hz) if unit.plays else [None] * len(settings)
    for name, (theirs, *alike), mine in zip(a.settings, drawn, ours):
        rows = {"ngspice": db(np.abs(theirs))} | ({"ours": db(np.abs(mine[0]))} if mine else {})
        print(f"{name}, dB")
        if points:
            f, level, relative = points
            for who, y in rows.items():
                there = np.interp(np.log(f), np.log(hz), y)
                shift = np.mean(there - level) if relative else 0
                far, at = against(f, there, level + shift)
                off.append(far)
                print(f"  {who} against {len(f)} measured points: at most {far:.1f} dB off, at {at:.0f} Hz; rms {np.sqrt(np.mean((there - level - shift) ** 2)):.1f}" + (f"; its 0 dB taken as {shift:+.1f}, so how loud it is isn't checked" if relative else ""))
            print(f"  measured: {in_words(turning(f, level))}")
        for who, y in rows.items(): print(f"  {who + ':':9} {in_words(turning(hz, y))}")
        at = [30, 60, 100, 200, 300, 600, 1000, 2000, 3000, 5000, 8000, 16000]
        print("  " + f"{'Hz':9}" + "".join(f"{x:8}" for x in at))
        for who, y in rows.items(): print("  " + f"{who:9}" + "".join(f"{x:8.2f}" for x in np.interp(np.log(at), np.log(hz), y)))
        if mine:
            now, fine, beware = mine
            same = alike[0] if alike else theirs
            far, at = against(hz, db(np.abs(same)), db(np.abs(now)))
            off.append(far)
            print(f"  ours is at most {far:.2f} dB from ngspice{' with the models that ours has' if alike else ''}, at {at:.0f} Hz; in steps {FINER} times as fine {{:.2f}}, at {{:.0f}} Hz".format(*against(hz, db(np.abs(same)), db(np.abs(fine)))))
            if alike: print("  what the drawing's models have besides ({}) changes at most {:.2f} dB, at {:.0f} Hz".format(", ".join(unit.alike), *against(hz, db(np.abs(theirs)), db(np.abs(same)))))
            low = hz < 2000
            if np.sum((now * np.conj(same)).real[low]) < 0:
                off.append(np.inf)
                beware.append("ours comes out upside down")
            for x in beware: print(f"  BEWARE: {x}")
            if any("this curve is" in x for x in beware): off.append(np.inf)
    return a.within is None or all(x <= a.within for x in off)

# ---- drive

TURNS, LISTENS, TOP = 20, .5, 20_000
def harmonics_of(y, hz, late=0):
    """Volts of each harmonic up to 20 kHz, five at the least, from whole turns of a tone that was a sine at the time 0. How they are turned is against the tone, so a delay doesn't show."""
    lines = np.fft.rfft(y)
    n = np.arange(1, max(5, TOP // hz) + 1)
    turns = round(len(y) * hz * late) if late else TURNS
    h = np.where(n * turns < len(lines), lines[np.minimum(n * turns, len(lines) - 1)], 0) * 2 / len(y)
    return h
def drawing_tone(net, out, hz, settle):
    """The harmonics of a tone through a netlist, once it has settled."""
    points = max(200, 5 * TOP // hz)
    step = 1 / hz / points
    settle = np.ceil(settle * hz) / hz
    d = spice.run(net, f"tran {step} {settle + TURNS / hz} {settle} {step}", out)
    at = settle + np.arange(TURNS * 2048) / 2048 / hz
    return harmonics_of(np.interp(at, d[:, 0], d[:, 1]), hz)

def our_tones(unit, jobs):
    """For each (knobs, hertz, volts) the same from ours, and the loudest thing that is no harmonic: its hertz and volts, up to 20 kHz."""
    rate, n = unit.rate, int(unit.rate * LISTENS)
    skip = int(np.ceil(np.ceil(unit.settle / LISTENS) * n))
    found = []
    # a few at a time: a second of sound is 0.8 MB, there and back
    for i in range(0, len(jobs), 24):
        some = jobs[i:i + 24]
        sounds = [(k, volts * np.sin(2 * np.pi * hz * np.arange(skip + n) / rate), rate) for k, hz, volts in some]
        for y, (_, hz, _) in zip(spice.played(unit, sounds), some):
            y = y[skip:]
            tone = harmonics_of(y, hz, 1 / rate)
            # a window that keeps loud harmonics out of the lines beside them
            w = np.blackman(n)
            y = np.abs(np.fft.rfft((y - y.mean()) * w)) * 2 / w.sum()
            f = np.arange(len(y)) / LISTENS
            near = np.abs(f - hz * np.round(f / hz)) <= 3 / LISTENS
            y[near | (f < 30) | (f > TOP)] = 0
            found.append((tone, f[np.argmax(y)], y.max()))
    return found

def upper(h): return float(db(np.sqrt(np.sum(np.abs(h[5:]) ** 2)) / abs(h[0])))
def as_row(volts, h): return f"({volts:g}, [{abs(h[0]):.4f}, {', '.join(f'{x:.1f}' for x in db(np.abs(h[1:5] / h[0])))}]), {upper(h):6.1f}"
def apart(mine, same):
    """dB between two tones; dB in the worst of their harmonics that is above -60 dB, the sixth and up as one; and what is turned the other way."""
    x, y = ([*db(np.abs(h[1:5] / h[0])), upper(h)] for h in (mine, same))
    x, y = np.array(x), np.array(y)
    far = np.abs(np.maximum(x, -80) - np.maximum(y, -80))[np.maximum(x, y) > -60].max(initial=0)
    turned = ["the tone is upside down"] if (mine[0] * np.conj(same[0])).real < 0 else []
    # against the tone, so that neither a delay nor being upside down counts twice
    # up to the 10th and 10 kHz: above that the solver's steps turn them too
    n = np.arange(2, max(5, min(10, len(same) // 2)) + 1)
    a, b = (h[n - 1] / (h[0] / abs(h[0])) ** n for h in (mine, same))
    for n, p, q in zip(n, a * (1 if not turned else (-1.) ** (n - 1)), b):
        if min(abs(p), abs(q)) > .003 * abs(same[0]) and (p * np.conj(q)).real < 0: turned.append(f"harmonic {n} is turned the other way, as if it bent on the other side")
    return abs(float(db(abs(mine[0]) / abs(same[0])))), float(far), turned
def drive(a):
    unit, off = unit_of(a.unit), []
    settings, volts, tones = [knobs_of(unit, s) for s in a.settings], a.volts or unit.volts, a.hz
    for hz in tones:
        if hz % 2: sys.exit(f"{hz} Hz: a tone has to be a multiple of 2 Hz")
    if a.within is not None and not unit.plays: sys.exit("nothing to compare: the UNIT has no `plays`")
    jobs = [(k, hz, v) for k in settings for hz in tones for v in volts]
    drawn = lambda more: spice.together(lambda k, hz, v: drawing_tone(unit.net(source=f"SIN(0 {v} {hz})", **{**k, **more}), unit.output(k), hz, unit.settle), jobs)
    theirs = drawn({})
    alike = drawn(unit.alike) if unit.alike and unit.plays else theirs
    ours = our_tones(unit, jobs) if unit.plays else []
    # tones that no sample rate is a multiple of: what folds back would hide among the harmonics of the others
    odd = [(k, hz, v) for k in settings for hz in (3110, 5002) for v in volts] if unit.plays else []
    folds = iter(our_tones(unit, odd))
    silent = our_tones(unit, [(k, 3110, 0) for k in settings]) if unit.plays else []
    print("volts in, then volts out and harmonics 2 to 5 in dB below that; behind it all from the 6th to 20 kHz")
    rows = iter(zip(jobs, theirs, alike, ours or theirs))
    wrong = []
    for name in a.settings:
        for hz in tones:
            print(f"{name}, {hz} Hz")
            for _ in volts:
                (_, _, v), one, same, mine = next(rows)
                print(f"  ngspice {as_row(v, one)}")
                if not ours: continue
                if abs(mine[0][0]) < 1e-12: sys.exit("ours is silent")
                tone, harmonic, turned = apart(mine[0], same)
                off += [tone, harmonic]
                wrong += [f"{name}, {hz} Hz, {v:g} V: {x}" for x in turned]
                print(f"  ours    {as_row(v, mine[0])}   {tone:.2f} dB off, its harmonics {harmonic:.1f}" + "".join(f"; {x}" for x in turned))
        if ours:
            print(f"{name}: the loudest thing that is no harmonic, in dB below the tone (what folds back at the circuit's own {unit.rate:g} samples a second)")
            for hz in (3110, 5002): print(f"  {hz} Hz: " + ", ".join(f"{v:g} V {db(y / abs(tone[0])):.0f}" for v, (tone, _, y) in zip(volts, folds)))
    if ours:
        for name, (_, hz, y) in zip(a.settings, silent):
            if y > 1e-3 * min(abs(m[0][0]) for m in ours): wrong.append(f"{name}: ours hums by itself, {y:.2g} V at {hz:.0f} Hz with nothing going in")
        print(f"ours is at most {max(off[::2]):.2f} dB off in the tone and {max(off[1::2]):.1f} in a harmonic louder than -60 dB, against ngspice{' with the models that ours has' if unit.alike else ''}")
        for x in wrong: print(f"BEWARE: {x}")
    if alike is not theirs: print(f"what the drawing's models have besides ({', '.join(unit.alike)}) changes a harmonic by at most {max(apart(p, q)[1] for p, q in zip(theirs, alike)):.1f} dB")
    return a.within is None or (not wrong and all(x <= a.within for x in off))

# ---- fit

def fit(a):
    """Moves parts of the drawing until its curves go through measured points."""
    unit = unit_of(a.unit)
    def curves(words):
        out = []
        for word in words:
            setting, _, file = word.partition("=") if word.count("=") == 1 else word.rpartition("=")
            if not file: sys.exit(f"{word}: SETTING=FILE")
            out.append((setting, knobs_of(unit, setting), measured(file)))
        return out
    to, held = curves(a.curves), curves(a.hold or [])
    if {w.rpartition("=")[2] for w in a.curves} & {w.rpartition("=")[2] for w in a.hold or []}: sys.exit("what is held back can't be fitted to as well")
    free = {}
    for word in a.free:
        try: name, low, high = (word.partition("=")[0], *map(float, word.partition("=")[2].split(":")))
        except ValueError: sys.exit(f"{word}: a part that may move is --free name=low:high")
        if not 0 < low < high: sys.exit(f"{word}: from a low to a higher number, both above nothing")
        free[name] = low, high
    for name in free:
        if name not in inspect.signature(unit.net).parameters: sys.exit(f"net() has no {name}: it has {', '.join(inspect.signature(unit.net).parameters)}")
        if any(np.ndim(k.get(name, 0)) for _, k, _ in to): sys.exit(f"{name} is a list, which can't be fitted")
    names, (low, high) = list(free), np.log(np.array(list(free.values()))).T
    def misses(x, of):
        moved, out = dict(zip(names, map(float, np.exp(x)))), []
        for _, knobs, (f, level, relative) in of:
            hz, y = drawing_curve(unit.net(**(knobs | moved)), unit.output(knobs | moved), 60)
            miss = np.interp(np.log(f), np.log(hz), db(np.abs(y))) - level
            out.append(miss - miss.mean() if relative else miss)
        return np.concatenate(out)
    points = sum(len(c[2][0]) for c in to)
    if points <= len(names): sys.exit(f"{points} points can't settle {len(names)} parts")
    rms = lambda x, of: float(np.sqrt(np.mean(misses(x, of) ** 2)))
    dice = np.random.default_rng(a.seed)
    starts = (np.stack([dice.permutation(a.starts) for _ in names], 1) + .5) / a.starts * (high - low) + low
    def one(x):
        s = least_squares(misses, x, bounds=(low, high), args=(to,), diff_step=3e-3, x_scale=np.maximum(high - low, 1e-9), max_nfev=40)
        return rms(s.x, to), s.x
    found = sorted(spice.together(one, [(x,) for x in starts]), key=lambda x: x[0])
    best, x = found[0]
    print(f"fitted to {points} points of {', '.join(c[0] for c in to)}; from {len(found)} starts, best first:")
    for miss, y in found: print(f"  {miss:6.2f} dB rms off: " + ", ".join(f"{n} {spice.short(v)}" for n, v in zip(names, np.exp(y))))
    settled = best <= a.within
    if not settled: print(f"that is more than {a.within:g} dB: with these parts free the drawing doesn't make these points, so the values below mean little")
    # how far each may go, the others following it, before the fit is a tenth of a dB worse
    def reach(i, side):
        now, good = x, 0
        def worse(step):
            nonlocal now
            put = lambda y: np.insert(y, i, x[i] + side * step)
            rest = np.delete(now, i)
            if len(rest): rest = least_squares(lambda y: misses(put(y), to), np.clip(rest, np.delete(low, i) + 1e-9, np.delete(high, i) - 1e-9), bounds=(np.delete(low, i), np.delete(high, i)), diff_step=3e-3, max_nfev=15).x
            if rms(put(rest), to) > best + .1: return True
            now = put(rest)
            return False
        end = high[i] - x[i] if side > 0 else x[i] - low[i]
        for step in [*(s for s in np.log([1.01, 1.03, 1.1, 1.25, 1.5, 2, 3, 5]) if s < end), end]:
            if worse(step): break
            good = step
        else: return x[i] + side * end
        for _ in range(3):
            middle = (good + step) / 2
            if worse(middle): step = middle
            else: good = middle
        return x[i] + side * good
    ends = iter(spice.together(reach, [(i, side) for i in range(len(names)) for side in (-1, 1)]))
    for i, n in enumerate(names):
        span = [next(ends), next(ends)] + [y[i] for miss, y in found if miss < best + .1]
        a0, a1 = np.exp(min(span)), np.exp(max(span))
        said = f"anything from {spice.short(a0)} to {spice.short(a1)} does as well, to a tenth of a dB"
        if a1 / a0 > 1.35 or min(span) < low[i] + 1e-6 or max(span) > high[i] - 1e-6: said = "NOT SETTLED by these points: " + said; settled = False
        if not low[i] + .01 < x[i] < high[i] - .01: said += "; it is at the end of where it may go"; settled = False
        print(f"{n} {spice.short(np.exp(x[i]))}: {said}")
    if sum(miss < best + .1 for miss, _ in found) < 2: settled = False; print("only one start got there: try more, with --starts")
    if held:
        out = rms(x, held)
        fair = out <= max(a.within, best + .3)
        print(f"held back, {', '.join(c[0] for c in held)}: {out:.2f} dB rms off" + ("" if fair else ", so the fit doesn't hold where it wasn't fitted"))
        settled &= fair
    else: print("nothing was held back (--hold), so this shows only that the circuit can be bent to these points")
    return bool(settled)

# ---- the command line

def main(words=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--fresh", action="store_true", help="calculate again what ngspice has calculated before (SPICE_FRESH=1 does the same for every script)")
    of = p.add_subparsers(dest="command", required=True)
    def command(name, do, about):
        c = of.add_parser(name, help=about, description=about)
        c.set_defaults(do=do)
        return c
    within = dict(type=float, metavar="DB", help="end with 1 if anything is further off than this")
    def wiring(a):
        unit_of(a.unit)
        module = importlib.import_module(f"{a.unit}_circuit")
        if not hasattr(module, "wiring"): sys.exit(f"scripts/{a.unit}_circuit.py has no wiring()")
        module.wiring()
        return True
    c = command("wiring", wiring, "has the solver's circuit the drawing's parts? It lists what differs, for you to judge")
    c.add_argument("unit")
    c = command("sheet", fxmatch_sheet.sheet, "a scan cut into pictures that can be read, with an index of where each is; or one place of it, larger")
    c.add_argument("file", help="a PDF or a picture"); c.add_argument("--out", required=True, metavar="FOLDER", help="outside every Git checkout")
    c.add_argument("--page", type=int, default=1); c.add_argument("--turn", type=int, choices=(0, 90, 180, 270), default=0, help="degrees clockwise")
    c.add_argument("--at", type=float, nargs=4, metavar=("LEFT", "TOP", "RIGHT", "BOTTOM"), help="one place, in thousandths of the sheet")
    c.add_argument("--zoom", type=float, help="instead of what makes its letters 18 pixels tall"); c.add_argument("--wide", type=int, default=fxmatch_sheet.WIDE, help="pixels at most, either way (1400)")
    c = command("readings", fxmatch_readings.readings, "two readings of one drawing, typed by two people, part by part: values, connections, polarity, what one left out")
    c.add_argument("one", help="a netlist, or a folder of them, with the drawing's part numbers"); c.add_argument("other")
    c = command("curve", curve, "gain against frequency for small sounds: ngspice, ours, and a measurement")
    c.add_argument("unit"); c.add_argument("settings", nargs="+")
    c.add_argument("--measured", metavar="FILE", help="points of hertz and dB read off a paper")
    c.add_argument("--within", **within)
    c = command("drive", drive, "harmonics of tones, from soft to loud, in ngspice and ours, and what folds back in ours")
    c.add_argument("unit"); c.add_argument("settings", nargs="+")
    c.add_argument("--hz", type=int, nargs="+", default=[110, 1000])
    c.add_argument("--volts", type=float, nargs="+", help="instead of the UNIT's")
    c.add_argument("--within", **within)
    c = command("fit", fit, "values for parts that no drawing gives, from measured curves; ends with 1 if they don't settle them")
    c.add_argument("unit"); c.add_argument("curves", nargs="+", metavar="SETTING=FILE")
    c.add_argument("--free", nargs="+", required=True, metavar="NAME=LOW:HIGH", help="what of `net` may move, and how far")
    c.add_argument("--hold", nargs="+", metavar="SETTING=FILE", help="curves that aren't fitted, to check with")
    c.add_argument("--within", type=float, metavar="DB", default=.5, help="rms that a fit may be off (0.5)")
    c.add_argument("--starts", type=int, default=6); c.add_argument("--seed", type=int, default=0)
    c = command("pair", sound.pair, "a recording of a real unit against the dry sound that went in, and against ours")
    c.add_argument("dry"); c.add_argument("wet"); c.add_argument("ours", nargs="?", help="a file; or --unit")
    c.add_argument("--unit", help="play the dry sound through this one of ours"); c.add_argument("--setting")
    c.add_argument("--late", type=int, metavar="SAMPLES", help="how far the real one is behind the dry sound, if you know it")
    c.add_argument("--channel", type=int, help="of a stereo file: 1 is left")
    c.add_argument("--volts", type=float, nargs="+", help="how loud the dry sound's highest peak may have been at the jack (0.03 0.1 0.3 1); the nearest counts")
    c.add_argument("--levels-kept", action="store_true", help="the files are as loud as they came, so say how loud the unit is")
    c.add_argument("--within", **within)
    c = command("movement", sound.move, "what moves by itself: speed, one turn of it, and whether ours moves alike")
    c.add_argument("real"); c.add_argument("ours", nargs="?")
    c.add_argument("--dry", help="the sound that went in, to take its own movement out")
    c.add_argument("--channel", type=int, help="of a stereo file: 1 is left")
    c.add_argument("--start", type=float, default=0); c.add_argument("--seconds", type=float)
    c = command("hit", fxmatch_hit.hit, "strokes of a drum or single notes, ours against recordings of a real one: attack, pitch, how each octave dies away, and how much strokes differ")
    c.add_argument("--real", nargs="+", required=True, metavar="FILE", help="three or more strokes at the same settings: a file each, or FILE@FROM-TO in seconds")
    c.add_argument("--ours", nargs="+", required=True, metavar="FILE", help="as many of ours")
    c.add_argument("--real-every", type=float, metavar="SECONDS", help="each real file holds strokes so far apart"); c.add_argument("--ours-every", type=float, metavar="SECONDS")
    c.add_argument("--channel", type=int, help="of a stereo file: 1 is left")
    c.add_argument("--levels-kept", action="store_true", help="the files are as loud as they came, so compare how loud the strokes are")
    c = command("fetch", sound.fetch, f"notes of EGFxSet, dry and through an effect: {', '.join(sound.EFFECTS)}")
    c.add_argument("effect"); c.add_argument("notes", nargs="+", metavar="NOTE", help="Bridge/6-3: pickup, string, fret"); c.add_argument("--folder", default="reference/egfxset")
    a = p.parse_args(words)
    if a.fresh: spice.MEMORY = None
    return a.do(a)

if __name__ == "__main__": sys.exit(0 if main() else 1)
