"""The part of scripts/fxmatch.py that compares two readings of one drawing, typed by two people who didn't see each other's. Import it, or use that script.

Parts are paired by the drawing's own number, and nodes by the parts that both readings have at them, so each may call its nodes what it likes. Then a part that agrees has its value, its type
and each of its pins at the same place in both: no two circuits that differ in those pass for one."""
import collections, csv, dataclasses, pathlib, re, sys
import numpy as np
from scipy.optimize import linear_sum_assignment
import spice
from spice import short

PINS = {"d": ("anode", "cathode"), "q": ("collector", "base", "emitter"), "j": ("drain", "gate", "source"), "m": ("drain", "gate", "source", "bulk"), "e": ("out+", "out-", "in+", "in-"), "g": ("out+", "out-", "in+", "in-")}
UNIT = {"r": "ohm", "c": "f", "l": "h"}

@dataclasses.dataclass
class Part:
    kind: str       # SPICE's letter
    pins: list      # nodes: (file, name), or GROUND
    value: object   # a number, a type's name, or None where it can't be read
    typed: str      # as it stands there
    names: tuple    # of its pins; () where either way round is the same
    model: str = ""

GROUND = ("", "0")

def plain(text):
    """A value without the reader's remarks: 1S1588 (from the parts list), none: the list ends before it. What is in a short bracket belongs to it, as in 10K(B)."""
    t = re.sub(r"\s*\([^)]{4,}\)", "", text).strip()
    return "" if re.match(r"none\b", t.lower()) else t

def exact(text, kind):
    """A value as ngspice takes it, and whether it is surely what was meant: ngspice reads 4k7 as 4k and 1M as a thousandth."""
    found = re.fullmatch(r"([-+]?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?)(meg|mil|[tgkmunpf])?([a-z]*)", text.lower())
    if not found or found[2] == "mil": return None, "isn't a number that ngspice reads whole"
    rest, value = found[3], float(found[1]) * spice.UNITS.get(found[2], 1)
    if rest and rest not in (UNIT[kind], UNIT[kind] + "s", {"r": "r", "c": "farad", "l": "henry"}[kind]): return None, f"has {rest!r} behind it, which ngspice leaves out"
    if kind == "c" and found[2] == "f": return None, "is femtofarads for ngspice"
    if kind == "r" and found[2] == "m": return None, "is milliohms for ngspice: a million is meg"
    return value, ""

def drawn(text, kind):
    """A value as a drawing has it: 4K7, 3R, 1M, .047, 47/35. A capacitor's bare number is microfarads below 1 or before a slash with volts; otherwise it could be either."""
    t = re.sub(r"\([a-z+]\)|x\d$|[\sΩ]|ohms?$", "", plain(text).lower().replace("µ", "u").replace("μ", "u"))
    volts = kind == "c" and re.fullmatch(r"(.+?)/\d+(?:\.\d+)?v?", t)
    if volts: t = volts[1]
    t = re.sub(r"(?<=[\dpnumk])[fh]$", "", t) if kind in "cl" else re.sub(r"(?<=k)[a-c]$", "", t)   # 50KB is a potentiometer's 50K(B)
    size = {"r": {"r": 1, "k": 1e3, "m": 1e6, "meg": 1e6}, "c": {"p": 1e-12, "n": 1e-9, "u": 1e-6}, "l": {"u": 1e-6, "m": 1e-3}}[kind]
    found = re.fullmatch(r"(\d*\.?\d+|\d+\.)(meg|[a-z])?(\d+)?", t)
    if not found or (found[2] and found[2] not in size) or (found[3] and "." in found[1]): return None
    x = float(found[1] + ("." + found[3] if found[3] else ""))
    if found[2]: return x * size[found[2]]
    if kind == "r": return x
    return x * 1e-6 if kind == "c" and (x < 1 or volts) else None

