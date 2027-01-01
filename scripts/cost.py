#!/usr/bin/env python3
"""What every plug-in costs, in the millions of instructions, the cycles and the share of a core that a second of sound takes, offline.

  scripts/cost.py BUNDLES OUT.json [PLUGIN...]     BUNDLES as scripts/check.sh leaves them in target/bundle, and plug-ins by their folder
  scripts/cost.py --table OUT.json [BEFORE.json]   what was measured, as a table; with BEFORE, how much it changed

Four states:
  fresh    nothing has played yet
  after    eight keys, every drum or a guitar have played, and 12 s have passed since
  music    the patch's own phrase; for an effect, a guitar, and for a vocoder a voice with a chord
  most     eight keys held, or every sound of a drum machine eight times a second; for an effect, noise at full scale

Each plug-in is measured as it opens and with PATCHES of its patches, spread evenly over its list: 3, or as many as the environment says, or `all`.
The table gives the patch it opens with and the dearest patch. Instructions repeat to within half a percent whatever else runs. The share of a core is
the least of ROUNDS, and is only right on a quiet Mac.
"""
import json, os, random, re, runpy, struct, subprocess, sys, tempfile, wave
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROUNDS = int(os.environ.get("ROUNDS", 1))
JOBS = int(os.environ.get("JOBS") or os.environ.get("SYNTH_CORES", 4))
PATCHES = os.environ.get("PATCHES", "3")
CHORD = (45, 52, 57, 60, 64, 69, 72, 76)
STATES = ("fresh", "after", "music", "most")


def table(now, before=None):
    now, before = (json.loads(Path(f).read_text()) if f else {} for f in (now, before))
    print("| Plug-in | " + " | ".join(f"{s}" for s in STATES) + " | dearest: patch, music, most |\n|---|" + "---|" * 5)
    def cell(x, was):
        return f"{x[2]:.1f} % ({x[0]:.0f})" + (f", was {was[2]:.1f} % ({was[0]:.0f})" if was else "")
    for name, patches in sorted(now.items(), key=lambda kv: -kv[1]["init"]["after"][0]):
        init, old = patches["init"], before.get(name, {}).get("init", {})
        worst = max(patches, key=lambda p: patches[p]["most"][0])
        w = patches[worst]
        print(f"| {name} | " + " | ".join(cell(init[s], old.get(s)) for s in STATES) + f" | {worst}: {cell(w['music'], None)}, {cell(w['most'], None)} |")


if len(sys.argv) > 2 and sys.argv[1] == "--table":
    table(*sys.argv[2:4])
    sys.exit()
if len(sys.argv) < 3:
    sys.exit(__doc__)
bundles, out = (Path(a).resolve() for a in sys.argv[1:3])
os.chdir(Path(__file__).resolve().parent.parent)
events = runpy.run_path("scripts/synth")["events"]
only = sys.argv[3:] or sorted(p.parent.name for p in Path("plugins").glob("*/bundle.env"))


def noise(path):
    r = random.Random(1)
    with wave.open(path, "wb") as w:
        w.setparams((2, 2, 48000, 0, "NONE", ""))
        w.writeframes(b"".join(struct.pack("<2h", r.randrange(-32767, 32768), r.randrange(-32767, 32768)) for _ in range(48000 * 6)))


def play(phrase):
    todo = []
    for wait, on, off, press in events(phrase):
        if wait:
            todo += ["cost", str(wait)]
        for n, v in on:
            todo += ["midi", "90", f"{n:x}", f"{96 if v is None else v:x}"]
        for n in off:
            todo += ["midi", "80", f"{n:x}", "0"]
        for n, v in press:
            todo += ["midi", "A0", f"{n:x}", f"{v:x}"]
    return todo


