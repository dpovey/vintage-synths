#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy", "soundfile", "pillow", "pypdfium2"]
# ///
"""The tests of scripts/fxmatch.py: each command gets something with a known answer, and then a fault that it has to find. Nothing here needs Rust: ours is played by
a formula. Needs ngspice. How the commands do on Phase-Se68 is in notes/fxmatch.md."""
import contextlib, io, os, pathlib, shutil, subprocess, sys, tempfile, types, unittest
import numpy as np
import soundfile as sf
from PIL import Image, ImageDraw, ImageFont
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

def setUpModule(): spice.MEMORY = None   # the tests ask ngspice itself, but for those of the memory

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
        for was, now, words in (("6.8K", "68K", "R2 is 68K in its parts.csv and 6800 in its netlist"), (".047", "47", "can't tell"), ("R1,1.2M", "R1,1.2M\nR77,1K", "in no netlist, so not where they go: R77"), ("part,", "x,", "no columns")):
            ok, said = self.read({"x.cir": self.second, "parts.csv": parts.replace(was, now)})
            self.assertTrue(not ok and words in said, said)
    def test_what_each_file_repeats(self):
        """A supply's parts in every file, as a reader of a whole machine types them; and the same with a slip in one."""
        rail = "V15 v15 0 15\nR510 v15 v15b 10\nC566 v15b 0 .47u\n"
        files = {"1.cir": "* one\n" + rail + "R1 v15b x 1k\nR2 x 0 2k\n", "2.cir": "* two\n" + rail + "R3 v15 x 3k\nR4 x 0 4k\n"}
        one = "* all\nVcc p 0 15\nR510 q p 10\nC566 0 q .47u\nR1 q y 1k\nR2 y 0 2k\nR3 p z 3k\nR4 z 0 4k\n"
        self.assertTrue(*self.read(one, files))
        ok, said = self.read(one, files | {"2.cir": files["2.cir"].replace("R3 v15 ", "R3 v15b ")})
        self.assertTrue(not ok and "other connection: R3" in said, said)
        for was, now in (("v15b 10", "v15b 100"), ("R510 v15 v15b", "R510 v15 x")):
            ok, said = self.read(one, files | {"2.cir": files["2.cir"].replace(was, now)})
            self.assertTrue(not ok and "R510 is there twice and not alike" in said, said)
    def test_what_no_drawing_gives(self):
        """Constants of a transistor and where a knob stands are each reader's choice; its kind and the knob's whole value aren't."""
        table = "part,printed,sure,why\nVR1,{},{},smudged\nR1,1.2M,clear,\n"
        model = lambda kind, gain: f".model q2sc945 {kind}(IS=1e-14 BF={gain})\n"
        a = {"x.cir": FIRST.replace("2SC945", "q2sc945") + model("npn", 200), "parts.csv": table.format("10K(B)", "clear")}
        b = lambda kind="npn", value="10K", sure="likely": {"x.cir": self.second.replace("2sc945", "q2sc945").replace("n5 5k", "n5 7k").replace("n5 0 5k", "n5 0 3k") + model(kind, 400), "parts.csv": table.format(value, sure)}
        ok, said = self.read(b(), a)
        self.assertTrue(ok and "stand otherwise in a and in b: VR1A (5k, 7k)" in said and "differ for 2SC945" in said and "b wasn't sure of VR1 (smudged)" in said, said)
        self.assertIn("other type: Q1", self.read(b("pnp"), a)[1])
        ok, said = self.read(b(value="100K"), a)
        self.assertTrue(not ok and "other value: VR1 is 10K(B) in the parts.csv of a, 100K" in said, said)
    def test_a_table_with_other_heads(self):
        """And a number that two parts on the drawing share, told apart in three ways."""
        a = {"x.cir": FIRST + "R8b c 0 9k\nL1 c z 1m\n", "parts.csv": "part,printed,SI,sure,why\nVR1,10K,1e4,clear,\nQ1,2SC945,,clear,\nR8 (bass),9K,9e3,clear,\nL1,3R,,clear,\n"}
        table = "part,value_as_printed,value_SI,place,how_sure,why,block\nVR1,10K,10k,p1,clear,,x\nQ1,2SC945 (p12 list),,p1,clear,,x\nR8_B,9K,9k,p1,likely,thin,x\nL1,3R (coil no. 33),,p1,clear,,x\n"
        b = {"x.cir": self.second.replace("n5 5k", "n5 7k").replace("n5 0 5k", "n5 0 3k") + "R8_B 0 n2 9k\nL1 n2 z 1m\n", "parts.csv": table}
        ok, said = self.read(b, a)
        self.assertTrue("no difference found" in said and "VR1A (5k, 7k)" in said and "b wasn't sure of R8B (thin)" in said and "Q1" not in said and "in no netlist" not in said, said)
        # a potentiometer listed by its halves, each with the whole's value
        self.assertIn("VR1A (5k, 7k)", self.read(b | {"parts.csv": table.replace("VR1,10K,10k,p1,clear,,x", "VR1a,10KB,7k,p1,clear,,x\nVR1b,10KB,3k,p1,clear,,x")}, a)[1])
        ok, said = self.read(b | {"x.cir": b["x.cir"].replace("z 1m", "z 40m")}, a)
        self.assertTrue(not ok and "can't tell: L1 is 1m in a, 40m in b, where both read only '3R'" in said and "other value" not in said, said)
        self.assertIn("other value: VR1 is 10K", self.read(b | {"parts.csv": table.replace("VR1,10K", "VR1,100K")}, a)[1])
    def test_chips(self):
        """One chip as a block in both is compared pin by pin; built in two ways, or left out by one, it is said."""
        sub = "\n.subckt amp plus minus out\n.ends\n"
        first = FIRST + "R8 in c 9k\nXIC1 in c o amp" + sub
        second = self.second + "R8 input n2 9k\n"
        plain = lambda pins: second + f"XIC1 {pins} amp" + sub
        self.assertIn("no difference found", self.read(plain("input n2 mix"), first)[1])
        self.assertIn("reversed: IC1's plus and minus", self.read(plain("n2 input mix"), first)[1])
        ok, said = self.read(second + "BIC1 mix 0 V=v(input)-v(n2)\nDIC1in 0 input 1S1588\n", first)
        self.assertTrue(not ok and "can't tell: IC1: built otherwise" in said and "missing" not in said, said)
        # what is around it still counts
        ok, said = self.read(second.replace("R8 input", "R8 n1") + "BIC1 mix 0 V=v(input)-v(n2)\n", first)
        self.assertTrue("other connection: R8" in said, said)
        self.assertIn("missing: IC1 amp is only in a", self.read(second, first)[1])
    def test_supplies(self):
        """Left out, unreadable or of other volts by one: none of them agrees, and each is named."""
        for now, words, sure in (("", "b has no source at p15 (15 V in a)", False), ("Vsupply p15 0 {VCC}\n", "{vcc}", True), ("Vsupply p15 0 PWL(0 0 1m 15)\n", "gets 15 V in one and pwl(0 0 0.001 15) in the other", True),
                                 ("Vsupply p15 0 9\n", "is held at 15 V in one and 9 V", True), ("Vsupply p15 0 DC -15\n", "-15 V", True), ("Vsupply p15 0 PULSE(15 0 0 1u 1u 1)\n", "only one of a and b moves the volts at vcc", False)):
            ok, said = self.read(self.second.replace("Vsupply p15 0 DC 15\n", now))
            self.assertTrue(not ok and words in said and "agree" not in said and ("difference:" in said) == sure, said)
        # typed otherwise, and right
        for now in ("Vsupply 0 p15 -15", "Vsupply p15 0 DC 15V AC 1", "Vsupply p15 0 dc=15", "Vsupply p15 0 1.5e1"):
            ok, said = self.read(self.second.replace("Vsupply p15 0 DC 15", now)); self.assertTrue(ok or "dc=" in now and "15" in said, said)
        # a rail's name says its volts where no source does
        self.assertIn("other volts: the node vcc is held at 9 V in a, and is called p15 in b", self.read(self.second.replace("Vsupply p15 0 DC 15\n", ""), FIRST.replace("Vs vcc 0 15", "Vs vcc 0 9"))[1])
        self.assertIn("can't tell: not compared", self.read(self.second.replace("DC 15", "{VCC}"), FIRST.replace("0 15", "0 {VCC}"))[1])
        ok, said = self.read(self.second.replace("Vsupply p15 0 DC 15\n", ""), FIRST.replace("Vs vcc 0 15\n", ""))
        self.assertTrue("no volts were compared" in said, said)
        # what stands still before a shape, a unit behind a space, and where .ic begins
        first = lambda x: FIRST.replace("Vs vcc 0 15", x)
        ok, said = self.read(self.second.replace("DC 15", "DC 9 PULSE(0 5 0 1u)"), first("Vs vcc 0 DC 5 PULSE(0 5 0 1u)"))
        self.assertTrue(not ok and "gets pulse(0 5 0 1e-06) with dc 5 in one and pulse(0 5 0 1e-06) with dc 9 in the other" in said, said)
        self.assertTrue(self.read(self.second.replace("DC 15", "DC 0 PULSE(0 5 0 1u)"), first("Vs vcc 0 PULSE(0 5 0 1u)"))[0])
        self.assertTrue(self.read(self.second.replace("DC 15", "15 V"))[0])
        ok, said = self.read(self.second + ".ic v(p15)=12\n", FIRST + ".ic v(vcc)=9\n")
        self.assertTrue(not ok and "other volts: .ic begins the node vcc in a, p15 in b, at 9 V in one and 12 V" in said, said)
        ok, said = self.read(self.second + ".ic v(p15)=12\n"); self.assertTrue(not ok and ".ic in only one of the two: p15 at 12 V in b" in said, said)
        # a trigger, turned round
        pulse = "Vt input 0 PULSE(0 {} 1m 1u 1u 1)\n"
        self.assertIn("gets pulse(0 -14 0.001 1e-06 1e-06 1) in one and pulse(0 5", self.read(self.second + pulse.format(5), FIRST + pulse.replace("input", "in").format(-14))[1])
        self.assertTrue(self.read(self.second + pulse.format(5), FIRST + pulse.replace("input", "in").format("5.0"))[0])
    def test_what_ngspice_reads_otherwise(self):
        """Typed by both, so that nothing differs: a unit behind a space, and a capacitor without one."""
        for was, here, now, words in ((".047u", "47n", "47 nF", "has 'nf' behind it"), (".047u", "47n", ".047", "is 47m farads for ngspice"), (".047u", "47n", "47", "is 47 farads for ngspice"), ("6800", "6.8k", "6.8 k", "has 'k' behind it")):
            ok, said = self.read(self.second.replace(was, now), FIRST.replace(here, now))
            self.assertTrue(not ok and said.count(words) == 2, said)
    def test_several_as_one(self):
        """m=2 behind a part, and a diode's area; what doesn't change the part is no difference."""
        for was, now, words in (("6800", "6800 m=2", "R2 has nothing behind it in a, m=2 in b"), ("D1 n2 n4 1S1588", "D1 n2 n4 1S1588 2", "D1 has nothing behind it in a, area=2 in b")):
            ok, said = self.read(self.second.replace(was, now)); self.assertTrue(not ok and words in said, said)
        for was, now in (("6800", "6800 m=1"), ("2sc945", "2sc945 off"), ("2sc945", "2sc945 1 off"), (".047u", ".047u ic=0"), ("6800", "6800 $ the load"), ("C3 n5", ".control\nop\nlet x = v(n1)\nquit\n.endc\nC3 n5")):
            self.assertTrue(*self.read(self.second.replace(was, now)))
        self.assertIn("what the command 'alter r2 = 3k' changes", self.read(self.second + ".control\nalter r2 = 3k\nop\n.endc\n")[1])
    def test_a_netlist_against_its_own_table(self):
        """In both, so that nothing differs: another type than in its table, and a part of which only a namesake is there."""
        both = lambda table, more="": self.read({"x.cir": self.second + more, "parts.csv": "part,printed\n" + table}, {"x.cir": FIRST + more, "parts.csv": "part,printed\n" + table})
        for right in ("Q1,2SC945\n", "Q1,2SC945-Y\n", "Q1,C945\n"): self.assertTrue(*both(right))
        ok, said = both("Q1,2SC1815\n"); self.assertTrue(not ok and "Q1 is 2SC1815 in its parts.csv and 2sc945 in its netlist" in said, said)
        ok, said = both("R12,100K\nR12B,1K\n", "R12b mixed 0 1k\n"); self.assertTrue(not ok and "in no netlist, so not where they go: R12\n" in said, said)
    def test_values_as_drawn(self):
        for typed, kind, value in (("4K7", "r", 4700), ("3R", "r", 3), ("3.3K", "r", 3300), ("1M", "r", 1e6), ("100", "r", 100), ("47/35", "c", 47e-6), (".0047", "c", 4.7e-9), ("250p", "c", 250e-12), ("0.01uF", "c", 1e-8), ("10K(B)", "r", 1e4),
                                   ("220", "c", None), ("?20K", "r", None), ("2K2.5", "r", None), ("10m", "l", .01), ("50KB", "r", 5e4), ("1K (p16 list)", "r", 1e3), ("none: not on the list", "r", None)):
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
        self.assertTrue(not ok and "R2 is there twice and not alike" in said, said)

