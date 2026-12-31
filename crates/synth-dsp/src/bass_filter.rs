//! The bass synth's filter from the parts on its schematic: the diode ladder, the amplifier after it and the way back through the resonance knob, each a
//! `solver::Module`, and linked. `diode::DiodeLadder` is the formula for the same circuit. Part numbers are the TB-303 service notes'.
//!
//! The ladder and the amplifier are the same on both sides, so only the difference between the sides is calculated. A part from one side to the other
//! then counts twice, and one that each side has of its own counts once.

mod loaded_code;

use crate::{
    circuit::{Circuit, GROUND, Node},
    solver::{In, Link, Links, Module, Out},
    steps::Steps,
};
use std::f64::consts::{PI, TAU};

/// Volts for a factor e of a junction's current, and what a pair takes for each unit of its tanh.
const VT: f64 = 0.02585;
const PAIR: f64 = 2.0 * VT;

/// The parts that are worth another value.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Parts {
    /// Across the ladder, from the input pair up: C18, C19, C24, C26.
    pub ladder: [f64; 4],
    /// From the ladder's top to the amplifier: C25 and C27.
    pub couple: f64,
    /// To the bases of the amplifier's pair: R113 and R114.
    pub base: f64,
    /// The amplifier's collector: R110.
    pub collector: f64,
    /// What the amplifier's pair shares, in amperes: 5.33 V over R116, R112 and R109, less base currents and a
    /// junction, across R108.
    pub tail: f64,
    /// Current gain of the transistors. In that pair it sets how much the amplifier loads the ladder.
    pub gain: f64,
    /// From the last follower back to the input pair: R97.
    pub back: f64,
    /// Early voltage of the transistors: a collector's current grows by its share of this for each volt, as if a resistor lay beside it. It
    /// takes 5 % off the resonance, and with that the filter's ringing by itself.
    pub early: f64,
}
impl Parts {
    pub const STOCK: Self = Self {
        ladder: [0.018e-6, 0.033e-6, 0.033e-6, 0.033e-6],
        couple: 0.1e-6, base: 100e3, collector: 22e3, tail: 0.503e-3, gain: 210.0, back: 10e3, early: 100.0,
    };
    /// Volts at the output for what `process` gives as 1: a pair's tanh at the ladder's top, so that it has `DiodeLadder`'s level.
    pub fn volts(&self) -> f64 {
        0.5 * self.tail * self.collector
    }
    /// The ladder's current at which it rings at `hz`: where all that its response has of odd order is nothing.
    pub fn amperes(&self, hz: f64) -> f64 {
        // the response's s^3 and s^1, from walking up the ladder with 1 for each junction's conductance and these for the capacitors
        let (mut v, mut i) = ([1.0, 0.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0, 0.0]);
        for c in self.ladder.iter().rev() {
            // the current below a capacitor is that above it and its own; the voltage below a junction is that above it and the current's
            for k in (1..5).rev() { i[k] += c / self.ladder[3] * v[k - 1] }
            for k in 0..5 { v[k] += i[k] }
        }
        // the current into the lowest capacitor's node is what the input gives, so the response is 1 over it
        let w = (i[1] / i[3]).sqrt();
        TAU * hz * 2.0 * self.ladder[3] * PAIR / w
    }
}

/// The ladder: in through the pair Q12, up through three pairs of diodes, to the pair Q22 at the top.
fn ladder(c: &mut Circuit, parts: &Parts, plus: Node, minus: Node) -> Node {
    let rungs: [Node; 4] = std::array::from_fn(|_| c.node());
    for (n, farads) in rungs.iter().zip(parts.ladder) { c.capacitor(*n, GROUND, 2.0 * farads) }
    c.pair(plus, minus, &[(rungs[0], GROUND, 1.0)], 0.0, PAIR); // inverts, as Q21 does
    for (below, above) in [(0, rungs[1]), (1, rungs[2]), (2, rungs[3]), (3, GROUND)] {
        c.pair(above, rungs[below], &[(above, rungs[below], 1.0)], 0.0, PAIR);
    }
    rungs[3]
}
const LADDER_PAIRS: usize = 5;

