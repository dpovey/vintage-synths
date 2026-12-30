//! A high-pass and a four-pole low-pass filter from their parts, for several voices at once: the Jupiter-8's. The module board's drawing, voice A, in
//! Roland's service notes (JP-8, second edition, p. 12), has every value but the chips' insides.
//!
//! The low-pass is an IR3109: four stages, each a pair of transistors that charges 240 pF, and a follower. Each stage turns the sound over and is fed
//! back through 68 k, into 560 ohms, which is what keeps the pairs nearly straight. A BA662 takes the sound after all four back to the first,
//! for the resonance, and some of the input with it, so that the bass stays. 24 dB listens after the fourth stage and 12 dB after the second: the
//! resonance goes round all four either way.
//!
//! The high-pass is another BA662 with 680 pF. Both chips are taken as a plain pair of transistors, and their followers and the FET as perfect.

use crate::{circuit::{Circuit, GROUND, Node}, solver::{In, Out}, steps::Steps};

/// Volts across a pair's bases for each unit of its tanh: twice the thermal voltage.
const PAIR: f64 = 0.0517;
const STAGE: f64 = 240e-12;
const ROUND: f64 = 68e3;
const FOOT: f64 = 560.0;
const HIGH: f64 = 680e-12;
const HIGH_ROUND: f64 = 150e3;
const HIGH_FOOT: f64 = 470.0;
const BACK: f64 = 100e3;
const BACK_FOOT: f64 = 1.5e3;
/// What comes from the mixer when one oscillator is all the way up: 10 V from top to bottom.
pub const VOLTS: f64 = 5.0;

const RESONANCE: usize = 4;
const HIGH_PASS: usize = 5;

/// The circuit, its input, and its outputs after two stages and after four.
fn drawing() -> (Circuit, Node, [Node; 2]) {
    let mut c = Circuit::default();
    let mix = c.source();
    // high-pass: C45A, IC26A, the follower TR19A
    let (high, high_out, high_foot) = (c.node(), c.node(), c.node());
    c.capacitor(mix, high, HIGH);
    c.amplifier(high, high_out, high_out);
    c.resistor(high_out, high_foot, HIGH_ROUND);
    c.resistor(high_foot, GROUND, HIGH_FOOT);
    // low-pass: R145A, and IC27A with R139A to R155A
    let first = c.node();
    c.resistor(high_out, first, 150e3);
    let (mut foot, mut outs) = (first, vec![]);
    for i in 0..4 {
        let (cap, out) = (c.node(), c.node());
        c.resistor(foot, GROUND, FOOT);
        c.capacitor(cap, GROUND, STAGE);
        c.amplifier(cap, out, out);
        c.resistor(foot, out, ROUND);
        c.pair(foot, GROUND, &[(cap, GROUND, 1.0)], 1e-5, PAIR);
        outs.push(out);
        if i < 3 {
            foot = c.node();
            c.resistor(out, foot, ROUND);
        }
    }
    // resonance: IC25A, with C46A, R137A, R138A and R136A from the input, C44A and R135A from the output
    let (a, b, plus, minus, d) = (c.node(), c.node(), c.node(), c.node(), c.node());
    c.capacitor(high_out, a, 0.1e-6);
    c.resistor(a, b, 150e3);
    c.resistor(b, GROUND, 10e3);
    c.resistor(b, plus, BACK);
    c.resistor(plus, GROUND, BACK_FOOT);
    c.capacitor(outs[3], d, 0.47e-6);
    c.resistor(d, minus, BACK);
    c.resistor(minus, GROUND, BACK_FOOT);
    c.pair(plus, minus, &[(GROUND, first, 1.0)], 0.0, PAIR);
    c.pair(high_foot, GROUND, &[(high, GROUND, 1.0)], 0.0, PAIR);
    (c, mix, [outs[1], outs[3]])
}

/// `N` voices of it. Run it oversampled.
#[derive(Clone)]
pub struct JetFilter<const N: usize> {
    pub circuit: Steps<N>,
    sample_rate: f64,
}

impl<const N: usize> JetFilter<N> {
    /// Takes memory, so not on the audio thread.
    pub fn new(sample_rate: f64) -> Self {
        let (c, mix, [two, four]) = drawing();
        let circuit = Steps::new(&c, &[In::Volts(mix)], &[Out::Volts(two, GROUND), Out::Volts(four, GROUND)], sample_rate).expect("the drawing is whole");
        Self { circuit, sample_rate }
    }
    /// What the pair of a stage needs to turn at `hz`, stretched as the trapezoidal rule squeezes it.
    fn amperes(&self, hz: f64, farads: f64, share: f64) -> f64 {
        let w = 2.0 * self.sample_rate * (std::f64::consts::PI * hz.min(0.45 * self.sample_rate) / self.sample_rate).tan();
        w * farads * PAIR / share
    }
    /// For the next sample of one voice. `x` in volts at the mixer. `back`: how much goes round, which rings from about 4.
    #[inline]
    pub fn set(&mut self, voice: usize, x: f64, high_hz: f64, hz: f64, back: f64) {
        let low = self.amperes(hz, STAGE, FOOT / (ROUND + 2.0 * FOOT));
        for i in 0..4 { self.circuit.size(i, voice, low) }
        self.circuit.size(RESONANCE, voice, back * PAIR * (BACK + BACK_FOOT) / (BACK_FOOT * ROUND));
        let high = self.amperes(high_hz, HIGH, HIGH_FOOT / (HIGH_ROUND + HIGH_FOOT));
        self.circuit.size(HIGH_PASS, voice, high);
        self.circuit.input(0, voice, x);
    }
    /// After two stages, and after four, in volts.
    #[inline]
    pub fn process(&mut self) -> [[f64; N]; 2] {
        self.circuit.process();
        [self.circuit.output(0), self.circuit.output(1)]
    }
}

#[cfg(test)]
mod tests;
