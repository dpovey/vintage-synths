//! The CA3094 for the circuit solver: an amplifier whose output is a current, whose gain follows the current into its bias pin, and behind it two transistors in a row that
//! follow its output with little to hold them back. By Intersil's data sheet 598.7. A chip such as the CA3080 is the same without the follower: `Circuit::pair` alone.
//!
//! What is left out: that the bases also take a steady half of what they take in all, and that the current of the pair sags a little as the output nears the supply.
use crate::{
    circuit::{Circuit, GROUND, Node},
    solver::Which,
};

/// Twice the volts for each factor e: how far apart the inputs have to be to move the pair's current by three quarters.
const SPREAD: f64 = 2.0 * 0.02585;
/// What the pair divides for each ampere into the bias pin: the sheet's 2200 uS at 100 uA.
pub const PER_BIAS: f64 = 2200e-6 * SPREAD / 100e-6;
/// The current gain of the pair's transistors: the sheet's 0.2 uA into an input at 100 uA.
const GAIN: f64 = 0.5 * PER_BIAS * 100e-6 / 0.2e-6;
/// One transistor for the two of the follower: their gain together near half a milliampere, where the sheet's curve would go on to and the 47 k inside takes most of what the first
/// one gives; and the second one's saturation current, a guess that only moves the volts at `held`.
const FOLLOWER: (f64, f64) = (4e-15, 4000.0);
/// How far below the supply the follower's output stops: the sheet's 3 V with a load of 13 mA, and 0.2 less with a light one. The pair's own stops are a diode's drop above.
const SHORT: f64 = 2.8;
const DROP: f64 = 0.65;
const FLOOR: f64 = 0.2 - DROP;

/// Where a CA3094 is soldered in. Its pin 4 is at ground and pins 7 and 8 at the supply.
pub struct Ca3094 {
    /// Pins 3 and 2.
    pub plus: Node,
    pub minus: Node,
    /// Pin 1, the pair's output, which something has to fill, and pin 6, the follower's.
    pub held: Node,
    pub out: Node,
    /// A source, and how many volts it is held at.
    pub supply: (Node, f64),
}
impl Circuit {
    /// The part whose size is what the pair divides: `PER_BIAS` times the current into pin 5.
    pub fn ca3094(&mut self, c: Ca3094) -> Which {
        let pair = self.pair(c.plus, c.minus, &[(GROUND, c.held, 1.0), (c.plus, GROUND, 0.5 / GAIN), (GROUND, c.minus, 0.5 / GAIN)], PER_BIAS * 100e-6, SPREAD);
        self.limited_between(c.held, FLOOR, c.supply.1 - SHORT + DROP, c.supply, 1e-3);
        self.npn_follower(c.held, c.supply.0, c.out, FOLLOWER.0, FOLLOWER.1);
        pair
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{solver::{In, Out}, steps::Steps};

    /// The sheet's typical chip on 30 V: what the pair gives for a millivolt at several currents, and how far pin 6 goes into 2 k.
    #[test]
    fn it_is_the_data_sheets() {
        let made = |ohms: f64, load: f64| {
            let mut c = Circuit::default();
            let (plus, minus, supply) = (c.source(), c.source(), c.source());
            let (held, out) = (c.node(), c.node());
            c.resistor(held, minus, ohms);
            c.resistor(out, GROUND, load);
            let size = c.ca3094(Ca3094 { plus, minus, held, out, supply: (supply, 30.0) });
            (Steps::<1>::new(&c, &[plus, minus, supply].map(In::Volts), &[Out::Volts(held, GROUND), Out::Volts(out, GROUND), Out::Amps(plus)], 48e3).unwrap(), size)
        };
        for (amps, siemens) in [(10e-6, 220e-6), (100e-6, 2200e-6)] {
            let (mut s, size) = made(1e3, 1e9);
            s.size(size, 0, PER_BIAS * amps);
            let mut at = |x: f64| { for (i, v) in [15.0 + x, 15.0, 30.0].into_iter().enumerate() { s.input(i, 0, v) } for _ in 0..50 { s.process() } s.output(0)[0] };
            let got = (at(5e-4) - at(-5e-4)) / 1e-3 / 1e3;
            println!("{amps}: {got:.2e} S");
            assert!((got / siemens - 1.0).abs() < 0.02);
        }
        for (volts, pin) in [(1.0, 27.2), (-1.0, 0.0)] {
            let (mut s, size) = made(1e9, 2e3);
            s.size(size, 0, PER_BIAS * 100e-6);
            for (i, v) in [15.0 + volts, 15.0, 30.0].into_iter().enumerate() { s.input(i, 0, v) }
            for _ in 0..200 { s.process() }
            let out = s.output(1)[0];
            println!("pin 6 {out:.2} V");
            assert!((out - pin).abs() < 0.25);
        }
    }
}
