#!/usr/bin/env python3
"""Did a change make a synth slower? Plays a chord offline in two builds, by turns, and compares what a second of it costs.

  scripts/cycles.py BEFORE AFTER SYNTH...     two folders of bundles like target/bundle, and synths by their folder in plugins/

Copy target/bundle aside before a change and build again after it. Loading is taken off. Instructions repeat to within half a percent whatever
else runs. Cycles are the time it takes: compare them on an idle Mac, to 1 or 2 %.
"""
import os, re, subprocess, sys
from pathlib import Path

if len(sys.argv) < 4:
    sys.exit(__doc__)
builds = [Path(a).resolve() for a in sys.argv[1:3]]
os.chdir(Path(__file__).resolve().parent.parent)
CHORD, SHORT, LONG, ROUNDS = (45, 52, 57, 60, 64, 69, 72, 76), .5, 12, 5


def cost(bundles, synth, seconds):
    env = dict(l.split("=", 1) for l in Path("plugins", synth, "bundle.env").read_text().split() if "=" in l)
    keys = [a for k in CHORD for a in ("midi", "90", f"{k:x}", "60")]
    dylib = bundles / f"{env['NAME']}.component/Contents/MacOS/{env['NAME']}"
    said = subprocess.run(["/usr/bin/time", "-l", "target/auhost", dylib, env["SUBTYPE"], "run", ".1", *keys, "run", str(seconds)], capture_output=True, text=True, check=True).stderr
    return [int(re.search(rf"(\d+)\s+{what}", said)[1]) for what in ("instructions retired", "cycles elapsed")]


for synth in sys.argv[3:]:
    runs = {}
    for turn in range(ROUNDS):
        for b in builds[::1 if turn % 2 else -1]:
            for seconds in (SHORT, LONG):
                runs.setdefault((b, seconds), []).append(cost(b, synth, seconds))
    least = {k: [min(r) for r in zip(*v)] for k, v in runs.items()}
    before, after = ([(long - short) / (LONG - SHORT) / 1e6 for long, short in zip(least[b, LONG], least[b, SHORT])] for b in builds)
    print(f"{synth:14}", *(f"  million {what} {a:7.1f} -> {b:7.1f} ({100 * (b / a - 1):+.1f} %)" for what, a, b in zip(("instructions", "cycles"), before, after)))
print("load", *(round(x) for x in os.getloadavg()), "on", os.cpu_count(), "cores")