def joined(name): return re.sub(r"(?<=\d)_(?=[a-z])", "", name.lower())   # C584_BD is C584BD
def bare(name): return re.sub(r"\s*\(.*", "", name)                       # and "C584 (bass drum)" is C584

def numbered(word):
    """The drawing's number for a part and what tells its pieces apart. SPICE wants a letter for the kind first, so RVR51a is a resistor that is a piece of VR51."""
    w = joined(word)
    return w[1:] if re.match(r"[a-z][a-z]+\d", w) else w

@dataclasses.dataclass
class Reading:
    name: str
    parts: dict = dataclasses.field(default_factory=dict)
    held: dict = dataclasses.field(default_factory=dict)     # node: volts
    raw: set = dataclasses.field(default_factory=set)        # its lines' first words
    one: dict = dataclasses.field(default_factory=dict)      # nodes that are another one
    odd: list = dataclasses.field(default_factory=list)      # what is wrong with it by itself
    unread: list = dataclasses.field(default_factory=list)   # what can't be compared
    listed: dict = dataclasses.field(default_factory=dict)   # values in its parts.csv
    doubted: dict = dataclasses.field(default_factory=dict)  # what the reader wasn't sure of, and why
    numbers: dict = dataclasses.field(default_factory=dict)  # what its models say of each type, which no drawing does

    def netlist(self, text, file):
        lines, models = spice.read("\n".join(l for l in text.splitlines()[1:]))   # the first line is a title, whatever it says
        inside, subs = None, {}
        for l in lines:
            if l.startswith(".subckt"): w = [x for x in l.split() if "=" not in x]; subs[w[1]] = w[2:]
        def node(n): return GROUND if n in ("0", "gnd") else self.now((file, n))
        for l in lines:
            w = l.split()
            if w[0] == ".subckt": inside = w[1]; self.unread.append(f"what is inside .subckt {inside}")
            elif w[0] == ".ends": inside = None
            elif w[0] in (".include", ".inc", ".lib"): self.unread.append(f"what {l} brings in")
            elif w[0] == ".end": break
            if inside or w[0][0] in ".*": continue
            kind = w[0][0]
            self.raw.add(w[0])
            if kind not in "rclvdqjmxeg": self.unread.append(f"{w[0]}, a {kind.upper()} line"); continue
            words = [x for x in w[1:] if "=" not in x]
            if len(words) < 3: self.odd.append(f"{w[0]}: too few words: {l}"); continue
            if kind == "v":
                if "0" in words[:2]:
                    at, sign = (words[0], 1) if words[1] == "0" else (words[1], -1)
                    try: self.held[node(at)] = sign * spice.number(words[3 if words[2] == "dc" and len(words) > 3 else 2])
                    except ValueError: pass
                else: self.unread.append(f"{w[0]}, a source between two nodes")
                continue
            names, model, value = PINS.get(kind, ()), "", None
            if kind in "rcl":
                nodes, typed = words[:2], words[2]
                value, why = exact(typed, kind)
                if why: self.odd.append(f"{w[0]} {typed} {why}")
                elif value <= 0: self.odd.append(f"{w[0]} is {typed}")
            elif kind in "dqjm":
                n = len(PINS[kind])
                # a transistor may have a fourth pin, its substrate, before its type
                if kind == "q" and len(words) > 4 and words[3] not in models and (words[4] in models or not re.fullmatch(r"[\d.]+", words[4])): self.unread.append(f"the fourth pin of {w[0]}"); words.pop(3)
                if len(words) <= n: self.odd.append(f"{w[0]}: too few words: {l}"); continue
                nodes, typed = words[:n], words[n]
                if typed in models: model = models[typed][0]
                # a model's name can't begin with a digit for some, so q2sc900 is 2SC900
                value = re.sub(r"[^a-z0-9]", "", re.sub(r"^[dqjm](?=\d)", "", typed))
                if typed in models: self.numbers[value] = spice.model("diode", models[typed][1]) if kind == "d" else spice.model(*models[typed]) if kind == "q" else ""
            elif kind == "x":
                nodes, typed = words[:-1], words[-1]
                value, names = typed, tuple(subs[typed]) if len(subs.get(typed, ())) == len(nodes) else tuple(f"pin {i + 1}" for i in range(len(nodes)))
            elif kind in "eg" and len(words) == 5 and "{" not in l:
                nodes, typed = words[:4], words[4]
                try: value = spice.number(typed)
                except ValueError: pass
            else: self.unread.append(f"{w[0]}, a {kind.upper()} line"); continue
            self.add(numbered(w[0]), Part(kind, [node(n) for n in nodes], value, typed, names, model), file)

    def add(self, name, part, file):
        key = name, part.kind
        first = self.parts.setdefault(key, part)
        if first is part: return
        # what several files need, as the parts of a supply, may be typed in each: then their nodes are one
        if first.pins[0][0] != file and (first.value, first.names, [n[1] for n in first.pins]) == (part.value, part.names, [n[1] for n in part.pins]) and part.value is not None:
            for a, b in zip(first.pins, part.pins): self.merge(a, b)
        else: self.odd.append(f"{name.upper()} is there twice and not alike" + (f", the second time in {file}" if file else ""))

    def merge(self, keep, gone):
        """Two nodes are one."""
        if keep == gone or GROUND in (keep, gone): return
        for p in self.parts.values(): p.pins = [keep if n == gone else n for n in p.pins]
        if gone in self.held: self.held.setdefault(keep, self.held.pop(gone))
        self.one[gone] = keep
    def now(self, n):
        while n in self.one: n = self.one[n]
        return n

    def table(self, text, file):
        """A parts.csv: its values are held against the same reading's netlist, which is where the connections are."""
        rows = list(csv.reader(l for l in text.splitlines() if l.strip() and not l.lstrip().startswith("#")))
        head = [h.strip().lower() for h in rows[0]] if rows else []
        where = [next((i for i, h in enumerate(head) if re.search(what, h)), None) for what in (r"^(part|ref|reference|name|number|designator|id)(\W|_|$)", r"printed|^val(ue)?$", r"sure|certain|confiden", r"^(why|notes?|remarks?)$")]
        if None in where[:2]: self.unread.append(f"{file}: no columns `part` and `printed` or `value` in {', '.join(head)}"); return
        for row in rows[1:]:
            name, value, sure, why = (row[i].strip() if i is not None and i < len(row) else "" for i in where)
            name = joined(name)
            if not name: continue
            if self.listed.setdefault(name, value) != value: self.odd.append(f"{name.upper()} is twice in {file}, as {self.listed[name]} and as {value}")
            if sure.lower() not in ("", "clear", "sure", "yes", "certain") or "?" in value: self.doubted[name] = why or sure or value

