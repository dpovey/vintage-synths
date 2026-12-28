#!/usr/bin/env python3
"""Builds the workspace's tests and runs them, six at a time over all crates, those that took longest last time first. cargo runs one crate's
after the other's, and then waits for the slowest test of each.

  scripts/tests.py            all of them
  scripts/tests.py --build    only compiles them

Prints how many passed, or what failed.
"""
import json, os, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

os.chdir(Path(__file__).resolve().parent.parent)
jobs = [] if "jobserver" in os.environ.get("MAKEFLAGS", "") else ["-j", "6"]
r = subprocess.run(["cargo", "test", "-q", *jobs, "--no-run", "--workspace", "--message-format=json-render-diagnostics"], stdout=subprocess.PIPE, text=True)
if r.returncode:
    sys.exit(r.returncode)
if "--build" in sys.argv[1:]:
    sys.exit()
built = [json.loads(line) for line in r.stdout.splitlines() if line.startswith("{")]
# cargo runs each in its package's folder
programs = [(b["executable"], Path(b["manifest_path"]).parent) for b in built if b.get("executable") and b["profile"]["test"]]
docs = (("cargo", "test", "-q", *jobs, "--workspace", "--doc"), Path("."))


def tests(program):
    exe, folder = program
    names = lambda *more: {line[:-6] for line in subprocess.run([exe, "--list", *more], cwd=folder, check=True, capture_output=True, text=True).stdout.splitlines() if line.endswith(": test")}
    return [((exe, "--exact", name), folder) for name in sorted(names() - names("--ignored"))]


def run(job):
    start = time.time()
    return subprocess.run(job[0], cwd=job[1], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True), time.time() - start


def name(job):
    return f"{job[1].name} {job[0][-1]}"


times = Path("target/test-times.json")
took = json.loads(times.read_text()) if times.exists() else {}
with ThreadPoolExecutor(6) as pool:
    todo = [docs, *(t for some in pool.map(tests, programs) for t in some)]
    todo.sort(key=lambda job: -took.get(name(job), 1))
    ran = list(pool.map(run, todo))
times.write_text(json.dumps({name(job): round(t, 2) for job, (_, t) in zip(todo, ran)}))
passed = sum(int(line.split()[3]) for r, _ in ran for line in r.stdout.splitlines() if line.startswith("test result"))
# a test that no program knows by its name would pass without running
bad = [f"{name(job)}\n{r.stdout}" for job, (r, _) in zip(todo, ran) if r.returncode or job is not docs and " 1 passed" not in r.stdout]
print("\n".join(bad) if bad else f"{passed} tests passed")
sys.exit(bool(bad))
