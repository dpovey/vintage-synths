//! The ring modulator of the British matrix synths from its parts: four transistors that A turns from one side to the other, on the two currents of a pair that B moves.
//! A steady current is shared out: with nothing at either input both sides get the same. The VCS3's and the Synthi 100's are one circuit; `Parts` has where they differ.
//!
//! A bends as a pair of transistors does. B has a resistor at each emitter and is clean for longer, until its pair has no volts left: its bases rest at 0 V and its collectors
//! hardly above. Past some 2 V at B it conducts straight through, and B itself comes out.
//!
//! In two pieces: the output transistor feels the four only as a current, so nothing goes back. The steady current comes from a transistor that nothing here disturbs, and is
//! worked out once.

use crate::{
    circuit::{Circuit, GROUND, Node},
    solver::{In, Module, Out},
    steps::{Steps, Written},
};

const SUPPLY: f64 = 12.0;
const SATURATION: f64 = 1e-14;
/// Current gains: of the single transistors, 2N5172 and 2N4288, and of those in the two chips. And of any the wrong way round.
const SINGLE: f64 = 200.0;
const CHIP: f64 = 100.0;
const REVERSE: f64 = 2.0;
/// A 1N4148.
const DIODE: (f64, f64) = (2.5e-9, 1.75 * 0.02585);
/// R113, which turns the current into the output transistor's volts.
const LOAD: f64 = 47e3;

/// Where one maker's ring modulator differs from the other's. Ohms and volts.
pub struct Parts {
    /// The lower supply; the upper one is 12 V.
    pub minus: f64,
    /// Where the four's bases rest: on this resistor, or on a diode.
    pub base: Option<f64>,
    /// What feeds the steady current's transistor, and through how much.
    pub feed: (f64, f64),
    /// From the output transistor to the lower supply.
    pub out: f64,
    /// The level control that hangs on the output.
    pub level: f64,
    /// The trimmer that balances B's pair, PR10: how far it stands from its middle. A little of A is left.
    pub pair: f64,
    /// The one that balances A's four, PR11: half of it, and how far it stands from its middle. A little of B is left.
    pub four: (f64, f64),
    /// And those that take the other octave away: A's, which PR9 lets into B's pair, and B's, which PR8 lets into the four. They stand where the least is left.
    pub null: (f64, f64),
    pub written: Written<1>,
}

/// What a chip's transistors and pins have to earth where the pair meets the four: an estimate. Not heard, but without it nothing holds them when all are shut.
const PINS: f64 = 6e-12;

const CAPACITORS: usize = 6;
fn drawn(p: &Parts) -> (Circuit, [In; 5], [Node; 2]) {
    let mut c = Circuit::default();
    let (a, b, plus, minus) = (c.source(), c.source(), c.source(), c.source());
    let mut n = || c.node();
    let [ea, eb, ca, cb, xa, xb, ya, yb, wa, wb] = [(); 10].map(|_| n());
    let [base, outer, inner, left, right, e4, e8, t4, t7, u, w, tail, out, other] = [(); 14].map(|_| n());
    c.capacitor(ea, xa, 2.5e-6);
    c.capacitor(eb, xb, 2.5e-6);
    c.capacitor(ea, ya, 47e-9);
    c.capacitor(eb, yb, 47e-9);
    for node in [e4, e8] { c.capacitor(node, GROUND, PINS) }
    // a follower for each
    for (input, collector, emitter) in [(a, ca, ea), (b, cb, eb)] {
        c.resistor(plus, collector, 470.0);
        c.npn(input, collector, emitter, SATURATION, SINGLE, REVERSE);
        c.resistor(emitter, minus, 6.8e3);
    }
    c.resistor(xa, inner, 6.8e3);
    c.resistor(xb, left, 6.8e3);
    // what the trimmers PR9 and PR8 take of either to the other's side
    for (y, wiper, [one, two], off) in [(ya, wb, [left, right], p.null.0), (yb, wa, [outer, inner], p.null.1)] {
        c.resistor(y, wiper, 220e3);
        c.resistor(wiper, one, 50e3 + off);
        c.resistor(wiper, two, 50e3 - off);
    }
    // where A's four rest
    c.resistor(plus, base, 2.2e3);
    match p.base {
        Some(ohms) => c.resistor(base, GROUND, ohms),
        None => { c.diode(base, GROUND, DIODE.0, DIODE.1); }
    }
    c.resistor(base, outer, 470.0);
    c.resistor(base, inner, 470.0);
    c.resistor(outer, GROUND, p.four.0 + p.four.1);
    c.resistor(inner, GROUND, p.four.0 - p.four.1);
    c.resistor(left, GROUND, 2.7e3);
    c.resistor(right, GROUND, 2.7e3);
    // the four, whose collectors stay volts above their bases
    for (b, k, e) in [(outer, out, e4), (inner, other, e4), (inner, out, e8), (outer, other, e8)] { c.npn_follower(b, k, e, SATURATION, CHIP); }
    c.resistor(plus, out, LOAD);
    c.resistor(plus, other, 33e3);
    // the pair
    c.npn(left, e4, t4, SATURATION, CHIP, REVERSE);
    c.npn(right, e8, t7, SATURATION, CHIP, REVERSE);
    c.resistor(t4, u, 1e3);
    c.resistor(t7, w, 1e3);
    c.resistor(u, w, 220.0);
    c.resistor(u, tail, 500.0 + p.pair);
    c.resistor(w, tail, 500.0 - p.pair);
    // nothing but transistors holds these, and none of them when B's pair is out of volts. So little that it doesn't count
    for node in [e4, e8, tail] { c.resistor(node, GROUND, 1e8) }
    (c, [In::Volts(a), In::Volts(b), In::Volts(plus), In::Volts(minus), In::Amps(tail)], [plus, out])
}
/// Q36's collector current, which the pair shares.
fn steady(p: &Parts) -> f64 {
    let mut c = Circuit::default();
    let (minus, feed, b, e, d, k) = (c.source(), c.source(), c.node(), c.node(), c.node(), c.source());
    c.resistor(feed, b, p.feed.1);
    c.resistor(b, d, 1.8e3);
    c.diode(d, minus, DIODE.0, DIODE.1);
    c.npn_follower(b, k, e, SATURATION, SINGLE);
    c.resistor(e, minus, 10e3);
    let mut steps = Steps::<1>::new(&c, &[In::Volts(minus), In::Volts(k), In::Volts(feed)], &[Out::Volts(e, minus)], 48e3).expect("every node is held");
    steps.input(0, 0, -p.minus);
    steps.input(2, 0, p.feed.0);
    for _ in 0..50 { steps.process() }
    steps.output(0)[0] / 10e3 * SINGLE / (SINGLE + 1.0)
}
/// The output transistor, Q37, and the level control.
type Last = Module<1, 2, 3, 0, 1>;
fn last(p: &Parts, sample_rate: f64) -> Last {
    let mut c = Circuit::default();
    let (plus, minus, base, e, k, out) = (c.source(), c.source(), c.node(), c.node(), c.node(), c.node());
    c.capacitor(k, out, 16e-6);
    c.resistor(plus, base, LOAD);
    c.resistor(plus, e, 220.0);
    c.pnp(base, k, e, SATURATION, SINGLE, REVERSE);
    c.resistor(k, minus, p.out);
    c.resistor(out, GROUND, p.level);
    Module::new(&c, [In::Amps(base), In::Volts(plus), In::Volts(minus)], [], [Out::Volts(out, GROUND)], sample_rate)
}

