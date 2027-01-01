//! A distortion pedal of the late 1970s: a slow chip that is asked to amplify 2300 times, two diodes that clip what comes out, and a filter that takes the edge
//! off. After the circuit, solved part by part; `notes/drive-pc79.md` says which value is from where, and what is ours.
use super::*;
use crate::{breadboard::{Board, CEILING, Player, Workbench}, oversample::Raised, taper::audio_taper};
use std::sync::Arc;

#[path = "rat_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "rat",
    name: "Distortion",
    knobs: &[
        Knob { id: "distortion", name: "Distortion", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "filter", name: "Filter", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "volume", name: "Volume", min: 0.0, max: 1.0, default: 0.7, power: 1.0, unit: Unit::Share },
    ],
    make: |sr| Box::new(Rat::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 3.0;
/// The circuit as data, and the code that was written from it, for whoever wants to change it (`breadboard`).
pub use circuit::{parts, written::WRITTEN};

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// How fast a knob follows, in hertz.
const HAND_HZ: f32 = 16.0;

/// The clipper's edges take a few microseconds, so the circuit runs at 8 times a host's 44.1 or 48 kHz.
const DOUBLINGS: usize = 3;

struct Rat {
    rate: Raised,
    player: Player<2>,
    /// Where the three knobs are on their way to.
    hands: Option<[f32; 3]>,
    glide: f32,
}
impl Rat {
    fn new(sr: f32) -> Self {
        let rate = Raised::new(sr, DOUBLINGS);
        let (_, player, _) = Board::new(parts(), vec![], &[HALF; 2], rate.hertz(), Some(WRITTEN), false).expect("the drawing is whole");
        Self { player, rate, hands: None, glide: pole(HAND_HZ, sr) }
    }
}
/// Half-way on a pot, as a share of its ohms.
const HALF: f64 = 0.15;
/// How much is left of each pot with the knobs there. Both are A types, and more of either is more ohms: a filter that is turned up is darker.
pub fn turns(values: &[f32]) -> Vec<f64> {
    values[..2].iter().map(|x| audio_taper(x.clamp(0.0, 1.0)) as f64).collect()
}
/// The effect with a circuit that `bench`, whose list is `parts`, may change while it plays. `values`: where the knobs are.
pub fn live(bench: &Arc<Workbench>, sr: f32, values: &[f32]) -> Box<dyn Effect> {
    let rate = Raised::new(sr, DOUBLINGS);
    Box::new(Rat { player: bench.start(&turns(values), rate.hertz(), Some(WRITTEN)), rate, hands: None, glide: pole(HAND_HZ, sr) })
}

impl Effect for Rat {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let to: [f32; 3] = std::array::from_fn(|i| v[i].clamp(0.0, 1.0));
        let mut fresh = self.hands.is_none();
        let hands = self.hands.get_or_insert(to);
        self.player.begin();
        for (l, r) in left.iter_mut().zip(right) {
            if fresh || *hands != to {
                for (hand, to) in hands.iter_mut().zip(to) {
                    *hand += (to - *hand) * self.glide;
                    if (to - *hand).abs() < 1e-5 { *hand = to }
                }
                // as `turns` has it
                for i in 0..2 { self.player.turn(i, audio_taper(hands[i]) as f64) }
                fresh = false;
            }
            let level = audio_taper(hands[2]) / FULL_V;
            let x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST));
            let player = &mut self.player;
            let y = self.rate.through(x, |x| player.process(x.map(|x| (x * FULL_V) as f64)).map(|y| y as f32));
            // the filter back to the host's rate swings past what it is given
            [*l, *r] = y.map(|y| y.clamp(-CEILING as f32, CEILING as f32) * level);
        }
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
        unheard_s(v[2], TAIL_S)
    }
    fn clear(&mut self) {
        self.rate.clear();
        self.player.clear();
        self.hands = None;
    }
    fn renew(&mut self) {
        self.rate.clear();
        self.player.renew();
        self.hands = None;
    }
}

#[cfg(test)]
#[path = "rat_tests.rs"]
mod tests;
