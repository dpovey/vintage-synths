//! Second-order state-variable filter, 12 dB per octave, with low-pass, band-pass and high-pass outputs. Linear and solved
//! without a delay in its loop, so its cutoff may move at audio rate. [`crate::svf`] is the same loop with diodes that hold
//! back its resonance, and gives the low-pass alone.

/// What a cutoff and a resonance come to at one sample rate, to be shared by the samples it holds for.
#[derive(Clone, Copy, Debug)]
pub struct Tuned {
    g: f32,
    k: f32,
    d: f32,
}
impl Tuned {
    /// `q`: 0.5 has no peak; the gain at the cutoff is `q`.
    #[inline]
    pub fn new(hz: f32, q: f32, sr: f32) -> Self {
        let g = (std::f32::consts::PI * (hz / sr).clamp(1e-5, 0.45)).tan();
        let k = 1.0 / q;
        Self { g, k, d: 1.0 / (1.0 + g * (g + k)) }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Svf([f32; 2]);

#[derive(Clone, Copy, Debug)]
pub struct SvfOut {
    pub low: f32,
    pub band: f32,
    pub high: f32,
}

impl Svf {
    #[inline]
    pub fn next(&mut self, x: f32, t: &Tuned) -> SvfOut {
        let [a, b] = self.0;
        let high = (x - (t.g + t.k) * a - b) * t.d;
        let band = a + t.g * high;
        let low = b + t.g * band;
        self.0 = [band + t.g * high, low + t.g * band];
        SvfOut { low, band, high }
    }
    pub fn reset(&mut self) {
        self.0 = [0.0; 2];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 96000.0;

    /// The outputs' levels for a sine, in decibels.
    fn db(hz: f32, q: f32) -> [f32; 3] {
        let (mut f, t) = (Svf::default(), Tuned::new(1000.0, q, SR));
        let mut top = [0.0f32; 3];
        for i in 0..96000 {
            let o = f.next((std::f64::consts::TAU * hz as f64 * i as f64 / SR as f64).sin() as f32, &t);
            if i > 48000 { for (t, v) in top.iter_mut().zip([o.low, o.band, o.high]) { *t = t.max(v.abs()) } }
        }
        top.map(|t| 20.0 * t.log10())
    }

    #[test]
    fn falls_12_db_an_octave_and_peaks_by_q_at_the_cutoff() {
        let (far, further) = (db(3000.0, 0.7), db(6000.0, 0.7));
        assert!((far[0] - further[0] - 12.0).abs() < 1.0, "low {far:?} {further:?}");
        let (far, further) = (db(125.0, 0.7), db(62.5, 0.7));
        assert!((far[2] - further[2] - 12.0).abs() < 0.3, "high {far:?} {further:?}");
        for q in [0.5f32, 1.6, 5.0] {
            let at = db(1000.0, q);
            for i in [0, 2] { assert!((at[i] - 20.0 * q.log10()).abs() < 0.1, "q {q}: {at:?}") }
        }
        assert!(db(60.0, 5.0)[0].abs() < 0.1 && db(12000.0, 0.5)[2].abs() < 0.2);
    }

    #[test]
    fn stays_put_while_its_cutoff_is_thrown_about() {
        let mut f = Svf::default();
        let mut n = crate::Noise::new(3);
        let top = (0..200_000).map(|i| {
            let t = Tuned::new(if i % 7 < 3 { 30.0 } else { 20000.0 }, 5.0, SR);
            f.next(n.next(), &t).low.abs()
        }).fold(0.0, f32::max);
        assert!(top < 20.0, "{top}");
    }
}