def size_of(file):
    with Image.open(file) as im: return im.size
class Sheet(Case):
    def setUp(self):
        d = tempfile.TemporaryDirectory(); self.addCleanup(d.cleanup); self.d = pathlib.Path(d.name).resolve()
    def drawing(self, size=(3000, 2000), letter=24, mark=(2100, 700)):
        """Letters all over, and one black square whose place is known."""
        im = Image.new("L", size, 235); d = ImageDraw.Draw(im); font = ImageFont.load_default(letter)
        for y in range(20, size[1] - 200, 160):
            for x in range(20, size[0] - 200, 220): d.text((x, y), "RCKHE47", font=font, fill=30)
        d.rectangle([mark[0], mark[1], mark[0] + 39, mark[1] + 39], fill=0)
        return im
    def cut(self, im, *more, file="scan.png"):
        if im: im.save(self.d / file, **({"resolution": 200} if file.endswith("pdf") else {}))
        ok, said = self.run_it("sheet", str(self.d / file), "--out", str(self.d / "out"), *more)
        return ok, said, next((self.d / "out").iterdir())
    def black(self, picture):
        """The middle of the black square, in the sheet's thousandths, read from the picture alone."""
        with Image.open(picture) as im: x = np.asarray(im.convert("L"), float)[34:, 34:]
        solid = fxmatch.fxmatch_sheet.ndimage.uniform_filter((x < 60).astype(float), 15) > .99
        return [np.flatnonzero(solid.any(way)).mean() / x.shape[1 - way] for way in (0, 1)] if solid.any() else None
    def index(self, folder): return {l.split("|")[1].strip(): [int(v) for c in l.split("|")[2:4] for v in c.split(" to ")] for l in (folder / "index.md").read_text().splitlines() if l.startswith("| r")}
    def test_every_place_is_where_the_index_says(self):
        for file in ("scan.png", "scan.pdf"):
            ok, said, folder = self.cut(self.drawing(), "--zoom", "1.5", file=file)
            self.assertTrue(ok, said)
            found, tiles = 0, self.index(folder)
            for name, (l, r, t, b) in tiles.items():
                self.assertLessEqual(max(size_of(folder / name)), 1400)
                if at := self.black(folder / name): found += 1; self.assertAlmostEqual(l + at[0] * (r - l), 1000 * 2120 / 3000, delta=2); self.assertAlmostEqual(t + at[1] * (b - t), 1000 * 720 / 2000, delta=2)
            self.assertGreater(found, 0)
            # all of the sheet, and neighbours that overlap
            for way in (sorted({tuple(x[i:i + 2]) for x in tiles.values()}) for i in (0, 2)):
                self.assertTrue(way[0][0] == 0 and way[-1][1] == 1000 and all(b[0] < a[1] - 30 for a, b in zip(way, way[1:])), way)
            shutil.rmtree(folder)
    def test_a_link_into_a_checkout(self):
        """The folder that it makes may be there, and lead into one."""
        repo = self.d / "repo"; (repo / "deep").mkdir(parents=True); (repo / ".git").mkdir(); (self.d / "out").mkdir(); link = self.d / "out" / "scan-page1"
        link.symlink_to(repo / "deep")
        for more in ((), ("--at", "0", "0", "500", "500")):
            with self.assertRaisesRegex(SystemExit, "Git checkout"): self.cut(self.drawing(), *more)
        link.unlink(); link.mkdir(); (link / "overview.png").symlink_to(repo / "deep" / "x.png")
        with self.assertRaisesRegex(SystemExit, "is a link"): self.cut(self.drawing())
        self.assertEqual(list(repo.rglob("*.png")), [])
    def test_too_small_and_too_large(self):
        for size in ((100, 100), (3000, 30), (1, 1)):
            with self.assertRaisesRegex(SystemExit, "too small"): self.cut(Image.new("L", size, 255))
        S = fxmatch.fxmatch_sheet; self.addCleanup(setattr, S, "MOST", S.MOST); S.MOST = 5_000_000
        with self.assertRaisesRegex(SystemExit, "6 million dots"): self.cut(self.drawing())
    def test_letters_of_a_large_scan(self):
        """Measured in pieces, and as in one."""
        im = self.drawing((3000, 2000)); S = fxmatch.fxmatch_sheet; whole = S.letters(im)
        self.addCleanup(setattr, S, "PIECE", S.PIECE); S.PIECE = 900
        self.assertAlmostEqual(S.letters(im), whole, delta=1)
    def test_turned(self):
        """On its side, and in a PDF of lines too."""
        for turn, back in ((90, 90), (180, 180), (270, 270)):
            self.cut(self.drawing().rotate(back, expand=True), "--turn", str(turn), "--at", "600", "300", "800", "420")
            [picture] = (self.d / "out").glob(f"*turned{turn}/at*.png")
            x, y = self.black(picture)
            self.assertAlmostEqual(600 + 200 * x, 706.7, delta=2); self.assertAlmostEqual(300 + 120 * y, 360, delta=2)
    def lines(self):
        """A PDF of lines and no scan: a black square of 10 points at 420, 140 from the top of a page of 600 by 400."""
        body = b"0 g 420 250 10 10 re f"
        objects = [b"<</Type/Catalog/Pages 2 0 R>>", b"<</Type/Pages/Kids[3 0 R]/Count 1>>", b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 600 400]/Contents 4 0 R>>", b"<</Length %d>>stream\n%s\nendstream" % (len(body), body)]
        out, at = b"%PDF-1.4\n", []
        for i, o in enumerate(objects, 1): at.append(len(out)); out += b"%d 0 obj\n%s\nendobj\n" % (i, o)
        end = len(out)
        out += b"xref\n0 5\n0000000000 65535 f \n" + b"".join(b"%010d 00000 n \n" % a for a in at) + b"trailer<</Size 5/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF" % end
        (self.d / "lines.pdf").write_bytes(out)
    def test_a_pdf_of_lines(self):
        self.lines()
        for turn, box in ((0, (650, 300, 750, 450)), (90, (550, 650, 700, 750)), (180, (250, 550, 350, 700)), (270, (300, 250, 450, 350))):
            self.cut(None, "--turn", str(turn), "--at", *map(str, box), file="lines.pdf")
            [picture] = (self.d / "out").glob("lines-page1" + (f"-turned{turn}" if turn else "") + "/at*.png")
            x, y = self.black(picture)
            u, v = 425 / 600 * 1000, 145 / 400 * 1000
            want = {0: (u, v), 90: (1000 - v, u), 180: (1000 - u, 1000 - v), 270: (v, 1000 - u)}[turn]
            self.assertAlmostEqual(box[0] + x * (box[2] - box[0]), want[0], delta=2); self.assertAlmostEqual(box[1] + y * (box[3] - box[1]), want[1], delta=2)
    def test_letters_are_made_large_enough(self):
        for letter in (16, 24, 40):
            im = self.drawing(letter=letter)
            box = ImageDraw.Draw(im).textbbox((0, 0), "H", font=ImageFont.load_default(letter))
            self.assertAlmostEqual(fxmatch.fxmatch_sheet.letters(im) / (box[3] - box[1]), 1, delta=.15)
        ok, said, folder = self.cut(self.drawing(letter=16))
        self.assertTrue(ok and "18 here" in said, said)
    def test_a_scan_too_coarse(self):
        ok, said, _ = self.cut(self.drawing(letter=9))
        self.assertTrue(not ok and "look for a better scan" in said, said)
        ok, said, _ = self.cut(self.drawing(letter=16), "--at", "0", "0", "1000", "1000")
        self.assertTrue(not ok and "ask for a smaller place" in said, said)
    def test_no_letters(self):
        ok, said, _ = self.cut(Image.fromarray(np.full((900, 900), 200, "uint8")))
        self.assertTrue(not ok and "can't be told" in said and "nothing is on r1c1" in said, said)
    def test_faint_is_not_empty(self):
        im = Image.new("L", (3000, 2000), 235); ImageDraw.Draw(im).line([(100, 1800), (900, 1800)], fill=200, width=5)
        _, said, folder = self.cut(im, "--zoom", "1.5")
        self.assertIn("r3c1.png", self.index(folder)); self.assertRegex(said, r"nothing is on .*r1c1")
    def test_an_earlier_cut_leaves_nothing(self):
        self.cut(self.drawing(), "--zoom", "2"); _, _, folder = self.cut(self.drawing(), "--zoom", "0.6")
        self.assertEqual({f.name for f in folder.glob("r*.png")}, set(self.index(folder)))
    def test_never_in_a_checkout(self):
        self.drawing().save(self.d / "scan.png")
        root = pathlib.Path(__file__).resolve().parent.parent
        (self.d / "link").symlink_to(root / "notes")
        loud = pathlib.Path(str(root).upper())   # the same folder where a disk doesn't tell capitals apart, as a Mac's; elsewhere another one
        for out in [root / "new" / "deeper", root, self.d / "link", self.d / "link" / "x"] + [loud / "x"] * loud.exists():
            with self.assertRaisesRegex(SystemExit, "never be committed"): self.run_it("sheet", str(self.d / "scan.png"), "--out", str(out))
        self.assertFalse((root / "new").exists())
    def test_what_is_no_scan(self):
        (self.d / "x.pdf").write_bytes(b"%PDF-1.4 nothing"); (self.d / "x.png").write_text("no")
        for file in ("x.pdf", "x.png", "none.png"):
            with self.assertRaises(SystemExit): self.run_it("sheet", str(self.d / file), "--out", str(self.d / "out"))
        self.drawing().save(self.d / "scan.pdf")
        with self.assertRaisesRegex(SystemExit, "has 1 pages"): self.run_it("sheet", str(self.d / "scan.pdf"), "--page", "2", "--out", str(self.d / "out"))

