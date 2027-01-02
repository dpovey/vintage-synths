#!/usr/bin/env python3
"""Works out what a part of scripts/check.sh has to run. check.sh calls it; by itself it only says what it would choose.

  scripts/choose.py phasese68 synth-dsp learn   by name: a plug-in with its tests and its jobs, another crate's tests, a job of check.sh
  scripts/choose.py --changed                   what differs from where this branch left origin/main, also uncommitted, and everything that depends on it
  scripts/choose.py --changed=REF               what differs from that commit: with HEAD, what isn't committed
  scripts/choose.py --audit                     after a build: whether READS below knows every file that cargo saw a crate read from outside itself

Which crate depends on which comes from `cargo metadata`, and which scripts a job runs from the text of the job. A file it can't place means everything.
"""
import json, os, re, subprocess, sys, tomllib
from collections import defaultdict
from pathlib import Path

os.chdir(Path(__file__).resolve().parent.parent)
HERE = Path.cwd()
CHECK = "scripts/check.sh"
OWN = {CHECK, "scripts/choose.py", "scripts/choose_tests.py", "scripts/rustc.sh"}   # every build starts through the last
# jobs about whatever plug-ins are compiled, and those that don't touch one
ANY, OTHER = ("formats", "order", "panels"), ("app", "pedalboard", "units", "site", "fxmatch", "parts", "learn", "guide", "reads", "tools")
# and the jobs that open a program of ours, by its crate
PROGRAMS = {"synth-app": "app", "synth-pedalboard": "pedalboard"}

# Files outside every crate that a crate reads, by which. "tests": only its tests do, so what depends on it stays the same. Who reads the lists in circuits/ stands in the programs: see readers().
READS = [
    (r"patches/(\w+)/.*", r"\1", "crate"),
    (r"demo/small/(\w+)\.png", "synth-app", "crate"),   # only a synth's: see readers()
    (r"docs/vst-compatible\.png|THIRD-PARTY\.txt", "synth-app", "crate"),
    (r"README\.md", "synth-app", "tests"),
    (r"docs/using\.md", "synth-plugin", "tests"),
    (r"web/engine/src/which\.rs", "synth-app", "tests"),   # whether the browser's engine knows every synth
    (r"scripts/measured/.*", "synth-dsp", "tests"),
    (r"scripts/variable_mu_circuit\.py", "synth-dsp", "tests"),
    (r"scripts/release/parameters(-changed)?\.txt", "synth-plugin", "crate"),   # for the tests of every plug-in
    (r"demo/talke77-voice\.wav", "talke76", "crate"), (r"demo/talke77-voice\.wav", "talke77", "crate"),   # their jobs play it too
    (r"notes/(drumr80|octar81)-.*\.html", r"\1", "tests"),
    (r"plugins/(drumob80|druml82)/(sounds/.*|src/sounds\.rs)", "synth-kit", "tests"),
]
# What no crate reads and no job runs, but for the documents and the website, which are always checked. (Scripts that no job runs belong here too: see place().)
QUIET = r"circuits/.*|(notes|docs|demo|logo|site|\.github|\.claude|web/page)/.*|patches/[^/]*|web/[^/]*|[^/]*\.md|LICENSE|\.gitignore|\.gitattributes|(plugins|crates|vendor)/.*\.md|plugins/\w+/(demo\.sh|pictures\.json)"


def sh(*words):
    return subprocess.run(words, check=True, capture_output=True, text=True).stdout


