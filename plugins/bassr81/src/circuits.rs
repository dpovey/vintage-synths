//! The TB-303's sound circuits from their parts, as its service notes draw them (19 February 1982, page 5), but for the filter, which is
//! `synth_dsp::bass_filter`. Part numbers are printed there. notes/bassr81.md says what each piece is checked against, and which part has another value and why.

pub mod amplifier;
mod amplifier_code;
pub mod control;
mod control_code;
pub mod oscillator;
mod oscillator_code;

use synth_dsp::board::{Board, END, halves};

pub const VT: f64 = synth_dsp::board::VT;
/// The supplies, in volts.
pub const TWELVE: f64 = 12.0;
pub const FIVE: f64 = 16.0 / 3.0;
pub const SATURATION: f64 = synth_dsp::board::TRANSISTOR.0;

/// A drawing on these supplies, which are its first two inputs.
fn board() -> Board {
    Board::new(&[("+12", TWELVE), ("+5.3", FIVE)])
}

#[cfg(test)]
mod tests;
