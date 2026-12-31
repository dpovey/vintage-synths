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
/// Two waves over the ramp's height, which is 0 where it starts and 1 where it turns; it goes on past 1 while a voltage holds it back.
trait Waves {
    fn at(&self, height: f32) -> [f32; 2];
    /// How fast they rise with the height.
    fn slope(&self, height: f32) -> [f32; 2];
    /// Where one of them turns or jumps between its ends: at what height, which one, by how much its slope changes and how far it jumps.
    fn turns(&self) -> [(f64, usize, f32, f32); 3];
}

const NEVER: (f64, usize, f32, f32) = (9.0, 0, 0.0, 0.0);

/// A wave that folds, for `KNOBS` places of its shape knob from one end to the other. For each: the height at which it folds, and its volts over the height
/// up to there and from there on. Either goes on past the fold as if there were none, so that two places can be mixed.
pub type Table = [(f32, [f32; POINTS], [f32; POINTS]); KNOBS];
pub const KNOBS: usize = 65;
/// Heights from 0 to `REACH`, evenly: the ramp goes on past 1 while a voltage holds it back.
pub const POINTS: usize = 57;
pub const REACH: f32 = 1.4;
const FINE: f32 = (POINTS - 1) as f32 / REACH;

/// One of a table's waves, with the knob where it is.
#[derive(Clone)]
struct Folds {
    table: &'static Table,
    shape: f32,
    /// The knob is this far from this row to the next.
    row: usize,
    part: f32,
    /// Where it folds, by how much its slope changes there and how far it jumps.
    turn: (f32, f32, f32),
}
impl Folds {
    fn new(table: &'static Table) -> Self {
        let mut it = Self { table, shape: f32::NAN, row: 0, part: 0.0, turn: (0.5, 0.0, 0.0) };
        it.set(0.0);
        it
    }
    /// `shape`: -1..1.
    #[inline]
    fn set(&mut self, shape: f32) {
        if shape == self.shape { return }
        self.shape = shape;
        let at = (0.5 * (shape + 1.0)).clamp(0.0, 1.0) * (KNOBS - 1) as f32;
        self.row = (at as usize).min(KNOBS - 2);
        self.part = at - self.row as f32;
        let (a, b) = (self.table[self.row].0, self.table[self.row + 1].0);
        let fold = a + (b - a) * self.part;
        let ((a, m), (b, n)) = (self.on(false, fold), self.on(true, fold));
        self.turn = (fold, n - m, b - a);
    }
    /// The wave and its slope before or after the fold.
    #[inline]
    fn on(&self, after: bool, h: f32) -> (f32, f32) {
        let (from, to) = (&self.table[self.row], &self.table[self.row + 1]);
        let (from, to) = if after { (&from.2, &to.2) } else { (&from.1, &to.1) };
        let y = |i: usize| from[i] + (to[i] - from[i]) * self.part;
        let at = (h * FINE).clamp(0.0, (POINTS - 1) as f32);
        let i = (at as usize).min(POINTS - 2);
        let x = at - i as f32;
        // a cubic through both, with the slopes that their neighbours give
        let (a, b) = (y(i), y(i + 1));
        let m = if i > 0 { 0.5 * (b - y(i - 1)) } else { b - a - 0.5 * (y(2) - 2.0 * b + a) };
        let n = if i + 2 < POINTS { 0.5 * (y(i + 2) - a) } else { b - a };
        let (c, d) = (3.0 * (b - a) - 2.0 * m - n, 2.0 * (a - b) + m + n);
        (a + x * (m + x * (c + x * d)), FINE * (m + x * (2.0 * c + 3.0 * x * d)))
    }
    #[inline]
    fn at(&self, h: f32) -> (f32, f32) {
        self.on(h >= self.turn.0, h)
    }
    #[inline]
    fn turn(&self) -> (f64, usize, f32, f32) {
        let (fold, corner, step) = self.turn;
        // at an end it folds with the ramp itself
        if fold <= 0.0 || fold >= REACH { NEVER } else { (fold as f64, 0, corner, step) }
    }
}

/// Sine and ramp.
struct Rounded<'a>(&'a Folds);
impl Waves for Rounded<'_> {
    #[inline]
    fn at(&self, h: f32) -> [f32; 2] {
        [self.0.at(h).0, 2.0 * h - 1.0]
    }
    #[inline]
    fn slope(&self, h: f32) -> [f32; 2] {
        [self.0.at(h).1, 2.0]
    }
    #[inline]
    fn turns(&self) -> [(f64, usize, f32, f32); 3] {
        [self.0.turn(), NEVER, NEVER]
    }
}

