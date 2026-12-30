//! An oscillator that makes all its waves from one ramp, as EMS's drawings 32/06 have it: the ramp itself, a triangle that is the ramp folded over, which a
//! row of diodes rounds to a sine, and a rectangle that compares the ramp with a voltage. A voltage at its sync input doesn't start the ramp again: it moves
//! the height at which that turns back, so another oscillator can pull this one into step with it. Like `Vco`, it puts every step and corner at its exact
//! time between samples and is one sample late.

use crate::vco::Smear;

const HIGHEST: f64 = 0.45;
/// The most a voltage moves the height of the ramp's turn, as a share of the ramp.
const FURTHEST: f64 = 0.4;

/// How much a volt at the sync input brings the ramp's turn forward, as a share of the ramp, for `Pair`: 0.375 of 6.02 V in the circuit solved with its parts, a
/// little less than the resistors alone would give (10 k against 22 k and 2.2 k). `SineRamp` has the 22 k alone.
pub const PULL: f32 = 0.062;
pub const SINE_PULL: f32 = PULL * 24.2 / 22.0;
/// How far the fold moves for the shape knob near its middle.
const BENT: f32 = 0.315;

/// Two waves over the ramp's height, which is 0 where it starts and 1 where it turns; it goes on past 1 while a voltage holds it back.
trait Waves {
    fn at(&self, height: f32) -> [f32; 2];
    /// How fast they rise with the height.
    fn slope(&self, height: f32) -> [f32; 2];
    /// Where one of them turns or jumps between its ends: at what height, which one, by how much its slope changes and how far it jumps.
    fn turns(&self) -> [(f64, usize, f32, f32); 2];
}

const NEVER: (f64, usize, f32, f32) = (9.0, 0, 0.0, 0.0);

/// Sine and ramp. `lean`, -1..1: how far the shape knob is from its middle.
struct Rounded {
    lean: f32,
}
/// The diodes' curve, up to 1.
#[inline]
fn round(x: f32) -> (f32, f32) {
    if x.abs() >= 3.0 { return (x.signum(), 0.0) }
    let (q, d) = (x * x, 27.0 + 9.0 * x * x);
    (x * (27.0 + q) / d, 9.0 * (9.0 - q) * (9.0 - q) / (d * d))
}
impl Rounded {
    // Fitted to the circuit, solved with its own resistors: within 3 % of its height at any place of the knob, where its trimmer makes the middle even
    const DRIVE: f32 = 1.6416;
    const AMP: f32 = 0.9710;
    const LEAK: f32 = 0.0765;
    /// How far the knob moves the triangle under the diodes, and the finished sine back.
    const MOVE: f32 = 1.6742;
    const BACK: f32 = 0.9516;
    #[inline]
    fn sine(&self, tri: f32) -> (f32, f32) {
        let x = tri + Self::MOVE * self.lean;
        let (y, slope) = round(Self::DRIVE * x);
        (Self::BACK * self.lean - Self::AMP * y - Self::LEAK * x, -Self::AMP * Self::DRIVE * slope - Self::LEAK)
    }
}
#[inline]
fn even(height: f32) -> f32 {
    1.0 - 4.0 * (height - 0.5).abs()
}
impl Waves for Rounded {
    #[inline]
    fn at(&self, h: f32) -> [f32; 2] {
        [self.sine(even(h)).0, 2.0 * h - 1.0]
    }
    #[inline]
    fn slope(&self, h: f32) -> [f32; 2] {
        [self.sine(even(h)).1 * if h < 0.5 { 4.0 } else { -4.0 }, 2.0]
    }
    #[inline]
    fn turns(&self) -> [(f64, usize, f32, f32); 2] {
        [(0.5, 0, -8.0 * self.sine(1.0).1, 0.0), NEVER]
    }
}

