//! Four-pole low-pass made of a transistor ladder: a differential pair that takes the input less the feedback, then four
//! capacitors with a transistor pair above each. Every pair passes the tanh of the voltage across it, so
//!   dV1/dt = w (tanh(in - k V4) - tanh V1),   dVn/dt = w (tanh V(n-1) - tanh Vn)
//! (D'Angelo and Valimaki, "Generalized Moog Ladder Filter: Part I", equations 1 and 2). Voltages here are in units of
//! twice the thermal voltage: an input of 1 is well into the bend.
//!
//! Trapezoidal integrators solved without a delay in the loop; each tanh is applied as a gain taken from the previous
//! sample, so the loop has a closed form. Run it oversampled.

use std::f32::consts::{FRAC_PI_4, PI};

/// Feedback at which the loop starts to oscillate, away from the lowest cutoffs.
pub const OSCILLATES_AT: f32 = 4.0;

#[derive(Clone)]
pub struct TransistorLadder {
    /// The feedback path's coupling capacitors block below this. Resonance therefore fades as the cutoff comes down
    /// towards it: at five times this frequency, feedback has to be a quarter stronger for the filter to oscillate.
    low_cut_hz: f32,
    s: [f32; 4],
    y: [f32; 4],
    input: f32,
    /// State of the feedback's high-pass.
    h: f32,
}

/// tanh(x)/x: the gain a saturating pair has at `x`.
#[inline]
fn sat_gain(x: f32) -> f32 {
    let x2 = x * x;
    if x2 < 1e-4 { 1.0 - x2 / 3.0 } else { x.tanh() / x }
}

impl TransistorLadder {
    pub fn new(low_cut_hz: f32) -> Self {
        Self { low_cut_hz, s: [0.0; 4], y: [0.0; 4], input: 0.0, h: 0.0 }
    }
    pub fn reset(&mut self) {
        *self = Self::new(self.low_cut_hz);
    }

    /// `feedback` is the loop gain: 0 none, `OSCILLATES_AT` the edge of oscillation. The passband falls to
    /// 1/(1 + feedback), as in the circuit: nothing here gives the bass back.
    #[inline]
    pub fn process(&mut self, x: f32, cutoff_hz: f32, feedback: f32, sample_rate: f32) -> f32 {
        let k = feedback;
        let w = (PI / sample_rate) * self.low_cut_hz;
        let fc = cutoff_hz.clamp(5.0, sample_rate * 0.45);
        let g = (PI * fc * self.tuning(fc, k, sample_rate) / sample_rate).min(1.47).tan();

        let t: [f32; 4] = std::array::from_fn(|i| sat_gain(self.y[i]));
        // y4 = a*(tanh of the input pair) + b, by running the four one-pole solutions together
        let (mut a, mut b) = (1.0f32, 0.0f32);
        for i in 0..4 {
            let d = 1.0 / (1.0 + g * t[i]);
            let drive = if i == 0 { g } else { g * t[i - 1] };
            a *= drive * d;
            b = (self.s[i] + drive * b) * d;
        }
        // the feedback's high-pass: c * (y4 - h)
        let c = 1.0 / (1.0 + w);
        let t_in = sat_gain(self.input);
        let y4 = (a * t_in * (x + k * c * self.h) + b) / (1.0 + a * t_in * k * c);
        let hp = c * (y4 - self.h);
        self.h += 2.0 * w * hp;
        self.input = x - k * hp;
        let mut from = t_in * self.input;
        for i in 0..4 {
            let y = (self.s[i] + g * from) / (1.0 + g * t[i]);
            self.s[i] += 2.0 * g * (from - t[i] * y);
            self.y[i] = y;
            from = t[i] * y;
        }
        y4
    }