/// The amplifier's pair, Q21, which loads the ladder's top.
fn amplifier(c: &mut Circuit, parts: &Parts, top: Node, collector: Node) {
    let base = c.node();
    c.capacitor(top, base, parts.couple);
    c.resistor(base, GROUND, parts.base);
    // the output is taken from one side, so it has half the difference
    c.pair(base, GROUND, &[(base, GROUND, 1.0 / parts.gain), (collector, GROUND, 0.5)], parts.tail, PAIR);
}

/// From the amplifier's collector through the follower Q19, the resonance knob and the follower Q18 to one side of the input pair, and the saw's way to
/// the other. Gives both sides, the output and the knob's wiper. The knob is two resistors that move, above and below its wiper.
///
/// The followers lose 1 or 2 %, which counts: at full resonance the filter is just short of ringing by itself.
fn way_back(c: &mut Circuit, parts: &Parts, collector: Node, saw: Node) -> [Node; 4] {
    let from = c.node();
    c.resistor(collector, GROUND, parts.collector);
    c.resistor(collector, GROUND, 2.0 * parts.early / parts.tail); // Q21 itself
    let follower = |c: &mut Circuit, base, emitter, amperes| {
        c.transistor(base, GROUND, emitter, amperes, parts.gain);
        c.resistor(emitter, GROUND, parts.early / amperes);
        c.resistor(emitter, GROUND, 10e3);
    };
    follower(c, collector, from, 0.56e-3); // Q19 and R96
    let (out, wiper, c15, base, held) = (c.node(), c.node(), c.node(), c.node(), c.node());
    c.capacitor(from, out, 1e-6); // C14
    c.swept(out, wiper, 1.0);
    c.swept(wiper, GROUND, 1.0);
    c.capacitor(wiper, c15, 1e-6); // C15
    c.resistor(c15, base, 2.2e3); // R67
    c.resistor(base, held, 100e3); // R99
    c.resistor(held, GROUND, 100e3); // R66
    c.capacitor(held, GROUND, 1e-6); // C22
    let (emitter, c23, minus, common, c17, plus) = (c.node(), c.node(), c.node(), c.node(), c.node(), c.node());
    follower(c, base, emitter, 0.45e-3); // Q18 and R94
    c.capacitor(emitter, c23, 1e-6); // C23
    c.resistor(c23, minus, parts.back);
    c.resistor(minus, common, 2.2e3); // R98
    c.resistor(common, GROUND, 2.2e3); // R68
    c.capacitor(common, GROUND, 10e-6); // C16
    c.resistor(saw, c17, 220e3); // R62
    c.capacitor(c17, plus, 1e-6); // C17
    c.resistor(plus, common, 2.2e3); // R70
    [plus, minus, out, wiper]
}
/// The resonance knob, VR4.
const KNOB: f64 = 50e3;
/// How much of the saw R62 and R70 leave.
const INPUT: f64 = 2.2 / (220.0 + 2.2);

/// The cutoff to calculate with, so that it comes out at `hz`: the steps of a sample press the top of the range together.
fn stretched(hz: f64, sample_rate: f64) -> f64 {
    sample_rate / PI * (PI * hz.clamp(5.0, 0.45 * sample_rate) / sample_rate).tan()
}
fn knob(at: f64) -> [f64; 2] {
    let at = at.clamp(0.0, 1.0);
    [1.0 / (KNOB * (1.0 - at) + 10.0), 1.0 / (KNOB * at + 10.0)]
}


/// In three modules. `process` is as `DiodeLadder`'s, but the resonance is where the knob stands, 0..1.
#[derive(Clone)]
pub struct Linked {
    parts: Parts,
    ladder: Module<4, LADDER_PAIRS, 0, 2, 1>,
    amplifier: Module<1, 1, 0, 1, 2>,
    way_back: Module<6, 2, 1, 1, 2>,
    pub links: Links<4>,
    /// Amperes in the ladder for each Hz.
    per_hz: f64,
    sample_rate: f64,
    level: f64,
}