/// Triangle and rectangle, each with a shape of its own.
struct Folded {
    /// The height at which the ramp folds over.
    fold: f32,
    /// The height from which the rectangle is up.
    from: f32,
}
impl Waves for Folded {
    #[inline]
    fn at(&self, h: f32) -> [f32; 2] {
        // the middle between its ends is kept at nothing; the higher the fold is off centre, the further apart they are
        let middle = 0.5 * (self.fold + (2.0 * self.fold - 1.0).min(0.0));
        [4.0 * (h.min(2.0 * self.fold - h) - middle), if h >= self.from { 1.0 } else { -1.0 }]
    }
    #[inline]
    fn slope(&self, h: f32) -> [f32; 2] {
        [if h < self.fold { 4.0 } else { -4.0 }, 0.0]
    }
    #[inline]
    fn turns(&self) -> [(f64, usize, f32, f32); 2] {
        [(self.fold as f64, 0, -8.0, 0.0), (self.from as f64, 1, 0.0, 2.0)]
    }
}

/// The ramp and what the last sample left behind.
#[derive(Clone, Default)]
struct Ramp {
    height: f64,
    pull: f64,
    last: [f32; 3],
}
impl Ramp {
    /// `dt`: frequency over sample rate. `pull`: the share of the ramp by which its turn comes sooner.
    #[inline]
    fn next(&mut self, dt: f32, pull: f32, waves: &impl Waves) -> [f32; 2] {
        let dt = (dt as f64).clamp(1e-9, HIGHEST);
        let (from, to) = (self.pull, (pull as f64).clamp(-FURTHEST, FURTHEST));
        self.pull = to;
        let moved = to - from;
        let mut out = self.last;
        let mut s = Smear::new(&mut out);
        let mut now = 0.0;
        // no more than twice in a sample, unless the pull jumps too
        for _ in 0..4 {
            let left = 1.0 - self.height - from - moved * now;
            let turn = if left <= 0.0 { Some(now) } else if (dt + moved) * (1.0 - now) >= left { Some(now + left / (dt + moved)) } else { None };
            let end = turn.unwrap_or(1.0);
            let height = self.height + dt * (end - now);
            for (at, w, corner, step) in waves.turns() {
                if self.height < at && height >= at {
                    let d = (1.0 - now - (at - self.height) / dt).clamp(0.0, 1.0) as f32;
                    s.corner(w, corner * dt as f32, d);
                    s.step(w, step, d);
                }
            }
            self.height = height;
            now = end;
            if turn.is_none() { break }
            let (d, h) = ((1.0 - end) as f32, height as f32);
            let ((a, b), (m, n)) = ((waves.at(h), waves.at(0.0)), (waves.slope(h), waves.slope(0.0)));
            for w in 0..2 {
                s.step(w, b[w] - a[w], d);
                s.corner(w, (n[w] - m[w]) * dt as f32, d);
            }
            self.height = 0.0;
        }
        let y = waves.at(self.height as f32);
        let mut after = s.after;
        after[0] += y[0];
        after[1] += y[1];
        self.last = after;
        [out[0], out[1]]
    }
}

/// Oscillators 1 to 6.
#[derive(Clone, Default)]
pub struct SineRamp(Ramp);
impl SineRamp {
    pub fn at_phase(phase: f32) -> Self {
        Self(Ramp { height: phase as f64, ..Ramp::default() })
    }
    /// The sine and the ramp, both -1..1 with the shape in its middle. `shape`: -1..1; either way the sine becomes a row of arches, flatter the further it
    /// goes. `pull`: see `SINE_PULL`.
    #[inline]
    pub fn next(&mut self, dt: f32, shape: f32, pull: f32) -> [f32; 2] {
        self.0.next(dt, pull, &Rounded { lean: shape })
    }
}

