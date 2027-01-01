#!/usr/bin/env python3
"""Keeps what every parameter of a release means, for the next release to be compared with: scripts/release/parameters.txt.

  scripts/parameters.sh NEW.txt $(ls plugins)     lists the parameters as they are now
  scripts/release/parameters.py NEW.txt           at a release, after ids.py --keep: makes that the list, and empties the list of changes

Each plug-in's tests compare its parameters with the list (crates/synth-plugin/src/released.rs has the rules). It is a line of JSON for each
scale (unit, steps, and the value and text at 41 places of a parameter's travel), and one for each plug-in: its CLAP ID, and the default and the
number of the scale of each parameter.
"""
import ast
import json
import re
import sys
from pathlib import Path

LINE = re.compile(r'PARAMETER (.+?) \d+ (\S+) "(?:[^"\\]|\\.)*" ("(?:[^"\\]|\\.)*") ("(?:[^"\\]|\\.)*") steps (\S+) default (\S+) (\[.*\])$')


def rust(text):
    """Strings and numbers as Rust's {:?} writes them."""
    return ast.literal_eval(re.sub(r"\\u\{([0-9a-f]+)\}", lambda m: f"\\U{int(m[1], 16):08x}", text))


def main(new):
    here = Path(__file__).parent
    clap = {name: which for name, _, which in (re.split(r" (clap) ", line) for line in (here / "ids.txt").read_text().splitlines() if " clap " in line)}
    scales, plugins = {}, {}
    for line in new.read_text().splitlines():
        m = LINE.match(line) or sys.exit(f"FAIL not a parameter: {line[:120]}")
        plugin, name, _, unit, steps, default, places = m.groups()
        steps = int(steps[5:-1]) if steps != "None" else None
        scale = json.dumps([rust(unit), steps, rust(places)], ensure_ascii=False, separators=(",", ":"))
        its = plugins.setdefault(clap[plugin], {})
        if name in its:
            sys.exit(f"FAIL {plugin} has {name} twice")
        its[name] = [float(default), scales.setdefault(scale, len(scales))]
    if lost := sorted(set(clap.values()) - set(plugins)):
        sys.exit(f"FAIL {new} lacks {' '.join(lost)}, which ids.txt has")
    rows = [*scales, *(json.dumps([k, v], separators=(",", ":")) for k, v in sorted(plugins.items()))]
    (here / "parameters.txt").write_text("\n".join(rows) + "\n")
    changed = here / "parameters-changed.txt"
    changed.write_text("".join(line + "\n" for line in changed.read_text().splitlines() if line.startswith("#")))
    print(f"kept {sum(map(len, plugins.values()))} parameters of {len(plugins)} plug-ins, with {len(scales)} scales")


if __name__ == "__main__":
    main(Path(sys.argv[1])) if len(sys.argv) == 2 else sys.exit(__doc__)
