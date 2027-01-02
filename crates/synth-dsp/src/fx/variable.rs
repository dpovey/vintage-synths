//! A studio limiter of 1959 whose sound goes through valves that amplify less the further their grids are pulled down. After the circuit, solved part by part; `notes/comp-fa59.md` says where
//! each value is from, and what is a guess.
//!
//! It is two limiters. For records they can take the sum and the difference of left and right in the place of both, and then a loud sound on one side turns both down alike, so that the picture doesn't lean.
use super::*;
use crate::{made::Made, oversample::Doubled, vu::Needle};
use circuit::Limiter;

#[path = "variable_circuit.rs"]
mod circuit;

const fn step(id: &'static str, name: &'static str, min: f32, max: f32, default: f32) -> Knob { Knob { id, name, min, max, default, power: 1.0, unit: Unit::Step } }
const fn share(id: &'static str, name: &'static str, default: f32) -> Knob { Knob { id, name, min: 0.0, max: 1.0, default, power: 1.0, unit: Unit::Share } }
/// Of the knobs that each channel has, in the order of `INFO`.
const INPUT: usize = 0;
const THRESHOLD: usize = 2;
const TIME: usize = 4;
const DC: usize = 6;
const MODE: usize = 8;
const GANG: usize = 9;
const OUTPUT: usize = 10;
pub const INFO: Info = Info {
    id: "variable",
    name: "Variable-Mu Limiter",
    knobs: &[
        // the dB that the attenuator lets through, of 20
        step("input_l", "Input Gain Left", 0.0, STEPS, 10.0),
        step("input_r", "Input Gain Right", 0.0, STEPS, 10.0),
        share("threshold_l", "Threshold Left", 0.9),
        share("threshold_r", "Threshold Right", 0.9),
        step("time_l", "Time Constant Left", 1.0, 6.0, 1.0),
        step("time_r", "Time Constant Right", 1.0, 6.0, 1.0),
        // inside the original
        share("dc_l", "DC Threshold Left", 0.6),
        share("dc_r", "DC Threshold Right", 0.6),
        // left and right, or lateral and vertical: their sum and difference
        step("mode", "Mode", 0.0, 1.0, 0.0),
        // ours: the right channel's knobs go with the left's
        step("gang", "Gang", 0.0, 1.0, 1.0),
        // ours
        Knob { id: "output", name: "Output", min: -20.0, max: 20.0, default: 0.0, power: 1.0, unit: Unit::Decibels },
    ],
    make: |sr| { static MADE: Made<Variable> = Made::new(); Box::new(MADE.at(sr, Variable::new)) },
};
/// INPUT GAIN has a step for each dB.
const STEPS: f32 = 20.0;
/// Until each TIME CONSTANT has let go of the most that it can hold, so far that it is under a tenth of a dB.
const TAILS_S: [f32; 6] = [1.0, 2.5, 6.0, 12.0, 25.0, 45.0];
pub const TAIL_S: f32 = TAILS_S[5];

/// The peak of a sine at digital full scale, as a studio's converters are often set: +4 dBu, the usual level, is at -18 dB.
const FULL_V: f64 = 13.8;
/// Nothing louder goes in.
const MOST: f32 = 10.0;
/// Volts behind INPUT GAIN that go on at most: twice what a sine at full scale has there with all of the gain, and 13 dB more than what takes the original to the most that it gives.
const INTO_V: f64 = 56.0;
/// How fast a knob follows, in hertz.
const HAND_HZ: f32 = 16.0;
/// Below this it lets nothing through, in hertz: what stands still, the original's transformers never pass on.
const STILL_HZ: f32 = 1.5;

/// What the knobs set for a channel, on its way there: the attenuator, AC and DC THRESHOLD; and for both the matrix, from 0 to 1, and the output.
type Hands = [f64; 8];
fn hands(v: &[f32]) -> Hands {
    let of = |knob: usize, l: usize| v[if v[GANG] > 0.5 { knob } else { knob + l }];
    let gain = |db: f32| 10f64.powf(db as f64 / 20.0);
    let share = |x: f32| x.clamp(0.0, 1.0) as f64;
    [gain(of(INPUT, 0).round() - STEPS), gain(of(INPUT, 1).round() - STEPS), share(of(THRESHOLD, 0)), share(of(THRESHOLD, 1)), share(of(DC, 0)), share(of(DC, 1)), if v[MODE] > 0.5 { 1.0 } else { 0.0 }, gain(v[OUTPUT])]
}
/// TIME CONSTANT of both channels, from 0.
fn times(v: &[f32]) -> [usize; 2] { [0, 1].map(|l| (v[if v[GANG] > 0.5 { TIME } else { TIME + l }].round() as usize).clamp(1, 6) - 1) }
/// Left and right to lateral and vertical, or back, as far as `mode` says: the same sum both ways.
fn matrix([l, r]: [f64; 2], mode: f64) -> [f64; 2] {
    const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;
    [l + ((l + r) * HALF - l) * mode, r + ((l - r) * HALF - r) * mode]
}

