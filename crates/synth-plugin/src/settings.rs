//! Parameters declared once. `settings!` takes a table, one line for each parameter: its id, what its value means, and its name, default,
//! range and texts. Out of it come the numbering, what the host sees, and a struct of values by name for the engine.
//!
//! The functions here are those of `controls`, each with the meaning of its value: `hertz` doesn't make a `Setting<Secs>`. A scale of a synth's own comes
//! in through `From`, and there the synth says what it means.
//!
//! A synth that has the same controls more than once, as Twin-Y77 has its panels and memories, gives them a table of their own. Their ids start with the
//! copy's name, and they come after the synth's own. Ids that end in a number (`note_1`), as nih-plug's `#[nested(array)]` makes them, still need that.

use crate::controls;
use nih_plug::prelude::*;
use std::marker::PhantomData;
use synth_dsp::unit::{Cents, Hz, Secs, Semis};
pub use synth_dsp::value::{Position, Value};

/// A parameter whose value means a `T`.
pub struct Setting<T> {
    param: Either,
    means: PhantomData<fn() -> T>,
}
enum Either {
    Float(FloatParam),
    Int(IntParam),
}
/// For a scale of a synth's own. Here nothing checks that the number is what the type says.
impl<T: Value> From<FloatParam> for Setting<T> {
    fn from(p: FloatParam) -> Self {
        Self { param: Either::Float(p), means: PhantomData }
    }
}
impl<T: Value> From<IntParam> for Setting<T> {
    fn from(p: IntParam) -> Self {
        Self { param: Either::Int(p), means: PhantomData }
    }
}

/// A synth's parameters in the host's order.
#[derive(Default)]
pub struct Listed(Vec<(String, Either, &'static str)>);
impl Listed {
    /// `group`: the host's name for the parameters that belong together, or nothing.
    pub fn add<T>(&mut self, id: String, group: &'static str, setting: Setting<T>) {
        self.0.push((id, setting.param, group));
    }
}
// Safety: the pointers are to what the list owns. `settings!` keeps it private and only adds to it while it makes `SynthParams`, so nothing moves later
unsafe impl Params for Listed {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        let pointer = |param: &Either| match param {
            Either::Float(p) => p.as_ptr(),
            Either::Int(p) => p.as_ptr(),
        };
        self.0.iter().map(|(id, param, group)| (id.clone(), pointer(param), group.to_string())).collect()
    }
}
/// The ids of the synth's own parameters and then those of each copy.
pub const fn joined<const N: usize>(own: &[&'static str], copies: &[&[&'static str]]) -> [&'static str; N] {
    let mut all = [""; N];
    let mut i = 0;
    while i < N {
        all[i] = if i < own.len() {
            own[i]
        } else {
            let of_copies = i - own.len();
            copies[of_copies / copies[0].len()][of_copies % copies[0].len()]
        };
        i += 1;
    }
    all
}

pub fn amount(name: &str, default: f32) -> Setting<f32> {
    controls::amount(name, default).into()
}
pub fn percent(name: &str, default: f32) -> Setting<f32> {
    controls::percent(name, default).into()
}
pub fn time(name: &str, default: f32, min: f32, max: f32, power: f32) -> Setting<Secs> {
    controls::time(name, default, min, max, power).into()
}
pub fn hertz(name: &str, default: f32, min: f32, max: f32, power: f32) -> Setting<Hz> {
    controls::hertz(name, default, min, max, power).into()
}
pub fn cents(name: &str, max: f32) -> Setting<Cents> {
    controls::cents(name, max).into()
}
pub fn semitones(name: &str, default: i32, min: i32, max: i32) -> Setting<Semis> {
    controls::semitones(name, default, min, max).into()
}
pub fn button(name: &str, on: bool) -> Setting<bool> {
    controls::button(name, on).into()
}
/// A switch that chooses a `T`. `names`: what its positions are called, in the order of `Position::ALL`.
pub fn choice<T: Position + PartialEq>(name: &str, default: T, names: &'static [&'static str]) -> Setting<T> {
    assert_eq!(names.len(), T::ALL.len(), "{name}: a name for each position");
    let at = T::ALL.iter().position(|p| *p == default).expect("the default is one of the positions");
    controls::choice(name, at as i32, names).into()
}
/// A switch with two positions that aren't Off and On.
pub fn either(name: &str, second: bool, names: &'static [&'static str; 2]) -> Setting<bool> {
    controls::choice(name, second as i32, names).into()
}
/// A place in a list.
pub fn pick(name: &str, default: usize, names: &'static [&'static str]) -> Setting<usize> {
    controls::choice(name, default as i32, names).into()
}