/// Oscillators 7 to 12.
#[derive(Clone, Default)]
pub struct Pair {
    ramp: Ramp,
    /// The rectangle is up. Its width can move past the ramp between two samples.
    up: bool,
}
impl Pair {
    pub fn at_phase(phase: f32) -> Self {
        Self { ramp: Ramp { height: phase as f64, ..Ramp::default() }, up: phase >= 0.5 }
    }
    /// The triangle and the rectangle, -1..1 in the middle of their shapes. `shape`, -1..1, folds the ramp early or late: the triangle becomes a ramp of twice
    /// the height that falls or rises. `width`, 0..1: the share of the cycle for which the rectangle is up.
    #[inline]
    pub fn next(&mut self, dt: f32, shape: f32, width: f32, pull: f32) -> [f32; 2] {
        let waves = Folded { fold: fold(shape), from: 1.0 - width };
        let up = self.ramp.height as f32 >= waves.from;
        if up != self.up { self.ramp.last[1] += if up { 1.0 } else { -1.0 } }
        let y = self.ramp.next(dt, pull, &waves);
        self.up = self.ramp.height as f32 >= waves.from;
        y
    }
}
/// Where the shape knob puts the fold: its own resistance makes it move faster near the ends.
#[inline]
fn fold(shape: f32) -> f32 {
    let u = shape.clamp(-1.0, 1.0);
    0.5 + u * (BENT + (0.5 - BENT) * u * u)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const N: usize = 96000;
    fn harmonic(x: &[f32], hz: f64) -> f64 {
        let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, v)| {
            let a = TAU * hz * i as f64 / x.len() as f64;
            (re + *v as f64 * a.cos(), im + *v as f64 * a.sin())
        });
        2.0 * (re * re + im * im).sqrt() / x.len() as f64
    }
    fn ends(x: &[f32]) -> (f32, f32) {
        x.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)))
    }
    fn sine(shape: f32, hz: f32) -> [Vec<f32>; 2] {
        let mut o = SineRamp::default();
        let x: Vec<_> = (0..N).map(|_| o.next(hz / N as f32, shape, 0.0)).collect();
        [0, 1].map(|i| x.iter().map(|v| v[i]).collect())
    }
    fn pair(shape: f32, width: f32, hz: f32) -> [Vec<f32>; 2] {
        let mut o = Pair::default();
        let x: Vec<_> = (0..N).map(|_| o.next(hz / N as f32, shape, width, 0.0)).collect();
        [0, 1].map(|i| x.iter().map(|v| v[i]).collect())
    }

    /// The circuit solved with its own parts gives 1.79 of 3.24 V from end to end at a quarter of the knob, 0.77 at an eighth and 0.29 at its end, where its
    /// trimmer is a little off the middle.
    #[test]
    fn the_sine_becomes_arches_and_gets_smaller() {
        let x = &sine(0.0, 440.0)[0];
        let first = harmonic(x, 440.0);
        assert!((first - 1.0).abs() < 0.05, "{first}");
        for n in 2..9 { assert!(harmonic(x, 440.0 * n as f64) < 0.02 * first, "harmonic {n}") }
        let height = |shape: f32| { let (lo, hi) = ends(&sine(shape, 440.0)[0]); 0.5 * (hi - lo) };
        for (shape, want) in [(0.0, 1.0), (0.25, 0.93), (0.5, 0.67), (0.75, 0.37), (1.0, 0.17)] {
            for s in [shape, -shape] { assert!((height(s) - want).abs() < 0.03, "{} at {s}", height(s)) }
        }
        // the sharp tips are at the top on the right
        let x = &sine(0.6, 440.0)[0];
        let (lo, hi) = ends(x);
        let share = x.iter().filter(|v| **v > 0.5 * (lo + hi)).count() as f32 / N as f32;
        assert!(share < 0.35 && harmonic(x, 880.0) > 0.3 * harmonic(x, 440.0), "{share}");
    }

    #[test]
    fn the_triangle_folds_early_or_late_and_grows_to_twice_its_height() {
        for (shape, fold, height) in [(0.0, 0.5, 1.0), (0.5, 0.68, 1.36), (-0.5, 0.32, 1.36), (1.0, 1.0, 2.0), (-1.0, 0.0, 2.0)] {
            let x = &pair(shape, 0.5, 100.0)[0];
            let (lo, hi) = ends(x);
            assert!((0.5 * (hi - lo) - height).abs() < 0.06 && (hi + lo).abs() < 0.1, "{shape}: {lo} {hi}");
            let rises = x.windows(2).filter(|w| w[1] > w[0]).count() as f32 / N as f32;
            assert!((rises - fold).abs() < 0.01, "{shape}: rises for {rises}");
        }
        assert!(harmonic(&pair(0.0, 0.5, 440.0)[0], 880.0) < 1e-3, "even, it has no even harmonics");
        for width in [0.1, 0.5, 0.8] {
            let up = pair(0.0, width, 100.0)[1].iter().filter(|v| **v > 0.0).count() as f32 / N as f32;
            assert!((up - width).abs() < 0.005, "{up} at {width}");
        }
    }

    #[test]
    fn what_folds_back_stays_low() {
        let hz = 5001.0;
        for (name, x) in [("sine", &sine(0.9, hz)[0]), ("ramp", &sine(0.0, hz)[1]), ("triangle", &pair(0.4, 0.5, hz)[0]), ("rectangle", &pair(0.0, 0.2, hz)[1])] {
            for n in 20..26 {
                let folded = (N as f64 - n as f64 * hz as f64).abs();
                if folded > 20_000.0 { continue }
                assert!(harmonic(x, folded) < 9e-3, "{name}: {} at {folded} Hz", harmonic(x, folded));
            }
        }
    }

    /// How many cycles it makes for each of another's ramp of a volt either way.
    fn ratio(own: f32, other: f32) -> f32 {
        let (mut o, mut p) = (SineRamp::default(), SineRamp::default());
        let (mut turns, mut was) = (0, 0.0);
        for i in 0..11 * N {
            let y = o.next(other / N as f32, 0.0, 0.0)[1];
            let x = p.next(own / N as f32, 0.0, SINE_PULL * y)[1];
            if was <= 0.0 && x > 0.0 && i > N { turns += 1 }
            was = x;
        }
        turns as f32 / (10.0 * other)
    }
    #[test]
    fn another_oscillator_pulls_it_into_step_from_a_little_way_off_and_no_further() {
        for r in [0.95, 1.0, 1.04, 1.95, 2.04, 2.95, 3.04] { assert!((ratio(200.0 * r, 200.0) - r.round()).abs() < 1e-3, "{r} gives {}", ratio(200.0 * r, 200.0)) }
        for r in [1.07, 1.2, 2.5, 3.3] { assert!((ratio(200.0 * r, 200.0) - r).abs() < 0.03, "{r} gives {}", ratio(200.0 * r, 200.0)) }
    }

    #[test]
    fn nothing_breaks_at_the_ends_or_for_any_pull() {
        let (mut a, mut b, mut n) = (SineRamp::default(), Pair::default(), crate::Noise::new(4));
        for _ in 0..300_000 {
            let (dt, pull) = (n.next().abs() * 0.6, n.next());
            for v in a.next(dt, n.next(), pull).into_iter().chain(b.next(dt, n.next(), n.next().abs(), pull)) { assert!(v.is_finite() && v.abs() < 40.0, "{v}") }
        }
    }

    /// A step that isn't smoothed is 2 high from one sample to the next.
    #[test]
    fn a_width_that_is_moved_makes_no_raw_steps() {
        let (mut o, mut last) = (Pair::default(), 0.0);
        for i in 0..48000 {
            let y = o.next(100.3 / 48000.0, 0.0, 0.5 + 0.45 * (i as f32 * 0.31).sin(), 0.0)[1];
            assert!((y - last).abs() < 1.8, "{i}: {last} to {y}");
            last = y;
        }
    }
}
