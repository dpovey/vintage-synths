//! Four-pole low-pass made of four integrators in a row, each with enough feedback of its own to stay linear, and one
//! saturating pair at the front that takes the input less the resonance feedback:
//!   u = tanh(in - k y4),   dy1/dt = w (u - y1),   dyn/dt = w (y(n-1) - yn)
//! That is the arrangement of US patent 4,011,466, "Low noise resonant filter": the stages add next to no distortion, and
//! the pair limits the resonance smoothly. An input of 1 is well into its bend. Resonance costs bass, and nothing gives
//! it back.
//!
//! Trapezoidal integrators; the loop, with the tanh in it, is solved within each sample. The limiter turns no phase and
//! the stages never slow down, so the oscillation stays at the cutoff: within 1 cent up to a feedback of 5, and 4 at 8. Run it oversampled.

/// Feedback at which the loop starts to oscillate.
pub const OSCILLATES_AT: f32 = 4.0;

/// The filter this follows stops here however high it is asked to go.
pub const CEILING: f32 = 12000.0;

/// The cutoff it gives when asked for this one. Exact until near the ceiling: 8 cents flat at 8 kHz.
#[inline]
pub fn ceiling(hz: f32) -> f32 {
    let r = (hz / CEILING).min(100.0);
    let r2 = r * r;
    let r4 = r2 * r2;
    hz.min(100.0 * CEILING) / (1.0 + r4 * r4).sqrt().sqrt().sqrt()
}

#[derive(Clone, Default)]
pub struct IntegratorCascade {
    s: [f32; 4],
    /// The last output: where the search for the next one starts.
    y: f32,
}

impl IntegratorCascade {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// `feedback` is the loop gain: 0 none, `OSCILLATES_AT` the edge of oscillation. The passband falls to
    /// 1/(1 + feedback).
    #[inline]
    pub fn process(&mut self, x: f32, cutoff_hz: f32, feedback: f32, sample_rate: f32) -> f32 {
        let fc = cutoff_hz.clamp(1.0, sample_rate * 0.45);
        let g = (std::f32::consts::PI * fc / sample_rate).tan();
        let d = 1.0 / (1.0 + g);
        let h = g * d;
        // y4 = a*u + b, by running the four one-pole solutions together
        let a = h * h * h * h;
        let b = self.s.iter().fold(0.0, |b, s| h * b + d * s);
        // Newton's method for y = a tanh(x - k y) + b
        let mut y = self.y;
        for _ in 0..3 {
            let t = (x - feedback * y).tanh();
            let step = (y - a * t - b) / (1.0 + a * feedback * (1.0 - t * t));
            y -= step;
            if step.abs() < 1e-6 { break }
        }
        self.y = y;
        let mut v = (x - feedback * y).tanh();
        for s in &mut self.s {
            let out = h * v + d * *s;
            *s = 2.0 * out - *s;
            v = out;
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const SR: f32 = 96000.0;

    fn gain_db(hz: f64, cutoff: f32, feedback: f32) -> f64 {
        let mut f = IntegratorCascade::default();
        let (mut re, mut im) = (0.0, 0.0);
        let n = 96000;
        for i in 0..n + 48000 {
            let a = TAU * (hz * i as f64 / SR as f64).fract();
            let y = f.process(0.01 * a.sin() as f32, cutoff, feedback, SR) as f64;
            if i >= 48000 { (re, im) = (re + y * a.sin(), im + y * a.cos()) }
        }
        20.0 * (2.0 * (re * re + im * im).sqrt() / n as f64 / 0.01).log10()
    }

    #[test]
    fn falls_24_db_per_octave_and_12_db_at_the_cutoff() {
        assert!(gain_db(50.0, 1000.0, 0.0).abs() < 0.1);
        assert!((gain_db(1000.0, 1000.0, 0.0) + 12.04).abs() < 0.1);
        let slope = gain_db(6000.0, 500.0, 0.0) - gain_db(3000.0, 500.0, 0.0);
        assert!((-25.0..-23.0).contains(&slope), "{slope}");
    }

    #[test]
    fn resonance_takes_the_bass_away() {
        for k in [1.0f32, 2.0, 3.0, 3.8] {
            let (got, want) = (gain_db(100.0, 4000.0, k), -20.0 * (1.0 + k as f64).log10());
            assert!((got - want).abs() < 0.3, "feedback {k}: {got} dB, {want} wanted");
        }
    }

    /// Cents from the cutoff, level, and share of the third harmonic of what it does by itself.
    fn oscillation(hz: f32, k: f32) -> (f32, f32, f64) {
        let mut f = IntegratorCascade::default();
        let x: Vec<f32> = (0..288000).map(|i| f.process(if (i as f32) < SR / hz / 2.0 { 0.3 } else { 0.0 }, hz, k, SR)).collect();
        let y = &x[192000..];
        let up: Vec<f32> = (1..y.len()).filter(|&i| y[i - 1] < 0.0 && y[i] >= 0.0).map(|i| i as f32 - y[i] / (y[i] - y[i - 1])).collect();
        if up.len() < 3 { return (f32::NAN, 0.0, 0.0) }
        let got = (up.len() - 1) as f32 * SR / (up[up.len() - 1] - up[0]);
        let harmonic = |h: f64| {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, v) in y.iter().enumerate() {
                let a = TAU * h * got as f64 * i as f64 / SR as f64;
                let w = 1.0 - (TAU * i as f64 / y.len() as f64).cos();
                (re, im) = (re + *v as f64 * w * a.cos(), im + *v as f64 * w * a.sin());
            }
            (re * re + im * im).sqrt()
        };
        (1200.0 * (got / hz).log2(), y.iter().fold(0.0, |a, v| a.max(v.abs())), harmonic(3.0) / harmonic(1.0))
    }

    #[test]
    fn oscillates_in_tune_and_nearly_pure_at_any_feedback() {
        for hz in [20.0f32, 110.0, 440.0, 1760.0, 5000.0, 12000.0] {
            for k in [4.2, 5.0, 6.0, 8.0] {
                let (cents, level, third) = oscillation(hz, k);
                println!("{hz} Hz, feedback {k}: {cents:.1} cents, level {level:.2}, third harmonic {:.2} %", 100.0 * third);
                assert!(level > 0.05 && cents.abs() < 4.5 && third < 0.02);
            }
        }
        assert!(oscillation(440.0, 3.7).1 < 1e-3);
    }
}
