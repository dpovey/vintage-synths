//! What a sound passes behind the converter: the voice cards' and the filter chips' poles, at twice the host's rate.

use crate::sounds::{Fade, Filter};
use std::f32::consts::PI;
use synth_dsp::stairs::Stairs;

/// Two poles of a voice card, as the resistors and capacitors have them.
#[derive(Clone, Copy, Default)]
struct Pair {
    b: [f32; 2],
    a: [f32; 2],
    z: [f32; 2],
}
impl Pair {
    /// Two resistors in a row, a capacitor back from the output and one to ground. The poles are the circuit's own, and the zero makes it as loud as
    /// the circuit at rest and at its corner (M. Vicanek, "Matched second order digital filters", 2016): bent like a tangent, it would be 1 dB off at 8 kHz.
    fn new(r: [f32; 2], back: f32, ground: f32, sr: f32) -> Self {
        let square = r[0] * r[1] * back * ground;
        let (w, q) = ((1.0 / (square.sqrt() * sr)).min(3.0), square.sqrt() / (ground * (r[0] + r[1])));
        let d = 0.5 / q;
        let turn = if d < 1.0 { ((1.0 - d * d).sqrt() * w).cos() } else { ((d * d - 1.0).sqrt() * w).cosh() };
        let a = [-2.0 * (-d * w).exp() * turn, (-2.0 * d * w).exp()];
        let high = (0.5 * w).sin().powi(2);
        let low = 1.0 - high;
        let (rest, top) = ((1.0 + a[0] + a[1]).powi(2), (1.0 - a[0] + a[1]).powi(2));
        let corner = (rest * low + top * high - 16.0 * a[1] * low * high) * q * q;
        let b = 0.5 * (rest.sqrt() + ((corner - rest * low) / high).max(0.0).sqrt());
        Self { b: [b, rest.sqrt() - b], a, z: [0.0; 2] }
    }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z = [self.b[1] * x - self.a[0] * y + self.z[1], -self.a[1] * y];
        y
    }
}

/// One pole, solved for the sample it is at, so that it can move while it sounds.
#[derive(Clone, Copy, Default)]
struct Pole(f32);
impl Pole {
    /// How far it follows in half a sample, for a corner at `hz`. It is as loud as the circuit at its corner, or at 12 kHz if that is lower: fitted at a corner
    /// that stands far above what can be heard, four in a row would be 2 dB too bright at 16 kHz.
    fn at(hz: f32, sr: f32) -> f32 {
        let fit = hz.min(12_000.0);
        let g = (PI * fit / sr).tan() * hz / fit;
        g / (1.0 + g)
    }
    #[inline]
    fn next(&mut self, x: f32, k: f32) -> f32 {
        let v = (x - self.0) * k;
        let y = v + self.0;
        self.0 = y + v;
        y
    }
}

/// The capacitor that opens a filter or an amplifier: charged within the pulse's length, then empty again with this time constant.
const RISE_S: f32 = 0.001;
const PULSE_S: f32 = 0.005_6;
const FALL_S: f32 = 0.1;
/// Machine 2's hi-hat closes by itself with this time constant, and is shut when so much of the voltage is left.
const SLOW_S: f32 = 1.0;
const SHUT: f32 = 0.119;
/// The least and the most that HIHAT DECAY gives.
pub const HAT_S: [f32; 2] = [0.01, 0.1];
/// Machine 2's output stage.
const OUT_HZ: f32 = 15_900.0;
/// How long a moving corner stays. The circuit's glides; the sounds that go through it were made and passed by ear with these steps, and the first keeps
/// it shut while a beater's click begins, which would otherwise be 3 dB louder.
const HOLD_S: f32 = 0.0005;