#[derive(Clone)]
pub struct MatrixRing {
    net: Steps<1>,
    last: Last,
    /// That of a new one, and what it is sent at rest.
    first: (Last, f64),
    minus: f64,
    /// What the four sent on: once more for a sample that isn't solved, or the output transistor would shut and click.
    sent: f64,
    missed: usize,
}
impl MatrixRing {
    pub fn new(p: &Parts, sample_rate: f32) -> Self {
        let (c, inputs, [plus, out]) = drawn(p);
        let steady = steady(p);
        let feed = |net: &mut Steps<1>| for (i, x) in [0.0, 0.0, SUPPLY, -p.minus, -steady].into_iter().enumerate() { net.input(i, 0, x) };
        // where its capacitors rest, by steps of 20 ms
        let across: Vec<Out> = (0..CAPACITORS).map(|i| c.ends(i)).map(|(a, b)| Out::Volts(a, b)).collect();
        let mut still = Steps::<1>::new(&c, &inputs, &across, 50.0).expect("every node is held");
        feed(&mut still);
        for _ in 0..40 { still.process() }
        let rate = sample_rate as f64;
        let mut net = Steps::by(p.written, &c, &inputs, &[Out::Volts(plus, out)], rate).expect("every node is held");
        feed(&mut net);
        // a small part of what the four carry at rest: loud sounds shut and open them at every turn
        net.opens_at(1e-6);
        for i in 0..CAPACITORS { net.charge(i, 0, still.output(i)[0]) }
        for _ in 0..200 { net.process() }
        let rest = net.output(0)[0] / LOAD;
        net.begins_here();
        let mut last = last(p, rate);
        // the level control takes a sixth of a second
        for _ in 0..(2.0 * rate) as usize { last.process([-rest, SUPPLY, -p.minus]); }
        last.begins_here();
        Self { net, first: (last.clone(), rest), last, minus: p.minus, sent: rest, missed: 0 }
    }
    /// As it is after a while with nothing at its inputs.
    pub fn settle(&mut self) {
        self.net.reset();
        self.last.settle();
    }
    /// As a new one to the last bit, without taking memory. `settle` starts the solver from nothing, which ends a hair elsewhere.
    pub fn renew(&mut self) {
        self.net.reset();
        (self.last, self.sent) = self.first.clone();
    }
    /// Volts at A and B, and at the top of the level control. Run it oversampled.
    #[inline]
    pub fn next(&mut self, x: [f32; 2]) -> f32 {
        for (i, x) in x.into_iter().enumerate() { self.net.input(i, 0, x as f64) }
        self.net.process();
        if self.net.missed == self.missed { self.sent = self.net.output(0)[0] / LOAD }
        self.missed = self.net.missed;
        self.last.process([-self.sent, SUPPLY, -self.minus])[0] as f32
    }
    /// Samples that weren't solved, of the modulator and of its output transistor.
    pub fn missed(&self) -> (usize, usize) {
        (self.net.missed, self.last.missed as usize)
    }
    /// The solver's rounds for the last sample.
    pub fn rounds(&self) -> usize {
        self.net.rounds as usize
    }
    /// What it solves, for tests that write its code.
    pub fn steps(&self) -> &Steps<1> {
        &self.net
    }
    /// The circuit that is solved, but for the output transistor, to hold against the drawing.
    pub fn netlist(p: &Parts) -> String {
        let (c, inputs, [plus, out]) = drawn(p);
        c.netlist(&inputs, &[Out::Volts(out, plus)], &[0.0, 0.0, SUPPLY, -p.minus, -steady(p)])
    }
}
