//! A loudspeaker cabinet with two things that turn: a horn for the treble, and a drum below the bass loudspeaker. Based on the Leslie 122: its valve amplifier, its crossover
//! at 800 Hz, and a horn whose sound was measured all round. An organ plays into it, and so can anything else.
//!
//! What reaches a microphone comes straight from the horn's mouth and off four walls. Each way gets longer and shorter as the horn turns, and hears it from another side.
//! `notes/organ-h55.md` says which numbers are measured and which are assumed.

use crate::multimode::{Svf, Tuned};
use std::f32::consts::{FRAC_1_SQRT_2, TAU};

#[path = "rotary_circuit.rs"]
mod circuit;

/// The switch on the organ: half a moon.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Turning { Still, Slow, Fast }

/// The amplifier, at twice the host's rate: volts between both ends of the line in, and the loudspeakers' volts out.
pub struct Amplifier {
    solved: circuit::Solved,
    volume: crate::solver::Which,
    /// What the output transformer turns its volts down by.
    down: f64,
}
impl Amplifier {
    pub fn new(rate: f64) -> Self {
        let (solved, volume, turns) = circuit::amplifier(rate);
        let mut it = Self { solved, volume, down: 1.0 / turns };
        it.volume(1.0);
        it
    }
    /// The trimmer on its chassis, 0 to 1.
    pub fn volume(&mut self, at: f64) { self.solved.size(self.volume, trimmed(at)) }
    #[inline]
    pub fn process(&mut self, volts: f64) -> f64 {
        self.solved.process([0.5 * volts, -0.5 * volts])[0] * self.down
    }
    pub fn clear(&mut self) { self.solved.reset() }
    /// Samples that weren't solved.
    pub fn missed(&self) -> usize { self.solved.missed }
}
/// Siemens across the line with the trimmer there.
fn trimmed(at: f64) -> f64 { 1.0 / (circuit::VOLUME * at.clamp(0.0, 1.0) + 1.0) }

/// One of the two that turn: turns a second when slow and when fast, how fast it can speed up and slow down at most, and in how many seconds it comes closer at the end.
/// The speeds are those that owners measured; the rest follows a recording of a cabinet.
#[derive(Clone)]
struct Turner {
    speeds: [f32; 2],
    /// In turns a second for each second: at a standstill, and for each turn a second faster; at most; and when it slows down.
    pull: [f32; 4],
    late_s: [f32; 2],
    hz: f32,
    at: f32,
    way: f32,
}
impl Turner {
    fn horn() -> Self { Self { speeds: [48.0 / 60.0, 400.0 / 60.0], pull: [4.8, 0.0, 4.8, 3.8], late_s: [0.5, 0.5], hz: 0.8, at: 0.0, way: 1.0 } }
    fn drum() -> Self { Self { speeds: [40.0 / 60.0, 395.0 / 60.0], pull: [0.15, 0.267, 0.89, 0.66], late_s: [2.86, 2.8], hz: 0.667, at: 0.3, way: -1.0 } }
    fn step(&mut self, to: Turning, seconds: f32) {
        let to = match to { Turning::Still => 0.0, Turning::Slow => self.speeds[0], Turning::Fast => self.speeds[1] };
        let [still, more, most, brake] = self.pull;
        let pull = if to > self.hz { ((to - self.hz) / self.late_s[0]).min(most).min(still + more * self.hz) } else { ((to - self.hz) / self.late_s[1]).max(-brake) };
        self.hz += pull * seconds;
        // a belt doesn't creep for ever
        if to == 0.0 && self.hz < 0.02 { self.hz = 0.0 }
        self.at = (self.at + self.way * self.hz * seconds).rem_euclid(1.0);
    }
}