def read(path):
    """A reading: a netlist, or a folder with some and perhaps a parts.csv."""
    p = pathlib.Path(path)
    files = sorted(f for f in p.rglob("*") if f.suffix.lower() in (".cir", ".net", ".sp", ".spice") and f.is_file()) if p.is_dir() else [p]
    r = Reading(str(path))
    if not files: sys.exit(f"{path}: no netlist (.cir) in it")
    texts = []
    for f in files + (sorted(p.rglob("parts.csv")) if p.is_dir() else []):
        try: text = f.read_text()
        except (OSError, UnicodeDecodeError) as e: sys.exit(f"{f}: {e}")
        name = str(f.relative_to(p)) if p.is_dir() else ""
        if f.suffix.lower() == ".csv": r.table(text, name)
        else: r.netlist(text, name if len(files) > 1 else ""); texts.append(text)
    # a rail that several files hold at the same volts by the same name
    for n in list(r.held):
        first = next(m for m in r.held if m[1] == n[1] and r.held[m] == r.held[n])
        r.merge(first, n)
    if not r.parts: sys.exit(f"{path}: no part in it. The first line of a netlist is its title")
    for (name, kind), part in r.parts.items():
        if kind in "rcl" and name in r.listed:
            listed = drawn(r.listed[name], kind)
            if listed is None: r.unread.append(f"{name.upper()}'s {r.listed[name]!r} in its parts.csv")
            elif part.value is not None and not same(listed, part.value) and not (POT.match(name) and part.value < listed): r.odd.append(f"{name.upper()} is {r.listed[name]} in its parts.csv and {part.typed} in its netlist")
    # pieces, as VR51a and VR51b, stand for the drawing's VR51
    have = {joined(w) for w in r.raw} | {n for n, _ in r.parts} | {re.sub(r"(?<=\d)_?[a-z]+$", "", n) for n, _ in r.parts}
    lost = [n for n in r.listed if bare(n) not in have]
    if lost: r.unread.append(f"in its parts.csv and in no netlist, so not where they go: {', '.join(n.upper() for n in lost)}")
    return r, texts