def measured(job):
    folder, patch, loud = job
    env = dict(l.split("=", 1) for l in Path("plugins", folder, "bundle.env").read_text().split() if "=" in l)
    kind, unit = env.get("KIND"), env["SUBTYPE"]
    dylib = bundles / f"{env['NAME']}.component/Contents/MacOS/{env['NAME']}"
    start = ["run", ".1"]
    if patch:
        start += ["ctl", json.dumps({"cmd": "patch", **{k: patch[k] for k in ("name", "values", "cables", "sequence", "sounds") if patch.get(k) is not None}})]
    if tempo := (patch or {}).get("tempo"):
        start += ["tempo", str(tempo), "play", "0"]
    start += ["run", "1"]
    on = [a for k in CHORD for a in ("midi", "90", f"{k:x}", "60")]
    off = [a for k in CHORD for a in ("midi", "80", f"{k:x}", "0")]
    drums = folder.startswith("drum")
    if kind == "effect":
        unit = "aufx:" + unit
        music, most, let = ["feed", "demo/guitar-lead.wav", "cost", "6"], ["feed", loud, "cost", "4"], ["feed", "demo/guitar-lead.wav", "run", "9"]
    elif kind == "vocoder" or (patch or {}).get("hears"):
        unit = "aumf:" + unit if kind == "vocoder" else unit
        voice = ["feed", "demo/talke77-voice.wav"] if kind == "vocoder" else []
        music = [*voice, *on, "cost", "4"]
        most, let = [*on, *(["feed", loud] if voice else []), "cost", "4"], [*voice, *on, "run", "4", *off]
    elif drums:
        # every sound that has a key, eight times a second
        all_on = [a for k in range(35, 76) for a in ("midi", "90", f"{k:x}", "70")] + [a for k in range(35, 76) for a in ("midi", "80", f"{k:x}", "0")]
        music = play((patch or {}).get("demo", "24:7.22:.05"))
        most, let = (all_on + ["cost", ".125"]) * 32, all_on + ["run", "4"]
    else:
        music = play((patch or {}).get("demo", "45:1:0 57+60+64+69:1:.3 72:.5"))
        most, let = ["run", ".5", *on, "cost", "4"], ["run", ".5", *on, "run", "2", *off]
    states = {"fresh": ["cost", "4"], "after": [*let, "run", "12", "cost", "4"], "music": music, "most": most}
    got = {}
    for state, todo in states.items():
        rounds = []
        for _ in range(ROUNDS):
            r = subprocess.run(["target/auhost", str(dylib), unit, *start, *todo], capture_output=True, text=True)
            if r.returncode:
                sys.exit(f"{folder} {patch and patch['name']} {state}: {r.stderr}")
            costs = [[float(x) for x in m] for m in re.findall(r"^cost (\S+) (\S+) (\S+)$", r.stdout, re.M)]
            asked = [float(b) for a, b in zip(todo, todo[1:]) if a == "cost"]
            rounds.append([sum(c[i] * s for c, s in zip(costs, asked, strict=True)) / sum(asked) for i in range(3)])
        least = [min(r[i] for r in rounds) for i in range(3)]
        got[state] = [round(least[0], 2), round(least[1], 2), round(least[2] / 10, 3)]   # ms in a second to percent
    return folder, patch["name"] if patch else "init", got


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as d:
        loud = str(Path(d, "noise.wav"))
        noise(loud)
        jobs = []
        for f in only:
            all = [p for x in sorted(Path("patches", f).glob("*/*.json")) if not (p := json.loads(x.read_text())).get("hears")]
            n = len(all) if PATCHES == "all" else min(int(PATCHES), len(all))
            jobs += [(f, p, loud) for p in (None, *(all[i * len(all) // n] for i in range(n)))]
        have = json.loads(out.read_text()) if out.exists() else {}
        with ThreadPoolExecutor(JOBS) as pool:
            for folder, patch, got in pool.map(measured, jobs):
                have.setdefault(folder, {})[patch] = got
                out.write_text(json.dumps(have, indent=1))
    table(out)
