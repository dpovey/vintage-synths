//! The overdrive pedal's sound path, part by part, as `overdrive` plays it: a follower, a chip that amplifies with two diodes from its output to its input, a tone control round a
//! second chip, and a follower again. Three versions of it are all but one circuit with other values, whose parts are
//! in `circuits/driveib79`. `notes/drive-ib79.md` says where each value is from.
//!
//! A chip's output doesn't feel what hangs on it, and its input takes next to nothing, so this is four circuits in a row, each with few parts that bend. They share half the supply,
//! which gives a little with what flows into it: `Half`. `whole` is the same in one piece, for the tests.
use crate::{board::{Board, VT}, circuit::GROUND, parts::{Part, Parts}};
#[cfg(test)]
use crate::circuit::Circuit;
use crate::solver::{In, Which};
#[cfg(test)]
use crate::solver::Out;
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

/// What the 4558 has by its data sheet, beside the speed that is in the lists: how much it amplifies a steady voltage, and the amperes that each of its inputs gives off. Its speed and how
/// far its output goes change nothing up to 2 V at the jack (`scripts/overdrive_circuit.py chips` and `loud`).
const GAIN: f64 = 1e5;
const DRAWS: f64 = 25e-9;
/// For a part that a version doesn't have, so that all three are one list of sums: too much and too little to matter.
const NO_OHMS: f64 = 1e12;
const NO_FARADS: f64 = 1e-14;
/// What a diode has by itself. Two in a row have half.
const DIODE_FARADS: f64 = 4e-12;
/// Half the supply, which the sound swings about. Each of the four pieces takes it as given.
const HALF: &str = "half-supply";

