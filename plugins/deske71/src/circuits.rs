//! The circuits that only this synth has, from EMS's drawings for the Synthi 100, with the values of their parts. notes/deske71.md has the drawings' numbers,
//! and what none of them settles.

use std::f32::consts::TAU;
use synth_dsp::multimode::{Svf, Tuned};

mod low_pass;
mod low_pass_code;
mod high_pass;
mod high_pass_code;
mod ring;
mod ring_code;
pub mod shapes;
mod shapes_table;
pub use high_pass::HighPass;
pub use low_pass::LowPass;
pub use ring::Ring;
pub use synth_dsp::matrix_tone::{Tone, ToneParts};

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