#[derive(Clone)]
struct Variable {
    /// What stands still in each side's sound and behind it, and how fast that follows.
    still: [f32; 2],
    after: [f64; 2],
    settle: [f64; 2],
    /// To twice the host's rate and back, unless that is high already.
    rate: Option<[Doubled; 2]>,
    limiter: Limiter,
    hands: Option<Hands>,
    /// A sound has come since it was made, cleared or woken. Until then it stands where the knobs would have brought it long ago, and isn't worked out: so what it plays doesn't hang on how long the
    /// silence was or how the host cuts it up.
    awake: bool,
    glide: f64,
    /// How far each has fallen from where it rests, which is at 1.
    needles: [Needle; 2],
}
impl Variable {
    fn new(sr: f32) -> Self {
        let twice = sr < 80e3;
        let rate = sr as f64 * if twice { 2.0 } else { 1.0 };
        let mut it = Self {
            still: [0.0; 2], after: [0.0; 2], settle: [pole(STILL_HZ, sr) as f64, 1.0 - (-std::f64::consts::TAU * STILL_HZ as f64 / rate).exp()], rate: twice.then(Default::default),
            limiter: Limiter::new(rate), hands: None, awake: false, glide: pole(HAND_HZ, sr) as f64, needles: [Needle::new(sr); 2],
        };
        it.clear();
        it
    }
    /// Both sides' sound through the unit, for one step of the rate that it runs at, from and to digital full scale.
    #[inline]
    fn play(&mut self, x: [f32; 2], h: &Hands) -> [f32; 2] {
        // the generator's own volts are twice what it gives the 600 ohms. INPUT GAIN comes before the matrix: the original's panel calls these knobs by channels, and the others lateral and vertical
        let x = matrix([x[0] as f64 * h[0], x[1] as f64 * h[1]].map(|x| x * FULL_V * 2.0), h[6]);
        let y = matrix(self.limiter.process(x.map(|v| v.clamp(-INTO_V, INTO_V))), h[6]);
        [0, 1].map(|l| {
            self.after[l] += (y[l] - self.after[l]) * self.settle[1];
            ((y[l] - self.after[l]) * h[7] / FULL_V) as f32
        })
    }
    /// As when nothing has come in for long, but for the needles.
    fn still_again(&mut self) {
        if let Some(rate) = &mut self.rate { for r in rate { r.clear() } }
        (self.still, self.after) = ([0.0; 2], [0.0; 2]);
        (self.hands, self.awake) = (None, false);
    }
}

impl Effect for Variable {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let (to, time) = (hands(v), times(v));
        let mut now = self.hands.unwrap_or(to);
        let mut was = [f64::NAN; 4];
        for (l, r) in left.iter_mut().zip(right) {
            let mut x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST));
            // what a slot calls silence wakes nothing: it runs or not by whole blocks
            if !self.awake {
                if x.iter().all(|x| x.abs() < HUSH) {
                    now = to;
                    [*l, *r] = [0.0; 2];
                    for n in &mut self.needles { n.step(0.0) }
                    continue;
                }
                now = to;
                self.awake = true;
                for l in 0..2 { self.limiter.turn(l, now[2 + l], now[4 + l], time[l]) }
                self.limiter.rest([now[4], now[5]]);
            }
            if now != to {
                for (hand, to) in now.iter_mut().zip(to) {
                    *hand += (to - *hand) * self.glide;
                    if (to - *hand).abs() <= 1e-4 * to.abs().max(1e-4) { *hand = to }
                }
            }
            if was != now[2..6] {
                was = [now[2], now[3], now[4], now[5]];
                for l in 0..2 { self.limiter.turn(l, now[2 + l], now[4 + l], time[l]) }
            }
            for (x, still) in x.iter_mut().zip(&mut self.still) {
                *still += (*x - *still) * self.settle[0] as f32;
                *x -= *still;
            }
            let y = match self.rate.take() {
                Some(mut rate) => {
                    let [p, q] = std::array::from_fn(|l| rate[l].up(x[l]));
                    let first = self.play([p[0], q[0]], &now);
                    let second = self.play([p[1], q[1]], &now);
                    let y = std::array::from_fn(|l| rate[l].down([first[l], second[l]]));
                    self.rate = Some(rate);
                    y
                }
                None => self.play(x, &now),
            };
            [*l, *r] = y;
            for (n, draws) in self.needles.iter_mut().zip(self.limiter.draws()) { n.step(1.0 - draws as f32) }
        }
        self.hands = Some(now);
    }
    fn wake(&mut self) { self.still_again() }
    /// It replaces the dry sound.
    fn levels(&self, _: &[f32]) -> [f32; 2] { [0.0, 1.0] }
    fn gap_s(&self, v: &[f32]) -> f32 { times(v).map(|t| TAILS_S[t]).into_iter().fold(0.0, f32::max) }
    fn clear(&mut self) {
        self.still_again();
        for n in &mut self.needles { n.clear() }
    }
    /// The left or lateral channel's.
    fn needle(&self) -> f32 { 1.0 - self.needles[0].shown() }
    /// Both channels' needles.
    fn points(&self) -> [f32; 2] { self.needles.map(|n| 1.0 - n.shown()) }
}
#[cfg(test)]
#[path = "variable_tests.rs"]
mod tests;
