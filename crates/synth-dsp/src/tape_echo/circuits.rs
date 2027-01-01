//! Echo-R77's circuits as drawn in the original's service notes, for serial numbers from 764800 on. `notes/echo-r77.md` has the sources, and
//! `scripts/tape_echo_circuit.py` the same circuits typed in a second time, for ngspice.
//!
//! Volts are the machine's own. Where an amplifier runs out of supply, the caller holds its output at `RAIL`.
use super::{board_written, record_written, tone_written};
use crate::{
    circuit::{Circuit, Filter, GROUND, Node},
    solver::{In, Out},
    steps::{Steps, Written},
};

/// How far the amplifiers get on their 14.5 V.
pub(super) const RAIL: f32 = 13.3;
/// Two times 26 mV, for a pair of transistors.
const VT2: f64 = 0.0517;

/// A circuit whose sizes are set from outside: how it was drawn, and its code.
pub(super) struct Drawn {
    pub circuit: Circuit,
    pub inputs: Vec<In>,
    pub outputs: Vec<Out>,
}
impl Drawn {
    fn new(circuit: Circuit, inputs: &[Node], outputs: &[Node]) -> Self {
        Self { circuit, inputs: inputs.iter().map(|n| In::Volts(*n)).collect(), outputs: outputs.iter().map(|n| Out::Volts(*n, GROUND)).collect() }
    }
    fn steps<const N: usize>(&self, code: Written<N>, rate: f64) -> Steps<N> {
        Steps::by(code, &self.circuit, &self.inputs, &self.outputs, rate).expect("a circuit that can be solved")
    }
}

/// IC7's control current for the volts that the motor's speed gives, which are 0 or below.
pub(super) fn treble_amperes(volts: f64) -> f64 { (volts + 13.8).max(0.0) / 10e3 }
/// The recording amplifier, IC5b. Inputs: the mixer's output, and what INTENSITY sends back, at the other side of the amplifier. Output: what drives the head through R15.
/// Its one bending part is IC7, which takes treble out of the feedback and so lifts it, the more so the slower the tape: size 0 is its control current.
pub(super) fn record_drawn() -> Drawn {
    let mut c = Circuit::default();
    let (mix, back) = (c.source(), c.source());
    let (minus, middle, out, head) = (c.node(), c.node(), c.node(), c.node());
    c.resistor(mix, minus, 68e3);
    c.resistor(minus, middle, 27e3);
    c.resistor(middle, out, 27e3);
    c.capacitor(middle, out, 250e-12);
    c.amplifier(back, minus, out);
    let (a, b) = (c.node(), c.node());
    c.resistor(middle, a, 2.2e3);
    c.capacitor(a, b, 3300e-12);
    c.resistor(b, GROUND, 220.0);
    let treble = c.pair(b, GROUND, &[(middle, GROUND, 1.0)], 0.5e-3, VT2);
    c.goes(treble, [RAIL as f64, 0.0].map(|below| treble_amperes(-below)));
    c.capacitor(out, head, 1e-6);
    c.resistor(head, GROUND, 6.8e3);
    Drawn::new(c, &[mix, back], &[head])
}
pub(super) fn record(rate: f64) -> Steps<1> {
    record_drawn().steps(record_written::WRITTEN, rate)
}

/// A play head's own amplifier and IC13a, or IC15a for the sound on sound. The head gives volts by how fast the tape's magnetism changes; the capacitor at the drain
/// makes that a filter that levels off at 14 kHz. Times a gain that the trimmers are there to set.
pub(super) fn play(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let (tape, drain, minus, leg, out) = (c.source(), c.node(), c.node(), c.node(), c.node());
    c.capacitor(tape, drain, 470e-12);
    c.resistor(drain, GROUND, 24e3);
    // R121 behind C39
    let plus = c.node();
    c.capacitor(drain, plus, 0.1e-6);
    c.resistor(plus, GROUND, 220e3);
    c.resistor(minus, leg, 4.7e3);
    c.capacitor(leg, GROUND, 10e-6);
    c.resistor(minus, out, 1e6);
    c.capacitor(minus, out, 2200e-12);
    c.amplifier(plus, minus, out);
    c.build([tape], [out], rate)
}

