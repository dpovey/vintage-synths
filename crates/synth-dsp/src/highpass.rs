//! One-pole high-pass, 6 dB per octave: a capacitor into a resistor.

#[derive(Clone, Default)]
pub struct HighPass(f32);

impl HighPass {
    #[inline]
    pub fn process(&mut self, x: f32, cutoff_hz: f32, sample_rate: f32) -> f32 {
        let g = (std::f32::consts::PI * cutoff_hz.min(0.45 * sample_rate) / sample_rate).tan();
        let v = (x - self.0) * g / (1.0 + g);
        let low = self.0 + v;
        self.0 = low + v;
        x - low
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_3_db_down_at_the_cutoff_and_falls_6_db_per_octave() {
        let gain_db = |hz: f32| {
            let mut f = HighPass::default();
            let x: Vec<f32> = (0..96000).map(|i| f.process((std::f64::consts::TAU * hz as f64 * i as f64 / 48000.0).sin() as f32, 1000.0, 48000.0)).collect();
            20.0 * x[48000..].iter().fold(0.0f32, |a, v| a.max(v.abs())).log10()
        };
        assert!((gain_db(1000.0) + 3.01).abs() < 0.05);
        assert!((gain_db(100.0) - gain_db(50.0) - 6.0).abs() < 0.1);
        assert!(gain_db(12000.0).abs() < 0.1);
    }
}
