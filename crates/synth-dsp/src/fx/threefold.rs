//! A studio compressor, peak limiter and expander of the 1970s in one, whose only part that turns the sound down is one field-effect transistor: it shunts the
//! sound to ground behind a resistor, and three side chains share its gate. After the circuit, solved part by part; `notes/comp-ad72.md` says where each value is
//! from, and what the drawings leave to a screwdriver.
//!
//! The compressor and the limiter hear the sound behind the transistor, after it was turned down: a loop, which goes round once in a sample of the host's. The
//! expander hears the input, and as a gate the turned down sound.
use super::*;
use crate::{oversample::Doubled, vu::Needle};
use circuit::sound;
use curves::{Clamps, Lifters, Line, Meeting, Peak, Rectifier, Table};
use hold::{Hold, Lift, Span, Times};

#[path = "threefold_circuit.rs"]
mod circuit;
#[path = "threefold_curves.rs"]
mod curves;
#[path = "threefold_hold.rs"]
mod hold;

pub const RATIOS: [f32; 6] = [1.0, 2.0, 3.0, 5.0, 10.0, 20.0];
const fn step(id: &'static str, name: &'static str, max: f32, default: f32) -> Knob {
    Knob { id, name, min: 0.0, max, default, power: 1.0, unit: Unit::Step }
}
const fn share(id: &'static str, name: &'static str, default: f32) -> Knob {
    Knob { id, name, min: 0.0, max: 1.0, default, power: 1.0, unit: Unit::Share }
}
pub const INFO: Info = Info {
    id: "threefold",
    name: "Compressor, Limiter and Expander",
    knobs: &[
        share("input", "Input", 0.35),
        share("output", "Output", 0.94),
        step("ratio", "Ratio", 5.0, 1.0),
        step("threshold", "Threshold", 10.0, 5.0),
        // slow, medium, fast, from the top of the switch: of the compressor, and below of the expander
        step("attack", "Attack", 2.0, 1.0),
        // and Auto
        step("release", "Release", 8.0, 3.0),
        step("limit", "Peak Limit", 1.0, 0.0),
        // expander, off, gate
        step("expand", "Expander", 2.0, 1.0),
        share("expand_threshold", "Expander Threshold", 0.5),
        step("expand_attack", "Expander Attack", 2.0, 1.0),
        share("expand_release", "Expander Release", 0.5),
        share("range", "Range", 1.0),
        // none, the compressors, the expanders, both
        step("link", "Stereo Coupling", 3.0, 3.0),
    ],
    make: |sr| Box::new(Threefold::new(sr)),
};
/// Until the slowest release has let go so far that nobody hears it.
pub const TAIL_S: f32 = 30.0;
/// How long its side chains take to come to rest after a knob was turned in a silence.
const SETTLES_S: f32 = 2.0;

/// The peak of a sine at digital full scale, as a studio's converters are often set: +4 dBu, the usual level, is at -18 dB.
const FULL_V: f64 = 13.8;
/// Nothing louder goes in.
const MOST: f32 = 10.0;
/// How fast a knob follows, in hertz.
const HAND_HZ: f32 = 16.0;
/// Below this it lets nothing through, in hertz.
const STILL_HZ: f32 = 2.0;
/// How many of its steps the gate looks ahead.
const AHEAD: f64 = 1.0;
/// Ohms of a way that is open.
const OPEN: f64 = 1e12;

/// Ohms of RATIO, from 2:1 on; of THRESHOLD, from 0, where it begins at the limiter's level, in ten steps to -20; of ATTACK, beside 10 k, slow, medium and fast; of RELEASE, and then Auto's.
const RATIO: [f64; 6] = [OPEN, 1.0, 56e3, 120e3, 1e6, 2.2e6];
const THRESHOLD: [f64; 11] = [1.0, 680.0, 1.5e3, 2.2e3, 3.9e3, 5.6e3, 8.2e3, 12e3, 22e3, 39e3, 100e3];
const ATTACK: [f64; 3] = [OPEN, 1e3, 220.0];
const RELEASE: [f64; 9] = [15e3, 33e3, 68e3, 120e3, 220e3, 560e3, 1e6, 2.2e6, 120e3];
const AUTO: f64 = 33e3;
/// Of the expander's ATTACK, beside 47 k.
const LIFT_ATTACK: [f64; 3] = [OPEN, 4.7e3, 470.0];
/// The fixed resistor before THRESHOLD's.
const SELECT: f64 = 1.6e3;
/// Before THRESHOLD.
const SPLITTER_SERIES: f64 = 68e3;
/// INPUT and OUTPUT, and THRESHOLD of the expander.
const POT: f64 = 10e3;
const LIFT_POT: f64 = 47e3;