/// Sizes of the board's moving resistors, in the order that `Pots::ohms` gives them.
pub(super) const POTS: usize = 8;
/// What the knobs and switches set there: INTENSITY, ECHO VOLUME and REVERB VOLUME, all linear, and how far the two noise gates conduct.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pots {
    pub intensity: f64,
    pub echo: f64,
    pub reverb: f64,
    pub gate: f64,
}
impl Pots {
    /// Siemens.
    pub(super) fn sizes(&self) -> [f64; POTS] {
        let pot = |k: f64| [1.0 / (1e4 * (1.0 - k) + 1.0), 1.0 / (1e4 * k + 1.0)];
        let ([a, b], [c, d], [e, f]) = (pot(self.intensity), pot(self.echo), pot(self.reverb));
        let gate = (self.gate / 300.0).max(1e-9);
        [a, b, c, d, e, f, gate, gate]
    }
}
/// How far up VR18 is, which the service notes set by ear: so that the echo starts to run away by itself with INTENSITY between 6 and 7.
pub(super) const RUNAWAY_TRIM: f64 = 0.52;

/// From the amplifiers' outputs to the two sums. Inputs: the echo, the sound on sound, the chorus behind its switch, and the reverb. Outputs: the two sums, what goes back to
/// the recording amplifier, and ECHO VOLUME's wiper, which the spring hears too.
pub(super) fn board_drawn() -> Drawn {
    let mut c = Circuit::default();
    let from: [Node; 4] = std::array::from_fn(|_| c.source());
    let [echo, again, chorus, reverb] = from;
    let (top, back, trim, echo_out) = (c.node(), c.node(), c.node(), c.node());
    let (a, b) = (c.node(), c.node());
    let half = 5e3;
    c.capacitor(echo, top, 0.47e-6);
    c.swept(top, back, half);
    c.swept(back, GROUND, half);
    c.resistor(back, trim, 50e3 * (1.0 - RUNAWAY_TRIM));
    c.resistor(trim, GROUND, 50e3 * RUNAWAY_TRIM);
    c.resistor(trim, GROUND, 100e3);
    c.swept(top, echo_out, half);
    c.swept(echo_out, GROUND, half);
    c.resistor(echo_out, b, 22e3);
    c.resistor(echo_out, GROUND, 470e3);
    let again_out = c.node();
    c.capacitor(again, again_out, 0.1e-6);
    c.resistor(again_out, b, 22e3);
    c.resistor(again_out, GROUND, 100e3);
    let chorus_out = c.node();
    c.capacitor(chorus, chorus_out, 1e-6);
    c.resistor(chorus_out, a, 100e3);
    c.resistor(chorus_out, b, 47e3);
    let (spring, reverb_out) = (c.node(), c.node());
    c.capacitor(reverb, spring, 1e-6);
    c.swept(spring, reverb_out, half);
    c.swept(reverb_out, GROUND, half);
    c.resistor(reverb_out, a, 27e3);
    c.resistor(reverb_out, GROUND, 100e3);
    c.resistor(a, GROUND, 100e3);
    c.resistor(b, GROUND, 220e3);
    c.capacitor(b, GROUND, 470e-12);
    // the noise gates, Q27 and Q28
    for (sum, farads) in [(a, 0.01e-6), (b, 0.027e-6)] {
        let gate = c.node();
        c.capacitor(sum, gate, farads);
        c.swept(gate, GROUND, 300.0);
    }
    Drawn::new(c, &from, &[a, b, trim, echo_out])
}
pub(super) fn board(rate: f64) -> Steps<1> {
    board_drawn().steps(board_written::WRITTEN, rate)
}

