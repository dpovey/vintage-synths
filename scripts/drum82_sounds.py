#!/usr/bin/env python3
"""Put Drum-82's sounds in from the project that makes them, with their sources and licences.

  scripts/drum82_sounds.py FREE_DRUM_SAMPLES [kick two/kick ...]     default: all of them

It copies the files and writes their rows in plugins/drum82/SOURCES.md anew. A sound's loudness may change with it: scripts/levels.py measures the patches,
and the starting levels are in plugins/drum82/src/lib.rs.
"""
import re, shutil, sys
from pathlib import Path

ONE = ("kick snare hat-closed hat-accent hat-open tom-high tom-mid tom-low crash ride clap rimshot tambourine shaker cowbell conga-high conga-low clave-high clave-low timbale").split()
TWO = "kick snare snare-2 sidestick hat crash ride clap cabasa tambourine cowbell tom conga-high conga-low".split()
# files that several drums of machine 2 share have the name of one of them there
THERE = {"hat": "hat-open", "tom": "tom-high"}

made, here = Path(sys.argv[1]), Path(__file__).resolve().parent.parent / "plugins/drum82"
every = [*ONE, *(f"two/{n}" for n in TWO)]
wanted = sys.argv[2:] or every
if unknown := set(wanted) - set(every):
    sys.exit(f"no such sound: {', '.join(sorted(unknown))}")

doc, line = here / "SOURCES.md", "|---|---|---|---|---|\n"
head, table = doc.read_text().split(line)
rows = {n: re.findall(rf"^\| `{n}` .*\n", table, re.M) for n in every}
copies = []
for name in wanted:
    second, n = name.startswith("two/"), name.removeprefix("two/")
    folder, there = (made / "linn", THERE.get(n, n)) if second else (made, n)
    listed = re.findall(rf"^\| `{there}\.wav` (\|.*)$", (folder / "dist/SOURCES.md").read_text(), re.M)
    if not listed:
        sys.exit(f"no source is given for {name}")
    if not (file := folder / "memory" / f"{there}.bin").is_file():
        sys.exit(f"there is no {file}")
    copies.append((file, here / "sounds" / f"{name}.bin"))
    rows[name] = [f"| `{name}` {r}\n" for r in listed]
# only now, so that a sound never stands beside the source of another
for file, to in copies:
    shutil.copyfile(file, to)
doc.write_text(head + line + "".join(r for n in every for r in rows[n]))
print(f"{len(wanted)} sounds put in, {sum(map(len, rows.values()))} sources listed")
