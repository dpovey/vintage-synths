//! The TB-303's sound circuits from their lists of parts in `circuits/bassr81`, as its service notes draw them (19 February 1982, page 5), but for the filter, which is
//! `synth_dsp::bass_filter`. Part numbers are printed there. notes/bassr81.md says what each piece is checked against, and which part has another value and why.

pub mod amplifier;
mod amplifier_code;
pub mod control;
mod control_code;
pub mod oscillator;
mod oscillator_code;

use synth_dsp::{board::{Board, END, halves}, parts::Parts};

pub const VT: f64 = synth_dsp::board::VT;
pub const SATURATION: f64 = synth_dsp::board::TRANSISTOR.0;

/// A drawing on these supplies, which are its first two inputs.
fn board() -> Board {
    Board::new(&[("+12", 12.0), ("+5.3", 16.0 / 3.0)])
}

/// The drawing of the amplifier, in two pieces that are solved by themselves: the volume's envelope, which goes with `control`, and what follows the BA662A.
fn amplifier_s() -> [Parts; 2] {
    Parts::read(include_str!("../../../circuits/bassr81/amplifier.txt")).cut([
        "D36 R134 C41 Q32 R130 R132 R123 C42 D35 R133 R131 Q31 R119 C36 R120 D27b",
        "R127 R129 R128 R162 C40 IC15b C38 VR8 R155 C59 Q34 R157 C52 R154 R158 Q33 R160 R153 R136 C53 C56 R161 R165",
    ], &[
        ("C21 R121 C22b R122 R124 R126 C37", "the way in, which loads the filter: `bass_filter::Loaded`"),
        ("IC15 R125", "the BA662A is a formula, whose inputs take no current: `Amplifier::next`"),
    ])
}

#[cfg(test)]
mod tests;
