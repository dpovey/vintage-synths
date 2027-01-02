//! A rare fuzz pedal of the 1970s: a germanium transistor and a silicon one that share one current, and two germanium diodes that clip one side harder than the other. After the
//! circuit, solved part by part, with the guitar that plays it, in two sets of values; `notes/fuzz-if75.md` says which value is from where, and what is ours.
use super::*;
use crate::oversample::Raised;
use circuit::{CIRCUITS, Path};
use switched::{Plays, Switched};

#[path = "percolator_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "percolator",
    name: "Two-Metal Fuzz",
    knobs: &[
        Knob { id: "harmonics", name: "Harmonics", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Share },
        Knob { id: "balance", name: "Balance", min: 0.0, max: 1.0, default: 0.7, power: 1.0, unit: Unit::Share },
        Knob { id: "diodes", name: "Diodes", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Step },
        Knob { id: "pickup", name: "Pickup", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Step },
        // the two sets of values
        Knob { id: "values", name: "Values", min: 0.0, max: CIRCUITS as f32 - 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Percolator::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 6.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// A loud sound moves the second base's capacitor, which comes back through millions of ohms, and is heard no more long before. Once silent it has nothing more to say, and after so many
/// seconds without running it is at rest. Shorter rests find it as it was.
const AWAKE_S: f32 = 1.0;
const RESTED_S: f32 = 30.0;
/// How fast a knob follows, in hertz.
const HAND_HZ: f32 = 16.0;
const DOUBLINGS: usize = 2;
/// The diodes leave some tenths of a volt, and without them it gives several volts. It comes out 6 dB louder than that with them, and 12 dB softer without.
const UP: [f64; 2] = [0.25, 2.0];

/// An audio pot, as both of the pedal's are: an eighth at half. The usual ones are at 10 to 15 % there.
fn audio(turned: f64) -> f64 {
    turned * turned * turned
}

/// HARMONICS, BALANCE, the diodes and the pickup.
type Hands = [f32; 4];
/// One of the two sets of values, with the diodes or without, as loud as it comes out. The diodes are a switch between two circuits and not a part that moves: half connected, they
/// would hold the sound back less than what makes up for them lifts it, which was a burst of up to 11 dB.
struct Way {
    path: Path,
    diodes: bool,
}
impl Plays for Way {
    type Hands = Hands;
    fn turn(&mut self, hands: Hands) {
        let [harmonics, _, _, pickup] = hands.map(|x| x as f64);
        self.path.turn(audio(harmonics), self.diodes as u8 as f64, pickup);
    }
    #[inline]
    fn play(&mut self, volts: [f64; 2]) -> [f64; 2] {
        self.path.process(volts).map(|y| y * UP[self.diodes as usize])
    }
    fn clear(&mut self) {
        self.path.clear();
    }
}
const WAYS: usize = 2 * CIRCUITS;
/// Where in `paths` this one is.
fn way(circuit: usize, diodes: bool) -> usize {
    2 * circuit + !diodes as usize
}

struct Percolator {
    rate: Raised,
    paths: Switched<Way, WAYS>,
    /// Where the knobs are on their way to.
    hands: Option<Hands>,
    glide: f32,
    sr: f32,
    /// How many of the host's samples it has not run for.
    asleep: usize,
}
impl Percolator {
    fn new(sr: f32) -> Self {
        Self::finer(sr, DOUBLINGS)
    }
    fn finer(sr: f32, doublings: usize) -> Self {
        let rate = Raised::new(sr, doublings);
        Self { paths: Switched::new(sr, std::array::from_fn(|i| Way { path: Path::at(i / 2, rate.hertz()), diodes: i % 2 == 0 })), rate, hands: None, glide: pole(HAND_HZ, sr), sr, asleep: 0 }
    }
}

impl Effect for Percolator {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let mut to: Hands = std::array::from_fn(|i| v[i].clamp(0.0, 1.0));
        for i in [2, 3] { to[i] = to[i].round() }
        let fresh = self.hands.is_none();
        let mut hands = *self.hands.get_or_insert(to);
        // the diodes change with the circuit, and have no way to go
        hands[2] = to[2];
        let way = way((v[4].round().max(0.0) as usize).min(CIRCUITS - 1), to[2] > 0.5);
        if fresh { self.paths.begin(way, hands) }
        for (l, r) in left.iter_mut().zip(right) {
            self.paths.to(way, hands);
            if hands != to {
                for (hand, to) in hands.iter_mut().zip(to) {
                    *hand += (to - *hand) * self.glide;
                    if (to - *hand).abs() < 1e-5 { *hand = to }
                }
                self.paths.turn(hands);
            }
            let x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST));
            let y = self.paths.through(&mut self.rate, x, |x| (x * FULL_V) as f64, |y| y as f32);
            [*l, *r] = y.map(|y| y * audio(hands[1] as f64) as f32 / FULL_V);
        }
        self.hands = Some(hands);
    }
    /// The knobs moved on while nothing played, and are there when the next note comes.
    fn wake(&mut self) {
        if std::mem::take(&mut self.asleep) as f32 > RESTED_S * self.sr { for p in &mut self.paths.paths { p.clear() } }
        self.hands = None;
    }
    fn rest(&mut self, _: &[f32], samples: usize) {
        self.asleep = self.asleep.saturating_add(samples);
    }
    /// The circuit is all that is heard.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, v: &[f32]) -> f32 {
        crate::fx::unheard_s(v[1], TAIL_S).max(AWAKE_S)
    }
    fn clear(&mut self) {
        self.rate.clear();
        self.paths.clear();
        self.asleep = 0;
        self.hands = None;
    }
}

#[cfg(test)]
#[path = "percolator_tests.rs"]
mod tests;