class Memory(Case):
    """Never a stale answer: whatever the answer depends on is changed, and what comes is held against ngspice without a memory."""
    NET = "* a divider that bends\n.model d1 D(IS=1e-14)\nV1 a 0 DC 1\nR1 a b 1k\nR2 b 0 1k\nD1 b 0 d1\n"
    def setUp(self):
        d = tempfile.TemporaryDirectory(); self.addCleanup(d.cleanup); self.d = pathlib.Path(d.name).resolve()
        spice.MEMORY = self.d / "kept"; self.addCleanup(setattr, spice, "MEMORY", None)
        self.runs, real = 0, spice.subprocess.run
        def counted(words, *a, **k): self.runs += words[0] == "sh"; return real(words, *a, **k)
        self.addCleanup(setattr, spice.subprocess, "run", real); spice.subprocess.run = counted
    def ask(self, net=None, control="op", columns="v(b)"): return spice.run(net or self.NET, control, columns)
    def is_new(self, *question):
        """It asked ngspice, and gives what ngspice gives; and the second time it doesn't ask, and gives the same."""
        before = self.runs; got = self.ask(*question); self.assertEqual(self.runs, before + 1, "it didn't ask")
        again = self.ask(*question); self.assertEqual(self.runs, before + 1, "it asked twice")
        folder, spice.MEMORY = spice.MEMORY, None
        fresh = self.ask(*question); spice.MEMORY = folder
        self.assertTrue((got == fresh).all() and (again == fresh).all())
        return got
    def test_whatever_changes(self):
        first = self.is_new()
        for net in (self.NET.replace("R2 b 0 1k", "R2 b 0 1.001k"), self.NET.replace("IS=1e-14", "IS=1e-13"), self.NET.replace("DC 1", "DC 1.1"), self.NET.replace("D1 b 0", "D1 0 b"), self.NET + ".options temp=30\n"):
            self.assertFalse((self.is_new(net) == first).all())
        self.is_new(None, "op", "v(a)"); self.is_new(None, "dc V1 0 1 .1"); self.is_new(None, "dc V1 0 1 .2")
        self.is_new(None, "alter R2 = 3k\nop")
        # and the first is still there, and right
        before = self.runs; self.assertTrue((self.ask() == first).all()); self.assertEqual(self.runs, before)
    def test_an_include_file(self):
        """Changed in its text, at the same size and with the same date; and one that this one includes."""
        a, b = self.d / "a.lib", self.d / "deep.lib"
        a.write_text('.include "deep.lib"\n'); b.write_text(".model d1 D(IS=1e-14)\n")
        date = b.stat().st_mtime_ns
        net = self.NET.replace(".model d1 D(IS=1e-14)", f'.include "{a}"')
        first = self.is_new(net)
        b.write_text(".model d1 D(IS=1e-12)\n"); os.utime(b, ns=(date, date))
        second = self.is_new(net); self.assertFalse((first == second).all())
        a.write_text(".model d1 D(IS=1e-10)\n"); self.assertFalse((self.is_new(net) == second).all())
        a.write_text(".lib one\n.model d1 D(IS=1e-14)\n.endl\n.lib two\n.model d1 D(IS=1e-9)\n.endl\n")
        lib = lambda which: self.NET.replace(".model d1 D(IS=1e-14)", f'.LIB "{a}" {which}')
        self.assertFalse((self.is_new(lib("one")) == self.is_new(lib("two"))).all())
        a.unlink()
        with self.assertRaises(SystemExit): self.ask(net)
    def test_another_ngspice(self):
        first, version = self.is_new(), spice.version
        self.addCleanup(setattr, spice, "version", version)
        spice.version = lambda *a: version(*a).replace("ngspice-", "ngspice-1")
        self.is_new()
    def test_what_is_not_kept(self):
        """What the key can't cover is asked again each time."""
        noisy = self.NET.replace("DC 1", "DC 1 TRNOISE(.1 1u 0 0)")
        (self.d / "more.txt").write_text("alter R2 = 2k\n")
        for question in ((noisy, "tran 1u 20u"), (None, f"source {self.d}/more.txt\nop"), (None, "let x = rnd(100)\nop"), (None, "op", "v(b)*sgauss(0)"), (self.NET + "* .model for file=x\n",),
                         (None, f"fopen fh {self.d}/more.txt\nfread x $fh\nop"), (self.NET.replace("R2 b 0 1k", "R2 b 0 {r}") + ".param r = limit(1k, 500)\n",), (None, f"echo ; source {self.d}/more.txt\nop")):
            before = self.runs
            for _ in range(2):
                with contextlib.suppress(SystemExit): self.ask(*question)
            self.assertEqual(self.runs, before + 2, question)
    def test_a_file_that_is_spoilt(self):
        first = self.is_new()
        [file] = spice.MEMORY.glob("*.npy")
        for text in (b"", file.read_bytes()[:-3], b"nonsense"):
            file.write_bytes(text); before = self.runs
            self.assertTrue((self.ask() == first).all()); self.assertEqual(self.runs, before + 1)
    def test_what_is_changed_by_hand_stays_there(self):
        got = self.ask(); right = got.copy(); got *= 2
        again = self.ask(); self.assertTrue((again == right).all()); again *= 2
        self.assertTrue((self.ask() == right).all())
    def test_a_run_that_gives_up(self):
        """ngspice gives what it has by then and ends as if all were well."""
        net = "* gives up\nV1 a 0 SIN(0 1 1000)\nR1 a b 1k\nB1 b 0 I = v(b) > 0.5 ? 1e9*exp(1e3*v(b)) : 0\nC1 b 0 1n\n"
        for _ in range(2):
            said = io.StringIO(); before = self.runs
            with contextlib.redirect_stderr(said): got = self.ask(net, "tran 1u 5m 0 1u")
            self.assertTrue(got[-1, 0] < 1e-3 and "gave up part of the way" in said.getvalue() and "* gives up" in said.getvalue(), said.getvalue()); self.assertEqual(self.runs, before + 1)
    RC = "* a tone\nV1 a 0 SIN(0 1 1000)\nR1 a b 1k\nC1 b 0 100n\n"
    def behind(self, script):
        """This shell script in the place of ngspice, which it can call as $REAL."""
        w = self.d / "bin"; w.mkdir(exist_ok=True); (w / "ngspice").write_text(f"#!/bin/sh\nREAL={shutil.which('ngspice')}\n{script}\n"); (w / "ngspice").chmod(0o755)
        was = os.environ["PATH"]; os.environ["PATH"] = f"{w}:{was}"; self.addCleanup(os.environ.__setitem__, "PATH", was)
    def test_a_full_disk(self):
        """What ngspice writes is cut in the middle of a row, between two rows, or not there at all; it says nothing and calls it a success."""
        self.behind('[ "$1" = --version ] && exec $REAL "$@"\n$REAL "$@"; r=$?; head -c $(cat ' + str(self.d / "size") + ') out.data > x; mv x out.data; exit $r')
        (self.d / "size").write_text("99999999"); whole = self.is_new(self.RC, "tran 1u 3m 0 1u"); spice.MEMORY = self.d / "other"
        row = 33
        for size in (row * 1000, row * 1000 - 9, row * 1000 + 20, row * (len(whole) - 1), row * len(whole) - 3, 0):
            (self.d / "size").write_text(str(size))
            for _ in range(2):
                with self.assertRaisesRegex(SystemExit, "a tone"): self.ask(self.RC, "tran 1u 3m 0 1u")
        # other than a wave of time
        for what, columns in (("ac dec 9 10 1k", "vm(b)"), ("dc V1 0 2 .1", "v(b)*2"), ("dc V1 0 2 .1\nlet y = v(b)", "y")):
            (self.d / "size").write_text(str(row * 12))
            with self.assertRaisesRegex(SystemExit, "a full disk"): self.ask(self.RC, what, columns)
        self.assertFalse(spice.MEMORY.exists())
    def test_a_wave_that_ends_too_soon(self):
        """Without a word of it from ngspice. Where it was cut on purpose nothing is said, and it isn't kept."""
        self.behind('[ "$1" = --version ] && exec $REAL "$@"\nsed -i.old "s/^tran 1u 3m/tran 1u 2.9m/" a.cir\nexec $REAL "$@"')
        said = io.StringIO()
        with contextlib.redirect_stderr(said): got = self.ask(self.RC, "tran 1u 3m 0 1u")
        self.assertTrue("BEWARE" in said.getvalue() and "0.0029 s of 0.003" in said.getvalue() and len(got), said.getvalue()); self.assertFalse(spice.MEMORY.exists())
    def test_waves_that_end_where_they_should(self):
        for net, control in ((self.RC, "tran 1u 3m 0 1u"), (self.RC, "tran 1u 3m 1m 1u uic\nlinearize v(b)"), (self.RC, "tran 7u 3m 0 1u\nlinearize v(b)"), (self.RC + ".tran 1u 3m\n", "run"), (self.RC, "alter R1 = 2k\ntran 1u 1m\ntran 1u 3m"), (self.RC, "tran 1e-6 0.003")):
            said = io.StringIO()
            with contextlib.redirect_stderr(said): self.is_new(net, control)
            self.assertEqual(said.getvalue(), "")
        for control in ("stop when time > 1m\ntran 1u 3m 0 1u", "step 50\ntran 1u 3m 0 1u"):
            said = io.StringIO(); before = self.runs
            with contextlib.redirect_stderr(said): got = [self.ask(self.RC, control) for _ in range(2)]
            self.assertTrue(said.getvalue() == "" and got[0][-1, 0] < 2e-3 and self.runs == before + 2, said.getvalue())
    def test_start_up_files(self):
        """A person's own two, and what one of them brings in."""
        was = os.environ["HOME"]; os.environ["HOME"] = str(self.d); self.addCleanup(os.environ.__setitem__, "HOME", was)
        for name in (".spiceinit", "spice.rc"):
            first = self.is_new(None, "op", f"v(b) + 0*{len(name)}"); (self.d / name).write_text("option temp=90\n")
            self.assertFalse((self.is_new(None, "op", f"v(b) + 0*{len(name)}") == first).all()); (self.d / name).unlink()
        (self.d / ".spiceinit").write_text(f"source {self.d}/more\n"); (self.d / "more").write_text("option temp=90\n")
        before = self.runs; self.ask(); self.ask(); self.assertEqual(self.runs, before + 2)
    def test_it_is_asked_nothing(self):
        """A script's own input is none of ngspice's."""
        self.behind('[ "$1" = --version ] && exec $REAL "$@"\ncat > ' + str(self.d / "heard") + '\nexec $REAL "$@"')
        code = f"import sys; sys.path.insert(0, {str(spice.ROOT / 'scripts')!r}); import spice; spice.MEMORY = None; spice.run({self.NET!r}, 'op', 'v(b)'); print(sys.stdin.read())"
        done = subprocess.run([sys.executable, "-c", code], input="for the script", capture_output=True, text=True)
        self.assertEqual((done.stdout.strip(), (self.d / "heard").read_text()), ("for the script", ""), done.stderr)
    def test_the_limit(self):
        """A run that takes too long is stopped, by its name, and leaves nothing behind."""
        self.addCleanup(setattr, spice, "SECONDS", spice.SECONDS); spice.SECONDS = 1
        for _ in range(2):
            with self.assertRaisesRegex(SystemExit, r"(?s)\* endless\n.*its limit is 1 s"): self.ask("* endless\nV1 a 0 SIN(0 1 1000)\nR1 a b 1k\nC1 b 0 1u\n", "tran 1u 60 0 1u")
        self.assertFalse(spice.MEMORY.exists())
    def test_without(self):
        self.unit("coil", spice.Unit(net=coil, out="v(o)", settings={"usual": {"ohms": 1000}}))
        self.run_it("curve", "coil", "usual"); before = self.runs
        self.run_it("curve", "coil", "usual"); self.assertEqual(self.runs, before)
        self.run_it("--fresh", "curve", "coil", "usual"); self.assertEqual(self.runs, before + 1)
    def test_a_folder_that_cannot_be_written(self):
        (self.d / "file").write_text(""); spice.MEMORY = self.d / "file" / "x"
        self.assertEqual(self.ask().shape, self.ask().shape); self.assertEqual(self.runs, 2)
    def test_many_at_once(self):
        got = spice.together(lambda ohms: spice.run(self.NET.replace("R2 b 0 1k", f"R2 b 0 {ohms}"), "op", "v(b)")[0, -1], [(100 * (i % 3 + 1),) for i in range(12)])
        self.assertEqual(got[:3] * 4, got); self.assertEqual(len(set(got)), 3)

