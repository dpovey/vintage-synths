#!/usr/bin/env python3
"""Saved projects find a synth and its settings by their IDs, so a release must have every ID that the last one had.

  scripts/release/ids.py NEW.txt           compares with scripts/release/ids.txt, the last release's list; fails if one has gone
  scripts/release/ids.py NEW.txt --keep    after a release: makes NEW.txt that list

check-mac.sh makes NEW.txt. Each line is a plug-in, a kind (au, clap, vst3, parameter, order), the ID and, for a parameter, its name. Names may change.
"order" has an Audio Unit's code and then its parameters as a host lists them. New ones must come last: Logic knows a parameter by its place in
that list (notes/packaging.md). clap-wrapper lists them by number, which says nothing of their age. So the first new parameter needs its plug-in to
give the order: see CLAP_PLUGIN_AUV2_PARAM_ORDERING there.
"""
import sys
from pathlib import Path

# how many words the ID has
KINDS = {"au": 3, "clap": 1, "vst3": 1, "parameter": 1, "order": 1}


def ids(path):
    """What projects keep, each with its line; and the order of each Audio Unit's parameters."""
    kept, orders, clap = {}, {}, {}
    for line in path.read_text().splitlines():
        words = line.split()
        # names of plug-ins may have spaces: the kind is the first word that is one
        at = next(i for i, w in enumerate(words) if i and w in KINDS)
        name, kind = " ".join(words[:at]), words[at]
        what = " ".join(words[at + 1:at + 1 + KINDS[kind]])
        if kind == "order":
            orders[what] = words[at + 2:]
            continue
        if kind == "clap":
            clap[name] = what
        # a parameter belongs to its plug-in, whose name may change
        key = (kind, clap[name] if kind == "parameter" else "", what)
        if key in kept:
            sys.exit(f"FAIL the same ID twice: {kept[key]}, and {line}")
        kept[key] = line
    return kept, orders


def compare(now, before):
    gone = [f"FAIL gone since the last release: {line}" for key, line in before[0].items() if key not in now[0]]
    moved = []
    for unit, was in before[1].items():
        if unit not in now[1]:
            moved.append(f"FAIL the new list lacks the order of {unit}'s parameters")
        elif now[1][unit][:len(was)] != was:
            moved.append(f"FAIL the parameters of {unit} are not in the last release's order, with new ones after them")
    return gone + moved


def main(new, last, keep):
    now = ids(new)
    if keep:
        last.write_text(new.read_text())
        print(f"kept {len(now[0])} IDs in {last.name}")
    elif not last.exists():
        print(f"ok   {len(now[0])} IDs, none of them twice; no release to compare them with yet")
    elif bad := compare(now, ids(last)):
        sys.exit("\n".join(bad))
    else:
        print(f"ok   {len(now[0])} IDs, with all of the last release's")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(__file__).with_name("ids.txt"), "--keep" in sys.argv[2:])
