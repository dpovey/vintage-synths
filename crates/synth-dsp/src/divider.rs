//! The tone source of a divide-down string machine or organ: one master clock, a top octave divided from it, and every other
//! octave halved from that. All notes run all the time, so any number of keys can sound, and octaves never drift
//! against each other. Each key opens a gate that shapes the wave as it opens and closes.

use std::f32::consts::TAU;
use std::sync::OnceLock;

/// Twelve running clocks, one for each pitch class. The phase of any note is taken from its own. They follow one master clock, or each its own.
#[derive(Clone)]
pub struct Divider {
    /// Of notes 0 to 11, a whole turn being 2^64.
    phase: [u64; 12],
    step: [u64; 12],
}

impl Default for Divider {
    fn default() -> Self {
        // where each one stands when the power comes on is chance
        let mut n = crate::Noise::new(0x51f1_5e0d);
        let mut any = || (n.next().to_bits() as u64) << 32 ^ (n.next().to_bits() as u64) << 9;
        Self { phase: std::array::from_fn(|_| any().wrapping_mul(0x9e37_79b9_7f4a_7c15)), step: [0; 12] }
    }
}

impl Divider {
    /// `tune` in semitones moves the master clock, and so every note.
    pub fn tune(&mut self, tune: f32, sample_rate: f32) {
        self.tune_each(&[tune; 12], sample_rate);
    }
    /// The same where every pitch class has a master clock of its own: C first.
    pub fn tune_each(&mut self, tune: &[f32; 12], sample_rate: f32) {
        for (i, (s, tune)) in self.step.iter_mut().zip(tune).enumerate() {
            let hz = 440.0 * ((i as f64 + *tune as f64 - 69.0) / 12.0).exp2();
            *s = (hz / sample_rate as f64 * 2f64.powi(64)) as u64;
        }
    }
    pub fn advance(&mut self, samples: usize) {
        for (p, s) in self.phase.iter_mut().zip(&self.step) { *p = p.wrapping_add(s.wrapping_mul(samples as u64)) }
    }
    /// Where in its cycle a note is, 2^32 being a whole one.
    pub fn phase(&self, note: u8) -> u32 {
        ((self.phase[note as usize % 12] << (note / 12)) >> 32) as u32
    }
    /// How far that moves in a sample. Good for a short run of them; then ask again.
    pub fn step(&self, note: u8) -> u32 {
        (self.rate(note) as f64 * 2f64.powi(32)) as u32
    }
    /// Cycles per sample.
    pub fn rate(&self, note: u8) -> f32 {
        ((self.step[note as usize % 12] as f64) * 2f64.powi(note as i32 / 12 - 64)) as f32
    }
}

const SIZE: usize = 2048;
/// Gate levels with a table of their own, each this much below the one before. Between two, the edge where the spike is cut off is smeared, so the
/// third is that of a held key in the original: 0.61.
const LEVELS: usize = 20;
const FALL: f32 = 0.781_025;
/// Harmonic counts with a table of their own, half an octave apart.
const BANDS: usize = 21;
/// The spike's time constant, in cycles. In the original it is .11 to .15, for each tone has a capacitor of a round size; that moves only
/// the first harmonic, by half a decibel either way.
const DECAY: f32 = 0.125;

/// What a gate lets through: a spike at the start of every cycle that dies away exponentially, cut off flat at the gate's level.
/// A closing gate so makes the note duller as well as quieter. Kept in tables without the harmonics that would alias.
pub struct Spikes(Vec<[f32; SIZE + 1]>);

fn harmonics(band: usize) -> usize {
    2f32.powf(band as f32 / 2.0) as usize
}