/// How loud the horn is towards an angle, against its mean all round, below 1 kHz, between, and above 3.7 kHz: each the first five terms of a series of cosines. Fitted to
/// the 25 curves of figure 7 of Smith, Serafin, Abel and Berners, "Doppler simulation and the Leslie" (2002), to 1.9 dB from 500 Hz to 6 kHz.
const ROUND: [[f32; 5]; 3] = [[1.057, 0.453, -0.127, -0.147, -0.089], [0.654, 0.330, 0.934, 0.456, 0.337], [0.933, -0.149, -0.646, -0.371, -0.269]];
const SPLIT_HZ: [f32; 2] = [1000.0, 3693.0];
/// That mean with its driver, to 1 dB: a high-pass, a low-pass, and two peaks. Hertz, Q, and how much a peak stands out.
const HORN: [(f32, f32, f32); 4] = [(569.5, 0.487, 0.0), (3225.0, 0.794, 0.0), (1696.0, 2.454, 2.646), (673.6, 8.817, 3.061)];
const CROSSOVER_HZ: f32 = 800.0;
/// Below this the vented box gives little: assumed.
const BOX_HZ: f32 = 50.0;
/// The drum turns only what is above this; and how much louder it is in front than on average. Both assumed: below 200 Hz a wave is longer than the cabinet.
const DRUM_HZ: f32 = 200.0;
const DRUM: f32 = 0.35;
/// From the axis to the horn's mouth and the drum's, in metres, and half the width and depth of the cabinet.
const RADIUS: [f32; 2] = [0.18, 0.16];
const WALLS: [f32; 2] = [0.37, 0.26];
/// What a wall gives back: assumed.
const WALL: f32 = 0.45;
const SOUND_M_S: f32 = 343.0;
const FURTHEST_M: f32 = 3.0;

/// Where the two microphones are.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mics {
    /// From the axis, in metres.
    pub metres: f32,
    /// Between them, seen from the axis, in turns.
    pub apart: f32,
}

/// Samples between two looks at where everything is.
const LOOK: usize = 16;
const WAYS: usize = 5;
/// A way from a mouth to a microphone: how many samples it takes, and how loud each band is at its end.
#[derive(Clone, Copy, Default)]
struct Way { late: f32, loud: [f32; 4] }
impl Way {
    fn toward(&mut self, by: &Self) {
        self.late += by.late;
        for (x, b) in self.loud.iter_mut().zip(by.loud) { *x += b }
    }
    fn share(from: &Self, to: &Self) -> Self {
        Self { late: (to.late - from.late) / LOOK as f32, loud: std::array::from_fn(|i| (to.loud[i] - from.loud[i]) / LOOK as f32) }
    }
}
/// A low-pass of the first order, by the trapezoidal rule.
#[derive(Clone, Copy)]
struct Soft { k: f32, z: f32 }
impl Soft {
    fn new(hz: f32, sr: f32) -> Self { let g = (0.5 * TAU * hz.min(0.45 * sr) / sr).tan(); Self { k: g / (1.0 + g), z: 0.0 } }
    #[inline]
    fn next(&mut self, x: f32) -> f32 { let v = self.k * (x - self.z); let y = v + self.z; self.z = y + v; y }
}

