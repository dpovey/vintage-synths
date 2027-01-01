//! A studio equalizer of 1961: a network of pots, capacitors and coils that only takes away, and a valve amplifier that gives back what it took. Boost and cut of the same bass are two
//! circuits with corners in different places, so both at once don't cancel. `notes/eq-pu61.md` says what is the original's and what is ours.
use super::*;
use crate::{oversample::Raised, taper::audio_taper};

#[path = "passive_circuit.rs"]
mod circuit;
#[path = "passive_network.rs"]
mod network;
use circuit::Amplifier;
use network::{CUTS, Chosen, HIGHS, LOWS, Network, Path, Place, Values};

const fn share(id: &'static str, name: &'static str, default: f32) -> Knob { Knob { id, name, min: 0.0, max: 1.0, default, power: 1.0, unit: Unit::Share } }
const fn step(id: &'static str, name: &'static str, last: usize, default: f32) -> Knob { Knob { id, name, min: 0.0, max: last as f32, default, power: 1.0, unit: Unit::Step } }
const fn decibels(id: &'static str, name: &'static str) -> Knob { Knob { id, name, min: -18.0, max: 18.0, default: 0.0, power: 1.0, unit: Unit::Decibels } }
pub const INFO: Info = Info {
    id: "passive",
    name: "Passive Equalizer",
    knobs: &[
        step("in", "EQ In", 1, 1.0),
        step("low", "Low Frequency", LOWS.len() - 1, 2.0),
        share("lowboost", "Low Boost", 0.0),
        share("lowatten", "Low Atten", 0.0),
        step("high", "High Frequency", HIGHS.len() - 1, 3.0),
        share("width", "Bandwidth", 0.5),
        share("highboost", "High Boost", 0.0),
        step("cut", "Atten Select", CUTS.len() - 1, 1.0),
        share("highatten", "High Atten", 0.0),
        decibels("drive", "Drive"),
        decibels("level", "Level"),
    ],
    make: |sr| Box::new(Equalizer::new(sr)),
};
/// How long it goes on above -100 dB after a loud sound: 1.0 s after the lowest notes, as the second valve's bias comes back, and 1.1 after noise far beyond full scale.
pub const TAIL_S: f32 = 1.5;
/// Digital full scale as a sine's peak, in volts: +22 dBu, so that +4 dBu is at -18 dB. The same as Comp-Te62's.
pub const FULL_V: f64 = 13.8;
/// With every knob at 0 the maker promises neither loss nor gain. Ours has 0.76 dB too much, which this takes away.
const EVEN: f64 = 0.9157;
/// The most that gets in, in volts behind the line's ohms: full scale with the drive full up. Both valves have long shut by then.
const MOST: f64 = 2.0 * FULL_V * 8.0;
const HAND_HZ: f32 = 18.0;
/// DRIVE's is a slower one. What is behind the amplifier goes up as soon as the drive goes down, and the circuit still holds the loud bass from before.
const DRIVE_HZ: f32 = 4.0;
/// When both sides have been given the same for so long, and have come out the same to within this, one works for both again.
const SAME_S: f32 = 0.5;
const SAME: f32 = 1e-7;
/// To four times 44.1 or 48 kHz, or twice 88.2 or 96: the treble's curves reach up to 20 kHz, and what clips folds back.
const DOUBLINGS: usize = 2;
/// A host that runs as fast as that has it already.
const ENOUGH_HZ: f32 = 150e3;
/// How often the knobs take a new place, however the host cuts its blocks: each is a new matrix, and steps of a boost that are too large can be heard.
const LOOKS_HZ: f32 = 12_000.0;

/// Where its knobs are: five pots, and two levels in dB.
type Hands = [f32; 7];

