//! The wah's sound path, part by part, as `wah` plays it: the input's follower, the stage that amplifies with the coil beside it, and the follower that
//! feeds the coil's other end. `notes/wah-du82.md` says where each value is from and how it was settled where the sources differ.
use crate::circuit::{Circuit, GROUND};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

#[path = "wah_written.rs"]
mod written;

/// The supply in the paper's model of the pedal that it measured. 9 V fits about as well.
pub(super) const SUPPLY_V: f64 = 8.15;
/// The two single transistors, MPSA18s: the paper's gain and leakage.
const GAIN: f64 = 1430.0;
const LEAK_A: f64 = 20.3e-15;
const REVERSE: f64 = 4.0;
/// Each half of the first one, an MPSA13: two transistors in one case, sold with a gain of 5000 or more together.
const HALF: (f64, f64) = (1e-14, 100.0);

const POT: f64 = 100e3;
/// How much of the pot lies between its live end and its wiper with the pedal at the heel, and at the toe: the measured pedal's ends.
pub(super) const ENDS: [f64; 2] = [0.008, 0.999];
/// The coil's wire: the only value here that is fitted, to the height of the measured peaks.
const WIRE: f64 = 55.0;

/// `[live end to wiper, wiper to ground]`
fn sound_path() -> (Circuit, [In; 2], [Out; 1], [Which; 2]) {
    let mut c = Circuit::default();
    let (input, supply) = (c.source(), c.source());

    // the input's follower, a transistor that drives another
    let [b0, k0, middle, e0] = std::array::from_fn(|_| c.node());
    c.capacitor(input, b0, 10e-9);
    c.resistor(b0, GROUND, 2.2e6);
    c.capacitor(b0, GROUND, 22e-12);
    c.resistor(b0, k0, 1.8e6);
    c.resistor(supply, k0, 1e3);
    c.npn(b0, k0, middle, HALF.0, HALF.1, REVERSE);
    c.npn(middle, k0, e0, HALF.0, HALF.1, REVERSE);
    // the junction's own: the solver needs something between two transistors that nothing else joins
    c.capacitor(middle, e0, 10e-12);
    c.resistor(e0, GROUND, 10e3);

    // the stage that amplifies. Its base gets its volts through the coil, from a point that a large capacitor holds still
    let [mid, b1, k1, e1, still, turn, bottom] = std::array::from_fn(|_| c.node());
    c.resistor(e0, mid, 68e3);
    c.capacitor(mid, b1, 10e-9);
    c.npn(b1, k1, e1, LEAK_A, GAIN, REVERSE);
    c.resistor(supply, k1, 22e3);
    c.resistor(e1, GROUND, 390.0);
    c.resistor(k1, still, 470e3);
    c.capacitor(still, GROUND, 4.7e-6);
    c.resistor(still, GROUND, 82e3);
    c.inductor(still, turn, 0.5);
    c.resistor(turn, bottom, WIRE);
    c.resistor(still, bottom, 33e3);
    c.resistor(b1, bottom, 1.5e3);

    // the pedal's pot and the follower: as much as the pot lets through drives the 10 nF at the coil, which so acts as a larger one
    let [out, wiper, b2, k2, e2] = std::array::from_fn(|_| c.node());
    c.capacitor(k1, out, 220e-9);
    let pot = [c.swept(out, wiper, 0.5 * POT), c.swept(wiper, GROUND, 0.5 * POT)];
    c.capacitor(wiper, b2, 220e-9);
    c.resistor(k1, b2, 470e3);
    c.npn(b2, k2, e2, LEAK_A, GAIN, REVERSE);
    c.resistor(supply, k2, 1e3);
    c.resistor(e2, GROUND, 10e3);
    c.capacitor(e2, bottom, 10e-9);
    (c, [In::Volts(input), In::Volts(supply)], [Out::Volts(out, GROUND)], pot)
}
fn siemens(share: f64) -> [f64; 2] {
    let share = share.clamp(1e-4, 1.0 - 1e-4);
    [1.0 / (POT * share), 1.0 / (POT * (1.0 - share))]
}

/// Left and right through one such circuit each, under the same foot.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    pot: [Which; 2],
}
impl Path {
    pub(super) fn new(sample_rate: f64) -> Self {
        let (c, inputs, outputs, pot) = sound_path();
        // the pot is between capacitors, so where it stands moves none of the volts at rest
        let mut steps = Steps::at_rest(Some(written::WRITTEN), &c, &inputs, &outputs, sample_rate, &[0.0, SUPPLY_V]).expect("every node has a way through fixed parts");
        steps.opens_at(1e-7);
        Self { steps, pot }
    }
    /// How much of the pot lies between its live end and its wiper.
    #[inline]
    pub(super) fn wiper(&mut self, share: f64) {
        for (which, x) in self.pot.into_iter().zip(siemens(share)) { for l in 0..2 { self.steps.size(which, l, x) } }
    }
    /// Volts at the jack, left and right; and what comes out.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() { self.steps.input(0, l, x) }
        self.steps.process();
        self.steps.output(0)
    }
    /// As it is when nothing has played for long.
    pub(super) fn clear(&mut self) {
        self.steps.reset();
    }
    #[cfg(test)]
    pub(super) fn netlist(share: f64) -> String {
        let (mut c, inputs, outputs, pot) = sound_path();
        for (which, x) in pot.into_iter().zip(siemens(share)) { c.resize(which, x) }
        c.netlist(&inputs, &outputs, &[0.0, SUPPLY_V])
    }
    /// Samples that needed the slow way, and that weren't solved.
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
