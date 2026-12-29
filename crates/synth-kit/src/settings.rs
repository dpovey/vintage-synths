//! The scales of the machines' controls, for a `settings!` table: a drum's volume, tuning and pan, the rows of a pattern, and how the pattern runs.

use crate::voice::PARTS;
use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::rhythm::{Rhythm, Vary};
use synth_plugin::settings::{Setting, amount};

pub const STEPS: usize = 16;
pub const SCALES: &[&str] = &["1/8T", "1/16T", "1/16", "1/32"];
/// How long a step is, in beats.
const BEATS: [f64; 4] = [1.0 / 3.0, 1.0 / 6.0, 0.25, 0.125];
/// The DMX's six, as it shows them, and how many of its 48 ticks to a beat the first of two notes gets of theirs. The LinnDrum has the same ones.
pub const SWINGS: &[&str] = &["50%", "54%", "58%", "62%", "66%", "71%"];
const TICKS: [f64; 6] = [24.0, 26.0, 28.0, 30.0, 32.0, 34.0];
pub const EVERY: &[&str] = &["Off", "16", "12", "8", "4", "2"];
pub const PART_NAMES: [&str; PARTS] = ["Pattern A", "Pattern B", "Fill"];

/// How hard a panel's button strikes, of 127: the three strengths of those that share a sound, 12 and 6 dB down and full, and one that has its sound alone.
pub const SOFT: u8 = 64;
pub const HALF: u8 = 90;
pub const FULL: u8 = 127;
pub const ONE: u8 = 110;

/// A drum's volume. They start as a mix, with drums and claps in front.
pub fn level(drum: &str, default: f32) -> Setting<f32> {
    amount(&format!("{drum} Level"), default)
}
/// How far its clock is from where the sound was made, in semitones.
pub fn tune(drum: &str) -> Setting<f32> {
    FloatParam::new(format!("{drum} Tune"), 0.0, FloatRange::Linear { min: -12.0, max: 12.0 })
        .with_unit(" st")
        .with_value_to_string(Arc::new(|v| format!("{:+.1}", if v.abs() < 0.05 { 0.0 } else { v })))
        .into()
}
/// From -1, left, to 1.
pub fn pan(drum: &str, default: f32) -> Setting<f32> {
    FloatParam::new(format!("{drum} Pan"), default, FloatRange::Linear { min: -1.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| match (v * 100.0).round() {
            0.0 => "Centre".into(),
            v if v < 0.0 => format!("L {}", -v),
            v => format!("R {v}"),
        }))
        .with_string_to_value(Arc::new(|t| {
            let t = t.trim().to_uppercase();
            let (sign, n) = match t.split_at_checked(1)? { ("C", _) => return Some(0.0), ("L", n) => (-0.01, n), ("R", n) => (0.01, n), _ => (0.01, t.as_str()) };
            Some(sign * n.trim().parse::<f32>().ok()?)
        }))
        .into()
}
/// A row of a pattern, as text `x..x`. Its bit 0 is step 1.
pub fn row(part: &str, name: &str) -> Setting<usize> {
    IntParam::new(format!("{part} {name}"), 0, IntRange::Linear { min: 0, max: (1 << STEPS) - 1 })
        .with_value_to_string(Arc::new(|v| (0..STEPS).map(|i| if v >> i & 1 == 1 { 'x' } else { '.' }).collect()))
        .with_string_to_value(Arc::new(|t| {
            let t = t.trim();
            (t.len() <= STEPS && t.bytes().all(|c| matches!(c, b'x' | b'X' | b'.' | b'-')))
                .then(|| t.bytes().enumerate().map(|(i, c)| (matches!(c, b'x' | b'X') as i32) << i).sum())
        }))
        .into()
}
pub fn tempo() -> Setting<f32> {
    FloatParam::new("Tempo", 112.0, FloatRange::Linear { min: 40.0, max: 300.0 }).with_unit(" BPM").with_value_to_string(formatters::v2s_f32_rounded(0)).into()
}
pub fn last() -> Setting<usize> {
    IntParam::new("Last Step", STEPS as i32, IntRange::Linear { min: 1, max: STEPS as i32 }).into()
}

/// What the switches for the last step, the step length (`SCALES`), the pattern that plays and the fills (`EVERY`) come to.
pub fn rhythm(last: usize, scale: usize, vary: usize, every: usize) -> Rhythm {
    Rhythm {
        len: last.clamp(1, STEPS),
        beats: BEATS[scale.min(3)],
        vary: [Vary::A, Vary::Turns, Vary::B][vary.min(2)],
        every: [0, 16, 12, 8, 4, 2][every.min(5)],
    }
}
/// How far the second of two notes is late, and how many steps the two are. Triplets have no second of two, so they stay even.
pub fn swing(setting: usize, sixteenths: bool, scale: usize) -> (f64, u32) {
    let steps = (if sixteenths { 0.5 } else { 1.0 } / BEATS[scale.min(3)]).round() as u32;
    if scale < 2 { (0.0, 2) } else { (TICKS[setting.min(5)] / 48.0 - 0.5, steps) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swing_has_the_originals_six_and_leaves_triplets_alone() {
        // as the DMX printed them: 66.7 is 66, and 70.8 is 71
        for (shown, ticks) in SWINGS.iter().zip(TICKS) { assert!((shown.trim_end_matches('%').parse::<f64>().unwrap() - ticks / 0.48).abs() < 0.7, "{shown}") }
        assert_eq!([swing(0, true, 2), swing(0, false, 3)].map(|s| s.0), [0.0; 2]);
        assert!((swing(4, true, 2).0 - 1.0 / 6.0).abs() < 1e-12);
        // two sixteenths or two eighths, in sixteenths and in thirty-seconds
        assert_eq!([(true, 2), (false, 2), (true, 3), (false, 3)].map(|(on, scale)| swing(1, on, scale).1), [2, 4, 4, 8]);
        for on in [false, true] { assert_eq!([swing(5, on, 0).0, swing(5, on, 1).0], [0.0; 2]) }
    }
}
