//! A high-pass filter that can sing: a state-variable loop whose damping a knob takes away, with diodes that hold what then grows, and a single pole
//! an octave below it, so that it falls 12 dB in the first octave and 18 dB in each one after. It is meant to stand beside `diode::EvenLadder`.

use crate::filter::sat_gain;
use crate::highpass::HighPass;

#[derive(Clone, Default)]
pub struct Crest {
    s: [f32; 2],
    band: f32,
    foot: HighPass,
}

/// How far the diodes let the resonance grow, and the damping they add far above that.
const KNEE: f32 = 0.55;
const GRIP: f32 = 1.2;
/// The least damping at which it is still a filter: a Q of 20.
const STEADY: f32 = 0.05;

/// The damping for a RESPONSE knob, 0..1: a Q of 20 just before the middle, and singing from there on.
pub fn damping(knob: f32) -> f32 {
    const MOST: f32 = 1.6;
    const PAST: f32 = 0.16;
    let u = 2.0 * knob;
    if u <= 1.0 { MOST * (STEADY / MOST).powf(u) } else { STEADY - (STEADY + PAST) * (2.0 * (u - 1.0)).min(1.0) }
}

impl Crest {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    /// `damping`: from the function of that name. Run it oversampled.
    #[inline]
    pub fn process(&mut self, x: f32, hz: f32, damping: f32, sr: f32) -> f32 {
        let hz = hz.clamp(1.0, 0.45 * sr);
        let g = (std::f32::consts::PI * hz / sr).tan();
        let d = damping + GRIP * (1.0 - sat_gain(self.band / KNEE));
        let high = (x - (g + d) * self.s[0] - self.s[1]) / (1.0 + g * (g + d));
        let band = g * high + self.s[0];
        self.s[0] = g * high + band;
        let low = g * band + self.s[1];
        self.s[1] = g * band + low;
        self.band = band;
        self.foot.process(high, 0.5 * hz, sr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const SR: f32 = 96000.0;
    fn gain_db(hz: f64, cutoff: f32, knob: f32, level: f64) -> f64 {
        let mut f = Crest::default();
        let (mut re, mut im) = (0.0, 0.0);
        for i in 0..192_000 {
            let a = TAU * (hz * i as f64 / SR as f64).fract();
            let y = f.process((level * a.sin()) as f32, cutoff, damping(knob), SR) as f64;
            if i >= 96_000 { (re, im) = (re + y * a.sin(), im + y * a.cos()) }
        }
        20.0 * (2.0 * (re * re + im * im).sqrt() / 96_000.0 / level).log10()
    }

    #[test]
    fn falls_twelve_decibels_and_then_eighteen() {
        let at = |hz: f64| gain_db(hz, 2000.0, 0.0, 0.01);
        assert!(at(16_000.0).abs() < 0.6, "{}", at(16_000.0));
        let far = at(200.0) - at(100.0);
        assert!((17.0..18.5).contains(&far), "{far}");
        let near = at(2000.0) - at(1000.0);
        assert!((8.0..14.0).contains(&near), "{near}");
    }

    #[test]
    fn the_response_rises_to_a_q_of_twenty_and_then_it_sings_at_its_frequency() {
        let q = gain_db(1000.0, 1000.0, 0.5, 0.0005);
        assert!((23.0..27.0).contains(&q), "{q} dB");
        for hz in [30.0f32, 440.0, 5000.0, 15_000.0] {
            let sing = |knob: f32| {
                let mut f = Crest::default();
                let x: Vec<f32> = (0..192_000).map(|i| f.process(if i == 0 { 0.1 } else { 0.0 }, hz, damping(knob), SR)).collect();
                x[96_000..].to_vec()
            };
            assert!(sing(0.45).iter().all(|v| v.abs() < 1e-3));
            let x = sing(0.8);
            let ups = x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f32;
            let top = x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            assert!((ups / hz - 1.0).abs() < 0.035, "{ups} for {hz}");
            assert!((0.3..1.5).contains(&top), "{top} at {hz}");
        }
    }

    #[test]
    fn stays_in_bounds() {
        let mut n = crate::Noise::new(3);
        let mut f = Crest::default();
        for _ in 0..300_000 {
            let y = f.process(20.0 * n.next(), 30_000.0 * n.next().abs(), damping(n.next().abs()), SR);
            assert!(y.is_finite() && y.abs() < 200.0, "{y}");
        }
    }
}
