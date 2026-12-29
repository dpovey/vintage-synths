//! What the two machines hold: their sounds as the values in the memory, and for each which circuits it goes through, what it stops, and which
//! control, pattern row, output and key are its own.

use std::sync::OnceLock;
use synth_dsp::companded;

pub const MACHINES: usize = 2;
/// Volume controls of a machine, at most: ten cards, fifteen channels.
pub const STRIPS: usize = 15;
/// Tuning controls of a machine, at most.
pub const TUNES: usize = 10;
/// The separate outputs, by drum, so that a drum keeps its own whichever machine plays.
pub const OUTPUTS: &[&str] = &[
    "Bass", "Snare", "Rim Shot", "Hi-Hat", "Hi Tom", "Mid Tom", "Lo Tom", "Ride", "Crash", "Claps", "Shaker", "Tambourine", "Cowbell", "Claves", "Congas", "Timbale",
];
/// The rows of a pattern after the accents.
pub const DRUMS: usize = 18;

/// The analog part behind the converter.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Filter {
    /// The voice card's six fixed poles, with the resistors of the bass and tom cards or with those of all others.
    Dark,
    Bright,
    /// Four poles that a stroke opens and that close again: where they are at rest and at their highest, in Hz.
    Sweep(f32, f32),
    /// One pole, in Hz.
    Pole(f32),
    None,
}
/// How it fades besides what is in the memory.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fade {
    None,
    /// The amplifier of machine 2's hi-hat, closing by itself or as fast as HIHAT DECAY says.
    Slow,
    Knob,
}

pub struct Sound {
    pub machine: usize,
    /// For whoever reads the tests.
    #[allow(dead_code)]
    pub name: &'static str,
    codes: &'static [u8],
    /// Values a second with TUNE in the middle.
    pub clock: f32,
    pub filter: Filter,
    pub fade: Fade,
    /// Its volume and pan, and its tuning.
    pub strip: usize,
    pub tune: usize,
    /// It stops the others of its machine with the same number.
    pub circuit: u8,
    /// Its place in `OUTPUTS`.
    pub out: usize,
    /// The key it is shown by.
    pub key: u8,
}
impl Sound {
    /// A closed, accented or open hi-hat: they stop each other whatever else may ring on.
    pub fn hat(&self) -> bool {
        self.out == 3
    }
    /// A pressed key chokes it, as fingers do on a cymbal.
    pub fn metal(&self) -> bool {
        matches!(self.out, 3 | 7 | 8)
    }
}

macro_rules! memory {
    ($name:literal) => { include_bytes!(concat!("../sounds/", $name, ".bin")) };
}
/// Semitones that a tom card's second and third button are below its first, by the resistors on the card.
const SECOND: f32 = -2.81;
const THIRD: f32 = -5.27;
const DMX: f32 = 24_000.0;

const fn one(name: &'static str, codes: &'static [u8], clock: f32, filter: Filter, strip: usize, out: usize, key: u8) -> Sound {
    Sound { machine: 0, name, codes, clock, filter, fade: Fade::None, strip, tune: strip, circuit: strip as u8, out, key }
}
#[allow(clippy::too_many_arguments)]
const fn two(name: &'static str, codes: &'static [u8], clock: f32, filter: Filter, strip: usize, tune: usize, circuit: u8, out: usize, key: u8) -> Sound {
    Sound { machine: 1, name, codes, clock, filter, fade: Fade::None, strip, tune, circuit, out, key }
}
const fn fading(s: Sound, fade: Fade) -> Sound {
    Sound { fade, ..s }
}

/// The clock that eight of machine 2's sounds share, and its tuning control, a trimmer inside.
const SHARED: f32 = 24_920.0;
pub const TRIMMER: usize = 6;
const KICK: Filter = Filter::Sweep(1_400.0, 100_000.0);
const TOM: Filter = Filter::Sweep(650.0, 46_000.0);
const SNARE: Filter = Filter::Pole(23_700.0);

