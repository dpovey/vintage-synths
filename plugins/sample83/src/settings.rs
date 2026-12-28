//! The parameters: a table for a sound's own, of which there are eight sets, and the ones they share.

use nih_plug::prelude::*;
use synth_plugin::controls::*;
use synth_samples::SEGMENTS;

pub const SETS: usize = 8;

macro_rules! table {
    ($($n:literal)*; $($id:ident $make:expr),* $(,)?; $($gid:ident $gmake:expr),* $(,)?) => {
        /// A sound's own, in this order from `n * OF` on.
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum Of { $($id),* }
        pub const OF: usize = [$(stringify!($id)),*].len();
        /// The others, from `SETS * OF` on.
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum Global { $($gid),* }
        pub const GLOBALS: usize = [$(stringify!($gid)),*].len();

        pub const IDS: &[&str] = &{
            let mut all = [""; SETS * OF + GLOBALS];
            let sets: [[&str; OF]; SETS] = table!(@sets $($n)*; $($id)*);
            let mut n = 0;
            while n < SETS {
                let mut i = 0;
                while i < OF {
                    all[n * OF + i] = sets[n][i];
                    i += 1;
                }
                n += 1;
            }
            let more = [$(stringify!($gid)),*];
            let mut i = 0;
            while i < GLOBALS {
                all[SETS * OF + i] = more[i];
                i += 1;
            }
            all
        };

        pub struct Settings { of: [[Any; OF]; SETS], all: [Any; GLOBALS] }
        impl Default for Settings {
            fn default() -> Self {
                let name = |n: usize, s: &str| format!("{} {s}", n + 1);
                Self {
                    of: std::array::from_fn(|n| [$({ let f: fn(&dyn Fn(&str) -> String) -> Any = $make; f(&|s| name(n, s)) }),*]),
                    all: [$({ let f: fn() -> Any = $gmake; f() }),*],
                }
            }
        }
    };
    (@sets $($n:literal)*; $id:tt $($rest:tt)*) => { table!(@go [$($n)*] [$id $($rest)*]) };
    (@go [$($n:literal)*] $ids:tt) => { [$(table!(@one $n $ids)),*] };
    (@one $n:literal [$($id:ident)*]) => { [$(concat!(stringify!($id), "_", $n)),*] };
}

pub enum Any {
    Whole(IntParam),
    Real(FloatParam),
}
impl Any {
    fn ptr(&self) -> ParamPtr {
        match self { Any::Whole(p) => p.as_ptr(), Any::Real(p) => p.as_ptr() }
    }
}
fn whole(name: String, default: i32, min: i32, max: i32) -> Any {
    Any::Whole(IntParam::new(name, default, IntRange::Linear { min, max }))
}
fn named(name: String, default: i32, names: &'static [&'static str]) -> Any {
    Any::Whole(choice(&name, default, names))
}
/// Times in ms, finer where they are short. 0 is as quick as it gets.
fn time(name: String, default: f32, max: f32) -> Any {
    Any::Real(FloatParam::new(name, default, FloatRange::Skewed { min: 0.0, max, factor: FloatRange::skew_factor(-2.4) })
        .with_value_to_string(std::sync::Arc::new(|v| if v >= 1000.0 { format!("{:.2} s", v / 1000.0) } else if v >= 10.0 { format!("{v:.0} ms") } else { format!("{v:.1} ms") }))
        .with_string_to_value(std::sync::Arc::new(|t| {
            let t = t.trim();
            match t.strip_suffix("ms") { Some(n) => n.trim().parse().ok(), None => t.strip_suffix('s').map_or_else(|| t.parse().ok(), |n| n.trim().parse::<f32>().ok().map(|n| n * 1000.0)) }
        })))
}
fn key(name: String, default: i32) -> Any {
    Any::Whole(IntParam::new(name, default, IntRange::Linear { min: 0, max: 127 })
        .with_value_to_string(formatters::v2s_i32_note_formatter()).with_string_to_value(formatters::s2v_i32_note_formatter()))
}

