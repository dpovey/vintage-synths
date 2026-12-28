#!/usr/bin/env python3
"""Render patches playing their demo phrase, offline, after scripts/check.sh has built the bundles.

  scripts/demo.py OUT_DIR [patches/poly78/songs/*.json ...]     default: every patch that has a "demo"

A vocoder hears demo/talk77-voice.wav, from its start. The patch is loaded from its file through the control socket, so a file can be tried before it is built in.
"""
import json, os, runpy, subprocess, sys
from pathlib import Path

os.chdir(Path(__file__).resolve().parent.parent)
events = runpy.run_path("scripts/synth")["events"]
out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
for f in map(Path, sys.argv[2:] or sorted(Path("patches").glob("*/*/*.json"))):
    p = json.loads(f.read_text())
    if "demo" not in p:
        continue
    env = dict(l.split("=", 1) for l in Path("plugins", f.parts[-3], "bundle.env").read_text().split() if "=" in l)
    todo = ["run", ".1", "ctl", json.dumps({"cmd": "patch", **{k: p[k] for k in ("name", "values", "cables", "sequence") if k in p}})]
    if env.get("KIND") == "vocoder":
        env["SUBTYPE"] = "aumf:" + env["SUBTYPE"]
        todo += ["feed", "demo/talk77-voice.wav"]
    for wait, on, off, press in events(p["demo"]):
        if wait:
            todo += ["run", str(wait)]
        for n, v in on:
            todo += ["midi", "90", f"{n:x}", f"{96 if v is None else v:x}"]
        for n in off:
            todo += ["midi", "80", f"{n:x}", "0"]
        for n, v in press:
            todo += ["midi", "A0", f"{n:x}", f"{v:x}"]
    wav = out / f"{f.stem}.wav"
    todo += ["run", "1.5", "wav", str(wav)]
    r = subprocess.run(["target/auhost", f"target/bundle/{env['NAME']}.component/Contents/MacOS/{env['NAME']}", env["SUBTYPE"], *todo],
                       capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"{f}: {r.stderr}")
    print(wav)
