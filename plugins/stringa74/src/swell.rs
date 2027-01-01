//! The original's amplifier for the strings, with the transistor that makes its crescendo, and what a new key sets off in it. After the
//! circuit in its service information (1979), IC60 and TR3.
//!
//! The transistor stands between the amplifier's second input and ground, as a resistor whose size its base current sets, behind 1 uF. So the
//! gain falls towards the bass, and a swell brings the low tones in first.

use crate::voicing::amplifier;
use std::{f32::consts::TAU, sync::LazyLock};

/// What the list of parts has for it.
struct Values {
    /// The feedback resistor, the capacitor in the transistor's path, and the resistor beside the transistor.
    feedback: f32,
    farads: f32,
    beside: f32,
    /// The brass comes to the same input through a resistor.
    brass: f32,
    /// How far the amplifier chip reaches, in hertz times gain: an estimate, for its bandwidth isn't given.
    reach: f32,
    /// From the crescendo's voltage to the base: a resistor on either side of a capacitor.
    smooth_s: f32,
}
impl Values {
    /// Read once, by the first `Swell`, which isn't made while sound plays.
    fn shared() -> &'static Self {
        static VALUES: LazyLock<Values> = LazyLock::new(|| {
            let [_, preamplifier, own] = amplifier();
            let of = |name| own.part(name).number();
            let (r73, r72) = (of("R73"), of("R72"));
            Values {
                feedback: of("R65") as f32, farads: of("C67") as f32, beside: of("R145") as f32, brass: preamplifier.part("R76").number() as f32, reach: of("IC60") as f32,
                smooth_s: (r73 * r72 / (r73 + r72) * of("C74")) as f32,
            }
        });
        &VALUES
    }
}
/// That resistor with the preamplifier behind it: seen from there, R155 beside R144 adds to R76.
const BEHIND: f32 = 31e3;
/// How far its output goes, with 15 V on either side: many keys at once are cut off there.
const SWING: f32 = 13.6;
/// The crescendo's voltage at rest, and what of it is left over the transistor's base before a current flows, with how softly that begins.
const FULL: f32 = 15.6;
const BASE: f32 = 0.506;
const KNEE: f32 = 0.098;
/// The transistor's ohms where the crescendo is at its end, from how thin recorded strings are: it was chosen by hand for each unit.
const OPEN: f32 = 230.0;
/// Its capacitor, 22 uF: filled through the slider's 25k, emptied through 100 ohm.
const FILL_S: f32 = 0.569;
const EMPTY_S: f32 = 2.2e-3;
/// For how long a first key empties it, and how slowly the transistor that does so lets go.
const EMPTIES_S: f32 = 0.02;
const LETS_GO_S: f32 = 0.028;

#[derive(Clone)]
pub struct Swell {
    parts: &'static Values,
    /// The capacitor's voltage and how much longer it is being emptied.
    volts: f32,
    empties_s: f32,
    /// How far the transistor that empties it has let go, 0 to 1.
    free: f32,
    /// The base's voltage, smoothed.
    base: f32,
    /// The transistor's path in siemens, now.
    path: f32,
    out: f32,
    /// On the capacitor in the transistor's path.
    across: f32,
}

impl Default for Swell {
    fn default() -> Self { Self { parts: Values::shared(), volts: FULL, empties_s: 0.0, free: 1.0, base: FULL, path: Self::path(FULL), out: 0.0, across: 0.0 } }
}

