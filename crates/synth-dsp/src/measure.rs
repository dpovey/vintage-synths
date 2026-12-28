//! What turns a sound into voltages that others can use: its mean level, its pitch; and a limit to how fast a voltage moves.

use crate::multimode::{Svf, Tuned};

/// The mean of a rectified sound through two poles at 50 Hz, on a scale of octaves: 0 at `SILENT` and below, 1 more for each 6 dB.
#[derive(Clone)]
pub struct MeanLevel {
    smooth: Svf,
    tuned: Tuned,
}
/// Where it starts to count: 48 dB below a mean of 1.
const SILENT: f32 = 1.0 / 256.0;
impl MeanLevel {
    pub fn new(sr: f32) -> Self {
        Self { smooth: Svf::default(), tuned: Tuned::new(50.0, std::f32::consts::FRAC_1_SQRT_2, sr) }
    }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        (self.smooth.next(x.abs(), &self.tuned).low.max(SILENT) / SILENT).log2()
    }
}

/// Times the waves of a sound and holds the last pitch once it has died away.
#[derive(Clone)]
pub struct WaveTimer {
    sr: f32,
    /// How loud it is, falling slowly.
    peak: f32,
    last: f32,
    up: bool,
    /// Samples since it last went up through nothing, and the last three times between.
    since: f32,
    times: [f32; 3],
    hz: Option<f32>,
}
impl WaveTimer {
    /// Quieter than this is no sound.
    const FAINT: f32 = 0.02;
    pub fn new(sr: f32) -> Self {
        Self { sr, peak: 0.0, last: 0.0, up: false, since: 0.0, times: [0.0; 3], hz: None }
    }
    /// The pitch in hertz; none until there has been one.
    #[inline]
    pub fn next(&mut self, x: f32) -> Option<f32> {
        self.peak = x.abs().max(self.peak * (1.0 - 12.0 / self.sr));
        self.since += 1.0;
        // it has to go down this far before the next way up counts
        if self.up && x < -0.25 * self.peak { self.up = false }
        if !self.up && self.last <= 0.0 && x > 0.0 && self.peak > Self::FAINT {
            self.up = true;
            let past = x / (x - self.last);
            self.times = [self.times[1], self.times[2], self.since - past];
            self.since = past;
            let [a, b, c] = self.times;
            // the middle one of three, once there are three alike
            let middle = a.max(b).min(a.min(b).max(c));
            let hz = self.sr / middle.max(1.0);
            if a > 0.0 && (20.0..8000.0).contains(&hz) && (c / middle - 1.0).abs() < 0.3 { self.hz = Some(hz) }
        }
        self.last = x;
        self.hz
    }
}

/// Follows a voltage no faster than one volt in `s_per_volt`.
#[derive(Clone, Copy, Default)]
pub struct Slew(f32);
impl Slew {
    #[inline]
    pub fn next(&mut self, x: f32, s_per_volt: f32, sr: f32) -> f32 {
        let most = 1.0 / (s_per_volt * sr).max(1e-6);
        self.0 += (x - self.0).clamp(-most, most);
        self.0
    }
    pub fn reset(&mut self) {
        self.0 = 0.0;
    }
}

/// Two voltages that jump together to new places at uneven times.
#[derive(Clone)]
pub struct Jumps {
    dice: crate::Noise,
    left: f32,
    long: f32,
    now: [f32; 2],
}
impl Jumps {
    pub fn new(seed: u32) -> Self {
        Self { dice: crate::Noise::new(seed), left: 0.0, long: 1.0, now: [0.0; 2] }
    }
    /// Both, each -1..1, and whether the first half of a step is on. `uneven`: 0 for steps all as long as `mean_s`, 1 for lengths over 1000 to 1.
    #[inline]
    pub fn next(&mut self, mean_s: f32, uneven: f32, sr: f32) -> ([f32; 2], bool) {
        // counted as a share of the step, so that turning the knob is heard at once
        self.left -= 1.0 / (mean_s * self.long * sr).max(1.0);
        if self.left <= 0.0 {
            self.left = (self.left + 1.0).max(0.0);
            self.now = [self.dice.next(), self.dice.next()];
            self.long = 1000f32.powf(0.5 * uneven * self.dice.next());
        }
        (self.now, self.left > 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    const SR: f32 = 48000.0;

    #[test]
    fn the_level_counts_one_for_six_decibels() {
        let at = |level: f32| {
            let mut m = MeanLevel::new(SR);
            (0..48_000).map(|i| m.next(level * (TAU * 1000.0 * i as f32 / SR).sin())).last().unwrap()
        };
        assert_eq!(at(0.0), 0.0);
        assert!((at(1.0) - at(0.5) - 1.0).abs() < 0.02, "{} {}", at(1.0), at(0.5));
        assert!((at(1.0) - (256.0 * 2.0 / std::f32::consts::PI).log2()).abs() < 0.03);
    }

    #[test]
    fn times_a_wave_with_overtones_and_holds_it_afterwards() {
        for hz in [55.0f32, 261.6, 1760.0] {
            let mut t = WaveTimer::new(SR);
            let wave = |i: usize| { let a = TAU * hz * i as f32 / SR; a.sin() + 0.5 * (2.0 * a).sin() + 0.3 * (3.0 * a).cos() };
            let mut got = None;
            for i in 0..24_000 { got = t.next(0.3 * wave(i)) }
            assert!((1200.0 * (got.unwrap() / hz).log2()).abs() < 3.0, "{got:?} for {hz}");
            for i in 24_000..60_000 { got = t.next(0.3 * wave(i) * (-(i as f32 - 24_000.0) / 3000.0).exp()) }
            assert!((1200.0 * (got.unwrap() / hz).log2()).abs() < 12.0, "{got:?} held for {hz}");
        }
        assert_eq!(WaveTimer::new(SR).next(0.0), None);
    }

    #[test]
    fn a_slewed_voltage_takes_its_seconds_for_a_volt() {
        let mut s = Slew::default();
        let n = (0..).take_while(|_| s.next(2.0, 0.25, SR) < 1.999).count() as f32 / SR;
        assert!((n - 0.5).abs() < 0.01, "{n}");
    }

    #[test]
    fn jumps_come_evenly_or_not_and_reach_everywhere() {
        let run = |uneven: f32| {
            let mut j = Jumps::new(5);
            let (mut was, mut since, mut lengths, mut all) = ([0.0; 2], 0, Vec::new(), Vec::new());
            for _ in 0..4_000_000 {
                let (now, _) = j.next(0.01, uneven, SR);
                since += 1;
                if now != was { lengths.push(since); all.push(now); (was, since) = (now, 0) }
            }
            (lengths[1..].to_vec(), all)
        };
        let (even, all) = run(0.0);
        assert!(even.iter().all(|n| (479..=481).contains(n)));
        let mean = [0, 1].map(|i| all.iter().map(|v| v[i]).sum::<f32>() / all.len() as f32);
        assert!(mean.iter().all(|m| m.abs() < 0.05) && all.iter().any(|v| v[0] > 0.95) && all.iter().any(|v| v[1] < -0.95), "{mean:?}");
        let (wild, _) = run(1.0);
        let (lo, hi) = (*wild.iter().min().unwrap() as f32, *wild.iter().max().unwrap() as f32);
        assert!(lo < 30.0 && hi > 8000.0, "{lo} {hi}");
    }
}
