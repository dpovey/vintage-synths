#!/usr/bin/env python3
"""The tests of scripts/choose.py: what a changed file has to bring with it, and what it may leave out."""
import contextlib, io, tomllib, unittest
from pathlib import Path

import choose, parts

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
        self.assertEqual((c.compiled, c.tested), ({"wahdu82"}, {"wahdu82", "synth-pedalboard"}))
        self.assertIn("wahdu82", c.run)
        self.assertNotIn("app", c.run)   # effects aren't in it
        self.assertIn("pedalboard", c.run)

    def test_a_synth_is_in_the_app(self):
        c = after("plugins/octar81/src/lib.rs")
        self.assertIn("app", c.run)
        self.assertNotIn("pedalboard", c.run)
        self.assertLessEqual({"octar81", "synth-app", "web-engine"}, c.tested)

    def test_synth_dsp_is_in_everything(self):
        c = after("crates/synth-dsp/src/fx/wah.rs")
        self.assertEqual(c.compiled, set(JOBS.plugins))
        # the host that the reviews of plug-ins use has no sound of its own, nor has what opens the sound devices
        self.assertEqual(c.tested, CRATES.members - {"review-host", "synth-io"})
        self.assertLessEqual({j for j, plays in JOBS.plays.items() if plays} | set(choose.ANY) | {"app", "pedalboard"}, c.run)

    def test_a_crate_that_only_tests_use_changes_no_plug_in(self):
        c = after("crates/review-host/src/lib.rs")
        self.assertEqual(c.compiled, set())
        self.assertIn("talke77", c.tested)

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
        drum = after("scripts/drumr83_circuits.py")   # Drum-R83's checks run it, and it imports spice.py
        self.assertEqual(drum.compiled, {"drumr83"})
        for f in ("fxmatch", "fxmatch_sound", "fxmatch_hit", "spice"): self.assertEqual(after(f"scripts/{f}.py").run - drum.run, {"fxmatch"}, f)   # some are imported by another name
        self.assertEqual(after("learn/engine/solver.js").run, {"learn", "guide", "parts"})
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


class Parts(unittest.TestCase):
    """GitHub's parts and what is left for our Mac are, together, what scripts/check.sh does without a name."""
    def setUp(self):
        self.all, self.ours = parts.parts(), parts.ours()

    def of(self, what):
        return [x for p in (*self.all.values(), self.ours) for x in p[what]]

    def test_nothing_is_left_out(self):
        self.assertEqual(set(self.of("chosen")), set(JOBS.body))
        # a crate whose tests are shared out is there once for each share, and all shares are there
        shares = {on: sorted(p["share"] for p in self.all.values() if p["share"] and p["on"] == on) for on in parts.DSP_SHARES}
        self.assertEqual(shares, {on: [f"{i + 1}/{n}" for i in range(n)] for on, n in parts.DSP_SHARES.items()})
        self.assertEqual({tuple(p["crates"]) for p in self.all.values() if p["share"]}, {(parts.DSP,)})
        whole = [c for p in self.all.values() if not p["share"] and p["on"] != parts.X64 for c in p["crates"]]
        self.assertEqual(sorted([*whole, parts.DSP]), sorted(CRATES.members))
        self.assertEqual(set(self.of("first")), {"documents", "compile_tests", "compile_plugins", "compile_windows", "no_gpl"})
        self.assertEqual({p for part in self.all.values() if "formats" in part["chosen"] for p in part["P"]}, set(JOBS.plugins))
        self.assertEqual(self.all["windows"]["P"], JOBS.plugins)

    def test_both_kinds_of_processor(self):
        """Our Mac is ARM, and so is each crate's test; the solver has other sums for Intel and Windows."""
        self.assertEqual({p["on"] for n, p in self.all.items() if p["crates"] and not n.startswith("tests-x64")}, {parts.ARM, parts.MAC})
        self.assertEqual({p["on"] for n, p in self.all.items() if n.startswith("tests-x64")}, {parts.X64})
        self.assertLessEqual({"synth-dsp", "bassr81", "deske71", "stringa74"}, {c for p in self.all.values() if p["on"] == parts.X64 for c in p["crates"]})

    def test_a_job_has_the_plug_ins_it_plays(self):
        for name, p in (*self.all.items(), ("ours", self.ours)):
            for j in p["chosen"]:
                self.assertLessEqual(JOBS.plays[j], set(p["P"]), f"{j} in {name}")
        self.assertEqual(self.all["together"]["P"], JOBS.plugins)

    def test_every_check_of_every_article(self):
        said = [(a, k) for p in self.all.values() if "learn" in p["chosen"] for a in p["articles"] for k in p["kinds"]]
        # a check that is shared out counts once all its shares are there
        for a, n in parts.SHARES.items():
            shares = [(a, f"figures.{i + 1}of{n}") for i in range(n)]
            self.assertLessEqual(set(shares), set(said))
            said = [s for s in said if s not in shares] + [(a, "figures")]
        self.assertEqual(sorted(said), sorted((f.parent.name, k) for f in Path("learn").glob("*/article.html") for k in parts.KINDS))
        self.assertIn(f"kinds=({' '.join(parts.KINDS)})", Path("scripts/check.sh").read_text())

    def test_what_our_mac_does_exists_and_github_leaves_it(self):
        self.assertLessEqual(set(parts.OURS), set(JOBS.body))
        self.assertFalse(set(parts.OURS) & {j for p in self.all.values() for j in p["chosen"]})

    def test_only_documents(self):
        self.assertTrue(parts.only_documents(["notes/names.md", "plugins/wahdu82/README.md", "site/site.json"]))
        for f in ".github/workflows/tests.yml", "README.md", "learn/build.mjs", "crates/synth-dsp/src/lib.rs", "Cargo.toml", "scripts/docs.py", "patches/polys78/house/x.json":
            self.assertFalse(parts.only_documents(["notes/names.md", f]), f)
        self.assertFalse(parts.only_documents([]))


if __name__ == "__main__":
    unittest.main()
