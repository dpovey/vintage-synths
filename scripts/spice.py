"""What the circuit scripts share: ngspice, what to read off its waves, and whether two netlists are the same circuit. Import it; notes/building-an-effect.md says
how it is used. Needs `ngspice` on the path (brew install ngspice).

A netlist is a string without a control part. `ours` gets the one that the solver plays from a test, and `compare` puts it beside the one that was typed from the drawing.
"""
import collections, dataclasses, functools, hashlib, os, pathlib, re, shutil, signal, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
import numpy as np
from cores import AT_ONCE   # for those who import this

ROOT = pathlib.Path(__file__).resolve().parent.parent
# a run that hangs ends itself after so many seconds of processor time, also when nobody is left to end it
SECONDS = 1200

# where results of ngspice are kept, so that nothing is calculated twice. SPICE_FRESH=1 in the environment, or None here, goes without
MEMORY = None if os.environ.get("SPICE_FRESH") else ROOT / "target" / "ngspice"
MOST = 2 << 30   # bytes kept; what was used longest ago goes first

def OWN(): return [pathlib.Path.home() / name for name in (".spiceinit", "spice.rc")]   # a person's own start-up files
def program():
    """What tells one ngspice from another: its version, its file, and what it reads by itself when it starts."""
    file = shutil.which("ngspice")
    if not file: sys.exit("no ngspice: brew install ngspice")
    file = pathlib.Path(file).resolve()
    at = file.stat()
    starts = [*OWN(), file.parent.parent / "share/ngspice/scripts/spinit"]
    return "\n".join([version(file, at.st_mtime_ns, at.st_size), str(file), str(at.st_mtime_ns), str(at.st_size), *(f.read_text(errors="replace") if f.is_file() else "none" for f in starts),
                      *(f"{k}={v}" for k, v in sorted(os.environ.items()) if "SPICE" in k.upper() and k != "SPICE_FRESH")])
@functools.lru_cache
def version(file, *changed): return subprocess.run([file, "--version"], capture_output=True, text=True).stdout

# what gives other numbers each time, and what reads or does something that the netlist doesn't show
UNSURE = re.compile(r"rnd|random|gauss|unif|poisson|exponential|trnoise|setseed|file\s*=|filesource|d_source|d_state|codemodel|osdi|table[23]d|fopen|fread|limit\s*\(|"
                    r"(?:^|;)\s*(source|load|shell|cd|input|use|date|write|wrdata|snload|snsave|python|[a-z]*verilog[a-z]*)\b|[`$]\w*(date|time|pid|process)", re.M | re.I)
def included(text, folder=None):
    """What a netlist's .include and .lib lines bring in, theirs too, or None if a file can't be found the way ngspice would for sure."""
    found = []
    for l in re.sub(r"\n\s*\+", " ", text).splitlines():
        words = l.split(None, 1)
        if not words or not re.fullmatch(r"\.(inc\w*|lib)", words[0], re.I): continue
        name = re.match(r"\s*(?:\"([^\"]*)\"|'([^']*)'|(\S+))\s*(\S*)", words[1] if len(words) > 1 else "")
        if not name: return None
        # in a library `.lib NAME` begins a section
        if words[0].lower() == ".lib" and not name[4]:
            if folder: continue
            return None
        file = pathlib.Path(name[1] or name[2] or name[3]).expanduser()
        if not file.is_absolute():
            if not folder: return None
            file = folder / file
        if len(found) > 200: return None   # one that brings in itself
        try: inner = file.read_text(errors="surrogateescape")
        except OSError: return None
        deeper = None if UNSURE.search(inner) else included(inner, file.parent)
        if deeper is None: return None
        found += [str(file), inner, *deeper]
    return found
def key_of(net, control, columns):
    """The name under which a result is kept: all that it depends on. None if that can't be told, and then it is calculated each time."""
    if any(UNSURE.search(x) for x in (net, control, columns, *(f.read_text(errors="replace") for f in OWN() if f.is_file()))): return None
    try: more = included(net + "\n" + control)
    except RecursionError: return None
    if more is None: return None
    # with their lengths, so that no two sets of texts run together to the same
    return hashlib.sha256("".join(f"{len(x)}:{x}" for x in ("1", program(), net, control, columns, *more)).encode(errors="surrogateescape")).hexdigest()

