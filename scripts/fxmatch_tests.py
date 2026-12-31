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
    def test_the_other_side_and_upside_down(self):
        # each has the same harmonics in dB
        for fault, said_so in ((lambda x, third: x - .1 * x ** 2 + third * x ** 3, "harmonic 2 is turned the other way"), (lambda x, third: -(x + .1 * x ** 2 + third * x ** 3), "the tone is upside down")):
            ok, said = self.play(fault)
            self.assertTrue(not ok and said_so in said, said)
    def test_late_is_no_fault(self):
        ok, said = self.play(lambda x, third: (lambda y: np.r_[np.zeros(7), y[:-7]])(x + .1 * x ** 2 + third * x ** 3))
        self.assertTrue(ok, said)
    def test_high_harmonics(self):
        # a ninth harmonic alone, 40 dB down at 1 V
        ok, said = self.play(lambda x, third: x + .1 * x ** 2 + third * x ** 3 + .0115 * np.cos(9 * np.arccos(np.clip(x, -1, 1))) * (np.abs(x).max() > .5))
        self.assertFalse(ok, said)
    def test_a_high_one_turned(self):
        seventh = lambda x: np.cos(7 * np.arccos(np.clip(x, -1, 1))) * (np.abs(x).max() > .5) * .0316
        ngspice, rate = fxmatch.drawing_tone, 96_000
        # the drawing has it too, the other way
        self.addCleanup(setattr, fxmatch, "drawing_tone", ngspice)
        def with_it(net, out, hz, settle):
            h = ngspice(net, out, hz, settle)
            if abs(h[0]) > .5: h[6] += .0316 * (h[0] / abs(h[0])) ** 7
            return h
        fxmatch.drawing_tone = with_it
        said = [self.play(lambda x, third: x + .1 * x ** 2 + third * x ** 3 + s * seventh(x))[1] for s in (1, -1)]
        self.assertEqual(sorted("harmonic 7 is turned" in s for s in said), [False, True], said)
    def test_hum(self):
        ok, said = self.play(lambda x, third: x + .1 * x ** 2 + third * x ** 3 + .01 * np.sin(2 * np.pi * 100 * np.arange(len(x)) / 96_000))
        self.assertTrue(not ok and "ours hums by itself" in said and "at 100 Hz" in said, said)
    def test_silence(self):
        with self.assertRaisesRegex(SystemExit, "ours is silent"): self.play(lambda x, third: 0 * x)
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
        self.assertRegex(said, r"\nhenries (500|499\.\d*|500\.\d*)m: anything from 49\d.* to 50\d")
    def test_what_cannot_be_told(self):
        # two parts of which only the product shows
        ok, said = self.run_it("fit", "coil", f"usual={self.points(1000)}", "--free", "henries=0.1:2", "ohms=300:3000", "more=0.3:3", "--starts", "4")
        self.assertTrue(not ok and "ohms" in said.split("NOT SETTLED")[0].splitlines()[-1] and "nothing was held back" in said, said)
        # and a range that hasn't the real one in it
        ok, said = self.run_it("fit", "coil", f"usual={self.points(1000)}", "--free", "henries=0.1:0.45", "--starts", "2")
        self.assertTrue(not ok and "at the end of where it may go" in said, said)
    def test_a_part_that_hardly_matters(self):
        # a load of about 100 kOhm across 1 kOhm: a tenth of a dB is a wide range, and one start is enough to say so
        self.unit("loaded", spice.Unit(net=lambda load=1e5, source="AC 1": coil(1000, .5, source) + f"R2 o 0 {load}\n", out="v(o)", settings={"usual": {}}))
        ok, said = self.run_it("fit", "loaded", f"usual={self.points(1000)}", "--free", "load=1e4:1e7", "--starts", "2")
        self.assertTrue(not ok and "load" in said and "NOT SETTLED" in said, said)
    def test_only_the_limits_hold_it(self):
        ok, said = self.run_it("fit", "coil", f"usual={self.points(1000)}", "--free", "ohms=900:1150", "more=0.9:1.15", "henries=0.2:1", "--hold", f"damped={self.points(4000)}", "--starts", "2")
        self.assertTrue(not ok and said.count("NOT SETTLED") == 2, said)
    def test_points_it_cannot_make(self):
        steep = self.file("# source: made here\n" + "".join(f"{f:.0f} {-20 * np.log2(f / 300):.1f}\n" for f in np.geomspace(300, 8000, 15)))
        ok, said = self.run_it("fit", "coil", f"usual={steep}", "--free", "henries=0.1:2", "--starts", "2")
        self.assertTrue(not ok and "the drawing doesn't make these points" in said, said)
    def test_names(self):
        with self.assertRaisesRegex(SystemExit, "has no henrys: it has ohms, henries"): self.run_it("fit", "coil", f"usual={self.points(1000)}", "--free", "henrys=0.1:2")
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
    def test_the_loudest_octave(self):
        """Its fault stays with it, and isn't laid to all the others."""
        loud = lambda x: filtered(x, lambda f: np.where((f > 88) & (f < 177), 2, 1))
        rows = self.against(loud(self.effect(self.x)))[2]
        self.assertAlmostEqual(rows["all"][1], 6, delta=1)
        self.assertLess(max(abs(v) for v in rows["all"][3:7]), 1)
    def test_upside_down(self):
        ok, said, _ = self.against(-self.effect(self.x))
        self.assertTrue(not ok and "UPSIDE DOWN" in said, said)
    def test_how_loud_it_was(self):
        """Ours presses what is loud, and the sound has loud and soft notes in no order."""
        x = np.concatenate([g * plucked(1) for g in (1, .1, .3, .05, 1, .2, .05, .5)])
        size = np.repeat([1, .1, .3, .05, 1, .2, .05, .5], SR)
        self.dry, self.wet = self.wav("dry", x), self.wav("wet", x)
        ok, said, rows = self.against(x * np.where(size > .25, .5, 1))
        mean = lambda name: np.mean([v for k, x in rows.items() if name in k for v in x[2:6] if v is not None])
        self.assertTrue(not ok and mean("softest") - mean("loudest") > 4, said)
        self.assertNotIn("can't be told apart here", said)
    def test_hiss(self):
        """The recording hisses above 5 kHz, where ours has nothing: no fault of ours. But a hiss of ours that it hasn't is one."""
        hiss = filtered(np.random.default_rng(3).normal(size=len(self.x)) * .004, lambda f: f > 5700)
        self.wet = self.wav("wet", self.effect(self.x) + hiss)
        ok, said, _ = self.against(self.effect(self.x))
        self.assertTrue(ok and "little but hiss round 8000, 16000 Hz" in said, said)
        # ours hisses much louder
        ok, said, rows = self.against(self.effect(self.x) + 10 * hiss)
        self.assertTrue(not ok and rows["all"][8] > 10, said)
    def test_noise_as_the_sound(self):
        x = np.random.default_rng(7).normal(size=3 * SR) * .1
        self.dry, self.wet = self.wav("dry", x), self.wav("wet", x)
        ok, said, rows = self.against(filtered(x, lambda f: 1 / (1 + 1j * f / 500)))
        self.assertTrue(not ok and rows["all"][3] - rows["all"][8] > 20, said)
        self.assertTrue(self.against(x)[0])
    def test_upside_down_and_distorted(self):
        """So hard that the dry sound can't tell the side."""
        bent = lambda x: np.tanh(200 * x) + .3 * np.tanh(200 * x) ** 2
        self.wet = self.wav("wet", bent(self.x))
        self.assertTrue(self.against(bent(self.x))[0])
        ok, said, _ = self.against(-bent(self.x))
        self.assertTrue(not ok and "UPSIDE DOWN" in said, said)
    def test_too_loud_where_levels_were_kept(self): self.assertFalse(self.against(10 * self.effect(self.x), "--levels-kept")[0])
    def test_overtones_are_no_hiss(self):
        """A low E with loud overtones all the way up, 82 Hz apart."""
        t = np.arange(3 * SR) / SR
        x = .02 * sum(np.sin(2 * np.pi * 82.4 * k * t + k * k) / k ** .3 for k in range(1, 200)) * np.exp(-.3 * t)
        self.dry, self.wet = self.wav("dry", x), self.wav("wet", x)
        ok, said, rows = self.against(filtered(x, lambda f: np.where((f > 1414) & (f < 5657), 4, 1)))
        self.assertTrue(not ok and "hiss" not in said and rows["all"][5] > 10 and rows["all"][6] > 10, said)
    def test_far_behind(self):
        n = int(.3 * SR)
        self.wet = self.wav("wet", np.r_[np.zeros(n), self.effect(self.x)[:-n]])
        ok, said, _ = self.against(self.effect(self.x))
        self.assertTrue(ok and f"{n + 2} samples" in said, said)
        # and told how far
        self.assertIn("as you say", self.against(self.effect(self.x), "--late", str(n + 2))[1])
    def test_both_sides(self):
        both = self.wav("both", np.stack([self.effect(self.x), -.8 * self.effect(self.x)], 1))
        self.assertIn("BEWARE", self.run_it("pair", self.dry, both)[1])
        self.assertNotIn("BEWARE", self.run_it("pair", self.dry, both, "--channel", "1")[1])
    def test_silence(self):
        with self.assertRaisesRegex(SystemExit, "is silent"): self.against(0 * self.x)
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
    def swept(self, hz=2., at=0., backwards=False, up=.2, low=.0004, deep=.0014, wet=.5, x=None):
        """A notch that is quick to go up and slow to come down: the sound against itself, a little later."""
        x = self.x if x is None else x
        t = np.arange(len(x)) / SR
        turn = (hz * t + at) % 1
        if backwards: turn = 1 - turn
        late = low + deep * np.where(turn < up, 1 - turn / up, (turn - up) / (1 - up))
        return (1 - wet) * x + wet * np.interp(t - late, t, x)
    def against(self, ours, real=None):
        return self.run_it("movement", self.wav("real", self.swept() if real is None else real), self.wav("ours", ours), "--dry", self.dry)
    def test_the_same_movement(self):
        ok, said = self.against(self.swept(at=.37))
        self.assertTrue(ok and "the real one: 2.00 turns" in said and "they move alike" in said, said)
    def test_up_as_down(self):
        """A sweep that is its own backwards is told by its partials."""
        ok, said = self.against(self.swept(at=.37, up=.5), self.swept(up=.5))
        self.assertTrue(ok and "says nothing as both go up as they go down" in said, said)
    def test_backwards(self):
        ok, said = self.against(self.swept(backwards=True))
        self.assertTrue(not ok and "a wrong movement would do" in said, said)
    def test_up_as_down_for_quick_up(self): self.assertFalse(self.against(self.swept(up=.5))[0])
    def test_another_range(self): self.assertFalse(self.against(self.swept(low=.0002, deep=.0004))[0])
    def test_speed(self):
        for hz, said_so in ((2.6, "ours is 1.30 times as fast"), (4, "ours is 2.00 times as fast")):
            ok, said = self.against(self.swept(hz=hz))
            self.assertTrue(not ok and said_so in said, said)
    def test_depth(self):
        ok, said = self.against(self.swept(wet=.1))
        self.assertTrue(not ok and "times as deep" in said, said)
    def test_any_speed(self):
        # at 7.5 a turn is 50 looks, so that some of the 64 moments are never seen; at 5 the dry chord has a trace of the same speed
        for hz in (5, 7.5): self.assertIn(f"the real one: {hz:.2f} turns", (got := self.against(self.swept(hz=hz, at=.3), self.swept(hz=hz)))[1]); self.assertTrue(*got)
    def test_short(self):
        self.dry = self.wav("dry", self.x[:SR // 2 + 5000])
        with self.assertRaisesRegex(SystemExit, "too short"): self.against(self.swept()[:SR // 2 + 5000], self.swept()[:SR // 2 + 5000])
    def test_fast(self):
        self.assertIn("the real one: 9.00 turns", self.run_it("movement", self.wav("real", self.swept(hz=9)), "--dry", self.dry)[1])
        # its partials are 55 Hz apart, and at 12 turns a second they blur: it may not know, but it may not say 6 or 4
        self.assertRegex(self.run_it("movement", self.wav("real", self.swept(hz=12)), "--dry", self.dry)[1], "the real one: (12.00 turns|can't tell)")
    def test_long(self):
        x = plucked(40, (110, 165)); t = np.arange(len(x)) / SR
        x = x * np.exp(.35 * t.clip(0, 30))
        ok, said = self.run_it("movement", self.wav("real", self.swept(hz=1.37, x=x)), "--dry", self.wav("dry", x))
        self.assertTrue(ok and "1.37 turns" in said, said)
    def test_nothing_moves(self):
        ok, said = self.run_it("movement", self.dry)
        self.assertTrue(not ok and "can't tell" in said, said)
    def test_strings_that_beat(self):
        """Two strings a little apart, through something that only bends."""
        t = np.arange(len(self.x)) / SR
        x = sum(np.sin(2 * np.pi * (f * k + b) * t + k) / k * np.exp(-.2 * t) for f in (110, 165) for k in range(1, 12) for b in (0, 2)) * .1
        bent = self.wav("bent", np.tanh(3 * x))
        ok, said = self.run_it("movement", bent, "--dry", self.wav("dry", x))
        self.assertTrue(not ok and "strings beat" in said or "can't tell. Nothing" in said, said)
        self.assertIn("strings that beat with each other pass", self.run_it("movement", bent)[1])
    def test_too_few(self):
        t = np.arange(4 * SR) / SR
        with self.assertRaisesRegex(SystemExit, "5 are needed"): self.run_it("movement", self.wav("few", sum(np.sin(2 * np.pi * f * t) for f in (200, 530, 910, 1500)) * .1))

FIRST = """* the first stage, by one reader
Vs vcc 0 15
C1 in b 1u
R1 vcc b 1.2meg
R2 vcc c 6.8k
R3 e 0 100k
Q1 c b e 2SC945
D1 c out 1S1588
D2 0 out 1S1588
C2 out 0 47n
RVR1a out w 5k
RVR1b w 0 5k
C3 w o 330p
"""
class Readings(Case):
    """The second reader names the nodes and orders the ends otherwise."""
    def setUp(self):
        d = tempfile.TemporaryDirectory(); self.addCleanup(d.cleanup); self.d = pathlib.Path(d.name)
        self.second = """* by another
Vsupply p15 0 DC 15
R1 n1 p15 1200k
C1 input n1 1u
R2 n2 p15 6800
Q1 n2 n1 n3 2sc945
R3 gnd n3 0.1meg
D1 n2 n4 1S1588
C2 0 n4 .047u
D2 0 n4 1S1588
RVR1a n4 n5 5k
RVR1b n5 0 5k
C3 n5 mix 0.33n
"""
    def read(self, second=None, first=FIRST):
        for name, x in (("a", first), ("b", second or self.second)):
            for file, text in (x if isinstance(x, dict) else {"x.cir": x}).items(): (self.d / name).mkdir(exist_ok=True); (self.d / name / file).write_text(text)
        ok, said = self.run_it("readings", str(self.d / "a"), str(self.d / "b"))
        for f in self.d.glob("*/*"): f.unlink()
        return ok, said
    def test_the_same_drawing(self):
        ok, said = self.read()
        self.assertTrue(ok and "they agree in every part" in said and "in/input" in said, said)
    def test_one_slip(self):
        """One line changed in the second: it is found, called what it is, and nothing else is."""
        for was, now, words in (("6800", "6200", "other value: R2 is 6.8k in a, 6.2k in b"), ("0.33n", "330n", "other value: C3 is 330p in a, 330n in b"), ("1200k", "1201k", "other value: R1"),
                                ("D1 n2 n4", "D1 n4 n2", "reversed: D1's anode and cathode"), ("D2 0 n4", "D2 n4 0", "reversed: D2"), ("Q1 n2 n1 n3", "Q1 n3 n1 n2", "reversed: Q1's collector and emitter"),
                                ("R3 gnd n3", "R3 gnd n1", "other connection: R3's one end goes to e (with Q1 emitter) in a, to n1"), ("R3 gnd n3", "R3 p15 n3", "other connection: R3's one end goes to ground"),
                                ("C2 0 n4", "C2 0 n5", "other connection: C2"), ("D1 n2 n4", "D1 n1 n4", "other connection: D1's anode goes to c"), ("C3 n5 mix", "C3 n4 mix", "other connection: C3"),
                                ("C2 0 n4 .047u\n", "", "missing: C2 47n is only in a"), ("R3 gnd", "R4 gnd n3 10k\nR3 gnd", "missing: R4 10k is only in b"), ("C3 n5", "C8 n5", "other number: C3 330p in a is where b has C8"),
                                ("n1 n3 2sc945", "n1 n3 2sa733", "other type: Q1 is 2sc945 in a, 2sa733 in b"), ("DC 15", "DC -15", "other volts"), ("RVR1b n5 0", "RVR1b n5 n5", "other connection: VR1B")):
            ok, said = self.read(self.second.replace(was, now))
            self.assertIn(words, said)
            self.assertTrue(not ok and "\n1 difference:" in said, said)
    def test_no_two_faults_cancel(self):
        # two equal parts that changed places: every node still has the same values on it, which `wiring` can't see
        first = FIRST + "R8 c 0 10k\nR9 e 0 10k\n"
        self.assertTrue(self.read(self.second + "R8 n2 0 10k\nR9 n3 0 10k\n", first)[0])
        ok, said = self.read(self.second + "R9 n2 0 10k\nR8 n3 0 10k\n", first)
        self.assertTrue(not ok and "other connection: R8" in said and "R9" in said, said)
    def test_a_node_split_in_two(self):
        ok, said = self.read(self.second.replace("RVR1a n4", "RVR1a n4b").replace("C2 0 n4", "C2 0 n4b"))
        self.assertTrue(not ok and "other connection" in said, said)
    def test_values_that_ngspice_misreads(self):
        """In both, so that nothing differs."""
        for typed, words in (("1M", "milliohms"), ("4k7", "isn't a number"), ("10kk", "leaves out")):
            ok, said = self.read(self.second.replace("6800", typed), FIRST.replace("6.8k", typed))
            self.assertTrue(not ok and said.count(words) == 2, said)
        ok, said = self.read(self.second.replace("6800", "{rc}"), FIRST.replace("6.8k", "{rc}"))
        self.assertFalse(ok, said)
    def test_which_way_round_cannot_be_told(self):
        """A diode with a resistor across it, and nothing else: turned round it is the same circuit, unless the ends have names that both use."""
        more = lambda a, b: f"D7 {a} {b} 1S1588\nR7 {a} {b} 1k\n"
        self.assertTrue(self.read(self.second + more("left", "right"), FIRST + more("left", "right"))[0])
        ok, said = self.read(self.second + more("right", "left"), FIRST + more("left", "right"))
        self.assertTrue(not ok and "reversed: D7" in said, said)
        ok, said = self.read(self.second + more("n8", "n9"), FIRST + more("left", "right"))
        self.assertTrue(not ok and "can't tell: which way round D7 is" in said, said)
        # numbers that happen to be the same are no names
        ok, said = self.read(self.second + more("n9", "n8"), FIRST + more("n8", "n9"))
        self.assertTrue(not ok and "can't tell: which way round D7 is" in said, said)
    def test_a_capacitor_with_a_plus(self):
        ok, said = self.read(self.second.replace("C1 input n1", "C1 n1 input"))
        self.assertTrue(not ok and "can't tell: C1, 1u: typed with its ends the other way round" in said, said)
    def test_rails_exchanged(self):
        """The same parts at two rails that changed names, with no source that says their volts."""
        first = "* a\nR1 vcc a 1k\nR2 vcc a 2k\nR3 vee a 3k\nR4 vee a 4k\n"
        for second in (first.replace("vcc", "x").replace("vee", "vcc").replace("x", "vee"),):
            ok, said = self.read(second.replace("* a", "* b"), first)
            self.assertTrue(not ok and "exchanged?" in said, said)
        ok, said = self.read(first.replace("* a", "* b").replace("vcc", "p5"), first.replace("vcc", "+15v"))
        self.assertTrue(not ok and "other rail" in said, said)
    def test_several_files(self):
        """One reader typed one file, the other two, in which `c` is one node and `n1` two."""
        one = "* all\nR1 in c 1k\nR2 c 0 2k\nR3 c x 3k\nR4 x 0 4k\nR5 in y 5k\nR6 y 0 6k\n"
        two = {"1.cir": "* one\nR1 in bus 1k\nR2 bus 0 2k\nR5 in n1 5k\nR6 n1 0 6k\n", "2.cir": "* two\nR3 bus n1 3k\nR4 n1 0 4k\n"}
        ok, said = self.read(two, one)
        self.assertTrue(ok and "b has bus in several files" in said, said)
        ok, said = self.read(two | {"2.cir": two["2.cir"].replace("R3 bus", "R3 other")}, one)
        self.assertTrue(not ok and "other connection: R3" in said, said)
        # both in two files, so that nobody says whether `bus` is one node
        ok, said = self.read(two, {k: v.replace("n1", "q").replace("* ", "* also ") for k, v in two.items()})
        self.assertTrue(not ok and "can't tell: a has bus in several files" in said, said)
    def test_its_own_table(self):
        parts = "part,value\nR2,6.8K\nC2,.047\nR1,1.2M\nVR1,10K(B)\n"
        self.assertTrue(self.read({"x.cir": self.second, "parts.csv": parts})[0])
        for was, now, words in (("6.8K", "68K", "R2 is 68K in its parts.csv and 6800 in its netlist"), (".047", "47", "can't tell"), ("R1,1.2M", "R1,1.2M\nR77,1K", "in no netlist: R77"), ("part,", "x,", "no columns")):
            ok, said = self.read({"x.cir": self.second, "parts.csv": parts.replace(was, now)})
            self.assertTrue(not ok and words in said, said)
    def test_values_as_drawn(self):
        for typed, kind, value in (("4K7", "r", 4700), ("3R", "r", 3), ("3.3K", "r", 3300), ("1M", "r", 1e6), ("100", "r", 100), ("47/35", "c", 47e-6), (".0047", "c", 4.7e-9), ("250p", "c", 250e-12), ("0.01uF", "c", 1e-8), ("10K(B)", "r", 1e4),
                                   ("220", "c", None), ("?20K", "r", None), ("2K2.5", "r", None), ("10m", "l", .01)):
            got = fxmatch.fxmatch_readings.drawn(typed, kind)
            self.assertTrue(got is None if value is None else got is not None and abs(got / value - 1) < 1e-9, (typed, got))
    def test_what_is_no_comparison(self):
        with self.assertRaisesRegex(SystemExit, "copies"): self.read(FIRST)
        with self.assertRaisesRegex(SystemExit, "no part in it"): self.read("* nothing\n")
        ok, said = self.read(self.second.replace("R", "R9").replace("C", "C9").replace("Q1", "Q91").replace("D", "D9"))
        self.assertTrue(not ok and "too few parts" in said, said)
        # what it leaves out it says
        for line in ("B1 x 0 V = v(o)", ".include chip.lib", ".subckt amp a b\nR5 a b 1k\n.ends"):
            ok, said = self.read(self.second + line + "\n", FIRST + line + "\n")
            self.assertTrue(not ok and "not compared" in said, said)
    def test_twice(self):
        ok, said = self.read(self.second + "R2 n2 p15 6800\n")
        self.assertTrue(not ok and "R2 is there twice" in said, said)

def some_of(tests, which):
    """2/3 is the second of three parts, which hold every test between them."""
    k, n = map(int, which.split("/"))
    flat = lambda s: [t for x in s for t in flat(x)] if isinstance(s, unittest.TestSuite) else [s]
    return unittest.TestSuite(flat(tests)[k - 1::n])
if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--part": sys.exit(not unittest.TextTestRunner().run(some_of(unittest.defaultTestLoader.loadTestsFromModule(sys.modules["__main__"]), sys.argv[2])).wasSuccessful())
    unittest.main()
