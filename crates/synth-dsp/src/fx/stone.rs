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
pub const RATE: [f32; 2] = [0.136, 19.6];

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

struct Stone {
    doubled: [Doubled; 2],
    path: Path,
    sweep: Sweep,
    /// Amperes for the chips, and what is added to them each sample until the sweep moves on.
    amperes: f64,
    slope: f64,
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
}
impl Stone {
    fn new(sr: f32) -> Self {
        let every = (sr / 3000.0).round().max(1.0) as usize;
        let sweep = Sweep::new();
        let amperes = sweep::ENDS[0][0];
        Self { doubled: Default::default(), path: Path::new(amperes, 0.0, 2.0 * sr as f64), sweep, amperes, slope: 0.0, left: 0, every, sr: sr as f64, color: None, over: 1.0 / (0.01 * sr), silent: 0, open: 1.0, tail: ((TAIL_S - 0.1) * sr) as usize }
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
            let [a, b] = [(&*l, 0), (&*r, 1)].map(|(x, i)| self.doubled[i].up(x.clamp(-MOST, MOST)));
            let mut out = [[0.0; 2]; 2];
            for k in 0..2 {
                let y = self.path.process([a[k], b[k]].map(|x| (x * FULL_V) as f64));
                for i in 0..2 { out[i][k] = y[i] as f32 / FULL_V }
            }
            if l.abs().max(r.abs()) < HUSH { self.silent += 1 } else { (self.silent, self.open) = (0, 1.0) }
            if self.silent > self.tail { self.open = (self.open - 1e-3).max(0.0) }
            (*l, *r) = (self.doubled[0].down(out[0]) * self.open, self.doubled[1].down(out[1]) * self.open);
        }
    }
    fn rest(&mut self, v: &[f32], mut samples: usize) {
        // the switch is over by the time there is sound again
        self.color = None;
        while samples > 0 {
            let some = samples.min(if self.left == 0 { self.every } else { self.left });
            self.turn(v[0], v[1], some);
            samples -= some;
        }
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
        (self.amperes, self.slope, self.left, self.color, self.silent, self.open) = (sweep::ENDS[0][0], 0.0, 0, None, 0, 1.0);
    }
}

#[cfg(test)]
#[path = "stone_tests.rs"]
mod tests;
