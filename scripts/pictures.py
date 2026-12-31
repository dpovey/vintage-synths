#!/usr/bin/env python3
"""Photograph the panels for the documents and the app, offline, after scripts/check.sh has built the bundles.

  scripts/pictures.py [monor82 effects ...]     default: all of them

Each goes in demo/NAME.png at two pixels to a point. One named after a plug-in is made small too, in demo/small/, for the README's table and the
app's first page. One whose name ends in -insert is of the bundle's plug-in for a track. demo/app.png is the app's window, taken by hand with no MIDI keyboard connected, whose name would show.
"""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from sounds import sound

os.chdir(Path(__file__).resolve().parent.parent)
CHORD = "midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1".split()
VOICE = "feed demo/talke77-voice.wav midi 90 30 64 midi 90 37 64 midi 90 3c 64 midi 90 40 64 run 2.55".split()
BASS = "midi 90 24 64 run .9".split()
RUN = "midi 90 18 64 run 1.2".split()
SONG = "midi 90 3c 64 run 6.6".split()
TONE = "tone 440 .3 run .1".split()


def click(x, y):
    return ["click", str(x), str(y), "run", ".1"]


# name: the plug-in, a patch or None, and what is done before the shutter
PICTURES = {
    "monor82": ("monor82", "Rubber Bass", CHORD), "polys78": ("polys78", "Warm Pad", CHORD), "monom70": ("monom70", "Round Bass", CHORD),
    "polyr82": ("polyr82", "Hollow Choir", CHORD), "duoa78": ("duoa78", "Brass Pair", CHORD), "quadr78": ("quadr78", "Strings", CHORD),
    "octar81": ("octar81", "Brass Buttons", CHORD),
    "octaob80": ("octaob80", "Strings and a Signal", [*CHORD, "midi", "90", "48", "64", "run", ".1"]), "monok78": ("monok78", "Late Arrival", CHORD),
    "monok78-insert": ("monok78", "Second Player", ["feed", sound("guitar"), "run", ".12"]), "twiny77": ("twiny77", "Lean In", CHORD),
    "twiny77-memories": ("twiny77", "Lean In", [*click(183, 276), *CHORD]), "digiy83": ("digiy83", "Tine Piano", CHORD),
    "digiy83-editor": ("digiy83", "Tine Piano", [*click(1288, 251), *CHORD]), "digic84": ("digic84", "Slow Aurora", CHORD), "samplef83": ("samplef83", "Night Choir", [*click(989, 39), *CHORD, "run", ".6"]),
    "samplef83-sounds": ("samplef83", "Lumber Room", ["midi", "90", "24", "64", "run", ".2"]), "samplef83-harmonics": ("samplef83", "Tin Telescope", [*click(284, 39), *CHORD]),
    "samplef83-composer": ("samplef83", "Clockwork Tram", [*click(1130, 39), "tempo", "112", "play", "0", "run", "1.3"]), "hybridr87": ("hybridr87", "Struck and Sung", CHORD),
    "hybridr87-editor": ("hybridr87", "Struck and Sung", [*click(406, 137), *CHORD]), "bassr81": ("bassr81", "First Light", BASS),
    "drumk79": ("drumk79", "Plain Bread", RUN), "drumk79-steps": ("drumk79", "Slow Giant", [*click(620, 31), *RUN]),
    "drumr80": ("drumr80", "Night Bakery", RUN), "drumr80-pattern": ("drumr80", "Broken Lift", [*click(500, 31), *RUN]),
    "drumob80": ("drumob80", "Night Courier", RUN), "drumob80-pattern": ("drumob80", "Night Courier", [*click(1127, 668), *RUN]),
    "druml82": ("druml82", "Revolving Door", RUN), "druml82-pattern": ("druml82", "Revolving Door", [*click(1127, 668), *RUN]),
    "bassr81-pattern": ("bassr81", "Hot Wire", [*click(1069, 92), *BASS]), "tablep82": ("tablep82", "Long Dawn", CHORD),
    "tablep82-drawer": ("tablep82", "Long Dawn", [*CHORD, "run", "2", *click(1202, 238)]), "frankensynth26": ("frankensynth26", "Cheap Clock", CHORD),
    "gride71": ("gride71", "Vortex Swirl", "midi 90 3c 64 run 1.2".split()),
    "deske71": ("deske71", "Long Playing", SONG), "deske71-pins": ("deske71", "Long Playing", [*click(330, 19), *click(120, 497), *SONG]),
    "deske71-sequencer": ("deske71", "Long Playing", [*click(547, 19), *SONG]), "stringa74": ("stringa74", "Full Strings", CHORD),
    "wireom75": ("wireom75", "Coil Room", "midi 90 43 64 run 1.2".split()), "chorusr82": ("chorusr82", None, TONE), "ensemblea74": ("ensemblea74", None, TONE),
    "phasecm74": ("phasecm74", None, TONE), "phasese68": ("phasese68", None, TONE), "drivepc79": ("drivepc79", None, TONE), "wahdu82": ("wahdu82", None, ["set", "Pedal=.7", *TONE]), "talke77": ("talke77", "Broad Daylight", VOICE),
    "talke76": ("talke76", "Plain Answer", VOICE),
    "tape70": ("tape70", None, "tone 440 .3 set Key=2 run 6 set Reverse=1 set Key=1 run 1.5".split()),
    "pitchev75": ("pitchev75", None, ["set", "Left Added Delay=12", "set", "Right Added Delay=8", "set", "Right Fine Delay=0.6666667", "set", "Left Manual Pitch=0.4321", "set", "Right Manual Pitch=0.6134",
        "set", "Left Feedback=0.7636", "set", "Right Feedback=0.8", "set", "Sound=1", "set", "Dry=0.6", "set", "Wet=1", *TONE]),
    "effects": ("polys78", "Rule the World Pulse", ["set", "FX Compressor=1", "set", "FX Compressor Threshold=0.15", "set", "FX Echo=1", "set", "FX Echo Note=8", *CHORD, *click(878, 27)]),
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
