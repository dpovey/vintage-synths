//! What a control's plain number stands for: every parameter reaches an engine as one `f32`.

use crate::unit::{Cents, Hz, Secs, Semis};

pub trait Value: Copy {
    fn of(plain: f32) -> Self;
}
impl Value for f32 {
    fn of(plain: f32) -> Self {
        plain
    }
}
impl Value for bool {
    fn of(plain: f32) -> Self {
        plain > 0.5
    }
}
/// A switch's position, for one that chooses from a list.
impl Value for usize {
    fn of(plain: f32) -> Self {
        plain as usize
    }
}
/// A number from an original's memory, which counts in whole steps.
impl Value for u8 {
    fn of(plain: f32) -> Self {
        plain as u8
    }
}
impl Value for i8 {
    fn of(plain: f32) -> Self {
        plain as i8
    }
}
macro_rules! units { ($($unit:ident)*) => { $(impl Value for $unit {
    fn of(plain: f32) -> Self {
        Self(plain)
    }
})* }; }
units! { Cents Hz Secs Semis }

/// What a switch chooses, in the order of its positions.
pub trait Position: Copy + 'static {
    const ALL: &'static [Self];
}
impl<T: Position> Value for T {
    fn of(plain: f32) -> Self {
        T::ALL[(plain as usize).min(T::ALL.len() - 1)]
    }
}