#[derive(Clone)]
pub struct Circuit {
    sr: f32,
    filter: Filter,
    fade: Fade,
    /// The output stage is machine 2's.
    out: Option<f32>,
    card: [Pair; 3],
    poles: [Pole; 5],
    k: f32,
    /// Samples until a stroke gets here, for the steps come that much late; samples since, and how full the capacitor is.
    late: u32,
    since: u32,
    /// Samples for which a moving corner stays.
    hold: u32,
    charge: f32,
    rise: f32,
    fall: f32,
}
impl Circuit {
    pub fn new(filter: Filter, fade: Fade, second: bool, sr: f32) -> Self {
        let pairs = |r: [[f32; 2]; 3]| [Pair::new(r[0], 10e-9, 4.7e-9, sr), Pair::new(r[1], 10e-9, 560e-12, sr), Pair::new(r[2], 47e-9, 200e-12, sr)];
        let card = match filter {
            Filter::Dark => pairs([[6.8e3, 6.2e3], [9.1e3, 9.1e3], [5.1e3, 5.1e3]]),
            _ => pairs([[4.7e3; 2], [5.6e3; 2], [3.3e3; 2]]),
        };
        let k = match filter {
            Filter::Pole(hz) => Pole::at(hz, sr),
            Filter::Sweep(rest, _) => Pole::at(rest, sr),
            _ => 0.0,
        };
        let falls = if fade == Fade::None { FALL_S } else { SLOW_S };
        Self {
            sr, filter, fade, card, out: second.then(|| Pole::at(OUT_HZ, sr)), poles: [Pole::default(); 5], k, late: 0, since: u32::MAX, hold: (HOLD_S * sr).round() as u32, charge: 0.0,
            rise: 1.0 - (-1.0 / (RISE_S * sr)).exp(), fall: (-1.0 / (falls * sr)).exp(),
        }
    }
    pub fn strike(&mut self) {
        self.late = Stairs::DELAY as u32 + 1;
    }
    fn open(&mut self) {
        self.since = 0;
        // an amplifier's capacitor starts full, a filter's is charged from where it is
        if self.fade != Fade::None { self.charge = 1.0 }
    }
    /// How long the closed hi-hat takes, for the strokes to come and the one that sounds.
    pub fn close_in(&mut self, s: f32) {
        if self.fade == Fade::Knob { self.fall = (-1.0 / (s * self.sr)).exp() }
    }
    pub fn rest(&mut self) {
        (self.poles, self.late, self.since, self.charge) = ([Pole::default(); 5], 0, u32::MAX, 0.0);
        for p in &mut self.card { p.z = [0.0; 2] }
        // the next stroke's first samples pass before the filter opens
        if let Filter::Sweep(rest, _) = self.filter { self.k = Pole::at(rest, self.sr) }
    }
    /// The hi-hat's amplifier has shut.
    pub fn shut(&self) -> bool {
        self.fade != Fade::None && self.late == 0 && self.charge < SHUT
    }

    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        if self.late > 0 {
            self.late -= 1;
            if self.late == 0 { self.open() }
        }
        let pulse = (self.since as f32) < PULSE_S * self.sr;
        if !pulse { self.charge *= self.fall } else if self.fade == Fade::None { self.charge += (1.0 - self.charge) * self.rise }
        let mut y = x;
        match self.filter {
            Filter::Dark | Filter::Bright => for p in &mut self.card { y = p.next(y) },
            Filter::Sweep(rest, height) => {
                if self.since.is_multiple_of(self.hold) { self.k = Pole::at(rest * (height / rest).powf(self.charge), self.sr) }
                for p in &mut self.poles[..4] { y = p.next(y, self.k) }
            }
            Filter::Pole(_) => y = self.poles[0].next(y, self.k),
            Filter::None => {}
        }
        if self.fade != Fade::None { y *= ((self.charge - SHUT) / (1.0 - SHUT)).max(0.0) }
        if let Some(k) = self.out { y = self.poles[4].next(y, k) }
        self.since = self.since.saturating_add(1);
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 96_000.0;
    /// How much of a tone comes through, in dB.
    fn through(c: &mut Circuit, hz: f32, from: usize) -> f32 {
        let w = 2.0 * PI * hz / SR;
        let (mut re, mut im) = (0.0, 0.0);
        let n = 4800;
        for i in 0..from + n {
            let y = c.next((w * i as f32).sin());
            if i >= from { re += y * (w * i as f32).sin(); im += y * (w * i as f32).cos() }
        }
        20.0 * ((re * re + im * im).sqrt() * 2.0 / n as f32).log10()
    }