/// What the follower after the expander's capacitor sees while it is off: as loud as anything.
const OFF_V: f64 = 24.0;
/// Of the meter: what it shows at rest and for 20 dB less, where its scale ends.
const METER: [f64; 2] = [0.6078, 4.6887];

/// Where the limiter's lamp and the expander's light: the first is behind two transistors and a divider, which want 3.7 V, and is half lit there.
const LAMP_V: [f64; 2] = [3.575, 1.3];

/// The pots that are logarithmic: about 7 % left in the middle.
fn taper(x: f32) -> f64 {
    const TOP: f32 = 200.0;
    ((TOP.powf(x) - 1.0) / (TOP - 1.0)) as f64
}
fn beside(a: f64, b: f64) -> f64 {
    1.0 / (1.0 / a + 1.0 / b)
}

/// What the knobs set in the circuits, on its way to where they are.
#[derive(Clone, Copy, PartialEq)]
#[repr(usize)]
enum Hand { Input, Output, Threshold, Ratio, Attack, Release, Auto, Limit, Expand, Gate, LiftThreshold, LiftAttack, LiftRelease, Range, COUNT }
const HANDS: usize = Hand::COUNT as usize;
/// Shares of a track, and siemens.
fn hands(v: &[f32]) -> [f64; HANDS] {
    let at = |i: usize| (v[i].round().max(0.0) as usize).min(INFO.knobs[i].max as usize);
    let share = |i: usize| v[i].clamp(0.0, 1.0);
    let mut h = [0.0; HANDS];
    let mut set = |which: Hand, x: f64| h[which as usize] = x;
    set(Hand::Input, taper(share(0)));
    set(Hand::Output, taper(share(1)));
    // at 1:1 the switch grounds the side chain
    set(Hand::Threshold, 1.0 / if at(2) == 0 { 1.0 } else { SELECT + THRESHOLD[at(3)] });
    set(Hand::Ratio, 1.0 / RATIO[at(2)]);
    set(Hand::Attack, 1.0 / 10e3 + 1.0 / ATTACK[at(4)]);
    set(Hand::Release, 1.0 / RELEASE[at(5)]);
    set(Hand::Auto, 1.0 / if at(5) == 8 { AUTO } else { OPEN });
    set(Hand::Limit, at(6) as f64);
    set(Hand::Expand, (at(7) != 1) as u8 as f64);
    set(Hand::Gate, (at(7) == 2) as u8 as f64);
    set(Hand::LiftThreshold, taper(share(8)));
    set(Hand::LiftAttack, 1.0 / 47e3 + 1.0 / LIFT_ATTACK[at(9)]);
    set(Hand::LiftRelease, 1.0 / (6.8e3 + 4.7e6 * taper(share(10))));
    set(Hand::Range, taper(1.0 - share(11)));
    h
}

