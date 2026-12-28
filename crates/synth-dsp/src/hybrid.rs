//! Parts for a synth that joins short sampled sounds to waves made by calculation, as synths of the late 1980s did: a wave generator whose
//! filter is part of the wave, envelopes with several stages, a set of short sounds, and the effects that belong to such a synth.
//!
//! The sounds are all our own. They are worked out by formulas when they are first needed, and no recording was used for any of them.

pub mod eight;
pub mod equal;
pub mod rooms;
pub mod sounds;
pub mod stages;
pub mod wave;

/// The sine of `x` turns.
#[inline]
pub(crate) fn turn(x: f32) -> f32 {
    let x = x - (x + 0.5).floor();
    let x = if x > 0.25 { 0.5 - x } else if x < -0.25 { -0.5 - x } else { x };
    let q = x * x;
    x * (6.283_185_5 + q * (-41.341_7 + q * (81.605_25 + q * (-76.705_86 + q * 42.058_7))))
}

/// 2 to the power of `-x`, for `x` from 0 up, to within 0.02 %.
#[inline]
pub(crate) fn halved(x: f32) -> f32 {
    let x = x.min(100.0);
    let whole = x as u32;
    let f = x - whole as f32;
    (1.0 + f * (-0.693_147 + f * (0.240_227 + f * (-0.055_504 + f * 0.008_424)))) * f32::from_bits((127 - whole) << 23)
}

/// A delay line for whole and broken delays.
#[derive(Clone)]
pub(crate) struct Line {
    held: Box<[f32]>,
    at: usize,
}
impl Line {
    pub fn new(longest: usize) -> Self {
        Self { held: vec![0.0; (longest + 4).next_power_of_two()].into(), at: 0 }
    }
    #[inline]
    pub fn push(&mut self, x: f32) {
        self.at = (self.at + 1) & (self.held.len() - 1);
        self.held[self.at] = x;
    }
    /// 1 is the latest that was pushed.
    #[inline]
    pub fn read(&self, delay: usize) -> f32 {
        self.held[(self.at + self.held.len() + 1 - delay) & (self.held.len() - 1)]
    }
    #[inline]
    pub fn between(&self, delay: f32) -> f32 {
        let whole = delay as usize;
        let (a, b) = (self.read(whole), self.read(whole + 1));
        a + (b - a) * (delay - whole as f32)
    }
    pub fn clear(&mut self) {
        self.held.fill(0.0);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn quick_sums_are_close_to_the_exact_ones() {
        for i in -4000..4000 {
            let x = i as f32 / 997.0;
            assert!((super::turn(x) - (std::f64::consts::TAU * x as f64).sin() as f32).abs() < 6e-6, "{x}");
        }
        for i in 0..3000 {
            let x = i as f32 / 101.0;
            assert!((super::halved(x) / (-x).exp2() - 1.0).abs() < 4e-4, "{x} {}", super::halved(x) / (-x).exp2());
        }
    }
}
