#!/usr/bin/env python3
"""The parts of scripts/check.sh that run side by side on GitHub's computers (.github/workflows/tests.yml), which computer each needs, and what is left for our Mac.

  scripts/parts.py                 the parts, and what is in each
  scripts/parts.py --set mac-1     what check.sh sets for a part (scripts/check.sh --part mac-1), or for what only our Mac can check (scripts/check.sh --mac)
  scripts/parts.py --matrix KIND   linux or mac: the parts with their computers, as GitHub's matrix wants them. With --intel, on Macs with Intel
  scripts/parts.py --makers        the parts that compile plug-ins and hand them over to `together` and `app-then`
  scripts/parts.py --system PART   the packages that Ubuntu lacks for it
  scripts/parts.py --key NAME      under which name GitHub keeps the libraries that a part compiled: all that decides how they are compiled is in it
  scripts/parts.py --trim          leaves only those libraries in target/, before GitHub keeps it
  scripts/parts.py --only-documents COMMIT   ends well if nothing but documents changed since then. Without cargo, and in doubt it doesn't

New plug-ins, crates, articles and jobs find their part by themselves; scripts/choose_tests.py fails if the parts and ours together leave anything out.
"""
import hashlib, json, os, platform, re, shutil, subprocess, sys, tomllib
from pathlib import Path

import choose
from choose import sh

# Parts for the plug-ins on Macs, and for the crates' tests on Linux. GitHub runs five Macs at a time for us, and twenty computers. So there are no more parts
# for Macs than five, or the last would wait for a whole other one: these, app, mac-tests, and `numbers` with `together` on one
MACS, LINUX = 2, 3
# Two others check plug-ins when they have done their own work. By how many seconds of processor time each is behind those that compile them
LATER = {"together": 190, "app-then": 410}
MAC, INTEL, X64, ARM = "macos-26", "macos-15-intel", "ubuntu-24.04", "ubuntu-24.04-arm"
# Jobs of check.sh that GitHub's computers can't do, and why. They run on our Mac with scripts/check.sh --mac
OURS = {}
# Crates whose tests need a Mac though they don't say so
MAC_TESTS = {"synth-samples": "a sound has to be made within 60 ms of processor time, and GitHub's Linux takes longer",
             "synth-host": "its window library compiles on Linux only together with the app's",
             "synth-pedalboard": "it is a program for a Mac, and its window library has no part for Linux chosen"}
# What a run on Macs with Intel leaves out: a part, or a crate. The run on Apple silicon has them
NOT_ON_INTEL = {"numbers": "some numbers of three articles come out different there. The guide, which is in this part too, has nothing of a plug-in", "synth-samples": MAC_TESTS["synth-samples"].replace("Linux takes", "Intel Macs take")}
KINDS = ["claims", "faults", "figures", "against_ngspice"]   # the checks of an article
# These give the last digits only on a Mac: C's mathematics is another on Linux
MAC_KINDS = ["claims"]
# Articles whose figures take so long that they are shared out over this many computers
SHARES = {}   # as {"drumr80": 3}
# A crate with so many tests that they are shared out too: over how many computers with ARM, and with x64
DSP, DSP_SHARES = "synth-dsp", {ARM: 2, X64: 3}   # GitHub gives us twenty computers at a time, Macs included: with more parts a long one may have to wait
# Seconds of processor time on GitHub, to share the work out evenly: of a crate's tests, and of a job. What isn't here is taken as small; a wrong number costs time, never a check
COST = {"frankensynth26": 313, "monok78": 119, "talke76": 86, "pitchev75": 82, "talke77": 66, "deske71": 64, "stringa74": 56, "drumk79": 55, "monoob74": 52, "drumk66": 50, "gride71": 44, "drumr78": 43, "drumr83": 36, "organh55": 35,
        "hybridr87": 32, "echor77": 22, "tablep82": 21, "plateet57": 17, "bassr81": 16, "twiny77": 14, "tape70": 13, "duoa78": 12, "wireom75": 11}
