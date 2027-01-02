#!/usr/bin/env python3
"""Builds the workspace's tests and runs them, six at a time over all crates (or SYNTH_CORES), those that took longest last time first. cargo runs one crate's
after the other's, and then waits for the slowest test of each.

  scripts/tests.py              all of them
  scripts/tests.py wahdu82      those of these crates
  scripts/tests.py --build ...  only compiles them
  scripts/tests.py --share=2/3 synth-dsp   the second of three shares of them, for three computers: each test is in one share

Prints how many passed, or what failed.
"""
import contextlib, json, os, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from cores import AT_ONCE

os.chdir(Path(__file__).resolve().parent.parent)
jobs = [] if "jobserver" in os.environ.get("MAKEFLAGS", "") else ["-j", str(AT_ONCE)]
crates = [a for a in sys.argv[1:] if not a.startswith("--")]
share, shares = next((map(int, a[8:].split("/")) for a in sys.argv[1:] if a.startswith("--share=")), (1, 1))
which = [w for c in crates for w in ("-p", c)] or ["--workspace"]
r = subprocess.run(["cargo", "test", "-q", *jobs, "--no-run", *which, "--message-format=json-render-diagnostics"], stdout=subprocess.PIPE, text=True)
if r.returncode:
    sys.exit(r.returncode)
if "--build" in sys.argv[1:]:
    sys.exit()
built = [json.loads(line) for line in r.stdout.splitlines() if line.startswith("{")]
# cargo runs each in its package's folder. In the same order on every computer, as two programs of a crate may have a test of the same name
built.sort(key=lambda b: (b["manifest_path"], b["target"]["kind"], b["target"]["name"]) if b.get("executable") else ("", [], ""))
programs = [(b["executable"], Path(b["manifest_path"]).parent) for b in built if b.get("executable") and b["profile"]["test"]]
if crates:   # cargo ends with an error if a crate it is told to test has no library with documents
    all_of_them = json.loads(subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], check=True, capture_output=True, text=True).stdout)["packages"]
    which = [w for p in all_of_them if p["name"] in crates and any(t["doctest"] for t in p["targets"]) for w in ("-p", p["name"])]
docs = (("cargo", "test", "-q", *jobs, *which, "--doc"), Path("."))


def tests(program):
    exe, folder = program
    names = lambda *more: {line[:-6] for line in subprocess.run([exe, "--list", *more], cwd=folder, check=True, capture_output=True, text=True).stdout.splitlines() if line.endswith(": test")}
    return [((exe, "--exact", name), folder) for name in sorted(names() - names("--ignored"))]


# where check.sh runs other work too, they share its turns
turns = os.open(os.environ["CHECK_TURNS"], os.O_RDWR) if "CHECK_TURNS" in os.environ else None


@contextlib.contextmanager
def turn():
    if turns is not None:
        os.read(turns, 1)
    try:
        yield
    finally:
        if turns is not None:
            os.write(turns, b"+")


def run(job):
    with turn():
        start = time.time()
        # each program runs one test, and cargo those of the documents one after the other
        r = subprocess.run(job[0], cwd=job[1], env=os.environ | {"RUST_TEST_THREADS": "1"}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        return r, time.time() - start


def name(job):
    return f"{job[1].name} {job[0][-1]}"


times = Path("target/test-times.json")
took = json.loads(times.read_text()) if times.exists() else {}
with ThreadPoolExecutor(AT_ONCE) as pool:
    # by name, so that every computer counts them alike; neighbours are often as long as each other, and go to different shares
    todo = sorted([docs][:len(which)] + [*(t for some in pool.map(tests, programs) for t in some)], key=lambda job: (job is not docs, name(job)))
    of_all, todo = len(todo), todo[share - 1::shares]
    todo.sort(key=lambda job: -took.get(name(job), 1))
    ran = list(pool.map(run, todo))
times.write_text(json.dumps(took | {name(job): round(t, 2) for job, (_, t) in zip(todo, ran)}))
passed = sum(int(line.split()[3]) for r, _ in ran for line in r.stdout.splitlines() if line.startswith("test result"))
# a test that no program knows by its name would pass without running
bad = [f"{name(job)}\n{r.stdout}" for job, (r, _) in zip(todo, ran) if r.returncode or job is not docs and " 1 passed" not in r.stdout]
print("\n".join(bad) if bad else f"{passed} tests passed{f' in share {share} of {shares}: {len(todo)} of {of_all} programs to run' if shares > 1 else ''}")
sys.exit(bool(bad))
