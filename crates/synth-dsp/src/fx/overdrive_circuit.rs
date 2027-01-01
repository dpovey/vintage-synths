//! The overdrive pedal's sound path, part by part, as `overdrive` plays it: a follower, a chip that amplifies with two diodes from its output to its input, a tone control round a
//! second chip, and a follower again. Three versions of it are one circuit with other values. `notes/drive-ib79.md` says where each value is from.
//!
//! A chip's output doesn't feel what hangs on it, and its input takes next to nothing, so this is four circuits in a row, each with few parts that bend. They share half the supply,
//! which gives a little with what flows into it: `Half`. `whole` is the same in one piece, for the tests.
use crate::circuit::{Circuit, GROUND, Node};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;
use crate::taper::audio_taper;
use std::f64::consts::TAU;

#[path = "overdrive_code/input.rs"]
mod input_code;
#[path = "overdrive_code/clip.rs"]
mod clip_code;
#[allow(unused_variables)] // nothing in it bends, so its rounds are empty
#[path = "overdrive_code/tone.rs"]
mod tone_code;
#[path = "overdrive_code/output.rs"]
mod output_code;

pub(super) const SUPPLY_V: f64 = 9.0;
/// What the sound swings about: half the supply. It comes from two resistors and a capacitor.
const HALF_V: f64 = 4.5;
const HALF_FARADS: f64 = 47e-6;
/// From the first chip's other input to half the supply, in all versions.
const LEG: f64 = 4.7e3;
/// 1N914: what the usual model of it has.
const DIODE: (f64, f64) = (2.52e-9, 1.752 * 0.02585);
/// 2SC1815: amperes and gain.
const TRANSISTOR: (f64, f64) = (1e-14, 300.0);
/// The 4558 by its data sheet: where it amplifies once, how much it amplifies a steady voltage, and the amperes that each of its inputs gives off. Its speed and how far its output
/// goes change nothing up to 2 V at the jack (`scripts/overdrive_circuit.py chips` and `loud`).
const HERTZ: f64 = 3e6;
const GAIN: f64 = 1e5;
const DRAWS: f64 = 25e-9;
/// For a part that a version doesn't have, so that all three are one list of sums: too much and too little to matter.
const NO_OHMS: f64 = 1e12;
const NO_FARADS: f64 = 1e-14;

pub(super) struct Version {
    /// Into the first follower: ohms and farads, and from there to half the supply.
    input: (f64, f64, f64),
    /// From it to the clipper: farads, and ohms to half the supply.
    coupling: (f64, f64),
    /// What is beside the diodes, with the 4 pF that each of them has itself, and what is left of the feedback with DRIVE at 0.
    beside: f64,
    least: f64,
    /// How many diodes in a row a rising output has to open.
    up: f64,
    /// The low-pass after the clipper: ohms, farads to ground, farads to half the supply and ohms to there.
    dull: (f64, f64, f64, f64),
    /// At TONE's wiper: farads and ohms.
    wiper: (f64, f64),
    /// Round the second chip.
    back: (f64, f64),
    /// Before LEVEL, and at its wiper to half the supply.
    before: f64,
    after: f64,
    /// Into the last follower: the switch and what is in series with it, farads, and ohms to half the supply.
    last: (f64, f64, f64),
    /// Out of it: ohms, farads and ohms to ground.
    out: (f64, f64, f64),
    /// DRIVE and LEVEL.
    pots: (f64, f64),
    /// Each of the two resistors that make half the supply.
    divider: f64,
    /// Whether DRIVE is an audio taper.
    audio: bool,
}
const TONE: f64 = 20e3;
pub(super) const VERSIONS: [Version; 3] = [
    // the first, of about 1980
    Version {
        input: (1e3, 22e-9, 510e3), coupling: (1e-6, 10e3), beside: 59e-12, least: 51e3, up: 1.0, dull: (1e3, 0.22e-6, NO_FARADS, 10e3), wiper: (0.22e-6, 220.0), back: (1e3, NO_FARADS),
        before: 1e3, after: 510e3, last: (100.0, 0.1e-6, 510e3), out: (100.0, 10e-6, 10e3), pots: (500e3, 100e3), divider: 10e3, audio: true,
    },
    // the second, of 1982: other resistors at the output
    Version {
        input: (1e3, 22e-9, 510e3), coupling: (1e-6, 10e3), beside: 59e-12, least: 51e3, up: 1.0, dull: (1e3, 0.22e-6, NO_FARADS, 10e3), wiper: (0.22e-6, 220.0), back: (1e3, NO_FARADS),
        before: 1e3, after: 510e3, last: (100.0, 0.1e-6, 510e3), out: (470.0, 10e-6, 100e3), pots: (500e3, 100e3), divider: 10e3, audio: true,
    },
    // the other maker's, of 1981. It has nothing beside its diodes but what they have themselves, and two in a row have half
    Version {
        input: (10e3, 47e-9, 470e3), coupling: (18e-9, 100e3), beside: 6e-12, least: 33e3, up: 2.0, dull: (10e3, NO_FARADS, 18e-9, NO_OHMS), wiper: (27e-9, 470.0), back: (10e3, 10e-9),
        before: 4.7e3, after: NO_OHMS, last: (22e3, 47e-9, 1e6), out: (1e3, 1e-6, 100e3), pots: (1e6, 10e3), divider: 33e3, audio: false,
    },
];

