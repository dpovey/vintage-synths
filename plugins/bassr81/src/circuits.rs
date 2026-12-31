//! The TB-303's sound circuits from their parts, as its service notes draw them (19 February 1982, page 5), but for the filter, which is
//! `synth_dsp::bass_filter`. Part numbers are printed there. notes/bassr81.md says what each piece is checked against, and which part has another value and why.

pub mod amplifier;
mod amplifier_code;
pub mod control;
mod control_code;
pub mod oscillator;
mod oscillator_code;

use std::collections::HashMap;
use synth_dsp::{
    circuit::{Circuit, GROUND, Node},
    solver::{In, Out, Which},
    steps::{Steps, Written},
};

pub const VT: f64 = 0.02585;
/// The supplies, in volts.
pub const TWELVE: f64 = 12.0;
pub const FIVE: f64 = 16.0 / 3.0;
/// A small transistor: saturation current, and current gain forwards and backwards.
pub const SATURATION: f64 = 1e-14;
const GAIN: f64 = 210.0;
const REVERSE: f64 = 4.0;
/// A silicon switching diode: saturation current, and volts for each factor e.
const DIODE: (f64, f64) = (2.5e-9, 1.75 * VT);
/// What a potentiometer has left at its end, in ohms.
const END: f64 = 10.0;

/// A drawing: a circuit whose nodes go by name. `gnd` is ground, and `+12` and `+5.3` are the first two inputs.
struct Board {
    c: Circuit,
    nodes: HashMap<&'static str, Node>,
}
impl Board {
    fn new() -> Self {
        let mut b = Self { c: Circuit::default(), nodes: HashMap::from([("gnd", GROUND)]) };
        b.source("+12");
        b.source("+5.3");
        b
    }
    fn at(&mut self, name: &'static str) -> Node {
        let c = &mut self.c;
        *self.nodes.entry(name).or_insert_with(|| c.node())
    }
    fn source(&mut self, name: &'static str) -> Node {
        let n = self.c.source();
        assert!(self.nodes.insert(name, n).is_none(), "{name} is there already");
        n
    }
    fn r(&mut self, a: &'static str, b: &'static str, ohms: f64) {
        let (a, b) = (self.at(a), self.at(b));
        self.c.resistor(a, b, ohms);
    }
    /// Gives its number, for `Steps::charge`.
    fn c(&mut self, a: &'static str, b: &'static str, farads: f64) -> usize {
        let (a, b) = (self.at(a), self.at(b));
        self.c.capacitor(a, b, farads);
        self.c.capacitors() - 1
    }
    fn d(&mut self, anode: &'static str, cathode: &'static str) {
        let (a, k) = (self.at(anode), self.at(cathode));
        self.c.diode(a, k, DIODE.0, DIODE.1);
    }
    fn npn(&mut self, collector: &'static str, base: &'static str, emitter: &'static str) {
        let (k, b, e) = (self.at(collector), self.at(base), self.at(emitter));
        self.c.npn(b, k, e, SATURATION, GAIN, REVERSE);
    }
    fn pnp(&mut self, collector: &'static str, base: &'static str, emitter: &'static str) {
        let (k, b, e) = (self.at(collector), self.at(base), self.at(emitter));
        self.c.pnp(b, k, e, SATURATION, GAIN, REVERSE);
    }
    /// One that never saturates.
    fn follower(&mut self, base: &'static str, emitter: &'static str) {
        let (k, b, e) = (self.at("+12"), self.at(base), self.at(emitter));
        self.c.npn_follower(b, k, e, SATURATION, GAIN);
    }
    /// A resistor that a knob or a switch moves.
    fn moving(&mut self, a: &'static str, b: &'static str) -> Which {
        let (a, b) = (self.at(a), self.at(b));
        self.c.swept(a, b, 1e4)
    }
    /// A potentiometer: above and below its wiper.
    fn pot(&mut self, top: &'static str, wiper: &'static str, bottom: &'static str) -> [Which; 2] {
        [self.moving(top, wiper), self.moving(wiper, bottom)]
    }
    fn volts(&mut self, name: &'static str) -> Out {
        Out::Volts(self.at(name), GROUND)
    }

    /// Switched on and left for a while, so that every capacitor has its charge. `inputs` come after the supplies, with what they are at rest; `sizes` are
    /// the moving resistors' at rest. `written`: its code, which the test `the_code_is_that_of_the_circuits` makes.
    fn rested(self, written: Written<1>, inputs: &[(In, f64)], outputs: &[Out], sizes: &[(Which, f64)], sample_rate: f64) -> Steps<1> {
        let all: Vec<(In, f64)> = [(In::Volts(self.nodes["+12"]), TWELVE), (In::Volts(self.nodes["+5.3"]), FIVE)].into_iter().chain(inputs.iter().copied()).collect();
        let ways: Vec<In> = all.iter().map(|i| i.0).collect();
        let ready = |s: Option<Steps<1>>| {
            let mut s = s.expect("every node has a way through fixed parts");
            s.opens_at(1e-7);
            for (which, x) in sizes { s.size(*which, 0, *x) }
            s
        };
        let mut slow = self.c.clone();
        slow.all_emptied();
        let mut slow = ready(Steps::new(&slow, &ways, outputs, 1.0));
        for i in 1..=600 {
            for (k, (_, x)) in all.iter().enumerate() { slow.input(k, 0, x * (i as f64 / 200.0).min(1.0)) }
            slow.process();
        }
        let mut s = ready(Steps::by(written, &self.c, &ways, outputs, sample_rate));
        s.take_over(&slow);
        for (k, (_, x)) in all.iter().enumerate() { s.input(k, 0, *x) }
        s.process();
        s.begins_here();
        s
    }
}

/// What the two halves of a potentiometer conduct with its wiper at this share of the way.
fn halves(ohms: f64, share: f64) -> [f64; 2] {
    let share = share.clamp(0.0, 1.0);
    [1.0 / (ohms * (1.0 - share) + END), 1.0 / (ohms * share + END)]
}

#[cfg(test)]
mod tests;
