//! Two samples in, one out: a linear-phase low-pass that removes what lies above the host's Nyquist frequency.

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
