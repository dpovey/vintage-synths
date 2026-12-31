//! The distortion pedal's sound path, part by part, as `rat` plays it: a chip that is asked to amplify 2300 times, two diodes that clip what comes out, a filter
//! of one pot and one capacitor, and a transistor that follows. `notes/drive-pc79.md` says where each value is from.
use crate::circuit::{Circuit, GROUND, Node};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;
use std::f64::consts::TAU;

#[path = "rat_written.rs"]
mod written;

const SUPPLY_V: f64 = 9.0;
/// Each of the three pots.
pub(super) const POT: f64 = 100e3;
/// 1N914: what the usual model of it has.
const DIODE: (f64, f64) = (2.52e-9, 1.752 * 0.02585);
/// 2N5458: amperes with gate and source together, and the volts that shut it. Within its data sheet's range, and so that its source rests at the 1.6 V that a
/// builder measured.
const FOLLOWER: (f64, f64) = (4e-3, 2.0);

/// The LM308, by its data sheet: how fast it is with the 30 pF that hang on it, and how far its output goes on this supply.
mod chip {
    /// What it charges.
    pub const FARADS: f64 = 30e-12;
    /// Where it amplifies once: from the curve of its gain, less a tenth for the lower supply.
    pub const HERTZ: f64 = 400e3;
    /// Volts a second, up and down.
    pub const SLEW: (f64, f64) = (0.18e6, 0.25e6);
    /// How low and how high its output stage goes, before the resistor behind it. Fitted to a simulation of all its transistors.
    pub const STOPS: (f64, f64) = (1.3, 8.35);
    pub const OUTPUT: f64 = 90.0;
    /// Amperes that it gives or takes at most.
    pub const MOST: f64 = 5.6e-3;
    /// Between its inputs; and how much it amplifies a steady voltage.
    pub const INPUT: f64 = 40e6;
    pub const GAIN: f64 = 3e5;
    pub const GUARD: f64 = 5e-16;
    /// Its pair's current goes half this far to either side, and the rest is what makes it slower up than down.
    pub const AMPERES: f64 = FARADS * (SLEW.0 + SLEW.1) / 2.0;
    pub const LEAN: f64 = FARADS * (SLEW.1 - SLEW.0) / 2.0;
}
/// Gives the node inside, which takes `chip::LEAN` as amperes out of it.
fn lm308(c: &mut Circuit, hertz: f64, plus: Node, minus: Node, out: Node, supply: Node) -> Node {
    use chip::*;
    let (inside, stage) = (c.node(), c.node());
    let lean = LEAN / AMPERES;
    let siemens = TAU * hertz * FARADS;
    c.capacitor(inside, GROUND, FARADS);
    c.resistor(inside, GROUND, GAIN / siemens);
    c.pair(plus, minus, &[(GROUND, inside, 1.0)], AMPERES, AMPERES * (1.0 - lean * lean) / siemens);
    c.limited_between(inside, STOPS.0, STOPS.1, (supply, SUPPLY_V), AMPERES);
    c.amplifier(inside, stage, stage);
    // a resistor that lets only so much through: with DISTORTION near 0 the 47 ohms ask for more than the chip can give
    c.pair(stage, out, &[(stage, out, 1.0)], MOST, MOST * OUTPUT);
    c.resistor(stage, out, 1e6);
    c.resistor(plus, minus, INPUT);
    // two transistors as diodes, against more than half a volt between its inputs: from 1 V at the jack they matter
    c.diode(plus, minus, GUARD, 0.02585);
    c.diode(minus, plus, GUARD, 0.02585);
    inside
}

/// `[distortion, filter]`
fn sound_path(hertz: f64) -> (Circuit, [In; 4], [Out; 1], [Which; 2]) {
    let mut c = Circuit::default();
    let (input, supply, half) = (c.source(), c.source(), c.source());

    // what goes in, and a little less of its highest treble
    let [a, plus, minus, out] = std::array::from_fn(|_| c.node());
    c.resistor(input, GROUND, 1e6);
    c.capacitor(input, a, 22e-9);
    c.resistor(a, half, 1e6);
    c.resistor(a, plus, 1e3);
    c.capacitor(plus, GROUND, 1e-9);

    // the chip amplifies by the pot over two resistors, each of which lets go in the bass: 60 Hz and 1.5 kHz
    let inside = lm308(&mut c, hertz, plus, minus, out, supply);
    let distortion = c.swept(out, minus, POT);
    c.capacitor(out, minus, 100e-12);
    for (ohms, farads) in [(560.0, 4.7e-6), (47.0, 2.2e-6)] {
        let n = c.node();
        c.resistor(minus, n, ohms);
        c.capacitor(n, GROUND, farads);
    }

    // the clipper
    let [b, clipped] = std::array::from_fn(|_| c.node());
    c.resistor(out, b, 1e3);
    c.capacitor(b, clipped, 4.7e-6);
    c.diode(clipped, GROUND, DIODE.0, DIODE.1);
    c.diode(GROUND, clipped, DIODE.0, DIODE.1);
    // the solver needs a way for a steady current that isn't a diode
    c.resistor(clipped, GROUND, 1e9);

    // the filter, whose pot turns the treble down
    let [e, soft, gate, source, last] = std::array::from_fn(|_| c.node());
    let filter = c.swept(clipped, e, POT);
    c.resistor(e, soft, 1.5e3);
    c.capacitor(soft, GROUND, 3.3e-9);

    // the follower
    c.capacitor(soft, gate, 22e-9);
    c.resistor(gate, GROUND, 1e6);
    c.n_channel(gate, supply, source, FOLLOWER.0, FOLLOWER.1);
    c.resistor(source, GROUND, 10e3);
    c.capacitor(source, last, 1e-6);
    c.resistor(last, GROUND, POT);
    (c, [In::Volts(input), In::Volts(supply), In::Volts(half), In::Amps(inside)], [Out::Volts(last, GROUND)], [distortion, filter])
}
const GIVEN: [f64; 4] = [0.0, SUPPLY_V, 0.5 * SUPPLY_V, -chip::LEAN];

/// Left and right through one such circuit each, with the same knobs.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    pots: [Which; 2],
}
impl Path {
    pub(super) fn new(sample_rate: f64) -> Self {
        Self::with(chip::HERTZ, sample_rate)
    }
    /// With a chip that is faster or slower.
    pub(super) fn with(hertz: f64, sample_rate: f64) -> Self {
        let (c, inputs, outputs, pots) = sound_path(hertz);
        let mut steps = Steps::at_rest(Some(written::WRITTEN), &c, &inputs, &outputs, sample_rate, &GIVEN).expect("every node has a way through fixed parts");
        steps.opens_at(1e-7);
        Self { steps, pots }
    }
    /// How many ohms are left of the pots of distortion and filter.
    #[inline]
    pub(super) fn ohms(&mut self, ohms: [f64; 2]) {
        for (which, x) in self.pots.into_iter().zip(ohms) { for l in 0..2 { self.steps.size(which, l, 1.0 / x.max(1.0)) } }
    }
    /// Volts at the jack, left and right; and what comes to the live end of the volume pot.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() { self.steps.input(0, l, x) }
        self.steps.process();
        self.steps.output(0)
    }
    pub(super) fn clear(&mut self) {
        self.steps.reset();
    }
    #[cfg(test)]
    pub(super) fn netlist(ohms: [f64; 2]) -> String {
        let (mut c, inputs, outputs, pots) = sound_path(chip::HERTZ);
        for (which, x) in pots.into_iter().zip(ohms) { c.resize(which, 1.0 / x) }
        c.netlist(&inputs, &outputs, &GIVEN)
    }
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
