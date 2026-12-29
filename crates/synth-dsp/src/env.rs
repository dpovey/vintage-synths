//! ADSR with the exponential curves of a capacitor charging through a resistor.

use crate::unit::{Host, Rate};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    Idle,
    Attack,
    Decay,
    Release,
}

#[derive(Clone, Copy, Debug)]
pub struct Adsr {
    pub attack_s: f32,
    pub decay_s: f32,
    pub sustain: f32,
    pub release_s: f32,
}

#[derive(Clone)]
pub struct Env {
    stage: Stage,
    v: f32,
    /// How much of what is left of the last note a new one adds to its peak.
    build_up: f32,
    peak: f32,
    /// The attack charges towards this and stops at 1, which gives it its curve.
    target: f32,
    /// Time constants from 0 to 1 on the way there.
    rise: f32,
}

#[inline]
fn coef(tc_s: f32, sr: f32) -> f32 {
    1.0 - (-1.0 / (tc_s.max(1e-5) * sr)).exp()
}

impl Default for Env {
    fn default() -> Self {
        Self::with_target(1.3)
    }
}

impl Env {
    /// `target`: over 1. The nearer to 1, the more the attack slows towards its end.
    pub fn with_target(target: f32) -> Self {
        Self { stage: Stage::Idle, v: 0.0, build_up: 0.0, peak: 1.0, target, rise: (target / (target - 1.0)).ln() }
    }
    /// A generator whose peak is higher, by this share of the level it starts from, when it is triggered before it has
    /// died away. Fast playing then gets louder and brighter.
    pub fn building_up(share: f32) -> Self {
        Self { build_up: share, ..Self::default() }
    }
    pub fn trigger(&mut self) {
        self.peak = 1.0 + self.build_up * self.v;
        self.stage = Stage::Attack;
    }
    pub fn release(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
        }
    }
    pub fn active(&self) -> bool {
        self.stage != Stage::Idle
    }
    /// Where it is, for another generator to go on from.
    pub fn stage(&self) -> (f32, Stage) {
        (self.v, self.stage)
    }
    /// Goes on from where another one was.
    pub fn resume(&mut self, (v, stage): (f32, Stage)) {
        (self.v, self.stage, self.peak) = (v, stage, v.max(1.0));
    }
    /// `next`, at the host's rate.
    #[inline]
    pub fn run(&mut self, p: &Adsr, rate: Rate<Host>) -> f32 {
        self.next(p, rate.hz())
    }
    /// Attack time is 0 to full; decay and release times are to within 1 % of their target.
    #[inline]
    pub fn next(&mut self, p: &Adsr, sr: f32) -> f32 {
        match self.stage {
            Stage::Idle => self.v = 0.0,
            Stage::Attack => {
                self.v += (self.target * self.peak - self.v) * coef(p.attack_s / self.rise, sr);
                if self.v >= self.peak {
                    self.v = self.peak;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => self.v += (p.sustain - self.v) * coef(p.decay_s / 4.6, sr),
            Stage::Release => {
                self.v -= self.v * coef(p.release_s / 4.6, sr);
                if self.v < 1e-5 {
                    self.v = 0.0;
                    self.stage = Stage::Idle;
                }
            }
        }
        self.v
    }
}

/// What a `Contour` does. The levels may lie on either side of 0.
#[derive(Clone, Copy, Debug)]
pub struct Levels {
    pub initial: f32,
    pub peak: f32,
    pub attack_s: f32,
    pub decay_s: f32,
    pub release_s: f32,
}

/// A generator that moves a sound away from where it is set and back: it starts at the initial level, goes to the peak, settles
/// at 0 for as long as the key is held and returns to the initial level when it is let go.
#[derive(Clone)]
pub struct Contour {
    stage: Stage,
    v: f32,
    /// Where the attack began.
    from: f32,
}

impl Default for Contour {
    fn default() -> Self {
        Self { stage: Stage::Idle, v: 0.0, from: 0.0 }
    }
}

impl Contour {
    /// As in `Env::default`.
    const TARGET: f32 = 1.3;
    const RISE: f32 = 1.4663;

    pub fn trigger(&mut self) {
        self.from = self.v;
        self.stage = Stage::Attack;
    }
    pub fn release(&mut self) {
        if self.stage != Stage::Idle { self.stage = Stage::Release }
    }
    /// The note is over: the next starts at the initial level.
    pub fn rest(&mut self) {
        self.stage = Stage::Idle;
    }
    /// Attack time is from the initial level to the peak; the others are to within 1 %.
    #[inline]
    pub fn next(&mut self, p: &Levels, sr: f32) -> f32 {
        match self.stage {
            Stage::Idle => self.v = p.initial,
            Stage::Attack => {
                let way = p.peak - self.from;
                let before = self.v;
                self.v += (self.from + Self::TARGET * way - self.v) * coef(p.attack_s / Self::RISE, sr);
                if (self.v - p.peak) * way >= 0.0 {
                    // a peak that has been moved below where it is by now makes no step
                    self.v = if (before - p.peak) * way < 0.0 { p.peak } else { before };
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => self.v -= self.v * coef(p.decay_s / 4.6, sr),
            Stage::Release => self.v += (p.initial - self.v) * coef(p.release_s / 4.6, sr),
        }
        self.v
    }
}

/// Attack-release generator: rises towards 1 while the gate is open and falls towards 0 while it is shut, from wherever it
/// is. It takes no trigger and has no peak to reach, so a short gate gives a small envelope.
#[derive(Clone, Copy, Default)]
pub struct Ar(f32);

impl Ar {
    /// Goes on from this level.
    pub fn at(level: f32) -> Self {
        Self(level)
    }
    pub fn level(&self) -> f32 {
        self.0
    }
    /// Both times are to within 1 %.
    #[inline]
    pub fn next(&mut self, gate: bool, attack_s: f32, release_s: f32, sr: f32) -> f32 {
        let (goal, time) = if gate { (1.0, attack_s) } else { (0.0, release_s) };
        self.0 += (goal - self.0) * coef(time / 4.6, sr);
        self.0
    }
}

/// A gate that opens this long after the one it is given, and shuts with it: the delay of a delay-attack-release generator.
#[derive(Clone, Copy, Default)]
pub struct Delay(f64);

impl Delay {
    #[inline]
    pub fn next(&mut self, gate: bool, delay_s: f32, sr: f32) -> bool {
        self.0 = if gate { (self.0 + 1.0 / sr as f64).min(1e4) } else { 0.0 };
        gate && self.0 > delay_s as f64
    }
}

/// A gate that stays open this long after the one it is given has shut.
#[derive(Clone, Copy, Default)]
pub struct Hold(f64);

impl Hold {
    #[inline]
    pub fn next(&mut self, gate: bool, hold_s: f32, sr: f32) -> bool {
        self.0 = if gate { hold_s as f64 } else { (self.0 - 1.0 / sr as f64).min(hold_s as f64) };
        gate || self.0 > 0.0
    }
    pub fn cut(&mut self) {
        self.0 = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gate_is_delayed_or_held() {
        let (mut d, mut h) = (Delay::default(), Hold::default());
        // open for 0.3 s from 0
        let run: Vec<_> = (0..48000).map(|i| (d.next(i < 14400, 0.1, 48000.0), h.next(i < 14400, 0.2, 48000.0))).collect();
        let open = |f: fn(&(bool, bool)) -> bool| (run.iter().position(f).unwrap() as i32, run.iter().rposition(f).unwrap() as i32);
        let (a, b) = (open(|x| x.0), open(|x| x.1));
        assert!((a.0 - 4800).abs() < 5 && a.1 == 14399, "{a:?}");
        assert!(b.0 == 0 && (b.1 - 24000).abs() < 5, "{b:?}");
        assert!((0..9600).all(|i| !d.next(i % 4000 != 0, 0.1, 48000.0)), "a gate shorter than the delay never opens it");
        // single precision would be 37 % late here
        let (mut h, sr) = (Hold::default(), 384_000.0);
        h.next(true, 20.0, sr);
        let n = (0..9_000_000).take_while(|_| h.next(false, 20.0, sr)).count();
        assert!((n as f32 / sr - 20.0).abs() < 0.01, "{n}");
    }

    #[test]
    fn attack_release_takes_its_times_and_starts_from_where_it_is() {
        let mut e = Ar::default();
        let mut run = |gate, n: usize| (0..n).map(|_| e.next(gate, 0.1, 0.4, 48000.0)).last().unwrap();
        assert!((run(true, 4800) - 0.99).abs() < 0.001);
        run(true, 48000);
        let half = run(false, 9600);
        assert!((half - 0.1).abs() < 0.002, "a tenth left half way: {half}");
        assert!(run(true, 1) > half, "a new gate goes up from there");
        assert!(run(false, 480) < run(true, 480));
    }

    const P: Adsr = Adsr { attack_s: 0.1, decay_s: 0.5, sustain: 0.4, release_s: 0.2 };

    fn until(e: &mut Env, p: &Adsr, done: impl Fn(f32) -> bool) -> f32 {
        (1..960_000).find(|_| done(e.next(p, 48000.0))).unwrap() as f32 / 48000.0
    }

    #[test]
    fn one_goes_on_where_another_was() {
        for (n, release) in [(1000, false), (9000, false), (9000, true)] {
            let (mut a, mut b) = (Env::with_target(1.58), Env::default());
            a.trigger();
            (0..n).for_each(|_| { a.next(&P, 48000.0); });
            if release { a.release() }
            let was = a.next(&P, 48000.0);
            b.resume(a.stage());
            assert!((b.next(&P, 48000.0) - was).abs() < 1e-3 && b.stage().1 == a.stage().1);
        }
    }

    #[test]
    fn takes_the_times_it_is_given() {
        let mut e = Env::default();
        e.trigger();
        let a = until(&mut e, &P, |v| v >= 1.0);
        let d = until(&mut e, &P, |v| v <= 0.4 + 0.01 * 0.6);
        e.release();
        let r = until(&mut e, &P, |v| v <= 0.01 * 0.4);
        for (got, want) in [(a, 0.1), (d, 0.5), (r, 0.2)] {
            assert!((got / want - 1.0).abs() < 0.02, "{got} for {want}");
        }
    }

    #[test]
    fn a_contour_goes_from_its_initial_level_over_the_peak_to_nought_and_back() {
        let p = Levels { initial: -3.0, peak: 5.0, attack_s: 0.1, decay_s: 0.5, release_s: 0.2 };
        let mut e = Contour::default();
        assert_eq!(e.next(&p, 48000.0), -3.0);
        e.trigger();
        let mut run = |e: &mut Contour, s: f32| (0..(s * 48000.0) as usize).map(|_| e.next(&p, 48000.0)).last().unwrap();
        assert!(run(&mut e, 0.05) > 0.0 && run(&mut e, 0.048) < 5.0);
        assert!((run(&mut e, 0.003) - 5.0).abs() < 0.2, "at its peak after the attack time");
        assert!(run(&mut e, 0.5).abs() < 0.06);
        e.release();
        assert!((run(&mut e, 0.2) + 3.0).abs() < 0.04);
        // a peak lowered on the way up to it
        let mut e = Contour::default();
        e.next(&p, 48000.0);
        e.trigger();
        let on = (0..100_000).map(|_| e.next(&p, 48000.0)).position(|v| v > 0.8 * p.peak).unwrap();
        let mut e = Contour::default();
        e.next(&p, 48000.0);
        e.trigger();
        let mut last = (0..on).map(|_| e.next(&p, 48000.0)).last().unwrap();
        for _ in 0..4800 {
            let v = e.next(&Levels { peak: 0.2 * p.peak, ..p }, 48000.0);
            assert!((v - last).abs() < 0.02 * p.peak, "{last} to {v}");
            last = v;
        }
        // a peak below the start, and none at all
        for peak in [-4.0, -3.0] {
            let p = Levels { peak, ..p };
            let mut e = Contour::default();
            e.next(&p, 48000.0);
            e.trigger();
            let v: Vec<f32> = (0..9600).map(|_| e.next(&p, 48000.0)).collect();
            assert!((v.iter().fold(0.0f32, |a, b| a.min(*b)) - peak).abs() < 1e-3 && v[9599] > -2.0, "peak {peak}");
        }
    }

    #[test]
    fn builds_up_only_when_asked_and_only_when_played_fast() {
        let peaks = |share: f32, gap: usize| -> Vec<f32> {
            let p = Adsr { sustain: 0.95, ..P };
            let mut e = Env::building_up(share);
            (0..4).map(|_| {
                e.trigger();
                let top = (0..4900).map(|_| e.next(&p, 48000.0)).fold(0.0, f32::max);
                e.release();
                (0..gap).for_each(|_| { e.next(&p, 48000.0); });
                top
            }).collect()
        };
        assert!(peaks(0.0, 100).iter().all(|p| *p == 1.0));
        assert!(peaks(0.1, 48000).iter().all(|p| (p - 1.0).abs() < 1e-3));
        let fast = peaks(0.1, 100);
        assert!(fast[0] == 1.0 && fast[1..].iter().all(|p| (1.05..1.12).contains(p)), "{fast:?}");
    }
}