/// Triangle and rectangle, each with a shape of its own.
struct Folded<'a> {
    folds: &'a Folds,
    /// The height from which the rectangle is up.
    from: f32,
}
impl Waves for Folded<'_> {
    #[inline]
    fn at(&self, h: f32) -> [f32; 2] {
        [self.folds.at(h).0, if h >= self.from { 1.0 } else { -1.0 }]
    }
    #[inline]
    fn slope(&self, h: f32) -> [f32; 2] {
        [self.folds.at(h).1, 0.0]
    }
    #[inline]
    fn turns(&self) -> [(f64, usize, f32, f32); 3] {
        [self.folds.turn(), (self.from as f64, 1, 0.0, 2.0), NEVER]
    }
}

/// Triangle and rectangle that lean together, from one voltage: a transistor turns the rectangle over while that voltage goes from one height of the ramp to another.
struct Leaned<'a> {
    folds: &'a Folds,
    edge: (f32, f32),
}
impl Leaned<'_> {
    #[inline]
    fn steep(&self) -> f32 { 2.0 / (self.edge.1 - self.edge.0) }
}
impl Waves for Leaned<'_> {
    #[inline]
    fn at(&self, h: f32) -> [f32; 2] {
        [self.folds.at(h).0, ((h - self.edge.0) * self.steep() - 1.0).clamp(-1.0, 1.0)]
    }
    #[inline]
    fn slope(&self, h: f32) -> [f32; 2] {
        [self.folds.at(h).1, if h >= self.edge.0 && h < self.edge.1 { self.steep() } else { 0.0 }]
    }
    #[inline]
    fn turns(&self) -> [(f64, usize, f32, f32); 3] {
        [self.folds.turn(), (self.edge.0 as f64, 1, self.steep(), 0.0), (self.edge.1 as f64, 1, -self.steep(), 0.0)]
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
#[derive(Clone)]
pub struct SineRamp {
    ramp: Ramp,
    folds: Folds,
}
impl SineRamp {
    pub fn new(table: &'static Table, phase: f32) -> Self {
        Self { ramp: Ramp { height: phase as f64, ..Ramp::default() }, folds: Folds::new(table) }
    }
    /// The sine as in the table, and the ramp, -1..1. `shape`: -1..1; either way the sine becomes a row of arches, flatter the further it goes. `pull`: see
    /// `SINE_PULL`.
    #[inline]
    pub fn next(&mut self, dt: f32, shape: f32, pull: f32) -> [f32; 2] {
        self.folds.set(shape);
        self.ramp.next(dt, pull, &Rounded(&self.folds))
    }
    /// The mean over a cycle of what `after` makes of the sine.
    pub fn mean(&mut self, shape: f32, after: impl Fn(f32) -> f32) -> f32 {
        self.folds.set(shape);
        mean(|h| [after(self.folds.at(h).0)])[0]
    }
}

/// Oscillators 7 to 12.
#[derive(Clone)]
pub struct Pair {
    ramp: Ramp,
    folds: Folds,
    /// The rectangle is up. Its width can move past the ramp between two samples.
    up: bool,
}
impl Pair {
    pub fn new(table: &'static Table, phase: f32) -> Self {
        Self { ramp: Ramp { height: phase as f64, ..Ramp::default() }, folds: Folds::new(table), up: phase >= 0.5 }
    }
    /// The triangle as in the table, and the rectangle, -1..1. `shape`, -1..1, folds the ramp early or late: the triangle becomes a ramp of twice
    /// the height that falls or rises. `width`, 0..1: the share of the cycle for which the rectangle is up.
    #[inline]
    pub fn next(&mut self, dt: f32, shape: f32, width: f32, pull: f32) -> [f32; 2] {
        self.folds.set(shape);
        let waves = Folded { folds: &self.folds, from: 1.0 - width };
        let up = self.ramp.height as f32 >= waves.from;
        if up != self.up { self.ramp.last[1] += if up { 1.0 } else { -1.0 } }
        let y = self.ramp.next(dt, pull, &waves);
        self.up = self.ramp.height as f32 >= waves.from;
        y
    }
}

/// The mean of waves over the ramp's heights.
pub fn mean<const N: usize>(at: impl Fn(f32) -> [f32; N]) -> [f32; N] {
    const PLACES: usize = 256;
    let mut sum = [0.0; N];
    for i in 0..PLACES {
        let y = at((i as f32 + 0.5) / PLACES as f32);
        for w in 0..N { sum[w] += y[w] / PLACES as f32 }
    }
    sum
}

/// For each place of a table's knob, the heights between which the rectangle goes up.
pub type Edges = [(f32, f32); KNOBS];
/// A triangle and a rectangle that one knob leans together.
#[derive(Clone)]
pub struct LeaningPair {
    ramp: Ramp,
    folds: Folds,
    edges: &'static Edges,
    edge: (f32, f32),
    /// Where the ramp was one sample ago, while the edge waits to move.
    waits: Option<f32>,
}
impl LeaningPair {
    pub fn new(table: &'static Table, edges: &'static Edges, phase: f32) -> Self {
        Self { ramp: Ramp { height: phase as f64, ..Ramp::default() }, folds: Folds::new(table), edges, edge: edges[KNOBS / 2], waits: None }
    }
    /// The means of both over a cycle.
    pub fn means(&mut self, shape: f32) -> [f32; 2] {
        self.folds.set(shape);
        let waves = Leaned { folds: &self.folds, edge: self.between() };
        mean(|h| waves.at(h))
    }
    #[inline]
    fn between(&self) -> (f32, f32) {
        let ((a, b), (c, d), x) = (self.edges[self.folds.row], self.edges[self.folds.row + 1], self.folds.part);
        (a + (c - a) * x, b + (d - b) * x)
    }
    /// The triangle as in the table, and the rectangle, -1..1. `shape`: -1..1.
    #[inline]
    pub fn next(&mut self, dt: f32, shape: f32) -> [f32; 2] {
        self.folds.set(shape);
        let new = self.between();
        // where the edge is steep, its two corners must both be met by the ramp, so it doesn't move past the ramp but waits until that has gone on, at most to its next start
        let h = self.ramp.height as f32;
        let side = |e: (f32, f32)| (h >= e.0, h >= e.1);
        let round = self.waits.is_some_and(|was| h < was);
        if side(new) == side(self.edge) || dt < 0.1 * (new.1 - new.0) || round { (self.edge, self.waits) = (new, None) } else { self.waits = Some(h) }
        self.ramp.next(dt, 0.0, &Leaned { folds: &self.folds, edge: self.edge })
    }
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
    /// A triangle that folds early or late, rounded for the sine.
    fn table(round: bool) -> &'static Table {
        let mut t: Table = [(0.0, [0.0; POINTS], [0.0; POINTS]); KNOBS];
        for (k, (fold, before, after)) in t.iter_mut().enumerate() {
            *fold = if round { 0.5 } else { k as f32 / (KNOBS - 1) as f32 };
            for i in 0..POINTS {
                let h = 4.0 * (i as f32 / FINE - *fold);
                (before[i], after[i]) = if round { ((1.57 * (h + 1.0)).sin(), (1.57 * (1.0 - h)).sin()) } else { (h + 1.0, 1.0 - h) };
            }
        }
        Box::leak(Box::new(t))
    }
    fn round() -> SineRamp { SineRamp::new(table(true), 0.0) }
    fn folding() -> Pair { Pair::new(table(false), 0.0) }
    fn sine(shape: f32, hz: f32) -> [Vec<f32>; 2] {
        let mut o = round();
        let x: Vec<_> = (0..N).map(|_| o.next(hz / N as f32, shape, 0.0)).collect();
        [0, 1].map(|i| x.iter().map(|v| v[i]).collect())
    }
    fn pair(shape: f32, width: f32, hz: f32) -> [Vec<f32>; 2] {
        let mut o = folding();
        let x: Vec<_> = (0..N).map(|_| o.next(hz / N as f32, shape, width, 0.0)).collect();
        [0, 1].map(|i| x.iter().map(|v| v[i]).collect())
    }

    #[test]
    fn it_folds_where_the_table_says() {
        // a table that is a sine gives one
        let x = &sine(0.0, 440.0)[0];
        assert!((harmonic(x, 440.0) - 1.0).abs() < 0.01);
        for n in 2..9 { assert!(harmonic(x, 440.0 * n as f64) < 1e-3, "harmonic {n}: {}", harmonic(x, 440.0 * n as f64)) }
        for (shape, fold) in [(0.0, 0.5), (0.36, 0.68), (-0.36, 0.32), (1.0, 1.0), (-1.0, 0.0)] {
            let x = &pair(shape, 0.5, 100.0)[0];
            let rises = x.windows(2).filter(|w| w[1] > w[0]).count() as f32 / N as f32;
            assert!((rises - fold).abs() < 0.01, "{shape}: rises for {rises}");
            assert!((ends(x).1 - 1.0).abs() < 0.03, "{shape}: up to {}", ends(x).1);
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
        let (mut o, mut p) = (round(), round());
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
        let (mut a, mut b, mut n) = (round(), folding(), crate::Noise::new(4));
        for _ in 0..300_000 {
            let (dt, pull) = (n.next().abs() * 0.6, n.next());
            for v in a.next(dt, n.next(), pull).into_iter().chain(b.next(dt, n.next(), n.next().abs(), pull)) { assert!(v.is_finite() && v.abs() < 40.0, "{v}") }
        }
    }

    /// A step that isn't smoothed is 2 high from one sample to the next.
    #[test]
    fn a_width_that_is_moved_makes_no_raw_steps() {
        let (mut o, mut last) = (folding(), 0.0);
        for i in 0..48000 {
            let y = o.next(100.3 / 48000.0, 0.0, 0.5 + 0.45 * (i as f32 * 0.31).sin(), 0.0)[1];
            assert!((y - last).abs() < 1.8, "{i}: {last} to {y}");
            last = y;
        }
    }
}