swept = False
def keep(key, data):
    """For the next time. A folder that can't be written is no fault."""
    global swept
    part = None
    try:
        MEMORY.mkdir(parents=True, exist_ok=True)
        if not swept:
            swept, size = True, 0
            for used, bytes_, f in sorted(((x := f.stat()).st_mtime, x.st_size, f) for f in MEMORY.iterdir())[::-1]:
                size += bytes_
                if size > MOST: f.unlink(missing_ok=True)
        with tempfile.NamedTemporaryFile(dir=MEMORY, suffix=".part", delete=False) as f: part = pathlib.Path(f.name); np.save(f, data)
        os.replace(f.name, MEMORY / f"{key}.npy")   # whole or not at all, whoever else writes it
    except OSError:
        # a full disk: half a file helps nobody
        if part: part.unlink(missing_ok=True)
def kept(key):
    file = MEMORY / f"{key}.npy"
    try: data = np.load(file); os.utime(file); return data
    except (OSError, ValueError, EOFError): return None

# ngspice gives what it has so far and calls that a success
GAVE_UP = re.compile(r"^.*(?:timestep too small|simulation\(s\) aborted).*$", re.M | re.I)
def cut_short(said, last=None, end=None, room=0.):
    """Why a wave isn't whole, in words, or nothing: by what ngspice said, and by its last time, where `end` was asked for and it may stop `room` before that."""
    if found := GAVE_UP.search(said): return found[0].strip()
    if end is not None and not last >= end * (1 - 1e-6) - room: return f"its last time is {last:.6g} s of {end:.6g}"
    return ""
def asked(net, control):
    """The times at which the wave that `wrdata` writes may end, None if that can't be told from the commands, and how much sooner its last point may be. Empty where no wave was asked for."""
    lines = [l.strip() for l in re.sub(r"\n\s*\+", " ", control).lower().replace(";", "\n").splitlines()]
    trans = [l.split()[1:] for l in lines if re.match(r"tran\s", l)]
    if any(re.match(r"run\b", l) for l in lines): trans += [l.split()[1:] for l in re.sub(r"\n\s*\+", " ", net).lower().splitlines() if re.match(r"\s*\.tran\s", l)]
    if not trans: return [], 0.
    # another analysis after it, or a wave that is no longer one of time
    if any(re.match(r"(ac|dc|op|noise|fft|spec|psd|setscale|sens|tf|pz)\b", l) for l in lines): return None, 0.
    try: times = [[number(x) for x in t[:2]] for t in (trans if any(l.startswith("setplot") for l in lines) else trans[-1:])]
    except ValueError: return None, 0.
    if any(len(t) < 2 for t in times): return None, 0.
    return [t[1] for t in times], 1.5 * max(t[0] for t in times) if any(l.startswith("linearize") for l in lines) else 0.

def run(net, control, columns):
    """The columns that `wrdata` gives for `columns` after these commands, time or frequency first. The same question is answered from MEMORY the second time."""
    key = key_of(net, control, columns) if MEMORY else None
    if key and (data := kept(key)) is not None: return data
    title = next((l.strip() for l in net.splitlines() if l.strip()), "an empty netlist")
    ends, room = asked(net, control)
    # a wave of time by its time, and another by the first thing that is asked for
    words = columns.split(); n = next((n for n in range(1, len(words) + 1) if (x := " ".join(words[:n])).count("(") == x.count(")")), 0)
    count = "time" if ends else "" if words[0].lower() == "all" else " ".join(words[:n])
    with tempfile.TemporaryDirectory() as d:
        d = pathlib.Path(d)
        # how many rows there are it says where no full disk can cut it short
        (d / "a.cir").write_text(f"{net}\n.control\nset wr_singlescale\n{control}\nwrdata out.data {columns}\n{f'print length({count})' if count else ''}\nquit\n.endc\n.end\n")
        done = subprocess.run(["sh", "-c", f"ulimit -t {SECONDS}; exec ngspice -b a.cir"], cwd=d, stdin=subprocess.DEVNULL, capture_output=True, text=True)
        # which signal stops it depends on the system
        if done.returncode in (-signal.SIGXCPU, -signal.SIGKILL): sys.exit(f"{title}\nngspice was stopped by signal {-done.returncode}: its limit is {SECONDS} s of processor time (spice.SECONDS)\n{control}\n{net[:200]}")
        said = done.stdout + done.stderr
        try: text = (d / "out.data").read_text(); data = np.loadtxt(text.splitlines(), ndmin=2) if text.endswith("\n") else None
        except OSError: text, data = "", np.empty((0, 0))
        except ValueError: data = None
        if not text: sys.exit(f"{title}\n{done.stdout[-3000:]}{done.stderr[-2000:]}")
    rows = re.findall(r"^length\(.*\) = (\S+)\s*$", said, re.M)
    if data is None or count and rows and float(rows[-1]) * (1 - 1e-6) > len(data): sys.exit(f"{title}\nthe file of its wave was cut short, as by a full disk, after {len(text)} bytes\n{control}")
    # some cut a wave on purpose
    meant = re.search(r"(?:^|;)\s*(stop|step)\b", control, re.M | re.I)
    last = data[-1, 0]
    why = cut_short(said, last, min(ends, key=lambda e: abs(e - last)) if ends and not meant else None, room)
    if why: print(f"BEWARE: ngspice gave up part of the way, and this is only what it had by then: {title}: {why}", file=sys.stderr)
    # nor is kept what may have been cut, what it complained of, or what was changed while it ran
    elif key and ends is not None and not done.returncode and "error" not in said.lower() and (not ends or last >= max(ends) * (1 - 1e-6) - room) and key_of(net, control, columns) == key: keep(key, data)
    return data