impl Linked {
    pub fn new(parts: Parts, sample_rate: f64) -> Self {
        let mut c = Circuit::default();
        let input = c.source();
        let top = ladder(&mut c, &parts, input, GROUND);
        let ladder = Module::new(&c, [], [In::Volts(input), In::Amps(top)], [Out::Volts(top, GROUND)], sample_rate);
        let mut c = Circuit::default();
        // what its collector draws, it takes from a source, which hands that on
        let (top, collector) = (c.source(), c.source());
        amplifier(&mut c, &parts, top, collector);
        let amplifier = Module::new(&c, [], [In::Volts(top)], [Out::Amps(collector), Out::Amps(top)], sample_rate);
        let mut c = Circuit::default();
        let (collector, saw) = (c.node(), c.source());
        let [plus, minus, out, _] = way_back(&mut c, &parts, collector, saw);
        let way_back = Module::new(&c, [In::Volts(saw)], [In::Amps(collector)], [Out::Volts(plus, minus), Out::Volts(out, GROUND)], sample_rate);
        let links = Links::new([
            Link { from: (2, 0), to: (0, 0), gain: 1.0 },
            Link { from: (1, 1), to: (0, 1), gain: -1.0 },
            Link { from: (0, 0), to: (1, 0), gain: 1.0 },
            Link { from: (1, 0), to: (2, 0), gain: -1.0 },
        ], &[&ladder, &amplifier, &way_back]);
        Self { parts, ladder, amplifier, way_back, links, per_hz: parts.amperes(1.0), sample_rate, level: 1.0 / parts.volts() }
    }
    pub fn parts(&self) -> &Parts {
        &self.parts
    }
    #[inline]
    pub fn process(&mut self, x: f64, hz: f64, resonance: f64) -> f64 {
        let amperes = self.per_hz * stretched(hz, self.sample_rate);
        for i in 0..LADDER_PAIRS { self.ladder.size(i, amperes) }
        for (i, g) in knob(resonance).into_iter().enumerate() { self.way_back.size(i, g) }
        self.way_back.input(0, x * PAIR / INPUT);
        self.links.run(&mut [&mut self.ladder, &mut self.amplifier, &mut self.way_back]);
        self.level * self.way_back.output(1)
    }
}

/// In one piece: the circuit, the saw's node, the output and the resonance knob's wiper.
fn whole(parts: &Parts) -> (Circuit, [Node; 3]) {
    let mut c = Circuit::default();
    let (saw, plus, minus) = (c.source(), c.node(), c.node());
    let top = ladder(&mut c, parts, plus, minus);
    let collector = c.node();
    amplifier(&mut c, parts, top, collector);
    let [p, m, out, wiper] = way_back(&mut c, parts, collector, saw);
    c.amplifier(p, plus, plus);
    c.amplifier(m, minus, minus);
    (c, [saw, out, wiper])
}

/// In one piece: slower, and what `Linked` is tested against.
#[derive(Clone)]
pub struct Whole {
    circuit: Module<11, 8, 1, 0, 1>,
    per_hz: f64,
    sample_rate: f64,
    level: f64,
}

impl Whole {
    pub fn new(parts: Parts, sample_rate: f64) -> Self {
        let (c, [saw, out, _]) = whole(&parts);
        Self { circuit: Module::new(&c, [In::Volts(saw)], [], [Out::Volts(out, GROUND)], sample_rate), per_hz: parts.amperes(1.0), sample_rate, level: 1.0 / parts.volts() }
    }
    #[inline]
    pub fn process(&mut self, x: f64, hz: f64, resonance: f64) -> f64 {
        let amperes = self.per_hz * stretched(hz, self.sample_rate);
        for i in 0..LADDER_PAIRS { self.circuit.size(i, amperes) }
        for (i, g) in knob(resonance).into_iter().enumerate() { self.circuit.size(LADDER_PAIRS + 1 + i, g) }
        self.level * self.circuit.process([x * PAIR / INPUT])[0]
    }
}

