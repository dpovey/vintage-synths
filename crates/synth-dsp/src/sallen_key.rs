//! Two poles with a feedback path into the first capacitor (Sallen and Key's circuit), as a low-pass or a high-pass, both of
//! which can oscillate. Two builds of it that differ in where their diodes sit:
//!
//! - `early`: the stages load each other and the diodes limit the amplifier that everything passes through, so a loud signal
//!   is bent at every frequency, and unevenly above and below zero.
//! - `late`: a buffer between the stages, and diodes in the feedback only, so mostly what is near the cutoff is bent.
//!
//! The low-pass falls by 12 dB per octave. The high-pass falls by only 6, because its signal enters at the second capacitor.
//! Trapezoidal integrators; the loop, bend included, is solved in each sample, so high resonance stays in tune. Run it
//! oversampled.

#[derive(Clone)]
pub struct SallenKey {
    /// How much the second stage loads the first: 1 without a buffer.
    load: f32,
    /// The diodes are in the amplifier rather than in the feedback.
    through: bool,
    /// Where the diodes' bend is centred, in units of their limit.
    skew: f32,
    /// The feedback at `resonance` 1.
    most: f32,
    /// What the capacitors hold.
    s: [f32; 2],
    y: f32,
}

/// Slope left of the early build's amplifier when its diodes conduct: 1 over its gain of 58, less what they still give.
const LEFT: f32 = 0.004;

/// The diodes' curve and its slope: 1 around zero, then a limit near 1.
#[inline]
fn bend(x: f32) -> (f32, f32) {
    let q = 1.0 / (1.0 + x * x).sqrt();
    ((1.0 - LEFT) * x * q + LEFT * x, (1.0 - LEFT) * q * q * q + LEFT)
}

impl SallenKey {
    pub fn early() -> Self {
        Self { load: 1.0, through: true, skew: 0.25, most: 3.25, s: [0.0; 2], y: 0.0 }
    }
    pub fn late() -> Self {
        Self { load: 0.0, through: false, skew: 0.0, most: 2.2, s: [0.0; 2], y: 0.0 }
    }
    /// The same with another most of the feedback and another unevenness of the diodes. `late` needs a feedback under 4, `early` one under 5.
    pub fn with(self, most: f32, skew: f32) -> Self {
        Self { most, skew, ..self }
    }
    pub fn reset(&mut self) {
        (self.s, self.y) = ([0.0; 2], 0.0);
    }
    /// The resonance from which it oscillates on its own.
    pub fn onset(&self) -> f32 {
        (2.0 + self.load) / self.most
    }
    #[inline]
    fn diodes(&self, y: f32) -> (f32, f32) {
        if self.skew == 0.0 { return bend(y) }
        let (at, slope) = bend(self.skew);
        let (v, d) = bend(y + self.skew);
        ((v - at) / slope, d / slope)
    }

    /// `resonance` 0..1. Signals around 1 reach the diodes.
    #[inline]
    pub fn low(&mut self, x: f32, cutoff_hz: f32, resonance: f32, sample_rate: f32) -> f32 {
        self.process(x, 0.0, cutoff_hz, resonance, sample_rate)
    }
    #[inline]
    pub fn high(&mut self, x: f32, cutoff_hz: f32, resonance: f32, sample_rate: f32) -> f32 {
        self.process(0.0, x, cutoff_hz, resonance, sample_rate)
    }

