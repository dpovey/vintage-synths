"""Plays patches into the built plug-ins, offline. Used by demo.py, same_sound.py and levels.py; run from the repository's root."""
import json, runpy, subprocess, wave
from pathlib import Path

from sounds import sound

events = runpy.run_path(str(Path(__file__).with_name("synth")))["events"]
CHORD = "45:1:0 57+60+64+69:1:.3 72:.5"


def render(folder, patch, phrase, *end, bundles=Path("target/bundle"), host="target/auhost", settle=0):
    """Loads `patch`, a patch file's contents, or None for the synth as it opens; plays `phrase`; then does the host's actions in `end`.
    A vocoder hears demo/talke77-voice.wav from its start. A patch with "hears" plays
    in the plug-in that goes on a track, to that sound in place of the phrase. One with "tempo" has the song play along, from its start.
    A synth's knobs glide to the patch, so its first note starts before they are there; `settle` seconds are waited first where that matters."""
    env = dict(l.split("=", 1) for l in Path("plugins", folder, "bundle.env").read_text().split() if "=" in l)
    todo = ["run", ".1"]
    if patch is not None:
        todo += ["ctl", json.dumps({"cmd": "patch", **{k: patch[k] for k in ("name", "values", "cables", "sequence", "sounds") if patch.get(k) is not None}})]
    if settle:
        todo += ["run", str(settle)]
    if env.get("KIND") == "vocoder":
        env["SUBTYPE"] = "aumf:" + env["SUBTYPE"]
        todo += ["feed", "demo/talke77-voice.wav"]
    elif hears := (patch or {}).get("hears"):
        env["SUBTYPE"] = f"aufx:{env['SECOND_SUBTYPE']}@1"
        file, phrase = sound(hears), ""
        with wave.open(file) as w:
            todo += ["feed", file, "run", str(w.getnframes() / w.getframerate())]
    if tempo := (patch or {}).get("tempo"):
        todo += ["tempo", str(tempo), "play", "0"]
    for wait, on, off, press in events(phrase):
        todo += ["run", str(wait)] if wait else []
        for n, v in on:
            todo += ["midi", "90", f"{n:x}", f"{96 if v is None else v:x}"]
        for n in off:
            todo += ["midi", "80", f"{n:x}", "0"]
        for n, v in press:
            todo += ["midi", "A0", f"{n:x}", f"{v:x}"]
    dylib = bundles / f"{env['NAME']}.component/Contents/MacOS/{env['NAME']}"
    r = subprocess.run([str(host), str(dylib), env["SUBTYPE"], *todo, *map(str, end)], capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"{folder} {patch and patch['name']}: {r.stderr}")
    return r.stdout