def together(do, jobs):
    """`do` for each of the jobs, which are lists of arguments: some at a time, and the answers in order."""
    with ThreadPoolExecutor(AT_ONCE) as pool: return list(pool.map(lambda j: do(*j), jobs))

def part(y, hz, rate):
    """Volts of the sine of `hz` in `y`, which should hold whole turns of it."""
    return 2 * abs(np.mean(y * np.exp(-2j * np.pi * hz * np.arange(len(y)) / rate)))

def tones(y, rate, many):
    """The strongest tones of something that rings, at least a third of an octave apart: hertz, and the milliseconds in which each falls to a third, from 2 to 20 dB below its top."""
    from scipy.signal import butter, find_peaks, hilbert, sosfiltfilt
    n = 1 << 19; f = np.fft.rfftfreq(n, 1 / rate); p = np.abs(np.fft.rfft(y * np.hanning(2 * len(y))[len(y):], n)); found = []
    # a tone stands out on both sides: the slope of a stronger one is none
    peaks = [k for k in find_peaks(20 * np.log10(p + 1e-30), prominence=1.5)[0] if f[k] >= 40]
    for _ in range(many):
        if not peaks: break
        hz = f[max(peaks, key=lambda k: p[k])]; peaks = [k for k in peaks if not hz / 1.26 < f[k] < hz * 1.26]
        e = 20 * np.log10(np.abs(hilbert(sosfiltfilt(butter(2, [hz * .75, min(hz * 1.25, .49 * rate)], "band", fs=rate, output="sos"), np.r_[y, np.zeros(2000)])))[:len(y)] + 1e-9)
        k = int(e.argmax()); t = np.arange(len(y)) / rate; end = k + np.argmax(np.r_[e[k:], -999] < e[k] - 20); used = np.arange(len(y)); used = (used > k + rate / hz) & (used < end) & (e < e[k] - 2)
        found.append((hz, -8686 / np.polyfit(t[used], e[used], 1)[0] if used.sum() > 20 else np.nan))
    return sorted(found)
def db(x): return 20 * np.log10(np.maximum(x, 1e-12))

def ours(package, test, where="--lib"):
    """The netlist that a Rust test hands over with `synth_dsp::bench::hand_over`, as the source is now."""
    with tempfile.TemporaryDirectory() as d:
        file = pathlib.Path(d) / "ours.cir"
        done = subprocess.run(["cargo", "test", "-q", "-p", package, where, "--", "--exact", test], cwd=ROOT, env=os.environ | {"NETLIST": str(file)}, capture_output=True, text=True)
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

def read(net):
    """A netlist's lines in small letters, without comments but for `*part`, those that go on joined, and its models: kind and parameters."""
    whole = re.sub(r"\n\s*\+", " ", net.lower())
    lines = [l.split(";")[0].strip() for l in whole.splitlines()]
    lines = [re.sub(r"\bgnd\b", "0", l) for l in lines if l and (l[0] != "*" or l.startswith("*part"))]
    models = {}
    for l in lines:
        if not l.startswith(".model"): continue
        _, name, kind, *rest = re.sub(r"[()]", " ", re.sub(r"\s*=\s*", "=", l)).split()
        models[name] = kind, dict(x.split("=", 1) for x in rest if "=" in x)
    return lines, models
def model(kind, given):
    """What a model says of how a part bends, with ngspice's defaults. A transistor's gain the wrong way round isn't in it, as ours lacks it in a follower."""
    get = lambda key, usual: short(number(given[key])) if key in given else short(usual)
    return f"{kind} with IS {number(given.get('is', '1e-14' if kind == 'diode' else '1e-16')):.3g}, " + (f"N {number(given.get('n', '1')):.3g}" if kind == "diode" else f"gain {get('bf', 100)}")