impl Spikes {
    pub fn shared() -> &'static Self {
        static TABLES: OnceLock<Spikes> = OnceLock::new();
        TABLES.get_or_init(Self::build)
    }
    fn build() -> Self {
        let sine: Vec<f32> = (0..SIZE).map(|i| (TAU * i as f32 / SIZE as f32).sin()).collect();
        let mut all = Vec::with_capacity(LEVELS * BANDS);
        for level in 0..LEVELS {
            let v = FALL.powi(level as i32) as f64;
            let r = DECAY as f64;
            // flat at v until the spike has fallen to it at t0, then exp(-t / r) to the cycle's end
            let t0 = -r * v.ln();
            let end = (-1.0 / r).exp();
            let part = |h: usize| {
                let w = std::f64::consts::TAU * h as f64;
                let (s, c) = (w * t0).sin_cos();
                // of the flat part, then of the falling one: integral of f(t) e^(-iwt)
                let (mut re, mut im) = (v * s / w, v * (c - 1.0) / w);
                let d = 1.0 / (r * r) + w * w;
                let (a, b) = (v * c - end, -v * s);
                re += (a / r + b * w) / d;
                im += (b / r - a * w) / d;
                (2.0 * re, -2.0 * im)
            };
            for band in 0..BANDS {
                // without its mean, which no coupling capacitor passes
                let mut t = [0.0f32; SIZE + 1];
                let from = if band == 0 { 1 } else { t = *all.last().unwrap(); harmonics(band - 1) + 1 };
                for h in from..=harmonics(band) {
                    let (c, s) = part(h);
                    for (i, t) in t.iter_mut().enumerate() {
                        *t += c as f32 * sine[(i * h + SIZE / 4) % SIZE] + s as f32 * sine[i * h % SIZE];
                    }
                }
                all.push(t);
            }
        }
        Self(all)
    }
    /// Which tables a note of this many cycles per sample may use; `None` if it is too high for any.
    pub fn band(rate: f32) -> Option<usize> {
        let most = 0.5 / rate;
        (0..BANDS).rev().find(|b| harmonics(*b) as f32 <= most)
    }
    /// The same by a formula, for a rate that moves all the time. It may be one table lower.
    #[inline]
    pub fn band_quickly(rate: f32) -> Option<usize> {
        let most = 0.5 / rate;
        (most >= 1.0).then(|| ((2.0 * most.log2()) as usize).min(BANDS - 1))
    }
    /// What the tables leave out: the wave's mean at a level.
    #[inline]
    pub fn mean(level: f32) -> f32 { if level > 0.0 { DECAY * (level * (1.0 - level.ln()) - (-1.0 / DECAY).exp()).max(0.0) } else { 0.0 } }
    /// The gate's level is 0 to 1.
    #[inline]
    pub fn at(&self, band: usize, phase: u32, level: f32) -> f32 {
        let i = (phase >> 21) as usize;
        let t = (phase & 0x1f_ffff) as f32 / 0x20_0000 as f32;
        let read = |k: usize| {
            let w = &self.0[k * BANDS + band];
            w[i] + t * (w[i + 1] - w[i])
        };
        if level >= 1.0 { return read(0) }
        // between two levels the wave is all but linear in the level; below the last one it only gets quieter
        let mut upper = 1.0;
        for k in 1..LEVELS {
            let lower = upper * FALL;
            if level >= lower {
                let share = (level - lower) / (upper - lower);
                return read(k - 1) * share + read(k) * (1.0 - share);
            }
            upper = lower;
        }
        read(LEVELS - 1) * level / upper
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 96000.0;

    #[test]
    fn octaves_stay_locked() {
        let mut d = Divider::default();
        d.tune(0.0, SR);
        for _ in 0..20_000 { d.advance(25) }
        for n in [24u8, 45, 69, 100] {
            let (low, high) = (d.phase(n), d.phase(n + 12));
            assert!(high.wrapping_sub(low.wrapping_mul(2)) <= 1, "{n}: {low} {high}");
        }
        let hz = d.rate(69) * SR;
        assert!((hz - 440.0).abs() < 1e-3, "{hz}");
        d.tune(1.0, SR);
        assert!((d.rate(69) * SR - 466.164).abs() < 1e-2);
        let mut each = [0.0; 12];
        each[9] = -1.0;
        d.tune_each(&each, SR);
        assert!((d.rate(69) * SR - 415.305).abs() < 1e-2 && (d.rate(72) * SR - 523.251).abs() < 1e-2);
    }

    #[test]
    fn a_closing_gate_dulls_the_note() {
        let s = Spikes::shared();
        let part = |level: f32, h: usize| {
            let (mut a, mut b) = (0.0, 0.0);
            for i in 0..4096u32 {
                let x = s.at(16, i << 20, level);
                let w = TAU * h as f32 * i as f32 / 4096.0;
                a += x * w.cos();
                b += x * w.sin();
            }
            (a * a + b * b).sqrt() / 2048.0
        };
        // against the wave itself, 1 at the start and falling: harmonic h is 2r / sqrt(1 + (2 pi h r)^2)
        for h in [1, 2, 7, 30] {
            let want = 2.0 * DECAY / (1.0 + (TAU * h as f32 * DECAY).powi(2)).sqrt();
            assert!((part(1.0, h) / want - 1.0).abs() < 0.02, "{h}: {} {want}", part(1.0, h));
        }
        let fall = |h| 20.0 * (part(0.12, h) / part(1.0, h)).log10();
        assert!(fall(1) > -10.0 && fall(1) < -6.0, "{}", fall(1));
        assert!(fall(6) < fall(1) - 6.0, "{} {}", fall(1), fall(6));
        // no jump between levels, down to nothing
        let mut last = part(1.0, 1);
        for i in (0..200).rev() {
            let now = part(i as f32 / 200.0, 1);
            assert!(now <= last + 1e-4 && last - now < 0.03, "{i}: {last} {now}");
            last = now;
        }
        assert!(last < 1e-6);
    }

    #[test]
    fn no_harmonic_passes_nyquist() {
        for rate in [0.0007, 0.013, 0.09, 0.3, 0.49] {
            let b = Spikes::band(rate).unwrap();
            assert!(harmonics(b) as f32 * rate <= 0.5);
            let quick = Spikes::band_quickly(rate).unwrap();
            assert!(quick == b || quick + 1 == b, "{rate}: {quick} {b}");
        }
        assert!(Spikes::band(0.6).is_none() && Spikes::band_quickly(0.6).is_none());
    }
}
