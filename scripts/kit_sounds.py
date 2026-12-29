#!/usr/bin/env python3
"""Put the sounds of Drum-Ob80 and Drum-L82 in from the project that makes them, with their sources and licences.

  scripts/kit_sounds.py FREE_DRUM_SAMPLES drumob80|druml82 [kick snare ...]     default: all of that one's

It copies the files and writes their rows in the plug-in's SOURCES.md anew. A sound's loudness may change with it: scripts/levels.py measures the patches,
and the starting levels are in the plug-in's src/lib.rs.
"""
import re, shutil, sys
from pathlib import Path

# the folder of each in that project, and its sounds
KITS = {
    "drumob80": (".", "kick snare hat-closed hat-accent hat-open tom-high tom-mid tom-low crash ride clap rimshot tambourine shaker cowbell conga-high conga-low clave-high clave-low timbale"),
    "druml82": ("linn", "kick snare snare-2 sidestick hat crash ride clap cabasa tambourine cowbell tom conga-high conga-low"),
}
# files that several drums of the LinnDrum share have the name of one of them there
THERE = {"hat": "hat-open", "tom": "tom-high"}

if len(sys.argv) < 3 or sys.argv[2] not in KITS:
    sys.exit(__doc__)
kit = sys.argv[2]
folder, every = Path(sys.argv[1], KITS[kit][0]), KITS[kit][1].split()
here = Path(__file__).resolve().parent.parent / "plugins" / kit
wanted = sys.argv[3:] or every
if unknown := set(wanted) - set(every):
    sys.exit(f"no such sound: {', '.join(sorted(unknown))}")

doc, line = here / "SOURCES.md", "|---|---|---|---|---|\n"
head, table = doc.read_text().split(line)
rows = {n: re.findall(rf"^\| `{n}` .*\n", table, re.M) for n in every}
copies = []
for name in wanted:
    there = THERE.get(name, name)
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
