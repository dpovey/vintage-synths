//! Sample and hold: takes any signal's level when told to and keeps it, then smooths the steps by a lag.

#[derive(Clone, Default)]
pub struct SampleHold {
    held: f32,
    out: f32,
}

impl SampleHold {
    /// `lag_s`: the time constant of the way to a new level; 0 for a step.
    #[inline]
    pub fn next(&mut self, x: f32, sample: bool, lag_s: f32, sample_rate: f32) -> f32 {
        if sample { self.held = x }
        self.out += (self.held - self.out) * if lag_s * sample_rate < 0.1 { 1.0 } else { 1.0 - (-1.0 / (lag_s * sample_rate)).exp() };
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_until_told_and_lags() {
        let mut s = SampleHold::default();
        assert_eq!(s.next(0.7, true, 0.0, 48000.0), 0.7);
        for x in [0.1, -3.0, 9.0] { assert_eq!(s.next(x, false, 0.0, 48000.0), 0.7) }
        s.next(-0.3, true, 0.01, 48000.0);
        for _ in 1..480 { s.next(5.0, false, 0.01, 48000.0); }
        let left = s.next(5.0, false, 0.01, 48000.0) + 0.3;
        assert!((left - (-1.0f32).exp()).abs() < 0.01, "{left} left after one time constant");
    }
}