def same(a, b): return abs(a - b) <= 1e-4 * max(abs(a), abs(b))
POT = re.compile(r"(?:vr|rv|p)\d+")
def generic(name): return bool(re.fullmatch(r"[a-z]{0,2}_?\d+[a-z]?|[a-z]", name))
def volts(name):
    """What a rail's name says: p15, +15v, v-12, 9v."""
    found = re.fullmatch(r"v?([-+pm]?)(\d+(?:\.\d+)?)(v?)|v([pm])(\d+)", name)
    if not found or not (found[1] or found[3] or found[4]): return None
    return float(found[2] or found[5]) * (-1 if "m" in (found[1], found[4]) or found[1] == "-" else 1)

def at_nodes(parts):
    at = collections.defaultdict(collections.Counter)
    for key, part in parts.items():
        for i, n in enumerate(part.pins): at[n][key, part.names[i] if part.names else ""] += 1
    return at

def join(one, other, shared):
    """A name that stands in two files of a reading may be one node or two. It is one if the other reading has parts of both at one node. Gives what was joined."""
    of = [{n: {key for key, p in r.parts.items() if key in shared and n in p.pins} for n in {n for p in r.parts.values() for n in p.pins}} for r in (one, other)]
    joined = set()
    for name in sorted({n[1] for n in of[0]} - {"0"}):
        homes = [n for n in of[0] if n[1] == name]
        for a in homes:
            for b in homes:
                if a < b and any(of[0][a] & there and of[0][b] & there and node != GROUND for node, there in of[1].items()): one.merge(one.now(a), one.now(b)); joined.add(name)
    return sorted(joined)

def pairing(a, b, shared):
    """Which node of `b` each of `a` is: the pairs that share the most pins of the same parts. Where that leaves a choice, those of the same name, then those with diodes and transistors
    the same way round. Ground is ground."""
    at, to = at_nodes({k: a[k] for k in shared}), at_nodes({k: b[k] for k in shared})
    rows, cols = [n for n in at if n != GROUND], [n for n in to if n != GROUND]
    # the parts at a node, whichever pin of theirs it is
    loose = lambda pins: sum((collections.Counter({key: n}) for (key, _), n in pins.items()), collections.Counter())
    named = lambda m, n: m[1] == n[1] and not generic(m[1])
    la, lb = [loose(at[n]) for n in rows], [loose(to[n]) for n in cols]
    score = np.array([[1e4 * (x & y).total() + (1e2 * named(m, n) + min(99, (at[m] & to[n]).total()) if x & y else 0) for y, n in zip(lb, cols)] for x, m in zip(la, rows)]).reshape(len(rows), len(cols))
    i, k = linear_sum_assignment(-score)
    pairs = {rows[x]: cols[y] for x, y in zip(i, k) if score[x, y] > 0}
    # two nodes with the very same parts on them could change places
    either = {frozenset((m, n)) for x, m in enumerate(rows) for y, n in enumerate(rows) if x < y and la[x] == la[y] and m in pairs and n in pairs and not named(m, pairs[m]) and not named(n, pairs[n])}
    return pairs | {GROUND: GROUND}, either

