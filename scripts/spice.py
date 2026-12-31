"""What the circuit scripts share: ngspice, what to read off its waves, and whether two netlists are the same circuit. Import it; notes/building-an-effect.md says
how it is used. Needs `ngspice` on the path (brew install ngspice).

A netlist is a string without a control part. `ours` gets the one that the solver plays from a test, and `compare` puts it beside the one that was typed from the drawing.
"""
import collections, math, os, pathlib, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent
# more at a time would take the Mac from whoever works on it
AT_ONCE = 6

def run(net, control, columns):
    """The columns that `wrdata` gives for `columns` after these commands, time or frequency first."""
    with tempfile.TemporaryDirectory() as d:
        d = pathlib.Path(d)
        (d / "a.cir").write_text(f"{net}\n.control\nset wr_singlescale\n{control}\nwrdata out.data {columns}\nquit\n.endc\n.end\n")
        done = subprocess.run(["ngspice", "-b", "a.cir"], cwd=d, capture_output=True, text=True)
        try: return np.loadtxt(d / "out.data", ndmin=2)
        except (OSError, ValueError): sys.exit(done.stdout[-3000:] + done.stderr[-2000:])

def together(do, jobs):
    """`do` for each of the jobs, which are lists of arguments: some at a time, and the answers in order."""
    with ThreadPoolExecutor(AT_ONCE) as pool: return list(pool.map(lambda j: do(*j), jobs))

def part(y, hz, rate):
    """Volts of the sine of `hz` in `y`, which should hold whole turns of it."""
    return 2 * abs(np.mean(y * np.exp(-2j * np.pi * hz * np.arange(len(y)) / rate)))

def db(x): return 20 * np.log10(np.maximum(x, 1e-12))

def ours(package, test, where="--lib"):
    """The netlist that a Rust test hands over with `synth_dsp::bench::hand_over`, as the source is now."""
    with tempfile.TemporaryDirectory() as d:
        file = pathlib.Path(d) / "ours.cir"
        done = subprocess.run(["cargo", "test", "-q", "--release", "-p", package, where, "--", "--exact", test], cwd=ROOT, env=os.environ | {"NETLIST": str(file)}, capture_output=True, text=True)
        if not file.exists(): sys.exit(f"no netlist from {package} {test}\n{done.stdout[-1500:]}{done.stderr[-1500:]}")
        return file.read_text()

UNITS = {"t": 1e12, "g": 1e9, "meg": 1e6, "k": 1e3, "m": 1e-3, "u": 1e-6, "n": 1e-9, "p": 1e-12, "f": 1e-15}
def number(x):
    found = re.match(r"([-+]?[\d.]+(?:e[-+]?\d+)?)(meg|[tgkmunpf])?", x.lower())
    if not found: raise ValueError(f"no number: {x}")
    return float(found[1]) * UNITS.get(found[2], 1)
def short(x):
    """Four digits, so that 1/(1/4700) is 4.7k."""
    for unit, size in (("M", 1e6), ("k", 1e3), ("", 1), ("m", 1e-3), ("u", 1e-6), ("n", 1e-9), ("p", 1e-12)):
        if abs(x) >= 0.9999 * size: return f"{x / size:.4g}{unit}"
    return f"{x:.4g}"

def places(net):
    """What is soldered to each node: the resistors, capacitors and coils by their values, and the pins of diodes and transistors."""
    lines = [l.strip().lower() for l in net.splitlines()]
    kinds = {w[1]: w[2].split("(")[0] for w in (l.split() for l in lines if l.startswith(".model"))}
    at, held = collections.defaultdict(collections.Counter), {"0": "ground"}
    for line in lines:
        w = line.split()
        if not w: continue
        pins = []
        # an open switch is no part
        if w[0][0] in "rcl" and not (w[0][0] == "r" and number(w[3]) > 1e10): pins = [(n, f"{w[0][0].upper()} {short(number(w[3]))}") for n in w[1:3]]
        elif w[0][0] == "v" and w[2] == "0":
            level = next((x for x in w[3:] if re.match(r"[-+]?[\d.]", x)), "0") if "sin(" not in line else "0"
            held[w[1]] = "the sound" if re.search(r"\bac\b|sin\(", line) and not number(level) else f"{number(level):g} V"
        elif w[0][0] == "q": pins = [(n, f"{kinds.get(w[4], w[4])} {pin}") for n, pin in zip(w[1:4], ("collector", "base", "emitter"))]
        elif w[0][0] == "d" and "_" not in w[0]: pins = list(zip(w[1:3], ("anode", "cathode")))
        elif w[0] == "*part" and w[1] == "diode": pins = list(zip(w[2:4], ("anode", "cathode")))
        elif w[0] == "*part": pins = [(n, f"{w[1]} {pin}") for n, pin in zip(w[2:5], ("collector", "base", "emitter"))]
        for node, what in pins: at[node][what] += 1
    return at, held

