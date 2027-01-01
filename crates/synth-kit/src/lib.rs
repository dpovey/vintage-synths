//! What the sampled drum machines here share. A machine is a list of sounds, each with the values in its memory, its clock, the circuits it goes
//! through, what it stops, and which control, output and key are its own. `voice` plays it, and `settings` has the scales of its controls.

// for the tests, which read the plug-ins' own lists of sounds
#[cfg(test)]
extern crate self as synth_kit;

mod circuit;
pub mod settings;
pub mod voice;

use std::sync::OnceLock;
use synth_dsp::companded;

/// Volume controls of a machine, at most.
pub const STRIPS: usize = 15;
/// Tuning controls, at most.
pub const TUNES: usize = 10;
/// Separate outputs, at most.
pub const OUTPUTS: usize = 16;
/// The rows of a pattern after the accents, at most.
pub const DRUMS: usize = 18;

/// The analog part behind the converter.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Filter {
    /// A voice card's six fixed poles, with the resistors of the bass and tom cards or with those of all others.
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
    /// The amplifier of a hi-hat, closing by itself or as fast as a knob says.
    Slow,
    Knob,
}

#[derive(Clone, Copy)]
pub struct Sound {
    /// For whoever reads the tests.
    pub name: &'static str,
    /// The memory: 8 bits a value, companded.
    pub codes: &'static [u8],
    /// Values a second with TUNE in the middle.
    pub clock: f32,
    pub filter: Filter,
    pub fade: Fade,
    /// Its volume and pan, and its tuning.
    pub strip: usize,
    pub tune: usize,
    /// It stops the others with the same number.
    pub circuit: u8,
    /// Its place among the outputs.
    pub out: usize,
    /// The key it is shown by.
    pub key: u8,
}
impl Sound {
    /// A closed, accented or open hi-hat: they stop each other whatever else may ring on.
    pub fn hat(&self) -> bool {
        matches!(self.key, 42 | 44 | 46)
    }
    /// A pressed key chokes it, as fingers do on a cymbal.
    pub fn metal(&self) -> bool {
        self.hat() || matches!(self.key, 49 | 51)
    }
}

pub struct Machine {
    /// Two in a row with the same key are one drum's two chips, of which a switch picks one.
    pub sounds: &'static [Sound],
    /// The key of the drum in each row of a pattern, after the accents'.
    pub rows: &'static [u8],
    /// The one pole of the output stage, in Hz, if it has one.
    pub stage: Option<f32>,
    values: OnceLock<Vec<Box<[f32]>>>,
}
impl Machine {
    pub const fn new(sounds: &'static [Sound], rows: &'static [u8], stage: Option<f32>) -> Self {
        assert!(rows.len() <= DRUMS);
        let mut i = 0;
        while i < sounds.len() {
            assert!(sounds[i].strip < STRIPS && sounds[i].tune < TUNES && sounds[i].out < OUTPUTS);
            i += 1;
        }
        Self { sounds, rows, stage, values: OnceLock::new() }
    }

    /// What a key plays, by General MIDI's drum map, with an electronic kit's second zones. A key without a drum of its own plays the nearest one.
    pub fn struck(&self, key: u8) -> Option<usize> {
        let first = match key {
            35 => 36,
            40 => 38,
            22 => 42,
            26 => 46,
            58 => 43,
            53 | 59 => 51,
            52 | 55 | 57 => 49,
            63 => 62,
            66 => 65,
            69 | 82 => 70,
            76 => 75,
            k => k,
        };
        let near = match first { 44 => 42, 41 => 43, 45 => 47, 48 => 50, k => k };
        let has = |key: u8| self.sounds.iter().position(|s| s.key == key);
        has(first).or_else(|| has(near))
    }
    /// What a row of the pattern plays, with and without an accent. A row after the accents' is one of these.
    pub fn row(&self, drum: usize, accent: bool) -> Option<usize> {
        let key = *self.rows.get(drum)?;
        self.struck(if key == 42 && accent { 44 } else { key })
    }
    /// The sound itself, or with the second chip in place the one that is on that.
    pub fn on_chip(&self, sound: usize, second: bool) -> usize {
        let twin = second && self.sounds.get(sound + 1).is_some_and(|s| s.key == self.sounds[sound].key);
        sound + twin as usize
    }

    /// Every sound's values, -1..1.
    pub fn memory(&self) -> &[Box<[f32]>] {
        self.values.get_or_init(|| self.sounds.iter().map(|s| {
            s.codes.iter().enumerate().map(|(k, c)| companded::level(*c) * ((s.codes.len() - k) as f32 / END as f32).min(1.0)).collect()
        }).collect())
    }
}
/// Where a recording stops short, it fades over so many of its last values.
const END: usize = 72;

/// 2^(x/12), as the compiler can work it out.
pub const fn semis(x: f32) -> f32 {
    let x = x * 0.057_762_265;
    let (mut sum, mut t, mut k) = (1.0, 1.0, 1.0);
    while k < 9.0 {
        t *= x / k;
        sum += t;
        k += 1.0;
    }
    sum
}

/// The two machines there are.
#[cfg(test)]
mod dmx {
    include!("../../../plugins/drumob80/src/sounds.rs");
}
#[cfg(test)]
mod linn {
    include!("../../../plugins/druml82/src/sounds.rs");
}

#[cfg(test)]
mod tests {
    use super::*;

    pub static MACHINES: [&Machine; 2] = [&dmx::MACHINE, &linn::MACHINE];

    #[test]
    fn every_sound_has_a_key_and_every_row_a_sound() {
        for m in MACHINES {
            for (i, s) in m.sounds.iter().enumerate() {
                let first = m.struck(s.key).unwrap();
                assert!(first == i || m.on_chip(first, true) == i, "{}", s.name);
                assert_eq!(m.on_chip(i, false), i);
            }
            for accent in [false, true] { assert!((0..m.rows.len()).all(|d| m.row(d, accent).is_some())) }
            assert_eq!(m.row(m.rows.len(), false), None);
        }
    }

    #[test]
    fn a_full_kit_is_on_sixteen_pads() {
        for m in MACHINES { for key in 36..52 { assert!(m.struck(key).is_some(), "nothing on {key}") } }
    }

    #[test]
    fn each_recording_begins_at_once_and_ends_in_silence() {
        for m in MACHINES {
            for (s, m) in m.sounds.iter().zip(m.memory()) {
                assert!(m.iter().any(|x| x.abs() == 1.0) && m[m.len() - 1].abs() < 0.01, "{}", s.name);
                assert!(m[..240].iter().any(|x| x.abs() > 0.05), "{} is late", s.name);
            }
        }
    }

    #[test]
    fn the_compiler_works_out_semitones() {
        for x in [-12.0f32, -5.27, -2.81, 0.0, 12.0] { assert!((semis(x) - (x / 12.0).exp2()).abs() < 1e-4) }
    }
}

#[test]
fn planted_fault() {
    assert_eq!(1 + 1, 3);
}
