//! What a sample-and-hold is made of, by its parts: a clock from one op-amp, whose capacitor charges slowly one way and fast the other, and a capacitor that a
//! switch joins to a voltage while the clock is up. `sample_hold` is the ideal one.

use crate::follower::Diode;

#[derive(Clone, Copy, Debug)]
pub struct Parts {
    pub farads: f32,
    /// The way up goes by this and the diode, beside the slow way.
    pub quick: f32,
    pub diode: Diode,
    /// The op-amp's output, up or down.
    pub rail: f32,
    /// What part of it says where the clock turns.
    pub turns: f32,
}

/// The clock. It is up for a moment, whatever its speed, and down for the rest.
#[derive(Clone)]
pub struct Clock {
    parts: Parts,
    volts: f32,
    up: bool,
}
impl Clock {
    /// It has just come down.
    pub fn new(parts: Parts) -> Self {
        Self { parts, volts: parts.rail * parts.turns, up: false }
    }
    /// How long it is down with the slow way at `ohms`.
    pub fn down_s(&self, ohms: f32) -> f32 {
        ohms * self.parts.farads * ((1.0 + self.parts.turns) / (1.0 - self.parts.turns)).ln()
    }
    /// One step. `told`: something else says when to go up; otherwise it goes by itself. Gives which part of the step the clock was up.
    #[inline]
    pub fn next(&mut self, ohms: f32, told: Option<bool>, seconds: f32) -> f32 {
        let p = &self.parts;
        let turn = p.rail * p.turns;
        if !self.up {
            let before = self.volts;
            self.volts += (-p.rail - self.volts) * (1.0 - (-seconds / (ohms * p.farads)).exp());
            match told {
                Some(true) => { (self.volts, self.up) = (-turn, true); 1.0 }
                Some(false) => { self.volts = self.volts.max(-turn); 0.0 }
                None if self.volts <= -turn => {
                    self.up = true;
                    let left = ((-turn - self.volts) / (before - self.volts).max(1e-9)).clamp(0.0, 1.0);
                    self.volts = -turn + left * seconds * self.rising(-turn, ohms);
                    left
                }
                None => 0.0,
            }
        } else {
            // as fast as in the middle of the step
            let half = 0.5 * seconds * self.rising(self.volts, ohms);
            let rise = seconds * self.rising(self.volts + half, ohms);
            let left = (turn - self.volts) / rise;
            if left <= 1.0 {
                (self.volts, self.up) = (turn, false);
                left.max(0.0)
            } else {
                self.volts += rise;
                1.0
            }
        }
    }
    /// Volts a second on the way up.
    fn rising(&self, volts: f32, ohms: f32) -> f32 {
        let p = &self.parts;
        let over = p.rail - volts;
        let mut amperes = over / p.quick;
        for _ in 0..3 { amperes = ((over - p.diode.volts(amperes)) / p.quick).max(0.0) }
        (amperes + over / ohms) / p.farads
    }
    pub fn clear(&mut self) {
        *self = Self::new(self.parts);
    }
}

/// A capacitor behind a switch.
#[derive(Clone, Default)]
pub struct Held {
    volts: f32,
}
impl Held {
    /// The switch is on for `seconds`; `lag_s`: its resistance times the capacitor.
    #[inline]
    pub fn next(&mut self, volts: f32, seconds: f32, lag_s: f32) -> f32 {
        if seconds > 0.0 { self.volts += (volts - self.volts) * (1.0 - (-seconds / lag_s).exp()) }
        self.volts
    }
    pub fn clear(&mut self) {
        self.volts = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARTS: Parts = Parts { farads: 150e-9, quick: 3.3e3, diode: Diode(2.52e-9, 0.0453), rail: 8.0, turns: 47.0 / 69.0 };

    /// How long it is up, and from one time to the next.
    fn times(ohms: f32, rate: f32) -> (f64, f64) {
        let mut c = Clock::new(PARTS);
        let (mut up, mut starts, mut last) = (0.0, vec![], 0.0);
        for i in 0..(4.0 * rate) as usize {
            let x = c.next(ohms, None, 1.0 / rate);
            if x > 0.0 && last == 0.0 { starts.push((i as f64 + 1.0 - x as f64) / rate as f64) }
            up += x as f64 / rate as f64;
            last = x;
        }
        let n = starts.len() - 1;
        (up / starts.len() as f64, (starts[n] - starts[0]) / n as f64)
    }
    #[test]
    fn it_keeps_time_at_any_rate() {
        for ohms in [330e3, 2.33e6] {
            let fine = times(ohms, 1e6);
            // the way down, and nearly a millisecond up
            assert!((fine.1 - fine.0 - Clock::new(PARTS).down_s(ohms) as f64).abs() < 2e-4 * fine.1, "{fine:?}");
            assert!((0.90e-3..0.97e-3).contains(&fine.0), "{fine:?}");
            for rate in [44_100.0, 48_000.0, 192_000.0] {
                let t = times(ohms, rate);
                assert!((t.1 / fine.1 - 1.0).abs() < 1e-3 && (t.0 / fine.0 - 1.0).abs() < 0.02, "{ohms} at {rate}: {t:?}, not {fine:?}");
            }
        }
    }
    #[test]
    fn it_goes_when_told() {
        let mut c = Clock::new(PARTS);
        let ups: Vec<usize> = (0..48_000).filter(|i| c.next(330e3, Some(i % 12_000 == 100), 1.0 / 48_000.0) == 1.0).collect();
        assert!([100, 12_100, 24_100, 36_100].iter().all(|i| ups.contains(i) && !ups.contains(&(i - 1))) && !ups.contains(&5_000), "{ups:?}");
    }
    #[test]
    fn it_holds_what_it_got_to() {
        let mut h = Held::default();
        assert!((h.next(1.0, 1e-3, 1e-3) - (1.0 - (-1f32).exp())).abs() < 1e-6);
        let v = h.volts;
        assert_eq!(h.next(-5.0, 0.0, 1e-3), v);
    }
}
