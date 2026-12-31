#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy", "soundfile"]
# ///
"""The tests of scripts/fxmatch.py: each command gets something with a known answer, and then a fault that it has to find. Nothing here needs Rust: ours is played by
a formula. Needs ngspice. How the commands do on Phase-Se68 is in notes/fxmatch.md."""
import contextlib, io, pathlib, sys, tempfile, types, unittest
import numpy as np
import soundfile as sf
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

def bender(third=.2, source="AC 1"):
    return f"a curve\nVi in 0 DC 0 {source}\nB1 o 0 V = v(in) + 0.1*v(in)^2 + {third}*v(in)^3\nR1 o 0 1k\n"
class Drive(Case):
    def play(self, curve):
        self.unit("bend", spice.Unit(net=bender, out="v(o)", settings={"usual": {"third": .2}}, plays=("", ""), settle=.01, volts=(.1, 1)), lambda unit, jobs: [curve(x, **k) for k, x, _ in jobs])
        return self.run_it("drive", "bend", "usual", "--hz", "1000", "--within", "0.5")
    def test_known_harmonics(self):
        right = lambda x, third: x + .1 * x ** 2 + third * x ** 3
        ok, said = self.play(right)
        self.assertTrue(ok, said)
        # of x^3 a quarter is the third harmonic and three quarters the first; of x^2 half is the second
        first = 1 + .75 * .2
        second, third = (20 * np.log10(x / first) for x in (.05, .05))
        self.assertIn(f"(1, [{first:.4f}, {second:.1f}, {third:.1f}", said)
        for fault in (lambda x, third: right(x, .23), lambda x, third: 1.1 * right(x, third), lambda x, third: right(x, third) + .05 * x ** 4):
            ok, said = self.play(fault)
            self.assertFalse(ok, said)
    def test_what_folds_back(self):
        """A hard clipper, whose 19th harmonic of 5002 Hz comes back at 962 Hz."""
        self.assertIn("5002 Hz: 0.1 V -", said := self.play(lambda x, third: np.clip(x, -.5, .5))[1])
        soft, loud = (float(x) for x in said.split("5002 Hz: 0.1 V ")[1].split("\n")[0].split(", 1 V "))
        x = np.clip(np.sin(2 * np.pi * 5002 * np.arange(48_000) / 96_000), -.5, .5)
        y = np.abs(np.fft.rfft(x * np.blackman(48_000)))[:10_000]
        lines = 2 * np.arange(len(y)); beside = np.abs(lines - 5002 * np.round(lines / 5002)) > 8
        self.assertAlmostEqual(loud, 20 * np.log10(y[beside].max() / y[2501]), 0)
        self.assertLess(soft, -100)

class Fit(Case):
    def setUp(self): self.unit("coil", spice.Unit(net=lambda ohms, henries=.4, more=1, source="AC 1": coil(ohms * more, henries, source), out="v(o)", settings={"usual": {"ohms": 1000}, "damped": {"ohms": 4000}}))
    def points(self, ohms, henries=.5):
        hz = np.geomspace(300, 8000, 15)
        return self.file("# source: made here\n" + "".join(f"{f:.2f} {x:.3f}\n" for f, x in zip(hz, spice.db(np.abs(textbook(hz, ohms, henries))))))
    def test_it_finds_the_coil(self):
        ok, said = self.run_it("fit", "coil", f"usual={self.points(1000)}", "--free", "henries=0.1:2", "--hold", f"damped={self.points(4000)}", "--starts", "3")
        self.assertTrue(ok, said)
        self.assertRegex(said, r"\nhenries (500|499\.\d*|500\.\d*)m\n")
    def test_what_cannot_be_told(self):
        # two parts of which only the product shows
        ok, said = self.run_it("fit", "coil", f"usual={self.points(1000)}", "--free", "henries=0.1:2", "ohms=300:3000", "more=0.3:3", "--starts", "4")
        self.assertTrue(not ok and "not settled by these points" in said and "nothing was held back" in said, said)
        # and a range that hasn't the real one in it
        ok, said = self.run_it("fit", "coil", f"usual={self.points(1000)}", "--free", "henries=0.1:0.45", "--starts", "2")
        self.assertTrue(not ok and "at the end of where it may go" in said, said)
    def test_what_is_held_back_is_looked_at(self):
        ok, said = self.run_it("fit", "coil", f"usual={self.points(1000)}", "--free", "henries=0.1:2", "--hold", f"damped={self.points(4000, .8)}", "--starts", "3")
        self.assertTrue(not ok and "doesn't hold" in said, said)

SR = 48_000
def plucked(seconds=4., hz=(98, 147, 196)):
    t = np.arange(int(seconds * SR)) / SR
    x = sum(np.sin(2 * np.pi * f * k * t + k) / k * np.exp(-t * (.3 + .1 * k)) for f in hz for k in range(1, 25))
    return .15 * x * np.minimum(1, t / .002) + 1e-5 * np.random.default_rng(1).normal(size=len(t))
def filtered(x, gain):
    size = 2 * len(x)
    return np.fft.irfft(np.fft.rfft(x, size) * gain(np.fft.rfftfreq(size, 1 / SR)), size)[:len(x)]
