#!/usr/bin/env python3
"""The circuits' sums as Rust code, written anew and checked: after a change to a circuit or to the solver, and for code in the form that it had before the whole sample was part of it.

  scripts/written.py [--new] [CRATE ...]       all crates that have such code, if none is named

Code that still fits its circuit keeps its order of divisors. Where it doesn't, the test that writes it looks for a quick one. --new: look for all of them again.
"""
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# no circuit has this mark and shape, so code like this is never played; it only lets the test that writes the real one compile
EMPTY = """use {home}::steps::{{Shape, Side, Written}};

pub const WRITTEN: Written<{voices}> = Written {{ mark: 0, order: &[], lists: [|_| (); 4], shape: NONE, play: |s| s.play(NONE, |_| (), |_| (), |_| ()) }};
const NONE: Shape = Shape {{ registers: 0, bunches: 0, kinds: [0; {kinds}], side: Side {{ slope: 0, rest: 0, solved: 0, now: 0, next: 0, divisors: 0, end: 0 }}, outputs: 0 }};
"""
# how many kinds of part the solver knows: one more, and code from before doesn't compile
KINDS = int(re.search(r"pub kinds: \[usize; (\d+)\]", (ROOT / "crates/synth-dsp/src/steps.rs").read_text())[1])
CODE = re.compile(r"^pub const WRITTEN: Written<(\d+)>", re.M)


def crate(path):
    """The crate that a file belongs to."""
    home = next(p for p in path.parents if (p / "Cargo.toml").exists())
    return re.search(r'^name *= *"(.+?)"', (home / "Cargo.toml").read_text(), re.M)[1]


def main():
    named = [a for a in sys.argv[1:] if a != "--new"]
    found = {}
    for path in sorted([*ROOT.glob("crates/*/src/**/*.rs"), *ROOT.glob("plugins/*/src/**/*.rs")]):
        text = path.read_text()
        code = CODE.search(text)
        if code:
            name = crate(path)
            found.setdefault(name, []).append(path)
            shape = re.search(r"kinds: \[([^\]]*)\]", text)
            if not shape or shape[1].count(",") + 1 != KINDS or ("--new" in sys.argv and (not named or name in named)):
                home = "crate" if name == "synth-dsp" else "synth_dsp"
                path.write_text(text.split("\n")[0] + "\n" + EMPTY.format(home=home, voices=code[1], kinds=KINDS))
        elif "steps::{{Written, sums::*}}" in text:
            # a test that writes the first lines itself
            path.write_text(text.replace("steps::{{Written, sums::*}}", "steps::{{Shape, Side, Written, sums::*}}"))
    missing = set(named) - set(found)
    if missing:
        sys.exit(f"no written code in {', '.join(sorted(missing))}")
    # synth-dsp first: the others are built with it
    todo = sorted(named or found, key=lambda c: (c != "synth-dsp", c))
    def tested(crate, **env):
        # not with --release: the search is only in builds with debug assertions
        return not subprocess.run(["cargo", "test", "-q", "-p", crate, "--lib", "the_code_is"], cwd=ROOT, env={**os.environ, **env}).returncode

    for c in todo:
        # a test may ask whether one file fits before it writes the next, so it fails until that one is compiled in
        now, was = [p.read_text() for p in found[c]], None
        print(c, "written", flush=True)
        while not tested(c, WRITE="1") and now != was:
            now, was = [p.read_text() for p in found[c]], now
    for c in todo:
        print(c, "checked", flush=True)
        if not tested(c):
            sys.exit(f"{c}: failed")
    empty = [str(p.relative_to(ROOT)) for c in todo for p in found[c] if "mark: 0," in p.read_text()]
    if empty:
        sys.exit(f"no test named the_code_is… writes {', '.join(empty)}")


main()
