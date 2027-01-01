#!/usr/bin/env python3
"""The tests of scripts/articles.py: a remembered pass counts only while every file and program is the same. In a copy, so nothing here is changed or remembered."""
import os, shutil, subprocess, sys, tempfile, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


class Articles(unittest.TestCase):
    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.at = Path(t.name)
        shutil.copytree(ROOT / "learn", self.at / "learn")
        (self.at / "scripts").mkdir()
        for f in "articles.py", "check.sh":
            shutil.copy2(ROOT / "scripts" / f, self.at / "scripts")
        self.env = {k: v for k, v in os.environ.items() if k != "SYNTH_AGAIN"} | {"SYNTH_PASSES": str(self.at / "passes")}

    def ask(self, what="asks", name="bassr81", kind="figures", **env):
        r = subprocess.run([sys.executable, "scripts/articles.py", what, name, kind], cwd=self.at, env=self.env | env, capture_output=True, text=True)
        self.assertEqual(r.stderr, "")
        return r.returncode == 0

    def passed(self):
        self.ask()
        self.assertTrue(self.ask("keep"))
        self.assertTrue(self.ask())

    def test_the_same_files_are_enough_once_they_have_passed(self):
        self.assertFalse(self.ask())
        self.passed()
        self.assertFalse(self.ask(kind="claims"), "another check of it")
        self.assertFalse(self.ask(name="monok78"), "another article")
        self.assertFalse(self.ask(SYNTH_AGAIN="1"), "main works everything out again")
        self.assertFalse(self.ask(NODE_OPTIONS="--no-warnings"))

    def test_one_other_byte_anywhere_and_it_runs(self):
        self.passed()
        files = [f for d in ("bassr81", "engine", "checks") for f in sorted((self.at / "learn" / d).rglob("*")) if f.is_file()]
        self.assertGreater(len(files), 15)
        for f in [*files, self.at / "learn/build.mjs"]:
            was = f.read_bytes()
            f.write_bytes(was[:-1] + bytes([was[-1] ^ 1]))
            self.assertFalse(self.ask(), f.name)
            f.write_bytes(was)
        new = self.at / "learn/engine/new.js"
        new.write_text("")
        self.assertFalse(self.ask(), "a file more")
        new.unlink()
        self.assertTrue(self.ask())
        (self.at / "learn/monok78/figures.js").write_text("")
        self.assertTrue(self.ask(), "another article's file is no concern of this one")

    def test_another_ngspice(self):
        self.passed()
        there = self.at / "bin"
        there.mkdir()
        (there / "ngspice").write_text("#!/bin/sh\n")
        (there / "ngspice").chmod(0o755)
        self.assertFalse(self.ask(PATH=f"{there}:{os.environ['PATH']}"))

    def test_an_article_that_takes_from_another_is_as_old_as_both(self):
        with open(self.at / "learn/bassr81/bench.js", "a") as f:
            f.write("\nimport { play } from '../drumr80/bench.js';\n")
        self.passed()
        with open(self.at / "learn/drumr80/circuits.js", "a") as f:
            f.write("\n")
        self.assertFalse(self.ask())

    def test_a_file_that_changes_while_the_check_runs(self):
        self.ask()
        with open(self.at / "learn/bassr81/circuits.js", "a") as f:
            f.write("\n")
        self.ask("keep")
        self.assertFalse(self.ask())


if __name__ == "__main__":
    unittest.main()
