#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""The tests of scripts/fxmatch.py: each command gets something with a known answer, and then a fault that it has to find. Nothing here needs Rust: ours is played by
a formula. Needs ngspice. How the commands do on Phase-Se68 is in notes/fxmatch.md."""
import contextlib, io, pathlib, sys, tempfile, types, unittest
import numpy as np
import fxmatch, spice

RATE = 96_000
def coil(ohms=1000, henries=.5, source="AC 1"):
    return f"a coil and a capacitor\nVi in 0 DC 0 {source}\nR1 in a {ohms}\nL1 a o {henries}\nC1 o 0 10n\n"
def textbook(hz, ohms=1000, henries=.5):
    s = 2j * np.pi * np.asarray(hz)
    return 1 / (1 + s * 10e-9 * ohms + s * s * henries * 10e-9)
def by_formula(gain):
    """Plays a sound through a curve of gain against frequency, in the place of our solver."""
    def played(unit, jobs):
        out = []
        for knobs, x in jobs:
            size = 4 * len(x)
            out.append(np.fft.irfft(np.fft.rfft(x, size) * gain(np.fft.rfftfreq(size, 1 / unit.rate), **knobs), size)[:len(x)])
        return out
    return played

class Case(unittest.TestCase):
    def unit(self, name, unit, played=None):
        """A unit for the command line, and what plays ours."""
        module = types.ModuleType(f"{name}_circuit"); module.UNIT = unit
        sys.modules[f"{name}_circuit"] = module
        self.addCleanup(sys.modules.pop, f"{name}_circuit")
        if played:
            before, spice.played = spice.played, played
            self.addCleanup(setattr, spice, "played", before)
    def run_it(self, *words):
        said = io.StringIO()
        with contextlib.redirect_stdout(said): ok = fxmatch.main(list(words))
        return ok, said.getvalue()
    def file(self, text):
        d = tempfile.TemporaryDirectory(); self.addCleanup(d.cleanup)
        f = pathlib.Path(d.name) / "points.txt"; f.write_text(text)
        return str(f)

class Curve(Case):
    def setUp(self): self.unit("coil", spice.Unit(net=coil, out="v(o)", settings={"usual": {"ohms": 1000}}, plays=("", "")), by_formula(textbook))
    def test_the_textbook(self):
        ok, said = self.run_it("curve", "coil", "usual", "--within", "0.1")
        self.assertTrue(ok, said)
        f, q = 1 / (2 * np.pi * np.sqrt(.5 * 10e-9)), np.sqrt(.5 / 10e-9) / 1000
        [(kind, hz, level, width)] = fxmatch.turning(*fxmatch.drawing_curve(coil(), "v(o)"))
        self.assertEqual(kind, "peak")
        self.assertAlmostEqual(hz / (f * np.sqrt(1 - .5 / q ** 2)), 1, 3)
        self.assertAlmostEqual(level, 20 * np.log10(q / np.sqrt(1 - .25 / q ** 2)), 1)
        self.assertAlmostEqual(width / q, 1, 1)
    def test_a_wrong_part_of_ours_is_found(self):
        spice.played = by_formula(lambda hz, ohms: textbook(hz, ohms, .55))
        ok, said = self.run_it("curve", "coil", "usual", "--within", "1")
        self.assertFalse(ok, said)
    def test_a_measurement(self):
        hz = np.geomspace(100, 10_000, 30)
        points = lambda y, more="": self.file(f"# source: made here\n{more}" + "".join(f"{f:.2f} {x:.3f}\n" for f, x in zip(hz, spice.db(np.abs(y)))))
        measure = lambda file: self.run_it("curve", "coil", "usual", "--measured", file, "--within", "0.5")
        self.assertTrue(measure(points(textbook(hz)))[0])
        # another coil in the real one, and one that is louder: only `relative` forgives that
        self.assertFalse(measure(points(textbook(hz, henries=.6)))[0])
        self.assertFalse(measure(points(2 * textbook(hz)))[0])
        ok, said = measure(points(2 * textbook(hz), "# level: relative\n"))
        self.assertTrue(ok and "isn't checked" in said, said)
        with self.assertRaisesRegex(SystemExit, "source"): measure(self.file("100 0\n200 1\n"))
    def test_knobs(self):
        ok, said = self.run_it("curve", "coil", "usual,ohms=2000")
        self.assertIn("11.1 dB", said)
        with self.assertRaisesRegex(SystemExit, "there are usual"): self.run_it("curve", "coil", "other")

if __name__ == "__main__": unittest.main()
