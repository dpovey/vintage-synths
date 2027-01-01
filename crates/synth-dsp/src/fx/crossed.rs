//! A studio chorus of 1979 that widens a sound and leaves it in place: a delay chip for each side, their clocks going in opposite directions, and each side also gets the other's delayed
//! sound, the same way up, and a little of its own upside down. Four buttons, any of them together: the lowest one moves the delays. After the circuit; `notes/chorus-r79.md` says which value is from where, and what is
//! ours. The chips are `crate::bucket` and `crate::compander`.
use super::*;
use crate::oversample::Doubled;
use circuit::{Modulator, Mixer, Sides};

#[path = "crossed_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "crossed",
    name: "Crossed chorus",
    // the mode counts in bits: 1, 2, 4 and 8 for the buttons 1 to 4. With none of them the delays move as with 3
    knobs: &[
        Knob { id: "mode", name: "Mode", min: 0.0, max: 15.0, default: 1.0, power: 1.0, unit: Unit::Step },
        Knob { id: "input", name: "Input", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Crossed::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 2.0;

/// What digital full scale is at the jacks: the tops of a sine at +14 dBm, the most that the original is made for, so its usual +4 dBm is 10 dB below.
pub(super) const FULL_V: f32 = 5.493;
/// The first amplifiers can't give more.
const MOST: f32 = circuit::MOST_V / FULL_V;

/// Which buttons are in, in bits.
fn buttons(v: &[f32]) -> u8 {
    v[0].round().clamp(0.0, 15.0) as u8
}

struct Crossed {
    /// Two channels one way up, and two down.
    rate: [Doubled; 2],
    /// Double the host's rate, up to 48 kHz: the chips need more than 83 kHz to pass what can be heard.
    doubled: bool,
    sides: Sides,
    mixer: Mixer,
    modulator: Modulator,
    started: Modulator,
    /// How much of both inputs' middle goes into both channels, and how far that gets in a sample.
    joined: f32,
    fade: f32,
    /// Nothing played yet, or not for a while: the switch and button 4 are where they are, without a fade.
    settled: bool,
}
impl Crossed {
    fn new(sr: f32) -> Self {
        let (doubled, modulator) = (sr < 80e3, Modulator::new(sr as f64));
        let rate = sr as f64 * if doubled { 2.0 } else { 1.0 };
        Self { rate: Default::default(), doubled, sides: Sides::new(rate), mixer: Mixer::new(rate), modulator, started: modulator, joined: 0.0, fade: 1.0 / (0.02 * sr), settled: false }
    }
}

impl Effect for Crossed {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let (buttons, mono) = (buttons(v), v[1] >= 0.5);
        if !std::mem::replace(&mut self.settled, true) {
            self.joined = mono as u8 as f32;
            self.mixer.settle(buttons & 8 != 0);
            self.modulator.settle(buttons);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let clocks = self.modulator.step(buttons).map(|s| 512.0 / s);
            self.joined = (self.joined + if mono { self.fade } else { -self.fade }).clamp(0.0, 1.0);
            let x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST) * FULL_V);
            let middle = 0.5 * (x[0] + x[1]);
            let x = x.map(|x| x + self.joined * (middle - x));
            let mut play = |x: [f32; 2]| { let [dry, wet] = self.sides.process(x, clocks); self.mixer.process(dry, wet, buttons & 8 != 0) };
            let y = if self.doubled {
                let [a, b] = [self.rate[0].up(x[0]), self.rate[1].up(x[1])];
                let y: [[f32; 2]; 2] = std::array::from_fn(|i| play([a[i], b[i]]));
                std::array::from_fn(|i| self.rate[i].down([y[0][i], y[1][i]]))
            } else { play(x) };
            [*l, *r] = y.map(|y| y / FULL_V);
        }
    }
    fn rest(&mut self, v: &[f32], samples: usize) {
        let buttons = buttons(v);
        for _ in 0..samples { self.modulator.step(buttons); }
    }
    fn wake(&mut self) {
        self.settled = false;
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
        self.sides.clear();
        self.mixer.clear();
        self.modulator = self.started;
        self.settled = false;
    }
    fn renew(&mut self) {
        self.clear();
        self.sides.renew();
    }
}

#[cfg(test)]
#[path = "crossed_tests.rs"]
mod tests;