    /// Keeps the resonance at the cutoff, within about 10 cents where it oscillates. Two things would move it: the
    /// feedback's high-pass turns the phase, which pulls it sharp; and transistors that saturate are slower, which
    /// pulls an oscillating filter flat, by 55 cents at a feedback of 5. Taking the tanh from the previous sample
    /// has the opposite effect as the cutoff nears the sample rate. The last two are fitted (`examples/filter_osc.rs`).
    #[inline]
    fn tuning(&self, fc: f32, k: f32, sample_rate: f32) -> f32 {
        let lead = (self.low_cut_hz / fc).min(1.0) * (k / OSCILLATES_AT).min(1.0);
        let slow = (0.0345 - 0.565 * fc / sample_rate).max(-0.016) * (k - OSCILLATES_AT * (1.0 + lead)).clamp(0.0, 1.0);
        (1.0 + slow) / (FRAC_PI_4 + 0.25 * lead).tan()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    const SR: f32 = 96000.0;

    /// Level of a small sine after the filter, relative to its level before.
    fn gain_db(hz: f32, cutoff: f32, feedback: f32) -> f32 {
        let mut f = TransistorLadder::new(12.0);
        let (mut re, mut im) = (0.0, 0.0);
        let n = (SR / hz).round() as usize * (hz / 20.0).ceil() as usize;
        for i in 0..n + 48000 {
            let a = TAU * (hz as f64 * i as f64 / SR as f64).fract() as f32;
            let y = f.process(0.01 * a.sin(), cutoff, feedback, SR);
            if i >= 48000 { (re, im) = (re + y * a.sin(), im + y * a.cos()) }
        }
        20.0 * (2.0 * (re * re + im * im).sqrt() / n as f32 / 0.01).log10()
    }

    #[test]
    fn falls_24_db_per_octave() {
        assert!(gain_db(50.0, 1000.0, 0.0).abs() < 0.3);
        let slope = gain_db(6000.0, 500.0, 0.0) - gain_db(3000.0, 500.0, 0.0);
        assert!((-26.0..-23.0).contains(&slope), "{slope}");
    }

    #[test]
    fn resonance_takes_the_bass_away_as_the_circuit_does() {
        // 1/(1 + feedback): D'Angelo and Valimaki, equation 16
        for k in [1.0f32, 2.0, 3.0, 3.8] {
            let (got, want) = (gain_db(100.0, 4000.0, k), -20.0 * (1.0 + k).log10());
            assert!((got - want).abs() < 0.5, "feedback {k}: {got} dB, {want} wanted");
        }
    }

    /// Cents from the cutoff, and the level, of what it does by itself.
    fn oscillation(hz: f32, k: f32) -> (f32, f32) {
        let mut f = TransistorLadder::new(12.0);
        let x: Vec<f32> = (0..240000).map(|i| f.process(if (i as f32) < SR / hz / 2.0 { 0.3 } else { 0.0 }, hz, k, SR)).collect();
        let y = &x[192000..];
        let up: Vec<f32> = (1..y.len()).filter(|&i| y[i - 1] < 0.0 && y[i] >= 0.0).map(|i| i as f32 - y[i] / (y[i] - y[i - 1])).collect();
        if up.len() < 3 { return (f32::NAN, 0.0) }
        let got = (up.len() - 1) as f32 * SR / (up[up.len() - 1] - up[0]);
        (1200.0 * (got / hz).log2(), y.iter().fold(0.0, |a, v| a.max(v.abs())))
    }

    #[test]
    fn oscillates_in_tune() {
        for hz in [110.0f32, 440.0, 1760.0, 5000.0, 12000.0] {
            for k in [4.6, 5.0] {
                let (cents, level) = oscillation(hz, k);
                println!("{hz} Hz, feedback {k}: {cents:.0} cents, level {level:.2}");
                assert!(level > 0.05 && cents.abs() < 10.0);
            }
        }
    }

    #[test]
    fn resonance_fades_at_the_bottom() {
        assert!(oscillation(440.0, 4.4).1 > 0.05);
        assert!(oscillation(50.0, 4.4).1 < 1e-3);
    }
}
