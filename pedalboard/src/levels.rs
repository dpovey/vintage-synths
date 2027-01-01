//! How loud the guitar is in volts. The pedals calculate in volts, with 1 V at 1.0; an interface sends a share of its own full scale.

use crate::io::Device;
use serde::{Deserialize, Serialize};

/// An interface that says what its instrument input takes at its lowest gain.
pub struct Known {
    pub name: &'static str,
    /// The loudest input, a sine's, at the lowest gain.
    pub dbu: f32,
    /// What the lowest gain is called on it.
    pub gain: &'static str,
    /// What its device is called in the computer.
    is: &'static [&'static str],
}

/// `notes/pedalboard.md` (Input level) says where each is from.
pub const KNOWN: &[Known] = &[
    Known { name: "Focusrite Scarlett Solo or 2i2, 4th gen", dbu: 12.0, gain: "INST on, gain at 0", is: &["Scarlett Solo", "Scarlett 2i2"] },
    Known { name: "Universal Audio Volt 2, 2nd gen", dbu: 12.5, gain: "INST on, gain at its lowest", is: &["Volt 2"] },
    Known { name: "MOTU M2", dbu: 16.0, gain: "gain at its lowest", is: &["M2"] },
    Known { name: "Zoom L-12", dbu: 10.0, gain: "Hi-Z on, GAIN at +6 dB", is: &["L-12"] },
    Known { name: "Zoom L12next", dbu: 14.0, gain: "Hi-Z on, GAIN at 0 dB", is: &["L12next"] },
];

/// The peak of an open chord played hard, at the bridge pickup: 850 mV in Rod Elliott's table (sound-au.com/articles/guitar-voltage.htm).
pub const HARD: f32 = 0.85;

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
        KNOWN.iter().find(|k| k.is.iter().any(|n| device.name.contains(n))).map(|k| Level::Known(k.name.into(), 0.0))
    }

    /// dB from the interface's full scale to 1 V.
    pub fn trim(&self) -> f32 {
        let db = match self {
            Level::Known(name, gain) => 20.0 * volts(KNOWN.iter().find(|k| k.name == name).unwrap_or(&KNOWN[0]).dbu - gain).log10(),
            Level::Own(db) => *db,
        };
        if db.is_finite() { db.clamp(*TRIM.start(), *TRIM.end()) } else { 0.0 }
    }

    /// From the loudest that a hard chord gave, as a share of full scale. None if that was next to nothing.
    pub fn measured(peak: f32) -> Option<Self> {
        (peak > 0.001).then(|| Level::Own((20.0 * (HARD / peak).log10()).clamp(*TRIM.start(), *TRIM.end())))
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