class Crates:
    def __init__(self):
        m = json.loads(sh("cargo", "metadata", "--format-version", "1", "--all-features"))
        self.name = {p["id"]: p["name"] for p in m["packages"]}
        self.members = {self.name[i] for i in m["workspace_members"]}
        self.folder = {}
        for p in m["packages"]:
            folder = Path(p["manifest_path"]).parent
            if folder.is_relative_to(HERE):
                self.folder[str(folder.relative_to(HERE))] = p["name"]
        self.used_by, self.tested_with = defaultdict(set), defaultdict(set)
        for node in m["resolve"]["nodes"]:
            for d in node["deps"]:
                for k in d["dep_kinds"]:
                    (self.tested_with if k["kind"] == "dev" else self.used_by)[self.name[d["pkg"]]].add(self.name[node["id"]])

        # a circuit's list may sound in several plug-ins, and types.txt in all
        self.lists = defaultdict(set)
        found = subprocess.run(["git", "grep", "-I", "--untracked", "-E", r"/circuits/.*\.txt\"", "--", "*.rs"], capture_output=True, text=True).stdout
        for line in found.splitlines():
            for text in re.findall(r"/(circuits/[\w./-]+\.txt)\"", line):
                self.lists[text].add(self.of(line.partition(":")[0]))

    def of(self, file):
        """The crate in whose folder a file is."""
        for up in Path(file).parents:
            if str(up) in self.folder:
                return self.folder[str(up)]

    def reached(self, changed):
        """These, and all that is built from them."""
        seen, todo = set(), list(changed)
        while todo:
            c = todo.pop()
            if c not in seen:
                seen.add(c)
                todo += self.used_by[c]
        return seen

    def readers(self, file):
        """The crates that READS gives a file: (which, "crate" or "tests")."""
        for crate in self.lists[file]:
            yield crate, "crate"
        for pattern, crate, how in READS:
            if m := re.fullmatch(pattern, file):
                if file.startswith("demo/small/") and crate not in self.used_by[m[1]]:
                    continue
                if (crate := m.expand(crate)) in self.members:
                    yield crate, how


def bodies(text):
    """The functions of check.sh that are jobs, and the rest of it without the list of jobs."""
    listed = re.search(r"^jobs=\((.*)\)$", text, re.M)
    found = {}
    for j in listed[1].split() if listed else ():
        if m := re.search(rf"^{re.escape(j)}\(\) \{{(?:[^\n]*\}}|\n.*?^\}})$", text, re.M | re.S):
            found[j] = m[0]
            text = text.replace(m[0] + "\n", "", 1)
    return found, re.sub(r"^jobs=\(.*\)$", "", text, flags=re.M)


def own(file):
    """The job that a plug-in's file of checks is: plugins/ID/checks-midi.sh is ID-midi."""
    m = re.fullmatch(r"plugins/(\w+)/checks(.*)\.sh", file)
    return m and m[1] + m[2]


def scripts_in(text):
    """The files of scripts/ that a text names, and those that they name."""
    seen, todo = set(), [text]
    while todo:
        text = re.sub(r"(?m)^\s*#.*|\s#\s.*", "", todo.pop())
        named = set(re.findall(r"scripts/[\w./-]*\w", text))
        for line in re.findall(r"(?m)^\s*(?:from (\w+) import|import ([\w, ]+))", text):
            named |= {f"scripts/{m.split(' as ')[0].strip()}.py" for m in (line[0] or line[1]).split(",")}
        for f in named - seen:
            if Path(f).is_file() and f not in OWN:
                seen.add(f)
                todo.append(Path(f).read_text())
    return seen


class Jobs:
    def __init__(self):
        self.body, self.rest = bodies(Path(CHECK).read_text())
        for f in sorted(Path("plugins").glob("*/checks*.sh")):
            self.body[own(str(f))] = f.read_text()
        self.plugins = sorted(p.parent.name for p in Path("plugins").glob("*/bundle.env"))
        named = {p: re.search(r"^NAME=(.*)$", Path("plugins", p, "bundle.env").read_text(), re.M)[1].strip('"') for p in self.plugins}
        # the plug-ins a job plays
        self.plays = {}
        for j, body in self.body.items():
            body = re.sub(r"(?m)^\s*#.*|\s#\s.*", "", body)
            self.plays[j] = set() if j in ANY + OTHER else {p for p, name in named.items() if re.search(rf"(?<![\w-]){re.escape(name)}(?![\w-])", body)}
        self.scripts = {j: scripts_in(b) for j, b in self.body.items()}
        self.always = scripts_in(self.rest) | OWN