/// Declares a synth's parameters: `id: what its value means = how it is made`, in the order that projects and patches know, which can only
/// grow at the end. Makes
/// - `Ix` and `IDS`, the numbering, as `params!` does;
/// - `SynthParams`, for `Instrument::Params`;
/// - the struct it is given, with every value by its name, and `read` to fill it: what `Instrument::patch` starts from.
///
/// After the table there can be
/// - `with { field: type = function }`: more fields for the struct, which the function works out from what it reads;
/// - the copies of what there is more than once, and their table: `for { i: "I" in "Panel I", .. } struct Tone(layer) { .. }`. A copy has the start of its
///   ids, what `layer` stands for in the table, and the host's name for the group. `Tone::at` numbers the parameters of a copy, and `Tone::of` fills a
///   `Tone` from any list in the table's order. Nothing reads the copies but what the synth says under `with`.
#[macro_export]
macro_rules! settings {
    (
        $(#[$about:meta])* $see:vis struct $name:ident { $($(#[$on:meta])* $id:ident: $means:ty = $make:expr),* $(,)? }
        $(with { $($(#[$on_found:meta])* $found:ident: $what:ty = $find:expr),* $(,)? })?
        $(for { $($copy:ident: $called:literal in $group:literal),* $(,)? } $(#[$about_one:meta])* $see_one:vis struct $one:ident($title:ident) $table:tt)?
    ) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy)]
        enum Ix { $($id),* }
        impl Ix {
            const OWN: usize = [$(stringify!($id)),*].len();
        }
        const IDS: &[&str] = &$crate::settings::joined::<{ Ix::OWN $(+ $one::IDS.len() * [$($called),*].len())? }>(
            &[$(stringify!($id)),*],
            &[$($(&$crate::settings!(@ids $copy $table)),*)?],
        );

        $(#[$about])*
        #[derive(Clone, Copy, Debug)]
        $see struct $name { $($(#[$on])* pub $id: $means,)* $($($(#[$on_found])* pub $found: $what),*)? }
        impl $name {
            $see fn read(read: &mut dyn FnMut(usize) -> f32) -> Self {
                Self { $($id: $crate::settings::Value::of(read(Ix::$id as usize)),)* $($($found: $find(read)),*)? }
            }
        }
        $($crate::settings!(@table [$(#[$about_one])*] $see_one $one $title $table);)?

        struct SynthParams($crate::settings::Listed);
        impl Default for SynthParams {
            fn default() -> Self {
                let mut all = $crate::settings::Listed::default();
                $(all.add::<$means>(stringify!($id).into(), "", $make);)*
                $($($one::list(&mut all, stringify!($copy), $called, $group);)*)?
                Self(all)
            }
        }
        // Safety: the pointers are to what `Listed` owns
        unsafe impl ::nih_plug::prelude::Params for SynthParams {
            fn param_map(&self) -> Vec<(String, ::nih_plug::prelude::ParamPtr, String)> {
                self.0.param_map()
            }
        }
    };
    (@ids $copy:ident { $($(#[$on:meta])* $id:ident: $means:ty = $make:expr),* $(,)? }) => {
        [$(concat!(stringify!($copy), "_", stringify!($id))),*]
    };
    (@table [$($about:tt)*] $see:vis $name:ident $title:ident { $($(#[$on:meta])* $id:ident: $means:ty = $make:expr),* $(,)? }) => {
        $($about)*
        #[derive(Clone, Copy, Debug)]
        $see struct $name { $($(#[$on])* pub $id: $means),* }
        impl $name {
            $see const IDS: &[&str] = &[$(stringify!($id)),*];
            /// The number of one of a copy's parameters.
            $see const fn at(copy: usize, i: usize) -> usize {
                Ix::OWN + copy * Self::IDS.len() + i
            }
            /// From plain values, asked for in the table's order.
            $see fn of(mut value: impl FnMut(usize) -> f32) -> Self {
                let mut i = 0..;
                Self { $($id: $crate::settings::Value::of(value(i.next().unwrap_or(0)))),* }
            }
            fn list(all: &mut $crate::settings::Listed, copy: &str, $title: &str, group: &'static str) {
                $(all.add::<$means>(format!("{copy}_{}", stringify!($id)), group, $make);)*
            }
        }
    };
}
