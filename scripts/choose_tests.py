#!/usr/bin/env python3
"""The tests of scripts/choose.py: what a changed file has to bring with it, and what it may leave out."""
import contextlib, io, tomllib, unittest
from pathlib import Path

import choose

CRATES, JOBS = choose.Crates(), choose.Jobs()


def after(*files):
    c = choose.Choice.__new__(choose.Choice)
    c.crates, c.jobs, c.why_all, c.compiled, c.tested, c.run = CRATES, JOBS, [], set(), set(), set()
    with contextlib.redirect_stderr(io.StringIO()):
        c.files(files, "HEAD")
    return c


class Chosen(unittest.TestCase):
    def test_a_plug_in_brings_its_own_job_and_no_other_plug_in(self):
        c = after("plugins/wahdu82/src/lib.rs")
        self.assertEqual((c.compiled, c.tested), ({"wahdu82"}, {"wahdu82"}))
        self.assertIn("wahdu82", c.run)
        self.assertNotIn("app", c.run)   # effects aren't in it

    def test_a_synth_is_in_the_app(self):
        c = after("plugins/octar81/src/lib.rs")
        self.assertIn("app", c.run)
        self.assertLessEqual({"octar81", "synth-app", "web-engine"}, c.tested)

    def test_synth_dsp_is_in_everything(self):
        c = after("crates/synth-dsp/src/fx/wah.rs")
        self.assertEqual(c.compiled, set(JOBS.plugins))
        # the host that the reviews of plug-ins use has no sound of its own
        self.assertEqual(c.tested, CRATES.members - {"review-host"})
        self.assertLessEqual({j for j, plays in JOBS.plays.items() if plays} | set(choose.ANY) | {"app"}, c.run)

    def test_a_crate_that_only_tests_use_changes_no_plug_in(self):
        c = after("crates/synth-schematic/src/page.rs")
        self.assertEqual(c.compiled, set())
        self.assertIn("drumr80", c.tested)

    def test_what_a_crate_reads_from_outside(self):
        self.assertIn("polys78", after("patches/polys78/house/x.json").compiled)
        self.assertEqual(after("scripts/measured/wah-toe.txt").tested, {"synth-dsp"})
        self.assertIn("app", after("demo/small/polys78.png").run)
        self.assertEqual(after("demo/small/wahdu82.png").tested, set())
        kick = after("plugins/druml82/sounds/kick.bin")   # the plug-in's own, and synth-kit's tests read it
        self.assertLessEqual({"druml82", "synth-kit"}, kick.tested)
        self.assertIn("druml82", kick.compiled)
        self.assertNotIn("drumob80", kick.compiled)

    def test_a_script_brings_the_job_that_runs_it(self):
        for f in ("fxmatch", "fxmatch_sound", "fxmatch_hit", "spice"): self.assertEqual(after(f"scripts/{f}.py").run, {"fxmatch"}, f)   # some are imported by another name
        self.assertEqual(after("learn/engine/solver.js").run, {"learn", "parts"})
        self.assertTrue(after("scripts/auhost.m").why_all)

    def test_a_circuits_parts_bring_the_plug_in_and_the_article(self):
        c = after("circuits/drumr80/bass.txt")
        self.assertIn("drumr80", c.compiled)
        self.assertLessEqual({"drumr80", "learn", "parts"}, c.run)
        self.assertFalse(c.why_all)
        self.assertNotIn("bassr81", c.compiled)
        self.assertEqual(after("circuits/to-do.txt").run, {"parts"})
        self.assertLessEqual({"drumr80", "bassr81"}, after("circuits/types.txt").compiled)   # synth-dsp has it, and so all
        self.assertEqual(after("circuits/drumr80/nobody-reads-it.txt").run, {"parts", "learn"})
        self.assertIn("parts", after("plugins/wahdu82/src/lib.rs").run)

    def test_a_plug_ins_own_checks_run_when_they_change(self):
        self.assertEqual(after("plugins/monor82/checks-midi.sh").run, {"monor82-midi"})
        self.assertLessEqual({"monor82", "monor82-midi", "glow"}, after("plugins/monor82/src/lib.rs").run)

    def test_documents_bring_nothing_and_the_unknown_everything(self):
        c = after("notes/names.md", "plugins/wahdu82/README.md", "plugins/wahdu82/demo.sh", "plugins/wahdu82/pictures.json", "demo/wahdu82.png")
        self.assertFalse(c.why_all or c.compiled or c.tested or c.run)
        self.assertTrue(after("somewhere/new.xyz").why_all)
        self.assertTrue(after("plugins/gone/src/lib.rs").why_all)

    def test_the_list_of_crates_changes_only_those_that_join(self):
        def of(change):
            was, now, c, crates = *(tomllib.loads(Path("Cargo.toml").read_text()) for _ in range(2)), after(), {}
            change(now)
            c.manifest(was, now, crates)
            return set(crates), bool(c.why_all)
        self.assertEqual(of(lambda t: t["profile"]["dev"]["package"].update(wahdu82={"opt-level": 3})), ({"wahdu82"}, False))
        self.assertEqual(of(lambda t: t["profile"]["release"].update(lto=False)), (set(), True))
        self.assertEqual(of(lambda t: t["workspace"].update(members=[m for m in t["workspace"]["members"] if m != "app"])), ({"synth-app"}, False))


if __name__ == "__main__":
    unittest.main()
