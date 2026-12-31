//! A chorus of the mid 1980s that hardly seems to move: one sound through two bucket-brigade delay chips whose clocks go in opposite directions, so that while one delayed sound gets
//! higher the other gets lower. Four buttons and no knobs. After the circuit; `notes/chorus-bo85.md` says which value is from where, and what is ours. The chips are `crate::bucket`
//! and `crate::compander`.
use super::*;
use crate::oversample::Doubled;
use circuit::{Modulator, Sound};

#[path = "dimension_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "dimension",
    name: "Twin chorus",
    knobs: &[
        Knob { id: "mode", name: "Mode", min: 0.0, max: 3.0, default: 0.0, power: 1.0, unit: Unit::Step },
        Knob { id: "output", name: "Output", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Dimension::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 2.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;

struct Dimension {
    /// One way up, as the pedal has one input, and two down.
    rate: [Doubled; 2],
    /// Double the host's rate, up to 48 kHz: the chips need more than 83 kHz to pass what can be heard.
    doubled: bool,
    sound: Sound,
    modulator: Modulator,
    started: Modulator,
    stereo: bool,
}
impl Dimension {
    fn new(sr: f32) -> Self {
        let (doubled, modulator) = (sr < 80e3, Modulator::new(sr as f64));
        Self { rate: Default::default(), doubled, sound: Sound::new(sr as f64 * if doubled { 2.0 } else { 1.0 }), modulator, started: modulator, stereo: true }
    }
}

impl Effect for Dimension {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let (mode, stereo) = (v[0].round().clamp(0.0, 3.0) as usize, v[1] < 0.5);
        if stereo != self.stereo {
            self.sound.plug(stereo);
            self.stereo = stereo;
        }
        for (l, r) in left.iter_mut().zip(right) {
            // half the clock periods that there are stages, in this time
            let clocks = self.modulator.step(mode).map(|s| 512.0 / s);
            let x = [&*l, &*r].map(|x| if x.is_finite() { 0.5 * x.clamp(-MOST, MOST) * FULL_V } else { 0.0 });
            let x = x[0] + x[1];
            let y = if self.doubled {
                let y = self.rate[0].up(x).map(|x| self.sound.process(x, clocks, stereo));
                std::array::from_fn(|i| self.rate[i].down([y[0][i], y[1][i]]))
            } else { self.sound.process(x, clocks, stereo) };
            // with one plug, that output is what both sides get
            [*l, *r] = [y[0], y[stereo as usize]].map(|y| y / FULL_V);
        }
    }
    /// The circuit has the dry sound in it.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.0
    }
    fn clear(&mut self) {
        for r in &mut self.rate { r.clear() }
        self.sound.clear();
        self.modulator = self.started;
    }
}

#[cfg(test)]
#[path = "dimension_tests.rs"]
mod tests;