def chip(name): return (re.match(r"(?:ic|u)\d+", name) or [""])[0]

def compare(a, b):
    """What differs and what can't be told, in words, and how many parts were compared."""
    shared = [k for k in a.parts if k in b.parts]
    found, unsure, notes = [], [], []
    for one, other in ((a, b), (b, a)):
        got = join(one, other, set(shared))
        if got: notes.append(f"{one.name} has {', '.join(got)} in several files; taken as one node each, as in {other.name}")
    pairs, either = pairing(a.parts, b.parts, shared)
    on = {r.name: at_nodes(r.parts) for r in (a, b)}
    def place(r, n, but):
        if n == GROUND: return "ground"
        others = sorted({key[0].upper() + (f" {pin}" if pin else "") for (key, pin) in on[r.name][n] if key != but})
        return f"{n[1]} (with {', '.join(others[:5])}{' ...' if len(others) > 5 else ''})" if others else f"{n[1]}, where nothing else is"
    turned = []
    for key in shared:
        p, q, name = a.parts[key], b.parts[key], key[0].upper()
        if p.value is None or q.value is None: unsure.append(f"{name}: {p.typed} and {q.typed}, of which one can't be read")
        elif isinstance(p.value, float) != isinstance(q.value, float) or (not same(p.value, q.value) if isinstance(p.value, float) else p.value != q.value):
            show = lambda x: short(x.value) if isinstance(x.value, float) else x.typed
            pot = POT.match(key[0])
            pot = pot and [drawn(r.listed.get(pot[0]) or r.listed.get(key[0], ""), "r") for r in (a, b)]
            # a drawing has a potentiometer's whole value, and where it was turned to is each reader's choice
            if pot and None not in pot and same(*pot): turned.append(f"{name} ({show(p)}, {show(q)})")
            # as a coil of which it says only the ohms
            elif key[0] in a.listed and plain(a.listed[key[0]]) == plain(b.listed.get(key[0], "")) and key[1] in "rcl" and drawn(a.listed[key[0]], key[1]) is None: unsure.append(f"{name} is {show(p)} in {a.name}, {show(q)} in {b.name}, where both read only {a.listed[key[0]]!r} on the drawing")
            else: found.append(f"other {'value' if isinstance(p.value, float) else 'type'}: {name} is {show(p)} in {a.name}, {show(q)} in {b.name}")
        elif p.model and q.model and p.model != q.model: found.append(f"other type: {name} is {p.typed} in both, but {p.model} in {a.name}, {q.model} in {b.name}")
        if len(p.pins) != len(q.pins): found.append(f"other pins: {name} has {len(p.pins)} in {a.name}, {len(q.pins)} in {b.name}"); continue
        if sorted(p.names) != sorted(q.names): unsure.append(f"{name}: its pins have other names in the two, so which is which can't be told"); continue
        there = [pairs.get(n) for n in p.pins]
        if p.names: mine = dict(zip(q.names, q.pins)); right = [mine[n] for n in p.names]
        else: right = q.pins if sum(x == y for x, y in zip(there, q.pins)) >= sum(x == y for x, y in zip(there, q.pins[::-1])) else q.pins[::-1]
        wrong = [i for i, (x, y) in enumerate(zip(there, right)) if x != y]
        if wrong and p.names and collections.Counter(there) == collections.Counter(right):
            found.append(f"reversed: {name}'s {' and '.join(p.names[i] for i in wrong)} have changed places")
        elif wrong:
            found.append(f"other connection: {name}'s " + "; ".join(f"{p.names[i] if p.names else 'one end' if len(wrong) == 1 else 'end'} goes to {place(a, p.pins[i], key)} in {a.name}, to {place(b, right[i], key)} in {b.name}" for i in wrong))
        elif p.names and any(frozenset((m, n)) in either for i, m in enumerate(p.pins) for n in p.pins[i + 1:]):
            unsure.append(f"which way round {name} is: the same parts are at its pins, and the readings give those places other names")
        # SPICE has no way to say that a capacitor has a plus
        elif key[1] == "c" and p.value and p.value >= .99e-6 and there[0] != there[1] and there == q.pins[::-1]: unsure.append(f"{name}, {short(p.value)}: typed with its ends the other way round, which matters if it has a plus")
    # what only one has. The same value at the same place is the same part with another number
    # what stands for the inside of a chip is each reader's own: a block in one, sources and diodes in the other
    chips = [{chip(k[0]) for k in r.parts if k not in other.parts} | {chip(numbered(w)) for w in r.raw if w[0] in "bvi"} for r, other in ((a, b), (b, a))]
    own = (chips[0] & chips[1]) - {""}
    if own: unsure.append(f"{', '.join(sorted(own)).upper()}: built otherwise in the two, so only the parts around it were compared")
    left = {k: p for k, p in b.parts.items() if k not in a.parts and chip(k[0]) not in own}
    for key, p in a.parts.items():
        if key in b.parts or chip(key[0]) in own: continue
        there = [pairs.get(n) for n in p.pins]
        # an end where nothing else is has no pair, as the number is all there is to pair it by
        alone = lambda r, k: [len(on[r.name][n]) == 1 for n in r.parts[k].pins]
        def there_too(k, turn): return any(there) and all(x == y or x is None and s and t for x, y, s, t in zip(there, b.parts[k].pins[::turn], alone(a, key), alone(b, k)[::turn]))
        like = [k for k, q in left.items() if k[1] == key[1] and None not in (p.value, q.value) and (same(p.value, q.value) if isinstance(p.value, float) else p.value == q.value) and len(p.pins) == len(q.pins)
                and (there_too(k, 1) or not p.names and there_too(k, -1))]
        if len(like) == 1: found.append(f"other number: {key[0].upper()} {p.typed} in {a.name} is where {b.name} has {like[0][0].upper()}"); left.pop(like[0])
        else: found.append(f"missing: {key[0].upper()} {p.typed} is only in {a.name}, from " + " to ".join(place(a, n, key) for n in p.pins))
    found += [f"missing: {k[0].upper()} {q.typed} is only in {b.name}, from " + " to ".join(place(b, n, k) for n in q.pins) for k, q in left.items()]
    # their tables have parts that no netlist has, potentiometers for one
    both = [n for n in a.listed if n in b.listed]
    for n in both:
        x, y = a.listed[n], b.listed[n]
        kind = "r" if re.match(r"(vr|rv|r)\d", n) else n[0] if n[0] in "cl" else ""
        if not plain(x) or not plain(y): continue
        u, v = (drawn(z, kind) if kind else re.sub(r"[^a-z0-9]", "", plain(z).lower()) for z in (x, y))
        if (u is None or v is None) and re.sub(r"\s", "", plain(x).lower()) != re.sub(r"\s", "", plain(y).lower()): unsure.append(f"{n.upper()} is {x!r} in one parts.csv and {y!r} in the other")
        elif None not in (u, v) and not (same(u, v) if kind else u == v) and not any(f": {n.upper()} is" in f for f in found): found.append(f"other {'value' if kind else 'type'}: {n.upper()} is {x} in the parts.csv of {a.name}, {y} in that of {b.name}")
    for r, other in ((a, b), (b, a)):
        lone = [n.upper() for n in r.listed if n not in other.listed and chip(numbered(n)) not in own and not any(k[0].startswith(bare(n)) for k in other.parts)] if other.listed else []
        lone = [n for n in lone if not any(f.startswith((f"missing: {n}", f"other number: {n} ")) or f" has {n}" in f for f in found)]
        if lone: found.append(f"missing: only in the parts.csv of {r.name}: {', '.join(lone)}")
        if r.doubted: notes.append(f"{r.name} wasn't sure of " + "; ".join(f"{n.upper()} ({why})" for n, why in r.doubted.items()))
    if turned: notes.append(f"knobs and trimmers stand otherwise in {a.name} and in {b.name}: {', '.join(turned)}")
    other = [n for n in a.numbers if n in b.numbers and a.numbers[n] != b.numbers[n]]
    if other: notes.append(f"the models' numbers, which no drawing gives, differ for {', '.join(n.upper() for n in other)}")
    names = [{n[1] for n in at} for at in on.values()]
    renamed = []
    for m, n in pairs.items():
        x, y = a.held.get(m), b.held.get(n)
        if x is not None and y is not None:
            if not same(x, y): found.append(f"other volts: the node {m[1]} in {a.name}, {n[1]} in {b.name}, is held at {x:g} V in one and {y:g} V in the other")
        elif m[1] != n[1]:
            x, y = volts(m[1]), volts(n[1])
            if None not in (x, y) and x != y: found.append(f"other rail: the same parts are at {m[1]} in {a.name} and at {n[1]} in {b.name}")
            elif not generic(m[1]) and m[1] in names[1] or not generic(n[1]) and n[1] in names[0]: unsure.append(f"the same parts are at {m[1]} in {a.name} and at {n[1]} in {b.name}, but one of these names is also somewhere else in the other: exchanged?")
            elif len(on[a.name][m]) == len(on[b.name][n]) == 1: renamed.append(f"{m[1]}/{n[1]}")
    for one, at in zip((a, b), on.values()):
        homes = collections.Counter(n[1] for n in at if n != GROUND)
        if twice := sorted(n for n, k in homes.items() if k > 1 and not generic(n)): unsure.append(f"{one.name} has {', '.join(twice)} in several files, and nothing in the other reading says that they are one node")
    if renamed: notes.append(f"ends where only one part is have other names, so look whether they lead to the same place: {', '.join(renamed)}")
    for r in (a, b):
        found += [f"{r.name} by itself: {x}" for x in r.odd]
        if r.unread: unsure.append(f"not compared, in {r.name}: " + "; ".join(dict.fromkeys(r.unread)))
    return found, unsure, notes, len(shared)

