//! Panel controls on their way to where they were set, each by its name.

/// What can go a share of the way to a goal of its own kind.
pub trait Toward: Copy {
    fn toward(&mut self, goal: &Self, share: f32);
}
impl Toward for f32 {
    #[inline]
    fn toward(&mut self, goal: &Self, share: f32) {
        *self += (goal - *self) * share;
    }
}
impl<T: Toward, const N: usize> Toward for [T; N] {
    #[inline]
    fn toward(&mut self, goal: &Self, share: f32) {
        for (x, g) in self.iter_mut().zip(goal) { x.toward(g, share) }
    }
}

/// Smooths a struct of controls made with `smoothed!`, so a CC's 128 steps don't zip. Starts at the first goal it is given.
#[derive(Clone)]
pub struct Smoothed<T> {
    now: Option<T>,
    share: f32,
}
impl<T: Toward> Smoothed<T> {
    pub fn new(sample_rate: f32) -> Self {
        Self { now: None, share: 1.0 - (-1.0 / (0.006 * sample_rate)).exp() }
    }
    // not inlined: by itself it works on four fields at once, but in the middle of a large voice the compiler goes one by one
    #[inline(never)]
    pub fn next(&mut self, goal: &T) -> T {
        let now = self.now.get_or_insert(*goal);
        now.toward(goal, self.share);
        *now
    }
}

/// Declares structs whose every field is smoothed: numbers, units, and arrays of them. Anything else, such as a `bool` or a `Pitch`, doesn't compile.
#[macro_export]
macro_rules! smoothed {
    ($($(#[$about:meta])* $see:vis struct $name:ident { $($(#[$on:meta])* $field:ident: $kind:ty),* $(,)? })*) => { $(
        $(#[$about])*
        #[derive(Clone, Copy, Debug)]
        $see struct $name { $($(#[$on])* $see $field: $kind),* }
        impl $crate::smoothed::Toward for $name {
            #[inline]
            fn toward(&mut self, goal: &Self, share: f32) {
                $($crate::smoothed::Toward::toward(&mut self.$field, &goal.$field, share);)*
            }
        }
    )* };
}
