//! The rim shot: three amplifiers with a bridged T around each ring from one trigger, clip, and are clipped once more together; an envelope turns the sum down.

use super::drawn::{Drawn, SWING, track, within};
use synth_dsp::parts::Parts;

mod rim_code;

/// How fast an M5218's output moves, in volts a second.
const SLEW: f64 = 2.2e6;

pub fn list() -> Parts {
    Parts::read(include_str!("../../../../circuits/drumr83/rim.txt"))
}
/// The circuit, and LEVEL's track.
fn rim(sr: f64) -> (Drawn<1>, f64) {
    let (list, mut b) = (list(), list().board());
    let inputs = [(list.edge("TRIG"), 0.0), (list.part("Q64").ends[2], 5.0)];
    for (n, _) in inputs { b.source(n); }
    within(&mut b, &["c63", "d90", "c64"]);
    for name in ["IC48a", "IC49a", "IC49b"] {
        let p = list.take(name);
        let [plus, minus, out] = [0, 1, 2].map(|i| b.at(p.ends[i]));
        b.c.op_amp(plus, minus, out, p.number(), SLEW, SWING);
    }
    for name in ["IC50a", "IC50b"] { list.ideal(&mut b, name) }
    let (level, all_level) = list.track(&mut b, "VR19", "B");
    within(&mut b, &["b65"]);
    let out = list.edge("OUT");
    list.place(&mut b, &[("IC48b R397 R406", "the accent comes at the height that they make of it: `kit::lifted`")]);
    (Drawn::new(b, rim_code::WRITTEN, &inputs, &[out], [(level, track(all_level, 0.5))], sr), all_level)
}

/// The circuit, and LEVEL's track.
#[derive(Clone)]
pub struct Rim(Drawn<1>, f64);
impl Rim {
    pub fn new(sr: f64) -> Self {
        let (circuit, level) = rim(sr);
        Self(circuit, level)
    }
    /// Volts at the output. `accent`: at the emitter of the transistor that charges the envelope; `level`: the knob's share of its track, which is in the circuit here.
    #[inline]
    pub fn next(&mut self, trigger: f64, accent: f64, level: f32) -> f64 {
        self.0.turn([track(self.1, level)]);
        let [y] = self.0.next([trigger, accent]);
        y
    }
    pub fn settle(&mut self) { self.0.settle() }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.0.steps.missed }
}

#[cfg(test)]
mod tests;