def readings(args):
    if pathlib.Path(args.one).resolve() == pathlib.Path(args.other).resolve(): sys.exit("that is one reading twice")
    (a, one), (b, other) = read(args.one), read(args.other)
    if sorted(one) == sorted(other): sys.exit("the two are the same to the letter, so they are copies and not two readings")
    if a.name == b.name: b.name += " (2)"
    # short names, if they differ
    ends = [pathlib.Path(r.name).stem for r in (a, b)]
    if ends[0] != ends[1]: a.name, b.name = ends
    found, unsure, notes, shared = compare(a, b)
    print(f"{len(a.parts)} parts in {a.name}, {len(b.parts)} in {b.name}, {shared} with the same number in both")
    order = ("other value", "other type", "reversed", "other connection", "other pins", "missing", "other number")
    for x in sorted(found, key=lambda x: next((i for i, o in enumerate(order) if x.startswith(o)), len(order))): print(f"  {x}")
    for x in unsure: print(f"  can't tell: {x}")
    for x in notes: print(f"  note: {x}")
    if shared < max(3, .5 * min(len(a.parts), len(b.parts))): print("can't tell: too few parts have the same number in both. Do both use the drawing's?"); return False
    print(f"{len(found)} difference{'s' * (len(found) > 1)}: look at each on the drawing" if found else "no difference found, but not all could be compared" if unsure else
          "they agree in every part, value and connection. What both misread alike, or both left out, doesn't show")
    return not found and not unsure
