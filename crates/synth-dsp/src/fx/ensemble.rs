//! The string-machine ensemble of `crate::ensemble`, for a plug-in of its own. The original has no dry sound, and that is the default.
use super::*;
use crate::ensemble::{Ensemble, Sweeps};

pub const INFO: Info = Info {
    id: "ensemble",
    name: "Ensemble",
    knobs: &[Knob { id: "mix", name: "Mix", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Share }],
    make: |sr| Box::new(Section(Ensemble::new(sr))),
};

struct Section(Ensemble);
impl Effect for Section {
    /// A stereo source is summed first: the original has one input.
    fn run(&mut self, _: &[f32], left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.iter_mut().zip(right) {
            (*l, *r) = self.0.next(0.5 * (*l + *r), &Sweeps::CLASSIC);
        }
    }
    fn levels(&self, v: &[f32]) -> [f32; 2] {
        // one line and half of another on each side
        blend(v[0], 1.25)
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        Ensemble::TAIL_S
    }
    fn rest(&mut self, _: &[f32], samples: usize) {
        // one by one, or it would round otherwise than while it plays
        for _ in 0..samples { self.0.rest(1, &Sweeps::CLASSIC) }
    }
    fn clear(&mut self) {
        self.0.clear();
    }
    fn renew(&mut self) { self.0.renew() }
}
