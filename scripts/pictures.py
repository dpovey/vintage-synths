#!/usr/bin/env python3
"""Photograph the panels for the documents and the app, offline, after scripts/check.sh has built the bundles.

  scripts/pictures.py [mono82 effects ...]     default: all of them

Each goes in demo/NAME.png at two pixels to a point. One named after a plug-in is made small too, in demo/small/, for the README's table and the
app's first page. One whose name ends in -insert is of the bundle's plug-in for a track. demo/app.png is the app's window, taken by hand with no MIDI keyboard connected, whose name would show.
"""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from sounds import sound

os.chdir(Path(__file__).resolve().parent.parent)
CHORD = "midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1".split()
VOICE = "feed demo/talk77-voice.wav midi 90 30 64 midi 90 37 64 midi 90 3c 64 midi 90 40 64 run 2.55".split()
BASS = "midi 90 24 64 run .9".split()
RUN = "midi 90 18 64 run 1.2".split()
SONG = "midi 90 3c 64 run 6.6".split()
TONE = "tone 440 .3 run .1".split()


def click(x, y):
    return ["click", str(x), str(y), "run", ".1"]


# name: the plug-in, a patch or None, and what is done before the shutter
PICTURES = {
    "mono82": ("mono82", "Rubber Bass", CHORD), "poly78": ("poly78", "Warm Pad", CHORD), "mono70": ("mono70", "Round Bass", CHORD),
    "poly82": ("poly82", "Hollow Choir", CHORD), "duo78": ("duo78", "Brass Pair", CHORD), "quad78": ("quad78", "Strings", CHORD),
    "octa80": ("octa80", "Strings and a Signal", [*CHORD, "midi", "90", "48", "64", "run", ".1"]), "mono78": ("mono78", "Late Arrival", CHORD),
    "mono78-insert": ("mono78", "Second Player", ["feed", sound("guitar"), "run", ".12"]), "twin77": ("twin77", "Lean In", CHORD),
    "twin77-memories": ("twin77", "Lean In", [*click(183, 276), *CHORD]), "digi83": ("digi83", "Tine Piano", CHORD),
    "digi83-editor": ("digi83", "Tine Piano", [*click(1288, 251), *CHORD]), "sample83": ("sample83", "Night Choir", [*click(989, 39), *CHORD, "run", ".6"]),
    "sample83-sounds": ("sample83", "Lumber Room", ["midi", "90", "24", "64", "run", ".2"]), "sample83-harmonics": ("sample83", "Tin Telescope", [*click(284, 39), *CHORD]),
    "sample83-composer": ("sample83", "Clockwork Tram", [*click(1130, 39), "tempo", "112", "play", "0", "run", "1.3"]), "hybrid87": ("hybrid87", "Struck and Sung", CHORD),
    "hybrid87-editor": ("hybrid87", "Struck and Sung", [*click(406, 137), *CHORD]), "bass81": ("bass81", "First Light", BASS),
    "drum79": ("drum79", "Plain Bread", RUN), "drum79-steps": ("drum79", "Slow Giant", [*click(620, 31), *RUN]),
    "drum80": ("drum80", "Night Bakery", RUN), "drum80-pattern": ("drum80", "Broken Lift", [*click(500, 31), *RUN]),
    "drumob80": ("drumob80", "Night Courier", RUN), "drumob80-pattern": ("drumob80", "Night Courier", [*click(1127, 668), *RUN]),
    "druml82": ("druml82", "Revolving Door", RUN), "druml82-pattern": ("druml82", "Revolving Door", [*click(1127, 668), *RUN]),
    "bass81-pattern": ("bass81", "Hot Wire", [*click(1069, 92), *BASS]), "table82": ("table82", "Long Dawn", CHORD),
    "table82-drawer": ("table82", "Long Dawn", [*CHORD, "run", "2", *click(1202, 238)]), "frankensynth26": ("frankensynth26", "Cheap Clock", CHORD),
    "grid71": ("grid71", "Vortex Swirl", "midi 90 3c 64 run 1.2".split()),
    "desk71": ("desk71", "Long Playing", SONG), "desk71-pins": ("desk71", "Long Playing", [*click(330, 19), *click(120, 497), *SONG]),
    "desk71-sequencer": ("desk71", "Long Playing", [*click(547, 19), *SONG]), "string74": ("string74", "Full Strings", CHORD),
    "wire75": ("wire75", "Coil Room", "midi 90 43 64 run 1.2".split()), "chorus82": ("chorus82", None, TONE), "ensemble74": ("ensemble74", None, TONE),
    "phase74": ("phase74", None, TONE), "talk77": ("talk77", "Broad Daylight", VOICE),
    "tape70": ("tape70", None, "tone 440 .3 set Key=2 run 6 set Reverse=1 set Key=1 run 1.5".split()),
    "effects": ("poly78", "Rule the World Pulse", ["set", "FX Compressor=1", "set", "FX Compressor Threshold=0.15", "set", "FX Echo=1", "set", "FX Echo Note=8", *CHORD, *click(878, 27)]),
}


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
    with ThreadPoolExecutor(6) as pool:
        for to in pool.map(take, sys.argv[1:] or PICTURES):
            print(to)