use Filter::{Bright, Dark};
/// Machine 2's two hi-hats share a memory, as do its three toms.
pub static SOUNDS: [Sound; 40] = [
    one("Bass", memory!("kick"), DMX, Dark, 0, 0, 36),
    one("Snare", memory!("snare"), DMX, Bright, 1, 1, 38),
    one("Closed Hi-Hat", memory!("hat-closed"), DMX, Bright, 2, 3, 42),
    one("Accent Hi-Hat", memory!("hat-accent"), DMX, Bright, 2, 3, 44),
    one("Open Hi-Hat", memory!("hat-open"), DMX, Bright, 2, 3, 46),
    one("Tom 1", memory!("tom-high"), DMX, Dark, 3, 4, 50),
    one("Tom 2", memory!("tom-high"), DMX * semis(SECOND), Dark, 3, 4, 48),
    one("Tom 3", memory!("tom-high"), DMX * semis(THIRD), Dark, 3, 5, 47),
    one("Tom 4", memory!("tom-mid"), DMX, Dark, 4, 5, 45),
    one("Tom 5", memory!("tom-mid"), DMX * semis(SECOND), Dark, 4, 6, 43),
    one("Tom 6", memory!("tom-low"), DMX, Dark, 4, 6, 41),
    one("Ride", memory!("ride"), DMX, Bright, 5, 7, 51),
    one("Crash", memory!("crash"), DMX, Bright, 5, 8, 49),
    one("Tambourine", memory!("tambourine"), DMX, Bright, 6, 11, 54),
    one("Rim Shot", memory!("rimshot"), DMX, Bright, 6, 2, 37),
    one("Shaker", memory!("shaker"), DMX, Bright, 7, 10, 70),
    one("Claps", memory!("clap"), DMX, Bright, 7, 9, 39),
    one("Cowbell", memory!("cowbell"), DMX, Bright, 8, 12, 56),
    one("Clave High", memory!("clave-high"), DMX, Bright, 8, 13, 75),
    one("Clave Low", memory!("clave-low"), DMX, Bright, 8, 13, 77),
    one("Conga High", memory!("conga-high"), DMX, Bright, 9, 14, 62),
    one("Conga Low", memory!("conga-low"), DMX, Bright, 9, 14, 64),
    one("Timbale", memory!("timbale"), DMX, Bright, 9, 15, 65),
    two("Bass", memory!("two/kick"), 25_600.0, KICK, 0, TRIMMER, 0, 0, 36),
    two("Snare", memory!("two/snare"), 23_290.0, SNARE, 1, 0, 1, 1, 38),
    two("Snare, chip 2", memory!("two/snare-2"), 23_290.0, SNARE, 1, 0, 1, 1, 38),
    two("Sidestick", memory!("two/sidestick"), 20_790.0, SNARE, 2, 0, 1, 2, 37),
    fading(two("Closed Hi-Hat", memory!("two/hat"), SHARED, Filter::None, 3, TRIMMER, 2, 3, 42), Fade::Knob),
    fading(two("Open Hi-Hat", memory!("two/hat"), SHARED, Filter::None, 3, TRIMMER, 2, 3, 46), Fade::Slow),
    two("Hi Tom", memory!("two/tom"), 30_890.0, TOM, 4, 1, 3, 4, 50),
    two("Mid Tom", memory!("two/tom"), 22_420.0, TOM, 5, 2, 3, 5, 47),
    two("Lo Tom", memory!("two/tom"), 14_715.0, TOM, 6, 3, 3, 6, 43),
    two("Ride", memory!("two/ride"), SHARED, Filter::None, 7, TRIMMER, 4, 7, 51),
    two("Crash", memory!("two/crash"), SHARED, Filter::None, 8, TRIMMER, 5, 8, 49),
    two("Cabasa", memory!("two/cabasa"), SHARED, Filter::None, 9, TRIMMER, 6, 10, 70),
    two("Tambourine", memory!("two/tambourine"), SHARED, Filter::None, 10, TRIMMER, 7, 11, 54),
    two("Hi Conga", memory!("two/conga-high"), 41_990.0, TOM, 11, 4, 3, 14, 62),
    two("Lo Conga", memory!("two/conga-low"), 25_860.0, TOM, 12, 5, 3, 14, 64),
    two("Cowbell", memory!("two/cowbell"), SHARED, Filter::None, 13, TRIMMER, 8, 12, 56),
    two("Claps", memory!("two/clap"), SHARED, Filter::None, 14, TRIMMER, 9, 9, 39),
];
const COUNT: usize = SOUNDS.len();
/// Machine 2's snare, and the one of its second chip after it.
const CHIP: usize = 24;
const _: () = assert!(SOUNDS[CHIP].machine == 1 && SOUNDS[CHIP].key == 38 && SOUNDS[CHIP + 1].machine == 1 && SOUNDS[CHIP + 1].key == 38);

/// 2^(x/12), as the compiler can work it out.
const fn semis(x: f32) -> f32 {
    let x = x * 0.057_762_265;
    let (mut sum, mut t, mut k) = (1.0, 1.0, 1.0);
    while k < 9.0 {
        t *= x / k;
        sum += t;
        k += 1.0;
    }
    sum
}

