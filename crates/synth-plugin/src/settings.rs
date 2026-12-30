//! Parameters declared once. `settings!` takes a table, one line for each parameter: its id, what its value means, and its name, default,
//! range and texts. Out of it come the numbering, what the host sees, and a struct of values by name for the engine.
//!
//! The functions here are those of `controls`, each with the meaning of its value: `hertz` doesn't make a `Setting<Secs>`. A scale of a synth's own comes
//! in through `From`, and there the synth says what it means.
//!
//! A synth that has the same controls more than once, as Twin-Y77 has its panels and memories, gives them a table of their own, after the synth's or before
//! it. Their ids start with the copy's name (`m1_lpf`), or end with its number (`note_1`).

use crate::controls;
pub use crate::controls::STEPS;
use nih_plug::prelude::*;
use std::{marker::PhantomData, sync::Arc};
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
pub struct Listed(Vec<(&'static str, Either, &'static str)>);
impl Listed {
    /// `group`: the host's name for the parameters that belong together, or nothing.
    pub fn add<T>(&mut self, id: &'static str, group: &'static str, setting: Setting<T>) {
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
        self.0.iter().map(|(id, param, group)| (id.to_string(), pointer(param), group.to_string())).collect()
    }
}
/// The ids of the synth's own parameters and those of each copy, in the order that `first` and then `last` have.
pub const fn joined<const N: usize>(first: &[&[&'static str]], last: &[&[&'static str]]) -> [&'static str; N] {
    let mut all = [""; N];
    let (mut n, mut list) = (0, 0);
    while list < first.len() + last.len() {
        let ids = if list < first.len() { first[list] } else { last[list - first.len()] };
        let mut i = 0;
        while i < ids.len() {
            all[n] = ids[i];
            (n, i) = (n + 1, i + 1);
        }
        list += 1;
    }
    assert!(n == N);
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
/// A row of a drum machine's pattern, as text `x..x`. Its bit 0 is step 1.
pub fn row(part: &str, name: &str) -> Setting<usize> {
    controls::row(part, name).into()
}
/// A place in a list.
pub fn pick(name: &str, default: usize, names: &'static [&'static str]) -> Setting<usize> {
    controls::choice(name, default as i32, names).into()
}