def places(net, inputs={}):
    """What is soldered to each node: the resistors, capacitors and coils by their values, and the pins of diodes and transistors. Then what holds which nodes:
    ground, a supply by its volts, or one of `inputs`, by name. And the diodes and transistors by their models."""
    lines, models = read(net)
    at, held, bent = collections.defaultdict(collections.Counter), {"0": "ground"}, collections.Counter()
    for line in lines:
        w, pins = line.split(), []
        if w[0][0] in "rcl":
            value = number(w[3])
            # an open switch is no part
            if not (w[0][0] == "r" and value > 1e10): pins = [(n, f"{w[0][0].upper()} {short(value)}") for n in w[1:3]]
        elif w[0][0] == "v" and "0" in w[1:3]:
            node, sign = (w[1], 1) if w[2] == "0" else (w[2], -1)
            level = re.match(r"\s*(?:dc\s*=?\s*)?([-+]?[\d.]\S*)", line.split(None, 3)[3]) if len(w) > 3 else None
            volts = sign * number(level[1]) if level else 0
            held[node] = f"{volts:g} V" if volts else "a source at 0 V"
        elif w[0][0] == "q":
            kind, given = models[w[4]]
            pins = [(n, f"{kind} {pin}") for n, pin in zip(w[1:4], ("collector", "base", "emitter"))]
            bent[model(kind, given)] += 1
        elif w[0][0] == "d" and not w[3].startswith("junction"):
            pins = list(zip(w[1:3], ("anode", "cathode")))
            bent[model("diode", models[w[3]][1])] += 1
        elif w[0] == "*part":
            names = ("anode", "cathode") if w[1] == "diode" else tuple(f"{w[1]} {pin}" for pin in ("collector", "base", "emitter"))
            pins = list(zip(w[2:], names))
            bent[model(w[1], dict(x.split("=") for x in w[2 + len(names):]))] += 1
        for node, what in pins: at[node][what] += 1
    held |= {node: f"the input {name}" for name, node in inputs.items()}
    return at, held, bent

def differences(theirs, mine, inputs=()):
    """The places that only one of two netlists has, in words, and the models. Nodes may have any names. `inputs`: the nodes of the drawing that are the first,
    second and further inputs of ours; without them, all sources at the same volts count as one place.

    What it can't tell: two parts of the same value, or two transistors, that changed places so that every node still has the same on it, as where two inputs lead to like parts; and what isn't a resistor,
    capacitor, coil, diode or bipolar transistor. `compare` with outputs finds some of that, but only for small sounds."""
    own = dict(re.findall(r"^[VI](\d+) (?:0 )?(n\d+)", mine, re.M))
    missing = [str(i) for i in range(len(inputs)) if str(i) not in own]
    if missing: raise ValueError(f"ours has no input {', '.join(missing)}")
    (a, held_a, bent_a), (b, held_b, bent_b) = places(theirs, {n: n.lower() for n in inputs}), places(mine, {n: own[str(i)] for i, n in enumerate(inputs)})
    say = lambda parts: ", ".join(f"{n} x {x}" if n > 1 else x for x, n in sorted(parts.items()))
    found = []
    free = [collections.Counter(frozenset(parts.items()) for node, parts in at.items() if node not in held) for at, held in ((a, held_a), (b, held_b))]
    left = [[collections.Counter(dict(x)) for x in (free[i] - free[1 - i]).elements()] for i in (0, 1)]
    # a place that differs by a part or two goes with the one that is most like it
    while left[0] and left[1]:
        _, i, k = min((((x - y) + (y - x)).total(), i, k) for i, x in enumerate(left[0]) for k, y in enumerate(left[1]))
        x, y = left[0].pop(i), left[1].pop(k)
        found.append(f"a node has {say(x)}" + "".join(f"; only {who}: {say(d)}" for who, d in (("the drawing", x - y), ("ours", y - x)) if d))
    found += [f"only in {who}: a node with {say(x)}" for who, xs in zip(("the drawing", "ours"), left) for x in xs]
    for name in sorted(set(held_a.values()) | set(held_b.values())):
        x, y = (sum((at[n] for n, h in held.items() if h == name), collections.Counter()) for at, held in ((a, held_a), (b, held_b)))
        found += [f"at {name}: only {who}: {say(d)}" for who, d in (("the drawing", x - y), ("ours", y - x)) if d]
    return found + [f"only {who}: {say(d)}" for who, d in (("the drawing", bent_a - bent_b), ("ours", bent_b - bent_a)) if d]

