#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""Holds an effect against its circuit and against the real one.

  scripts/fxmatch.py curve UNIT SETTING... [--measured FILE] [--within DB]

UNIT is a circuit script's name without `_circuit.py`: `vibe` is scripts/vibe_circuit.py, and its `UNIT` says what there is. A SETTING is one of the names there, with knobs changed after commas:
`bright` or `bright,vibrato=1`. notes/fxmatch.md says which command answers what, and what each can't tell. Needs ngspice (brew install ngspice).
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
    return unit.settings[name] | {k: float(v) for k, v in (c.split("=") for c in changes)}

# ---- curve

def measured(file):
    """Points read off a paper: lines of hertz and dB. `# level: relative` says that their 0 dB isn't volts out over volts in."""
    text = pathlib.Path(file).read_text()
    if "source:" not in text: sys.exit(f"{file} doesn't say where it is from: a line `# source: ...`")
    hz, level = np.loadtxt(file, ndmin=2).T
    order = np.argsort(hz)
    return hz[order], level[order], "level: relative" in text

def drawing_curve(net, out, hz=(10, 20_000), a_decade=200):
    """Hertz and dB of a small sound through a netlist."""
    d = spice.run(net, f"ac dec {a_decade} {hz[0]} {hz[1]}", f"vm({out[2:-1]})")
    return d[:, 0], db(d[:, 1])

CLICK, LISTEN = 1e-3, 1.0
def our_curves(unit, settings, hz):
    """dB at these hertz, from what comes after a small click. One up and one down: half of the difference leaves out the rest, and what is even."""
    x = np.zeros(int(LISTEN * unit.rate)); x[0] = CLICK
    y = spice.played(unit, [(k, s * x) for k in settings for s in (1, -1)])
    size = 1 << int(np.ceil(np.log2(16 * len(x))))
    grid = np.fft.rfftfreq(size, 1 / unit.rate)
    return [db(np.abs(np.interp(hz, grid, np.fft.rfft((up - down) / 2 / CLICK, size)))) for up, down in zip(y[::2], y[1::2])]

def turning(hz, level, least=1.0):
    """Peaks and dips that stand out by at least so many dB: (peak or dip, hertz, dB, width). The width is the hertz over what lies within 3 dB, None if one side doesn't get that far."""
    f, found = np.log(hz), []
    for kind, y in (("peak", level), ("dip", -level)):
        for i in find_peaks(y, prominence=least)[0]:
            # the top of a parabola through three points
            a, b, c = y[i - 1:i + 2]
            off = (a - c) / (2 * (a - 2 * b + c)) if a - 2 * b + c else 0
            top = b - (a - c) * off / 4
            ends = []
            for side in (-1, 1):
                k = i
                while 0 <= k < len(y) and y[k] > top - 3: k += side
                if not 0 <= k < len(y): break
                ends.append(np.interp(top - 3, [y[k], y[k - side]], [f[k], f[k - side]]))
            at = np.exp(f[i] + off * (f[i + 1] - f[i]))
            found.append((kind, float(at), float(top if kind == "peak" else -top), float(at / (np.exp(ends[1]) - np.exp(ends[0]))) if len(ends) == 2 else None))
    return sorted(found, key=lambda x: x[1])
def in_words(found):
    return "; ".join(f"{kind} {hz:.4g} Hz {level:.1f} dB" + (f" Q {q:.2f}" if q else "") for kind, hz, level, q in found) or "no peak or dip of 1 dB"

def against(hz, one, other):
    """The greatest difference, and where."""
    i = np.argmax(np.abs(one - other))
    return abs(one[i] - other[i]), hz[i]

def curve(a):
    unit, off = unit_of(a.unit), []
    settings = [knobs_of(unit, s) for s in a.settings]
    if a.measured and len(settings) > 1: sys.exit("one setting at a time against a measurement")
    drawn = spice.together(lambda k: drawing_curve(unit.net(**k), unit.output(k)), [(k,) for k in settings])
    hz = drawn[0][0]
    ours = our_curves(unit, settings, hz) if unit.plays else [None] * len(settings)
    for name, (_, theirs), mine in zip(a.settings, drawn, ours):
        rows = {"ngspice": theirs} | ({"ours": mine} if mine is not None else {})
        print(f"{name}, dB")
        if a.measured:
            f, level, relative = measured(a.measured)
            keep = (f >= hz[0]) & (f <= hz[-1]); f, level = f[keep], level[keep]
            for who, y in rows.items():
                there = np.interp(np.log(f), np.log(hz), y)
                shift = np.mean(there - level) if relative else 0
                far, at = against(f, there, level + shift)
                off.append(far)
                print(f"  {who} against {len(f)} measured points: at most {far:.1f} dB off, at {at:.0f} Hz; rms {np.sqrt(np.mean((there - level - shift) ** 2)):.1f}" + (f"; its 0 dB taken as {shift:+.1f}, so how loud it is isn't checked" if relative else ""))
            if len(f) > 4: print(f"  measured: {in_words(turning(f, level))}")
        for who, y in rows.items(): print(f"  {who + ':':9} {in_words(turning(hz, y))}")
        at = [30, 60, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]
        print("  " + f"{'Hz':9}" + "".join(f"{x:8}" for x in at))
        for who, y in rows.items(): print("  " + f"{who:9}" + "".join(f"{x:8.2f}" for x in np.interp(np.log(at), np.log(hz), y)))
        if mine is not None:
            far, at = against(hz, theirs, mine)
            off.append(far)
            print(f"  ours is at most {far:.2f} dB from ngspice, at {at:.0f} Hz")
    return a.within is None or max(off, default=0) <= a.within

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