/// Siemens for the tone board's two pots, both linear, 0.5 in the middle.
pub(super) fn tone_sizes(bass: f64, treble: f64) -> [f64; 4] {
    let pot = |k: f64| [1.0 / (1e5 * (1.0 - k) + 1.0), 1.0 / (1e5 * k + 1.0)];
    let ([a, b], [c, d]) = (pot(bass), pot(treble));
    [a, b, c, d]
}
/// One side of the tone board and its amplifier, which turns the sound over.
pub(super) fn tone_drawn() -> Drawn {
    let mut c = Circuit::default();
    let (sum, input, minus, out) = (c.source(), c.node(), c.node(), c.node());
    c.capacitor(sum, input, 0.47e-6);
    let (left, bass, right, treble) = (c.node(), c.node(), c.node(), c.node());
    c.resistor(input, left, 10e3);
    c.swept(left, bass, 50e3);
    c.swept(bass, right, 50e3);
    c.resistor(right, out, 10e3);
    c.capacitor(left, bass, 0.022e-6);
    c.capacitor(bass, right, 0.022e-6);
    c.resistor(bass, minus, 47e3);
    c.swept(input, treble, 50e3);
    c.swept(treble, out, 50e3);
    c.capacitor(treble, minus, 0.0015e-6);
    c.capacitor(minus, out, 100e-12);
    c.amplifier(GROUND, minus, out);
    Drawn::new(c, &[sum], &[out])
}
/// Both sides, one voice each.
pub(super) fn tone(rate: f64) -> Steps<2> {
    tone_drawn().steps(tone_written::WRITTEN, rate)
}

/// The jacks. Inputs: the two sides of the effects and the direct sound. Outputs: A, with the direct sound, and B. With a plug in A alone the two are one.
pub(super) fn jacks(joined: bool, rate: f64) -> Filter<3, 2> {
    let mut c = Circuit::default();
    let from: [Node; 3] = std::array::from_fn(|_| c.source());
    let a = c.node();
    let b = if joined { a } else { c.node() };
    for (source, out) in [(from[0], a), (from[1], b)] {
        let (x, y) = (c.node(), c.node());
        c.resistor(source, x, 1.8e3);
        c.capacitor(x, GROUND, 1500e-12);
        c.resistor(x, y, 8.2e3);
        c.capacitor(y, out, 1e-6);
    }
    let x = c.node();
    c.capacitor(from[2], x, 0.47e-6);
    c.resistor(x, GROUND, 100e3);
    c.resistor(x, a, 10e3);
    c.resistor(b, GROUND, 10e3);
    c.build(from, [a, b], rate)
}

/// Between the limiter and the delay chip, and the chip's bias resistor.
pub(super) fn before_chip(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let (input, p, q, r, out, chip) = (c.source(), c.node(), c.node(), c.node(), c.node(), c.node());
    c.resistor(input, p, 22e3);
    c.capacitor(input, p, 6800e-12);
    c.resistor(p, GROUND, 10e3);
    c.resistor(p, q, 10e3);
    c.resistor(q, r, 10e3);
    c.capacitor(q, out, 3300e-12);
    c.capacitor(r, GROUND, 1500e-12);
    c.amplifier(r, out, out);
    c.capacitor(out, chip, 1e-6);
    c.resistor(chip, GROUND, 100e3);
    c.build([input], [chip], rate)
}
/// From the delay chip to the chorus switch. C20 has R59 and the spring's resistor behind it.
pub(super) fn after_chip(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let (chip, n1, n2, n3, n4, out, switch) = (c.source(), c.node(), c.node(), c.node(), c.node(), c.node(), c.node());
    c.resistor(chip, n1, 22e3);
    let leg = c.node();
    c.capacitor(n1, leg, 3300e-12);
    c.resistor(leg, GROUND, 10e3);
    c.resistor(n1, n2, 10e3);
    c.resistor(n2, n3, 10e3);
    c.resistor(n3, n4, 15e3);
    c.capacitor(n2, out, 1500e-12);
    c.capacitor(n3, out, 1500e-12);
    c.capacitor(n4, GROUND, 470e-12);
    c.amplifier(n4, out, out);
    c.capacitor(out, switch, 0.47e-6);
    c.resistor(switch, GROUND, 9.8e3);
    c.build([chip], [switch], rate)
}

/// From the spring to REVERB VOLUME, IC15b.
pub(super) fn after_spring(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let (spring, plus, minus, leg, out) = (c.source(), c.node(), c.node(), c.node(), c.node());
    c.resistor(spring, plus, 1e3);
    c.capacitor(plus, GROUND, 47e-12);
    c.resistor(minus, leg, 1.5e3);
    c.capacitor(leg, GROUND, 1e-6);
    c.resistor(minus, out, 100e3);
    c.capacitor(minus, out, 250e-12);
    c.amplifier(plus, minus, out);
    c.build([spring], [out], rate)
}