class Choice:
    def __init__(self):
        self.crates, self.jobs = Crates(), Jobs()
        self.why_all, self.compiled, self.tested, self.run = [], set(), set(), set()

    def plug_ins(self, some):
        """These are compiled, for the jobs that are about any plug-in too."""
        self.compiled |= some
        if some:
            self.run |= set(ANY) & set(self.jobs.body)

    def name(self, word):
        if word in self.jobs.plugins:
            self.plug_ins({word})
            self.tested.add(word)
        elif word in self.crates.members:
            self.tested.add(word)
            if word in PROGRAMS:
                self.run.add(PROGRAMS[word])
        elif word in self.jobs.body:
            self.run.add(word)
            self.compiled |= set(self.jobs.plugins) if word in ANY else self.jobs.plays[word]
        else:
            sys.exit(f"{word} is no plug-in, crate or job. The jobs: {' '.join(self.jobs.body)}")

    def names(self, words):
        for w in words:
            self.name(w)
        asked = {w for w in words if w in self.jobs.plugins}
        self.run |= {j for j, plays in self.jobs.plays.items() if plays and plays <= asked}

    def changed(self, since):
        base = sh("git", "rev-parse", "--verify", f"{since}^{{commit}}").strip() if since else sh("git", "merge-base", "origin/main", "HEAD").strip()
        files = sh("git", "diff", "--name-only", "--no-renames", "-z", base).split("\0") + sh("git", "ls-files", "-o", "--exclude-standard", "-z").split("\0")
        files = sorted({f for f in files if f})
        print(f"{len(files)} files differ from {base[:8]}{'' if since else ', where this branch left origin/main'}", file=sys.stderr)
        self.files(files, base)

    def files(self, files, base):
        crates, tests = {}, {}   # each with the first file that says so
        for f in files:
            self.place(f, base, crates, tests)
            # it reads all of these, and takes no time
            if re.match(r"circuits/|learn/|(plugins/\w+|crates/synth-dsp)/src/.*\.rs$", f):
                self.run.add("parts")
            if re.match(r"circuits/\w+/", f):   # the article's drawing is held to it
                self.run.add("learn")
        reached = self.crates.reached(crates)
        for c, f in crates.items():
            if len(more := self.crates.reached([c]) & self.crates.members) > 1:
                print(f"{f}: {c}, and the {len(more) - 1} crates built from it{': all the plug-ins' if more >= set(self.jobs.plugins) else ''}", file=sys.stderr)
        self.tested |= (reached | set(tests) | {t for c in reached for t in self.crates.tested_with[c]}) & self.crates.members
        self.run |= {j for j, plays in self.jobs.plays.items() if plays & reached}
        self.plug_ins(reached & set(self.jobs.plugins))
        self.run |= {j for c, j in PROGRAMS.items() if c in reached}
        for j in self.run - set(ANY):
            self.compiled |= self.jobs.plays[j]

    def place(self, f, base, crates, tests):
        def before():
            r = subprocess.run(["git", "show", f"{base}:{f}"], capture_output=True, text=True)
            return r.stdout if r.returncode == 0 else ""
        now = Path(f).read_text() if f in (CHECK, "Cargo.toml", "Cargo.lock") else ""
        if f == CHECK:
            (was, rest), (jobs, now_rest) = bodies(before()), bodies(now)
            if rest != now_rest:
                self.why_all.append(f"{f}, outside the jobs' own functions")
            for j in jobs:
                if jobs[j] != was.get(j):
                    self.name(j)
        elif f == "Cargo.toml":
            self.manifest(tomllib.loads(before()), tomllib.loads(now), crates)
        elif f == "Cargo.lock":
            locked = lambda t: {(p["name"], p["version"], json.dumps(p, sort_keys=True)) for p in tomllib.loads(t).get("package", [])}
            crates |= {name: f for name, *_ in locked(before()) ^ locked(now) if name in self.crates.name.values()}
        elif own(f):
            if own(f) in self.jobs.body:   # or it has gone
                self.name(own(f))
        elif f in self.jobs.always:
            self.why_all.append(f)
        elif f.startswith("scripts/") and not Path(f).exists():   # who used it can't be told from what is there now
            self.why_all.append(f"{f}, which has gone")
        elif jobs := {j for j, some in self.jobs.scripts.items() if f in some}:
            for j in jobs:
                self.name(j)
        elif readers := list(self.crates.readers(f)):
            for c, how in readers:
                (crates if how == "crate" else tests).setdefault(c, f)
            if c := self.crates.of(f):   # it is another crate's own file as well
                crates.setdefault(c, f)
        elif re.fullmatch(QUIET, f) or f.startswith("scripts/"):
            pass
        elif f.startswith("learn/"):
            self.name("learn"); self.name("guide")
        elif c := self.crates.of(f):
            crates.setdefault(c, f)
        else:
            self.why_all.append(f"{f}, which scripts/choose.py can't place")

    def manifest(self, was, now, crates):
        """The workspace's Cargo.toml: a crate that joins, or is optimised otherwise, changes only itself."""
        parts = []
        for t in was, now:
            members = t.get("workspace", {}).pop("members", [])
            folders = {str(p) for m in members for p in (Path().glob(m) if "*" in m else [Path(m)])}
            parts.append((folders, t.get("profile", {}).get("dev", {}).pop("package", {})))
        (old, was_set), (new, now_set) = parts
        some = {self.crates.folder[f] for f in old ^ new if f in self.crates.folder}
        some |= {c for c in was_set.keys() | now_set.keys() if was_set.get(c) != now_set.get(c)}
        if was != now or "*" in some:
            self.why_all.append("Cargo.toml, beyond its list of crates")
        for c in some - {"*"}:
            crates.setdefault(c, "Cargo.toml")

    def said(self):
        """What check.sh sets, on standard output; and in words, on the other."""
        jobs = list(self.jobs.body)
        if self.why_all:
            print(f"everything, because of {self.why_all[0]}", file=sys.stderr)
            print("part=0")
            return
        if self.tested:
            self.run |= {"units", "reads"} & set(jobs)
        self.run.add("site")
        app, board = (int(j in self.run) for j in PROGRAMS.values())
        run = [j for j in jobs if j in self.run]
        left = [j for j in jobs if j not in self.run]
        plugins, untested = sorted(self.compiled), sorted(self.crates.members - self.tested)
        out = [("jobs not run", left), ("plug-ins not compiled", sorted(set(self.jobs.plugins) - self.compiled)), ("crates not tested", untested)]
        print(f"plug-ins: {' '.join(plugins) or 'none'}\ntests of: {' '.join(sorted(self.tested)) or 'none'}\njobs: {' '.join(run)}, and the documents", file=sys.stderr)
        quoted = " ".join(f"'{what}: {' '.join(some)}'" for what, some in out if some)
        print(f"part=1 app={app} board={board} P=({' '.join(plugins)}) crates=({' '.join(sorted(self.tested))}) chosen=({' '.join(run)}) left=({quoted})")