struct Equalizer {
    network: Network,
    paths: [Path; 2],
    amplifiers: [Amplifier; 2],
    rate: Option<Raised>,
    hands: Option<(Hands, Chosen)>,
    /// What the hands follow.
    pulls: Hands,
    glide: [f32; 2],
    /// What goes in and what comes out is multiplied by these, and by how much they go on.
    gains: [f64; 2],
    steps: [f64; 2],
    aims: [f64; 2],
    until: usize,
    look: usize,
    /// Both sides are the same, as on a mono track: then the first one's sound is the second's too. And for how many samples they have been while each worked for itself.
    alike: bool,
    same: usize,
    enough: usize,
}
impl Equalizer {
    fn new(sr: f32) -> Self {
        let rate = (sr < ENOUGH_HZ).then(|| Raised::new(sr, DOUBLINGS));
        let hertz = rate.as_ref().map_or(sr as f64, Raised::hertz);
        let values = Values::read();
        let before = values.before_grids();
        let look = (sr / LOOKS_HZ).round().max(1.0) as usize;
        Self {
            paths: [Path::new(&values), Path::new(&values)], network: Network::new(values, hertz), amplifiers: [0, 1].map(|_| Amplifier::new(hertz, before)), rate,
            hands: None, pulls: [0.0; 7], glide: [HAND_HZ, DRIVE_HZ].map(|hz| pole(hz, sr / look as f32)), gains: [0.0; 2], steps: [0.0; 2], aims: [0.0; 2], until: 0, look, alike: true, same: 0, enough: (SAME_S * sr) as usize,
        }
    }
    /// From here on one works for both, from where the first one is.
    fn join(&mut self) {
        let ([pa, pb], [a, b]) = (&mut self.paths, &mut self.amplifiers);
        pb.follow(pa);
        b.follow(a);
        (self.alike, self.same) = (true, 0);
    }
    fn turn(&mut self, v: &[f32]) {
        self.until = self.look;
        (self.gains, self.steps) = (self.aims, [0.0; 2]);
        let at = |i: usize| v[i].clamp(INFO.knobs[i].min, INFO.knobs[i].max);
        let step = |i: usize| at(i).round() as usize;
        // the key: as if every boost and cut stood at 0, as the maker puts it
        let on = step(0) as f32;
        let to: Hands = [on * audio_taper(at(2)), on * audio_taper(at(3)), on * at(6), on * at(8), at(5), at(9), at(10)];
        let chosen = self.network.values().chosen(step(1), step(4), step(7));
        if self.hands == Some((to, chosen)) { return }
        let hands = self.hands.map_or((to, chosen), |(h, c)| {
            // two in a row, so that a hand doesn't begin with a jerk
            let follow = |from: Hands, to: Hands| -> Hands { std::array::from_fn(|i| { let x = from[i] + (to[i] - from[i]) * self.glide[(i == 5) as usize]; if (to[i] - x).abs() < 1e-4 { to[i] } else { x } }) };
            self.pulls = follow(self.pulls, to);
            (follow(h, self.pulls), c.towards(chosen, self.glide[0] as f64))
        });
        if self.hands.is_none() { self.pulls = to }
        let ([low_boost, low_cut, high_boost, high_cut, width, drive, level], chosen) = (hands.0.map(|x| x as f64), hands.1);
        self.network.set(&Place { low_boost, low_cut, high_boost, high_cut, width, chosen }, &mut self.paths);
        let times = |db: f64| 10f64.powf(db / 20.0);
        // the source's volts are twice those at the input, which has the line's ohms
        self.aims = [2.0 * FULL_V * times(drive), EVEN / FULL_V * times(level - drive)];
        if self.hands.is_some() { self.steps = std::array::from_fn(|i| (self.aims[i] - self.gains[i]) / self.look as f64) } else { self.gains = self.aims }
        self.hands = Some(hands);
    }
}
impl Effect for Equalizer {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.iter_mut().zip(right) {
            if self.until == 0 { self.turn(v) }
            self.until -= 1;
            let alike = &mut self.alike;
            let (network, [pa, pb], [a, b], [into, out]) = (&self.network, &mut self.paths, &mut self.amplifiers, self.gains);
            let given = *l == *r;
            let x = [*l, *r].map(|x| (x as f64 * into).clamp(-MOST, MOST) as f32);
            let mut play = |[l, r]: [f32; 2]| {
                if *alike && l != r {
                    pb.follow(pa);
                    b.follow(a);
                    *alike = false;
                }
                let left = (a.process(network.process(pa, l as f64)) * out) as f32;
                [left, if *alike { left } else { (b.process(network.process(pb, r as f64)) * out) as f32 }]
            };
            [*l, *r] = match &mut self.rate { Some(rate) => rate.through(x, play), None => play(x) };
            if !self.alike {
                self.same = if given && (*l - *r).abs() < SAME { self.same + 1 } else { 0 };
                if self.same > self.enough { self.join() }
            }
            self.gains = std::array::from_fn(|i| self.gains[i] + self.steps[i]);
        }
    }
    fn levels(&self, _: &[f32]) -> [f32; 2] { [0.0, 1.0] }
    fn gap_s(&self, _: &[f32]) -> f32 { TAIL_S }
    fn clear(&mut self) {
        self.paths.iter_mut().for_each(Path::clear);
        self.amplifiers.iter_mut().for_each(Amplifier::clear);
        if let Some(r) = &mut self.rate { r.clear() }
        self.alike = true;
        self.wake();
    }
    /// The knobs moved on while nothing played, and what is left in the two sides is too little to tell them apart.
    fn wake(&mut self) {
        (self.hands, self.until) = (None, 0);
        if !self.alike { self.join() }
    }
}

#[cfg(test)]
#[path = "passive_tests.rs"]
mod tests;
