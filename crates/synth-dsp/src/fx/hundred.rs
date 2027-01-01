//! A phaser of the mid 1970s in a wide orange box: ten stages, of which six turn with the light of LEDs on light sensors. One switch with four places has two widths of the sweep, each with the
//! sound going once through the stages or with some of it going round. After the circuit; `notes/phase-mx76.md` says which value is from where, and what is ours.
use super::*;
use crate::{led_cell::{LedCell, VTL5C3_2}, oversample::Raised};
use path::Path;
use sweep::Sweep;

#[path = "hundred_path.rs"]
mod path;
#[path = "hundred_sweep.rs"]
mod sweep;

/// What the pot goes from and to.
pub const SPEED: [f32; 2] = [0.095, 8.15];

pub const INFO: Info = Info {
    id: "hundred",
    name: "Phase",
    knobs: &[
        Knob { id: "speed", name: "Speed", min: SPEED[0], max: SPEED[1], default: 0.4, power: 3.0, unit: Unit::Hertz },
        // from 0: a wide sweep, the same with feedback, a narrow one, and that with feedback
        Knob { id: "intensity", name: "Intensity", min: 0.0, max: 3.0, default: 0.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Hundred::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 2.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// How long the switch takes to go over. A real one clicks.
const OVER_S: f32 = 0.01;

/// The switch's place as its two contacts: whether some of the sound goes round, and whether the sweep is narrow.
fn contacts(intensity: f32) -> [f32; 2] {
    let place = intensity.round().clamp(0.0, 3.0) as usize;
    [(place % 2) as f32, (place / 2) as f32]
}

struct Hundred {
    /// Four steps to a sample, or as many fewer as the host has more; none for one that has enough.
    raised: Option<Raised>,
    path: Path,
    sweep: Sweep,
    /// The LEDs pass one current, and their sensors are taken to be alike: so all six are this one.
    cell: LedCell,
    /// Siemens of a sensor, and what is added to them each sample until the sweep moves on.
    siemens: f32,
    slope: f32,
    /// Samples until then, out of so many.
    left: usize,
    every: usize,
    seconds: f32,
    /// The feedback's contact as it goes over, from 0 to 1.
    back: Option<f32>,
    over: f32,
}
impl Hundred {
    fn new(sr: f32) -> Self {
        let every = (sr / 3000.0).round().max(1.0) as usize;
        let (sweep, raised) = (Sweep::new(sr / every as f32), (sr < 150e3).then(|| Raised::new(sr, 2)));
        let cell = LedCell::steady(&VTL5C3_2, sweep.milliamperes());
        Self {
            path: Path::new(raised.as_ref().map_or(sr as f64, Raised::hertz)), raised, siemens: cell.siemens(), sweep, cell, slope: 0.0, left: 0, every,
            seconds: every as f32 / sr, back: None, over: 1.0 / (OVER_S * sr),
        }
    }
    /// Moves the sweep on by so many samples, no more than are left until its next step.
    #[inline]
    fn turn(&mut self, v: &[f32], samples: usize) {
        if self.left == 0 {
            let milliamperes = self.sweep.step(v[0], contacts(v[1])[1] > 0.5);
            self.cell.step(milliamperes, self.seconds);
            (self.slope, self.left) = ((self.cell.siemens() - self.siemens) / self.every as f32, self.every);
        }
        self.left -= samples;
        self.siemens += self.slope * samples as f32;
    }
}

impl Effect for Hundred {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let to = contacts(v[1])[0];
        for (l, r) in left.iter_mut().zip(right) {
            if self.back != Some(to) {
                let now = self.back.unwrap_or(to);
                let now = now + (to - now).clamp(-self.over, self.over);
                self.back = Some(now);
                self.path.back(now as f64);
            }
            self.turn(v, 1);
            self.path.light(self.siemens as f64);
            let x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST));
            let mut play = |x: [f32; 2]| self.path.process(x.map(|x| (x * FULL_V) as f64)).map(|y| y as f32 / FULL_V);
            [*l, *r] = match &mut self.raised {
                Some(raised) => raised.through(x, play),
                None => play(x),
            };
        }
    }
    /// The sweep goes on. The sound path rests with all its capacitors empty, wherever that is.
    fn rest(&mut self, v: &[f32], mut samples: usize) {
        // the switch is over by the time there is sound again
        self.back = None;
        while samples > 0 {
            let some = samples.min(if self.left == 0 { self.every } else { self.left });
            self.turn(v, some);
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
        if let Some(raised) = &mut self.raised { raised.clear() }
        self.path.clear();
        self.sweep.clear();
        self.cell = LedCell::steady(&VTL5C3_2, self.sweep.milliamperes());
        (self.siemens, self.slope, self.left, self.back) = (self.cell.siemens(), 0.0, 0, None);
    }
}

#[cfg(test)]
#[path = "hundred_tests.rs"]
mod tests;
