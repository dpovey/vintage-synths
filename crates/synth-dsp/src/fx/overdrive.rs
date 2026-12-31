//! An overdrive pedal of about 1980 in three versions: a chip that amplifies the middle and the treble with two diodes round it, so that it clips softly and lets the sound itself
//! through, and a tone control. After the circuit, solved part by part; `notes/drive-ib79.md` says which value is from where, and what is ours.
use super::*;
use crate::oversample::Raised;
use circuit::{Path, VERSIONS};

#[path = "overdrive_circuit.rs"]
mod circuit;

pub const INFO: Info = Info {
    id: "overdrive",
    name: "Overdrive",
    knobs: &[
        Knob { id: "drive", name: "Drive", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "tone", name: "Tone", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
        Knob { id: "level", name: "Level", min: 0.0, max: 1.0, default: 0.85, power: 1.0, unit: Unit::Share },
        Knob { id: "version", name: "Version", min: 0.0, max: VERSIONS.len() as f32 - 1.0, default: 0.0, power: 1.0, unit: Unit::Step },
    ],
    make: |sr| Box::new(Overdrive::new(sr)),
};
/// How long the circuit takes to come to rest after a loud sound.
pub const TAIL_S: f32 = 4.0;

/// What digital full scale is at the jack, as for the other pedals here: what a loud pickup gives at its peaks. An assumption.
const FULL_V: f32 = 1.0;
/// Nothing louder goes in. The circuit is right up to 2 V or so, and with more its transistors and chips would run out of supply, which isn't in it.
const MOST: f32 = 4.0;
/// How fast a knob follows, in hertz.
const HAND_HZ: f32 = 16.0;
const DOUBLINGS: usize = 2;
/// Another version starts from rest, so for so long it plays along unheard; and so long the two then cross over.
const ALONG_S: f32 = 0.06;
const CROSS_S: f32 = 0.03;

struct Overdrive {
    rate: Raised,
    /// One of each, made beforehand. Only the one that is heard runs, but for a moment after a change.
    paths: [Path; VERSIONS.len()],
    now: usize,
    /// The one that comes, and for how many of the host's samples it has run.
    next: Option<(usize, usize)>,
    /// Those that it runs unheard, and that they cross over.
    along: usize,
    cross: usize,
    /// Where drive, tone and level are on their way to.
    hands: Option<[f32; 3]>,
    glide: f32,
}
impl Overdrive {
    fn new(sr: f32) -> Self {
        Self::finer(sr, DOUBLINGS)
    }
    fn finer(sr: f32, doublings: usize) -> Self {
        let rate = Raised::new(sr, doublings);
        let paths = std::array::from_fn(|i| Path::new(i, rate.hertz()));
        Self { rate, paths, now: 0, next: None, along: (ALONG_S * sr) as usize, cross: (CROSS_S * sr) as usize, hands: None, glide: pole(HAND_HZ, sr) }
    }
    fn turn(&mut self, hands: [f32; 3], which: usize) {
        self.paths[which].turn(hands.map(|x| x as f64));
    }
}

impl Effect for Overdrive {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let to: [f32; 3] = std::array::from_fn(|i| v[i].clamp(0.0, 1.0));
        let version = (v[3].round().max(0.0) as usize).min(VERSIONS.len() - 1);
        let fresh = self.hands.is_none();
        let mut hands = *self.hands.get_or_insert(to);
        if fresh {
            // nothing sounds, so there is nothing to cross over from
            if version != self.now { self.paths[version].clear() }
            (self.now, self.next) = (version, None);
            self.turn(hands, version);
            self.paths[version].settle();
        }
        for (l, r) in left.iter_mut().zip(right) {
            if self.next.is_none() && version != self.now {
                self.paths[version].clear();
                self.turn(hands, version);
                self.paths[version].settle();
                self.next = Some((version, 0));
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
                    let path = &mut self.paths[self.now];
                    self.rate.through(x, |x| path.process(volts(x)).map(|y| y as f32))
                }
                Some((next, ran)) => {
                    let [old, new] = self.paths.get_disjoint_mut([self.now, next]).expect("it changes to another one");
                    let turn = (ran.saturating_sub(self.along) as f32 / self.cross as f32).min(1.0);
                    // without a corner at either end
                    let share = (turn * turn * (3.0 - 2.0 * turn)) as f64;
                    let y = self.rate.through(x, |x| {
                        let (a, b) = (old.process(volts(x)), new.process(volts(x)));
                        [0, 1].map(|i| (a[i] + (b[i] - a[i]) * share) as f32)
                    });
                    if turn == 1.0 { (self.now, self.next) = (next, None) } else { self.next = Some((next, ran + 1)) }
                    y
                }
            };
            [*l, *r] = y.map(|y| y / FULL_V);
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
#[path = "overdrive_tests.rs"]
mod tests;