    /// The signal goes in at the first resistor (`low`) or under the second capacitor (`high`).
    #[inline]
    fn process(&mut self, low: f32, high: f32, cutoff_hz: f32, resonance: f32, sample_rate: f32) -> f32 {
        let g = (std::f32::consts::PI * (cutoff_hz / sample_rate).clamp(1e-5, 0.45)).tan();
        let k = resonance.clamp(0.0, 1.0) * self.most;
        // with y after the second capacitor and v before it: v = ((1 + g) y - under) / g, and v = first capacitor + k diodes(y)
        let under = high + self.s[1];
        let a = 1.0 + g * (1.0 + self.load);
        let slope = a * (1.0 + g) - g * g * self.load;
        let rest = a * under + g * (self.s[0] + g * low);
        // the slope stays above 0 for any feedback below 4, so there is one root and Newton's steps find it
        let mut y = self.y;
        for _ in 0..8 {
            let (f, d) = self.diodes(y);
            let step = (slope * y - g * k * f - rest) / (slope - g * k * d);
            y -= step;
            if step.abs() < 1e-6 * (1.0 + y.abs()) { break }
        }
        let bent = self.diodes(y).0;
        let v = ((1.0 + g) * y - under) / g;
        self.s[0] += 2.0 * g * (low - v - self.load * (v - y));
        self.s[1] += 2.0 * g * (v - y);
        self.y = y;
        if !(self.s[0] + self.s[1] + y).is_finite() {
            self.reset();
            return 0.0;
        }
        if self.through { bent } else { y }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    const SR: f32 = 96000.0;
    type Pass = fn(&mut SallenKey, f32, f32, f32, f32) -> f32;
    const BUILDS: [fn() -> SallenKey; 2] = [SallenKey::early, SallenKey::late];

    /// Level of `hz` in what comes out of a sine of `amp`, over `amp`; and of its second and third harmonics.
    fn through(make: fn() -> SallenKey, pass: Pass, hz: f32, amp: f32, res: f32) -> [f32; 3] {
        let mut f = make();
        let n = SR as usize / 2;
        let x = |i: usize| amp * (TAU * hz * i as f32 / SR).sin();
        for i in 0..n { pass(&mut f, x(i), 1000.0, res, SR); }
        let y: Vec<f32> = (n..2 * n).map(|i| pass(&mut f, x(i), 1000.0, res, SR)).collect();
        [1.0, 2.0, 3.0].map(|h| {
            let (re, im) = y.iter().enumerate().fold((0.0f64, 0.0f64), |(re, im), (i, v)| {
                let a = std::f64::consts::TAU * (hz * h) as f64 * i as f64 / SR as f64;
                (re + *v as f64 * a.cos(), im + *v as f64 * a.sin())
            });
            (re.hypot(im) * 2.0 / n as f64) as f32 / amp
        })
    }

    #[test]
    fn small_signals_get_the_circuits_response() {
        for make in BUILDS {
            let b = make();
            for res in [0.0, 0.5, 0.8] {
                for hz in [100.0f32, 500.0, 1000.0, 2000.0, 8000.0] {
                    // s = j w with the frequency warped as the integrators do
                    let w = (TAU * hz / SR / 2.0).tan() / (TAU * 1000.0 / SR / 2.0).tan();
                    let damp = 2.0 + b.load - res * b.most;
                    let under = (1.0 - w * w).hypot(damp * w);
                    let low = through(make, SallenKey::low, hz, 0.001, res)[0];
                    assert!((low * under - 1.0).abs() < 0.02, "low-pass {hz} Hz at {res}: {low} for {}", 1.0 / under);
                    let high = through(make, SallenKey::high, hz, 0.001, res)[0];
                    let want = (w * w).hypot((1.0 + b.load) * w) / under;
                    assert!((high / want - 1.0).abs() < 0.02, "high-pass {hz} Hz at {res}: {high} for {want}");
                }
            }
        }
    }

    #[test]
    fn oscillates_in_tune_above_its_onset_and_not_below() {
        for make in BUILDS {
            for pass in [SallenKey::low as Pass, SallenKey::high] {
                let run = |res: f32, hz: f32| {
                    let mut f = make();
                    let mut last = 0.0;
                    pass(&mut f, 0.01, hz, res, SR);
                    for _ in 0..3 * SR as usize { pass(&mut f, 0.0, hz, res, SR); }
                    let (mut ups, mut top, mut mean) = (0, 0.0f32, 0.0f32);
                    let y: Vec<f32> = (0..SR as usize).map(|_| pass(&mut f, 0.0, hz, res, SR)).collect();
                    for v in &y { mean += v / SR }
                    for v in y {
                        let v = v - mean;
                        if last <= 0.0 && v > 0.0 { ups += 1 }
                        last = v;
                        top = top.max(v.abs());
                    }
                    (ups as f32, top)
                };
                let on = make().onset();
                assert!(run(on - 0.03, 500.0).1 < 1e-3);
                for hz in [100.0, 500.0, 3000.0, 9000.0] {
                    // well past the onset the diodes pull it a little flat, as they do in any oscillator they limit
                    let (got, top) = run(1.0, hz);
                    assert!((got / hz - 1.0).abs() < 0.06, "{got} Hz for {hz}");
                    assert!((0.2..3.0).contains(&top), "{top} at {hz} Hz");
                }
            }
        }
    }

    #[test]
    fn the_early_one_bends_loud_lows_and_the_late_one_does_not() {
        let [first, second, third] = through(BUILDS[0], SallenKey::low, 100.0, 2.0, 0.3);
        assert!(first < 0.7 && third > 0.05 && second > 0.005, "{first} {second} {third}");
        let [first, second, third] = through(BUILDS[1], SallenKey::low, 100.0, 2.0, 0.3);
        assert!(first > 0.95 && third < 0.03 && second < 1e-3, "{first} {second} {third}");
    }

    #[test]
    fn stays_bounded_whatever_it_is_given() {
        for make in BUILDS {
            for pass in [SallenKey::low as Pass, SallenKey::high] {
                let (mut f, mut noise) = (make(), crate::Noise::new(7));
                for i in 0..200_000 {
                    let loud = if i % 5000 < 100 { 1000.0 } else { 3.0 };
                    let y = pass(&mut f, loud * noise.next(), 20.0 * (10.0 * noise.next().abs()).exp2(), noise.next().abs(), SR);
                    assert!(y.abs() < 5000.0, "{y}");
                }
                for _ in 0..200_000 { pass(&mut f, 0.0, 1000.0, 0.3, SR); }
                assert!(pass(&mut f, 0.0, 1000.0, 0.3, SR).abs() < 1e-3);
                assert_eq!(pass(&mut f, f32::NAN, 1000.0, 0.3, SR), 0.0);
                assert!(pass(&mut f, 0.0, 1000.0, 0.3, SR).is_finite(), "recovers");
            }
        }
    }
}
