//! The ensemble effect of 1970s string machines: three short delay lines and no dry sound, each line's delay moved by a slow
//! and a fast sine at once. The lines are about a third of a turn apart, so that some are always sharp and some flat. A single
//! tone turns into a slowly moving section of players.

use crate::filter::LowPass;
use std::f32::consts::TAU;

/// How the delays move. Any values will do.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sweeps {
    pub slow_hz: f32,
    pub fast_hz: f32,
    /// How far each moves the delay either way, in seconds.
    pub slow_s: f32,
    pub fast_s: f32,
    /// Where each line is in each sweep, in turns.
    pub slow_at: [f32; 3],
    pub fast_at: [f32; 3],
    /// The delay around which they move.
    pub middle_s: f32,
    /// The chip's clock follows the sweep, not the delay: this bends the sine, in 1/s.
    pub bend: f32,
}
impl Sweeps {
    /// Measured from recordings of a string machine of 1974; the middle and the bend are calculated from its circuit.
    pub const CLASSIC: Self = Self {
        slow_hz: 0.7253, fast_hz: 6.28, slow_s: 619e-6, fast_s: 217e-6,
        slow_at: [0.0, 123.0 / 360.0, -114.0 / 360.0], fast_at: [0.0, 144.0 / 360.0, -113.0 / 360.0],
        middle_s: 1.91e-3, bend: 139.0,
    };
}

const SIZE: usize = 4096;

/// Each side gets one outer line and half of the middle one: together they are the original's mono sum.
#[derive(Clone)]
pub struct Ensemble {
    sr: f32,
    line: Box<[f32; SIZE]>,
    at: usize,
    before: LowPass,
    after: [[LowPass; 2]; 3],
    slow: f32,
    fast: f32,
}

impl Ensemble {
    pub const TAIL_S: f32 = 0.01;

    /// Up to 384 kHz, so it can also stand inside a synth that runs at twice the host's rate.
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sr: sample_rate,
            line: Box::new([0.0; SIZE]),
            at: 0,
            before: LowPass::new(12600.0, 1.3, sample_rate),
            // within 0.4 dB of what the drawn filters and their load come to
            after: [[LowPass::new(11750.0, 2.0, sample_rate), LowPass::new(6250.0, 1.1, sample_rate)]; 3],
            slow: 0.0,
            fast: 0.0,
        }
    }

    #[inline]
    pub fn next(&mut self, x: f32, s: &Sweeps) -> (f32, f32) {
        self.slow = (self.slow + s.slow_hz / self.sr).fract();
        self.fast = (self.fast + s.fast_hz / self.sr).fract();
        self.at = (self.at + 1) % SIZE;
        self.line[self.at] = self.before.next(x);
        let y: [f32; 3] = std::array::from_fn(|i| {
            let off = s.slow_s * (TAU * (self.slow + s.slow_at[i])).sin() + s.fast_s * (TAU * (self.fast + s.fast_at[i])).sin();
            let delay = ((s.middle_s + off - s.bend * off * off) * self.sr).clamp(2.0, SIZE as f32 - 4.0);
            let whole = delay as usize;
            let t = delay - whole as f32;
            let tap = |k: usize| self.line[(self.at + SIZE + 1 - whole - k) % SIZE];
            // cubic through four neighbours
            let (a, b, c, d) = (tap(0), tap(1), tap(2), tap(3));
            let y = b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
            self.after[i].iter_mut().fold(y, |y, f| f.next(y))
        });
        (y[0] + 0.5 * y[1], y[2] + 0.5 * y[1])
    }
    /// What goes into the lines now: the last input behind the filter in front of them.
    #[inline]
    pub fn direct(&self) -> f32 { self.line[self.at] }
    /// Moves the sweeps on over silence, as they never stop in the original.
    pub fn rest(&mut self, samples: usize, s: &Sweeps) {
        self.slow = (self.slow + samples as f32 * s.slow_hz / self.sr).fract();
        self.fast = (self.fast + samples as f32 * s.fast_hz / self.sr).fract();
    }
    pub fn clear(&mut self) {
        self.line.fill(0.0);
        self.before.reset();
        self.after.iter_mut().flatten().for_each(LowPass::reset);
    }
    /// As a new one, without taking memory.
    pub fn renew(&mut self) {
        self.clear();
        (self.at, self.slow, self.fast) = (0, 0.0, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48000.0;

    fn tone(hz: f32, seconds: f32) -> Vec<(f32, f32)> {
        let mut e = Ensemble::new(SR);
        (0..(seconds * SR) as usize).map(|i| e.next((TAU * hz * i as f32 / SR).sin(), &Sweeps::CLASSIC)).collect()
    }

    #[test]
    fn a_tone_moves_without_a_steady_part() {
        // a third of a turn apart, the lines cancel and add in turn: the level moves, but never for long at nothing
        let y = tone(700.0, 6.0);
        let level: Vec<f32> = y[4800..].chunks(2400).map(|c| (c.iter().map(|(l, r)| (l + r) * (l + r)).sum::<f32>() / 2400.0).sqrt()).collect();
        let (low, high) = level.iter().fold((9.0f32, 0.0f32), |(a, b), x| (a.min(*x), b.max(*x)));
        assert!(high / low.max(1e-3) > 2.0 && high < 2.2, "{low} {high}");
        let mean = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32;
        // three lines at random add up to sqrt(3) of one
        let rms = mean(&level).sqrt();
        assert!((0.85..1.6).contains(&rms), "{rms}");
    }

    #[test]
    fn the_sides_differ_and_balance() {
        let y = tone(500.0, 12.0);
        let (l, r, lr) = y[4800..].iter().fold((0.0, 0.0, 0.0), |(a, b, c), (l, r)| (a + l * l, b + r * r, c + l * r));
        assert!((l / r - 1.0).abs() < 0.35, "{l} {r}");
        assert!(lr / (l * r).sqrt() < 0.8, "{}", lr / (l * r).sqrt());
    }

    #[test]
    fn delays_stay_in_the_line_at_any_rate() {
        for sr in [44100.0, 384000.0] {
            let mut e = Ensemble::new(sr);
            let mut peak = 0.0f32;
            for i in 0..(2.0 * sr) as usize {
                let (l, r) = e.next(if i % 97 < 48 { 1.0 } else { -1.0 }, &Sweeps::CLASSIC);
                assert!(l.is_finite() && r.is_finite());
                peak = peak.max(l.abs());
            }
            assert!(peak > 0.1 && peak < 8.0, "{sr}: {peak}");
            // the deepest reach: middle + both sweeps
            assert!((1.91e-3 + 0.84e-3) * sr < SIZE as f32 - 4.0);
        }
    }
}