def dying(t, fall, quick):
    end = fall * np.log(10 ** 1.5)   # where it is 30 dB down
    if not quick: return np.exp(-t / fall)
    slow = end / np.log((1 - quick) / (10 ** -1.5 - quick * np.exp(-end / .05)))
    return quick * np.exp(-t / .05) + (1 - quick) * np.exp(-t / slow)
class Hit(Sound):
    """Drums made here: a tom whose pitch falls, a cymbal of six squares that run on between strokes, a snare drum with a tone and noise."""
    def tom(self, dice, hz=100., up=.5, fall=.12, loud=1., click=.3, seconds=.8, quick=0.):
        """`quick`: that share of it is gone with 50 ms, and the rest falls so much slower that -30 dB come when they did."""
        t = np.arange(int(seconds * SR)) / SR; f = hz * (1 + dice.normal() * .002)
        x = np.sin(2 * np.pi * np.cumsum(f * (1 + up * np.exp(-t / .02))) / SR) * dying(t / (1 + dice.normal() * .01), fall, quick) + click * dice.normal(size=len(t)) * np.exp(-t / .002)
        return loud * .5 * x * np.minimum(1, t / .0005)
    def metal(self, dice, tune=1., fall=.15, differ=.02, tilt=0., loud=1., tunes=(205, 304, 369, 522, 540, 800)):
        t = np.arange(SR) / SR
        x = sum(np.sign(np.sin(2 * np.pi * (f * tune * t + dice.random()))) for f in tunes) * np.exp(-t / fall / np.exp(dice.normal() * differ))
        return loud * .1 * filtered(x, lambda f: 1 / (1 - 1j * 1500 / np.maximum(f, 1)) * np.maximum(f / 1000, .1) ** tilt)
    def snare(self, dice, hz=180., noise=.5, fall=.08):
        t = np.arange(int(.6 * SR)) / SR
        return .5 * np.sin(2 * np.pi * hz * t) * np.exp(-t / .05) + noise * .3 * dice.normal(size=len(t)) * np.exp(-t / fall)
    def files(self, name, voice, n=6, seed=1, lead=.01, **k):
        dice = np.random.default_rng(seed)
        return [self.wav(f"{name}{i}", np.r_[np.zeros(int(lead * SR)), voice(dice, **k)] + 1e-5 * dice.normal(size=int(lead * SR) + len(voice(np.random.default_rng(0), **k)))) for i in range(n)]
    def held(self, real, ours, *more): return self.run_it("hit", "--real", *real, "--ours", *ours, *more)
    def test_the_same_voice(self):
        for voice, n in ((self.tom, 10), (self.metal, 8)):
            ok, said = self.held(self.files("real", voice, n), self.files("ours", voice, n, 2, .03))
            self.assertTrue(ok and "alike in all" in said, said)
        # noise moves the pitch of the snare drum's tone by some percent from stroke to stroke, and it says that 16 don't settle that
        ok, said = self.held(self.files("real", self.snare, 16), self.files("ours", self.snare, 16, 2))
        self.assertTrue(not ok and "nothing differs for sure" in said and "can't tell: pitch after" in said and "can't tell: all of it" not in said, said)
    def test_wrong_ones_that_come_close(self):
        for voice, n, faults in ((self.tom, 6, ({"hz": 103}, {"fall": .15}, {"up": .7}, {"click": 2.})), (self.metal, 8, ({"tune": 1.04}, {"fall": .2}, {"tilt": 1.})), (self.snare, 16, ({"hz": 188}, {"noise": 1.}, {"fall": .11}))):
            real = self.files("real", voice, n)
            for fault in faults:
                ok, said = self.held(real, self.files("ours", voice, n, 2, **fault))
                self.assertTrue(not ok and "they aren't alike" in said, f"{voice.__name__} {fault}\n{said}")
    def test_what_the_fault_is_called(self):
        real = self.files("real", self.tom)
        self.assertRegex(self.held(real, self.files("ours", self.tom, 6, 2, hz=103))[1], r"differs: pitch after 80 ms")
        self.assertRegex(self.held(real, self.files("ours", self.tom, 6, 2, fall=.15))[1], r"differs: all of it, ms to -\d0 dB")
        self.assertIn("the line at", self.held(self.files("real", self.metal, 8), self.files("ours", self.metal, 8, 2, tune=1.04))[1])
    def test_one_of_six_oscillators(self):
        """Missing, or out of tune: each lies within an octave of another, so that only the lines tell."""
        six, real = (205, 304, 369, 522, 540, 800), self.files("real", self.metal, 8)
        for i, hz in enumerate(six):
            for how, tunes in (("missing", six[:i] + six[i + 1:]), ("7 % sharp", (*six[:i], hz * 1.07, *six[i + 1:]))):
                ok, said = self.held(real, self.files("ours", self.metal, 8, 2, tunes=tunes))
                self.assertTrue(not ok and "the line at" in said and "they aren't alike" in said, f"{hz} Hz {how}\n{said}")
    def test_a_line_out_of_tune(self):
        """Ten sines, one of them half a semitone off or less: none is called alike, and it says how far off one has to be."""
        ten = (205, 304, 369, 480, 620, 800, 1370, 2900, 5100, 9200)
        def sines(dice, tunes=ten, wow=0.):
            t = np.arange(SR) / SR; k = np.exp(dice.normal() * wow)
            return .05 * sum(np.sin(2 * np.pi * (f * k * t + dice.random())) for f in tunes) * np.exp(-t / .15 / np.exp(dice.normal() * .02))
        real = self.files("real", sines, 8)
        for hz, by in ((369, 1.03), (304, 1.03), (480, 1.02), (205, .97), (1370, 1.015)):
            ok, said = self.held(real, self.files("ours", sines, 8, 2, tunes=[f * by if f == hz else f for f in ten]))
            self.assertEqual(said.count("differs: the line"), 1, said)
            self.assertTrue(not ok and f"differs: the line at {hz} Hz of the real one: ours is {100 * abs(by - 1):.1f} % {'sharp' if by > 1 else 'flat'}" in said, f"{hz} {by}\n{said}")
        said = self.held(real, self.files("ours", sines, 8, 2))[1]
        self.assertTrue("differs:" not in said and "pitch of 10 lines compared: one shows if it is 1.0 % or more" in said, said)
        # recordings of a tape that runs unevenly can't settle it
        ok, said = self.held(self.files("real", sines, 8, wow=.02), self.files("ours", sines, 8, 2))
        self.assertTrue(not ok and "can't tell: pitch of the line at" in said and "sharp" not in said and "flat" not in said, said)
    def test_another_shape_with_the_same_end(self):
        """It reaches -10 dB far too soon, and -30 dB when it should."""
        ok, said = self.held(self.files("real", self.tom), self.files("ours", self.tom, 6, 2, quick=.5))
        self.assertTrue(not ok and "differs: all of it, ms to -10 dB" in said and "differs: all of it, ms to -30 dB" not in said, said)
    def test_what_it_did_not_compare(self):
        """The last line of a pass says that too."""
        said = self.held(self.files("real", self.tom, 10), self.files("ours", self.tom, 10, 2))[1].strip().splitlines()[-1]
        self.assertRegex(said, "^they are alike in all that was compared, and not compared: .*what lies 30 dB or more below the loudest")
    def test_one_stroke_is_no_verdict(self):
        """Nor are two, on either side, however like or unlike."""
        real, ours = self.files("real", self.tom), self.files("ours", self.tom, 6, 2)
        for a, b in ((1, 6), (6, 1), (2, 6), (6, 2)):
            ok, said = self.held(real[:a], ours[:b])
            self.assertTrue(not ok and "there have to be 3" in said and "alike" not in said and "differs:" not in said, said)
    def test_strokes_that_differ_much(self):
        """Up to twice as long from one to the next: three can't say it, right or wrong by a quarter, and many can say what is wrong by half."""
        real = self.files("real", self.metal, 30, differ=.25)
        for seed in range(3, 7):
            ok, said = self.held(real[:3], self.files("ours", self.metal, 3, seed, differ=.25))
            self.assertTrue(not ok and "alike in all" not in said and "can't tell: all of it" in said and "strokes of each would settle" in said, said)
        ok, said = self.held(real, self.files("ours", self.metal, 30, 9, differ=.25, fall=.25))
        self.assertTrue(not ok and "differs: all of it" in said, said)
    def test_ours_always_the_same(self):
        ok, said = self.held(self.files("real", self.metal, 8, differ=.25), self.files("ours", self.metal, 8, 2, differ=0.))
        self.assertTrue(not ok and "the real ones vary far more" in said, said)
    def test_copies(self):
        real, ours = self.files("real", self.tom), self.files("ours", self.tom, 6, 2)
        with self.assertRaisesRegex(SystemExit, "counts once"): self.held(real[:2] + real[:1], ours)
        shutil.copy(real[0], real[1])
        with self.assertRaisesRegex(SystemExit, "the same recording"): self.held(real, ours)
        # at another loudness too
        x, _ = sf.read(real[0]); sf.write(real[1], .7 * x, SR, subtype="FLOAT")
        with self.assertRaisesRegex(SystemExit, "the same recording"): self.held(real, ours)
        shutil.copy(ours[0], ours[1]); self.files("real", self.tom)
        self.assertIn("the same to the sample", self.held(self.files("real", self.tom), ours)[1])
    def test_several_in_one_file(self):
        dice = np.random.default_rng(1)
        row = self.wav("row", np.concatenate([self.tom(dice) for _ in range(6)]))
        ours = self.files("ours", self.tom, 6, 2)
        self.assertTrue(*self.held([row], ours, "--real-every", "0.8"))
        self.assertTrue(*self.held([f"{row}@{.8 * i:.1f}-{.8 * i + .8:.1f}" for i in range(6)], ours))
        # two strokes taken for one
        self.assertIn("grows loud again", self.held([row], ours, "--real-every", "1.6")[1])
        with self.assertRaisesRegex(SystemExit, "twice"): self.held([f"{row}@0-0.8", f"{row}@0.4-1.2"], ours)
    def test_loudness_only_where_it_was_kept(self):
        real, ours = self.files("real", self.tom), self.files("ours", self.tom, 6, 2, loud=.5)
        ok, said = self.held(real, ours)
        self.assertTrue(ok and "isn't compared" in said, said)
        ok, said = self.held(real, ours, "--levels-kept")
        self.assertTrue(not ok and "differs: peak" in said, said)
    def test_cut_short(self):
        """Recordings that end while it still rings: no fall is made up from the end of the file."""
        real = [self.wav(f"cut{i}", sf.read(f)[0][:int(.09 * SR)]) for i, f in enumerate(self.files("real", self.tom))]
        ok, said = self.held(real, self.files("ours", self.tom, 6, 2, fall=.2))
        self.assertTrue(not ok and "can't tell: all of it, how it dies away" in said, said)
        # filled up with nothing
        real = [self.wav(f"cut{i}", np.r_[sf.read(f)[0], np.zeros(SR)]) for i, f in enumerate(real)]
        ok, said = self.held(real, self.files("ours", self.tom, 6, 2, fall=.12))
        self.assertTrue(not ok and "BEWARE" in said and "breaks off" in said, said)
        # with the last bit's noise in place of nothing: that is no end of the drum either, whether ours rings on or stops dead there
        dice = np.random.default_rng(8)
        noisy = [self.wav(f"cut{i}", np.r_[sf.read(f)[0][:int(.16 * SR)], np.zeros(SR)] + dice.integers(-1, 2, int(.16 * SR) + SR) / 32768) for i, f in enumerate(self.files("real", self.tom, fall=.3))]
        ours = self.files("ours", self.tom, 6, 2, fall=.3); dead = [self.wav(f"dead{i}", np.r_[sf.read(f)[0][:int(.16 * SR)], np.zeros(SR)]) for i, f in enumerate(self.files("ours", self.tom, 6, 2, fall=.3))]
        for which in ours, dead:
            ok, said = self.held(noisy, which)
            self.assertTrue(not ok and "breaks off" in said and "nothing differs for sure" in said and "can't tell: all of it, how it dies away" in said, said)
        # several in one file: said once
        one = self.wav("row", np.concatenate([np.r_[sf.read(f)[0], np.zeros(SR)][:SR // 2] for f in real]))
        _, said = self.held([one], self.files("ours", self.tom, 6, 2, fall=.12), "--real-every", ".5")
        self.assertEqual(said.count("breaks off"), 1, said); self.assertIn("strokes 1, 2, 3", said)
    def test_one_that_never_stops(self):
        real, dice = self.files("real", self.tom), np.random.default_rng(4)
        ours = [self.wav(f"hum{i}", self.tom(dice) + .15 * np.sin(2 * np.pi * 100 * np.arange(int(.8 * SR)) / SR + i)) for i in range(6)]
        ok, said = self.held(real, ours)
        self.assertTrue(not ok and "doesn't fall so far" in said and "differs: all of it" in said, said)
    def test_hiss_of_the_recording(self):
        """It hides the high octaves of the real one, which is no fault of ours; a hiss of ours that it hasn't is."""
        dice, hiss = np.random.default_rng(5), lambda: filtered(dice.normal(size=int(.81 * SR)) * .01, lambda f: f > 3000)
        real, ours = self.files("real", self.tom), self.files("ours", self.tom, 6, 2)
        noisy = lambda files, name: [self.wav(f"{name}{i}", sf.read(f)[0] + hiss()) for i, f in enumerate(files)]
        said = self.held(noisy(real, "nr"), ours)[1]
        self.assertNotIn("differs:", said); self.assertRegex(said, "not compared: .*the octaves round .*16000 Hz")
        # a hiss or a hum over all of it: it can't tell, and never that a right one differs
        hum = lambda a: lambda i: a * np.sin(2 * np.pi * 50 * np.arange(int(.81 * SR)) / SR + i)
        for dirt in (lambda i: .003 * dice.normal(size=int(.81 * SR))), (lambda i: .008 * dice.normal(size=int(.81 * SR))), hum(.005), hum(.025):
            ok, said = self.held([self.wav(f"d{i}", sf.read(f)[0] + dirt(i)) for i, f in enumerate(real)], ours)
            self.assertTrue(not ok and "differs:" not in said and "nothing differs for sure" in said, said)
        ok, said = self.held(real, noisy(ours, "no"))
        self.assertTrue(not ok and "aren't alike" in said, said)
    def test_clipped(self):
        ok, said = self.held([self.wav(f"c{i}", np.clip(sf.read(f)[0], -.2, .2)) for i, f in enumerate(self.files("real", self.tom))], self.files("ours", self.tom, 6, 2))
        self.assertTrue(not ok and "it was clipped" in said and "can't tell: 6 of the real one's strokes are clipped" in said and "aren't alike" not in said, said)

class WhatIsSound(Sound):
    """A file is read by its header, or not at all."""
    def setUp(self):
        self.ours = Hit.files(self, "ours", lambda dice: Hit.tom(self, dice), 4, 2)
        self.real = Hit.files(self, "real", lambda dice: Hit.tom(self, dice), 4)
    def held(self, files): return self.run_it("hit", "--real", *map(str, files), "--ours", *self.ours)
    def rewritten(self, **how):
        out = []
        for i, f in enumerate(self.real):
            x = sf.read(f)[0]; out.append(self.folder / f"re{i}.wav")
            sf.write(out[-1], np.stack([x, x], 1) if how.get("both") else x, SR, subtype=how.get("subtype", "PCM_16"))
        return out
    def test_every_kind_reads_the_same(self):
        self.assertTrue(*self.held(self.real))
        for how in ({}, {"subtype": "PCM_24"}, {"subtype": "PCM_U8"}, {"subtype": "PCM_32"}, {"subtype": "DOUBLE"}, {"both": True}):
            said = self.held(self.rewritten(**how))[1]
            self.assertNotIn("differs:", said, f"{how}\n{said}")
            self.assertRegex(said, r"pitch after 80 ms, Hz +10[01]\.\d")
    def test_a_header_taken_for_sound(self):
        """The whole file, its header too, behind a second header: as in a set of a real drum machine."""
        whole = []
        for i, f in enumerate(self.rewritten()):
            data = f.read_bytes(); whole.append(self.folder / f"two{i}.wav")
            with sf.SoundFile(whole[-1], "w", SR, 1, "PCM_16") as out: out.buffer_write(data[:len(data) // 2 * 2], "int16")
        ok, said = self.held(whole)
        self.assertTrue("a second header" in said and "differs" not in said, said)
        told = lambda said: [l for l in said.splitlines() if "BEWARE" not in l]
        self.assertEqual(told(self.held(self.rewritten())[1]), told(said))
    def test_the_wrong_kind_of_numbers(self):
        for kind in ("<f4", "<i4", ">i2", "<i3", "<f8"):
            out = []
            for i, f in enumerate(self.real):
                x = sf.read(f)[0]; data = (x * 2 ** 31).astype("<i4").view("u1").reshape(-1, 4)[:, 1:].tobytes() if kind == "<i3" else (x if "f" in kind else x * 2. ** (8 * int(kind[2]) - 1)).astype(kind).tobytes(); data = data[:len(data) // 2 * 2]; out.append(self.folder / f"raw{i}.wav")
                with sf.SoundFile(out[-1], "w", SR, 1, "PCM_16") as o: o.buffer_write(data, "int16")
            with self.assertRaisesRegex(SystemExit, "isn't sound"): self.held(out)
    def test_no_header(self):
        for name, data in (("x.raw", b"\0\1" * 9000), ("x.f32", np.ones(9000, "f4").tobytes()), ("x.wav", b"\1\2" * 9000), ("empty.wav", b"")):
            (self.folder / name).write_bytes(data)
            with self.assertRaisesRegex(SystemExit, "isn't a sound file"): self.held([self.folder / name] + self.real[1:])
        with self.assertRaisesRegex(SystemExit, "No such file"): self.held([self.folder / "none.wav"])
    def test_cut_off(self):
        out = self.rewritten(); out[0].write_bytes(out[0].read_bytes()[:20_000])
        self.assertIn("was cut short", self.held(out)[1])
    def test_no_number(self):
        x = sf.read(self.real[0])[0]; x[500] = np.nan; self.real[0] = self.wav("nan", x)
        with self.assertRaisesRegex(SystemExit, "no number"): self.held(self.real)
    def test_pair_reads_it_too(self):
        f = self.rewritten()[0]; data = f.read_bytes(); two = self.folder / "two.wav"
        with sf.SoundFile(two, "w", SR, 1, "PCM_16") as out: out.buffer_write(data[:len(data) // 2 * 2], "int16")
        self.assertIn("a second header", self.run_it("pair", str(f), str(two))[1])

def some_of(tests, which):
    """2/3 is the second of three parts, which hold every test between them."""
    k, n = map(int, which.split("/"))
    flat = lambda s: [t for x in s for t in flat(x)] if isinstance(s, unittest.TestSuite) else [s]
    return unittest.TestSuite(flat(tests)[k - 1::n])
if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--part": sys.exit(not unittest.TextTestRunner().run(some_of(unittest.defaultTestLoader.loadTestsFromModule(sys.modules["__main__"]), sys.argv[2])).wasSuccessful())
    unittest.main()
