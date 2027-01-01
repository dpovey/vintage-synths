#!/usr/bin/env python3
"""Has GitHub tested what a merge would make now: the present main together with the present branch?

  scripts/tested.py BRANCH      of the pull request from this branch into main; without a name, of the branch that is checked out

Ends with 0 only if the pull request's newest run is of the branch as it is on GitHub, "Tests passed" is green, and the run had merged it with main as it is now.
If only documents changed, the run checked only those: then main as it is now must have a green run of its own.
Needs `gh`, signed in. It changes nothing.
"""
import json, subprocess, sys


def sh(*words):
    r = subprocess.run(words, capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"FAIL {' '.join(words[:3])}: {r.stderr.strip()}")
    return r.stdout.strip()


def judge(main, head, here, run, artifacts, main_passed):
    """Why this isn't tested, or None."""
    if here and here != head:
        return f"your {here[:10]} isn't what GitHub has, {head[:10]}: push it"
    if not run:
        return f"no run for {head[:10]}. If there is none in a minute, the branch has a conflict with main: merge main into it and push"
    if run["head_sha"] != head:
        return f"the newest run is of {run['head_sha'][:10]}, and the branch is at {head[:10]}"
    if run["status"] != "completed":
        return f"the run is still going: {run['html_url']}"
    if run["conclusion"] != "success":
        return f"the run ended with {run['conclusion']}: {run['html_url']}"
    if f"tested-{main}-{head}-documents" in artifacts:
        return None if main_passed else f"only its documents were checked, and main at {main[:10]} has no green run of its own yet: see to that first"
    if f"tested-{main}-{head}" not in artifacts:
        return f"main has moved to {main[:10]} since the run: merge main into the branch, push, and wait for the new run"


def main():
    if len(sys.argv) > 2 or sys.argv[1:] and sys.argv[1].startswith("-"):
        sys.exit(__doc__)
    branch = sys.argv[1] if sys.argv[1:] else sh("git", "branch", "--show-current")
    refs = dict(reversed(line.split("\t")) for line in sh("git", "ls-remote", "origin", "refs/heads/main", f"refs/heads/{branch}").splitlines())
    if f"refs/heads/{branch}" not in refs:
        sys.exit(f"FAIL {branch} isn't on GitHub")
    now, head = refs["refs/heads/main"], refs[f"refs/heads/{branch}"]
    local = subprocess.run(["git", "rev-parse", "-q", "--verify", f"refs/heads/{branch}"], capture_output=True, text=True).stdout.strip()
    api = lambda path: json.loads(sh("gh", "api", f"repos/{{owner}}/{{repo}}/actions/{path}"))
    runs = api(f"workflows/tests.yml/runs?event=pull_request&branch={branch}&per_page=1")["workflow_runs"]
    made = [a["name"] for a in api(f"runs/{runs[0]['id']}/artifacts?per_page=100")["artifacts"]] if runs else []
    passed = api(f"workflows/tests.yml/runs?event=push&branch=main&head_sha={now}&status=success&per_page=1")["workflow_runs"]
    if why := judge(now, head, local, runs[0] if runs else None, made, bool(passed)):
        sys.exit(f"FAIL {branch}: {why}")
    print(f"ok   {branch} at {head[:10]} passed together with main at {now[:10]}: {runs[0]['html_url']}")


if __name__ == "__main__":
    main()
