//! Two low-pass filters: a plain second-order one, and a four-pole one that can oscillate.

/// Second-order low-pass (bilinear), transposed direct form II.
#[derive(Clone, Copy)]
pub struct LowPass {
    b0: f32,
    a1: f32,
    a2: f32,
    z: [f32; 2],
}
impl LowPass {
    pub fn new(hz: f32, q: f32, sr: f32) -> Self {
        let w = std::f32::consts::TAU * hz.min(0.45 * sr) / sr;
        let alpha = w.sin() / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self { b0: 0.5 * (1.0 - w.cos()) / a0, a1: -2.0 * w.cos() / a0, a2: (1.0 - alpha) / a0, z: [0.0; 2] }
    }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z[0];
        self.z[0] = 2.0 * self.b0 * x - self.a1 * y + self.z[1];
        self.z[1] = self.b0 * x - self.a2 * y;
        y
    }
    pub fn reset(&mut self) {
        self.z = [0.0; 2];
    }
}

/// Four-pole low-pass made of four OTA stages in a feedback loop, the topology of the 1980s polysynth filter chips.
/// Trapezoidal integrators solved without a delay in the loop; each stage's tanh is applied as a gain taken from the
/// previous sample, so the loop has a closed form. Run it oversampled.
#[derive(Clone)]
pub struct OtaLadder {
    /// How much of the bass that resonance removes is given back at the input: 0 none, 1 all.
    bass_return: f32,
    s: [f32; 4],
    y: [f32; 4],
    u: f32,
}

impl Default for OtaLadder {
    fn default() -> Self {
        Self { bass_return: 0.35, s: [0.0; 4], y: [0.0; 4], u: 0.0 }
    }
}

/// tanh(x)/x: the gain a saturating stage has at input `x`.
#[inline]
pub(crate) fn sat_gain(x: f32) -> f32 {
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
    pub fn new(bass_return: f32) -> Self {
        Self { bass_return, ..Self::default() }
    }
    pub fn reset(&mut self) {
        *self = Self::new(self.bass_return);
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
        let x = x * (1.0 + self.bass_return * k);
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