/// The supply and half of it.
#[derive(Clone, Copy)]
struct Rails { supply: Node, half: Node }

/// Gives the first chip's input.
fn input_stage(c: &mut Circuit, v: &Version, input: Node, r: Rails) -> Node {
    let [a, base, emitter, plus] = std::array::from_fn(|_| c.node());
    c.capacitor(input, a, v.input.1);
    c.resistor(a, base, v.input.0);
    c.resistor(base, r.half, v.input.2);
    c.npn_follower(base, r.supply, emitter, TRANSISTOR.0, TRANSISTOR.1);
    c.resistor(emitter, GROUND, 10e3);
    c.capacitor(emitter, plus, v.coupling.0);
    c.resistor(plus, r.half, v.coupling.1);
    plus
}
/// Gives the chip's output, its other input, the one end of `LEG` and the pot.
fn clipper(c: &mut Circuit, v: &Version, plus: Node, r: Rails) -> (Node, [Node; 2], Which) {
    let [minus, leg, back, inside, out] = std::array::from_fn(|_| c.node());
    c.resistor(r.half, leg, LEG);
    c.capacitor(leg, minus, 47e-9);
    c.capacitor(minus, out, v.beside);
    c.resistor(minus, back, v.least);
    let drive = c.swept(back, out, v.pots.0);
    // two in a row are one that takes twice the volts for the same current
    c.diode(out, minus, DIODE.0, v.up * DIODE.1);
    c.diode(minus, out, DIODE.0, DIODE.1);
    // the chip: the volts between its inputs charge a capacitor, and its output has that capacitor's
    let siemens = TAU * HERTZ * 10e-12;
    c.capacitor(inside, GROUND, 10e-12);
    c.resistor(inside, r.half, GAIN / siemens);
    c.transistors.push((plus, inside, minus, -siemens));
    c.transistors.push((plus, GROUND, minus, siemens));
    c.amplifier(inside, out, out);
    (out, [minus, leg], drive)
}
/// Gives the second chip's output, its input, and the pot from its first end to the wiper and from there on.
fn tone_stage(c: &mut Circuit, v: &Version, from: Node, r: Rails) -> ([Node; 2], [Which; 2]) {
    let [plus, minus, wiper, leg, out] = std::array::from_fn(|_| c.node());
    c.resistor(from, plus, v.dull.0);
    c.capacitor(plus, GROUND, v.dull.1);
    c.capacitor(plus, r.half, v.dull.2);
    c.resistor(plus, r.half, v.dull.3);
    let tone = [c.swept(plus, wiper, 0.5 * TONE), c.swept(wiper, minus, 0.5 * TONE)];
    c.capacitor(wiper, leg, v.wiper.0);
    c.resistor(leg, GROUND, v.wiper.1);
    c.resistor(minus, out, v.back.0);
    c.capacitor(minus, out, v.back.1);
    c.amplifier(plus, minus, out);
    ([out, plus], tone)
}
/// Gives the jack, LEVEL's wiper, and the pot from its live end to the wiper and from there on.
fn output_stage(c: &mut Circuit, v: &Version, from: Node, r: Rails) -> ([Node; 2], [Which; 2]) {
    let [a, top, wiper, b, base, emitter, d, out] = std::array::from_fn(|_| c.node());
    c.capacitor(from, a, 1e-6);
    c.resistor(a, top, v.before);
    let level = [c.swept(top, wiper, 0.5 * v.pots.1), c.swept(wiper, r.half, 0.5 * v.pots.1)];
    c.resistor(wiper, r.half, v.after);
    c.resistor(wiper, b, v.last.0);
    c.capacitor(b, base, v.last.1);
    c.resistor(base, r.half, v.last.2);
    c.npn_follower(base, r.supply, emitter, TRANSISTOR.0, TRANSISTOR.1);
    c.resistor(emitter, GROUND, 10e3);
    c.resistor(emitter, d, v.out.0);
    c.capacitor(d, out, v.out.1);
    c.resistor(out, GROUND, v.out.2);
    ([out, wiper], level)
}