const SWITCH: &[&str] = &["Off", "On"];
const TIMED: &[&str] = &["Once", "Timed"];
const KEYS: &[&str] = &["One Sound", "By Key"];
const FOLLOW: &[&str] = &["Octave", "Key"];
const SLIDES: &[&str] = &["Portamento", "Glissando"];
const PLAYS: &[&str] = &["Pattern", "Song"];
const SOUNDS: &[&str] = &["1", "2", "3", "4", "5", "6", "7", "8"];
const LAST: i32 = SEGMENTS as i32;

table! { 1 2 3 4 5 6 7 8;
    level |n| whole(n("Level"), 255, 0, 255),
    filter |n| whole(n("Filter"), 11, 1, 15),
    attack |n| time(n("Attack"), 0.0, 16383.0),
    damping |n| time(n("Damping"), 200.0, 16383.0),
    looped |n| named(n("Loop"), 0, SWITCH),
    loop_start |n| whole(n("Loop Start"), 1, 1, LAST),
    loop_length |n| whole(n("Loop Length"), LAST, 1, LAST),
    start |n| whole(n("Start Segment"), 1, 1, LAST),
    sustain |n| named(n("Sustain"), 0, SWITCH),
    slur |n| named(n("Slur"), 0, SWITCH),
    timed |n| named(n("Mode"), 0, TIMED),
    time |n| Any::Real(FloatParam::new(n("Time"), 1.6, FloatRange::Skewed { min: 0.05, max: 30.0, factor: FloatRange::skew_factor(-2.0) }).with_unit(" s").with_value_to_string(formatters::v2s_f32_rounded(2))),
    vib_depth |n| whole(n("Vibrato Depth"), 0, 0, 127),
    vib_speed |n| whole(n("Vibrato Speed"), 95, 0, 127),
    touch_level |n| whole(n("Touch to Level"), 40, 0, 100),
    touch_filter |n| whole(n("Touch to Filter"), 0, 0, 14),
    touch_attack |n| time(n("Touch to Attack"), 0.0, 2000.0),
    tune |n| whole(n("Tune"), 0, -48, 48),
    fine |n| whole(n("Fine"), 0, -100, 100),
    low |n| key(n("Lowest Key"), 0),
    high |n| key(n("Highest Key"), 127),
    pan |n| whole(n("Pan"), 0, -100, 100),
    ;
    sound || named("Sound".into(), 0, SOUNDS),
    keys || named("Keyboard".into(), 0, KEYS),
    follow || named("Filter Follows".into(), 0, FOLLOW),
    glide || named("Glide".into(), 0, SWITCH),
    glissando || named("Glide Mode".into(), 0, SLIDES),
    speed || whole("Glide Speed".into(), 80, 0, 127),
    constant || named("Constant Time".into(), 0, SWITCH),
    bend || whole("Bend Range".into(), 2, 0, 12),
    tune || whole("Master Tune".into(), 0, -100, 100),
    filter || Any::Real(FloatParam::new("All Filters", 0.0, FloatRange::Linear { min: -8.0, max: 8.0 }).with_value_to_string(formatters::v2s_f32_rounded(1))),
    volume || Any::Real(amount("Volume", 0.7)),
    run || named("Play".into(), 0, SWITCH),
    plays || named("Plays".into(), 0, PLAYS),
    with_host || named("Play With Song".into(), 1, SWITCH),
    pattern || whole("Pattern".into(), 1, 1, 255),
}

pub const fn of(n: usize, i: Of) -> usize { n * OF + i as usize }
pub const fn all(i: Global) -> usize { SETS * OF + i as usize }

// Safety: the pointers are to fields of `self`, as the trait asks.
unsafe impl Params for Settings {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        IDS.iter().zip(self.of.iter().flatten().chain(&self.all)).enumerate()
            .map(|(i, (id, p))| (id.to_string(), p.ptr(), if i < SETS * OF { format!("Sound {}", i / OF + 1) } else { String::new() })).collect()
    }
}