JOBS = {"samplef83": 150, "deske71": 148, "frankensynth26": 146, "monok78": 142, "hybridr87": 68, "talke76": 58, "monor82": 54, "octaob80": 52, "phasemu75": 50, "effects": 49, "bassr81": 49,
        "drumk79": 48, "druml82": 46, "drumr83": 45, "tablep82": 44, "talke77": 44, "twiny77": 43, "wireom75": 43, "drumob80": 42, "drumr80": 42, "drumr78": 40, "gride71": 37, "octar81": 36,
        "echor77": 35, "quadr78": 34, "monor82-midi": 34, "organh55": 33, "digiy83": 32, "duoa78": 22, "compad72": 21, "polyr82": 21, "monoob74": 20, "organvo66": 20, "drumk66": 20, "tape70": 19,
        "rotorle63": 18, "closing": 18, "stringa74": 17, "drivepc79": 17, "monom70": 17, "pitchev75": 15, "echoeh78": 14, "filterma74": 13, "plateet57": 13, "driveib79": 11, "phasese68": 10}


def spread(things, bins, cost):
    """The dearest first, each to the bin that has least. `bins`: what each has already."""
    out = [[] for _ in bins]
    for t in sorted(things, key=lambda t: (-cost(t), t)):
        min(zip(bins, out), key=lambda b: b[0] + sum(map(cost, b[1])))[1].append(t)
    return out


def needs_a_mac(folder):
    """Whether some of a crate's tests are only there on a Mac."""
    files = [*Path(folder).glob("src/**/*.rs"), *Path(folder).glob("tests/**/*.rs")]
    return any(re.search(r'#!\[cfg\(target_os = "macos"\)\]|#\[cfg\(target_os = "macos"\)\]\s*#\[test\]|#\[test\]\s*#\[cfg\(target_os = "macos"\)\]', f.read_text()) for f in files)


def solves(folder):
    """Whether a crate calls the circuits' solver, whose sums are others on ARM than on Intel and Windows (`plus` in synth-dsp): then it is tested on both."""
    return any(re.search(r"\bsolver\b", f.read_text()) for f in Path(folder).glob("src/**/*.rs"))


def crates():
    """Every crate of the workspace, with its folder."""
    t = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]
    folders = [f for m in t["members"] for f in sorted(Path().glob(m)) if (f / "Cargo.toml").exists()]
    return {tomllib.loads((f / "Cargo.toml").read_text())["package"]["name"]: f for f in folders}