/// Half the supply as the four see it: what flows through the resistors that end there charges its capacitor. That is slow, so each of the four can take it as it was a step ago.
/// The followers' bases have resistors there too. They move as the resistor after the first and LEVEL's wiper do, all but the lowest notes, so those two stand for them.
struct Half {
    /// How far it is from where it rests, left and right.
    volts: [f64; 2],
    /// What an ampere does to it in a step, and how much of it stays.
    charged: f64,
    stays: f64,
    /// Siemens from the first chip's input, from `LEG`, from the second chip's input and from LEVEL's wiper.
    from: [f64; 4],
    /// The capacitor from the second chip's input, as a share of its own, and the volts there a step ago.
    share: f64,
    last: [f64; 2],
}
impl Half {
    fn new(v: &Version, sample_rate: f64) -> Self {
        let charged = 1.0 / (HALF_FARADS * sample_rate);
        Self { volts: [0.0; 2], charged, stays: 1.0 - charged * 2.0 / v.divider, from: [1.0 / v.coupling.1 + 1.0 / v.input.2, 1.0 / LEG, 1.0 / v.dull.3, 0.0], share: v.dull.2 / HALF_FARADS, last: [0.0; 2] }
    }
    fn clear(&mut self) {
        (self.volts, self.last) = ([0.0; 2], [0.0; 2]);
    }
    /// The volts at the other ends of those resistors. The first rests at `first`, the others at half the supply.
    /// Written out, as the same with iterators took longer by far.
    #[inline]
    fn step(&mut self, ends: [[f64; 2]; 4], first: f64) {
        let [a, b, c, d] = self.from;
        let keeps = self.stays - (a + b + c + d) * self.charged;
        for l in 0..2 {
            let third = ends[2][l] - HALF_V;
            let amperes = (ends[0][l] - first) * a + (ends[1][l] - HALF_V) * b + third * c + (ends[3][l] - HALF_V) * d;
            self.volts[l] = self.volts[l] * keeps + amperes * self.charged + (third - self.last[l]) * self.share;
            self.last[l] = third;
        }
    }
}

/// What the pots' positions, 0 to 1, make of their ohms: `[drive, tone's two halves, level's two]`, in siemens.
fn siemens(v: &Version, [drive, tone, level]: [f64; 3]) -> [f64; 5] {
    let audio = |x: f64| audio_taper(x as f32) as f64;
    let drive = if v.audio { audio(drive) } else { drive };
    // slow at both ends, where the most happens: an audio taper up to the middle, and the same the other way round from there
    let tone = if tone < 0.5 { 0.5 * audio(2.0 * tone) } else { 1.0 - 0.5 * audio(2.0 - 2.0 * tone) };
    let [d, t, l] = [drive, tone, level].map(|x| x.clamp(1e-4, 1.0 - 1e-4));
    [v.pots.0 * d, TONE * t, TONE * (1.0 - t), v.pots.1 * (1.0 - l), v.pots.1 * l].map(|x| 1.0 / x)
}
/// Where the clipper's output rests, from half the supply: what its input gives off has to get through the feedback, and that depends on DRIVE. And in how many seconds
/// it gets there after DRIVE has moved, to a factor e, as the capacitor beside the diodes lets it.
fn rests(v: &Version, drive: f64) -> (f64, f64) {
    let ohms = v.least + 1.0 / drive;
    let (mut x, mut siemens) = (DRAWS * ohms, 0.0);
    // it bends upwards, so from above this only comes nearer
    for _ in 0..8 {
        let (down, up) = ((x / DIODE.1).exp(), (-x / (v.up * DIODE.1)).exp());
        let left = x / ohms + DIODE.0 * (down - up) - DRAWS;
        siemens = 1.0 / ohms + DIODE.0 * (down / DIODE.1 + up / (v.up * DIODE.1));
        x -= left / siemens;
    }
    (DRAWS * v.coupling.1 - x, v.beside / siemens)
}

