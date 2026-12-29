//! One oscillator core with saw, pulse and divided-down sub outputs, all locked to one phase as in the hardware.
//! Steps are smoothed with a two-sample polynomial (PolyBLEP) to keep aliasing down; run it oversampled.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sub {
    /// Square, one octave down.
    Oct1,
    /// Square, two octaves down.
    Oct2,
    /// 25 % pulse, two octaves down.
    Oct2Pulse,
}
impl crate::value::Position for Sub {
    const ALL: &'static [Self] = &[Self::Oct1, Self::Oct2, Self::Oct2Pulse];
}

#[derive(Clone, Default)]
pub struct Osc {
    phase: f32,
    /// Which of four main cycles we are in: the divider the sub outputs come from.
    cycle: u8,
}

#[derive(Clone, Copy, Default)]
pub struct OscOut {
    pub saw: f32,
    pub pulse: f32,
    pub sub: f32,
    /// When a cycle started during the sample: how long before the sample's end, 0..1.
    pub wrap: Option<f32>,
}

#[inline]
fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

/// Pulse high for `width` of the cycle, with its mean removed (the hardware's outputs are AC coupled).
#[inline]
fn pulse(phase: f32, dt: f32, width: f32) -> f32 {
    let mut fall = phase - width;
    if fall < 0.0 {
        fall += 1.0;
    }
    let raw = if phase < width { 1.0 } else { -1.0 };
    raw + blep(phase, dt) - blep(fall, dt) - (2.0 * width - 1.0)
}

impl Osc {
    /// Starts part of the way through a cycle, 0..1.
    pub fn at_phase(phase: f32) -> Self {
        Self { phase, cycle: 0 }
    }
    /// `next`, and where in its cycle the sample is, 0..1, for a wave to be shaped from.
    #[inline]
    pub fn next_with_phase(&mut self, dt: f32, width: f32, sub: Sub) -> (OscOut, f32) {
        let phase = self.phase;
        (self.next(dt, width, sub), phase)
    }
    /// `dt`: frequency over sample rate. `width`: pulse width, 0.05 to 0.95.
    #[inline]
    pub fn next(&mut self, dt: f32, width: f32, sub: Sub) -> OscOut {
        let dt = dt.clamp(1e-7, 0.45);
        let p = self.phase;
        let saw = 2.0 * p - 1.0 - blep(p, dt);
        let sq = pulse(p, dt, width);
        let sub = match sub {
            Sub::Oct1 => pulse(((self.cycle & 1) as f32 + p) * 0.5, dt * 0.5, 0.5),
            Sub::Oct2 => pulse((self.cycle as f32 + p) * 0.25, dt * 0.25, 0.5),
            Sub::Oct2Pulse => pulse((self.cycle as f32 + p) * 0.25, dt * 0.25, 0.25),
        };
        self.phase += dt;
        let mut wrap = None;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            self.cycle = (self.cycle + 1) & 3;
            wrap = Some(self.phase / dt);
        }
        OscOut { saw, pulse: sq, sub, wrap }
    }
}

/// The number the clock is divided by for A 440.
const A4_DIVISOR: f32 = 4305.0;
/// The pitch of a note on an oscillator that divides one clock by whole numbers.
pub fn divided_hz(note: f32) -> f32 {
    440.0 * A4_DIVISOR / (440.0 * A4_DIVISOR / crate::note_hz(note)).round().max(1.0)
}
