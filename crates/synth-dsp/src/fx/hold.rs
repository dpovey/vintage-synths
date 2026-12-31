//! A filter of 1974 that moves by itself: with how hard you play, or to a new place at each beat of a clock, by chance. After its circuit, the sound path solved
//! part by part; `notes/filter-ma74.md` says which value is from where, and what is ours.
use super::*;
use crate::{Noise, oversample::Raised};
use circuit::{By, Knobs, Mover, Path};

#[path = "hold_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "hold",
    name: "Filter S/H",
    knobs: &[
        Knob { id: "range", name: "Range", min: 0.0, max: 1.0, default: 0.4, power: 1.0, unit: Unit::Share },
        Knob { id: "speed", name: "Speed", min: 0.0, max: 1.0, default: 0.9, power: 1.0, unit: Unit::Share },
        Knob { id: "mode", name: "Mode", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
        Knob { id: "noise", name: "Noise", min: 0.0, max: 1.0, default: 0.4, power: 1.0, unit: Unit::Share },
        Knob { id: "offset", name: "Offset", min: 0.0, max: 1.0, default: 0.2, power: 1.0, unit: Unit::Share },
        Knob { id: "level", name: "Level", min: -24.0, max: 12.0, default: -3.0, power: 1.0, unit: Unit::Decibels },
        // how long a beat of something else's clock is, or 0 for its own; and how far into one it is at the first sample
        Knob { id: "beat", name: "Beat", min: 0.0, max: 60.0, default: 0.0, power: 1.0, unit: Unit::Seconds },
        Knob { id: "place", name: "Place", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Share },
    ],
    make: |sr| Box::new(Hold::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 2.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
const HAND_HZ: f32 = 16.0;
const DOUBLINGS: usize = 1;
/// The transistor that makes the noise was picked by ear, and nothing says how loud it was: this is a guess. rms volts out of its amplifier, which has most of
/// it round this frequency, and where that runs out of supply.
const NOISE_V: f32 = 3.0;
const NOISE_HZ: f32 = 1840.0;
const NOISE_MOST: f32 = 8.0;

struct Hold {
    rate: Raised,
    steps: usize,
    path: Path,
    mover: Mover,
    noise: Noise,
    hiss: Hiss,
    amperes: f32,
    /// What the range pot had in the last sample, of both sides.
    sound: f32,
    /// Where the beat is that comes from outside.
    place: Option<f32>,
    level: Option<f32>,
    /// The offset, which would step the filter with the host.
    offset: Option<f32>,
    glide: f32,
}
impl Hold {
    fn new(sr: f32) -> Self {
        Self::finer(sr, DOUBLINGS)
    }
    fn finer(sr: f32, doublings: usize) -> Self {
        let rate = Raised::new(sr, doublings);
        let mover = Mover::new(sr);
        Self {
            steps: (rate.hertz() / sr as f64).round() as usize, path: Path::new(rate.hertz()), rate, mover, noise: Noise::new(0x1974), hiss: Hiss::new(sr),
            amperes: circuit::REST, sound: 0.0, place: None, level: None, offset: None, glide: pole(HAND_HZ, sr),
        }
    }
}

/// White noise in, what the noise's amplifier gives out: a band round where it runs out of speed.
struct Hiss {
    band: f32,
    low: f32,
    g: f32,
    scale: f32,
}
impl Hiss {
    fn new(sr: f32) -> Self {
        let g = (std::f32::consts::PI * NOISE_HZ / sr).tan();
        // white noise in -1..1 has a mean square of a third, and this band lets so much of it through
        let passes = std::f32::consts::PI * NOISE_HZ / sr;
        Self { band: 0.0, low: 0.0, g, scale: NOISE_V / (passes / 3.0).sqrt() }
    }
    #[inline]
    fn next(&mut self, white: f32) -> f32 {
        let g = self.g;
        let high = (white - (1.0 + g) * self.band - self.low) / (1.0 + g + g * g);
        let band = g * high + self.band;
        let low = g * band + self.low;
        (self.band, self.low) = (g * high + band, g * band + low);
        (band * self.scale).clamp(-NOISE_MOST, NOISE_MOST)
    }
}

impl Effect for Hold {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let share = |i: usize| v[i].clamp(0.0, 1.0);
        let mut knobs = Knobs { by: if v[2] > 0.5 { By::Chance } else { By::Playing }, range: share(0), speed: share(1), noise: share(3), offset: share(4) };
        let to = 10f32.powf(v[5] / 20.0) / FULL_V;
        let mut level = *self.level.get_or_insert(to);
        knobs.offset = *self.offset.get_or_insert(share(4));
        let turn = if v[6] > 0.0 { 1.0 / (v[6] * self.rate.hertz() as f32 / self.steps as f32) } else { 0.0 };
        // a beat that begins with the first sample counts too
        let mut place = share(7);
        let mut before = self.place.unwrap_or(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let told = (turn > 0.0).then_some(place < before - 0.5);
            before = place;
            place += turn;
            if place >= 1.0 { place -= 1.0 }

            let noise = self.hiss.next(self.noise.next());
            knobs.offset += (share(4) - knobs.offset) * self.glide;
            let was = self.amperes;
            self.amperes = self.mover.next(&knobs, self.sound, noise, told);
            let (mut step, by) = (0.0, 1.0 / self.steps as f32);
            let x = [&*l, &*r].map(|x| if x.is_finite() { x.clamp(-MOST, MOST) } else { 0.0 });
            let (path, now, mut sound) = (&mut self.path, self.amperes, 0.0);
            let y = self.rate.through(x, |x| {
                step += by;
                path.tune((was + (now - was) * step) as f64);
                let [out, pot] = path.process(x.map(|x| (x * FULL_V) as f64));
                sound += (pot[0] + pot[1]) as f32 * 0.5 * by;
                out.map(|y| y as f32)
            });
            self.sound = sound;
            level += (to - level) * self.glide;
            [*l, *r] = y.map(|y| y * level);
        }
        self.place = (turn > 0.0).then_some(before);
        (self.level, self.offset) = (Some(level), Some(knobs.offset));
    }
    fn wake(&mut self) {
        (self.level, self.offset, self.place) = (None, None, None);
    }
    /// The circuit is all that is heard.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.0
    }
    fn clear(&mut self) {
        self.rate.clear();
        self.path.clear();
        self.mover.clear();
        self.noise = Noise::new(0x1974);
        (self.hiss.band, self.hiss.low) = (0.0, 0.0);
        (self.amperes, self.sound, self.place, self.level, self.offset) = (circuit::REST, 0.0, None, None, None);
    }
}

#[cfg(test)]
#[path = "hold_tests.rs"]
mod tests;