/// The key of each row's drum.
pub const KEYS: [u8; DRUMS] = [36, 38, 37, 39, 42, 46, 43, 47, 50, 51, 49, 56, 70, 54, 64, 62, 75, 65];

/// The sound itself, or with the second snare chip in place the one that is on that.
pub fn on_chip(sound: usize, second: bool) -> usize {
    if sound == CHIP && second { CHIP + 1 } else { sound }
}

/// What a row of the pattern plays on each machine, with and without an accent. A row after the accents' is one of these.
pub fn row(machine: usize, drum: usize, accent: bool) -> Option<usize> {
    let key = *KEYS.get(drum)?;
    struck(machine, if key == 42 && accent { 44 } else { key })
}

/// What a key plays, by General MIDI's drum map, with an electronic kit's second zones.
pub fn struck(machine: usize, key: u8) -> Option<usize> {
    let first = match (machine, key) {
        (_, 35) => 36,
        (_, 40) => 38,
        (_, 22) => 42,
        (1, 44) => 42,
        (_, 26) => 46,
        (_, 58) => 43,
        (1, 41) => 43,
        (1, 45) => 47,
        (1, 48) => 50,
        (_, 53 | 59) => 51,
        (_, 52 | 55 | 57) => 49,
        (_, 63) => 62,
        (_, 66) => 65,
        (_, 69 | 82) => 70,
        (_, 76) => 75,
        (_, k) => k,
    };
    SOUNDS.iter().position(|s| s.machine == machine && s.key == first)
}

/// Where a recording stops short, it fades over so many of its last values.
const END: usize = 72;

/// Every sound's values, -1..1.
pub fn memory() -> &'static [Box<[f32]>; COUNT] {
    static M: OnceLock<Box<[Box<[f32]>; COUNT]>> = OnceLock::new();
    M.get_or_init(|| Box::new(std::array::from_fn(|i| {
        let codes = SOUNDS[i].codes;
        codes.iter().enumerate().map(|(k, c)| companded::level(*c) * ((codes.len() - k) as f32 / END as f32).min(1.0)).collect()
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_has_a_key_and_every_row_a_sound_on_the_machines_that_have_it() {
        for (i, s) in SOUNDS.iter().enumerate() {
            let first = struck(s.machine, s.key).unwrap();
            assert!(first == i || on_chip(first, true) == i, "{} of machine {}", s.name, s.machine + 1);
            assert_eq!(on_chip(i, false), i);
        }
        for accent in [false, true] {
            assert!((0..DRUMS).all(|d| row(0, d, accent).is_some()));
            // machine 2 has no claves and no timbale
            assert_eq!((0..DRUMS).filter(|d| row(1, *d, accent).is_none()).collect::<Vec<_>>(), [16, 17]);
            for (m, d) in [(0, 0), (1, 0), (0, 9), (1, 14)] {
                let s = &SOUNDS[row(m, d, accent).unwrap()];
                assert_eq!(s.machine, m);
            }
        }
        assert_eq!(row(0, DRUMS, false), None);
    }

    #[test]
    fn a_full_kit_is_on_sixteen_pads() {
        for m in 0..MACHINES { for key in 36..52 { assert!(struck(m, key).is_some(), "machine {} has nothing on {key}", m + 1) } }
    }

    #[test]
    fn a_drum_has_the_same_output_on_both_machines() {
        for key in 0..128 {
            if let (Some(a), Some(b)) = (struck(0, key), struck(1, key)) {
                // six toms on one, three on the other
                if !(4..=6).contains(&SOUNDS[a].out) { assert_eq!(SOUNDS[a].out, SOUNDS[b].out, "{key}") }
            }
        }
        for s in &SOUNDS { assert!(s.out < OUTPUTS.len() && s.strip < STRIPS && s.tune < TUNES) }
    }

    #[test]
    fn each_recording_begins_at_once_and_ends_in_silence() {
        for (s, m) in SOUNDS.iter().zip(memory()) {
            assert!(m.iter().any(|x| x.abs() == 1.0) && m[m.len() - 1].abs() < 0.01, "{}", s.name);
            assert!(m[..240].iter().any(|x| x.abs() > 0.05), "{} is late", s.name);
        }
        assert!((semis(12.0) - 2.0).abs() < 1e-4 && (semis(THIRD) - (THIRD / 12.0).exp2()).abs() < 1e-5);
    }
}