def differences(theirs, mine):
    """The places that only one of two netlists has, in words. Nodes may have any names. What it can't tell: two parts of the same value that changed places
    so that every node still has the same, and what isn't a resistor, capacitor, coil, diode or bipolar transistor."""
    (a, held_a), (b, held_b) = places(theirs), places(mine)
    say = lambda parts: ", ".join(f"{n} x {x}" if n > 1 else x for x, n in sorted(parts.items()))
    found = []
    free = [collections.Counter(frozenset(parts.items()) for node, parts in at.items() if node not in held) for at, held in ((a, held_a), (b, held_b))]
    left = [list((free[i] - free[1 - i]).elements()) for i in (0, 1)]
    # a place that differs by a part or two goes with the one that is most like it
    while left[0] or left[1]:
        pairs = [(sum(((collections.Counter(dict(x)) - collections.Counter(dict(y))) + (collections.Counter(dict(y)) - collections.Counter(dict(x)))).values()), i, k)
                 for i, x in enumerate(left[0]) for k, y in enumerate(left[1])]
        if not pairs:
            found += [f"only in {who}: a node with {say(dict(x))}" for who, xs in zip(("the drawing", "ours"), left) for x in xs]
            break
        _, i, k = min(pairs)
        x, y = collections.Counter(dict(left[0].pop(i))), collections.Counter(dict(left[1].pop(k)))
        found.append(f"a node has {say(x)}" + "".join(f"; only {who}: {say(d)}" for who, d in (("the drawing", x - y), ("ours", y - x)) if d))
    for name in sorted(set(held_a.values()) | set(held_b.values())):
        x, y = (sum((at[n] for n, h in held.items() if h == name), collections.Counter()) for at, held in ((a, held_a), (b, held_b)))
        found += [f"at {name}: only {who}: {say(d)}" for who, d in (("the drawing", x - y), ("ours", y - x)) if d]
    return found

def compare(theirs, mine, out=None, hertz=(30, 100, 300, 1000, 3000, 8000), least=-100):
    """Prints how two netlists differ: in what is soldered where, and, with `out`, in what comes out of them, both in ngspice. `out`: the output in either, as
    (`v(o)`, `v(n3)`). Gives the greatest difference in dB, of what is louder than `least` dB."""
    found = differences(theirs, mine)
    print("\n".join(["the parts differ:"] + [f"  {x}" for x in found]) if found else "the same parts at the same places")
    if not out: return None
    gains = together(lambda net, v, hz: db(run(net, f"ac lin 1 {hz} {hz}", f"vm({v[2:-1]})")[0][1]), [(n, v, hz) for n, v in zip((theirs, mine), out) for hz in hertz])
    a, b = np.array(gains[:len(hertz)]), np.array(gains[len(hertz):])
    rest = [run(net, "op", v)[0][-1] for net, v in zip((theirs, mine), out)]
    worst = np.abs(a - b)[a > least].max(initial=0)
    print(f"at rest {rest[0]:.4f} V in the drawing, {rest[1]:.4f} in ours\nHz      drawing  ours, dB")
    for hz, x, y in zip(hertz, a, b): print(f"{hz:<7} {x:7.2f}  {y:7.2f}")
    print(f"at most {worst:.2f} dB apart")
    return worst

def outputs(net):
    """What a netlist from `Circuit::netlist` says its outputs are."""
    return [l.split(maxsplit=1)[1].replace(",0)", ")") for l in net.splitlines() if l.startswith("*out ")]