/// The crossover and all behind it, at the host's rate.
pub struct Rotors {
    sr: f32,
    horn: Turner,
    drum: Turner,
    cross: [(Svf, Tuned); 2],
    mouth: [(Svf, Tuned); 4],
    split: [Soft; 2],
    vented: (Svf, Tuned),
    above: Soft,
    /// What left the horn's mouth, in three bands, and the drum's, all of it in the first two. Four at a time are as quick as one.
    air: [Box<[[f32; 4]]>; 2],
    at: usize,
    ways: [[Way; WAYS + 1]; 2],
    by: [[Way; WAYS + 1]; 2],
    until: usize,
    fresh: bool,
    /// Samples of rest that it has yet to turn by: it turns `LOOK` at a time then too, however the host cuts its blocks.
    rested: usize,
    /// How loud the horn and the drum are.
    loud: [f32; 2],
}
impl Rotors {
    pub fn new(sr: f32) -> Self {
        let svf = |hz: f32, q: f32| (Svf::default(), Tuned::new(hz.min(0.45 * sr), q, sr));
        let room = (((2.0 * FURTHEST_M + 2.0) / SOUND_M_S * sr) as usize + 8).next_power_of_two();
        Self {
            sr, horn: Turner::horn(), drum: Turner::drum(),
            cross: [svf(CROSSOVER_HZ, FRAC_1_SQRT_2), svf(CROSSOVER_HZ, FRAC_1_SQRT_2)], mouth: HORN.map(|(hz, q, _)| svf(hz, q)),
            split: SPLIT_HZ.map(|hz| Soft::new(hz, sr)), vented: svf(BOX_HZ, FRAC_1_SQRT_2), above: Soft::new(DRUM_HZ, sr),
            air: std::array::from_fn(|_| vec![[0.0; 4]; room].into()), at: 0, ways: Default::default(), by: Default::default(), until: 0, fresh: true, rested: 0, loud: [1.0; 2],
        }
    }
    /// How loud the horn and the drum are to be, 1 as they are. It takes `LOOK` samples to get there.
    pub fn balance(&mut self, loud: [f32; 2]) { self.loud = loud }
    /// Turns a second of the horn and the drum.
    pub fn speeds(&self) -> [f32; 2] { [self.horn.hz, self.drum.hz] }
    /// Where they point, in turns: for a picture of them.
    pub fn points(&self) -> [f32; 2] { [self.horn.at, self.drum.at] }
    /// As it is when nothing has sounded for long. What turns goes on turning.
    pub fn clear(&mut self) {
        for f in self.cross.iter_mut().chain(&mut self.mouth).chain([&mut self.vented]) { f.0.reset() }
        for s in self.split.iter_mut().chain([&mut self.above]) { s.z = 0.0 }
        for air in &mut self.air { air.fill([0.0; 4]) }
    }
    /// As a new one.
    pub fn reset(&mut self) {
        self.clear();
        (self.horn, self.drum) = (Turner::horn(), Turner::drum());
        (self.at, self.until, self.fresh, self.rested) = (0, 0, true, 0);
    }
    /// From the start: both at the speed they are set to.
    pub fn settle(&mut self, to: Turning) {
        for t in [&mut self.horn, &mut self.drum] { t.hz = match to { Turning::Still => 0.0, Turning::Slow => t.speeds[0], Turning::Fast => t.speeds[1] } }
        self.fresh = true;
    }
    /// Time goes by in silence.
    pub fn rest(&mut self, to: Turning, samples: usize) {
        // it has turned by the rest of its last look already
        let ahead = self.until.min(samples);
        (self.until, self.fresh) = (self.until - ahead, true);
        self.rested += samples - ahead;
        while self.rested >= LOOK {
            self.turn(to, LOOK);
            self.rested -= LOOK;
        }
    }
    fn turn(&mut self, to: Turning, samples: usize) { for t in [&mut self.horn, &mut self.drum] { t.step(to, samples as f32 / self.sr) } }
    fn look(&self, mics: Mics) -> [[Way; WAYS + 1]; 2] {
        let metres = mics.metres.clamp(0.3, FURTHEST_M);
        std::array::from_fn(|side| {
            let (my, mx) = ((side as f32 - 0.5) * mics.apart * TAU).sin_cos();
            let mic = [mx * metres, my * metres];
            // the nearest that a mouth comes is no delay at all
            let way = |turner: &Turner, radius: f32, wall: Option<(usize, f32)>| {
                let (s, c) = (TAU * turner.at).sin_cos();
                let mut points = [c, s];
                let mut mouth = [c * radius, s * radius];
                if let Some((axis, side)) = wall { points[axis] = -points[axis]; mouth[axis] = 2.0 * side * WALLS[axis] - mouth[axis] }
                let to = [mic[0] - mouth[0], mic[1] - mouth[1]];
                let far = to[0].hypot(to[1]).max(0.05);
                let facing = (to[0] * points[0] + to[1] * points[1]) / far;
                ((far - (metres - radius)).max(0.0) / SOUND_M_S * self.sr, metres / far, facing)
            };
            std::array::from_fn(|i| {
                if i == WAYS {
                    let (late, loud, facing) = way(&self.drum, RADIUS[1], None);
                    let [deep, scoop] = [1.0, loud.min(2.0) * (1.0 + DRUM * facing)].map(|x| x * self.loud[1]);
                    return Way { late, loud: [deep, scoop, 0.0, 0.0] };
                }
                let wall = [None, Some((0, 1.0)), Some((0, -1.0)), Some((1, 1.0)), Some((1, -1.0))][i];
                let (late, loud, facing) = way(&self.horn, RADIUS[0], wall);
                let loud = loud * if wall.is_some() { WALL } else { 1.0 } * self.loud[0];
                // the series in cos(n a), from cos(a)
                let (mut last, mut now, mut sums) = (1.0, facing, ROUND.map(|r| r[0]));
                for n in 1..5 {
                    for (s, r) in sums.iter_mut().zip(&ROUND) { *s += r[n] * now }
                    (last, now) = (now, 2.0 * facing * now - last);
                }
                let [a, b, c] = sums.map(|s| s * loud);
                Way { late, loud: [a, b, c, 0.0] }
            })
        })
    }
    /// The loudspeakers' sound in, and what each microphone hears.
    #[inline]
    pub fn process(&mut self, x: f32, to: Turning, mics: Mics) -> [f32; 2] {
        if self.until == 0 {
            self.until = LOOK;
            if self.fresh {
                let late = std::mem::take(&mut self.rested);
                self.turn(to, late);
                (self.ways, self.fresh) = (self.look(mics), false);
            }
            self.turn(to, LOOK);
            let next = self.look(mics);
            for (by, (from, to)) in self.by.iter_mut().zip(self.ways.iter().zip(&next)) { for i in 0..=WAYS { by[i] = Way::share(&from[i], &to[i]) } }
        }
        self.until -= 1;

        let [low, high] = &mut self.cross;
        let (bass, mut y) = (low.0.next(x, &low.1).low, high.0.next(x, &high.1).high);
        for (i, ((f, t), (_, q, peak))) in self.mouth.iter_mut().zip(HORN).enumerate() {
            let out = f.next(y, t);
            y = match i { 0 => out.high, 1 => out.low, _ => y + (peak - 1.0) / q * out.band };
        }
        let lows = self.split[0].next(y);
        let highs = y - self.split[1].next(y);
        let bass = self.vented.0.next(bass, &self.vented.1).high;
        let deep = self.above.next(bass);
        let places = self.air[0].len() - 1;
        self.air[0][self.at] = [lows, y - lows - highs, highs, 0.0];
        self.air[1][self.at] = [deep, bass - deep, 0.0, 0.0];
        let mut heard = [0.0; 2];
        for (heard, (ways, by)) in heard.iter_mut().zip(self.ways.iter_mut().zip(&self.by)) {
            for (i, (way, by)) in ways.iter_mut().zip(by).enumerate() {
                let back = way.late as usize;
                let t = way.late - back as f32;
                // the cubic through four places, read between the second and the third
                let w = [-t * (t - 1.0) * (t - 2.0) / 6.0, (t + 1.0) * (t - 1.0) * (t - 2.0) / 2.0, -(t + 1.0) * t * (t - 2.0) / 2.0, (t + 1.0) * t * (t - 1.0) / 6.0];
                let air = &self.air[(i == WAYS) as usize];
                let mut came = [0.0f32; 4];
                for (k, w) in w.into_iter().enumerate() {
                    // the newest place has none after it, so all ways are one sample longer
                    let p = &air[(self.at + 2 * places + 2 - back - k) & places];
                    for b in 0..4 { came[b] += w * p[b] }
                }
                let came: [f32; 4] = std::array::from_fn(|b| came[b] * way.loud[b]);
                *heard += (came[0] + came[1]) + (came[2] + came[3]);
                way.toward(by);
            }
        }
        self.at = (self.at + 1) & places;
        heard
    }
    /// What it holds back, in samples.
    pub const LATENCY: f32 = 1.0;
    /// Until the last echo has come.
    pub const TAIL_S: f32 = 0.1;
}

#[cfg(test)]
#[path = "rotary_tests.rs"]
mod tests;
