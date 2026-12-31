#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""The tests of scripts/fxmatch.py: each command gets something with a known answer, and then a fault that it has to find. Nothing here needs Rust: ours is played by
a formula. Needs ngspice. How the commands do on Phase-Se68 is in notes/fxmatch.md."""
import contextlib, io, pathlib, sys, tempfile, types, unittest
import numpy as np
import fxmatch, spice

# so fast that its steps don't show, and short, as these circuits ring for a few milliseconds
QUICK = {"rate": 384_000, "listen": .1}
def coil(ohms=1000, henries=.5, source="AC 1"):
    return f"a coil and a capacitor\nVi in 0 DC 0 {source}\nR1 in a {ohms}\nL1 a o {henries}\nC1 o 0 10n\n"
def textbook(hz, ohms=1000, henries=.5):
    s = 2j * np.pi * np.asarray(hz)
    return 1 / (1 + s * 10e-9 * ohms + s * s * henries * 10e-9)
def by_formula(gain):
    """Plays a sound through a curve of gain against frequency, in the place of our solver."""
    def played(unit, jobs):
        out = []
        for knobs, x, rate in jobs:
            size = 4 * len(x)
            # as steps bend it, so that nothing comes before the sound
            hz = rate / np.pi * np.tan(np.pi * np.minimum(np.fft.rfftfreq(size, 1 / rate), .4999 * rate) / rate)
            out.append(np.fft.irfft(np.fft.rfft(x, size) * gain(hz, **knobs), size)[:len(x)])
        return out
    return played

class Case(unittest.TestCase):
    def unit(self, name, unit, played=None):
        """A unit for the command line, and what plays ours."""
        module = types.ModuleType(f"{name}_circuit"); module.UNIT = unit
        sys.modules[f"{name}_circuit"] = module
        self.addCleanup(sys.modules.pop, f"{name}_circuit", None)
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

def notch(ohms=30, source="AC 1"):
    return f"a coil and a capacitor to ground\nVi in 0 DC 0 {source}\nR1 in o 10k\nL1 o a .5\nC1 a b 10n\nR2 b 0 {ohms}\n"
def notched(hz, ohms=30):
    s = 2j * np.pi * np.maximum(hz, 1e-3)
    z = s * .5 + 1 / (s * 10e-9) + ohms
    return z / (z + 1e4)

class Curve(Case):
    def setUp(self):
        self.unit("coil", spice.Unit(net=coil, out="v(o)", settings={"usual": {"ohms": 1000}, "damped": {"ohms": 4000}}, plays=("", ""), **QUICK), by_formula(textbook))
    def passes(self, *more, gain=None):
        if gain: spice.played = by_formula(gain)
        return self.run_it("curve", "coil", *(more or ("usual",)), "--within", "0.2")
    def test_the_textbook(self):
        ok, said = self.passes()
        self.assertTrue(ok and "BEWARE" not in said, said)
        f, q = 1 / (2 * np.pi * np.sqrt(.5 * 10e-9)), np.sqrt(.5 / 10e-9) / 1000
        hz, y = fxmatch.drawing_curve(coil(), "v(o)")
        [(kind, hz, level, width)] = fxmatch.turning(hz, spice.db(np.abs(y)))
        self.assertEqual(kind, "peak")
        self.assertAlmostEqual(hz / (f * np.sqrt(1 - .5 / q ** 2)), 1, 3)
        self.assertAlmostEqual(level, 20 * np.log10(q / np.sqrt(1 - .25 / q ** 2)), 1)
        self.assertAlmostEqual(width / q, 1, 1)
    def test_faults_of_ours_are_found(self):
        for name, gain in {"another coil": lambda hz, ohms: textbook(hz, ohms, .55), "a deaf knob": lambda hz, ohms: textbook(hz), "a quarter of a dB": lambda hz, ohms: 1.03 * textbook(hz, ohms),
                           "upside down": lambda hz, ohms: -textbook(hz, ohms)}.items():
            for settings in (("usual", "damped"), ("damped", "usual")):
                ok, said = self.passes(*settings, gain=gain)
                self.assertFalse(ok, f"{name}\n{said}")
        self.assertIn("upside down", said)
        # and with what is right, in either order
        self.assertTrue(self.passes("damped", "usual", "usual,ohms=2000", gain=textbook)[0])
    def test_a_notch(self):
        self.unit("notch", spice.Unit(net=notch, out="v(o)", settings={"usual": {"ohms": 30}}, plays=("", ""), **QUICK), by_formula(notched))
        ok, said = self.run_it("curve", "notch", "usual", "--within", "0.3")
        self.assertTrue(ok, said)
        # 30 ohms under 10 k; no Q, which would follow from the depth
        self.assertRegex(said, r"ours: +dip 224\d Hz -4[45]\.\d dB\n")
    def test_loud_clicks(self):
        """A circuit that makes a volt of a millivolt: a click of that size bends."""
        def bent(unit, jobs): return [np.tanh(1000 * y) for y in by_formula(textbook)(unit, jobs)]
        amplified = lambda ohms, source="AC 1": coil(ohms, source=source).replace(" o ", " p ") + "E1 o 0 p 0 1000\n"
        self.unit("fuzz", spice.Unit(net=amplified, out="v(o)", settings={"usual": {"ohms": 1000}}, plays=("", ""), **QUICK), bent)
        ok, said = self.run_it("curve", "fuzz", "usual", "--within", "0.2")
        self.assertTrue(ok, said)
        # one that bends whatever comes is said to
        spice.played = lambda unit, jobs: [np.sign(y) * np.abs(y) ** .8 for y in by_formula(textbook)(unit, jobs)]
        ok, said = self.run_it("curve", "fuzz", "usual", "--within", "100")
        self.assertTrue(not ok and "BEWARE" in said, said)
    def test_a_long_ring(self):
        ok, said = self.run_it("curve", "coil", "usual,ohms=5", "--within", "100")
        self.assertTrue(not ok and "still rings" in said, said)
    def test_the_drawings_models(self):
        """What the drawing has besides isn't laid to the solver, but it is told."""
        extra = lambda ohms, more=.05, source="AC 1": coil(ohms, .5 + more, source)
        self.unit("coil", spice.Unit(net=extra, out="v(o)", settings={"usual": {"ohms": 1000}}, plays=("", ""), **QUICK, alike={"more": 0}))
        ok, said = self.passes()
        self.assertTrue(ok, said)
        self.assertRegex(said, r"besides \(more\) changes at most \d")
    def test_nothing_compared_is_no_pass(self):
        self.unit("coil", spice.Unit(net=coil, out="v(o)", settings={"usual": {"ohms": 1000}}))
        with self.assertRaisesRegex(SystemExit, "nothing to compare"): self.passes()
        self.assertTrue(self.run_it("curve", "coil", "usual")[0])
    def points(self, hz, y, more=""): return self.file(f"# source: made here\n{more}" + "".join(f"{f:.2f} {x:.3f}\n" for f, x in zip(hz, spice.db(np.abs(y)))))
    def test_a_measurement(self):
        hz = np.geomspace(100, 10_000, 30)
        measure = lambda file: self.run_it("curve", "coil", "usual", "--measured", file, "--within", "0.5")
        self.assertTrue(measure(self.points(hz, textbook(hz)))[0])
        # another coil in the real one, and one that is louder: only `relative` forgives that
        self.assertFalse(measure(self.points(hz, textbook(hz, henries=.6)))[0])
        self.assertFalse(measure(self.points(hz, 2 * textbook(hz)))[0])
        ok, said = measure(self.points(hz, 2 * textbook(hz), "# level: relative\n"))
        self.assertTrue(ok and "isn't checked" in said, said)
        with self.assertRaisesRegex(SystemExit, "source"): measure(self.file("100 0\n200 1\n"))
        with self.assertRaisesRegex(SystemExit, "in hertz"): measure(self.points(hz / 1000, textbook(hz), "# level: relative\n"))
        with self.assertRaisesRegex(SystemExit, "a space"): measure(self.file("# source: x\n100,0\n200,1\n"))
        self.assertIn("6 of 30 measured points are left out", measure(self.points(hz * 5, textbook(5 * hz)))[1])
    def test_uneven_points(self):
        """The top as it was read, and no Q, where the points are too far apart for either."""
        hz = np.array([500, 1000, 1500, 1900, 2150, 2300, 4000, 8000])
        [(_, at, level, q)] = fxmatch.turning(hz, spice.db(np.abs(textbook(hz))))
        self.assertTrue(round(at) == 2300 or abs(at / 2240 - 1) < .02, at)
        self.assertIsNone(q)
    def test_neighbours(self):
        """Two resonances with less than 3 dB between them: neither has a Q."""
        hz = np.geomspace(100, 5000, 1000)
        one = lambda f, q: 1 / (1 + 1j * q * (hz / f - f / hz))
        found = fxmatch.turning(hz, spice.db(np.abs(one(800, 10)) + np.abs(one(930, 10))))
        self.assertEqual([(x[0], x[3]) for x in found], [("peak", None), ("dip", None), ("peak", None)])
    def test_knobs(self):
        for wrong, said in {"other": "there are usual", "usual,ohm=1": "no knob ohm", "usual,ohms": "changed as", "usual,ohms=1/2": "1 numbers, not 2"}.items():
            with self.assertRaisesRegex(SystemExit, said): self.run_it("curve", "coil", wrong)

if __name__ == "__main__": unittest.main()