/// A slider that is kept as its travel, 0 to `top`, but shown as the hertz or seconds it stands for. `to` has to rise.
pub fn law(name: &str, default: f32, top: f32, to: fn(f32) -> f32, unit: &'static str) -> Setting<f32> {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: top })
        .with_value_to_string(Arc::new(move |v| match (to(v), unit) {
            (x, "s") if x < 0.9995 => format!("{:.*} ms", (x < 0.00995) as usize, x * 1e3),
            (x, "Hz") if x >= 999.5 => format!("{:.2} kHz", x / 1e3),
            (x, u) if x < 9.995 => format!("{x:.2} {u}"),
            (x, u) => format!("{x:.0} {u}"),
        }))
        .with_string_to_value(Arc::new(move |s| {
            let s = s.trim().to_lowercase();
            let x = s.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ').parse::<f32>().ok()?;
            let x = if s.ends_with("ms") { x / 1e3 } else if s.ends_with("khz") { x * 1e3 } else { x };
            // every law rises, so halving the travel finds it
            let (mut lo, mut hi) = (0.0f32, top);
            for _ in 0..24 {
                let mid = 0.5 * (lo + hi);
                if to(mid) < x { lo = mid } else { hi = mid }
            }
            Some(0.5 * (lo + hi))
        }))
        .into()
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
///
/// A copy called by a number, `1: "Step 1" in "Step 1"`, has it at the end of its ids. With `struct Step(step, Of)`, `Of` numbers what is in the table, for
/// `Step::at(copy, Of::note as usize)`. Where the copies and their table stand before the synth's own, so do their parameters.
///
/// With `struct Controls<INSERT>`, for a synth that is two plug-ins, `SynthParams<true>` and `SynthParams<false>` can start out differently: `INSERT` is a
/// `bool` in the table.
#[macro_export]
macro_rules! settings {
    (
        $(#[$about:meta])* $see:vis struct $name:ident $(<$flag:ident>)? { $($(#[$on:meta])* $id:ident: $means:ty = $make:expr),* $(,)? }
        $(with { $($with:tt)* })?
        $(for { $($copy:tt: $called:literal in $group:literal),* $(,)? }
            $(#[$about_one:meta])* $see_one:vis struct $one:ident($title:ident $(, $of:ident)?) $table:tt)?
    ) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy)]
        enum Ix { $($id),* }
        impl Ix {
            const OWN: usize = [$(stringify!($id)),*].len();
        }
        const IDS: &[&str] = &$crate::settings::joined::<{ Ix::OWN $(+ $one::IDS.len() * [$($called),*].len())? }>(
            &[&[$(stringify!($id)),*]],
            &[$($(&$crate::settings!(@ids $copy $table)),*)?],
        );
        $crate::settings!(@own [$(#[$about])*] $see $name [$($flag)?] { $($(#[$on])* $id: $means = $make,)* } { $($($with)*)? });
        $($crate::settings!(@table [$(#[$about_one])*] $see_one $one $title [$($of)?] Ix::OWN, $table);)?
        impl$(<const $flag: bool>)? Default for SynthParams$(<$flag>)? {
            fn default() -> Self {
                let mut all = $crate::settings::Listed::default();
                Self::own(&mut all);
                $($one::list(&mut all, &[$(($called, $group)),*]);)?
                Self(all)
            }
        }
    };
    (
        for { $($copy:tt: $called:literal in $group:literal),* $(,)? }
            $(#[$about_one:meta])* $see_one:vis struct $one:ident($title:ident $(, $of:ident)?) $table:tt
        $(#[$about:meta])* $see:vis struct $name:ident $(<$flag:ident>)? { $($(#[$on:meta])* $id:ident: $means:ty = $make:expr),* $(,)? }
        $(with { $($with:tt)* })?
    ) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms, dead_code)]
        #[derive(Clone, Copy)]
        enum Ix {
            /// Only so that the next one has the number after the copies'.
            LastOfCopies = $one::IDS.len() as isize * [$($called),*].len() as isize - 1,
            $($id),*
        }
        const IDS: &[&str] = &$crate::settings::joined::<{ $one::IDS.len() * [$($called),*].len() + [$(stringify!($id)),*].len() }>(
            &[$(&$crate::settings!(@ids $copy $table)),*],
            &[&[$(stringify!($id)),*]],
        );
        $crate::settings!(@own [$(#[$about])*] $see $name [$($flag)?] { $($(#[$on])* $id: $means = $make,)* } { $($($with)*)? });
        $crate::settings!(@table [$(#[$about_one])*] $see_one $one $title [$($of)?] 0, $table);
        impl$(<const $flag: bool>)? Default for SynthParams$(<$flag>)? {
            fn default() -> Self {
                let mut all = $crate::settings::Listed::default();
                $one::list(&mut all, &[$(($called, $group)),*]);
                Self::own(&mut all);
                Self(all)
            }
        }
    };
    (@own [$($about:tt)*] $see:vis $name:ident [$($flag:ident)?] { $($(#[$on:meta])* $id:ident: $means:ty = $make:expr,)* } { $($(#[$on_found:meta])* $found:ident: $what:ty = $find:expr),* $(,)? }) => {
        $($about)*
        #[derive(Clone, Copy, Debug)]
        $see struct $name { $($(#[$on])* pub $id: $means,)* $($(#[$on_found])* pub $found: $what),* }
        impl $name {
            $see fn read(read: &mut dyn FnMut(usize) -> f32) -> Self {
                Self { $($id: $crate::settings::Value::of(read(Ix::$id as usize)),)* $($found: $find(read)),* }
            }
        }

        struct SynthParams$(<const $flag: bool>)?($crate::settings::Listed);
        impl$(<const $flag: bool>)? SynthParams$(<$flag>)? {
            fn own(all: &mut $crate::settings::Listed) {
                $(all.add::<$means>(stringify!($id), "", $make);)*
            }
        }
        // Safety: the pointers are to what `Listed` owns
        unsafe impl$(<const $flag: bool>)? ::nih_plug::prelude::Params for SynthParams$(<$flag>)? {
            fn param_map(&self) -> Vec<(String, ::nih_plug::prelude::ParamPtr, String)> {
                self.0.param_map()
            }
        }
    };
    (@ids $copy:ident { $($(#[$on:meta])* $id:ident: $means:ty = $make:expr),* $(,)? }) => {
        [$(concat!(stringify!($copy), "_", stringify!($id))),*]
    };
    (@ids $copy:literal { $($(#[$on:meta])* $id:ident: $means:ty = $make:expr),* $(,)? }) => {
        [$(concat!(stringify!($id), "_", $copy)),*]
    };
    (@table [$($about:tt)*] $see:vis $name:ident $title:ident [$($of:ident)?] $start:expr, { $($(#[$on:meta])* $id:ident: $means:ty = $make:expr),* $(,)? }) => {
        $($about)*
        #[derive(Clone, Copy, Debug)]
        $see struct $name { $($(#[$on])* pub $id: $means),* }
        impl $name {
            $see const IDS: &[&str] = &[$(stringify!($id)),*];
            /// The number of one of a copy's parameters.
            $see const fn at(copy: usize, i: usize) -> usize {
                $start + copy * Self::IDS.len() + i
            }
            /// From plain values, asked for in the table's order.
            $see fn of(mut value: impl FnMut(usize) -> f32) -> Self {
                let mut i = 0..;
                Self { $($id: $crate::settings::Value::of(value(i.next().unwrap_or(0)))),* }
            }
            /// `copies`: what each is called, and its group.
            fn list(all: &mut $crate::settings::Listed, copies: &[(&str, &'static str)]) {
                for (copy, &($title, group)) in copies.iter().enumerate() {
                    let mut i = 0..;
                    $(all.add::<$means>(IDS[Self::at(copy, i.next().unwrap_or(0))], group, $make);)*
                }
            }
        }
        $crate::settings!(@of [$($of)?] $($id)*);
    };
    (@of [] $($id:ident)*) => {};
    (@of [$of:ident] $($id:ident)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms, dead_code)]
        #[derive(Clone, Copy)]
        enum $of { $($id),* }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    mod flagged {
        use super::super::*;
        crate::settings! { struct Patch<INSERT> { drone: bool = button("Drone", INSERT) } }
        #[test]
        fn one_table_can_start_two_plug_ins_differently() {
            let starts = |p: &dyn Params| unsafe { p.param_map()[0].1.unmodulated_plain_value() };
            assert_eq!((starts(&SynthParams::<false>::default()), starts(&SynthParams::<true>::default())), (0.0, 1.0));
            assert!(Patch::read(&mut |_| 1.0).drone && IDS[Ix::drone as usize] == "drone");
        }
    }

    /// The ids, groups and names as the host gets them, and `IDS`, which must agree.
    fn listed(params: &dyn Params, ids: &[&str]) -> Vec<String> {
        let map = params.param_map();
        assert_eq!(map.iter().map(|(id, ..)| id.as_str()).collect::<Vec<_>>(), ids);
        // Safety: `params` lives
        map.iter().map(|(id, p, group)| format!("{id}/{group}/{}", unsafe { p.name() })).collect()
    }

    mod after {
        use super::super::*;
        crate::settings! {
            pub struct Patch { drive: f32 = amount("Drive", 0.5) }
            with { steps: [Step; 2] = |read: &mut dyn FnMut(usize) -> f32| [0, 1].map(|n| Step::of(|i| read(Step::at(n, i)))) }
            for { 1: "Step 1" in "Step 1", 2: "Step 2" in "Step 2" }
            pub struct Step(step, Of) {
                note: Semis = semitones(&format!("{step} Note"), 0, 0, 12),
                accent: bool = button(&format!("{step} Accent"), false),
            }
        }
        #[test]
        fn numbered_copies_end_in_their_number() {
            let all = super::listed(&SynthParams::default(), IDS);
            assert_eq!(all, ["drive//Drive", "note_1/Step 1/Step 1 Note", "accent_1/Step 1/Step 1 Accent", "note_2/Step 2/Step 2 Note", "accent_2/Step 2/Step 2 Accent"]);
            assert_eq!(Step::at(1, Of::accent as usize), 4);
            let p = Patch::read(&mut |i| i as f32);
            assert_eq!((p.drive, p.steps.map(|s| (s.note.0, s.accent))), (0.0, [(1.0, true), (3.0, true)]));
        }
    }
    mod before {
        use super::super::*;
        crate::settings! {
            for { a: "A" in "Group 1", b: "B" in "Group 2" }
            pub struct Half(half) { level: f32 = amount(&format!("{half} Level"), if half == "A" { 1.0 } else { 0.0 }), on: bool = button(&format!("{half} On"), true) }
            pub struct Patch { drive: f32 = amount("Drive", 0.5), tune: f32 = amount("Tune", 0.0) }
            with { halves: [Half; 2] = |read: &mut dyn FnMut(usize) -> f32| [0, 1].map(|n| Half::of(|i| read(Half::at(n, i)))) }
        }
        #[test]
        fn copies_can_come_first() {
            let params = SynthParams::default();
            let all = super::listed(&params, IDS);
            assert_eq!(all, ["a_level/Group 1/A Level", "a_on/Group 1/A On", "b_level/Group 2/B Level", "b_on/Group 2/B On", "drive//Drive", "tune//Tune"]);
            assert_eq!((Ix::drive as usize, Ix::tune as usize, Half::at(1, 0)), (4, 5, 2));
            let p = Patch::read(&mut |i| i as f32);
            assert_eq!((p.drive, p.tune, p.halves.map(|h| (h.level, h.on))), (4.0, 5.0, [(0.0, true), (2.0, true)]));
        }
    }
}
