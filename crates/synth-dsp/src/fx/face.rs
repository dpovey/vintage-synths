//! A fuzz pedal of the 1960s with two transistors, germanium or silicon, and a treble booster with one, each with the guitar that it loads. After the circuits, solved
//! part by part; `notes/fuzz-da66.md` says which value is from where, and what is ours.
use super::*;
use crate::oversample::Raised;
use circuit::{BOOSTER, CIRCUITS, Path};

#[path = "face_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "face",
    name: "Two-Transistor Fuzz",
    knobs: &[
        Knob { id: "volume", name: "Volume", min: 0.0, max: 1.0, default: 0.7, power: 1.0, unit: Unit::Share },
        Knob { id: "fuzz", name: "Fuzz", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Share },
        Knob { id: "guitar", name: "Guitar", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Share },
        Knob { id: "pickup", name: "Pickup", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Step },
        Knob { id: "circuit", name: "Circuit", min: 0.0, max: CIRCUITS as f32 - 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Face::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 3.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in, so that what a broken plug-in before it sends doesn't get far.
const MOST: f32 = 10.0;
/// How fast a knob follows, in hertz.
const HAND_HZ: f32 = 16.0;
const DOUBLINGS: usize = 2;
/// Another circuit starts from rest, so for so long it plays along unheard; and so long the two then cross over.
const ALONG_S: f32 = 0.06;
const CROSS_S: f32 = 0.03;

/// The booster gives ten times the volts of the fuzz. So that a guitar's track stays under full scale, it comes out 10 dB lower than the circuit has it.
const BOOSTER_DOWN: f64 = 0.316;

/// An audio pot, as the guitar's and the pedal's volume are: an eighth at half. The usual ones are at 10 to 15 % there.
fn audio(turned: f64) -> f64 {
    turned * turned * turned
}

struct Face {
    rate: Raised,
    /// One of each, made beforehand. Only the one that is heard runs, but for a moment after a change.
    paths: [Path; CIRCUITS],
    /// What each is taken down by at the end.
    share: [f64; CIRCUITS],
    now: usize,
    /// The one that comes, and for how many of the host's samples it has run.
    next: Option<(usize, usize)>,
    /// Those that it runs unheard, and that they cross over.
    along: usize,
    cross: usize,
    /// Where volume, fuzz, guitar and pickup are on their way to.
    hands: Option<[f32; 4]>,
    glide: f32,
}
impl Face {
    fn new(sr: f32) -> Self {
        Self::finer(sr, DOUBLINGS)
    }
    fn finer(sr: f32, doublings: usize) -> Self {
        let rate = Raised::new(sr, doublings);
        let paths = std::array::from_fn(|i| Path::new(i, rate.hertz()));
        let share = std::array::from_fn(|i| if i == BOOSTER { BOOSTER_DOWN } else { 1.0 });
        Self { rate, paths, share, now: 0, next: None, along: (ALONG_S * sr) as usize, cross: (CROSS_S * sr) as usize, hands: None, glide: pole(HAND_HZ, sr) }
    }
    fn turn(&mut self, hands: [f32; 4], which: usize) {
        let [_, fuzz, guitar, pickup] = hands.map(|x| x as f64);
        self.paths[which].turn(fuzz, audio(guitar), pickup);
    }
}

impl Effect for Face {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let to: [f32; 4] = std::array::from_fn(|i| v[i].clamp(0.0, 1.0));
        let circuit = (v[4].round().max(0.0) as usize).min(CIRCUITS - 1);
        let fresh = self.hands.is_none();
        let mut hands = *self.hands.get_or_insert(to);
        if fresh {
            // nothing sounds, so there is nothing to cross over from
            if circuit != self.now { self.paths[circuit].clear() }
            (self.now, self.next) = (circuit, None);
            self.turn(hands, circuit);
        }
        for (l, r) in left.iter_mut().zip(right) {
            if self.next.is_none() && circuit != self.now {
                self.paths[circuit].clear();
                self.turn(hands, circuit);
                self.next = Some((circuit, 0));
            }
            if hands != to {
                for (hand, to) in hands.iter_mut().zip(to) {
                    *hand += (to - *hand) * self.glide;
                    if (to - *hand).abs() < 1e-5 { *hand = to }
                }
                self.turn(hands, self.now);
                if let Some((next, _)) = self.next { self.turn(hands, next) }
            }
            let x = [&*l, &*r].map(|x| if x.is_finite() { x.clamp(-MOST, MOST) } else { 0.0 });
            let volts = |x: [f32; 2]| x.map(|x| (x * FULL_V) as f64);
            let y = match self.next {
                None => {
                    let (path, share) = (&mut self.paths[self.now], self.share[self.now]);
                    self.rate.through(x, |x| path.process(volts(x)).map(|y| (y * share) as f32))
                }
                Some((next, ran)) => {
                    let [old, new] = self.paths.get_disjoint_mut([self.now, next]).expect("it changes to another one");
                    let turn = (ran.saturating_sub(self.along) as f32 / self.cross as f32).min(1.0);
                    // without a corner at either end
                    let (from, to) = (self.share[self.now], self.share[next]);
                    let over = (turn * turn * (3.0 - 2.0 * turn)) as f64;
                    let y = self.rate.through(x, |x| {
                        let (a, b) = (old.process(volts(x)), new.process(volts(x)));
                        [0, 1].map(|i| (a[i] * from * (1.0 - over) + b[i] * to * over) as f32)
                    });
                    if turn == 1.0 { (self.now, self.next) = (next, None) } else { self.next = Some((next, ran + 1)) }
                    y
                }
            };
            [*l, *r] = y.map(|y| y * audio(hands[0] as f64) as f32 / FULL_V);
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
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.0
    }
    fn clear(&mut self) {
        self.rate.clear();
        for p in &mut self.paths { p.clear() }
        self.next = None;
        self.hands = None;
    }
}

#[cfg(test)]
#[path = "face_tests.rs"]
mod tests;
