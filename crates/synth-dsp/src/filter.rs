//! Four-pole low-pass made of four OTA stages in a feedback loop, the topology of the 1980s polysynth filter chips.
//! Trapezoidal integrators solved without a delay in the loop; each stage's tanh is applied as a gain taken from the
//! previous sample, so the loop has a closed form. Run it oversampled.

#[derive(Clone, Default)]
pub struct OtaLadder {
    s: [f32; 4],
    y: [f32; 4],
    u: f32,
}

/// tanh(x)/x: the gain a saturating stage has at input `x`.
#[inline]
fn sat_gain(x: f32) -> f32 {
    let x2 = x * x;
    if x2 < 1e-4 { 1.0 - x2 / 3.0 } else { x.tanh() / x }
}

/// Feedback at which the loop oscillates on its own is 4; the top of the resonance control goes a little past it.
pub const MAX_FEEDBACK: f32 = 4.4;

/// Level into each stage's tanh. Low, so that the stages stay nearly linear when the filter oscillates: a stage that
/// saturates slows down, which would pull the oscillation flat.
const STAGE_DRIVE: f32 = 0.22;
/// Level into the feedback's tanh, which is what limits the oscillation.
const FEEDBACK_DRIVE: f32 = 1.8;

impl OtaLadder {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// `resonance` 0..1; self-oscillates above about 0.91.
    #[inline]
    pub fn process(&mut self, x: f32, cutoff_hz: f32, resonance: f32, sample_rate: f32) -> f32 {
        let fc = cutoff_hz.clamp(5.0, sample_rate * 0.45);
        let g = (std::f32::consts::PI * fc / sample_rate).tan();
        let k = resonance * MAX_FEEDBACK;
        // y4 = a*u + b, by running the four one-pole solutions together
        let (mut a, mut b) = (1.0f32, 0.0f32);
        let mut gs = [0.0f32; 4];
        let mut prev = self.u;
        for i in 0..4 {
            let gi = g * sat_gain(STAGE_DRIVE * (prev - self.y[i]));
            let d = 1.0 / (1.0 + gi);
            a *= gi * d;
            b = (self.s[i] + gi * b) * d;
            gs[i] = gi;
            prev = self.y[i];
        }
        let kf = k * sat_gain(FEEDBACK_DRIVE * self.y[3]);
        // Part of the level resonance takes out of the bass is given back at the input.
        let x = x * (1.0 + 0.35 * k);
        let y4 = (a * x + b) / (1.0 + a * kf);
        self.u = x - kf * y4;
        let mut inp = self.u;
        for i in 0..4 {
            let y = (self.s[i] + gs[i] * inp) / (1.0 + gs[i]);
            self.s[i] += 2.0 * gs[i] * (inp - y);
            self.y[i] = y;
            inp = y;
        }
        y4
    }
}