    #[test]
    fn a_moving_corner_opens_half_a_millisecond_after_the_stroke_at_any_rate() {
        for sr in [88_200.0, 96_000.0, 192_000.0] {
            let mut c = Circuit::new(Filter::Sweep(1_400.0, 100_000.0), Fade::None, false, sr);
            c.open();
            let shut = c.k;
            let after = (0..1000).find(|_| { c.next(0.0); c.k > 2.0 * shut }).unwrap() as f32 / sr;
            assert!((after - 0.0005).abs() < 1.0 / sr, "{after} s at {sr} Hz");
        }
    }

    /// The same three stages from their formula.
    fn card(r: [f32; 3], hz: f64) -> f64 {
        let w = 2.0 * std::f64::consts::PI * hz;
        [(r[0], 10e-9, 4.7e-9), (r[1], 10e-9, 560e-12), (r[2], 47e-9, 200e-12)].iter().map(|&(r, f, g): &(f32, f64, f64)| {
            let r = r as f64;
            let (re, im) = (1.0 - w * w * r * r * f * g, 2.0 * w * r * g);
            -10.0 * (re * re + im * im).log10()
        }).sum()
    }

    #[test]
    fn the_cards_filter_as_their_parts_say() {
        for hz in [200.0, 1000.0, 4000.0, 8000.0, 11000.0, 15000.0] {
            let bright = through(&mut Circuit::new(Filter::Bright, Fade::None, false, SR), hz, 4800);
            let dark = through(&mut Circuit::new(Filter::Dark, Fade::None, false, SR), hz, 4800);
            println!("{hz}: bright {bright:.2} for {:.2}, dark {dark:.2} for {:.2}", card([4.7e3, 5.6e3, 3.3e3], hz as f64), card([6.493e3, 9.1e3, 5.1e3], hz as f64));
            assert!((bright as f64 - card([4.7e3, 5.6e3, 3.3e3], hz as f64)).abs() < 0.05, "{hz}: {bright}");
            // the first resistor is the geometric mean of two that differ a little
            assert!((dark as f64 - card([6.493e3, 9.1e3, 5.1e3], hz as f64)).abs() < 0.05, "{hz}: {dark}");
        }
    }

    #[test]
    fn a_pole_far_up_dulls_the_top_as_much_as_the_circuit() {
        for corner in [2_000.0f32, 15_900.0, 23_700.0, 46_000.0, 100_000.0] {
            for hz in [1_000.0, 4_000.0, 8_000.0, 12_000.0, 16_000.0] {
                let got = through(&mut Circuit::new(Filter::Pole(corner), Fade::None, false, SR), hz, 4800);
                let want = -10.0 * (1.0 + (hz / corner).powi(2)).log10();
                // at 2 kHz it is fitted there, and 16 kHz is 18 dB down
                assert!((got - want).abs() < if corner < hz { 1.4 } else { 0.25 }, "{corner} at {hz}: {got:.2} for {want:.2}");
            }
        }
    }

    #[test]
    fn a_stroke_opens_the_filter_and_it_closes_again() {
        let tom = || Circuit::new(Filter::Sweep(650.0, 46_000.0), Fade::None, false, SR);
        assert!(through(&mut tom(), 5000.0, 4800) < -60.0);
        let mut c = tom();
        c.strike();
        for _ in 0..500 { c.next(0.0); }
        assert!(c.charge > 0.9, "{}", c.charge);
        for _ in 0..(0.1 * SR) as usize { c.next(0.0); }
        assert!((c.charge - 0.366).abs() < 0.02, "{}", c.charge);
    }

    #[test]
    fn the_closed_hat_shuts_as_soon_as_its_knob_says() {
        let shuts = |s: Option<f32>| {
            let mut c = Circuit::new(Filter::None, if s.is_some() { Fade::Knob } else { Fade::Slow }, true, SR);
            if let Some(s) = s { c.close_in(s) }
            c.strike();
            (0..).find(|_| { c.next(1.0); c.shut() }).unwrap() as f32 / SR
        };
        // ln(1 / 0.119) of a time constant, and the pulse
        for s in [0.02, 0.051, 0.084] { assert!((shuts(Some(s)) - PULSE_S - 2.128 * s).abs() < 0.001) }
        assert!((shuts(None) - PULSE_S - 2.128).abs() < 0.01);
    }
}