class Sound(Case):
    def wav(self, name, x):
        if not hasattr(self, "folder"):
            d = tempfile.TemporaryDirectory(); self.addCleanup(d.cleanup); self.folder = pathlib.Path(d.name)
        sf.write(self.folder / f"{name}.wav", x, SR, subtype="FLOAT")
        return str(self.folder / f"{name}.wav")

class Pair(Sound):
    def setUp(self):
        self.x = plucked()
        self.effect = lambda x: 2 * filtered(x, lambda f: 1 / (1 + 1j * f / 2000))
        self.dry, self.wet = self.wav("dry", self.x), self.wav("wet", np.r_[np.zeros(37), self.effect(self.x)[:-37]])
    def against(self, ours, *more):
        ok, said = self.run_it("pair", self.dry, self.wet, self.wav("ours", ours), "--within", "1", *more)
        rows = {l[:17].strip(): [float(v) if v != "." else None for v in l[17:].split()] for l in said.splitlines() if l.startswith("  ") and "octave" not in l}
        return ok, said, rows
    def test_the_same(self):
        ok, said, _ = self.against(self.effect(self.x))
        self.assertTrue(ok, said)
        # its low-pass is two samples late by itself
        self.assertIn("the real one: 39 samples (0.81 ms) behind", said)
        self.assertIn("can't be told apart here", said)
        self.assertIn("How loud it is can't be told", said)
        self.assertNotIn("louder, which", said)
    def test_loudness_only_where_it_was_kept(self):
        self.assertIn("ours is -6.0 dB louder", self.against(.5 * self.effect(self.x), "--levels-kept")[1])
    def test_a_band(self):
        ok, said, rows = self.against(filtered(self.effect(self.x), lambda f: np.where((f > 1500) & (f < 2700), 2, 1)))
        self.assertAlmostEqual(rows["all"][5] - rows["all"][3], 6, delta=1)
        self.assertFalse(self.run_it("pair", self.dry, self.wet, str(self.folder / "ours.wav"), "--within", "0.5")[0])
    def test_a_moment(self):
        y = self.effect(self.x); y[len(y) // 2:] *= .5
        ok, said, rows = self.against(y)
        times = [np.mean([v for v in x if v is not None]) for name, x in rows.items() if name.endswith(" s")]
        self.assertTrue(not ok and times[1] - times[2] > 5, said)
    def test_no_effect_is_told(self): self.assertIn("hardly nearer to it than no effect", self.against(self.x)[1])
    def test_what_does_not_belong(self):
        other = np.random.default_rng(5).normal(size=len(self.x)) * .1
        self.assertIn("can't tell how late", self.run_it("pair", self.dry, self.wav("other", other))[1])
    def test_how_loud_it_went_in(self):
        """A clipper that was given peaks of 0.3 V."""
        clip = lambda x: np.tanh(10 * x)
        self.unit("clip", spice.Unit(net=None, out="", settings={"usual": {}}, plays=("", "")), lambda unit, jobs: [clip(x) for _, x, _ in jobs])
        wet = self.wav("clipped", .5 * clip(.3 * self.x / np.abs(self.x).max()))
        ok, said = self.run_it("pair", self.dry, wet, "--unit", "clip", "--volts", "0.03", "0.1", "0.3", "1", "--within", "0.5")
        self.assertTrue(ok and "below: 0.3 V" in said, said)
        self.assertIn("try further", self.run_it("pair", self.dry, wet, "--unit", "clip", "--volts", "0.03", "0.1")[1])
        self.assertIn("makes no difference", self.run_it("pair", self.dry, wet, "--unit", "clip", "--volts", "0.001", "0.002")[1])

class Movement(Sound):
    def setUp(self): self.x = plucked(5, (110, 165)); self.dry = self.wav("dry", self.x)
    def swept(self, hz=2., at=0., backwards=False):
        """A notch that is quick to go up and slow to come down: the sound against itself, a little later."""
        t = np.arange(len(self.x)) / SR
        turn = (hz * t + at) % 1
        if backwards: turn = 1 - turn
        late = .0004 + .0014 * np.where(turn < .2, 1 - turn / .2, (turn - .2) / .8)
        return .5 * self.x + .5 * np.interp(t - late, t, self.x)
    def test_the_same_movement(self):
        ok, said = self.run_it("movement", self.wav("real", self.swept()), self.wav("ours", self.swept(at=.37)), "--dry", self.dry)
        self.assertTrue(ok and "the real one: 2.00 turns" in said and "they move alike" in said, said)
    def test_other_movements(self):
        real = self.wav("real", self.swept())
        ok, said = self.run_it("movement", real, self.wav("ours", self.swept(backwards=True)), "--dry", self.dry)
        self.assertTrue(not ok and "a wrong movement would do" in said, said)
        ok, said = self.run_it("movement", real, self.wav("ours", self.swept(hz=2.6)), "--dry", self.dry)
        self.assertIn("ours is 1.30 times as fast", said)
    def test_nothing_moves(self):
        ok, said = self.run_it("movement", self.dry)
        self.assertTrue(not ok and "can't tell" in said, said)

if __name__ == "__main__": unittest.main()
