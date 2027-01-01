#!/usr/bin/env python3
"""Tests of scripts/tested.py: it says yes only to a green run of the present branch with the present main."""
import unittest

from tested import judge

MAIN, HEAD, OTHER = "a" * 40, "b" * 40, "c" * 40
GREEN = {"head_sha": HEAD, "status": "completed", "conclusion": "success", "html_url": "URL"}


class Judge(unittest.TestCase):
    def says(self, word, main=MAIN, head=HEAD, here=HEAD, run=GREEN, artifacts=(f"tested-{MAIN}-{HEAD}",), main_passed=False):
        why = judge(main, head, here, run, artifacts, main_passed)
        self.assertIn(word, why) if word else self.assertIsNone(why)

    def test_green_with_both_as_they_are(self):
        self.says(None)
        self.says(None, here="")   # the branch isn't checked out here

    def test_main_has_moved(self):
        self.says("main has moved", main=OTHER)

    def test_the_branch_has_moved(self):
        self.says("push it", here=OTHER)
        self.says("newest run is of", head=OTHER, here=OTHER)

    def test_not_green(self):
        self.says("no run", run=None)
        self.says("still going", run=GREEN | {"status": "in_progress", "conclusion": None})
        for how in "failure", "cancelled", "skipped", "timed_out":
            self.says(how, run=GREEN | {"conclusion": how})

    def test_only_documents_need_a_green_main(self):
        self.says("no green run of its own", artifacts=(f"tested-{MAIN}-{HEAD}-documents",))
        self.says(None, artifacts=(f"tested-{MAIN}-{HEAD}-documents",), main_passed=True)
        self.says("main has moved", main=OTHER, artifacts=(f"tested-{MAIN}-{HEAD}-documents",), main_passed=True)

    def test_a_run_that_does_not_say_what_it_tested(self):
        self.says("main has moved", artifacts=("said-app",))


if __name__ == "__main__":
    unittest.main()