/// Left and right through one such circuit each, with the same knobs.
pub(super) struct Path {
    version: &'static Version,
    pub(super) input: Steps<2>,
    pub(super) clip: Steps<2>,
    pub(super) tone: Steps<2>,
    pub(super) output: Steps<2>,
    drive: Which,
    tones: [Which; 2],
    levels: [Which; 2],
    half: Half,
    /// Where the clipper's output rests now, where it is on its way to, and how much of the way it goes in a step. And the same after `clear`, which goes back to DRIVE as drawn.
    rest: f64,
    to: f64,
    glide: f64,
    first: f64,
    seconds: f64,
}
impl Path {
    pub(super) fn new(version: usize, sample_rate: f64) -> Self {
        let v = &VERSIONS[version];
        let start = || { let mut c = Circuit::default(); let r = Rails { supply: c.source(), half: c.source() }; let from = c.source(); (c, r, from) };
        let given = [HALF_V, SUPPLY_V, HALF_V, DRAWS];
        let sources = |r: Rails, from: Node| [In::Volts(from), In::Volts(r.supply), In::Volts(r.half)];
        let whole = "every node has a way through fixed parts";

        let (mut c, r, from) = start();
        let out = input_stage(&mut c, v, from, r);
        let [a, b, d] = sources(r, from);
        let mut input = Steps::at_rest(Some(input_code::WRITTEN), &c, &[a, b, d, In::Amps(out)], &[Out::Volts(out, GROUND)], sample_rate, &[0.0, SUPPLY_V, HALF_V, DRAWS]).expect(whole);

        let (mut c, r, from) = start();
        let (out, [minus, leg], drive) = clipper(&mut c, v, from, r);
        let [a, _, d] = sources(r, from);
        let clip = Steps::at_rest(Some(clip_code::WRITTEN), &c, &[a, d, In::Amps(minus)], &[Out::Volts(out, GROUND), Out::Volts(leg, GROUND)], sample_rate, &[HALF_V + DRAWS * v.coupling.1, HALF_V, DRAWS]).expect(whole);

        let (mut c, r, from) = start();
        let ([out, plus], tones) = tone_stage(&mut c, v, from, r);
        let [a, _, d] = sources(r, from);
        let tone = Steps::at_rest(Some(tone_code::WRITTEN), &c, &[a, d], &[Out::Volts(out, GROUND), Out::Volts(plus, GROUND)], sample_rate, &[HALF_V, HALF_V]).expect(whole);

        let (mut c, r, from) = start();
        let ([out, wiper], levels) = output_stage(&mut c, v, from, r);
        let mut output = Steps::at_rest(Some(output_code::WRITTEN), &c, &sources(r, from), &[Out::Volts(out, GROUND), Out::Volts(wiper, GROUND)], sample_rate, &given[..3]).expect(whole);
        for s in [&mut input, &mut output] { s.opens_at(1e-7) }
        let first = rests(v, 1.0 / v.pots.0).0;
        let mut path = Self { version: v, input, clip, tone, output, drive, tones, levels, half: Half::new(v, sample_rate), rest: first, to: first, glide: 1.0, first, seconds: 1.0 / sample_rate };
        path.clip.opens_at(1e-7);
        path.turn([0.5; 3]);
        path.settle();
        path
    }
    /// How far DRIVE, TONE and LEVEL are, 0 to 1.
    pub(super) fn turn(&mut self, turned: [f64; 3]) {
        let [drive, t0, t1, l0, l1] = siemens(self.version, turned);
        for l in 0..2 {
            self.clip.size(self.drive, l, drive);
            for (which, x) in self.tones.into_iter().zip([t0, t1]) { self.tone.size(which, l, x) }
            for (which, x) in self.levels.into_iter().zip([l0, l1]) { self.output.size(which, l, x) }
        }
        self.half.from[3] = l1 + 1.0 / self.version.after + 1.0 / self.version.last.2;
        let (to, seconds) = rests(self.version, drive);
        (self.to, self.glide) = (to, 1.0 - (-self.seconds / seconds).exp());
    }
    /// Lets the clipper come to rest where DRIVE is now, unheard. After `turn`, when nothing plays: `clear` goes back to DRIVE as drawn, and from there it would be heard to move.
    pub(super) fn settle(&mut self) {
        self.half.clear();
        for l in 0..2 {
            self.clip.input(0, l, HALF_V + DRAWS * self.version.coupling.1);
            self.clip.input(1, l, HALF_V);
        }
        // nine times what the capacitor from the chip's other input to half the supply needs
        for _ in 0..(2e-3 / self.seconds) as usize { self.clip.process() }
        self.rest = self.to;
    }
    /// Volts at one jack, left and right, and at the other.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        let half = self.half.volts.map(|x| HALF_V + x);
        // `at`: which of a circuit's inputs half the supply is
        let through = |s: &mut Steps<2>, x: [f64; 2], at: usize| { for l in 0..2 { s.input(0, l, x[l]); s.input(at, l, half[l]) } s.process(); s.output(0) };
        let plus = through(&mut self.input, volts, 2);
        // turned, DRIVE would move the steady volts here and thump. What follows is linear up to the last capacitor, so taking them away changes nothing else
        self.rest += (self.to - self.rest) * self.glide;
        let clipped = through(&mut self.clip, plus, 1).map(|x| x - self.rest);
        let toned = through(&mut self.tone, clipped, 1);
        let out = through(&mut self.output, toned, 2);
        let legs = [plus, self.clip.output(1), self.tone.output(1), self.output.output(1)];
        self.half.step(legs, HALF_V + DRAWS * self.version.coupling.1);
        out
    }
    /// As it is when nothing has played for long.
    pub(super) fn clear(&mut self) {
        for s in [&mut self.input, &mut self.clip, &mut self.tone, &mut self.output] { s.reset() }
        self.half.clear();
        self.rest = self.first;
    }
    /// Samples that needed the slow way, and that weren't solved.
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [&self.input, &self.clip, &self.tone, &self.output].iter().fold([0; 2], |a, s| [a[0] + s.strayed, a[1] + s.missed])
    }
}