def audit():
    """cargo's own record of what each crate was compiled from, against READS."""
    crates, bad, seen = Crates(), set(), set()
    by_file = {c.replace("-", "_"): c for c in crates.members}

    def saw(crate, file, how):
        path = Path(os.path.normpath(file))
        if not path.is_relative_to(HERE) or path.is_relative_to(HERE / "target") or not path.is_file():
            return
        f = str(path.relative_to(HERE))
        inside = crates.of(f)
        if inside and (inside == crate or crate in crates.reached([inside]) or crate in crates.tested_with[inside]):
            return
        seen.add(f)
        if (crate, "crate") not in (known := set(crates.readers(f))) and not (how == "tests" and (crate, "tests") in known):
            bad.add(f"FAIL {crate} reads {f}{', and not only in its tests' if (crate, 'tests') in known else ''}: add it to READS in scripts/choose.py")

    # cargo's folders, as they were before its version 1.100 and since
    read = 0
    for d in [*Path("target/debug/deps").glob("*.d"), *Path("target/debug/build").glob("*/*/out/*.d")]:
        if crate := by_file.get(d.stem.rpartition("-")[0]):
            read += 1
            text = d.read_text()
            # clippy names its own settings beside what the crate reads
            if "# env-dep:CLIPPY_ARGS" in text: text = re.sub(r"^(Cargo|clippy)\.toml:$", "", text, flags=re.M)
            how = "crate" if re.search(r"^\S+\.(rlib|dylib):", text, re.M) else "tests"
            for file in re.findall(r"^(\S.*):$", text, re.M):
                saw(crate, HERE / file, how)
    scripts = [(o, o.parent.name.rpartition("-")[0]) for o in Path("target/debug/build").glob("*/output")] + [(o, o.parts[-4]) for o in Path("target/debug/build").glob("*/*/run/stdout")]
    for o, name in scripts:
        if crate := by_file.get(name.replace("-", "_")):
            folder = next(f for f, c in crates.folder.items() if c == crate)
            for file in re.findall(r"^cargo:rerun-if-changed=(.*)$", o.read_text(), re.M):
                saw(crate, HERE / folder / file, "crate")
    if bad or not read:
        sys.exit("\n".join(sorted(bad)) or "FAIL no record of what cargo compiled: has it moved its files again?")
    print(f"ok   scripts/choose.py knows the {len(seen)} files that crates read from outside themselves")


if __name__ == "__main__":
    words = sys.argv[1:]
    if words == ["--audit"]:
        audit()
    elif not words or [w for w in words if not re.fullmatch(r"[^-].*|--changed(=.+)?", w)]:
        sys.exit(__doc__)
    else:
        choice = Choice()
        choice.names([w for w in words if w[0] != "-"])
        for w in words:
            if w[0] == "-":
                choice.changed(w.partition("=")[2])
        choice.said()
