//! How loud the guitar is in volts. The pedals calculate in volts, with 1 V at 1.0; an interface sends a share of its own full scale.

use crate::io::Device;
use serde::{Deserialize, Serialize};

/// An interface that says what its instrument input takes at its lowest gain.
pub struct Known {
    pub name: &'static str,
    /// The loudest input, a sine's, at the lowest gain.
    pub dbu: f32,
    /// How it has to be set for that.
    pub gain: &'static str,
    /// The number that it or its program shows at its lowest gain, if it shows one.
    pub least: Option<f32>,
    /// What its device is called in the computer, or a part of that.
    is: &'static [&'static str],
}

/// `notes/pedalboard.md` (Input level) says where each is from.
pub const KNOWN: &[Known] = &[
    Known { name: "Focusrite Scarlett 2i2, 4th gen", dbu: 12.0, gain: "INST on and the gain at its lowest, +7 dB", least: Some(7.0), is: &["Scarlett 2i2"] },
    Known { name: "Focusrite Scarlett Solo, 4th gen", dbu: 12.0, gain: "INST on and the gain at its lowest", least: None, is: &["Scarlett Solo"] },
    Known { name: "Universal Audio Volt 2, 2nd gen", dbu: 12.5, gain: "INST on and the gain at its lowest", least: None, is: &["Volt 2"] },
    Known { name: "MOTU M2", dbu: 16.0, gain: "the gain at its lowest", least: None, is: &["M2"] },
    Known { name: "Zoom L-12", dbu: 10.0, gain: "Hi-Z on and GAIN at its lowest, +6 dB", least: Some(6.0), is: &["L-12"] },
    Known { name: "Zoom L12next", dbu: 14.0, gain: "Hi-Z on and GAIN at its lowest, 0 dB", least: Some(0.0), is: &["L12next"] },
];

/// The peak of an open chord played hard, at the bridge pickup: 850 mV in Rod Elliott's table (sound-au.com/articles/guitar-voltage.htm).
pub const HARD: f32 = 0.85;

/// The softest that a hard chord can come in, as a share of full scale: -30 dB. At an input that takes +24 dBu, about the most there is, 0.55 V gives that.
/// What is softer may be hum, and would be raised by more than any input needs.
pub const SOFTEST: f32 = 0.0316;

/// The volts at the peak of a sine of so many dBu.
pub fn volts(dbu: f32) -> f32 {
    0.6_f32.sqrt() * 10.0_f32.powf(dbu / 20.0) * std::f32::consts::SQRT_2
}

/// How the player has said what the interface's full scale stands for.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Level {
    /// One of `KNOWN`, by name, and its gain above its lowest, in dB.
    Known(String, f32),
    /// Measured or set by hand: the factor in dB.
    Own(f32),
}

impl Default for Level {
    fn default() -> Self {
        Level::Known(KNOWN[0].name.into(), 0.0)
    }
}

pub const TRIM: std::ops::RangeInclusive<f32> = -20.0..=50.0;

impl Level {
    /// For a device that `KNOWN` has.
    pub fn of(device: &Device) -> Option<Self> {
        // whole words only: "M2" is also the end of other names
        let named = |n: &str| device.name.match_indices(n).any(|(i, _)| {
            let apart = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
            apart(device.name[..i].chars().next_back()) && apart(device.name[i + n.len()..].chars().next())
        });
        KNOWN.iter().find(|k| k.is.iter().any(|n| named(n))).map(|k| Level::Known(k.name.into(), 0.0))
    }

    /// With a name that `KNOWN` has now. A table that changes leaves old names in the settings; they count as the first.
    pub fn named_now(self) -> Self {
        match self {
            Level::Known(name, gain) if !KNOWN.iter().any(|k| k.name == name) => Level::Known(KNOWN[0].name.into(), gain),
            l => l,
        }
    }

    /// dB from the interface's full scale to 1 V.
    pub fn trim(&self) -> f32 {
        let db = match self {
            Level::Known(name, gain) => 20.0 * volts(KNOWN.iter().find(|k| k.name == name).unwrap_or(&KNOWN[0]).dbu - gain).log10(),
            Level::Own(db) => *db,
        };
        if db.is_finite() { db.clamp(*TRIM.start(), *TRIM.end()) } else { 0.0 }
    }
}

