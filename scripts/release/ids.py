#!/usr/bin/env python3
"""Saved projects find a synth and its settings by their IDs, so a release must have every ID that the last one had.

  scripts/release/ids.py NEW.txt           compares with scripts/release/ids.txt, the last release's list; fails if one has gone
  scripts/release/ids.py NEW.txt --keep    after a release: makes NEW.txt that list

check-mac.sh makes NEW.txt. Each line is a plug-in, a kind (au, clap, vst3, parameter), the ID and, for a parameter, its name, which may change.
"""
import sys
from pathlib import Path

new, last = Path(sys.argv[1]), Path(__file__).with_name("ids.txt")


def ids(path):
    # names of plug-ins may have spaces: the kind is the first word that is one
    out = {}
    for line in path.read_text().splitlines():
        words = line.split()
        at = next(i for i, w in enumerate(words) if i and w in ("au", "clap", "vst3", "parameter"))
        size = 3 if words[at] == "au" else 1
        out[" ".join(words[:at + 1 + size])] = line
    return out


now = ids(new)
if "--keep" in sys.argv[2:]:
    last.write_text(new.read_text())
    print(f"kept {len(now)} IDs in {last.name}")
elif not last.exists():
    print(f"ok   {len(now)} IDs; no release to compare them with yet")
else:
    gone = [line for key, line in ids(last).items() if key not in now]
    print("\n".join(f"FAIL gone since the last release: {line}" for line in gone) or f"ok   {len(now)} IDs, with all of the last release's")
    sys.exit(bool(gone))
