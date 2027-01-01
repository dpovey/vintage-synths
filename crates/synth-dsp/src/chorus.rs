//! A stereo chorus of the kind built into early 1980s poly synths: the dry signal in the middle, and for each side a short delay line that
//! an LFO keeps sweeping. When the two sides sweep in opposite directions, a mono source becomes wide.
//! It needs no oversampling, and works after anything: a mono source goes into both inputs.

use crate::filter::LowPass;
use std::f32::consts::TAU;

/// How the delays move. Any values will do; the constants are classic settings.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sweep {
    pub hz: f32,
    /// The shortest and longest delay, in seconds, up to `Chorus::MAX_DELAY_S`.
    pub near_s: f32,
    pub far_s: f32,
    /// How much longer the right side's delay is than the left's throughout. Keeps some width when they sweep together.
    pub apart_s: f32,
    /// The sides sweep in opposite directions; otherwise together.
    pub opposed: bool,
    /// A sine sweep; otherwise a triangle, whose pitch shift is steady between turns.
    pub sine: bool,
}

impl Sweep {
    /// Wide and slow.
    pub const SLOW: Self = Self { hz: 0.513, near_s: 1.52e-3, far_s: 5.24e-3, apart_s: 0.28e-3, opposed: true, sine: false };
    /// The same sweep, faster.
    pub const FAST: Self = Self { hz: 0.863, ..Self::SLOW };
    /// Quick and shallow, near a vibrato and nearly mono.
    pub const SHIMMER: Self = Self { hz: 9.75, near_s: 3.22e-3, far_s: 3.55e-3, apart_s: 0.075e-3, opposed: false, sine: true };
    /// Slower and deeper than `SLOW`: an ensemble.
    pub const DEEP: Self = Self { hz: 0.34, near_s: 1.6e-3, far_s: 6.8e-3, apart_s: 0.0, opposed: true, sine: false };
}

/// Level of the delayed signal with the dry at 1.
pub const WET: f32 = 1.3;

const SIZE: usize = 4096;

/// One side: a bucket-brigade delay's filters before and after a delay line.
#[derive(Clone)]
struct Side {
    line: Box<[f32; SIZE]>,
    before: [LowPass; 2],
    pole: f32,
    pole_k: f32,
    after: [LowPass; 2],
    /// The coupling capacitor's low cut, 27 Hz.
    low: f32,
    low_k: f32,
}
impl Side {
    fn new(sr: f32) -> Self {
        // four poles at about 10 kHz on either side of the delay, and one at 7.2 kHz before it
        let four = [LowPass::new(9688.0, 0.549, sr), LowPass::new(10377.0, 1.291, sr)];
        let k = |hz: f32| 1.0 - (-TAU * hz / sr).exp();
        Self { line: Box::new([0.0; SIZE]), before: four, pole: 0.0, pole_k: k(7234.0), after: four, low: 0.0, low_k: k(27.0) }
    }
    /// Writes `x` at `at` and returns what went in `delay` samples ago (2 or more).
    #[inline]
    fn next(&mut self, x: f32, at: usize, delay: f32) -> f32 {
        let x = self.before.iter_mut().fold(x, |x, f| f.next(x));
        self.pole += (x - self.pole) * self.pole_k;
        self.line[at] = self.pole;
        let whole = delay as usize;
        let t = delay - whole as f32;
        let tap = |k: usize| self.line[(at + SIZE + 1 - whole - k) % SIZE];
        // cubic through four neighbours
        let (a, b, c, d) = (tap(0), tap(1), tap(2), tap(3));
        let y = b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
        let y = self.after.iter_mut().fold(y, |y, f| f.next(y));
        self.low += (y - self.low) * self.low_k;
        y - self.low
    }
}

/// Switching it on, off or to another sweep is free of clicks; off, the dry signal passes unchanged.
#[derive(Clone)]
pub struct Chorus {
    sr: f32,
    sides: [Side; 2],
    at: usize,
    phase: f32,
    hz: f32,
    wet: f32,
    /// Middle and half width of the sweep, in samples.
    middle: f32,
    width: f32,
    /// The right side's sweep: its direction and extra delay.
    right: f32,
    apart: f32,
    sine: f32,
    /// Smoothing per sample: 10 ms.
    k: f32,
}

impl Chorus {
    pub const MAX_DELAY_S: f32 = 0.02;
    /// How long it goes on sounding after its input stops.
    pub const TAIL_S: f32 = Self::MAX_DELAY_S + 0.04;

    /// Up to 192 kHz.
    pub fn new(sample_rate: f32) -> Self {
        let start = Sweep::SLOW;
        Self {
            sr: sample_rate,
            sides: [Side::new(sample_rate), Side::new(sample_rate)],
            at: 0,
            phase: 0.0,
            hz: start.hz,
            wet: 0.0,
            middle: 0.5 * (start.far_s + start.near_s) * sample_rate,
            width: 0.5 * (start.far_s - start.near_s) * sample_rate,
            right: -1.0,
            apart: start.apart_s * sample_rate,
            sine: 0.0,
            k: 1.0 - (-1.0 / (0.01 * sample_rate)).exp(),
        }
    }

