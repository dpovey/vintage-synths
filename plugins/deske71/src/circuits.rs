//! The circuits that only this synth has, from EMS's drawings for the Synthi 100, with the values of their parts. notes/deske71.md has the drawings' numbers,
//! and what none of them settles.

use std::f32::consts::{PI, TAU};
use synth_dsp::multimode::{Svf, Tuned};

mod low_pass;
mod low_pass_code;
mod high_pass;
mod high_pass_code;
pub use high_pass::HighPass;
pub use low_pass::LowPass;

/// How far a one-pole filter moves in one sample.
pub fn pole(hz: f32, sr: f32) -> f32 {
    1.0 - (-TAU * hz / sr).exp()
}
/// A resistor's and a capacitor's corner.
const fn corner(ohms: f32, farads: f32) -> f32 {
    1.0 / (TAU * ohms * farads)
}

/// What the summing amplifiers ahead of the oscillators (32/17) and in the high-pass filters (32/01) let through of a frequency's voltage: 10 nF across
/// 4.3 k and half a 1 k trimmer, and across 15 k and half a 10 k trimmer.
pub const SUM_HZ: f32 = corner(4800.0, 10e-9);
pub const HIGH_SUM_HZ: f32 = corner(20e3, 10e-9);

/// The octave filter bank (32/05): each band is a high-pass filter and then a low-pass one, 12 dB an octave each, with a small peak; every other band is
/// turned over.
#[derive(Clone)]
pub struct Bank {
    bands: [[Svf; 2]; 8],
    tuned: [[Tuned; 2]; 8],
}
/// The parts of a band: the high-pass filter's two capacitors and its resistors, the low-pass filter's two resistors and its capacitors.
const BANDS: [[f32; 6]; 8] = [
    [47e-9, 18e3, 180e3, 56e3, 150e-9, 15e-9],
    [47e-9, 9.1e3, 91e3, 27e3, 150e-9, 15e-9],
    [47e-9, 4.3e3, 43e3, 13e3, 150e-9, 15e-9],
    [47e-9, 2.2e3, 22e3, 6.8e3, 150e-9, 15e-9],
    [15e-9, 3.3e3, 33e3, 10e3, 47e-9, 4.7e-9],
    [15e-9, 1.6e3, 16e3, 5.6e3, 47e-9, 4.7e-9],
    [4.7e-9, 2.7e3, 27e3, 8.2e3, 15e-9, 1.5e-9],
    [4.7e-9, 1.3e3, 13e3, 4.3e3, 15e-9, 1.5e-9],
];
impl Bank {
    pub fn new(sr: f32) -> Self {
        let tuned = BANDS.map(|[c, r1, r2, r, c3, c4]| {
            let (high, low) = ((r1 * r2).sqrt(), (c3 * c4).sqrt());
            [Tuned::new(corner(high, c), 0.5 * (r2 / r1).sqrt(), sr), Tuned::new(corner(r, low), 0.5 * (c3 / c4).sqrt(), sr)]
        });
        Self { bands: Default::default(), tuned }
    }
    pub fn reset(&mut self) {
        self.bands = Default::default();
    }
    /// One band, 1 at its middle.
    #[inline]
    pub fn band(&mut self, i: usize, x: f32) -> f32 {
        let ([a, b], [s, t]) = (&mut self.bands[i], &self.tuned[i]);
        let y = b.next(a.next(x, s).high, t).low;
        // each half raises its corner by its Q, half the root of ten
        if i % 2 == 0 { 0.4 * y } else { -0.4 * y }
    }
}

/// A ring modulator (32/00/2): four transistors that take A without anything to soften it, and a pair with a resistor each for B, which is clean for longer.
/// Both inputs come through capacitors, so a steady voltage doesn't pass.
#[derive(Clone, Copy, Default)]
pub struct Ring([f32; 2]);
impl Ring {
    /// Makes the sum and the difference of two sines of a volt as loud as in Grid-E71; the original has a trimmer.
    const LOUD: f32 = 1.158;
    pub fn poles(sr: f32) -> [f32; 2] {
        [pole(corner(6.8e3 + 470.0, 2.5e-6), sr), pole(corner(6.8e3 + 2.7e3, 2.5e-6), sr)]
    }
    /// The two inputs without what is steady, and what the modulator makes of them.
    #[inline]
    pub fn next(&mut self, x: [f32; 2], k: &[f32; 2]) -> ([f32; 2], f32) {
        let mut y = [0.0; 2];
        for i in 0..2 {
            self.0[i] += (x[i] - self.0[i]) * k[i];
            y[i] = x[i] - self.0[i];
        }
        // three quarters of the current that A can turn over for 0.8 V
        let a = (y[0] / 0.8).clamp(-3.0, 3.0);
        let a = a * (27.0 + a * a) / (27.0 + 9.0 * a * a);
        // and all of it for about 1.2 V at B
        let b = 0.98 * y[1];
        let q = b * b * b;
        let b = b / (1.0 + q * q).sqrt().cbrt();
        (y, Self::LOUD * a * b)
    }
}

