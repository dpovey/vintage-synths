#!/usr/bin/env python3
"""Render patches playing their demo phrase, offline, after scripts/check.sh has built the bundles.

  scripts/demo.py OUT_DIR [patches/poly78/songs/*.json ...]     default: every patch that has a "demo"

A vocoder hears demo/talk77-voice.wav, from its start. The patch is loaded from its file through the control socket, so a file can be tried before it is built in.
"""
import json, os, sys
from pathlib import Path

from render import render

files = [Path(a).resolve() for a in sys.argv[2:]]
out = Path(sys.argv[1]).resolve()
os.chdir(Path(__file__).resolve().parent.parent)
out.mkdir(parents=True, exist_ok=True)
for f in files or sorted(Path("patches").glob("*/*/*.json")):
    p = json.loads(f.read_text())
    if "demo" in p:
        wav = out / f"{f.stem}.wav"
        render(f.parts[-3], p, p["demo"], "run", 1.5, "wav", wav)
        print(wav)