    /// Takes this sweep at once, where nothing has sounded for a while: otherwise it gets there over 10 ms, and the pitch bends on the way.
    pub fn settle(&mut self, s: &Sweep) {
        (self.middle, self.width, self.apart, self.right, self.sine) = Self::goal(s, self.sr).into();
    }
    /// What `delayed` is on its way to: the middle, the width, what is apart, the right side's direction and the sine.
    #[inline]
    fn goal(s: &Sweep, sr: f32) -> [f32; 5] {
        [0.5 * (s.far_s + s.near_s) * sr, 0.5 * (s.far_s - s.near_s) * sr, s.apart_s * sr, if s.opposed { -1.0 } else { 1.0 }, s.sine as u8 as f32]
    }
    /// Moves the sweep on over silence, as it never stops in the originals.
    pub fn rest(&mut self, samples: usize, hz: f32) {
        self.hz = hz;
        self.phase = (self.phase + samples as f32 * hz / self.sr).fract();
    }
    /// Forgets all sound.
    pub fn clear(&mut self) {
        for s in &mut self.sides {
            s.line.fill(0.0);
            (s.pole, s.low) = (0.0, 0.0);
            s.before.iter_mut().chain(&mut s.after).for_each(LowPass::reset);
        }
    }

    /// As a new one, without taking memory.
    pub fn renew(&mut self) {
        self.clear();
        let start = Sweep::SLOW;
        (self.at, self.phase, self.hz, self.wet) = (0, 0.0, start.hz, 0.0);
        (self.middle, self.width) = (0.5 * (start.far_s + start.near_s) * self.sr, 0.5 * (start.far_s - start.near_s) * self.sr);
        (self.right, self.apart, self.sine) = (-1.0, start.apart_s * self.sr, 0.0);
    }

    /// One sample of each side in, one of each out. `None`: off.
    #[inline]
    pub fn process(&mut self, left: f32, right: f32, sweep: Option<&Sweep>) -> (f32, f32) {
        let goal = if sweep.is_some() { WET } else { 0.0 };
        self.wet += (goal - self.wet) * self.k;
        let (l, r) = self.delayed(left, right, sweep);
        if self.wet < 1e-5 && sweep.is_none() { (left, right) } else { (left + self.wet * l, right + self.wet * r) }
    }

