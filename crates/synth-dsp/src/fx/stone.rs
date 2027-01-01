//! A phaser of 1974 in a flat steel box: four alike stages, each of one chip whose gain is a current, and a slow oscillator that gives all four the same. COLOR feeds the last stage back to
//! the input and lets the sweep go further, which makes it slower too. After the circuit, solved part by part; `notes/phase-eh74.md` says which value is from where, and what is ours.
use super::*;
use crate::oversample::Doubled;
use circuit::Path;
use sweep::Sweep;

#[path = "stone_circuit.rs"]
mod circuit;
#[path = "stone_sweep.rs"]
mod sweep;

/// What the pot goes from and to, with COLOR off.
pub const RATE: [f32; 2] = [0.132, 19.0];

pub const INFO: Info = Info {
    id: "stone",
    name: "Phase",
    knobs: &[
        Knob { id: "rate", name: "Rate", min: RATE[0], max: RATE[1], default: 0.5, power: 4.0, unit: Unit::Hertz },
        Knob { id: "color", name: "Color", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Stone::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 2.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;

/// How long it takes to let go of what the sweep had moved the output by while it was shut: too slow to hear.
const LETS_GO_S: f32 = 0.05;

struct Stone {
    /// Two steps to a sample, but for a host that has as many itself.
    twice: bool,
    doubled: [Doubled; 2],
    path: Path,
    sweep: Sweep,
    /// Amperes for the chips, and what is added to them each sample until the sweep moves on.
    amperes: f64,
    slope: f64,
    /// Whether the sweep went on without the sound path, whose capacitors then have to follow.
    rested: bool,
    /// Samples until then, out of so many.
    left: usize,
    every: usize,
    sr: f64,
    /// COLOR's switch as it goes over, from 0 to 1.
    color: Option<f32>,
    over: f32,
    /// Samples since the last that wasn't silent, and how much of what the circuit then still says is let out: the sweep itself comes through a little, and would keep it from ever resting.
    /// It is shut by the end of the tail.
    silent: usize,
    open: f32,
    tail: usize,
    /// What came out of the circuit in the last sample, and what is added to it since it was opened, so that the output goes on from where it was.
    last: [f32; 2],
    offset: [f32; 2],
    lets_go: f32,
}
impl Stone {
    fn new(sr: f32) -> Self {
        let every = (sr / 3000.0).round().max(1.0) as usize;
        let sweep = Sweep::new();
        let (amperes, twice) = (sweep.now(), sr < 80e3);
        Self { twice, doubled: Default::default(), path: Path::new(amperes, 0.0, if twice { 2.0 } else { 1.0 } * sr as f64), sweep, amperes, slope: 0.0, rested: false, left: 0, every, sr: sr as f64, color: None, over: 1.0 / (0.01 * sr), silent: 0, open: 1.0, tail: ((TAIL_S - 0.1) * sr) as usize, last: [0.0; 2], offset: [0.0; 2], lets_go: (-1.0 / (LETS_GO_S * sr)).exp() }
    }
    /// Moves the sweep on by so many samples, no more than are left until its next step.
    #[inline]
    fn turn(&mut self, hz: f32, color: f32, samples: usize) {
        if self.left == 0 {
            let to = self.sweep.step(hz as f64, color > 0.5, self.every as f64 / self.sr);
            (self.slope, self.left) = ((to - self.amperes) / self.every as f64, self.every);
        }
        self.left -= samples;
        self.amperes += self.slope * samples as f64;
    }
}

impl Effect for Stone {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let to = if v[1] < 0.5 { 0.0 } else { 1.0 };
        for (l, r) in left.iter_mut().zip(right) {
            if self.color != Some(to) {
                let now = self.color.unwrap_or(to);
                let now = now + (to - now).clamp(-self.over, self.over);
                self.color = Some(now);
                self.path.color(now as f64);
            }
            self.turn(v[0], to, 1);
            self.path.sweep(self.amperes);
            let x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST));
            let mut play = |x: [f32; 2]| self.path.process(x.map(|x| (x * FULL_V) as f64)).map(|y| y as f32 / FULL_V);
            let y = if self.twice {
                let [a, b] = [0, 1].map(|i| self.doubled[i].up(x[i]));
                let [first, second] = [0, 1].map(|k| play([a[k], b[k]]));
                [0, 1].map(|i| self.doubled[i].down([first[i], second[i]]))
            } else {
                play(x)
            };
            if l.abs().max(r.abs()) < HUSH {
                self.silent += 1;
            } else {
                if self.open < 1.0 { self.offset = self.last.map(|x| x * (self.open - 1.0)) }
                (self.silent, self.open) = (0, 1.0);
            }
            if self.silent > self.tail { self.open = (self.open - 1e-3).max(0.0) }
            self.last = y;
            (*l, *r) = (y[0] * self.open + self.offset[0], y[1] * self.open + self.offset[1]);
            for x in &mut self.offset { *x = if x.abs() < 1e-9 { 0.0 } else { *x * self.lets_go } }
        }
    }
    fn rest(&mut self, v: &[f32], mut samples: usize) {
        // the switch is over by the time there is sound again
        (self.color, self.rested) = (None, true);
        while samples > 0 {
            let some = samples.min(if self.left == 0 { self.every } else { self.left });
            self.turn(v[0], v[1], some);
            samples -= some;
        }
    }
    fn wake(&mut self) {
        if !std::mem::take(&mut self.rested) { return }
        for d in &mut self.doubled { d.clear() }
        self.path.rested(self.amperes);
        (self.last, self.offset) = ([0.0; 2], [0.0; 2]);
    }
    /// The mixer is part of the circuit.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.0
    }
    fn clear(&mut self) {
        for d in &mut self.doubled { d.clear() }
        self.path.clear();
        self.sweep = Sweep::new();
        (self.amperes, self.slope, self.left, self.color, self.silent, self.open, self.rested) = (self.sweep.now(), 0.0, 0, None, 0, 1.0, false);
        (self.last, self.offset) = ([0.0; 2], [0.0; 2]);
    }
}

#[cfg(test)]
#[path = "stone_tests.rs"]
mod tests;