/// `N` voices of it, as a list of steps that is made while the plug-in runs: the fastest of the three.
#[derive(Clone)]
pub struct Together<const N: usize> {
    pub circuit: Steps<N>,
    per_hz: f64,
    sample_rate: f64,
    level: f64,
}

impl<const N: usize> Together<N> {
    /// Takes memory, so not on the audio thread. None if the parts make no circuit.
    pub fn new(parts: Parts, sample_rate: f64) -> Option<Self> {
        let (c, [saw, out, _]) = whole(&parts);
        Some(Self { circuit: Steps::new(&c, &[In::Volts(saw)], &[Out::Volts(out, GROUND)], sample_rate)?, per_hz: parts.amperes(1.0), sample_rate, level: 1.0 / parts.volts() })
    }
    /// For the next sample of one voice.
    #[inline]
    pub fn set(&mut self, voice: usize, x: f64, hz: f64, resonance: f64) {
        let amperes = self.per_hz * stretched(hz, self.sample_rate);
        for i in 0..LADDER_PAIRS { self.circuit.size(i, voice, amperes) }
        for (i, g) in knob(resonance).into_iter().enumerate() { self.circuit.size(LADDER_PAIRS + 1 + i, voice, g) }
        self.circuit.input(0, voice, x * PAIR / INPUT);
    }
    #[inline]
    pub fn process(&mut self) -> [f64; N] {
        self.circuit.process();
        self.circuit.output(0).map(|y| y * self.level)
    }
}

/// One voice as it stands in the synth, in volts and amperes: with the amplifier after it, which takes the output and, past the resonance knob, a second
/// share of it, so that the bass isn't lost as the resonance goes up.
#[derive(Clone)]
pub struct Loaded {
    pub circuit: Steps<1>,
    collected: f64,
    per_hz: f64,
    sample_rate: f64,
}

/// Its number among the capacitors of `whole`: after the ladder's four, the amplifier's own, and C14, C15, C22, C23 and C16.
const C17: usize = 10;

impl Loaded {
    /// It allocates. None if the parts make no circuit.
    pub fn new(parts: Parts, sample_rate: f64) -> Option<Self> {
        let (mut c, [saw, out, wiper]) = whole(&parts);
        let (c21, c22, plus, minus) = (c.node(), c.node(), c.node(), c.node());
        c.capacitor(out, c21, 0.01e-6); // C21
        c.resistor(c21, plus, 220e3); // R121
        c.capacitor(wiper, c22, 0.01e-6); // the second C22
        c.resistor(c22, plus, 100e3); // R122
        c.resistor(plus, minus, 2.2e3); // R124
        c.resistor(minus, GROUND, 2.2e3); // R126
        c.capacitor(minus, GROUND, 10e-6); // C37
        Some(Self { circuit: Steps::by(loaded_code::WRITTEN, &c, &[In::Volts(saw)], &[Out::Volts(plus, minus), Out::Volts(out, GROUND)], sample_rate)?, collected: parts.gain / (parts.gain + 1.0), per_hz: parts.amperes(1.0), sample_rate })
    }
    /// Empties it, but for C17, which gets what the oscillator stands at on average: by itself that takes a second, and moves the input pair meanwhile.
    pub fn rest(&mut self, volts: f64) {
        self.circuit.reset();
        self.circuit.charge(C17, 0, volts);
    }
    /// Volts across the amplifier's inputs, for those of the oscillator, what is drawn from the input pair's emitters and where the resonance knob stands, 0..1.
    #[inline]
    pub fn process(&mut self, volts: f64, amperes: f64, resonance: f64) -> f64 {
        // the pair's bases give a little of it
        let amperes = amperes * self.collected;
        let amperes = self.per_hz * stretched(amperes / self.per_hz, self.sample_rate);
        for i in 0..LADDER_PAIRS { self.circuit.size(i, 0, amperes) }
        for (i, g) in knob(resonance).into_iter().enumerate() { self.circuit.size(LADDER_PAIRS + 1 + i, 0, g) }
        self.circuit.input(0, 0, volts);
        self.circuit.process();
        self.circuit.output(0)[0]
    }
}

#[cfg(test)]
mod tests;