struct Threefold {
    /// What stands still in each side's sound, and how fast that follows.
    still: [f32; 2],
    settle: f32,
    sr: f32,
    /// To twice the host's rate and back, unless that is high already.
    rate: Option<[Doubled; 2]>,
    sound: sound::Board,
    amplifier: Table,
    line: Line,
    clamps: Clamps,
    rectifier: Rectifier,
    hold: Hold,
    peak: Peak,
    lifters: Lifters,
    /// THRESHOLD's share of the expander's sound.
    lifted: f64,
    meeting: Meeting,
    /// How the three side chains met in the last step.
    met: [f64; 2],
    lift: Lift,
    /// THRESHOLD's share of the sound.
    ahead: f64,
    /// RATIO, in siemens.
    ratio: f64,
    /// What both sides had before OUTPUT in the last step.
    middle: [f64; 2],
    /// Volts for both gates, for this step and for the one before.
    drive: [[f64; 2]; 2],
    hands: Option<[f64; HANDS]>,
    /// The knobs in the last sample of a rest, and for how many more samples it goes on by itself because one was turned.
    seen: Option<[f32; MAX_KNOBS]>,
    settles: usize,
    /// It has run since it was made or cleared. Before that the expander is shut, as with the power just on.
    awake: bool,
    /// Samples until the gate listens: the cell jumps shut when it starts, and it would hear that.
    deaf: usize,
    glide: f64,
    needle: Needle,
    /// How bright the limiter's and the expander's lamps are.
    lamps: [f32; 2],
    fade: f32,
}
impl Threefold {
    fn new(sr: f32) -> Self {
        let twice = sr < 80e3;
        let (host, rate) = (sr as f64, sr as f64 * if twice { 2.0 } else { 1.0 });
        let mut it = Self {
            rate: twice.then(Default::default), still: [0.0; 2], settle: pole(STILL_HZ, sr), sr,
            sound: sound::board(rate), amplifier: curves::amplifier(), line: Line::new(rate), clamps: Clamps::new(rate), rectifier: Rectifier::new(rate),
            hold: Hold::new(rate), peak: Peak::new(rate), lifters: Lifters::new(), lifted: 0.0, lift: Lift::new(host), meeting: Meeting::new(), met: [0.0; 2],
            ahead: 0.0, ratio: 0.0, middle: [0.0; 2], drive: [[0.0; 2]; 2], hands: None, seen: None, settles: 0, awake: false, deaf: 0, glide: pole(HAND_HZ, sr) as f64, needle: Needle::new(sr), lamps: [0.0; 2], fade: pole(8.0, sr),
        };
        it.clear();
        it
    }
    /// The volts for the gates from what the side chains hold.
    fn mixed(&mut self, expand: f64) -> [f64; 2] {
        std::array::from_fn(|l| {
            let lift = if expand > 0.0 { self.meeting.way(2, OFF_V + (self.lift.volts[l] - OFF_V) * expand) } else { 0.0 };
            self.met[l] = Meeting::together([self.meeting.way(0, self.hold.volts[l]), self.meeting.way(1, self.peak.volts[l]), lift]);
            self.meeting.gate(self.met[l])
        })
    }
    /// Both sides' sound through the unit, for one step of the rate that it runs at.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn play(&mut self, x: [f32; 2], up: f64, down: f64, limit: f64, expand: f64, times: Times, joined: bool) -> [f32; 2] {
        let [before, after] = self.drive;
        for l in 0..2 {
            self.sound.steps.input(0, l, x[l] as f64 * up);
            // the gates go by what the side chains held a step ago, and as far on as that went: else a sudden sound is turned down too far before the loop closes
            self.sound.steps.input(1, l, after[l] + (after[l] - before[l]) * AHEAD);
        }
        self.sound.steps.process();
        let middle = self.sound.steps.output(0).map(|v| self.amplifier.at(v));
        self.middle = middle;
        let y = self.clamps.process(middle.map(|v| v * self.ahead));
        let held = self.rectifier.process(y, self.ratio);
        self.hold.step(held, times, joined);
        // switched off it costs nothing, once it has let go
        if limit > 0.0 || self.peak.volts.iter().any(|v| *v > 1e-3) { self.peak.process(middle.map(|v| v * limit)); } else { self.peak.clear() }
        let drive = self.mixed(expand);
        self.drive = [after, drive];
        self.line.process(middle.map(|v| v * down)).map(|y| (y / FULL_V) as f32)
    }
    /// The circuits' moving parts to where the hands are.
    fn set(&mut self, h: &[f64; HANDS]) {
        let at = |which: Hand| h[which as usize];
        let input = at(Hand::Input);
        let lift = at(Hand::LiftThreshold);
        let threshold = beside(1.0 / at(Hand::Threshold), Clamps::INTO);
        self.ratio = at(Hand::Ratio);
        self.ahead = threshold / (SPLITTER_SERIES + threshold);
        for l in 0..2 { self.sound.ohms(0, l, 47e3 + POT * input * (1.0 - input)) }
        // as a gate it gets its sound through as much again
        let before = LIFT_POT * (1.0 - lift + at(Hand::Gate));
        let series = 220e3 + beside(beside(before.max(1.0), (LIFT_POT * lift).max(1.0)), 1e6);
        self.lifted = lift / (1.0 + at(Hand::Gate)) * Lifters::INTO / (Lifters::INTO + series);
    }
}

