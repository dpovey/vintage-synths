//! A flanger without an LFO: one short delay whose length is set by hand and shortened by the sound's own level. Mixed with the dry
//! sound it cuts a comb of notches, which moves as each note fades; alone it bends the pitch. From a 1970s studio unit's data
//! sheet: 0.1 to 30 ms, moved evenly in octaves, by a follower with a 1 ms attack and a 100 ms release.
//!
//! `fault` is a guess at what a broken one might do, not a copy of any: the control crackles, and the delayed sound leaks back in.
use super::*;
use crate::{Noise, overload, sinc::Sinc};

pub const NEAR_S: f32 = 0.1e-3;
pub const FAR_S: f32 = 30.0e-3;

pub const INFO: Info = Info {
    id: "phase",
    name: "Phase",
    knobs: &[
        Knob { id: "delay", name: "Delay", min: NEAR_S, max: FAR_S, default: 3.0e-3, power: 4.0, unit: Unit::Seconds },
        Knob { id: "follow", name: "Follow", min: 0.0, max: 1.0, default: 0.35, power: 1.0, unit: Unit::Share },
        Knob { id: "fault", name: "Fault", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Share },
        Knob { id: "mix", name: "Mix", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
    ],
    make: |sr| Box::new(Phase::new(sr)),
};
/// How long it goes on sounding, with the fault at its worst.
pub const TAIL_S: f32 = 1.5;

/// How far a full-scale sound moves the delay with `follow` at its end, in whole ranges. The data sheet: half a volt moves it over
/// the whole range, and the unit clips at +12 dBm, 4.4 V. That clipping is our full scale is an assumption.
const REACH: f32 = 8.7;
/// The delay may shrink by this many seconds a second, and grow by this many (data sheet).
const SLEW: [f32; 2] = [0.5, 10.0];
/// The most of the delayed sound that leaks back.
const LEAK: f32 = 0.75;
/// Crackles a second, and how far one throws the control, in whole ranges.
const CRACKLES: f32 = 45.0;
const THROW: f32 = 0.55;
/// Below this level nothing crackles, and the crackling starts over: the same sound after silence gives the same result.
const GATE: f32 = 1e-4;
const SEED: u32 = 968;

/// The middle of a sound's level, rising and falling at their own speeds.
struct Follower {
    level: f32,
    rise: f32,
    fall: f32,
}
impl Follower {
    fn new(rise_s: f32, fall_s: f32, sr: f32) -> Self {
        let k = |s: f32| 1.0 - (-1.0 / (s * sr)).exp();
        Self { level: 0.0, rise: k(rise_s), fall: k(fall_s) }
    }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let x = x.abs();
        self.level += (x - self.level) * if x > self.level { self.rise } else { self.fall };
        self.level
    }
}

struct Phase {
    lines: [Line; 2],
    between: Sinc,
    follower: Follower,
    /// The knobs as they glide: the delay as a share of the range in octaves, then `follow` and `fault`.
    knobs: Option<[f32; 3]>,
    /// The delay in samples, before and after the last smoothing.
    aim: f32,
    delay: f32,
    noise: Noise,
    /// How far the last crackles still throw the control.
    throw: f32,
    leaked: [f32; 2],
    glide: f32,
    settle: f32,
    fade: f32,
    sr: f32,
}
impl Phase {
    fn new(sr: f32) -> Self {
        Self {
            lines: [0, 1].map(|_| Line::new((FAR_S * sr) as usize + 8)), between: Sinc::new(HALF, 5.0), follower: Follower::new(1e-3, 0.1, sr),
            knobs: None, aim: 0.0, delay: 0.0, noise: Noise::new(SEED), throw: 0.0, leaked: [0.0; 2],
            glide: pole(3.2, sr), settle: pole(1000.0, sr), fade: 1.0 - (-1.0 / (0.03 * sr)).exp(), sr,
        }
    }
    /// The delay in samples at a share of the range.
    fn samples(&self, share: f32) -> f32 {
        // the kernel needs some samples after the place it reads
        (NEAR_S * self.sr * (FAR_S / NEAR_S).powf(share)).max(HALF as f32)
    }
}
const HALF: usize = 4;

impl Effect for Phase {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let goal = [(v[0] / NEAR_S).ln() / (FAR_S / NEAR_S).ln(), v[1], v[2]];
        if self.knobs.is_none() {
            self.aim = self.samples(goal[0]);
            self.delay = self.aim;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let knobs = self.knobs.get_or_insert(goal);
            for (now, goal) in knobs.iter_mut().zip(goal) { *now += (goal - *now) * self.glide }
            let [share, follow, fault] = *knobs;

            // both sides move together, so the picture stays where it was
            let loudest = l.abs().max(r.abs());
            let level = self.follower.next(loudest);
            if level < GATE && loudest < HUSH { (self.follower.level, self.throw) = (0.0, 0.0) }
            if level < GATE { self.noise = Noise::new(SEED) }
            else if fault > 0.0 && 0.5 + 0.5 * self.noise.next() < CRACKLES * fault / self.sr { self.throw = THROW * fault * self.noise.next() }
            self.throw -= self.throw * self.fade;

            let to = self.samples((share - REACH * follow * follow * level + self.throw).clamp(0.0, 1.0));
            self.aim += (to - self.aim).clamp(-SLEW[0], SLEW[1]);
            self.delay += (self.aim - self.delay) * self.settle;

            let whole = self.delay as usize;
            for (i, x) in [l, r].into_iter().enumerate() {
                let line = &mut self.lines[i];
                line.push(*x + LEAK * fault * self.leaked[i]);
                // the full band even while the delay moves: what folds back then is above 16 kHz, or lasts as long as a crackle
                let [y] = self.between.read(self.delay - whole as f32, 1.0, |k| [line.read((whole as isize + 1 + k) as usize)]);
                self.leaked[i] = overload(y);
                *x = y;
            }
        }
    }
    fn levels(&self, v: &[f32]) -> [f32; 2] {
        // a short delay leaves the bass in step with the dry sound, and the two add up; how much was set by measuring pink noise
        let share = (v[0] / NEAR_S).ln() / (FAR_S / NEAR_S).ln();
        let [dry, wet] = blend(v[3], 1.0 / (1.0 - (LEAK * v[2]).powi(2)));
        let scale = 1.0 / (1.0 + 2.0 * dry * wet * (0.85 - 0.6 * share)).sqrt();
        [dry * scale, wet * scale]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        // until the follower has let go
        1.0
    }
    fn clear(&mut self) {
        self.lines.iter_mut().for_each(Line::clear);
        (self.knobs, self.throw, self.leaked, self.follower.level) = (None, 0.0, [0.0; 2], 0.0);
        self.noise = Noise::new(SEED);
    }
}