    /// The same, but gives only the delayed sound, always at full level. `None`: the sweep goes on as it was.
    #[inline]
    pub fn delayed(&mut self, left: f32, right: f32, sweep: Option<&Sweep>) -> (f32, f32) {
        if let Some(s) = sweep {
            self.hz = s.hz;
            let now = [&mut self.middle, &mut self.width, &mut self.apart, &mut self.right, &mut self.sine];
            for (now, goal) in now.into_iter().zip(Self::goal(s, self.sr)) { *now += (goal - *now) * self.k }
        }
        self.phase += self.hz / self.sr;
        self.phase -= self.phase.floor();
        let triangle = 1.0 - 4.0 * (self.phase - 0.5).abs();
        self.at = (self.at + 1) % SIZE;
        let longest = (Self::MAX_DELAY_S * self.sr).min(SIZE as f32 - 8.0);
        // the sine is the triangle rounded off
        let turn = triangle + self.sine * ((0.25 * TAU * triangle).sin() - triangle);
        let mut side = |i: usize, x: f32, sweep: f32| {
            let delay = (self.middle + self.width * sweep + (i as f32 - 0.5) * self.apart).clamp(2.0, longest);
            self.sides[i].next(x, self.at, delay)
        };
        (side(0, left, turn), side(1, right, self.right * turn))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48000.0;

    fn run(c: &mut Chorus, n: usize, sweep: Option<&Sweep>, mut x: impl FnMut(usize) -> f32) -> [Vec<f32>; 2] {
        let mut out = [Vec::new(), Vec::new()];
        for i in 0..n {
            let x = x(i);
            let (l, r) = c.process(x, x, sweep);
            out[0].push(l);
            out[1].push(r);
        }
        out
    }
    /// The chorus's delay on each side over `secs`, read off as where a click comes back, one click every 10 ms.
    fn delays(sweep: &Sweep, secs: f32) -> [Vec<f32>; 2] {
        let mut c = Chorus::new(SR);
        run(&mut c, SR as usize / 5, Some(sweep), |_| 0.0);
        let gap = SR as usize / 100;
        let out = run(&mut c, (secs * SR) as usize, Some(sweep), |i| if i % gap == 0 { 1.0 } else { 0.0 });
        out.map(|o| o.chunks_exact(gap).map(|w| {
            // centre of energy, after the dry click
            let (e, m) = w.iter().enumerate().skip(1).fold((0.0, 0.0), |(e, m), (i, y)| (e + y * y, m + i as f32 * y * y));
            m / e / SR
        }).collect())
    }

    #[test]
    fn the_delay_sweeps_over_its_range_with_the_sides_opposed_or_together() {
        for s in [Sweep::SLOW, Sweep::FAST, Sweep::SHIMMER, Sweep::DEEP] {
            let [l, r] = delays(&s, 4.0);
            // the band-limiting filters add about 0.1 ms
            for (side, apart) in [(&l, -0.5 * s.apart_s), (&r, 0.5 * s.apart_s)] {
                let (lo, hi) = side.iter().fold((1.0f32, 0.0f32), |(a, b), x| (a.min(*x), b.max(*x)));
                let (near, far) = (s.near_s + apart + 1e-4, s.far_s + apart + 1e-4);
                assert!((lo - near).abs() < 1e-4 && (hi - far).abs() < 1e-4, "{s:?}: {lo} to {hi}, not {near} to {far}");
            }
            for (l, r) in l.iter().zip(&r) {
                let off = if s.opposed { l + r - s.near_s - s.far_s - 2e-4 } else { r - l - s.apart_s };
                assert!(off.abs() < 1.5e-4, "{s:?}: {l} {r}");
            }
        }
    }

    #[test]
    fn the_sweep_runs_at_its_rate() {
        for sweep in [Sweep::SLOW, Sweep::FAST, Sweep::SHIMMER, Sweep::DEEP] {
            let secs = 20.0;
            let [l, _] = delays(&sweep, secs);
            let mid = l.iter().sum::<f32>() / l.len() as f32;
            let ups = l.windows(2).filter(|w| w[0] < mid && w[1] >= mid).count() as f32;
            assert!((ups - sweep.hz * secs).abs() <= 1.0, "{ups} turns in {secs} s at {} Hz", sweep.hz);
        }
    }

    #[test]
    fn off_passes_the_input_unchanged() {
        let mut c = Chorus::new(SR);
        let x = |i: usize| (i as f32 * 0.05).sin();
        let [l, r] = run(&mut c, 1000, None, x);
        assert!(l.iter().zip(&r).enumerate().all(|(i, (l, r))| *l == x(i) && *r == x(i)));
    }

    /// A 110 Hz saw, as rich as a synth's.
    fn saw(i: usize) -> f32 {
        let f = 110.0;
        (1..100).map(|k| (TAU * f * k as f32 * (i % 4800) as f32 / SR).sin() / k as f32).sum::<f32>() * 0.6
    }
    fn dot(a: &[f32], b: &[f32]) -> f32 {
        a.iter().zip(b).map(|(a, b)| a * b).sum()
    }

    #[test]
    fn it_is_louder_and_wide_and_the_shallow_sweep_is_nearly_mono() {
        let n = 4 * SR as usize;
        let table: Vec<f32> = (0..4800).map(saw).collect();
        let x: Vec<f32> = (0..n).map(|i| table[i % 4800]).collect();
        for (sweep, narrow, wide) in [(Sweep::SLOW, 0.0, 0.5), (Sweep::FAST, 0.0, 0.5), (Sweep::SHIMMER, 0.9, 0.999)] {
            let mut c = Chorus::new(SR);
            let [l, r] = run(&mut c, n, Some(&sweep), |i| x[i]);
            let rise = 10.0 * (dot(&l, &l) / dot(&x, &x)).log10();
            assert!((1.5..5.0).contains(&rise), "{rise} dB");
            let both = dot(&l, &r) / (dot(&l, &l) * dot(&r, &r)).sqrt();
            assert!((narrow..wide).contains(&both), "{sweep:?}: left and right are {both} alike");
        }
    }

    #[test]
    fn switching_does_not_click() {
        let mut c = Chorus::new(SR);
        let x = |i: usize| (TAU * 100.0 * i as f32 / SR).sin();
        let mut y = Vec::new();
        for (part, sweep) in [None, Some(Sweep::SLOW), Some(Sweep::SHIMMER), Some(Sweep::FAST), None].iter().enumerate() {
            y.extend(run(&mut c, 9600, sweep.as_ref(), |i| x(i + part * 9600)).into_iter().next().unwrap());
        }
        let step = y.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        // dry and wet together can move at 2.2 times the sine's steepest; a delay on the move adds a little
        assert!(step < 1.4 * 2.2 * TAU * 100.0 / SR, "{step}");
    }

    #[test]
    fn the_tail_ends_when_promised_at_any_sample_rate() {
        for sr in [44100.0, 48000.0, 96000.0, 192000.0] {
            let mut c = Chorus::new(sr);
            let s = Sweep { hz: 0.5, near_s: 0.019, far_s: Chorus::MAX_DELAY_S, ..Sweep::SLOW };
            for i in 0..sr as usize / 2 { c.process((i as f32 * 0.3).sin(), 0.0, Some(&s)); }
            let out: Vec<f32> = (0..(0.1 * sr) as usize).map(|_| c.process(0.0, 0.0, Some(&s)).0).collect();
            let end = (Chorus::TAIL_S * sr) as usize;
            assert!(out[..end].iter().any(|x| x.abs() > 0.1) && out[end..].iter().all(|x| x.abs() < 1e-4), "{sr}");
        }
    }
}
