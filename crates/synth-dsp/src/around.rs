//! What several voices have around their oscillators and filters.

use crate::{
    Noise,
    unit::{Host, Pitch, Rate, Secs},
};
use std::f32::consts::TAU;

/// The capacitor at an amplifier's output: a 5 Hz high-pass.
#[derive(Clone, Default)]
pub struct Coupling {
    from: f32,
    to: f32,
}
impl Coupling {
    #[inline]
    pub fn next(&mut self, x: f32, rate: Rate<Host>) -> f32 {
        self.to = x - self.from + (1.0 - TAU * 5.0 / rate.hz()) * self.to;
        self.from = x;
        self.to
    }
}

/// The slow wander of a voice's oscillators, each by itself: about a second long, spread 1.
#[derive(Clone)]
pub struct Wander<const N: usize>(pub [f32; N]);
impl<const N: usize> Default for Wander<N> {
    fn default() -> Self {
        Self([0.0; N])
    }
}
impl<const N: usize> Wander<N> {
    /// Goes on by one run, however long that is.
    #[inline]
    pub fn step(&mut self, run: Secs, noise: &mut Noise) {
        for w in &mut self.0 { *w += (6.0 * run.0).sqrt() * noise.next() - *w * run.0 }
    }
}

/// When a synth does what it does only now and then, such as a wander or a delayed vibrato's fade: every `EVERY` samples by its own count, wherever the
/// host's blocks and the notes cut the sound up. By the length of the host's blocks, a bounce would come out otherwise with other blocks (F-2035).
#[derive(Clone, Default)]
pub struct Pace {
    gone: usize,
}
impl Pace {
    pub const EVERY: usize = 32;
    /// Of so many samples still to come, how many to play before asking again, and whether it is time first.
    #[inline]
    pub fn next(&mut self, left: usize) -> (bool, usize) {
        let (due, run) = (self.gone == 0, left.min(Self::EVERY - self.gone));
        self.gone = (self.gone + run) % Self::EVERY;
        (due, run)
    }
}

/// The pitch of a voice whose glide starts fast and slows down, and where it is going. Others have a law of their own.
#[derive(Clone)]
pub struct Glide {
    pub now: Pitch,
    to: Pitch,
    /// Not played yet, so there is nothing to glide from.
    fresh: bool,
}
impl Default for Glide {
    fn default() -> Self {
        Self { now: Pitch(60.0), to: Pitch(60.0), fresh: true }
    }
}
impl Glide {
    pub fn to(&mut self, key: u8) {
        self.to = Pitch(key as f32);
        if std::mem::take(&mut self.fresh) { self.now = self.to }
    }
    /// The key it is on, or on its way to.
    pub fn key(&self) -> u8 {
        self.to.0 as u8
    }
    /// What `next` takes: the share of the way that a sample covers, when `time` lasts so many time constants. Synths differ in how
    /// many: that is how near a glide has come when its knob says that it is over.
    #[inline]
    pub fn share(time: Secs, constants: f32, rate: Rate<Host>) -> f32 {
        if time < Secs(1e-3) { 1.0 } else { 1.0 - (-constants / (time.0 * rate.hz())).exp() }
    }
    #[inline]
    pub fn next(&mut self, share: f32) -> Pitch {
        self.now.0 += (self.to.0 - self.now.0) * share;
        self.now
    }
}
