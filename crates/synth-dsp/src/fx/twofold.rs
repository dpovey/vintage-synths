//! Two phasers in one box, of the middle 1970s: six stages each, whose light sensors sit round an LED, feedback round each, and two sweep generators and a pedal that the two share. In a row
//! they are one of twelve stages; side by side, with one turned the other way round, they move a sound between two loudspeakers. After its circuit, worked out from its parts;
//! `notes/phase-mu75.md` says which value is from where, and what is ours.
use super::*;
use crate::{lamp::Coupled, oversample::Raised, taper::audio_taper};
use circuit::Phasor;
use sweep::{Hands, Sweep, Switches};

#[path = "twofold_circuit.rs"]
mod circuit;
#[path = "twofold_sweep.rs"]
mod sweep;

/// The turns a second that the circuit's two RATE pots go from and to.
pub const RATES: [[f32; 2]; 2] = [[0.1, 21.9], [0.1, 19.7]];

const fn share(id: &'static str, name: &'static str, default: f32) -> Knob {
    Knob { id, name, min: 0.0, max: 1.0, default, power: 1.0, unit: Unit::Share }
}
const fn switch(id: &'static str, name: &'static str, max: f32, default: f32) -> Knob {
    Knob { id, name, min: 0.0, max, default, power: 1.0, unit: Unit::Step }
}
const fn rate(id: &'static str, name: &'static str, [min, max]: [f32; 2], default: f32) -> Knob {
    Knob { id, name, min, max, default, power: 3.0, unit: Unit::Hertz }
}
pub const INFO: Info = Info {
    id: "twofold",
    name: "Two Phasers",
    knobs: &[
        rate("rate_1", "Rate 1", RATES[0], 0.3),
        // by hand, by the pedal
        switch("rate_by", "Rate by", 1.0, 0.0),
        // sine, square
        switch("shape_1", "Shape 1", 1.0, 0.0),
        rate("rate_2", "Rate 2", RATES[1], 1.5),
        switch("shape_2", "Shape 2", 1.0, 0.0),
        share("depth_a", "Depth A", 0.8),
        share("feedback_a", "Feedback A", 0.3),
        // generator 1, pedal
        switch("sweep_a", "Sweep A", 1.0, 0.0),
        // what goes into B: the same as into A, what comes out of A, the right side
        switch("input_b", "Input B", 2.0, 1.0),
        // normal, reversed
        switch("sync", "Sync", 1.0, 0.0),
        // generator 1, generator 2, pedal
        switch("sweep_b", "Sweep B", 2.0, 0.0),
        share("depth_b", "Depth B", 0.8),
        share("feedback_b", "Feedback B", 0.3),
        share("pedal", "Pedal", 0.0),
        switch("on_a", "On A", 1.0, 1.0),
        switch("on_b", "On B", 1.0, 1.0),
    ],
    make: |sr| Box::new(Twofold::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 1.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
const HAND_HZ: f32 = 16.0;
/// How fast the switch before phasor B goes over, which in the original clicks.
const SWITCH_HZ: f32 = 60.0;
const DOUBLINGS: usize = 2;
/// How often a second the sweep is worked out, about. Between, the sensors' light goes on in a straight line.
const SWEEP_HZ: f32 = 6000.0;

struct Twofold {
    rate: Raised,
    steps: usize,
    a: Phasor,
    b: Phasor,
    sweep: Sweep,
    /// Siemens of the sensors in A and B, and of the two that the foot switches light; and what each gets with every step until the next time they are worked out.
    light: [f64; 4],
    slope: [f64; 4],
    feet: [Coupled; 2],
    foot_amperes: f32,
    /// Samples until then, out of so many.
    left: usize,
    every: usize,
    seconds: f32,
    /// Where the hands are: DEPTH and FEEDBACK of A and B, and the pedal.
    hands: Option<[f32; 5]>,
    /// How far what goes into B comes from A's jack, from A's output and from its own.
    from: [f32; 3],
    /// Nothing has moved since it was made or cleared.
    fresh: bool,
    glide: f32,
    switch: f32,
}
fn from(v: &[f32]) -> [f32; 3] {
    std::array::from_fn(|i| (v[8].round() == i as f32) as u8 as f32)
}
fn to_hands(v: &[f32]) -> [f32; 5] {
    [5, 6, 11, 12, 13].map(|i| v[i].clamp(0.0, 1.0))
}
fn switches(v: &[f32]) -> Switches {
    let is = |i: usize| v[i] >= 0.5;
    Switches { rate_by_foot: is(1), square: [is(2), is(4)], a_by_foot: is(7), b_by: v[10].round().clamp(0.0, 2.0) as usize, reversed: is(9) }
}
fn hertz(v: &[f32]) -> [f64; 2] {
    [(v[0], RATES[0]), (v[3], RATES[1])].map(|(x, [a, b])| x.clamp(a, b) as f64)
}
impl Twofold {
    fn new(sr: f32) -> Self {
        Self::finer(sr, DOUBLINGS)
    }
    fn finer(sr: f32, doublings: usize) -> Self {
        let rate = Raised::new(sr, doublings);
        let every = (sr / SWEEP_HZ).round().max(1.0) as usize;
        Self {
            steps: (rate.hertz() / sr as f64).round() as usize, a: Phasor::new(rate.hertz()), b: Phasor::new(rate.hertz()), rate, sweep: Sweep::new((sr / every as f32) as f64),
            light: [0.0; 4], slope: [0.0; 4], feet: [Coupled::dark(); 2], foot_amperes: circuit::foot_amperes(), left: 0, every, seconds: every as f32 / sr, hands: None, from: [0.0; 3], fresh: true,
            glide: pole(HAND_HZ, sr), switch: pole(SWITCH_HZ, sr),
        }
    }
    fn feet(&self, v: &[f32]) -> [f32; 2] {
        [14, 15].map(|i| if v[i] >= 0.5 { self.foot_amperes } else { 0.0 })
    }
    /// The sensors, one of the sweep's steps on.
    fn lights(&mut self, v: &[f32], hands: &[f32; 5]) -> [f64; 4] {
        let feet = self.feet(v);
        for (cell, amperes) in self.feet.iter_mut().zip(feet) { cell.step(amperes, self.seconds) }
        let h = Hands { hertz: hertz(v), depth: [hands[0], hands[2]].map(f64::from), foot: hands[4] as f64 };
        let [a, b] = if std::mem::take(&mut self.fresh) {
            self.feet = feet.map(Coupled::steady);
            self.sweep.clear(&switches(v), &h)
        } else { self.sweep.step(&switches(v), &h) };
        let [c, d] = self.feet.map(|f| 1.0 / f.ohms() as f64);
        [a, b, c, d]
    }
}

impl Effect for Twofold {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let (to, to_from) = (to_hands(v), from(v));
        let feedback = |x: f32| audio_taper(x) as f64;
        let mut hands = match self.hands {
            Some(h) => h,
            None => {
                self.from = to_from;
                self.light = self.lights(v, &to);
                self.left = 0;
                to
            }
        };
        if self.hands.is_none() { self.a.feedback(feedback(hands[1])); self.b.feedback(feedback(hands[3])) }
        for (l, r) in left.iter_mut().zip(right) {
            if hands != to {
                let was = hands;
                for (h, to) in hands.iter_mut().zip(to) { *h += (to - *h) * self.glide; if (*h - to).abs() < 1e-5 { *h = to } }
                if was[1] != hands[1] { self.a.feedback(feedback(hands[1])) }
                if was[3] != hands[3] { self.b.feedback(feedback(hands[3])) }
            }
            if self.from != to_from {
                for (f, to) in self.from.iter_mut().zip(to_from) { *f += (to - *f) * self.switch; if (*f - to).abs() < 1e-4 { *f = to } }
            }
            if self.left == 0 {
                let next = self.lights(v, &hands);
                let by = 1.0 / (self.every * self.steps) as f64;
                self.slope = std::array::from_fn(|i| (next[i] - self.light[i]) * by);
                self.left = self.every;
            }
            self.left -= 1;
            let x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST));
            let (a, b, light, slope, [jack, chain, own]) = (&mut self.a, &mut self.b, &mut self.light, self.slope, self.from.map(f64::from));
            [*l, *r] = self.rate.through(x, |x| {
                for (x, by) in light.iter_mut().zip(slope) { *x += by }
                let x = x.map(|x| (x * FULL_V) as f64);
                // with one jack for both, what is on it is both sides of a stereo sound together
                let one = 0.5 * (x[0] + x[1]);
                let y = a.process(x.map(|x| x + (one - x) * jack), light[0], light[2]);
                let z = b.process(std::array::from_fn(|i| jack * one + chain * y[i] + own * x[i]), light[1], light[3]);
                [y[0] + (z[0] - y[0]) * chain, z[1]].map(|y| y as f32 / FULL_V)
            });
        }
        self.hands = Some(hands);
    }
    /// The sweep goes on.
    fn rest(&mut self, v: &[f32], mut samples: usize) {
        if self.fresh { return }
        let hands = to_hands(v);
        self.hands = None;
        while samples > 0 {
            if self.left == 0 { self.light = self.lights(v, &hands); self.left = self.every }
            let some = samples.min(self.left);
            self.left -= some;
            samples -= some;
        }
    }
    fn wake(&mut self) {
        self.hands = None;
        // what was left in the circuit could no longer be heard
        self.a.clear();
        self.b.clear();
        self.rate.clear();
    }
    /// The circuit is all that is heard.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.0
    }
    fn clear(&mut self) {
        self.a.clear();
        self.b.clear();
        self.rate.clear();
        (self.hands, self.fresh, self.left) = (None, true, 0);
    }
}

#[cfg(test)]
#[path = "twofold_tests.rs"]
mod tests;
