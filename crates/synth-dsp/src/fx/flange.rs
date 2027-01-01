//! A flanger of the late 1970s: a bucket-brigade delay chip mixed with the dry sound, part of the mix sent round again, and a clock that a slow triangle moves, or that a
//! switch leaves to a knob. After the circuit; `notes/flange-eh78.md` says which value is from where, and what is ours. The chip itself is `crate::bucket`.
use super::*;
use crate::{oversample::Doubled, taper::audio_taper};
use circuit::{Modulator, Sound, delay};

#[path = "flange_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "flange",
    name: "Flanger",
    knobs: &[
        Knob { id: "rate", name: "Rate", min: 0.0, max: 1.0, default: 0.4, power: 1.0, unit: Unit::Share },
        Knob { id: "range", name: "Range", min: 0.0, max: 1.0, default: 0.8, power: 1.0, unit: Unit::Share },
        Knob { id: "color", name: "Color", min: 0.0, max: 1.0, default: 0.6, power: 1.0, unit: Unit::Share },
        Knob { id: "matrix", name: "Filter matrix", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Flange::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 3.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// How fast COLOR follows its knob, in hertz. RANGE goes through the circuit's own filters, and RATE only changes a slope.
const HAND_HZ: f32 = 16.0;

/// The ohms that RATE leaves of its pot, which is one that turns the other way round.
fn ohms(rate: f32) -> f64 {
    1e6 * audio_taper(1.0 - rate) as f64
}
/// Hertz that the triangle goes round at, for a knob's place, to show beside it.
pub fn hertz(rate: f32) -> f32 {
    (0.0466 * 1003.9e3 / (ohms(rate) + 3.9e3)) as f32
}

struct Flange {
    rate: [Doubled; 2],
    /// Double the host's rate, up to 48 kHz: the chip needs more than 83 kHz to pass what can be heard, and to be quick enough for its shortest delay.
    doubled: bool,
    sound: Sound,
    modulator: Modulator,
    started: Modulator,
    color: Option<f32>,
    glide: f32,
}
impl Flange {
    fn new(sr: f32) -> Self {
        let (doubled, modulator) = (sr < 80e3, Modulator::new(sr as f64));
        Self { rate: Default::default(), doubled, sound: Sound::new(sr as f64 * if doubled { 2.0 } else { 1.0 }), modulator, started: modulator, color: None, glide: pole(HAND_HZ, sr) }
    }
}

impl Effect for Flange {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let (ohms, range, to, matrix) = (ohms(v[0]), v[1].clamp(0.0, 1.0) as f64, v[2].clamp(0.0, 1.0), v[3] > 0.5);
        if self.color.is_none() { self.modulator.settle(range, matrix) }
        let color = self.color.get_or_insert(to);
        for (l, r) in left.iter_mut().zip(right) {
            *color += (to - *color) * self.glide;
            // half the clock periods that there are stages, in this time
            let clock = 256.0 / delay(self.modulator.step(ohms, range, matrix));
            let x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST) * FULL_V);
            let y = if self.doubled {
                let [a, b] = [0, 1].map(|i| self.rate[i].up(x[i]));
                let [c, d] = [0, 1].map(|k| self.sound.process([a[k], b[k]], clock, *color));
                [self.rate[0].down([c[0], d[0]]), self.rate[1].down([c[1], d[1]])]
            } else { self.sound.process(x, clock, *color) };
            [*l, *r] = y.map(|y| y / FULL_V);
        }
    }
    fn rest(&mut self, v: &[f32], samples: usize) {
        let (ohms, range, matrix) = (ohms(v[0]), v[1].clamp(0.0, 1.0) as f64, v[3] > 0.5);
        for _ in 0..samples { self.modulator.step(ohms, range, matrix); }
    }
    /// The knobs moved on while nothing played, and are there when the next note comes.
    fn wake(&mut self) {
        self.color = None;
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
        (self.modulator, self.color) = (self.started, None);
    }
    fn renew(&mut self) {
        self.clear();
        self.sound.renew();
    }
}

#[cfg(test)]
#[path = "flange_tests.rs"]
mod tests;
