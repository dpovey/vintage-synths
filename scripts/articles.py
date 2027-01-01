#!/usr/bin/env python3
"""Remembers which checks of which article have passed, for the job `learn` of scripts/check.sh: with the same files and programs they would only say so again.

  scripts/articles.py asks bassr81 figures   ends well, and says so, if this check has passed with everything as it is now
  scripts/articles.py keep bassr81 figures   after a pass: remembers it, unless something has changed since `asks`

"Everything" is every file of the article, of learn/engine and learn/checks, and of another article that these take something from; learn/build.mjs; the job in
check.sh; node, ngspice with its start files, and the kind of computer. One other byte in any of them, and the check runs.

SYNTH_AGAIN=1 always runs them. The passes are in the user's folder for such things, so that all worktrees share them, or in the folder SYNTH_PASSES.
"""
import hashlib, json, os, platform, re, shutil, subprocess, sys, time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEARN = ROOT / "learn"
HOME = Path.home() / ("Library/Caches" if sys.platform == "darwin" else ".cache") / "vintage-synths/passes"
PASSES = Path(os.environ.get("SYNTH_PASSES") or HOME)
KEEP = 60 * 86400   # seconds


def files(name):
    """All that this article's checks read; or none, if one of them reaches out of learn/."""
    everyone = {p.parent.relative_to(LEARN).as_posix() for p in LEARN.glob("**/article.html")}
    folders, todo, found = set(), {name, "engine", "checks"}, {LEARN / "build.mjs"}
    while todo:
        folders.add(folder := todo.pop())
        for f in sorted((LEARN / folder).rglob("*")):
            # the guide's pages lie in a folder that has files of its own
            if f.is_file() and f.name != ".DS_Store":
                found.add(f)
                if f.suffix in (".js", ".mjs"):
                    text = f.read_text()
                    if f.parent != LEARN / "checks" and re.search(r"""['"`]\.\./\.\./""", text) and "guide/" not in folder:
                        return None
                    # the guide's own check is in learn/checks and looks into many articles, for the guide alone
                    if f != LEARN / "checks/guide.mjs":
                        todo |= {a for a in everyone if re.search(rf"""\.\./{re.escape(a)}/""", text)} - folders
    return sorted(found)


def programs():
    """What runs the checks, by its content where a new build can have the old version's number."""
    node, ngspice = shutil.which("node"), shutil.which("ngspice")
    said = [platform.system(), platform.machine(), os.environ.get("NODE_OPTIONS", ""), subprocess.run([node, "-p", "JSON.stringify(process.versions)"], check=True, capture_output=True, text=True).stdout]
    if ngspice:
        real = Path(ngspice).resolve()
        for f in real, *sorted(real.parent.parent.glob("share/ngspice/scripts/*init*")), Path.home() / ".spiceinit", ROOT / ".spiceinit":
            said.append(hashlib.sha256(f.read_bytes()).hexdigest() if f.is_file() else "none")
    return said


def key(name, kind):
    if (some := files(name)) is None:
        return None
    check = (ROOT / "scripts/check.sh").read_text()
    job = re.findall(r"^(?:learn|about)\(\) \{\n.*?^\}", check, re.M | re.S)
    assert len(job) == 2
    h = hashlib.sha256(json.dumps([name, kind, programs(), job, Path(__file__).read_text()]).encode())
    for f in some:
        what = f.read_bytes()
        h.update(f"\0{f.relative_to(ROOT)}\0{len(what)}\0".encode() + what)
    return h.hexdigest()


def main(what, name, kind):
    now, asked = key(name, kind), ROOT / f"target/check/jobs/{name.replace('/', '-')}-{kind}.key"
    if what == "asks":
        asked.parent.mkdir(parents=True, exist_ok=True)
        asked.write_text(now or "")
        if now and not os.environ.get("SYNTH_AGAIN") and (PASSES / now).is_file():
            print(f"skip {name}: {kind}: it passed on {json.loads((PASSES / now).read_text())['when']} with exactly these files and programs ({now[:12]})")
            return True
        return False
    if now and asked.read_text() == now:
        PASSES.mkdir(parents=True, exist_ok=True)
        for old in PASSES.iterdir():
            if time.time() - old.stat().st_mtime > KEEP:
                old.unlink(missing_ok=True)
        part = PASSES / f".{now}.{os.getpid()}"
        part.write_text(json.dumps({"when": time.strftime("%Y-%m-%d"), "article": name, "check": kind}))
        part.rename(PASSES / now)
    return True


if __name__ == "__main__":
    if len(sys.argv) != 4 or sys.argv[1] not in ("asks", "keep"):
        sys.exit(__doc__)
    sys.exit(not main(*sys.argv[1:]))
