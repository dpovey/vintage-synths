//! A glowing panel and the light sensor pressed against it, for effects that are turned down by light. The panel is an electroluminescent sheet: a capacitor that
//! glows as the voltage over it swings, steeply more with more volts, and less for slow swings than for quick ones. The sensor is a photoresistor: light sets
//! charges free in it, which find each other again within some milliseconds, unless they first fall into a trap. A trap gives its charge back only slowly, so
//! after much light the sensor goes on conducting for seconds, the longer the more was caught.
//!
//! The values are fitted to a recording of one unit; `notes/comp-te62.md` says how, and how well they do with what was kept out of the fit.

use std::f64::consts::TAU;

/// Volts over the panel that count as 1.
const VOLTS: f32 = 100.0;
/// Below this many hertz the glow gets weaker.
const SLOW_HZ: f64 = 240.0;
/// How much of it is left for the slowest swings.
const STEADY: f32 = 0.0526;

/// The panel.
#[derive(Clone, Copy)]
pub struct Glow {
    keep: f32,
    was: f32,
    swing: f32,
}
impl Glow {
    pub fn new(sr: f64) -> Self {
        Self { keep: (-TAU * SLOW_HZ / sr).exp() as f32, was: 0.0, swing: 0.0 }
    }
    /// How brightly it glows with this voltage over it: with the power of 4.5.
    #[inline]
    pub fn light(&mut self, volts: f32) -> f32 {
        let v = volts * (1.0 / VOLTS);
        self.swing = self.keep * (self.swing + v - self.was);
        self.was = v;
        let v = v.abs();
        v * v * v * v.sqrt() * (self.swing.abs() + STEADY * v)
    }
    pub fn clear(&mut self) {
        (self.was, self.swing) = (0.0, 0.0);
    }
}

/// How fast light of 1 sets charges free, in microsiemens a second.
const FREED: f32 = 38_700.0;
/// How fast a free charge finds its partner, and how fast a caught one gets free, a second.
const FOUND: f32 = 37.7;
const BACK: f32 = 5.15;
/// How fast a free charge falls into a trap, for each microsiemens' worth of empty ones, and how many of those there are.
const CAUGHT: f32 = 0.186;
const TRAPS: f32 = 443.0;

/// The sensor. Charges are counted in microsiemens: what they conduct when free.
#[derive(Clone, Copy)]
pub struct Sensor {
    free: f32,
    caught: f32,
}
impl Sensor {
    /// After a long time in the dark. It doesn't conduct then.
    pub fn dark() -> Self {
        Self { free: 0.0, caught: 0.0 }
    }
    /// `seconds` on in this light, at most a quarter of a millisecond.
    #[inline]
    pub fn step(&mut self, light: f32, seconds: f32) {
        let empty = (TRAPS - self.caught).max(0.0);
        let back = self.caught * BACK;
        self.free = (self.free + seconds * (FREED * light + back)) / (1.0 + seconds * (FOUND + CAUGHT * empty));
        let into = seconds * CAUGHT * self.free;
        self.caught = (self.caught + into * TRAPS) / (1.0 + into + seconds * BACK);
        // the last of it is nothing, and slow to calculate with
        if self.free < 1e-12 { (self.free, self.caught) = (0.0, if self.caught < 1e-9 { 0.0 } else { self.caught }) }
    }
    pub fn siemens(&self) -> f32 {
        1e-6 * self.free
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;
    /// Milliseconds until `share` of what it conducted is left, in the dark, after `seconds` of `light`.
    fn forgets(light: f32, seconds: f32, share: f32) -> f32 {
        let mut s = Sensor::dark();
        for _ in 0..(SR * seconds) as usize { s.step(light, 1.0 / SR) }
        let from = s.siemens();
        (1..).find(|_| { s.step(0.0, 1.0 / SR); s.siemens() < share * from }).unwrap() as f32 * 1e3 / SR
    }
    #[test]
    fn half_goes_at_once_and_the_rest_slowly() {
        let table = [(0.05, 0.005), (0.05, 0.05), (0.05, 5.0), (0.5, 0.005), (0.5, 5.0)].map(|(light, seconds)| [0.5, 0.1, 0.01].map(|share| forgets(light, seconds, share)));
        for ms in table { println!("half after {:.0} ms, a tenth {:.0}, a hundredth {:.0}", ms[0], ms[1], ms[2]) }
        // the longer the light, the longer the first half takes, and the more stays for the tail
        assert!(table[2][0] > 2.0 * table[0][0] && table[2][1] > table[0][1]);
        assert!(table.iter().all(|ms| ms[2] > 20.0 * ms[0] && ms[2] > 500.0));
    }
    #[test]
    fn it_goes_dark_for_good_and_takes_any_light() {
        let mut s = Sensor::dark();
        for light in [1e6, 0.0, 1e9] { for _ in 0..4800 { s.step(light, 1.0 / SR); assert!(s.siemens().is_finite() && s.caught <= TRAPS * 1.001, "{}", s.caught) } }
        for _ in 0..60 * 48_000 { s.step(0.0, 1.0 / SR) }
        assert!(s.siemens() < 1e-9, "{}", s.siemens());
    }
    #[test]
    fn a_slow_swing_glows_less() {
        let glow = |hz: f64| {
            let mut g = Glow::new(96_000.0);
            (0..96_000).map(|i| g.light(50.0 * (TAU * hz * i as f64 / 96_000.0).sin() as f32)).sum::<f32>() / 96_000.0
        };
        let [low, middle, high] = [50.0, 1000.0, 10_000.0].map(glow);
        println!("at 50 Hz {:.2} of that at 1 kHz, at 10 kHz {:.2}", low / middle, high / middle);
        assert!(low < 0.4 * middle && (high / middle - 1.0).abs() < 0.1);
    }
}