/// The tone network of the noise generators (32/07) and the channels (32/13): three resistors of 2.7 k, two capacitors of 47 nF and a potentiometer of 10 k
/// that shorts its bass half to earth at one end and its treble half at the other. Even in its middle, 12 dB an octave towards the left.
#[derive(Clone)]
pub struct Tone {
    s: [f32; 2],
    knob: f32,
    a: f32,
    b: f32,
    o: f32,
}
/// How a tone network is made up: its capacitors for this rate, what loads it, and what brings its middle to 1.
#[derive(Clone, Copy)]
pub struct ToneParts {
    cap: f32,
    load: f32,
    gain: f32,
}
impl ToneParts {
    const OHMS: f32 = 2.7e3;
    /// `load`: ohms at its output. `gain`: at 1 kHz in the middle.
    pub fn new(sr: f32, load: f32, gain: f32) -> Self {
        Self { cap: 2.0 * 47e-9 * sr * Self::OHMS, load: Self::OHMS / load, gain }
    }
}
impl Default for Tone {
    fn default() -> Self {
        Self { s: [0.0; 2], knob: f32::NAN, a: 0.0, b: 0.0, o: 0.0 }
    }
}
impl Tone {
    #[inline]
    pub fn next(&mut self, x: f32, knob: f32, p: &ToneParts) -> f32 {
        let c = p.cap;
        if knob != self.knob {
            // the potentiometer's last few ohms
            let part = |k: f32| ToneParts::OHMS / (10e3 * k.max(0.0) + 30.0);
            self.knob = knob;
            self.a = 1.0 / (2.0 + part(1.0 - knob) + c);
            self.b = 1.0 / (1.0 + part(knob) + c);
            self.o = 1.0 / (1.0 + c + p.load - self.a - c * c * self.b);
        }
        let [s, t] = self.s;
        let o = ((x + s) * self.a + c * (x + t) * self.b - t) * self.o;
        let (a, b) = ((x + s + o) * self.a, (x + t + c * o) * self.b);
        self.s = [2.0 * c * a - s, 2.0 * c * (b - o) - t];
        o * p.gain
    }
}

/// A channel's amplifier after its tone network: a little more treble, which makes up for what the network takes.
#[derive(Clone, Copy, Default)]
pub struct Lift(f32);
impl Lift {
    pub fn pole(sr: f32) -> f32 {
        pole(corner(1.8e3, 47e-9), sr)
    }
    #[inline]
    pub fn next(&mut self, x: f32, k: f32) -> f32 {
        self.0 += (x - self.0) * k;
        x + 0.442 * (x - self.0)
    }
}
/// A channel's share of a side, of 1 at the end: 10 k into a potentiometer whose middle is earth, and 10 k on.
#[inline]
pub fn pan(knob: f32) -> f32 {
    3.0 * knob / (1.0 + 2.0 * knob)
}

/// An envelope follower (32/10): the logarithm of a rectified sound, and then its mean through two poles. On a scale of octaves, 0 at nothing and 1 more for each
/// 6 dB.
#[derive(Clone)]
pub struct Follower {
    input: f32,
    s: [f32; 2],
    k: [f32; 3],
}
impl Follower {
    /// Where it starts to count: for a sine, 48 dB below a mean of 1. A sine's mean logarithm is 0.35 octaves below the logarithm of its mean.
    const SILENT: f32 = 1.0 / 326.0;
    pub fn new(sr: f32) -> Self {
        Self { input: 0.0, s: [0.0; 2], k: [corner(10e3, 1e-6), 37.0, corner(220e3, 22e-9)].map(|hz| pole(hz, sr)) }
    }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        self.input += (x - self.input) * self.k[0];
        let y = (((x - self.input).abs()).max(Self::SILENT) / Self::SILENT).log2();
        self.s[0] += (y - self.s[0]) * self.k[1];
        self.s[1] += (self.s[0] - self.s[1]) * self.k[2];
        self.s[1]
    }
}

#[cfg(test)]
mod tests;