def parts():
    """Each part as {what check.sh calls it: its value}. `first` is what is compiled or read at the start, `chosen` are the jobs, `on` its computer."""
    jobs, all_crates = choose.Jobs(), crates()
    articles = sorted(f.parent.name for f in Path("learn").glob("*/article.html"))
    mac_tests = {c for c, f in all_crates.items() if needs_a_mac(f)} | set(MAC_TESTS)
    empty = dict(first=[], P=[], crates=[], chosen=[], app=0, board=0, whole=0, hosts=0, share="", articles=articles, kinds=KINDS)
    out = {"documents": empty | dict(on=X64, first=["documents"], chosen=["site", "parts", "tools"])}
    for i, some in enumerate(spread(set(all_crates) - mac_tests - {DSP}, [0] * LINUX, lambda c: COST.get(c, 5))):
        out[f"tests-{i + 1}"] = empty | dict(on=ARM, first=["compile_tests"], crates=sorted(some), chosen=["units", "reads"])
    out["tests-x64"] = empty | dict(on=X64, first=["compile_tests"], crates=sorted(c for c in set(all_crates) - mac_tests - {DSP} if solves(all_crates[c])), chosen=["units"])
    for on, n in DSP_SHARES.items():
        for i in range(n):
            out[f"tests-{'x64-' if on == X64 else ''}dsp-{i + 1}"] = empty | dict(on=on, first=["compile_tests"], crates=[DSP], share=f"{i + 1}/{n}", chosen=["units"])
    out["windows"] = empty | dict(on=X64, first=["compile_windows", "no_gpl"], P=jobs.plugins, app=1, board=1, whole=1)
    out["fxmatch"] = empty | dict(on=X64, chosen=["fxmatch"])
    for a in articles:
        n, kinds = SHARES.get(a, 0), [k for k in KINDS if k not in MAC_KINDS]
        out[f"learn-{a}"] = empty | dict(on=ARM, chosen=["learn"], articles=[a], kinds=[k for k in kinds if not n or k != "figures"])
        for i in range(n):
            out[f"learn-{a}-figures-{i + 1}"] = empty | dict(on=ARM, chosen=["learn"], articles=[a], kinds=[f"figures.{i + 1}of{n}"])
    out["app"] = empty | dict(on=MAC, first=["compile_plugins"], app=1, board=1, chosen=["app", "pedalboard"])
    out["mac-tests"] = empty | dict(on=MAC, first=["compile_tests"], crates=sorted(mac_tests), chosen=["units", "reads"])
    placed = {j for p in out.values() for j in p["chosen"]} | {"formats", "order", "panels", "guide"} | set(OURS)
    # The Macs that compile plug-ins hand them over at once, so that others can check some of them too
    shares = spread(set(jobs.body) - placed, [0] * MACS + [*LATER.values()], lambda j: JOBS.get(j, 5))
    shares, later = shares[:MACS], dict(zip(LATER, ([j for j in jobs.body if j in some] for some in shares[MACS:])))
    plays = [set().union(*(jobs.plays[j] for j in some)) for some in shares]
    for p in sorted(set(jobs.plugins) - set().union(*plays)):
        min(plays, key=len).add(p)
    for i, some in enumerate(shares):
        out[f"mac-{i + 1}"] = empty | dict(on=MAC, first=["compile_plugins"], P=sorted(plays[i]), hosts=1, chosen=["formats", *(j for j in jobs.body if j in some)])
    out["app-then"] = empty | dict(on=MAC, P=sorted(set().union(*(jobs.plays[j] for j in later["app-then"]))), hosts=1, chosen=later["app-then"])
    out["numbers"] = empty | dict(on=MAC, chosen=["learn", "guide"], kinds=MAC_KINDS)
    # a process with all the plug-ins in it, and the last release's list, want them all
    out["together"] = empty | dict(on=MAC, P=jobs.plugins, hosts=1, chosen=["order", "panels", *later["together"]])
    return out


def ours():
    """What GitHub can't do."""
    jobs = choose.Jobs()
    plays = set().union(*(jobs.plays.get(j, set()) for j in OURS))
    return dict(first=["compile_plugins"] if plays else [], P=sorted(plays), crates=[], chosen=list(OURS), app=int("app" in OURS), board=int("pedalboard" in OURS), whole=0, hosts=int(bool(plays)))


def settings(name):
    all_of_them = parts()
    if name == "ours":
        if not OURS:
            print("echo 'ok   nothing in check.sh needs our Mac: GitHub does all of it'; exit 0")
            return
        left, some = "left=('what GitHub checks')", ours()
    elif name in all_of_them:
        left, some = f"left=('the other parts: {' '.join(p for p in all_of_them if p != name)}')", all_of_them[name]
    else:
        sys.exit(f"{name} is no part: {' '.join(all_of_them)}")
    if name != "ours" and (platform.system(), platform.machine()) == ("Darwin", "x86_64") and set(some["crates"]) & set(NOT_ON_INTEL):
        some = some | dict(crates=[c for c in some["crates"] if c not in NOT_ON_INTEL])
        left = f"{left[:-1]} {' '.join(repr(f'{c}: {NOT_ON_INTEL[c]}') for c in NOT_ON_INTEL if c in all_of_them[name]['crates'])})"
    lists = " ".join(f"{k}=({' '.join(v)})" if isinstance(v, list) else f"{k}={v}" for k, v in some.items() if k != "on")
    print(f"part=1 some={'' if name == 'together' else '--some'} {lists} {left}")


