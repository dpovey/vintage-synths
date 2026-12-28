//! Reads between samples with a windowed sinc: for a sound whose place in memory moves at any speed.

use std::f64::consts::PI;

/// Table entries per sample.
const FINE: usize = 512;

pub struct Sinc {
    /// Half of the symmetric kernel, from its middle, and a zero.
    h: Box<[f32]>,
    half: usize,
}

impl Sinc {
    /// `half`: how many samples it looks at on either side. `beta`: the Kaiser window's; more keeps images lower and rounds the top
    /// of the band earlier.
    pub fn new(half: usize, beta: f64) -> Self {
        let bessel = |x: f64| (1..32).fold((1.0, 1.0), |(sum, t), k| { let t = t * (x / (2.0 * k as f64)).powi(2); (sum + t, t) }).0;
        let n = half * FINE;
        let h = (0..n + 2).map(|i| {
            if i >= n { return 0.0 }
            let x = i as f64 / FINE as f64;
            let sinc = if i == 0 { 1.0 } else { (PI * x).sin() / (PI * x) };
            (sinc * bessel(beta * (1.0 - (x / half as f64).powi(2)).sqrt()) / bessel(beta)) as f32
        }).collect();
        Self { h, half }
    }

    /// The value `t` (0..1) of the way from sample 0 to sample 1 of `at`, for stereo or any other number of channels. `cut`, up to 1,
    /// lowers what is kept to that share of the band: reading faster than recorded needs `1 / speed`. The cost grows as it falls.
    #[inline]
    pub fn read<const C: usize>(&self, t: f32, cut: f32, at: impl Fn(isize) -> [f32; C]) -> [f32; C] {
        let reach = (self.half as f32 / cut).ceil() as isize;
        let (mut out, mut sum) = ([0.0; C], 0.0);
        for i in 1 - reach..=reach {
            let x = ((i as f32 - t).abs() * cut).min(self.half as f32) * FINE as f32;
            let k = x as usize;
            let h = self.h[k] + (self.h[k + 1] - self.h[k]) * (x - k as f32);
            sum += h;
            for (o, v) in out.iter_mut().zip(at(i)) { *o += h * v }
        }
        out.map(|o| o / sum)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tone read at a steady speed: its level, and what else is in there, both in dB.
    fn tone(s: &Sinc, hz: f64, speed: f64) -> (f64, f64) {
        let w = 2.0 * PI * hz / 48000.0;
        let n = 9600;
        let y: Vec<f64> = (0..n).map(|i| {
            let p = i as f64 * speed + 0.25;
            let whole = p.floor();
            s.read((p - whole) as f32, (1.0 / speed).min(1.0) as f32, |k| [((whole + k as f64) * w).sin() as f32])[0] as f64
        }).collect();
        let (mut re, mut im) = (0.0, 0.0);
        for (i, y) in y.iter().enumerate() {
            let a = (i as f64 * speed + 0.25) * w;
            re += y * a.sin() * 2.0 / n as f64;
            im += y * a.cos() * 2.0 / n as f64;
        }
        let rest = y.iter().enumerate().map(|(i, y)| { let a = (i as f64 * speed + 0.25) * w; (y - re * a.sin() - im * a.cos()).powi(2) }).sum::<f64>() / n as f64;
        (10.0 * (re * re + im * im).log10(), 10.0 * (2.0 * rest).max(1e-20).log10())
    }

    #[test]
    fn a_tone_keeps_its_level_at_any_speed() {
        for (half, beta, top, error) in [(4, 5.0, 13000.0, -45.0), (8, 8.0, 14000.0, -60.0)] {
            let s = Sinc::new(half, beta);
            for speed in [0.25, 0.37, 1.0, 1.7, 3.3] {
                for hz in [100.0, 1000.0, top / f64::max(speed, 1.0)] {
                    // a whole number of turns in what is measured
                    let hz = (hz * speed / 5.0).round() * 5.0 / speed;
                    let (level, rest) = tone(&s, hz, speed);
                    println!("{half}: {hz:.0} Hz at {speed}: {level:.2} dB, rest {rest:.0}");
                    assert!(level.abs() < 1.5 && rest < error, "{half}: {hz} Hz at {speed}: {level} dB, rest {rest}");
                }
            }
        }
    }

    #[test]
    fn what_would_fold_back_at_a_high_speed_is_removed() {
        let (level, rest) = tone(&Sinc::new(8, 8.0), 20000.0, 3.0);
        println!("{level} {rest}");
        assert!(rest < -60.0);
    }
}
