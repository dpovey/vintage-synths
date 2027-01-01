//! A two-band equaliser: a low shelf and a high bell.
use std::f32::consts::TAU;

#[derive(Clone, Copy, Default)]
struct Biquad { b: [f32; 3], a: [f32; 2], z: [f32; 2] }
impl Biquad {
    fn set(&mut self, b: [f32; 3], a: [f32; 3]) {
        (self.b, self.a) = (b.map(|x| x / a[0]), [a[1] / a[0], a[2] / a[0]]);
    }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z = [self.b[1] * x - self.a[0] * y + self.z[1], self.b[2] * x - self.a[1] * y];
        y
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bands {
    pub low_hz: f32,
    pub low_db: f32,
    pub high_hz: f32,
    pub high_db: f32,
    pub q: f32,
}

pub struct Equal {
    set: Option<Bands>,
    low: Biquad,
    high: Biquad,
    sr: f32,
}
impl Equal {
    pub fn new(sr: f32) -> Self {
        Self { set: None, low: Biquad::default(), high: Biquad::default(), sr }
    }
    pub fn set(&mut self, b: &Bands) {
        if self.set == Some(*b) { return }
        self.set = Some(*b);
        let a = 10f32.powf(b.low_db / 40.0);
        let (s, c) = (TAU * (b.low_hz / self.sr).min(0.45)).sin_cos();
        let k = 2.0 * a.sqrt() * s * std::f32::consts::FRAC_1_SQRT_2;
        self.low.set(
            [a * ((a + 1.0) - (a - 1.0) * c + k), 2.0 * a * ((a - 1.0) - (a + 1.0) * c), a * ((a + 1.0) - (a - 1.0) * c - k)],
            [(a + 1.0) + (a - 1.0) * c + k, -2.0 * ((a - 1.0) + (a + 1.0) * c), (a + 1.0) + (a - 1.0) * c - k],
        );
        let a = 10f32.powf(b.high_db / 40.0);
        let (s, c) = (TAU * (b.high_hz / self.sr).min(0.45)).sin_cos();
        let k = s / (2.0 * b.q);
        self.high.set([1.0 + k * a, -2.0 * c, 1.0 - k * a], [1.0 + k / a, -2.0 * c, 1.0 - k / a]);
    }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        self.high.next(self.low.next(x))
    }
    pub fn clear(&mut self) {
        (self.low.z, self.high.z) = ([0.0; 2], [0.0; 2]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gain_db(b: &Bands, hz: f32) -> f32 {
        let mut e = Equal::new(48000.0);
        e.set(b);
        let y: Vec<f32> = (0..48000).map(|i| e.next((TAU * (hz * i as f32 / 48000.0).fract()).sin())).collect();
        20.0 * (y[24000..].iter().map(|x| x * x).sum::<f32>() / 12000.0).sqrt().log10()
    }

    #[test]
    fn the_shelf_and_the_bell_reach_their_gains_and_leave_the_rest() {
        let b = Bands { low_hz: 250.0, low_db: 9.0, high_hz: 4000.0, high_db: -12.0, q: 2.0 };
        for (hz, want) in [(30.0, 9.0), (250.0, 4.5), (1300.0, 0.0), (4000.0, -12.0), (15000.0, 0.0)] {
            assert!((gain_db(&b, hz) - want).abs() < 0.7, "{hz} Hz: {}", gain_db(&b, hz));
        }
        let flat = Bands { low_db: 0.0, high_db: 0.0, ..b };
        assert!(gain_db(&flat, 250.0).abs() < 0.01 && gain_db(&flat, 4000.0).abs() < 0.01);
    }
}
