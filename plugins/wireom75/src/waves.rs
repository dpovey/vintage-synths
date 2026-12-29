//! The seven tones of the seventh model, all made from one triangle: their shapes, levels in volts and polarity follow its timbre circuit.
//! Corners and steps are rounded where they fall between samples (PolyBLEP and its integral), so run it at twice the host's rate.

use std::f32::consts::{PI, TAU};

/// Which are on, and how loud, 0..1.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Mix {
    /// Onde, the sine.
    pub onde: f32,
    /// Creux, a clipped triangle.
    pub creux: f32,
    /// Gambe, a square.
    pub gambe: f32,
    /// Petit gambe, the square through a low-pass.
    pub petit: f32,
    /// Nasillard, a narrow pulse.
    pub nasillard: f32,
    /// Octaviant, a folded sine: an octave up.
    pub octaviant: f32,
}

/// Peak to peak volts at the mixer, as marked on the circuit's drawing, halved.
const ONDE: f32 = 8.0;
const CREUX: f32 = 3.75;
const GAMBE: f32 = 1.5;
const PETIT: f32 = 2.75;
const NASILLARD: f32 = 6.0;
const OCTAVIANT: f32 = 6.5;
/// The zeners cut the triangle here.
const CUT: f32 = 0.74;
/// 4.7 nF through 47k.
const PULSE_S: f32 = 0.21e-3;
/// Where in its cycle the triangle sets the pulse off.
const PULSE_AT: f32 = 0.1;
/// The sine loses its upper partials, had it any, between these.
const SHELF_HZ: f32 = 230.0;
const SHELF: f32 = 0.32;
const PETIT_HZ: f32 = 750.0;
/// What the wave shaper leaves of the third partial.
const LEFT_OVER: f32 = 0.005;

/// How far from the corner at `at` this sample is, in samples, if it is next to it.
#[inline]
fn next_to(phase: f32, at: f32, dt: f32) -> Option<f32> {
    let d = phase - at;
    let d = (d - d.round()) / dt;
    (d.abs() < 1.0).then_some(d)
}
/// What a step up by `h` is short of.
#[inline]
fn step(phase: f32, at: f32, dt: f32, h: f32) -> f32 {
    next_to(phase, at, dt).map_or(0.0, |d| { let r = 1.0 - d.abs(); if d < 0.0 { 0.5 * h * r * r } else { -0.5 * h * r * r } })
}
/// What a corner is short of where the slope grows by `h` a cycle.
#[inline]
fn corner(phase: f32, at: f32, dt: f32, h: f32) -> f32 {
    next_to(phase, at, dt).map_or(0.0, |d| { let r = 1.0 - d.abs(); h * dt * r * r * r / 6.0 })
}

/// One player's oscillator and the filters behind its switches.
#[derive(Clone, Default)]
pub struct Waves {
    phase: f64,
    shelf: f32,
    petit: f32,
    /// What the output capacitors keep back.
    mean: f32,
}
/// What the sample rate and the pitch come to.
#[derive(Clone, Copy)]
pub struct Rates {
    shelf: f32,
    petit: f32,
    mean: f32,
    sr: f32,
}
impl Rates {
    pub fn new(sr: f32) -> Self {
        let pole = |hz: f32| 1.0 - (-TAU * hz / sr).exp();
        Self { shelf: pole(SHELF_HZ), petit: pole(PETIT_HZ), mean: pole(8.0), sr }
    }
}

impl Waves {
    pub fn at_phase(phase: f64) -> Self {
        Self { phase, ..Default::default() }
    }
    /// About -1..1 with one switch on. `valves`: 0..1, how strongly two carriers of the older models beat and pull at each other.
    #[inline]
    pub fn next(&mut self, hz: f32, m: &Mix, valves: f32, r: &Rates) -> f32 {
        let dt = (hz / r.sr).clamp(1e-6, 0.4);
        let p = self.phase as f32;
        self.phase += dt as f64;
        if self.phase >= 1.0 { self.phase -= 1.0 }
        let mut v = 0.0;
        let sine = (TAU * p).sin();
        if m.onde > 0.0 {
            let x = if valves > 0.0 { beat(p, sine, hz, valves) } else { sine - LEFT_OVER * (3.0 * TAU * p).sin() };
            self.shelf += (x - self.shelf) * r.shelf;
            v += m.onde * ONDE * (SHELF * x + (1.0 - SHELF) * self.shelf);
        }
        if m.creux > 0.0 {
            let tri = 4.0 * ((p + 0.75).fract() - 0.5).abs() - 1.0;
            let s = 4.0 / CUT;
            let flat = -(tri / CUT).clamp(-1.0, 1.0) + corner(p, 0.25 * CUT, dt, s) + corner(p, 0.5 - 0.25 * CUT, dt, s) + corner(p, 0.5 + 0.25 * CUT, dt, -s) + corner(p, 1.0 - 0.25 * CUT, dt, -s);
            v += m.creux * CREUX * flat;
        }
        if m.gambe > 0.0 || m.petit > 0.0 {
            let square = if p < 0.5 { -1.0 } else { 1.0 } + step(p, 0.0, dt, -2.0) + step(p, 0.5, dt, 2.0);
            self.petit += (square - self.petit) * r.petit;
            v += m.gambe * GAMBE * square + m.petit * PETIT * self.petit;
        }
        if m.nasillard > 0.0 {
            let wide = (PULSE_S * hz).min(0.9);
            let since = (p - PULSE_AT).rem_euclid(1.0);
            let pulse = if since < wide { 1.0 } else { 0.0 } - wide + step(p, PULSE_AT, dt, 1.0) + step(p, PULSE_AT + wide, dt, -1.0);
            v += m.nasillard * NASILLARD * pulse;
        }
        if m.octaviant > 0.0 {
            let folded = sine.abs() - 2.0 / PI + corner(p, 0.0, dt, 2.0 * TAU) + corner(p, 0.5, dt, 2.0 * TAU);
            v += m.octaviant * OCTAVIANT * folded;
        }
        self.mean += (v - self.mean) * r.mean;
        (v - self.mean) / 8.0
    }
}

/// The envelope of two carriers that beat at this pitch, without its mean. On low notes the two pull at each other: they linger where they
/// nearly agree and hurry past the rest, in the same time.
#[inline]
fn beat(p: f32, sine: f32, hz: f32, valves: f32) -> f32 {
    let pull = (12.0 * valves / hz).min(0.6);
    let cos = (TAU * p).cos();
    // e^ip moved within its circle: (e^ip + a) / (1 + a e^ip)
    let (re, im) = (1.0 + pull * cos, pull * sine);
    let bent = (sine * re - (cos + pull) * im) / (re * re + im * im);
    let m = (0.93 * valves).max(0.02);
    let mean = 1.0 + 0.25 * m * m + m * m * m * m / 64.0;
    ((1.0 + m * m + 2.0 * m * bent).max(0.0).sqrt() - mean) / m
}
