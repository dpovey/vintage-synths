//! A phaser of about 1975 in a small orange box, the milder brother of `ninety`: two stages instead of four, so one notch, and transistors that get half of what they see back at their
//! gates, which keeps them from bending the sound. After the circuit, solved part by part; `notes/phase-mx75.md` says which value is from where, and what is ours.
//!
//! What sweeps, steps and rests it is `ninety`'s; the circuits are its own.
use super::*;
use ninety::Ninety;

#[path = "fortyfive_circuit.rs"]
mod circuit;

/// What the circuit's pot goes from and to.
pub const SPEED: [f32; 2] = [0.139, 7.77];
pub const TAIL_S: f32 = ninety::TAIL_S;

pub const INFO: Info = Info {
    id: "fortyfive",
    name: "Phase",
    knobs: &[Knob { id: "speed", name: "Speed", min: SPEED[0], max: SPEED[1], default: 0.6, power: 3.0, unit: Unit::Hertz }],
    make: |sr| Box::new(new(sr)),
};
fn new(sr: f32) -> Ninety {
    Ninety::of(sr, INFO.knobs[0].default, circuit::oscillator, circuit::path)
}

#[cfg(test)]
#[path = "fortyfive_tests.rs"]
mod tests;
