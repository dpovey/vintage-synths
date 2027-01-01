//! From a sample rate that belongs to the sound to the host's, by a windowed sinc.

use crate::oversample::{LANES, filtered};
use std::sync::{Arc, Mutex, Weak};

const TAPS: usize = 24;
const PHASES: usize = 256;
/// `PHASES` + 1 filters, one after the other.
type Filters = [[f32; TAPS]];

/// Those worked out so far, by where they cut. Every voice of a synth needs the same, and working them out is most of what it takes to make one.
static WORKED_OUT: Mutex<Vec<(u64, Weak<Filters>)>> = Mutex::new(Vec::new());

#[derive(Clone)]
pub struct Resample {
    h: Arc<Filters>,
    /// Everything twice, so that the newest and all before it lie in a row, from `at`.
    z: [f32; 2 * TAPS],
    at: usize,
    /// Input samples per output sample, and how far past the newest input sample the next output lies.
    ratio: f64,
    phase: f64,
}

impl Resample {
    /// Delay in input samples.
    pub const DELAY: f32 = TAPS as f32 / 2.0;

    pub fn new(from: f64, to: f64) -> Self { Self::cut(from, to, (to / from).min(1.0) * 0.92) }
    /// For a sound that already has nothing above half of either rate, as after a filter of its own: all of it passes, up to a quarter of `from` without a loss.
    pub fn filtered(from: f64, to: f64) -> Self { Self::cut(from, to, 0.92) }

    fn cut(from: f64, to: f64, cut: f64) -> Self {
        // the filters go by `cut` alone; should a panic have spoilt the list, what is in it is still whole
        let mut all = WORKED_OUT.lock().unwrap_or_else(|e| e.into_inner());
        all.retain(|(_, h)| h.strong_count() > 0);
        let h = all.iter().find(|(c, _)| *c == cut.to_bits()).and_then(|(_, h)| h.upgrade()).unwrap_or_else(|| {
            let h = Self::filters(cut);
            all.push((cut.to_bits(), Arc::downgrade(&h)));
            h
        });
        Self { h, z: [0.0; 2 * TAPS], at: 0, ratio: from / to, phase: 0.0 }
    }
    fn filters(cut: f64) -> Arc<Filters> {
        let mid = TAPS as f64 / 2.0;
        (0..=PHASES).map(|p| {
            let mut f = [0.0f32; TAPS];
            let mut sum = 0.0;
            let taps = f.each_ref().iter().enumerate().map(|(i, _)| {
                let t = i as f64 + p as f64 / PHASES as f64 - mid;
                let x = std::f64::consts::PI * t;
                let sinc = if t == 0.0 { cut } else { (cut * x).sin() / x };
                let w = 0.42 + 0.5 * (x / mid).cos() + 0.08 * (2.0 * x / mid).cos();
                sum += sinc * w;
                sinc * w
            }).collect::<Vec<_>>();
            f.iter_mut().zip(taps).for_each(|(f, t)| *f = (t / sum) as f32);
            f
        }).collect()
    }

    /// How many samples to `push` before the next `read`.
    #[inline]
    pub fn wants(&mut self) -> usize {
        self.phase += self.ratio;
        let n = self.phase as usize;
        self.phase -= n as f64;
        n
    }
    #[inline]
    pub fn push(&mut self, x: f32) {
        self.at = (self.at + TAPS - 1) % TAPS;
        (self.z[self.at], self.z[self.at + TAPS]) = (x, x);
    }
    #[inline]
    pub fn read(&self) -> f32 {
        let p = self.phase * PHASES as f64;
        let (a, b, t) = (&self.h[p as usize], &self.h[p as usize + 1], (p - p.floor()) as f32);
        let taps = a.as_chunks::<LANES>().0.iter().zip(b.as_chunks::<LANES>().0).map(|(a, b)| std::array::from_fn(|l| a[l] + (b[l] - a[l]) * t));
        filtered(&self.z[self.at..self.at + TAPS], taps)
    }

    pub fn reset(&mut self) {
        self.z = [0.0; 2 * TAPS];
    }
    /// As a new one, without taking memory.
    pub fn renew(&mut self) {
        (self.z, self.at, self.phase) = ([0.0; 2 * TAPS], 0, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f64, from: f64, to: f64) -> Vec<f64> {
        let (mut r, mut n) = (Resample::new(from, to), 0.0);
        (0..(to as usize)).map(|_| {
            for _ in 0..r.wants() { n += 1.0; r.push((std::f64::consts::TAU * hz * n / from).sin() as f32) }
            r.read() as f64
        }).collect()
    }
    /// Amplitude at a frequency, over a whole number of cycles.
    fn at(x: &[f64], hz: f64, rate: f64) -> f64 {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in x.iter().enumerate().skip(4000).take(rate as usize / 2) {
            let a = std::f64::consts::TAU * hz * i as f64 / rate;
            re += v * a.cos();
            im += v * a.sin();
        }
        4.0 * (re * re + im * im).sqrt() / rate
    }

    #[test]
    fn a_tone_keeps_its_pitch_and_level_and_leaves_no_image() {
        for to in [44100.0, 48000.0, 96000.0] {
            for hz in [440.0, 5000.0, 12000.0] {
                let x = tone(hz, 49096.0, to);
                let level = 20.0 * at(&x, hz, to).log10();
                assert!(level.abs() < 0.3, "{hz} Hz at {to}: {level} dB");
            }
            // what is left after taking the tone away
            let x = tone(5000.0, 49096.0, to);
            let all = (x[4000..].iter().map(|v| v * v).sum::<f64>() / (x.len() - 4000) as f64).sqrt();
            let image = at(&x, (49096.0 - 5000.0) % to, to);
            assert!(20.0 * (image / all).log10() < -66.0, "{to}: {image}");
        }
    }

    /// To a rate far below its own, where `new` would begin to take it off at 17 kHz.
    #[test]
    fn a_filtered_sound_keeps_its_top() {
        let level = |mut r: Resample| {
            let mut n = 0.0;
            let x: Vec<f64> = (0..44100).map(|_| {
                for _ in 0..r.wants() { n += 1.0; r.push((std::f64::consts::TAU * 17000.0 * n / 80000.0).sin() as f32) }
                r.read() as f64
            }).collect();
            20.0 * at(&x, 17000.0, 44100.0).log10()
        };
        let (all, narrow) = (level(Resample::filtered(80000.0, 44100.0)), level(Resample::new(80000.0, 44100.0)));
        assert!(all.abs() < 0.1 && narrow < all, "{all} dB, {narrow} dB");
    }

    #[test]
    fn its_delay_is_as_stated() {
        let mut r = Resample::new(48000.0, 48000.0);
        let mut n = 0;
        let x: Vec<f32> = (0..64).map(|_| {
            for _ in 0..r.wants() { n += 1; r.push((n == 20) as u8 as f32) }
            r.read()
        }).collect();
        let peak = x.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0;
        assert_eq!(peak as f32, 19.0 + Resample::DELAY);
    }
}
