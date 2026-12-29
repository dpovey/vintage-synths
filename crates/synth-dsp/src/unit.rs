//! Numbers that say what they measure, and the two rates a voice runs at.
//!
//! Only what makes sense is defined: a `Pitch` plus some `Semis` is a pitch, two pitches can't be added, and a frequency becomes a step of an
//! oscillator only over a rate. What has no unit (a level, a knob's 0..1, a share) stays an `f32`. The number is in `.0` for the rest.
//!
//! What runs oversampled asks for a `Rate<Twice>`, which `Rate::twice` hands to a piece of code that it runs for both halves of a sample. It gives
//! back a `Pair`, and `Decimate2::halve` makes one sample of that. This keeps the two rates apart, but it doesn't count: a rate from `doubled` can still
//! be used once a sample.

use crate::{oversample::Decimate2, smoothed::Toward};
use std::{
    marker::PhantomData,
    ops::{Add, AddAssign, Div, Mul, Sub},
};

/// Its own kind can be added and subtracted, and a plain number can scale it.
macro_rules! units {
    ($($(#[$about:meta])* $name:ident;)*) => { $(
        $(#[$about])*
        #[derive(Clone, Copy, PartialEq, PartialOrd, Default, Debug)]
        pub struct $name(pub f32);
        impl $name {
            #[inline]
            pub fn clamp(self, low: Self, high: Self) -> Self {
                Self(self.0.clamp(low.0, high.0))
            }
        }
        impl Add for $name {
            type Output = Self;
            #[inline]
            fn add(self, other: Self) -> Self {
                Self(self.0 + other.0)
            }
        }
        impl Sub for $name {
            type Output = Self;
            #[inline]
            fn sub(self, other: Self) -> Self {
                Self(self.0 - other.0)
            }
        }
        impl Mul<f32> for $name {
            type Output = Self;
            #[inline]
            fn mul(self, by: f32) -> Self {
                Self(self.0 * by)
            }
        }
        impl Mul<$name> for f32 {
            type Output = $name;
            #[inline]
            fn mul(self, by: $name) -> $name {
                $name(self * by.0)
            }
        }
        impl Toward for $name {
            #[inline]
            fn toward(&mut self, goal: &Self, share: f32) {
                self.0.toward(&goal.0, share);
            }
        }
    )* };
}
units! {
    /// A frequency.
    Hz;
    /// A distance in pitch: twelve to the octave.
    Semis;
    /// A distance in pitch, or a filter's cutoff over some lowest one.
    Octaves;
    /// A hundred to the semitone.
    Cents;
    Secs;
}

/// A place in pitch, as MIDI numbers the keys: 69 is 440 Hz.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub struct Pitch(pub f32);

impl From<Octaves> for Semis {
    #[inline]
    fn from(o: Octaves) -> Self {
        Self(12.0 * o.0)
    }
}
impl From<Cents> for Semis {
    #[inline]
    fn from(c: Cents) -> Self {
        Self(c.0 * 0.01)
    }
}
impl From<Semis> for Octaves {
    #[inline]
    fn from(s: Semis) -> Self {
        Self(s.0 / 12.0)
    }
}
impl<S: Into<Semis>> Add<S> for Pitch {
    type Output = Self;
    #[inline]
    fn add(self, up: S) -> Self {
        Self(self.0 + up.into().0)
    }
}
impl Sub for Pitch {
    type Output = Semis;
    #[inline]
    fn sub(self, from: Self) -> Semis {
        Semis(self.0 - from.0)
    }
}
impl Pitch {
    #[inline]
    pub fn hz(self) -> Hz {
        Hz(crate::note_hz(self.0))
    }
}
impl Hz {
    /// So much higher.
    #[inline]
    pub fn up(self, by: impl Into<Octaves>) -> Self {
        Self(self.0 * by.into().ratio())
    }
}
impl Octaves {
    /// Of two frequencies that far apart.
    #[inline]
    pub fn ratio(self) -> f32 {
        self.0.exp2()
    }
}

/// The host's rate.
#[derive(Clone, Copy, Debug)]
pub enum Host {}
/// Twice the host's, for what makes harmonics that would fold back.
#[derive(Clone, Copy, Debug)]
pub enum Twice {}

/// How many samples a second go by, and which of the rates that is.
#[derive(Clone, Copy, Debug)]
pub struct Rate<R>(f32, PhantomData<R>);

impl<R> Rate<R> {
    /// For a block that takes a bare number. It says no more which rate it was.
    #[inline]
    pub fn hz(self) -> f32 {
        self.0
    }
}
impl Rate<Host> {
    pub const fn host(hz: f32) -> Self {
        Self(hz, PhantomData)
    }
    /// How long so many samples take.
    #[inline]
    pub fn length(self, samples: usize) -> Secs {
        Secs(samples as f32 / self.0)
    }
    /// For what is worked out ahead of the samples. In the samples, take the one that `twice` gives.
    #[inline]
    pub const fn doubled(self) -> Rate<Twice> {
        Rate(2.0 * self.0, PhantomData)
    }
    /// Runs `half` for the first and the second half of a sample, 0 and 1.
    #[inline]
    pub fn twice<T: Copy + Default>(self, mut half: impl FnMut(Rate<Twice>, usize) -> T) -> Pair<T> {
        let rate = self.doubled();
        let mut both = [T::default(); 2];
        // a loop, because a long `half` called from two places is not inlined, which cost a big voice up to 23 % (notes/typed-blocks.md)
        for (i, y) in both.iter_mut().enumerate() { *y = half(rate, i) }
        Pair(both)
    }
}

/// How far an oscillator goes in one sample of rate `R`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cycles<R>(pub f32, PhantomData<R>);
impl<R> Div<Rate<R>> for Hz {
    type Output = Cycles<R>;
    #[inline]
    fn div(self, rate: Rate<R>) -> Cycles<R> {
        Cycles(self.0 / rate.0, PhantomData)
    }
}

impl<R> Cycles<R> {
    #[inline]
    pub fn min(self, most: f32) -> Self {
        Self(self.0.min(most), PhantomData)
    }
}
impl<R> Mul<f32> for Cycles<R> {
    type Output = Self;
    #[inline]
    fn mul(self, by: f32) -> Self {
        Self(self.0 * by, PhantomData)
    }
}

/// Both halves of a sample at twice the host's rate, on their way to a `Decimate2`.
#[derive(Clone, Copy, Default, Debug)]
pub struct Pair<T = f32>([T; 2]);
impl AddAssign for Pair {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.0[0] += other.0[0];
        self.0[1] += other.0[1];
    }
}
impl Mul<f32> for Pair {
    type Output = Self;
    #[inline]
    fn mul(self, by: f32) -> Self {
        Self(self.0.map(|x| x * by))
    }
}
impl Decimate2 {
    /// One sample for the host from both halves.
    #[inline]
    pub fn halve(&mut self, x: Pair) -> f32 {
        self.process(x.0[0], x.0[1])
    }
}