/// What each part of a list is here. Nothing for one that it doesn't have.
pub(super) struct Names {
    text: &'static str,
    /// Half the supply's two resistors, from the supply and to ground, and its capacitor.
    half: &'static str,
    /// The four pieces.
    pieces: [&'static str; 4],
    /// Into the first follower: capacitor and resistor. They are in a row, so the sound is the same whichever comes first.
    input: [&'static str; 2],
    followers: [&'static str; 2],
    /// The first base's resistor to half the supply, the first chip's, and the one at the foot of its feedback.
    feeds: [&'static str; 3],
    chips: [&'static str; 2],
    /// What is beside the diodes, what is left of the feedback with DRIVE at 0, and the diodes that a rising output has to open.
    beside: &'static str,
    least: &'static str,
    up: &'static [&'static str],
    /// The low-pass after the clipper: farads to ground, farads to half the supply and ohms to there. And the farads round the second chip.
    dull: [&'static str; 3],
    back: &'static str,
    /// From LEVEL's wiper to half the supply, and from there to the last follower's capacitor: a transistor that is on, or a resistor. And that follower's ohms to half the supply.
    after: &'static str,
    on: &'static str,
    last: &'static str,
}
const TS: Names = Names {
    text: include_str!("../../../../circuits/driveib79/ts.txt"),
    half: "R33 R32 C16",
    pieces: ["C1 R1 R2 Q1 R3 C2 R5", "IC1A R4 C3 R6 DRIVE C4 D1 D2", "R7 C5 R9 TONE C6 R8 R10 IC1B", "C7 R11 LEVEL Q2 R17 C8 R12 Q3 R13 R14 C9 R15"],
    input: ["C1", "R1"], followers: ["Q1", "Q3"], feeds: ["R2", "R5", "R4"], chips: ["IC1A", "IC1B"], beside: "C4", least: "R6", up: &["D1"], dull: ["C5", "", "R9"], back: "",
    after: "R17", on: "Q2", last: "R12",
};
const SD: Names = Names {
    text: include_str!("../../../../circuits/driveib79/sd1.txt"),
    half: "R18 R19 C11",
    pieces: ["R1 C1 R2 Q5 R3 C2 R4", "ICa R6 C3 R5 DRIVE D6 D5 D4", "R7 C4 TONE C5 R8 R9 C6 ICb", "C7 R10 LEVEL R11 C8 R12 Q6 R15 R16 C10 R17"],
    input: ["C1", "R1"], followers: ["Q5", "Q6"], feeds: ["R2", "R4", "R6"], chips: ["ICa", "ICb"], beside: "", least: "R5", up: &["D6", "D5"], dull: ["", "C4", ""], back: "C6",
    after: "", on: "R11", last: "R12",
};
/// The first, of about 1980; the second, of 1982, with other resistors at the output; the other maker's, of 1981.
pub(super) const VERSIONS: [(&Names, Option<&str>); 3] = [(&TS, Some("ts808")), (&TS, Some("ts9")), (&SD, None)];
fn parts(version: usize) -> Parts {
    let (names, which) = VERSIONS[version];
    which.map_or_else(|| Parts::read(names.text), |v| Parts::version(names.text, v))
}

/// What the sums beside the circuits need of a version's parts.
struct Values {
    supply: f64,
    /// Volts of half the supply, what its two resistors conduct together, and its farads.
    half: f64,
    divider: f64,
    farads: f64,
    /// DRIVE, TONE and LEVEL, and whether DRIVE is an audio taper.
    pots: [f64; 3],
    audio: bool,
    /// Ohms, as `Names` has them.
    feeds: [f64; 3],
    least: f64,
    after: f64,
    last: f64,
    /// Farads beside the diodes, with their own.
    beside: f64,
    /// A diode's amperes and volts, and how many of them a rising output has to open.
    diode: (f64, f64),
    up: f64,
    /// From the second chip's input to half the supply: farads and ohms.
    dull: (f64, f64),
}
impl Values {
    fn new(version: usize) -> Self {
        let (list, n) = (parts(version), VERSIONS[version].0);
        let ohms = |name: &str| if name.is_empty() { NO_OHMS } else { list.part(name).number() };
        let farads = |name: &str| if name.is_empty() { NO_FARADS } else { list.part(name).number() };
        let half: Vec<f64> = n.half.split(' ').map(|name| list.part(name).number()).collect();
        let (supply, &[above, below, c]) = (list.supplies()[0].1, &half[..]) else { unreachable!("three parts") };
        // the sums beside the circuits know where these are
        let places = [(n.feeds[0], ["base1", HALF]), (n.feeds[1], ["chip1-plus", HALF]), (n.feeds[2], [HALF, "chip1-foot"]), (n.least, ["chip1-minus", "drive"]), (n.last, ["base2", HALF])];
        for (name, ends) in places { assert!(lies(list.part(name), ends), "{name} isn't between {} and {}", ends[0], ends[1]) }
        for (name, ends) in n.half.split(' ').zip([[list.supplies()[0].0, HALF], [HALF, "gnd"], [HALF, "gnd"]]) { assert!(lies(list.part(name), ends), "{name} doesn't make half the supply") }
        let (diode, up) = (list.part(n.up[0]), n.up.len() as f64);
        Self {
            supply, half: supply * below / (above + below), divider: 1.0 / above + 1.0 / below, farads: c,
            pots: ["DRIVE", "TONE", "LEVEL"].map(ohms), audio: list.part("DRIVE").taper() == "A",
            feeds: n.feeds.map(ohms), least: ohms(n.least), after: ohms(n.after), last: ohms(n.last),
            beside: if n.beside.is_empty() { 0.0 } else { farads(n.beside) } + DIODE_FARADS * (1.0 + 1.0 / up),
            diode: (diode.of_type("is"), diode.of_type("slope") * VT), up, dull: (farads(n.dull[1]), ohms(n.dull[2])),
        }
    }
}
/// A list in its four pieces. They share half the supply, whose own three parts aren't in any.
fn pieces(version: usize) -> [Parts; 4] {
    let n = VERSIONS[version].0;
    parts(version).cut(n.pieces, &[(n.half, "it is solved beside them: `Half`")])
}
/// Whether a part lies between these two, either way round. The nets are typed here, as a version without the part has something there too, so the list's have to be the same.
fn lies(p: &Part, [x, y]: [&str; 2]) -> bool {
    p.ends == [x, y] || p.ends == [y, x]
}
/// A capacitor of the list between these two, or next to nothing.
fn capacitor(b: &mut Board, list: &Parts, name: &str, ends: [&'static str; 2]) {
    let [x, y] = ends;
    if name.is_empty() { b.stray(x, y, NO_FARADS); return }
    let p = list.take(name);
    assert!(lies(p, ends), "{name} isn't between {x} and {y}");
    b.c(x, y, p.number());
}
/// The same of a resistor.
fn resistor(b: &mut Board, list: &Parts, name: &str, ends: [&'static str; 2]) {
    let [x, y] = ends;
    if name.is_empty() { return b.leak(x, y, NO_OHMS) }
    let p = list.take(name);
    assert!(lies(p, ends), "{name} isn't between {x} and {y}");
    b.r(x, y, p.number());
}

/// From the jack to the first chip's input.
fn input_stage(b: &mut Board, n: &Names, list: Parts) {
    // the SD-1 has them the other way about, which is the same for the sound, as nothing else hangs between them: so both are solved as the TS has them
    let (row, [c, r]) = ([["input", "coupled1"], ["coupled1", "base1"]], n.input.map(|name| list.take(name)));
    assert!(lies(c, row[0]) && lies(r, row[1]) || lies(r, row[0]) && lies(c, row[1]), "{} and {} aren't in a row from the jack to the first base", c.name, r.name);
    b.c(row[0][0], row[0][1], c.number());
    b.r(row[1][0], row[1][1], r.number());
    list.real_follower(b, n.followers[0]);
    list.place(b, &[]);
}
/// To the chip's output. Gives DRIVE.
fn clipper(b: &mut Board, n: &Names, v: &Values, list: Parts) -> Which {
    let drive = list.track(b, "DRIVE", if v.audio { "A" } else { "B" }).0;
    b.stands(drive, 1.0 / v.pots[0]);
    let [minus, plus, out, inside] = ["chip1-minus", "chip1-plus", "chip1-out", "inside"].map(|net| b.at(net));
    // with what the diodes have themselves
    let own = DIODE_FARADS * (1.0 + 1.0 / v.up);
    let round = ["chip1-minus", "chip1-out"];
    if n.beside.is_empty() { b.stray(round[0], round[1], own); } else {
        let c = list.take(n.beside);
        assert!(lies(c, round), "{} isn't beside the diodes", c.name);
        b.c(round[0], round[1], c.number() + own);
    }
    // two in a row are one that takes twice the volts for the same current
    let mut at = "chip1-out";
    for name in n.up {
        let d = list.take(name);
        assert!(d.value == list.part(n.up[0]).value, "{name} is another diode");
        assert!(d.kind == "diode" && d.ends[0] == at, "{name} doesn't lead on from {at}");
        at = d.ends[1];
    }
    assert!(at == "chip1-minus", "the diodes lead to {at}");
    b.c.diode(out, minus, list.part(n.up[0]).of_type("is"), v.up * v.diode.1);
    // the chip: the volts between its inputs charge a capacitor, and its output has that capacitor's
    let farads = 10e-12;
    let chip = list.take(n.chips[0]);
    assert!(chip.ends == ["chip1-plus", "chip1-minus", "chip1-out"], "{} is wired otherwise", chip.name);
    let siemens = TAU * chip.number() * farads;
    b.stray("inside", "gnd", farads);
    b.leak("inside", HALF, GAIN / siemens);
    b.c.transistors.push((plus, inside, minus, -siemens));
    b.c.transistors.push((plus, GROUND, minus, siemens));
    b.c.amplifier(inside, out, out);
    list.place(b, &[]);
    drive
}
/// To the second chip's output. Gives TONE, from the second chip's first input to the wiper and from there on.
fn tone_stage(b: &mut Board, n: &Names, list: Parts) -> [Which; 2] {
    let ([on, first], ohms) = list.divider(b, "TONE", "B");
    for which in [first, on] { b.stands(which, 2.0 / ohms) }
    capacitor(b, &list, n.dull[0], ["chip2-plus", "gnd"]);
    capacitor(b, &list, n.dull[1], ["chip2-plus", HALF]);
    resistor(b, &list, n.dull[2], ["chip2-plus", HALF]);
    capacitor(b, &list, n.back, ["chip2-minus", "chip2-out"]);
    list.ideal(b, n.chips[1]);
    list.place(b, &[]);
    [first, on]
}
/// To the other jack. Gives LEVEL, from its live end to the wiper and from there on.
fn output_stage(b: &mut Board, n: &Names, list: Parts) -> [Which; 2] {
    let (level, ohms) = list.divider(b, "LEVEL", "B");
    for which in level { b.stands(which, 2.0 / ohms) }
    // on the trace it is behind the transistor that is on, whose 100 ohms are nothing beside it. Here `Half` has it at the wiper
    if n.after.is_empty() { b.leak("level-wiper", HALF, NO_OHMS) } else {
        let r = list.take(n.after);
        assert!(lies(r, ["switched", HALF]), "{} isn't behind the transistor", r.name);
        b.r("level-wiper", HALF, r.number());
    }
    // a transistor that is on, whose third end is what switches it, or a resistor
    let on = list.take(n.on);
    assert!(lies(&Part { ends: on.ends[..2].to_vec(), ..on.clone() }, ["level-wiper", "switched"]), "{} isn't between LEVEL and the last follower", on.name);
    b.r("level-wiper", "switched", on.number());
    list.real_follower(b, n.followers[1]);
    list.place(b, &[]);
    level
}

/// Half the supply as the four see it: what flows through the resistors that end there charges its capacitor. That is slow, so each of the four can take it as it was a step ago.
/// The followers' bases have resistors there too. They move as the resistor after the first and LEVEL's wiper do, all but the lowest notes, so those two stand for them.
struct Half {
    rests: f64,
    /// How far it is from where it rests, left and right.
    volts: [f64; 2],
    /// What an ampere does to it in a step, and how much of it stays.
    charged: f64,
    stays: f64,
    /// Siemens from the first chip's input, from the foot of its feedback, from the second chip's input and from LEVEL's wiper.
    from: [f64; 4],
    /// The capacitor from the second chip's input, as a share of its own, and the volts there a step ago.
    share: f64,
    last: [f64; 2],
}
impl Half {
    fn new(v: &Values, sample_rate: f64) -> Self {
        let charged = 1.0 / (v.farads * sample_rate);
        let [base, plus, leg] = v.feeds;
        Self { rests: v.half, volts: [0.0; 2], charged, stays: 1.0 - charged * v.divider, from: [1.0 / plus + 1.0 / base, 1.0 / leg, 1.0 / v.dull.1, 0.0], share: v.dull.0 / v.farads, last: [0.0; 2] }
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
            let third = ends[2][l] - self.rests;
            let amperes = (ends[0][l] - first) * a + (ends[1][l] - self.rests) * b + third * c + (ends[3][l] - self.rests) * d;
            self.volts[l] = self.volts[l] * keeps + amperes * self.charged + (third - self.last[l]) * self.share;
            self.last[l] = third;
        }
    }
}

/// What the pots' positions, 0 to 1, make of their ohms: `[drive, tone's two halves, level's two]`, in siemens.
fn siemens(v: &Values, [drive, tone, level]: [f64; 3]) -> [f64; 5] {
    let audio = |x: f64| audio_taper(x as f32) as f64;
    let drive = if v.audio { audio(drive) } else { drive };
    // slow at both ends, where the most happens: an audio taper up to the middle, and the same the other way round from there
    let tone = if tone < 0.5 { 0.5 * audio(2.0 * tone) } else { 1.0 - 0.5 * audio(2.0 - 2.0 * tone) };
    let [d, t, l] = [drive, tone, level].map(|x| x.clamp(1e-4, 1.0 - 1e-4));
    [v.pots[0] * d, v.pots[1] * t, v.pots[1] * (1.0 - t), v.pots[2] * (1.0 - l), v.pots[2] * l].map(|x| 1.0 / x)
}
/// Where the clipper's output rests, from half the supply: what its input gives off has to get through the feedback, and that depends on DRIVE. And in how many seconds
/// it gets there after DRIVE has moved, to a factor e, as the capacitor beside the diodes lets it.
fn rests(v: &Values, drive: f64) -> (f64, f64) {
    let (ohms, (amperes, volts)) = (v.least + 1.0 / drive, v.diode);
    let (mut x, mut siemens) = (DRAWS * ohms, 0.0);
    // it bends upwards, so from above this only comes nearer
    for _ in 0..8 {
        let (down, up) = ((x / volts).exp(), (-x / (v.up * volts)).exp());
        let left = x / ohms + amperes * (down - up) - DRAWS;
        siemens = 1.0 / ohms + amperes * (down / volts + up / (v.up * volts));
        x -= left / siemens;
    }
    (DRAWS * v.feeds[1] - x, v.beside / siemens)
}

/// Left and right through one such circuit each, with the same knobs.
pub(super) struct Path {
    values: Values,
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
        let (v, n, [input, clip, tone, output]) = (Values::new(version), VERSIONS[version].0, pieces(version));
        let whole = "every node has a way through fixed parts";
        // a piece's board, where the sound comes in, and its supplies if it has one and the half
        let start = |list: &Parts, from: &'static str| {
            let mut b = list.board();
            let (from, half) = (In::Volts(b.source(from)), In::Volts(b.source(HALF)));
            let supply = list.supplies().first().map(|s| In::Volts(b.at(s.0)));
            (b, from, supply, half)
        };
        // what the first chip's input rests at
        let plus = v.half + DRAWS * v.feeds[1];

        let (mut b, from, supply, half) = start(&input, "input");
        input_stage(&mut b, n, input);
        let inputs = [from, supply.expect("the follower's"), half, In::Amps(b.at("chip1-plus"))];
        let out = b.volts("chip1-plus");
        let mut input = Steps::at_rest(Some(input_code::WRITTEN), &b.c, &inputs, &[out], sample_rate, &[0.0, v.supply, v.half, DRAWS]).expect(whole);

        let (mut b, from, _, half) = start(&clip, "chip1-plus");
        let drive = clipper(&mut b, n, &v, clip);
        let inputs = [from, half, In::Amps(b.at("chip1-minus"))];
        let out = [b.volts("chip1-out"), b.volts("chip1-foot")];
        let clip = Steps::at_rest(Some(clip_code::WRITTEN), &b.c, &inputs, &out, sample_rate, &[plus, v.half, DRAWS]).expect(whole);

        let (mut b, from, _, half) = start(&tone, "chip1-out");
        let tones = tone_stage(&mut b, n, tone);
        let out = [b.volts("chip2-out"), b.volts("chip2-plus")];
        let tone = Steps::at_rest(Some(tone_code::WRITTEN), &b.c, &[from, half], &out, sample_rate, &[v.half; 2]).expect(whole);

        let (mut b, from, supply, half) = start(&output, "chip2-out");
        let levels = output_stage(&mut b, n, output);
        let out = [b.volts("output"), b.volts("level-wiper")];
        let mut output = Steps::at_rest(Some(output_code::WRITTEN), &b.c, &[from, supply.expect("the follower's"), half], &out, sample_rate, &[v.half, v.supply, v.half]).expect(whole);
        for s in [&mut input, &mut output] { s.opens_at(1e-7) }
        let first = rests(&v, 1.0 / v.pots[0]).0;
        let mut path = Self { half: Half::new(&v, sample_rate), values: v, input, clip, tone, output, drive, tones, levels, rest: first, to: first, glide: 1.0, first, seconds: 1.0 / sample_rate };
        path.clip.opens_at(1e-7);
        path.turn([0.5; 3]);
        path.settle();
        path
    }
    /// How far DRIVE, TONE and LEVEL are, 0 to 1.
    pub(super) fn turn(&mut self, turned: [f64; 3]) {
        let [drive, t0, t1, l0, l1] = siemens(&self.values, turned);
        for l in 0..2 {
            self.clip.size(self.drive, l, drive);
            for (which, x) in self.tones.into_iter().zip([t0, t1]) { self.tone.size(which, l, x) }
            for (which, x) in self.levels.into_iter().zip([l0, l1]) { self.output.size(which, l, x) }
        }
        self.half.from[3] = l1 + 1.0 / self.values.after + 1.0 / self.values.last;
        let (to, seconds) = rests(&self.values, drive);
        (self.to, self.glide) = (to, 1.0 - (-self.seconds / seconds).exp());
    }
    /// Lets the clipper come to rest where DRIVE is now, unheard. After `turn`, when nothing plays: `clear` goes back to DRIVE as drawn, and from there it would be heard to move.
    pub(super) fn settle(&mut self) {
        self.half.clear();
        for l in 0..2 {
            self.clip.input(0, l, self.values.half + DRAWS * self.values.feeds[1]);
            self.clip.input(1, l, self.values.half);
        }
        // nine times what the capacitor from the chip's other input to half the supply needs
        for _ in 0..(2e-3 / self.seconds) as usize { self.clip.process() }
        self.rest = self.to;
    }
    /// Volts at one jack, left and right, and at the other.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        let half = self.half.volts.map(|x| self.values.half + x);
        // `at`: which of a circuit's inputs half the supply is
        let through = |s: &mut Steps<2>, x: [f64; 2], at: usize| { for l in 0..2 { s.input(0, l, x[l]); s.input(at, l, half[l]) } s.process(); s.output(0) };
        let plus = through(&mut self.input, volts, 2);
        // turned, DRIVE would move the steady volts here and thump. What follows is linear up to the last capacitor, so taking them away changes nothing else
        self.rest += (self.to - self.rest) * self.glide;
        let clipped = through(&mut self.clip, plus, 1).map(|x| x - self.rest);
        let toned = through(&mut self.tone, clipped, 1);
        let out = through(&mut self.output, toned, 2);
        let legs = [plus, self.clip.output(1), self.tone.output(1), self.output.output(1)];
        self.half.step(legs, self.values.half + DRAWS * self.values.feeds[1]);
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
    let (v, n, list) = (Values::new(version), VERSIONS[version].0, parts(version));
    let mut b = list.board();
    let (input, supply) = (b.source(list.edge("IN")), b.at(list.supplies()[0].0));
    for name in n.half.split(' ') {
        let p = list.part(name);
        if p.kind == "resistor" { b.r(p.ends[0], p.ends[1], p.number()) } else { b.c(p.ends[0], p.ends[1], p.number()); }
    }
    let [one, two, three, four] = pieces(version);
    input_stage(&mut b, n, one);
    let drive = clipper(&mut b, n, &v, two);
    let tone = tone_stage(&mut b, n, three);
    let level = output_stage(&mut b, n, four);
    let (out, plus, minus) = (b.volts(list.edge("OUT")), b.at("chip1-plus"), b.at("chip1-minus"));
    (b.c, vec![In::Volts(input), In::Volts(supply), In::Amps(plus), In::Amps(minus)], [out], [0.0, v.supply, DRAWS, DRAWS], [drive, tone[0], tone[1], level[0], level[1]])
}
#[cfg(test)]
pub(super) fn netlist(version: usize, turned: [f64; 3]) -> String {
    let (mut c, inputs, outputs, given, pots) = whole(version);
    for (which, x) in pots.into_iter().zip(siemens(&Values::new(version), turned)) { c.resize(which, x) }
    c.netlist(&inputs, &outputs, &given)
}
/// The one in one piece, solved.
#[cfg(test)]
pub(super) fn in_one(version: usize, turned: [f64; 3], sample_rate: f64) -> Steps<1> {
    let (mut c, inputs, outputs, given, pots) = whole(version);
    for (which, x) in pots.into_iter().zip(siemens(&Values::new(version), turned)) { c.resize(which, x) }
    let mut s = Steps::at_rest(None, &c, &inputs, &outputs, sample_rate, &given).unwrap();
    s.opens_at(1e-7);
    s
}