impl Swell {
    /// The transistor's path in siemens: as the base current rises its resistance falls.
    fn path(volts: f32) -> f32 {
        let over = (volts - BASE) / KNEE;
        KNEE * if over < 20.0 { over.exp().ln_1p() } else { over } / ((FULL - BASE) * OPEN) + 1.0 / Values::shared().beside
    }
    /// A key goes down while none was.
    pub fn start(&mut self) { self.empties_s = EMPTIES_S }
    /// Moves the crescendo on by `dt` seconds. The slider goes from 0, no swell, to 1.
    #[inline]
    pub fn swell(&mut self, slider: f32, dt: f32) {
        if self.empties_s > 0.0 {
            self.volts -= self.volts * (dt / EMPTY_S).min(1.0);
            (self.empties_s, self.free) = (self.empties_s - dt, 0.0);
        } else {
            self.free += (1.0 - self.free) * (dt / LETS_GO_S).min(1.0);
            self.volts += (FULL - self.volts) * self.free * dt / FILL_S;
        }
        let to = FULL - slider * (FULL - self.volts);
        if (to - self.base).abs() < 1e-5 { return }
        self.base += (to - self.base) * (dt / self.parts.smooth_s).min(1.0);
        self.path = Self::path(self.base);
    }
    /// The strings, and the brass, which the crescendo doesn't reach; `t` is a sample in seconds.
    #[inline]
    pub fn process(&mut self, strings: f32, brass: f32, t: f32) -> f32 {
        // at the second input: v (1/feedback + 1/BEHIND + path) = out/feedback + across path + brass/22k
        let (Values { feedback, farads, brass: from_brass, reach, .. }, g) = (self.parts, self.path);
        let all = 1.0 / (1.0 / feedback + 1.0 / BEHIND + g);
        let (from_out, from_across) = (all / feedback, all * g);
        let v = self.out * from_out + self.across * from_across + brass * all / from_brass;
        // the chip follows with one pole, exactly so for an input that stands still between two samples
        let settled = (strings - self.across * from_across - brass * all / from_brass) / from_out;
        let keeps = (-TAU * reach * from_out * t).exp();
        let before = self.out;
        self.out = (settled + (self.out - settled) * keeps).clamp(-SWING, SWING);
        // the capacitor, by the mean of both ends; what it takes on also lifts the input
        let after = v + (self.out - before) * from_out;
        let k = 0.5 * t * g / farads;
        self.across += k * (v + after - 2.0 * self.across) / (1.0 + k * (1.0 - from_across));
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Decibels for a sine of `hz`, with the crescendo's voltage held.
    fn gain(volts: f32, hz: f32, sr: f32) -> f32 {
        let mut s = Swell::default();
        (s.volts, s.base, s.path) = (volts, volts, Swell::path(volts));
        let n = (0.5 * sr) as usize;
        let (mut a, mut b) = (0.0f64, 0.0f64);
        for i in 0..2 * n {
            let w = std::f64::consts::TAU * hz as f64 * i as f64 / sr as f64;
            let y = s.process(1e-3 * w.sin() as f32, 0.0, 1.0 / sr) as f64;
            if i >= n { (a, b) = (a + y * w.sin(), b + y * w.cos()) }
        }
        20.0 * ((2.0 * (a * a + b * b).sqrt() / n as f64 / 1e-3).log10()) as f32
    }

    /// The article on the original calculates these from the drawing, transistor and all: `learn/stringa74/claims.json`.
    #[test]
    fn it_has_the_gain_of_the_drawing() {
        for sr in [88_200.0, 96_000.0, 384_000.0] {
            for (volts, hz, want) in [
                (15.6, 100.0, 32.7), (15.6, 5000.0, 49.05), (15.6, 10_000.0, 46.9), (8.0, 1000.0, 43.2), (3.0, 1000.0, 34.3), (1.0, 1000.0, 22.4), (0.6, 1000.0, 15.5),
                (0.0, 100.0, 10.9), (0.0, 2000.0, 10.9),
            ] {
                let is = gain(volts, hz, sr);
                assert!((is - want).abs() < 0.5, "{sr}, {volts} V, {hz} Hz: {is}, not {want}");
            }
        }
    }
    /// `BEHIND`
    #[test]
    fn the_preamplifier_is_as_large_as_its_parts() {
        let [_, list, _] = amplifier();
        let [r76, r155, r144] = ["R76", "R155", "R144"].map(|r| list.part(r).number());
        let is = r76 + r155 * r144 / (r155 + r144);
        assert!((is / BEHIND as f64 - 1.0).abs() < 0.005, "{is}");
    }
    #[test]
    fn the_swell_does_not_reach_the_brass() {
        // at 1 kHz, by the same circuit in complex numbers
        for (volts, want) in [(0.0, 3.091), (15.6, 3.233)] {
            let mut s = Swell { volts, base: volts, path: Swell::path(volts), ..Default::default() };
            let y = (0..20_000).map(|i| s.process(0.0, 0.01 * (TAU * 1000.0 * i as f32 / 96e3).sin(), 1.0 / 96e3)).skip(10_000).fold(0.0f32, |m, y| m.max(y.abs()));
            assert!((y / 0.01 - want).abs() < 0.03, "{volts}: {}", y / 0.01);
        }
    }
    /// Seconds after a first key, and the capacitor's volts in the drawing.
    #[test]
    fn it_fills_as_the_drawing_does() {
        for sr in [44_100.0, 192_000.0] {
            let (mut s, mut i) = (Swell::default(), 0);
            s.start();
            for (at, want) in [(0.01, 0.27), (0.05, 0.38), (0.1, 1.47), (0.2, 3.67), (0.4, 7.18), (0.9, 12.11), (2.4, 15.33)] {
                while (i as f32) < at * sr { s.swell(1.0, 1.0 / sr); i += 1 }
                assert!((s.volts - want).abs() < if want < 0.5 { 0.12 } else { 0.2 }, "{sr}, {at} s: {} V, not {want}", s.volts);
            }
        }
    }
}
