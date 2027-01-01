//! The whole sound path of a small Japanese fuzz pedal of the 1970s, part by part, as `scoop` plays it: two transistors one after the other, a pot between the sounds of the two,
//! and a filter that takes the middle out. Before it stands the guitar. `notes/fuzz-se73.md` says where each value is from.
use super::super::guitar::{GUITAR_POT, Unload, guitar, halves, past};
use crate::circuit::{Circuit, GROUND, Node};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

#[path = "scoop_written.rs"]
mod scoop_written;

const SUPPLY_V: f64 = 9.0;
/// FUZZ, a linear pot.
const FUZZ_POT: f64 = 50e3;
/// What SCOOP puts between the filter's capacitor and ground, a builders' change, and the ohm that is left of it where the pedal is as it was made.
const SCOOP: (f64, f64) = (5e3, 1.0);
/// A 2SC536: amperes, gain, and farads from collector to base and from base to emitter.
const AMPERES: f64 = 1e-14;
const GAIN: f64 = 200.0;
const REVERSE: f64 = 4.0;
const FARADS: [f64; 2] = [3e-12, 10e-12];

fn transistor(c: &mut Circuit, base: Node, collector: Node) {
    c.npn(base, collector, GROUND, AMPERES, GAIN, REVERSE);
    c.capacitor(collector, base, FARADS[0]);
    c.capacitor(base, GROUND, FARADS[1]);
}

/// What of it moves: the way past the guitar's coil, the guitar's volume pot, FUZZ's two halves, and SCOOP.
struct Moves {
    past: Which,
    guitar: [Which; 2],
    fuzz: [Which; 2],
    scoop: Which,
}
/// The inputs are the sound, the current for the guitar's pot, and the supply.
fn pedal() -> (Circuit, Vec<In>, [Out; 1], Moves) {
    let mut c = Circuit::default();
    let (mut inputs, jack, past, guitar) = guitar(&mut c);
    let supply = c.source();
    inputs.push(In::Volts(supply));
    let [base, first, second, feed, collector, far, wiper, top, middle, foot, out] = std::array::from_fn(|_| c.node());
    c.capacitor(jack, base, 47e-9);
    c.resistor(first, base, 2.2e6);
    c.capacitor(first, base, 1e-9);
    transistor(&mut c, base, first);
    c.resistor(supply, first, 22e3);
    c.capacitor(first, second, 47e-9);
    c.resistor(collector, second, 1.2e6);
    transistor(&mut c, second, collector);
    c.resistor(feed, collector, 47e3);
    c.resistor(supply, feed, 100e3);
    c.capacitor(supply, feed, 47e-9);
    c.capacitor(collector, far, 3.3e-9);
    c.capacitor(first, wiper, 2.2e-9);
    let fuzz = [c.swept(far, wiper, 0.5 * FUZZ_POT), c.swept(wiper, top, 0.5 * FUZZ_POT)];
    c.resistor(top, middle, 10e3);
    c.capacitor(top, out, 1e-9);
    c.resistor(out, middle, 15e3);
    c.capacitor(middle, foot, 100e-9);
    let scoop = c.swept(foot, GROUND, 0.5 * SCOOP.0);
    // the solver needs a way for a steady current that isn't a pot
    for n in [far, wiper, foot] { c.resistor(n, GROUND, 1e9) }
    c.resistor(out, GROUND, 50e3);
    (c, inputs, [Out::Volts(out, GROUND)], Moves { past, guitar, fuzz, scoop })
}

/// Left and right through one such circuit each, with the same knobs.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    moves: Moves,
    unload: Unload,
}
const GIVEN: [f64; 3] = [0.0, 0.0, SUPPLY_V];
impl Path {
    pub(super) fn new(sample_rate: f64) -> Self {
        let (c, inputs, outputs, moves) = pedal();
        let mut steps = Steps::at_rest(Some(scoop_written::WRITTEN), &c, &inputs, &outputs, sample_rate, &GIVEN).expect("every node has a way through fixed parts");
        steps.opens_at(1e-6);
        Self { steps, moves, unload: Unload::new(sample_rate) }
    }
    /// `fuzz`: how near FUZZ's wiper is to the filter. `scoop`: 1 as the pedal was made, 0 with all of the pot in the way. `guitar`: the share of its sound that the guitar's pot
    /// lets through. `pickup`: 1 with the coil, 0 without.
    #[inline]
    pub(super) fn turn(&mut self, fuzz: f64, scoop: f64, guitar: f64, pickup: f64) {
        let [[a, b], [top, rest]] = [halves(fuzz, FUZZ_POT), halves(guitar, GUITAR_POT)];
        let m = &self.moves;
        // `fuzz` at 1 leaves all of the pot between the second transistor and the wiper
        for (which, size) in [(m.fuzz[0], b), (m.fuzz[1], a), (m.guitar[0], top), (m.guitar[1], rest), (m.scoop, 1.0 / (SCOOP.0 * (1.0 - scoop) + SCOOP.1)), (m.past, past(pickup))] {
            for l in 0..2 { self.steps.size(which, l, size) }
        }
    }
    /// Volts of the guitar, left and right; and what comes to the live end of the volume pot.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() {
            self.steps.input(0, l, x);
            let amperes = self.unload.amperes(l, x);
            self.steps.input(1, l, amperes);
        }
        self.steps.process();
        self.steps.output(0)
    }
    /// As it is when nothing has played for long.
    pub(super) fn clear(&mut self) {
        self.steps.reset();
        self.unload.clear();
    }
    #[cfg(test)]
    pub(super) fn netlist() -> String {
        let (c, inputs, outputs, _) = pedal();
        c.netlist(&inputs, &outputs, &GIVEN)
    }
    /// Volts at rest: collector and base of each transistor.
    #[cfg(test)]
    pub(super) fn at_rest() -> Vec<f64> {
        let (c, inputs, ..) = pedal();
        let nodes: Vec<Node> = c.known.iter().filter(|k| k.1.len() == 3).flat_map(|k| k.1[..2].to_vec()).collect();
        let outputs: Vec<Out> = nodes.iter().map(|n| Out::Volts(*n, GROUND)).collect();
        let mut s = Steps::<1>::at_rest(None, &c, &inputs, &outputs, 48e3, &GIVEN).unwrap();
        s.process();
        (0..nodes.len()).map(|i| s.output(i)[0]).collect()
    }
    /// Samples that needed the slow way, and that weren't solved.
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
