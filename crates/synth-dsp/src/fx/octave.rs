//! An octave fuzz of the 1970s: a transformer and two diodes fold the wave over, so that most of what comes out is an octave up. After the circuit, solved part by part, with
//! the guitar that plays it. And an older pedal that this one was made after, as a second circuit to switch to; `notes/fuzz-ty75.md` says which value is from where, and what is ours.
use super::*;
use crate::oversample::Raised;
use circuit::{CIRCUITS, Path};
use switched::{Plays, Switched};

#[path = "octave_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "octave",
    name: "Octave Fuzz",
    knobs: &[
        Knob { id: "volume", name: "Volume", min: 0.0, max: 1.0, default: 0.7, power: 1.0, unit: Unit::Share },
        Knob { id: "boost", name: "Boost", min: 0.0, max: 1.0, default: 0.2, power: 1.0, unit: Unit::Share },
        Knob { id: "guitar", name: "Guitar", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Share },
        Knob { id: "tone", name: "Tone", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Share },
        Knob { id: "octave", name: "Octave", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Step },
        // the older pedal
        Knob { id: "circuit", name: "Circuit", min: 0.0, max: CIRCUITS as f32 - 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Octave::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 3.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// A loud sound moves the first base's large capacitor, which comes back in some 5 s. So it runs on for a while after it is silent, and a silence of so many seconds in which it
/// didn't run leaves it at rest. Shorter ones find it as it was.
const AWAKE_S: f32 = 3.0;
const RESTED_S: f32 = 10.0;
/// How fast a knob follows, in hertz.
const HAND_HZ: f32 = 16.0;
const DOUBLINGS: usize = 2;
/// The circuit gives several volts, as it has no clipper to ground. So that a guitar's track stays under full scale, it comes out 22 dB lower than that.
const DOWN: f64 = 0.08;
/// Folded over, the sound stands to one side of zero. The next pedal's or the amplifier's input capacitor takes that off, which begins about here.
const BLOCK_HZ: f32 = 7.0;

/// An audio pot, as the guitar's two and the pedal's volume are: an eighth at half. The usual ones are at 10 to 15 % there.
fn audio(turned: f64) -> f64 {
    turned * turned * turned
}

struct Octave {
    rate: Raised,
    paths: Switched<Path, CIRCUITS>,
    /// Where the knobs are on their way to.
    hands: Option<[f32; 5]>,
    glide: f32,
    /// The steady part of what comes out.
    steady: [f32; 2],
    block: f32,
    sr: f32,
    /// How many of the host's samples it has not run for.
    asleep: usize,
}
impl Octave {
    fn new(sr: f32) -> Self {
        Self::finer(sr, DOUBLINGS)
    }
    fn finer(sr: f32, doublings: usize) -> Self {
        let rate = Raised::new(sr, doublings);
        Self { paths: Switched::new(sr, std::array::from_fn(|i| Path::at(i, rate.hertz()))), rate, hands: None, glide: pole(HAND_HZ, sr), steady: [0.0; 2], block: pole(BLOCK_HZ, sr), sr, asleep: 0 }
    }
}
impl Plays for Path {
    type Hands = [f32; 5];
    fn turn(&mut self, hands: [f32; 5]) {
        let [_, boost, guitar, tone, octave] = hands.map(|x| x as f64);
        // the boost pot is a reverse audio one: it has most of its ohms in the first half of its turn
        Path::turn(self, 1.0 - audio(1.0 - boost), audio(guitar), audio(tone), octave);
    }
    #[inline]
    fn play(&mut self, volts: [f64; 2]) -> [f64; 2] {
        self.process(volts)
    }
    fn clear(&mut self) {
        Path::clear(self);
    }
}

impl Effect for Octave {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let mut to: [f32; 5] = std::array::from_fn(|i| v[i].clamp(0.0, 1.0));
        to[4] = to[4].round();
        let fresh = self.hands.is_none();
        let mut hands = *self.hands.get_or_insert(to);
        let circuit = (v[5].round().max(0.0) as usize).min(CIRCUITS - 1);
        if fresh { self.paths.begin(circuit, hands) }
        for (l, r) in left.iter_mut().zip(right) {
            self.paths.to(circuit, hands);
            if hands != to {
                for (hand, to) in hands.iter_mut().zip(to) {
                    *hand += (to - *hand) * self.glide;
                    if (to - *hand).abs() < 1e-5 { *hand = to }
                }
                self.paths.turn(hands);
            }
            let x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST));
            let mut y = self.paths.through(&mut self.rate, x, |x| (x * FULL_V) as f64, |y| (y * DOWN) as f32);
            for (y, steady) in y.iter_mut().zip(&mut self.steady) {
                *steady += (*y - *steady) * self.block;
                *y -= *steady;
            }
            [*l, *r] = y.map(|y| y * audio(hands[0] as f64) as f32 / FULL_V);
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
        unheard_s(v[0], TAIL_S).max(AWAKE_S)
    }
    fn clear(&mut self) {
        self.rate.clear();
        self.paths.clear();
        self.steady = [0.0; 2];
        self.asleep = 0;
        self.hands = None;
    }
}

#[cfg(test)]
#[path = "octave_tests.rs"]
mod tests;