def compare(theirs, mine, out=None, inputs=(), hertz=(30, 100, 300, 1000, 3000, 8000), least=-100):
    """Prints how two netlists differ: in what is soldered where, by which models, and, with `out`, in how loud a small sound comes out of them, both in ngspice.
    `out`: the output in either, as (`v(o)`, `v(n3)`); `inputs`: see `differences`. Gives the greatest difference in dB, where either is louder than `least` dB."""
    found = differences(theirs, mine, inputs)
    print("\n".join(["the parts differ:"] + [f"  {x}" for x in found]) if found else "the same parts at the same places")
    if not out: return None
    gains = together(lambda net, v, hz: db(run(net, f"ac lin 1 {hz} {hz}", f"vm({v[2:-1]})")[0][1]), [(n, v, hz) for n, v in zip((theirs, mine), out) for hz in hertz])
    a, b = np.array(gains[:len(hertz)]), np.array(gains[len(hertz):])
    rest = [run(net, "op", v)[0][-1] for net, v in zip((theirs, mine), out)]
    worst = np.abs(a - b)[np.maximum(a, b) > least].max(initial=0)
    print(f"at rest {rest[0]:.4f} V in the drawing, {rest[1]:.4f} in ours\nHz      drawing  ours, dB")
    for hz, x, y in zip(hertz, a, b): print(f"{hz:<7} {x:7.2f}  {y:7.2f}")
    print(f"at most {worst:.2f} dB apart")
    return worst

def outputs(net):
    """What a netlist from `Circuit::netlist` says its outputs are."""
    return [l.split(maxsplit=1)[1].replace(",0)", ")") for l in net.splitlines() if l.startswith("*out ")]

@dataclasses.dataclass
class Unit:
    """What `scripts/fxmatch.py` has to know of a pedal or a studio unit. Its script ends with `UNIT = spice.Unit(...)`.

    net       makes the netlist: net(source="AC 1", **knobs). The input is a voltage source that has `source` in it
    out       where the sound comes out, as "v(o)", or what gives that from the knobs
    settings  names for settings of the knobs: {"heel": {"travel": 0}}. A knob is a number or a list of them; ngspice and ours get the same
    plays     (package, test) of the Rust test that calls `bench::play`
    rate      samples a second at which ours is played: the circuit's own, so double the host's for most
    alike     knobs of `net` that give ngspice the models that ours has, where the drawing's say more: {"early": ""}
    listen    seconds until a small click has died away
    settle    seconds until a loud tone has moved the large capacitors to where they stay
    volts     how loud a player would have it, for `drive`"""
    net: object
    out: object
    settings: dict
    plays: tuple = None
    rate: float = 96_000
    alike: dict = dataclasses.field(default_factory=dict)
    listen: float = 1.0
    settle: float = 1.0
    volts: tuple = (.01, .03, .1, .3, 1)
    def output(self, knobs): return self.out if isinstance(self.out, str) else self.out(**knobs)

def played(unit, jobs):
    """What our solver makes of sounds: for each (knobs, volts at every sample, samples a second) the volts that come out, as the source is now. A knob that ours doesn't ask for is an error."""
    if not unit.plays: sys.exit("this unit has no test that plays ours: `plays` in its UNIT")
    package, test = unit.plays
    with tempfile.TemporaryDirectory() as d:
        d = pathlib.Path(d)
        for i, (knobs, x, rate) in enumerate(jobs):
            lines = [repr(float(rate)), *(f"{name} {' '.join(repr(float(v)) for v in np.atleast_1d(value))}" for name, value in knobs.items())]
            (d / f"{i}.job").write_text("\n".join(lines) + "\n")
            np.asarray(x, "<f8").tofile(d / f"{i}.in")
        done = subprocess.run(["cargo", "test", "-q", "-p", package, "--lib", "--", "--exact", test], cwd=ROOT, env=os.environ | {"PLAY": str(d)}, capture_output=True, text=True)
        missing = [i for i in range(len(jobs)) if not (d / f"{i}.out").exists()]
        if done.returncode or missing: sys.exit(f"{package} {test} didn't play\n{done.stdout[-1500:]}{done.stderr[-1500:]}")
        out = [np.fromfile(d / f"{i}.out", "<f8") for i in range(len(jobs))]
    for (knobs, *_), y in zip(jobs, out):
        if not np.isfinite(y).all(): sys.exit(f"ours gives what is no number, with {knobs}")
    return out
