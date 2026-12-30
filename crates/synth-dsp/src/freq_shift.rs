//! A frequency shifter: adds the same number of hertz to every part of a sound, which pulls its harmonics out of tune with each other. (A pitch
//! shifter multiplies, and keeps them in tune: see `shifter`.) Two chains of all-pass filters turn the sound into a pair a quarter of a cycle
//! apart; multiplied by a sine and a cosine and added, the pair gives the sound shifted down, and subtracted, up.
//!
//! The chains are a half-band elliptic filter, moved so that it passes only one side of the spectrum. Its coefficients come from the closed form in
//! Valenzuela and Constantinides, "Digital signal processing schemes for efficient interpolation and decimation" (IEE Proc. 130, 1983).

/// All-pass sections in both chains together.
const SECTIONS: usize = 20;
/// From here up to as far below half the sample rate, the pair is a quarter of a cycle apart.
const LOWEST_HZ: f64 = 15.0;

#[derive(Clone, Copy, Default)]
struct AllPass {
    a: f64,
    x: [f64; 2],
    y: [f64; 2],
}
impl AllPass {
    /// (a - z^-2) / (1 - a z^-2)
    #[inline]
    fn next(&mut self, x: f64) -> f64 {
        let y = self.a * (x + self.y[1]) - self.x[1];
        self.x = [x, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }
}

/// The half-band filter's coefficients for this width of its transition, as a share of the sample rate.
pub(crate) fn coefficients<const N: usize>(width: f64) -> [f64; N] {
    use std::f64::consts::PI;
    let k = ((1.0 - 2.0 * width) * PI / 4.0).tan().powi(2);
    // the nome of the elliptic modulus k
    let mean = |mut a: f64, mut b: f64| { for _ in 0..12 { (a, b) = ((a + b) / 2.0, (a * b).sqrt()) } a };
    let q = (-PI * mean(1.0, (1.0 - k * k).sqrt()) / mean(1.0, k)).exp();
    let order = (2 * N + 1) as f64;
    std::array::from_fn(|i| {
        let c = (i + 1) as f64 * PI / order;
        let sign = |n: i32| if n % 2 == 0 { 1.0 } else { -1.0 };
        let above: f64 = (0..14).map(|n| sign(n) * q.powi(n * (n + 1)) * ((2 * n + 1) as f64 * c).sin()).sum();
        let below: f64 = (1..14).map(|n| sign(n) * q.powi(n * n) * ((2 * n) as f64 * c).cos()).sum();
        let w = (2.0 * q.powf(0.25) * above / (1.0 + 2.0 * below)).powi(2);
        let x = ((1.0 - w * k) * (1.0 - w / k)).sqrt() / (1.0 + w);
        (1.0 - x) / (1.0 + x)
    })
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Shifted {
    pub up: f32,
    pub down: f32,
    /// What went in, turned in phase as the other two are, so that it can be mixed with them.
    pub level: f32,
}

#[derive(Clone)]
pub struct FreqShift {
    sr: f64,
    chains: [[AllPass; SECTIONS / 2]; 2],
    late: f64,
    /// The carrier's place in its cycle, 0..1.
    phase: f64,
}
impl FreqShift {
    pub fn new(sr: f32) -> Self {
        let a = coefficients::<SECTIONS>((LOWEST_HZ / sr as f64).min(0.1));
        let chain = |odd: usize| std::array::from_fn(|i| AllPass { a: a[2 * i + odd], ..Default::default() });
        Self { sr: sr as f64, chains: [chain(0), chain(1)], late: 0.0, phase: 0.0 }
    }
    /// `hz`: how far; below 0, `up` goes down and `down` up. It may change at any time without a click.
    /// What is shifted below 0 Hz comes back up from there, and what is shifted past half the sample rate folds down.
    #[inline]
    pub fn next(&mut self, x: f32, hz: f32) -> Shifted {
        // far below hearing: the chains must not run on in ever smaller numbers
        let x = x as f64 + 1e-20;
        let [first, second] = &mut self.chains;
        let a = first.iter_mut().fold(x, |x, s| s.next(x));
        let b = std::mem::replace(&mut self.late, second.iter_mut().fold(x, |x, s| s.next(x)));
        let (sin, cos) = (std::f64::consts::TAU * self.phase).sin_cos();
        self.phase += hz as f64 / self.sr;
        self.phase -= self.phase.floor();
        let (p, q) = (a * cos, b * sin);
        Shifted { up: (p - q) as f32, down: (p + q) as f32, level: a as f32 }
    }
    pub fn clear(&mut self) {
        for s in self.chains.iter_mut().flatten() { (s.x, s.y) = ([0.0; 2], [0.0; 2]) }
        (self.late, self.phase) = (0.0, 0.0);
    }
}

#[cfg(test)]
mod tests;
