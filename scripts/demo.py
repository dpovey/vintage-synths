#!/usr/bin/env python3
"""Render patches playing their demo phrase, offline, after scripts/check.sh has built the bundles.

  scripts/demo.py OUT_DIR [patches/polys78/songs/*.json ...]     a WAV of each, polys78-warm-pad.wav and so on; default: every patch
  scripts/demo.py --reel [polys78 ...]                           demo/polys78-presets.m4a, all its patches in turn; default: every synth

A reel has the house patches in the order of their file names, bank by bank where they are in folders, then the song patches. Everything in demo/ that is only for listening is AAC in
an .m4a file, made by macOS's afconvert: a browser and Quick Look play it, and git keeps every version ever added, at a tenth of a WAV's size.
A vocoder hears demo/talke77-voice.wav, from its start; a patch with "hears" plays to that sound from scripts/sounds.py. A patch is loaded from its file through the control socket, so a file can be tried before it is
built in.
"""
import json, os, subprocess, sys, tempfile, wave
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from cores import AT_ONCE
from render import render


def play(f, folder):
    p = json.loads(f.read_text())
    if "demo" not in p and "hears" not in p:
        return None
    to = Path(folder, f"{f.parts[-3]}-{f.stem}.wav")
    render(f.parts[-3], p, p.get("demo", ""), "run", 1.5, "wav", to)
    return to


def reel(synth):
    if not Path("patches", synth).is_dir():
        raise SystemExit(f"no synth {synth} in patches/")
    with tempfile.TemporaryDirectory() as d, wave.open(f"{d}/reel", "wb") as w:
        w.setparams((2, 2, 48000, 0, "NONE", ""))
        # bank by bank, as the list on the panel has them
        for f in sorted(Path("patches", synth).glob("*/*.json")):
            if one := play(f, d):
                w.writeframes(wave.open(str(one)).readframes(10**9))
        w.close()
        to = f"demo/{synth}-presets.m4a"
        subprocess.run(["afconvert", "-f", "m4af", "-d", "aac", "-b", "192000", f"{d}/reel", to], check=True)
    return to


reels = sys.argv[1:2] == ["--reel"]
given = sys.argv[2:] if reels else [Path(a).resolve() for a in sys.argv[2:]]
out = None if reels else Path(sys.argv[1]).resolve()
os.chdir(Path(__file__).resolve().parent.parent)
with ThreadPoolExecutor(AT_ONCE) as pool:
    if reels:
        done = pool.map(reel, given or sorted(d.name for d in Path("patches").iterdir() if d.is_dir()))
    else:
        out.mkdir(parents=True, exist_ok=True)
        done = pool.map(lambda f: play(f, out), given or sorted(Path("patches").glob("*/*/*.json")))
    for to in filter(None, done):
        print(to)
