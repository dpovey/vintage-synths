#!/usr/bin/env python3
"""Does every patch still sound the same? Renders all of them, offline, and lists a digest of each.

  scripts/same_sound.py BUNDLES OUT.txt [PATCHES]     BUNDLES as scripts/check.sh leaves them in target/bundle; PATCHES: patches

Run it on the bundles from before a change and from after it, both with the patches from before, and `diff` the two lists. Each line is
the synth, the SHA-256 of its samples as floats, and the patch: the patch's demo phrase, or a chord. "init" is the synth as it opens.
"""
import hashlib, json, os, runpy, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

given = [Path(a).resolve() for a in sys.argv[1:]]
os.chdir(Path(__file__).resolve().parent.parent)
events = runpy.run_path("scripts/synth")["events"]
bundles, out = given[:2]
patches = given[2] if len(given) > 2 else Path("patches")
CHORD = "45:1:0 57+60+64+69:1:.3 72:.5"


def digest(job):
    folder, name, values, cables, phrase = job
    env = dict(l.split("=", 1) for l in Path("plugins", folder, "bundle.env").read_text().split() if "=" in l)
    todo = ["run", ".1"]
    if values is not None:
        todo += ["ctl", json.dumps({"cmd": "patch", "name": name, "values": values, **({"cables": cables} if cables else {})})]
    if env.get("KIND") == "vocoder":
        env["SUBTYPE"] = "aumf:" + env["SUBTYPE"]
        todo += ["feed", "demo/talk77-voice.wav"]
    for wait, on, off, press in events(phrase):
        todo += ["run", str(wait)] if wait else []
        for n, v in on:
            todo += ["midi", "90", f"{n:x}", f"{96 if v is None else v:x}"]
        for n in off:
            todo += ["midi", "80", f"{n:x}", "0"]
        for n, v in press:
            todo += ["midi", "A0", f"{n:x}", f"{v:x}"]
    with tempfile.TemporaryDirectory() as d:
        raw = Path(d, "x")
        dylib = bundles / f"{env['NAME']}.component/Contents/MacOS/{env['NAME']}"
        r = subprocess.run(["target/auhost", str(dylib), env["SUBTYPE"], *todo, "run", "1", "raw", str(raw)], capture_output=True, text=True)
        if r.returncode:
            sys.exit(f"{folder} {name}: {r.stderr}")
        return f"{folder:9} {hashlib.sha256(raw.read_bytes()).hexdigest()[:20]} {name}"


jobs = []
for folder in sorted(p for p in patches.iterdir() if p.is_dir()):
    jobs.append((folder.name, "init", None, None, CHORD))
    for f in sorted(folder.glob("*/*.json")):
        p = json.loads(f.read_text())
        jobs.append((folder.name, p["name"], p["values"], p.get("cables"), p.get("demo", CHORD)))
with ThreadPoolExecutor(6) as pool:
    lines = list(pool.map(digest, jobs))
out.write_text("\n".join(lines) + "\n")
print(len(lines), "renders,", len({l.split()[1] for l in lines}), "different")
