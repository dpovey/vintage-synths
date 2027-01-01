//! A small Japanese fuzz pedal of the 1970s: two transistors, and a filter that takes the middle out of the sound. After the circuit, solved part by part, with the guitar that
//! plays it; `notes/fuzz-se73.md` says which value is from where, and what is ours.
use super::*;
use crate::oversample::Raised;
use circuit::Path;

#[path = "scoop_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "scoop",
    name: "Scooped Fuzz",
    knobs: &[
        Knob { id: "volume", name: "Volume", min: 0.0, max: 1.0, default: 0.7, power: 1.0, unit: Unit::Share },
        Knob { id: "fuzz", name: "Fuzz", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Share },
        Knob { id: "scoop", name: "Scoop", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Share },
        Knob { id: "guitar", name: "Guitar", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Share },
        Knob { id: "pickup", name: "Pickup", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Scoop::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 1.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// A loud sound moves both bases, which come back within a tenth of a second or so. So it runs on for a while after it is silent.
const AWAKE_S: f32 = 0.5;
/// How fast a knob follows, in hertz.
const HAND_HZ: f32 = 16.0;
const DOUBLINGS: usize = 2;
/// The pedal gives some hundredths of a volt, less than the guitar did. It comes out 10 dB louder than that.
const UP: f64 = 3.2;
/// Without the pickup, which takes off the treble, a bright sound comes out with far higher peaks, and so it is taken down by this.
const LINE_DOWN: f32 = 0.5;

/// The guitar's volume is an audio pot: an eighth at half. The usual ones are at 10 to 15 % there.
fn audio(turned: f64) -> f64 {
    turned * turned * turned
}

struct Scoop {
    rate: Raised,
    path: Path,
    /// Where the knobs are on their way to.
    hands: Option<[f32; 5]>,
    glide: f32,
}
impl Scoop {
    fn new(sr: f32) -> Self {
        Self::finer(sr, DOUBLINGS)
    }
    fn finer(sr: f32, doublings: usize) -> Self {
        let rate = Raised::new(sr, doublings);
        Self { path: Path::new(rate.hertz()), rate, hands: None, glide: pole(HAND_HZ, sr) }
    }
    fn turn(&mut self, hands: [f32; 5]) {
        let [_, fuzz, scoop, guitar, pickup] = hands.map(|x| x as f64);
        self.path.turn(fuzz, scoop, audio(guitar), pickup);
    }
}

impl Effect for Scoop {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let mut to: [f32; 5] = std::array::from_fn(|i| v[i].clamp(0.0, 1.0));
        to[4] = to[4].round();
        let fresh = self.hands.is_none();
        let mut hands = *self.hands.get_or_insert(to);
        if fresh { self.turn(hands) }
        for (l, r) in left.iter_mut().zip(right) {
            if hands != to {
                for (hand, to) in hands.iter_mut().zip(to) {
                    *hand += (to - *hand) * self.glide;
                    if (to - *hand).abs() < 1e-5 { *hand = to }
                }
                self.turn(hands);
            }
            let x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST));
            let path = &mut self.path;
            let y = self.rate.through(x, |x| path.process(x.map(|x| (x * FULL_V) as f64)).map(|y| (y * UP) as f32));
            [*l, *r] = y.map(|y| y * hands[0] * (LINE_DOWN + (1.0 - LINE_DOWN) * hands[4]) / FULL_V);
        }
        self.hands = Some(hands);
    }
    /// The knobs moved on while nothing played, and are there when the next note comes.
    fn wake(&mut self) {
        self.hands = None;
    }
    /// The circuit is all that is heard.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, v: &[f32]) -> f32 {
        unheard_s(v[0], TAIL_S).max(AWAKE_S)
    }
    fn clear(&mut self) {
        self.rate.clear();
        self.path.clear();
        self.hands = None;
    }
}

#[cfg(test)]
#[path = "scoop_tests.rs"]
mod tests;
