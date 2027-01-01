//! A wave that repeats for good, from its harmonics: what an organ's generator or any other steady source gives, once its circuit is solved.
//! Without the harmonics that would fold back, and played from a table.

use std::f64::consts::TAU;

/// One cycle. Its length goes with its highest harmonic, so that reading between two places adds next to nothing.
#[derive(Clone)]
pub struct Cycle {
    /// The first place is there again after the last.
    y: Vec<f32>,
    /// The phase is a whole number of 32 bits: how many of them say where between two places it is.
    between: u32,
}
impl Cycle {
    /// Places for each turn of the highest harmonic, at least.
    const FINE: usize = 14;

    /// `harmonics` are the cosine and the sine of each, from the first one on. Only the first `most` are used.
    pub fn new(harmonics: &[[f32; 2]], most: usize) -> Self {
        let harmonics = &harmonics[..harmonics.len().min(most)];
        let size = (harmonics.len() * Self::FINE).next_power_of_two().max(256);
        let turn: Vec<f64> = (0..size).map(|i| (TAU * i as f64 / size as f64).sin()).collect();
        let mut y = vec![0.0f64; size];
        for (h, [c, s]) in harmonics.iter().enumerate() {
            // what reading in straight lines takes from it, given back
            let half = 0.5 * TAU * (h + 1) as f64 / size as f64;
            let back = (half / half.sin()).powi(2);
            for (i, y) in y.iter_mut().enumerate() {
                let at = i * (h + 1);
                *y += back * (*c as f64 * turn[(at + size / 4) % size] + *s as f64 * turn[at % size]);
            }
        }
        y.push(y[0]);
        Self { y: y.into_iter().map(|y| y as f32).collect(), between: 32 - size.trailing_zeros() }
    }
    /// 2^32 is a whole cycle.
    #[inline]
    pub fn at(&self, phase: u32) -> f32 {
        let i = (phase >> self.between) as usize;
        let t = (phase & ((1 << self.between) - 1)) as f32 / (1u32 << self.between) as f32;
        self.y[i] + t * (self.y[i + 1] - self.y[i])
    }
    /// So many samples in a row, from `phase` on in steps of `step`.
    #[inline]
    pub fn read(&self, mut phase: u32, step: u32, out: &mut [f32]) {
        for y in out {
            *y = self.at(phase);
            phase = phase.wrapping_add(step);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every harmonic comes out as it was given, those past `most` not at all, and nothing appears between them.
    #[test]
    fn it_has_its_harmonics_and_no_others() {
        let given: Vec<[f32; 2]> = (1..=305).map(|h| { let (s, c) = (h as f32 * 0.7).sin_cos(); [c / h as f32, s / h as f32] }).collect();
        for (hz, most) in [(65.4f64, 305), (65.4, 100), (1046.5, 18), (4186.0, 4)] {
            let (n, sr) = (1 << 16, 48_000.0);
            // whole turns, so that a harmonic falls on one line of the spectrum
            let turns = (hz / sr * n as f64).round() as usize | 1;
            let cycle = Cycle::new(&given, most);
            let mut y = vec![0.0f32; n];
            cycle.read(0, ((turns as u64 * (1 << 32)) / n as u64) as u32, &mut y);
            let line = |k: usize| {
                let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (TAU * ((i * k) % n) as f64 / n as f64).sin_cos(); (a + *y as f64 * c, b + *y as f64 * s) });
                [2.0 * a / n as f64, 2.0 * b / n as f64]
            };
            for h in [1, 2, 3, most / 2, most] {
                let ([a, b], [c, s]) = (line(h * turns), given[h - 1]);
                assert!((a - c as f64).hypot(b - s as f64) < 2e-3 / h as f64, "{hz} Hz, harmonic {h}: {a} {b}, {c} {s}");
            }
            // all the rest together
            let all: f64 = y.iter().map(|y| (*y as f64).powi(2)).sum::<f64>() / n as f64;
            let want: f64 = given[..most].iter().map(|[c, s]| 0.5 * (c * c + s * s) as f64).sum();
            let rest = 10.0 * ((all - want).abs() / want).log10();
            println!("{hz} Hz with {most}: the rest {rest:.1} dB");
            assert!(rest < -60.0);
        }
    }
}