impl Effect for Threefold {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let to = hands(v);
        let link = v[12].round() as usize;
        let mut now = self.hands.unwrap_or(to);
        if self.hands.is_none() {
            self.set(&now);
            if !self.awake { self.lift.rest(Span::range(now[Hand::Range as usize]).1, [[circuit::LIFT_REST_V; 2]; 2]) }
            if !self.awake { self.deaf = (0.001 * self.sr) as usize }
            self.awake = true;
        }
        let at = |h: &[f64; HANDS], which: Hand| h[which as usize];
        for (l, r) in left.iter_mut().zip(right) {
            if now != to {
                for (hand, to) in now.iter_mut().zip(to) {
                    *hand += (to - *hand) * self.glide;
                    if (to - *hand).abs() <= 1e-4 * to.abs().max(1e-9) { *hand = to }
                }
                self.set(&now);
            }
            let mut x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST));
            for (x, still) in x.iter_mut().zip(&mut self.still) {
                *still += (*x - *still) * self.settle;
                *x -= *still;
            }
            let (up, down) = (FULL_V * at(&now, Hand::Input), Line::share(POT, at(&now, Hand::Output)));
            let times = Times { attack: at(&now, Hand::Attack), release: at(&now, Hand::Release), auto: at(&now, Hand::Auto) };
            let (limit, expand, gate) = (at(&now, Hand::Limit), at(&now, Hand::Expand), at(&now, Hand::Gate));
            let joined = link & 1 != 0;
            let y = match self.rate.take() {
                Some(mut rate) => {
                    let [p, q] = std::array::from_fn(|l| rate[l].up(x[l]));
                    let first = self.play([p[0], q[0]], up, down, limit, expand, times, joined);
                    let second = self.play([p[1], q[1]], up, down, limit, expand, times, joined);
                    let y = std::array::from_fn(|l| rate[l].down([first[l], second[l]]));
                    self.rate = Some(rate);
                    y
                }
                None => self.play(x, up, down, limit, expand, times, joined),
            };
            [*l, *r] = y;

            let (siemens, volts) = Span::range(at(&now, Hand::Range));
            // switched off it costs nothing
            if expand > 0.0 {
                let own = if self.deaf > 0 { self.deaf -= 1; 0.0 } else { gate };
                let y = std::array::from_fn(|l| self.lifters.at(self.lifted * (x[l] as f64 * FULL_V * (1.0 - gate) + self.middle[l] * own)));
                self.lift.step(y, Span { attack: at(&now, Hand::LiftAttack), release: at(&now, Hand::LiftRelease), siemens, volts }, link & 2 != 0);
            } else {
                self.lift.rest(volts, [[circuit::LIFT_REST_V; 2]; 2]);
            }
            let of = |f: &dyn Fn(usize) -> f64| f(0).max(f(1));
            let meter = of(&|l| self.meeting.meter(self.hold.volts[l], self.met[l]));
            self.needle.step(((meter - METER[0]) / (METER[1] - METER[0])) as f32);
            // how far each side chain's own follower is above where its lamp's transistors begin to conduct
            let over = [of(&|l| self.meeting.way(1, self.peak.volts[l])) - LAMP_V[0], if expand > 0.0 { of(&|l| self.meeting.way(2, self.lift.volts[l])) - LAMP_V[1] } else { 0.0 }];
            for (lamp, volts) in self.lamps.iter_mut().zip(over) { *lamp += ((volts * 4.0).clamp(0.0, 1.0) as f32 - *lamp) * self.fade }
        }
        self.hands = Some(now);
    }
    fn wake(&mut self) {
        (self.hands, self.seen, self.settles) = (None, None, 0);
    }
    /// A switch or a knob that is turned in a silence moves the gates and the expander's capacitors, and the next note isn't to hear that: it goes on until they stand still again.
    fn rest(&mut self, v: &[f32], samples: usize) {
        let mut knobs = [0.0; MAX_KNOBS];
        knobs[..v.len()].copy_from_slice(v);
        if self.seen.replace(knobs).is_some_and(|seen| seen != knobs) { self.settles = (SETTLES_S * self.sr) as usize }
        let some = samples.min(self.settles);
        self.settles -= some;
        for _ in 0..some { self.run(v, &mut [0.0], &mut [0.0]) }
    }
    /// It replaces the dry sound.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        TAIL_S
    }
    fn clear(&mut self) {
        if let Some(rate) = &mut self.rate { for r in rate { r.clear() } }
        (self.still, self.middle) = ([0.0; 2], [0.0; 2]);
        self.sound.steps.reset();
        self.line.clear();
        self.clamps.clear();
        self.rectifier.clear();
        self.peak.clear();
        self.hold.clear();
        self.lift.rest(OFF_V, [[circuit::LIFT_REST_V; 2]; 2]);
        (self.hands, self.seen, self.settles, self.awake, self.lamps) = (None, None, 0, false, [0.0; 2]);
        self.needle.clear();
        let drive = self.mixed(0.0);
        self.drive = [drive; 2];
    }
    fn needle(&self) -> f32 {
        self.needle.shown()
    }
    fn lamps(&self) -> [f32; 2] {
        self.lamps
    }
}

#[cfg(test)]
#[path = "threefold_tests.rs"]
mod tests;
