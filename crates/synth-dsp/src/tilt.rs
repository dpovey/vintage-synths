//! A tone control: even in the middle, only what is low at one end, only what is high at the other.

#[derive(Clone, Default)]
pub struct Tilt(f32);
impl Tilt {
    const HZ: f32 = 900.0;
    /// `k`: from `pole`.
    #[inline]
    pub fn next(&mut self, x: f32, knob: f32, k: f32) -> f32 {
        self.0 += (x - self.0) * k;
        let keep = |t: f32| 0.02 + 0.98 * t.clamp(0.0, 1.0);
        self.0 * keep(2.0 - 2.0 * knob) + (x - self.0) * keep(2.0 * knob)
    }
    pub fn pole(sr: f32) -> f32 {
        1.0 - (-std::f32::consts::TAU * Self::HZ / sr).exp()
    }
}
