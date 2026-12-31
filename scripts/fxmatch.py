#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""Holds an effect against its circuit and against the real one.

  scripts/fxmatch.py curve UNIT SETTING... [--measured FILE] [--within DB]

UNIT is a circuit script's name without `_circuit.py`: `vibe` is scripts/vibe_circuit.py, and its `UNIT` says what there is. A SETTING is one of the names there, with knobs changed after commas:
`bright` or `bright,vibrato=1`. notes/building-an-effect.md says when to use it, and what it can't tell. Needs ngspice (brew install ngspice).
"""
import argparse, importlib, pathlib, sys
import numpy as np
from scipy.signal import find_peaks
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
        at = [30, 60, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]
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

def main(words=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    of = p.add_subparsers(dest="command", required=True)
    c = of.add_parser("curve", help="gain against frequency: ngspice, ours, and a measurement")
    c.add_argument("unit"); c.add_argument("settings", nargs="+")
    c.add_argument("--measured", help="points of hertz and dB read off a paper")
    c.add_argument("--within", type=float, help="end with 1 if anything is further off than so many dB")
    c.set_defaults(do=curve)
    a = p.parse_args(words)
    return a.do(a)

if __name__ == "__main__": sys.exit(0 if main() else 1)
