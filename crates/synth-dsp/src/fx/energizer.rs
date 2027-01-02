//! A filter pedal of 1975 that lifts one narrow band out of the sound and, asked for more, clips it. After the circuit, solved part by part; `notes/filter-sy75.md` says which value is from
//! where, and what is ours.
use super::*;
use crate::{oversample::Raised, taper::audio_taper};
use circuit::Path;

#[path = "energizer_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "energizer",
    name: "Energizer",
    knobs: &[
        Knob { id: "frequency", name: "Frequency", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "bandwidth", name: "Bandwidth", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "gain", name: "Gain", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "volume", name: "Volume", min: 0.0, max: 1.0, default: 0.7, power: 1.0, unit: Unit::Share },
    ],
    make: |sr| Box::new(Energizer::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 3.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// Once silent for so long it has nothing more to say; and after so many seconds without running it is at rest.
const AWAKE_S: f32 = 1.0;
const RESTED_S: f32 = 20.0;
/// How fast a knob follows, in hertz.
const HAND_HZ: f32 = 16.0;
const DOUBLINGS: usize = 2;

/// FREQUENCY, BANDWIDTH, GAIN and VOLUME.
type Hands = [f32; 4];
/// How much of each pot is turned up: the original's FREQUENCY and GAIN are audio pots, and its BANDWIDTH a linear one.
fn turned(hands: Hands) -> [f64; 3] {
    [audio_taper(hands[0]), hands[1], audio_taper(hands[2])].map(|x| x as f64)
}

struct Energizer {
    rate: Raised,
    path: Path,
    /// Where the knobs are on their way to.
    hands: Option<Hands>,
    glide: f32,
    sr: f32,
    /// How many of the host's samples it has not run for.
    asleep: usize,
}
impl Energizer {
    fn new(sr: f32) -> Self {
        Self::finer(sr, DOUBLINGS)
    }
    fn finer(sr: f32, doublings: usize) -> Self {
        let rate = Raised::new(sr, doublings);
        Self { path: Path::at(rate.hertz()), rate, hands: None, glide: pole(HAND_HZ, sr), sr, asleep: 0 }
    }
}

impl Effect for Energizer {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let to: Hands = std::array::from_fn(|i| v[i].clamp(0.0, 1.0));
        let mut fresh = self.hands.is_none();
        let hands = self.hands.get_or_insert(to);
        for (l, r) in left.iter_mut().zip(right) {
            if std::mem::take(&mut fresh) || *hands != to {
                for (hand, to) in hands.iter_mut().zip(to) {
                    *hand += (to - *hand) * self.glide;
                    if (to - *hand).abs() < 1e-5 { *hand = to }
                }
                self.path.turn(turned(*hands));
            }
            let (path, level) = (&mut self.path, audio_taper(hands[3]) / FULL_V);
            let x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST));
            [*l, *r] = self.rate.through(x, |x| path.process(x.map(|x| (x * FULL_V) as f64)).map(|y| y as f32)).map(|y| y * level);
        }
    }
    /// The knobs moved on while nothing played, and are there when the next note comes.
    fn wake(&mut self) {
        if std::mem::take(&mut self.asleep) as f32 > RESTED_S * self.sr { self.path.clear() }
        self.hands = None;
    }
    fn rest(&mut self, _: &[f32], samples: usize) {
        self.asleep = self.asleep.saturating_add(samples);
    }
    /// The circuit is all that is heard.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        AWAKE_S
    }
    fn clear(&mut self) {
        self.rate.clear();
        self.path.clear();
        self.asleep = 0;
        self.hands = None;
    }
}

#[cfg(test)]
#[path = "energizer_tests.rs"]
mod tests;
