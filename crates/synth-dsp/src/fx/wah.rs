//! A wah of the 1980s, played with the foot: one narrow peak that a pedal moves from 0.4 to 2.2 kHz. After the circuit and the measurements of one pedal that
//! were published in 2011; `notes/wah-du82.md` says which value is from where, and what is ours.
//!
//! The peak is a coil against a capacitor. The coil and the capacitor never change: the pedal's pot sets how loud the sound is at the capacitor's other
//! end, and a capacitor that is pushed harder takes more current, as a larger one would.
use super::*;
use crate::oversample::Doubled;
use circuit::{ENDS, Path};

#[path = "wah_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "wah",
    name: "Wah",
    knobs: &[
        Knob { id: "pedal", name: "Pedal", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "level", name: "Level", min: -24.0, max: 6.0, default: 0.0, power: 1.0, unit: Unit::Decibels },
    ],
    make: |sr| Box::new(Wah::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 2.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// A foot doesn't jump. Two of these in a row, in hertz, make a glide of the steps that a host or a controller moves in.
const FOOT_HZ: f32 = 16.0;

/// How much of the pot lies between its live end and its wiper: 0 is the heel. A pot that is logarithmic from the toe with a quarter left at the middle,
/// gentler than an ordinary one: that puts the peak near 750 Hz there. Chosen from two descriptions, as nobody has published a measured one.
fn share(pedal: f64) -> f64 {
    ENDS[0] + (ENDS[1] - ENDS[0]) * (9.0 - 9f64.powf(1.0 - pedal)) / 8.0
}

struct Wah {
    rate: [Doubled; 2],
    path: Path,
    /// Where the pedal is, after one smoothing and after both, and the level.
    foot: Option<[f64; 2]>,
    level: f32,
    /// Of the foot, and of the level.
    glide: (f64, f32),
}
impl Wah {
    fn new(sr: f32) -> Self {
        Self { rate: Default::default(), path: Path::new(2.0 * sr as f64), foot: None, level: 0.0, glide: (pole(FOOT_HZ, sr) as f64, pole(16.0, sr)) }
    }
}

impl Effect for Wah {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let level = 10f32.powf(v[1] / 20.0) / FULL_V;
        if self.foot.is_none() { self.level = level }
        let to = v[0].clamp(0.0, 1.0) as f64;
        let foot = self.foot.get_or_insert([to; 2]);
        for (l, r) in left.iter_mut().zip(right) {
            foot[0] += (to - foot[0]) * self.glide.0;
            foot[1] += (foot[0] - foot[1]) * self.glide.0;
            // it arrives, and a pedal that stands still costs nothing
            if (to - foot[1]).abs() + (to - foot[0]).abs() < 1e-6 { *foot = [to; 2] }
            self.level += (level - self.level) * self.glide.1;
            self.path.wiper(share(foot[1]));
            // both sides are under the same foot, so the picture stays where it was
            let [a, b] = [(&*l, 0), (&*r, 1)].map(|(x, i)| self.rate[i].up(if x.is_finite() { x.clamp(-MOST, MOST) } else { 0.0 }));
            let mut out = [[0.0; 2]; 2];
            for k in 0..2 {
                let y = self.path.process([a[k], b[k]].map(|x| (x * FULL_V) as f64));
                for i in 0..2 { out[i][k] = y[i] as f32 * self.level }
            }
            (*l, *r) = (self.rate[0].down(out[0]), self.rate[1].down(out[1]));
        }
    }
    /// The foot moved on while nothing played, and is there when the next note comes.
    fn wake(&mut self) {
        self.foot = None;
    }
    /// The circuit is all that is heard.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.0
    }
    fn clear(&mut self) {
        for r in &mut self.rate { r.clear() }
        self.path.clear();
        self.foot = None;
    }
}

#[cfg(test)]
#[path = "wah_tests.rs"]
mod tests;
