#!/usr/bin/env python3
"""Does every patch still sound the same? Renders all of them, offline, and lists a digest of each.

  scripts/same_sound.py BUNDLES OUT.txt [PATCHES]     BUNDLES as scripts/check.sh leaves them in target/bundle; PATCHES: patches

Run it on the bundles from before a change and from after it, both with the patches from before, and `diff` the two lists. Each line is
the synth, the SHA-256 of its samples as floats, and the patch: the patch's demo phrase, or a chord. "init" is the synth as it opens.
"""
import hashlib, json, os, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from cores import AT_ONCE
from render import CHORD, render

given = [Path(a).resolve() for a in sys.argv[1:]]
os.chdir(Path(__file__).resolve().parent.parent)
bundles, out = given[:2]
patches = given[2] if len(given) > 2 else Path("patches")


def digest(job):
    folder, patch = job
    with tempfile.TemporaryDirectory() as d:
        raw = Path(d, "x")
        render(folder, patch, (patch or {}).get("demo", CHORD), "run", 1, "raw", raw, bundles=bundles)
        return f"{folder:9} {hashlib.sha256(raw.read_bytes()).hexdigest()[:20]} {patch['name'] if patch else 'init'}"


jobs = []
for folder in sorted(p for p in patches.iterdir() if p.is_dir()):
    jobs.append((folder.name, None))
    jobs += [(folder.name, json.loads(f.read_text())) for f in sorted(folder.glob("*/*.json"))]
with ThreadPoolExecutor(AT_ONCE) as pool:
    lines = list(pool.map(digest, jobs))
out.write_text("\n".join(lines) + "\n")
print(len(lines), "renders,", len({l.split()[1] for l in lines}), "different")