/// What came of measuring.
#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    /// This level, from a loudest chord of so much of full scale.
    Level(Level, f32),
    /// Nothing that could be a guitar played hard; the loudest there was.
    Soft(f32),
    /// The interface's input was full.
    Full,
}

impl Found {
    /// From the loudest that a hard chord gave, as a share of full scale.
    pub fn of(peak: f32) -> Self {
        if peak >= 0.99 { Found::Full } else if peak < SOFTEST { Found::Soft(peak) } else { Found::Level(Level::Own(20.0 * (HARD / peak).log10()), peak) }
    }
}

/// Whether this input carries what the device itself plays, a mixer's main mix: then what we play comes back to us.
pub fn own_mix(device: &Device, input: usize) -> bool {
    let n = device.inputs.len();
    let named = device.inputs.get(input).is_some_and(|c| { let c = c.to_lowercase(); ["master", "mix", "loopback"].iter().any(|w| c.contains(w)) });
    // Zoom's mixers send twelve channels and then the master; an L12next that is set to Stereo Mix sends only that
    let zoom = device.name.contains("L-12") || device.name.contains("L12next");
    named || zoom && (n == 14 && input >= 12 || n == 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::made_up::Nature;

    #[test]
    fn the_gain_that_is_set_takes_from_what_full_scale_stands_for() {
        let at = |gain| Level::Known(KNOWN[0].name.into(), gain).trim();
        // +12 dBu is 4.36 V at its peak
        assert!((at(0.0) - 12.8).abs() < 0.05 && (at(0.0) - at(20.0) - 20.0).abs() < 1e-3, "{} and {}", at(0.0), at(20.0));
    }

    #[test]
    fn a_name_from_another_table_becomes_one_of_this() {
        let old = Level::Known("Focusrite Scarlett Solo or 2i2, 4th gen".into(), 7.0);
        assert_eq!((old.clone().named_now(), old.trim()), (Level::Known(KNOWN[0].name.into(), 7.0), old.clone().named_now().trim()));
        for l in [Level::Known(KNOWN[4].name.into(), 3.0), Level::Own(5.0)] { assert_eq!(l.clone().named_now(), l) }
    }

    #[test]
    fn a_device_is_known_by_whole_words() {
        let of = |name: &str| Level::of(&Nature::new(name, 2, 2, 48000.0).device).map(|l| match l { Level::Known(n, g) => (n, g), _ => panic!() });
        for (name, known) in [("Scarlett 2i2 USB", 0), ("Scarlett Solo 4th Gen", 1), ("Volt 2", 2), ("M2", 3), ("ZOOM L-12 Driver", 4), ("L12next", 5)] {
            assert_eq!(of(name), Some((KNOWN[known].name.into(), 0.0)), "{name}");
        }
        for name in ["Scarlett 18i20", "Volt 276", "OP-M2000", "KM2", "Digitakt", "L-120"] { assert_eq!(of(name), None, "{name}") }
    }

    #[test]
    fn a_mixers_own_mix_is_marked() {
        let own = |name: &str, n: usize| (0..n).filter(|c| own_mix(&Nature::new(name, n, 2, 48000.0).device, *c)).collect::<Vec<_>>();
        assert_eq!(own("ZOOM L-12", 14), [12, 13]);
        assert_eq!(own("L12next", 2), [0, 1], "it is set to Stereo Mix");
        assert_eq!(own("Scarlett 2i2 USB", 2), [0; 0]);
        let mut d = Nature::new("Desk", 3, 2, 48000.0).device;
        d.inputs = ["Vocal".into(), "Main Mix L".into(), "Loopback".into()].into();
        assert!(!own_mix(&d, 0) && own_mix(&d, 1) && own_mix(&d, 2));
    }

    #[test]
    fn what_was_played_gives_a_level_only_if_it_can_be_a_guitar() {
        assert_eq!((Found::of(0.004), Found::of(1.0)), (Found::Soft(0.004), Found::Full));
        for peak in [SOFTEST, 0.1, 0.9] {
            let Found::Level(l, p) = Found::of(peak) else { panic!() };
            assert!(p == peak && l.trim() < 29.0 && (peak * 10.0_f32.powf(l.trim() / 20.0) - HARD).abs() < 1e-3);
        }
    }
}
