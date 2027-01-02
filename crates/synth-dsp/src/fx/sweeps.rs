//! The chorus of `crate::chorus` at its three classic settings, chosen by number, as on the synths that had it built in. For a
//! plug-in of its own: `chorus` is the one with free knobs that every synth has.
use super::*;
use crate::chorus::{Chorus, Sweep, WET};

/// Each setting's sweep.
pub const SWEEPS: [Sweep; 3] = [Sweep::SLOW, Sweep::FAST, Sweep::SHIMMER];

pub const INFO: Info = Info {
    id: "sweeps",
    name: "Classic Chorus",
    knobs: &[
        Knob { id: "sweep", name: "Sweep", min: 0.0, max: 2.0, default: 0.0, power: 1.0, unit: Unit::Step },
        // the default is the built-in chorus's own balance
        Knob { id: "mix", name: "Mix", min: 0.0, max: 1.0, default: WET / (1.0 + WET), power: 1.0, unit: Unit::Share },
    ],
    make: |sr| Box::new(Sweeps { chorus: Chorus::new(sr), woke: true }),
};

fn chosen(v: &[f32]) -> &'static Sweep {
    &SWEEPS[(v[0].round() as usize).min(2)]
}
struct Sweeps {
    chorus: Chorus,
    /// Nothing sounded just now, so a setting holds at once.
    woke: bool,
}
impl Effect for Sweeps {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let sweep = chosen(v);
        if std::mem::take(&mut self.woke) { self.chorus.settle(sweep) }
        for (l, r) in left.iter_mut().zip(right) {
            (*l, *r) = self.chorus.delayed(*l, *r, Some(sweep));
        }
    }
    fn levels(&self, v: &[f32]) -> [f32; 2] {
        blend(v[1], 1.0)
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        Chorus::TAIL_S
    }
    fn rest(&mut self, v: &[f32], samples: usize) {
        // one by one, or it would round otherwise than while it plays
        for _ in 0..samples { self.chorus.rest(1, chosen(v).hz) }
    }
    fn wake(&mut self) { self.woke = true }
    fn clear(&mut self) {
        self.chorus.clear();
    }
    fn renew(&mut self) { self.chorus.renew() }
}
