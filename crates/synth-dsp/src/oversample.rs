//! Two samples in, one out: a linear-phase low-pass that removes what lies above the host's Nyquist frequency. And `Doubled`, for effects: there and
//! back in two chains of all-pass filters, which delay a sound far less but turn its highest pitches.

#[derive(Clone)]
pub struct Decimate2 {
    h: [f32; Decimate2::TAPS],
    z: [f32; Decimate2::TAPS],
    at: usize,
}

impl Default for Decimate2 {
    fn default() -> Self {
        let mut h = [0.0f32; Self::TAPS];
        let mid = (Self::TAPS / 2) as f64;
        let mut sum = 0.0;
        for (i, c) in h.iter_mut().enumerate() {
            let t = i as f64 - mid;
            let pi = std::f64::consts::PI;
            let sinc = if t == 0.0 { 0.46 } else { (pi * 0.46 * t).sin() / (pi * t) };
            let w = 0.42 + 0.5 * (pi * t / (mid + 1.0)).cos() + 0.08 * (2.0 * pi * t / (mid + 1.0)).cos();
            *c = (sinc * w) as f32;
            sum += sinc * w;
        }
        h.iter_mut().for_each(|c| *c /= sum as f32);
        Self { h, z: [0.0; Self::TAPS], at: 0 }
    }
}

impl Decimate2 {
    pub const TAPS: usize = 47;
    /// Delay at the host's sample rate.
    pub const DELAY: f32 = (Self::TAPS / 2) as f32 / 2.0;

    #[inline]
    fn push(&mut self, x: f32) {
        self.z[self.at] = x;
        self.at = (self.at + 1) % Self::TAPS;
    }
    #[inline]
    pub fn process(&mut self, x0: f32, x1: f32) -> f32 {
        self.push(x0);
        self.push(x1);
        let (new, old) = self.z.split_at(self.at);
        old.iter().chain(new).zip(&self.h).map(|(z, h)| z * h).sum()
    }
    pub fn reset(&mut self) {
        self.z = [0.0; Self::TAPS];
    }
}

/// Up to double the rate and back. What goes both ways has lost nothing below 0.45 of the host's rate and is turned in phase near the top, so a dry sound
/// that is to be mixed with it has to go the same way. The filters are those of `freq_shift`, as low-passes.
#[derive(Clone)]
pub struct Doubled {
    up: [Chain; 2],
    down: [Chain; 2],
}
const SECTIONS: usize = 10;
/// From the end of what passes to the end of what doesn't, as a share of the double rate.
const WIDTH: f64 = 0.05;

/// All-pass sections in a row.
#[derive(Clone)]
struct Chain {
    a: [f32; SECTIONS / 2],
    x: [f32; SECTIONS / 2],
    y: [f32; SECTIONS / 2],
}
impl Chain {
    #[inline]
    fn next(&mut self, mut x: f32) -> f32 {
        for ((a, last_x), last_y) in self.a.iter().zip(&mut self.x).zip(&mut self.y) {
            let y = a * (x - *last_y) + *last_x;
            (*last_x, *last_y) = (x, y);
            x = y;
        }
        x
    }
}
impl Default for Doubled {
    fn default() -> Self {
        let a = crate::freq_shift::coefficients::<SECTIONS>(WIDTH);
        let chain = |odd: usize| Chain { a: std::array::from_fn(|i| a[2 * i + odd] as f32), x: [0.0; SECTIONS / 2], y: [0.0; SECTIONS / 2] };
        Self { up: [chain(0), chain(1)], down: [chain(0), chain(1)] }
    }
}
impl Doubled {
    #[inline]
    pub fn up(&mut self, x: f32) -> [f32; 2] {
        // far below hearing: the chains must not run on in ever smaller numbers
        let x = x + 1e-18;
        [self.up[0].next(x), self.up[1].next(x)]
    }
    #[inline]
    pub fn down(&mut self, x: [f32; 2]) -> f32 {
        0.5 * (self.down[0].next(x[1]) + self.down[1].next(x[0]))
    }
    pub fn clear(&mut self) {
        for c in self.up.iter_mut().chain(&mut self.down) { (c.x, c.y) = ([0.0; SECTIONS / 2], [0.0; SECTIONS / 2]) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At the double rate, over whole turns.
    fn level(x: &[f32], turns: f64) -> f32 {
        let (a, b) = x.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| {
            let (s, c) = (std::f64::consts::TAU * turns * i as f64).sin_cos();
            (a + *x as f64 * s, b + *x as f64 * c)
        });
        20.0 * ((a.hypot(b) * 2.0 / x.len() as f64).max(1e-12) as f32).log10()
    }
    #[test]
    fn doubled_passes_the_band_and_stops_what_would_fold() {
        const N: usize = 40_000;
        for share in [0.01, 0.1, 0.2, 0.3, 0.4, 0.445] {
            // as shares of the double rate: the pitch, its image above, and one that would fold to where the pitch is
            let (at, image) = (share / 2.0, 1.0 - share / 2.0 - 0.5);
            let mut d = Doubled::default();
            let up: Vec<f32> = (0..N).flat_map(|i| d.up((std::f64::consts::TAU * share * i as f64).sin() as f32)).collect();
            let back: Vec<f32> = up.chunks(2).map(|x| d.down([x[0], x[1]])).collect();
            let folds: Vec<f32> = (0..2 * N).map(|i| (std::f64::consts::TAU * image * i as f64).sin() as f32).collect();
            let mut d = Doubled::default();
            let folded: Vec<f32> = folds.chunks(2).map(|x| d.down([x[0], x[1]])).collect();
            let got = [level(&up[N..], at), level(&up[N..], image), level(&back[N / 2..], share), level(&folded[N / 2..], share)];
            println!("{share}: {got:.2?} dB");
            assert!(got[0].abs() < 0.05 && got[1] < -80.0 && got[2].abs() < 0.05 && got[3] < -80.0, "{share}: {got:?}");
        }
    }
}