def matrix(kind, intel):
    """`documents` has a job of its own in the workflow, `numbers` shares one with `together`, and `app-then` follows `app`."""
    some = {n: p["on"] for n, p in parts().items() if not (intel and n in NOT_ON_INTEL) and n not in ("documents", "numbers", "together", "app-then") and (p["on"] == MAC) == (kind == "mac")}
    print(json.dumps([{"part": n, "on": INTEL if intel and on == MAC else on} for n, on in some.items()]))


# what each kind of part needs on GitHub's Linux, beyond what is there
PANELS = "libx11-xcb-dev libxcb1-dev libxcb-dri2-0-dev libxcb-icccm4-dev libxcursor-dev libxkbcommon-dev libxkbcommon-x11-dev libgl1-mesa-dev libasound2-dev pkg-config"
# ngspice comes from Homebrew, as on the Mac: Ubuntu's older one reads x**3 as |x|**3
SYSTEM = {"tests": PANELS}


def key(name):
    lock = [p for p in tomllib.loads(Path("Cargo.lock").read_text())["package"] if "source" in p]
    cargo = tomllib.loads(Path("Cargo.toml").read_text())
    what = [lock, cargo.get("profile"), cargo.get("patch"), cargo["workspace"]["dependencies"], Path(".cargo/config.toml").read_text(), sh("git", "rev-parse", "HEAD:vendor"), sh("rustc", "-vV"),
            {k: v for k, v in sorted(os.environ.items()) if k.startswith("CARGO_PROFILE")}]
    return f"{name}-{hashlib.sha256(repr(what).encode()).hexdigest()[:16]}"


def trim():
    """Leaves what cargo made of other people's crates and of vendor/. In its folders as they are since version 1.100: build/CRATE/HASH."""
    ours, kept = set(crates()), 0
    for profile in {f.parent.parent.parent.parent for f in Path("target").glob("**/build/*/*/fingerprint")}:
        for f in (profile / "build").iterdir():
            if f.name in ours:
                shutil.rmtree(f)
            else:
                kept += 1
        for f in profile.iterdir():
            if f.name in ("incremental", "examples", "deps"):
                shutil.rmtree(f)
            elif f.is_file() and not f.name.startswith(".cargo"):
                f.unlink()
    for f in Path("target").iterdir():
        if not any(f.glob("**/build/*/*/fingerprint")):
            shutil.rmtree(f) if f.is_dir() and not f.is_symlink() else f.unlink()
    if not kept:
        sys.exit("no libraries in target/: has cargo moved its files again?")
    print(f"{kept} libraries")


def only_documents(files):
    """A document that a test reads isn't only that, and what GitHub runs isn't either."""
    return bool(files) and all(re.fullmatch(choose.QUIET, f) and not f.startswith(".github/") and not any(re.fullmatch(r[0], f) for r in choose.READS) for f in files)


if __name__ == "__main__":
    match sys.argv[1:]:
        case []:
            for name, p in parts().items():
                print(f"{name} ({p['on']}): {', '.join(f'{k} {' '.join(v)}' for k, v in p.items() if isinstance(v, list) and v and ('learn' in p['chosen'] or k not in ('articles', 'kinds')))}")
        case ["--set", name]:
            settings(name)
        case ["--matrix", ("linux" | "mac") as kind, *intel]:
            matrix(kind, intel == ["--intel"])
        case ["--makers"]:
            print(*(f"mac-{i + 1}" for i in range(MACS)))
        case ["--system", part]:
            print("zsh", SYSTEM.get(part.split("-")[0], ""))
        case ["--key", name]:
            print(key(name))
        case ["--trim"]:
            trim()
        case ["--only-documents", base]:
            changed = [f for f in sh("git", "diff", "--name-only", "--no-renames", "-z", base, "HEAD").split("\0") if f]
            sys.exit(not only_documents(changed))
        case _:
            sys.exit(__doc__)