/// All of it as one circuit: its inputs and outputs, what the inputs are given, and the pots as `siemens` has them.
#[cfg(test)]
pub(super) fn whole(version: usize) -> (Circuit, Vec<In>, [Out; 1], [f64; 4], [Which; 5]) {
    let (v, mut c) = (&VERSIONS[version], Circuit::default());
    let (input, r) = (c.source(), Rails { supply: c.source(), half: c.node() });
    c.resistor(r.supply, r.half, v.divider);
    c.resistor(r.half, GROUND, v.divider);
    c.capacitor(r.half, GROUND, HALF_FARADS);
    let plus = input_stage(&mut c, v, input, r);
    let (clipped, [minus, _], drive) = clipper(&mut c, v, plus, r);
    let ([toned, _], tone) = tone_stage(&mut c, v, clipped, r);
    let ([out, _], level) = output_stage(&mut c, v, toned, r);
    let inputs = vec![In::Volts(input), In::Volts(r.supply), In::Amps(plus), In::Amps(minus)];
    (c, inputs, [Out::Volts(out, GROUND)], [0.0, SUPPLY_V, DRAWS, DRAWS], [drive, tone[0], tone[1], level[0], level[1]])
}
#[cfg(test)]
pub(super) fn netlist(version: usize, turned: [f64; 3]) -> String {
    let (mut c, inputs, outputs, given, pots) = whole(version);
    for (which, x) in pots.into_iter().zip(siemens(&VERSIONS[version], turned)) { c.resize(which, x) }
    c.netlist(&inputs, &outputs, &given)
}
/// The one in one piece, solved.
#[cfg(test)]
pub(super) fn in_one(version: usize, turned: [f64; 3], sample_rate: f64) -> Steps<1> {
    let (mut c, inputs, outputs, given, pots) = whole(version);
    for (which, x) in pots.into_iter().zip(siemens(&VERSIONS[version], turned)) { c.resize(which, x) }
    let mut s = Steps::at_rest(None, &c, &inputs, &outputs, sample_rate, &given).unwrap();
    s.opens_at(1e-7);
    s
}
