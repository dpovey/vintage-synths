//! A distortion pedal of the late 1970s: a slow chip that is asked to amplify 2300 times, two diodes that clip what comes out, and a filter that takes the edge
//! off. After the circuit, solved part by part; `notes/drive-pc79.md` says which value is from where, and what is ours.
use super::*;
use crate::{oversample::Doubled, taper::audio_taper};
use circuit::{POT, Path};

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

/// The clipper's edges take a few microseconds, so the circuit runs at 8 times a host's 44.1 or 48 kHz: each step here doubles the rate.
#[derive(Clone, Default)]
struct Raised {
    steps: [Doubled; 3],
}
impl Raised {
    /// How many doublings a host's rate needs.
    fn needs(sr: f32) -> usize {
        if sr < 50e3 { 3 } else if sr < 100e3 { 2 } else { 1 }
    }
    /// `x` through `play` at the higher rate, which goes over the samples in place.
    #[inline]
    fn through(sides: &mut [Self; 2], doublings: usize, x: [f32; 2], mut play: impl FnMut([f32; 2]) -> [f32; 2]) -> [f32; 2] {
        let mut v = [[0.0f32; 8]; 2];
        for (side, (v, x)) in sides.iter_mut().zip(v.iter_mut().zip(x)) {
            v[0] = x;
            for (d, step) in side.steps[..doublings].iter_mut().enumerate() {
                let before = *v;
                for i in 0..1 << d { [v[2 * i], v[2 * i + 1]] = step.up(before[i]) }
            }
        }
        for i in 0..1 << doublings { [v[0][i], v[1][i]] = play([v[0][i], v[1][i]]) }
        for (side, v) in sides.iter_mut().zip(&mut v) {
            for (d, step) in side.steps[..doublings].iter_mut().enumerate().rev() {
                for i in 0..1 << d { v[i] = step.down([v[2 * i], v[2 * i + 1]]) }
            }
        }
        [v[0][0], v[1][0]]
    }
    fn clear(&mut self) {
        for s in &mut self.steps { s.clear() }
    }
}

struct Rat {
    rate: [Raised; 2],
    doublings: usize,
    path: Path,
    /// Where the three knobs are on their way to.
    hands: Option<[f32; 3]>,
    glide: f32,
}
impl Rat {
    fn new(sr: f32) -> Self {
        let doublings = Raised::needs(sr);
        Self { rate: Default::default(), doublings, path: Path::new(sr as f64 * (1 << doublings) as f64), hands: None, glide: pole(HAND_HZ, sr) }
    }
}

impl Effect for Rat {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let to: [f32; 3] = std::array::from_fn(|i| v[i].clamp(0.0, 1.0));
        let mut fresh = self.hands.is_none();
        let hands = self.hands.get_or_insert(to);
        for (l, r) in left.iter_mut().zip(right) {
            if fresh || *hands != to {
                for (hand, to) in hands.iter_mut().zip(to) {
                    *hand += (to - *hand) * self.glide;
                    if (to - *hand).abs() < 1e-5 { *hand = to }
                }
                // both pots are A types, and more of either is more ohms: a filter that is turned up is darker
                self.path.ohms([hands[0], hands[1]].map(|x| POT * audio_taper(x) as f64));
                fresh = false;
            }
            let level = audio_taper(hands[2]) / FULL_V;
            let x = [&*l, &*r].map(|x| if x.is_finite() { x.clamp(-MOST, MOST) } else { 0.0 });
            let path = &mut self.path;
            let y = Raised::through(&mut self.rate, self.doublings, x, |x| path.process(x.map(|x| (x * FULL_V) as f64)).map(|y| y as f32));
            [*l, *r] = y.map(|y| y * level);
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
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.0
    }
    fn clear(&mut self) {
        for r in &mut self.rate { r.clear() }
        self.path.clear();
        self.hands = None;
    }
}

#[cfg(test)]
#[path = "rat_tests.rs"]
mod tests;
