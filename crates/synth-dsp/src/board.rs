//! A drawing's parts by the names of its nodes, and the circuit switched on and at rest, for `Steps`.

use crate::{
    circuit::{Circuit, GROUND, Node},
    solver::{In, Out, Which},
    steps::{Steps, Written},
};
use std::collections::HashMap;

pub const VT: f64 = 0.02585;
/// A small transistor: saturation current, and current gain forwards and backwards.
pub const TRANSISTOR: (f64, f64, f64) = (1e-14, 210.0, 4.0);
/// A silicon switching diode: saturation current, and volts for each factor e.
pub const DIODE: (f64, f64) = (2.5e-9, 1.75 * VT);
/// What a potentiometer has left at its end, in ohms.
pub const END: f64 = 10.0;

/// A drawing: a circuit whose nodes go by name. `gnd` is ground, and its supplies are the first inputs.
pub struct Board {
    pub c: Circuit,
    nodes: HashMap<&'static str, Node>,
    supplies: Vec<(&'static str, f64)>,
}
impl Board {
    /// The supplies' names and volts. A `follower` hangs on the first.
    pub fn new(supplies: &[(&'static str, f64)]) -> Self {
        let mut b = Self { c: Circuit::default(), nodes: HashMap::from([("gnd", GROUND)]), supplies: supplies.to_vec() };
        for (name, _) in supplies { b.source(name); }
        b
    }
    /// How many supplies it has, which come before the other inputs.
    pub fn supplied(&self) -> usize {
        self.supplies.len()
    }
    pub fn at(&mut self, name: &'static str) -> Node {
        let c = &mut self.c;
        *self.nodes.entry(name).or_insert_with(|| c.node())
    }
    pub fn source(&mut self, name: &'static str) -> Node {
        let n = self.c.source();
        assert!(self.nodes.insert(name, n).is_none(), "{name} is there already");
        n
    }
    /// Calls a node that a block has made already by a net's name, so that a list's parts can hang on it.
    pub(crate) fn call(&mut self, name: &'static str, n: Node) {
        assert!(self.nodes.insert(name, n).is_none(), "{name} is there already");
    }
    /// What a knob's part conducts while the circuit comes to rest, in siemens.
    pub(crate) fn stands(&mut self, which: Which, siemens: f64) {
        self.c.bends[which].size = siemens;
    }
    /// Whether this net is a source here: a supply, or an input.
    pub(crate) fn drives(&self, name: &str) -> bool {
        self.nodes.get(name).is_some_and(|n| self.c.sources.contains(n))
    }
    pub fn r(&mut self, a: &'static str, b: &'static str, ohms: f64) {
        let (a, b) = (self.at(a), self.at(b));
        self.c.resistor(a, b, ohms);
    }
    /// Gives its number, for `Steps::charge`.
    pub fn c(&mut self, a: &'static str, b: &'static str, farads: f64) -> usize {
        let (a, b) = (self.at(a), self.at(b));
        self.c.capacitor(a, b, farads);
        self.c.capacitors() - 1
    }
    pub fn d(&mut self, anode: &'static str, cathode: &'static str) {
        let (a, k) = (self.at(anode), self.at(cathode));
        self.c.diode(a, k, DIODE.0, DIODE.1);
    }
    pub fn npn(&mut self, collector: &'static str, base: &'static str, emitter: &'static str) {
        let (k, b, e) = (self.at(collector), self.at(base), self.at(emitter));
        self.c.npn(b, k, e, TRANSISTOR.0, TRANSISTOR.1, TRANSISTOR.2);
    }
    pub fn pnp(&mut self, collector: &'static str, base: &'static str, emitter: &'static str) {
        let (k, b, e) = (self.at(collector), self.at(base), self.at(emitter));
        self.c.pnp(b, k, e, TRANSISTOR.0, TRANSISTOR.1, TRANSISTOR.2);
    }
    /// One that never saturates.
    pub fn follower(&mut self, base: &'static str, emitter: &'static str) {
        let (k, b, e) = (self.at(self.supplies[0].0), self.at(base), self.at(emitter));
        self.c.npn_follower(b, k, e, TRANSISTOR.0, TRANSISTOR.1);
    }
    /// A resistor that a knob or a switch moves.
    pub fn moving(&mut self, a: &'static str, b: &'static str) -> Which {
        let (a, b) = (self.at(a), self.at(b));
        self.c.swept(a, b, 1e4)
    }
    /// A potentiometer: above and below its wiper.
    pub fn pot(&mut self, top: &'static str, wiper: &'static str, bottom: &'static str) -> [Which; 2] {
        [self.moving(top, wiper), self.moving(wiper, bottom)]
    }
    /// A capacitor that no drawing has, of 100 pF at most: what a part has within itself, or what the solver needs at a node that hangs on nothing else. A larger one is a part, and belongs in
    /// the circuit's list.
    pub fn stray(&mut self, a: &'static str, b: &'static str, farads: f64) -> usize {
        assert!(farads <= 100e-12, "{farads} farads between {a} and {b} are a part");
        self.c(a, b, farads)
    }
    /// For a circuit without anything that bends, which the solver doesn't take: a diode from a net that stays below a volt, where it carries less than a billionth of an ampere.
    pub fn straight(&mut self, name: &'static str) {
        let n = self.at(name);
        self.c.diode(n, GROUND, 1e-18, 0.05);
    }
    /// The same of a resistor, of 100 megohms at least.
    pub fn leak(&mut self, a: &'static str, b: &'static str, ohms: f64) {
        assert!(ohms >= 100e6, "{ohms} ohms between {a} and {b} are a part");
        self.r(a, b, ohms);
    }
    pub fn volts(&mut self, name: &'static str) -> Out {
        Out::Volts(self.at(name), GROUND)
    }

    /// Switched on and left for a while, so that every capacitor has its charge. `inputs` come after the supplies, with what they are at rest; `sizes` are
    /// the moving resistors' at rest. `written`: its code, which a test makes (`bench::code_is_current`).
    pub fn rested(self, written: Written<1>, inputs: &[(In, f64)], outputs: &[Out], sizes: &[(Which, f64)], sample_rate: f64) -> Steps<1> {
        if crate::steps::searching(&self.c) { return self.newly_rested(written, inputs, outputs, sizes, sample_rate) }
        let key = format!("board {:?} {:?} {:?} {inputs:?} {outputs:?} {sizes:?} {sample_rate:?}", written.which(), self.c, self.supplies.iter().map(|(name, volts)| (self.nodes[name], volts)).collect::<Vec<_>>());
        crate::rested::kept(key, || Some(self.newly_rested(written, inputs, outputs, sizes, sample_rate))).expect("it is made")
    }
    fn newly_rested(&self, written: Written<1>, inputs: &[(In, f64)], outputs: &[Out], sizes: &[(Which, f64)], sample_rate: f64) -> Steps<1> {
        let all: Vec<(In, f64)> = self.supplies.iter().map(|(name, volts)| (In::Volts(self.nodes[name]), *volts)).chain(inputs.iter().copied()).collect();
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
pub fn halves(ohms: f64, share: f64) -> [f64; 2] {
    let share = share.clamp(0.0, 1.0);
    [1.0 / (ohms * (1.0 - share) + END), 1.0 / (ohms * share + END)]
}
