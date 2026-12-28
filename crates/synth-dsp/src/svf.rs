//! Two-pole low-pass made as a state-variable filter: two integrators in a loop, with the resonance set by how much of the signal
//! between them, the band-pass, is fed back to damp it. A pair of diodes adds damping once that signal is large, so high resonance
//! rings without running away and a loud input makes it ring less. Resonance takes no bass away.
//!
//! Trapezoidal integrators solved without a delay in the loop; the diodes' share is a gain taken from the previous sample. Run it
//! oversampled.

use crate::filter::sat_gain;

#[derive(Clone)]
pub struct StateVariable {
    /// The band-pass level about which the diodes begin to conduct, and the damping they add far above it.
    knee: f32,
    grip: f32,
    s: [f32; 2],
    band: f32,
}

impl StateVariable {
    pub fn new(knee: f32, grip: f32) -> Self {
        Self { knee, grip, s: [0.0; 2], band: 0.0 }
    }
    pub fn reset(&mut self) {
        *self = Self::new(self.knee, self.grip);
    }

    /// `damping` is 1/Q: 2 for two equal poles, 1.41 for the flattest response, and towards 0 for the edge of oscillation.
    #[inline]
    pub fn process(&mut self, x: f32, cutoff_hz: f32, damping: f32, sample_rate: f32) -> f32 {
        let fc = cutoff_hz.clamp(5.0, sample_rate * 0.45);
        let g = (std::f32::consts::PI * fc / sample_rate).tan();
        let d = damping + self.grip * (1.0 - sat_gain(self.band / self.knee));
        let high = (x - (g + d) * self.s[0] - self.s[1]) / (1.0 + g * (g + d));
        let band = g * high + self.s[0];
        self.s[0] = g * high + band;
        let low = g * band + self.s[1];
        self.s[1] = g * band + low;
        self.band = band;
        low
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const SR: f32 = 96000.0;

    /// Gain at `hz` for a sine of this level.
    fn gain_db(hz: f64, cutoff: f32, damping: f32, level: f64) -> f64 {
        let mut f = StateVariable::new(2.7, 0.19);
        let (mut re, mut im) = (0.0, 0.0);
        for i in 0..192000 {
            let a = TAU * (hz * i as f64 / SR as f64).fract();
            let y = f.process((level * a.sin()) as f32, cutoff, damping, SR) as f64;
            if i >= 96000 { (re, im) = (re + y * a.sin(), im + y * a.cos()) }
        }
        20.0 * (2.0 * (re * re + im * im).sqrt() / 96000.0 / level).log10()
    }

    #[test]
    fn falls_12_db_per_octave_and_keeps_its_bass() {
        for d in [2.0, 1.0, 0.2, 0.05] { assert!(gain_db(50.0, 2000.0, d, 0.01).abs() < 0.1, "{d}") }
        let slope = gain_db(8000.0, 500.0, 1.8, 0.01) - gain_db(4000.0, 500.0, 1.8, 0.01);
        assert!((-12.6..-11.5).contains(&slope), "{slope}");
        // at the cutoff the gain is Q
        for d in [2.0f32, 0.5, 0.1] {
            let (got, want) = (gain_db(1000.0, 1000.0, d, 0.001), -20.0 * (d as f64).log10());
            assert!((got - want).abs() < 0.2, "{d}: {got}, {want} wanted");
        }
    }

    #[test]
    fn the_diodes_hold_a_loud_peak_back_and_leave_a_quiet_one() {
        let (quiet, loud) = (gain_db(1000.0, 1000.0, 0.05, 0.001), gain_db(1000.0, 1000.0, 0.05, 1.0));
        assert!((quiet - 26.0).abs() < 0.3, "{quiet}");
        assert!((10.0..18.0).contains(&loud), "{loud}");
    }

    #[test]
    fn a_ring_dies_away_and_nothing_blows_up() {
        for hz in [20.0f32, 500.0, 5000.0, 40000.0, 1e6] {
            let mut f = StateVariable::new(2.7, 0.19);
            let mut last = 0.0f32;
            for i in 0..480000 {
                let y = f.process(if i < 48 { 5.0 } else { 0.0 }, hz, 0.02, SR);
                assert!(y.abs() < 20.0);
                if i >= 470000 { last = last.max(y.abs()) }
            }
            assert!(last < 0.05, "{hz}: {last}");
        }
    }
}
