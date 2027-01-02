#!/usr/bin/env python3
"""Photograph the panels for the documents and the app, offline, after scripts/check.sh has built the bundles.

  scripts/pictures.py [monor82 effects ...]     default: all of them

Each goes in demo/NAME.png at two pixels to a point. One named after a plug-in is made small too, in demo/small/, for the README's table and the
app's first page. One whose name ends in -insert is of the bundle's plug-in for a track. demo/app.png is the app's window, taken by hand with no MIDI keyboard connected, whose name would show. To take it with keyboards
connected, start the app under `sandbox-exec -p '(version 1)(allow default)(deny mach-lookup (global-name-regex #"^com.apple.midiserver"))'` with --muted --data FOLDER --size 1676 1017,
which has room for 32 synths on a screen of at least 1080 points high, and photograph its window with `screencapture -o -l NUMBER`.
demo/pedalboard.png is the pedalboard's, which takes it itself: --made-up --background --picture FILE --for 4.
"""
import json, os, shlex, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from cores import AT_ONCE
from sounds import sound

os.chdir(Path(__file__).resolve().parent.parent)
CHORD = "midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1".split()
VOICE = "feed demo/talke77-voice.wav midi 90 30 64 midi 90 37 64 midi 90 3c 64 midi 90 40 64 run 2.55".split()
BASS = "midi 90 24 64 run .9".split()
RUN = "midi 90 18 64 run 1.2".split()
SONG = "midi 90 3c 64 run 6.6".split()
TONE = "tone 440 .3 run .1".split()


# name: the plug-in, a patch or "", and what is done before the shutter, from plugins/ID/pictures.json. The words above stand for what they are here, and
# sound:guitar for a file of sounds.py
WORDS = {"CHORD": CHORD, "VOICE": VOICE, "BASS": BASS, "RUN": RUN, "SONG": SONG, "TONE": TONE}
PICTURES = {}
for f in sorted(Path("plugins").glob("*/pictures.json")):
    for name, (patch, todo) in json.loads(f.read_text()).items():
        done = [w for word in shlex.split(todo) for w in WORDS.get(word, [word])]
        PICTURES[name] = (f.parent.name, patch, [sound(w.partition(":")[2]) if w.startswith("sound:") else w for w in done])


def take(name):
    plugin, patch, todo = PICTURES[name]
    env = dict(line.split("=", 1) for line in Path("plugins", plugin, "bundle.env").read_text().split() if "=" in line)
    kind = {"effect": "aufx:", "vocoder": "aumf:"}.get(env.get("KIND"), "")
    load = ["ctl", json.dumps({"cmd": "patch", "name": patch}), "run", ".3"] if patch else []
    unit = f"aufx:{env['SECOND_SUBTYPE']}@1" if name.endswith("-insert") else kind + env["SUBTYPE"]
    away = ["away"] if "click" in todo else []   # or a label may come for what the mouse was left on
    to = f"demo/{name}.png"
    r = subprocess.run(["target/auhost", f"target/bundle/{env['NAME']}.component/Contents/MacOS/{env['NAME']}", unit, "open", *load, *todo, *away, "shot", to],
                       capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"{name}: {r.stdout}{r.stderr}")
    small(name)
    return to


def small(name):
    if Path("plugins", name).is_dir():
        Path("demo/small").mkdir(exist_ok=True)
        subprocess.run(["sips", "--resampleWidth", "480", f"demo/{name}.png", "--out", f"demo/small/{name}.png"], check=True, capture_output=True)


if __name__ == "__main__":
    with ThreadPoolExecutor(AT_ONCE) as pool:
        for to in pool.map(take, sys.argv[1:] or PICTURES):
            print(to)
