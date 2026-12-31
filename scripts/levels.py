#!/usr/bin/env python3
"""How loud is every patch? Renders each with its demo phrase, or a chord, offline, after scripts/check.sh has built the bundles.

  scripts/levels.py OUT.tsv [patches/polys78/house/*.json ...]     default: every patch

Writes a line for each patch: synth, bank, name, volume (blank: the synth's default), integrated loudness in LUFS and true peak in dBTP, then the
highest sample in dBFS for eight notes struck together as hard as they go; for a patch that an outside sound plays, blank. The first line for each synth is "init", the synth as it opens.
Needs ffmpeg, which measures the first two. Fails if a true peak is over 0.
"""
import array, json, math, os, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from cores import AT_ONCE
from render import CHORD, render

out, files = Path(sys.argv[1]).resolve(), [Path(a).resolve() for a in sys.argv[2:]]
os.chdir(Path(__file__).resolve().parent.parent)


HARD = "+".join(f"{n}@127" for n in (45, 52, 57, 60, 64, 69, 72, 76)) + ":1.5"


def level(f):
    p, folder = (None, f.name) if f.is_dir() else (json.loads(f.read_text()), f.parts[-3])
    with tempfile.TemporaryDirectory() as d:
        raw = Path(d, "x")
        render(folder, p, (p or {}).get("demo", CHORD), "run", 1.5, "raw", raw)
        r = subprocess.run(["ffmpeg", "-nostats", "-f", "f32le", "-ar", "48000", "-ac", "2", "-i", str(raw), "-af", "ebur128=peak=true", "-f", "null", "-"],
                           capture_output=True, text=True).stderr
        if not (p or {}).get("hears"):
            render(folder, p, HARD, "run", 0.5, "raw", raw)
        hard = max(map(abs, array.array("f", raw.read_bytes())))
    loud, peak = (float(re.findall(rf"^ *{k}: *(\S+) ", r, re.M)[-1]) for k in ("I", "Peak"))
    hard = "" if (p or {}).get("hears") else round(20 * math.log10(hard + 1e-9), 1)
    return (folder, "", "init", "", loud, peak, hard) if p is None else (folder, f.parts[-2], p["name"], p["values"].get("volume", ""), loud, peak, hard)


with ThreadPoolExecutor(AT_ONCE) as pool:
    rows = list(pool.map(level, files or [*sorted(d for d in Path("patches").iterdir() if d.is_dir()), *sorted(Path("patches").glob("*/*/*.json"))]))
out.write_text("synth\tbank\tpatch\tvolume\tLUFS\tdBTP\thard\n" + "".join("\t".join(map(str, r)) + "\n" for r in rows))
loud = [r for r in rows if r[5] > 0]
print(f"{len(rows)} sounds, {len(loud)} above full scale, {sum(r[6] != "" and r[6] > 0 for r in rows)} with the eight hard notes", *(f"{r[0]} {r[2]} {r[5]}" for r in loud), sep="\n  ")
sys.exit(bool(loud))
