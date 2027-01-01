//! The chorus of `crate::chorus` with knobs: the sides sweep in opposite directions, so a mono sound becomes wide.
use super::*;
use crate::chorus::{Chorus, Sweep};

pub const INFO: Info = Info {
    id: "chorus",
    name: "Chorus",
    knobs: &[
        Knob { id: "rate", name: "Rate", min: 0.05, max: 6.0, default: 0.5, power: 2.5, unit: Unit::Hertz },
        Knob { id: "depth", name: "Depth", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "mix", name: "Mix", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
    ],
    make: |sr| Box::new(Pedal { chorus: Chorus::new(sr), far_s: None, sr }),
};
/// The longest delay at full depth. At half depth and 0.5 Hz the sweep is close to `Sweep::SLOW`.
const FAR_S: f32 = 9.0e-3;

struct Pedal {
    chorus: Chorus,
    far_s: Option<f32>,
    sr: f32,
}
impl Effect for Pedal {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let near_s = Sweep::SLOW.near_s;
        let goal = near_s + (FAR_S - near_s) * v[1];
        let woke = self.far_s.is_none();
        let far_s = self.far_s.get_or_insert(goal);
        // slow, or turning Depth would bend the pitch far
        *far_s += (goal - *far_s) * (1.0 - (-(left.len() as f32) / (0.2 * self.sr)).exp());
        let sweep = Sweep { hz: v[0], far_s: *far_s, ..Sweep::SLOW };
        if woke { self.chorus.settle(&sweep) }
        for (l, r) in left.iter_mut().zip(right) {
            (*l, *r) = self.chorus.delayed(*l, *r, Some(&sweep));
        }
    }
    fn levels(&self, v: &[f32]) -> [f32; 2] {
        blend(v[2], 1.0)
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        Chorus::TAIL_S
    }
    fn rest(&mut self, v: &[f32], samples: usize) {
        // one by one, or it would round otherwise than while it plays
        for _ in 0..samples { self.chorus.rest(1, v[0]) }
    }
    /// What is turned while nothing plays is there when the next note comes.
    fn wake(&mut self) { self.far_s = None }
    fn clear(&mut self) {
        self.chorus.clear();
        self.far_s = None;
    }
    fn renew(&mut self) {
        self.chorus.renew();
        self.far_s = None;
    }
}
