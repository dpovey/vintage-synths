//! The bass synth's filter from the parts on its schematic: the diode ladder, the amplifier after it and the way back through the resonance knob, each a
//! `solver::Module`, and linked. `diode::DiodeLadder` is the formula for the same circuit. Part numbers are the TB-303 service notes'.
//!
//! The ladder and the amplifier are the same on both sides, so only the difference between the sides is calculated. A part from one side to the other
//! then counts twice, and one that each side has of its own counts once.

mod loaded_code;

use crate::{
    board::{Board, halves},
    circuit::{GROUND, Node},
    parts::{Part, Parts as List},
    solver::{In, Link, Links, Module, Out},
    steps::Steps,
};
use std::f64::consts::{PI, TAU};

/// Volts for a factor e of a junction's current, and what a pair takes for each unit of its tanh.
const VT: f64 = 0.02585;
const PAIR: f64 = 2.0 * VT;

/// The circuit's list, and what stands for the parts that are only steady here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Parts {
    pub list: &'static str,
    /// What the amplifier's pair shares, in amperes: 5.33 V over R116, R112 and R109, less base currents and a
    /// junction, across R108.
    pub tail: f64,
    /// The same in the followers Q19 and Q18, across R96 and R94.
    pub followers: [f64; 2],
    /// Early voltage of the transistors: a collector's current grows by its share of this for each volt, as if a resistor lay beside it. It
    /// takes 5 % off the resonance, and with that the filter's ringing by itself.
    pub early: f64,
}
impl Parts {
    pub const STOCK: Self = Self { list: include_str!("../../../circuits/bassr81/filter.txt"), tail: 0.503e-3, followers: [0.56e-3, 0.45e-3], early: 100.0 };
    /// Volts at the output for what `process` gives as 1: a pair's tanh at the ladder's top, so that it has `DiodeLadder`'s level.
    pub fn volts(&self) -> f64 {
        0.5 * self.tail * List::read(self.list).part("R110").number()
    }
    /// The ladder's current at which it rings at `hz`: where all that its response has of odd order is nothing.
    pub fn amperes(&self, hz: f64) -> f64 {
        let list = List::read(self.list);
        let ladder = LADDER.map(|(_, c)| list.part(c).number());
        // the response's s^3 and s^1, from walking up the ladder with 1 for each junction's conductance and these for the capacitors
        let (mut v, mut i) = ([1.0, 0.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0, 0.0]);
        for c in ladder.iter().rev() {
            // the current below a capacitor is that above it and its own; the voltage below a junction is that above it and the current's
            for k in (1..5).rev() { i[k] += c / ladder[3] * v[k - 1] }
            for k in 0..5 { v[k] += i[k] }
        }
        // the current into the lowest capacitor's node is what the input gives, so the response is 1 over it
        let w = (i[1] / i[3]).sqrt();
        TAU * hz * 2.0 * ladder[3] * PAIR / w
    }
    /// The ladder, the amplifier after it and the way back. Nets of the ladder's side a stand for the difference between the two, and so do those of the amplifier's Q21b.
    fn pieces(&self) -> [List; 3] {
        List::read(self.list).cut([
            "Q12a Q12b C18 Q13 Q15 C19 Q14 Q17 C24 Q16 Q23 C26 Q22a Q22b",
            "C25 C27 R113 R114 Q21a Q21b",
            "R110 Q19 R96 C14 VR4a C15 R67 Q18 R99 R66 C22 R94 C23 R97 R98 R68 C16 R62 C17 R70",
        ], &[
            ("R69", "Q11 draws a current through it, which it doesn't change"),
            ("R115 C30 R95 C28", "both sides have them in common, so the difference between the sides doesn't see them"),
            ("Q20 R108 R109 R112 R116 C29", "they make a steady current: `tail`"),
            ("R111", "the load of the side where nothing is taken out"),
        ])
    }
}
/// Across the ladder, from the input pair up: the nets on one side, and the capacitors.
const LADDER: [(&str, &str); 4] = [("rung1a", "C18"), ("rung2a", "C19"), ("rung3a", "C24"), ("rung4a", "C26")];

/// A part that the other side has too.
fn both<'a>(list: &'a List, name: &str, other: &str) -> &'a Part {
    let (p, q) = (list.take(name), list.take(other));
    assert!((p.kind, p.value) == (q.kind, q.value), "{name} and {other} differ, and here the two sides are the same");
    p
}
/// From a supply, which doesn't move: so that end is as good as at ground.
fn from_supply(b: &mut Board, list: &List, name: &str) {
    let p = list.take(name);
    let &[supply, net] = &p.ends[..] else { panic!("{name} hasn't two ends") };
    assert!(supply.starts_with('+'), "{name} doesn't come from a supply");
    b.r(net, "gnd", p.number());
}

/// The ladder: in through the pair Q12, up through three pairs of diodes, to the pair Q22 at the top.
fn ladder(b: &mut Board, list: List, plus: Node, minus: Node) -> Node {
    let rungs = LADDER.map(|(net, _)| b.at(net));
    for (n, (_, name)) in rungs.iter().zip(LADDER) { b.c.capacitor(*n, GROUND, 2.0 * list.take(name).number()) }
    for (one, other) in [("Q12a", "Q12b"), ("Q13", "Q15"), ("Q14", "Q17"), ("Q16", "Q23"), ("Q22a", "Q22b")] { both(&list, one, other); }
    b.c.pair(plus, minus, &[(rungs[0], GROUND, 1.0)], 0.0, PAIR); // inverts, as Q21 does
    for (below, above) in [(0, rungs[1]), (1, rungs[2]), (2, rungs[3]), (3, GROUND)] {
        b.c.pair(above, rungs[below], &[(above, rungs[below], 1.0)], 0.0, PAIR);
    }
    list.place(b, &[]);
    rungs[3]
}
const LADDER_PAIRS: usize = 5;

/// The amplifier's pair, Q21, which loads the ladder's top.
fn amplifier(b: &mut Board, list: List, parts: &Parts, top: Node, collector: Node) {
    let base = b.at("b21b");
    b.c.capacitor(top, base, both(&list, "C25", "C27").number());
    b.c.resistor(base, GROUND, both(&list, "R114", "R113").number());
    // the output is taken from one side, so it has half the difference
    let gain = both(&list, "Q21b", "Q21a").of_type("gain");
    b.c.pair(base, GROUND, &[(base, GROUND, 1.0 / gain), (collector, GROUND, 0.5)], parts.tail, PAIR);
    list.place(b, &[]);
}

/// What `way_back` makes: both sides of the input pair, and C17's number.
struct Back {
    plus: Node,
    minus: Node,
    c17: usize,
}
/// From the amplifier's collector through the follower Q19, the resonance knob and the follower Q18 to one side of the input pair, and the saw's way to
/// the other. The knob is two resistors that move, above and below its wiper. `supplied`: the resistors that come from a supply.
///
/// The followers lose 1 or 2 %, which counts: at full resonance the filter is just short of ringing by itself.
fn way_back(b: &mut Board, list: List, parts: &Parts, supplied: &[&str]) -> Back {
    let collector = b.at("c21b");
    b.c.resistor(collector, GROUND, list.take("R110").number());
    b.c.resistor(collector, GROUND, 2.0 * parts.early / parts.tail); // Q21 itself
    for (name, amperes) in ["Q19", "Q18"].into_iter().zip(parts.followers) {
        let q = list.take(name);
        let (base, emitter) = (b.at(q.ends[0]), b.at(q.ends[2]));
        b.c.transistor(base, GROUND, emitter, amperes, q.of_type("gain"));
        b.c.resistor(emitter, GROUND, parts.early / amperes);
    }
    list.divider(b, "VR4a", "B");
    for name in supplied { from_supply(b, &list, name) }
    let c17 = list.take("C17");
    let c17 = b.c(c17.ends[0], c17.ends[1], c17.number());
    list.place(b, &[]);
    Back { plus: b.at("in"), minus: b.at("back"), c17 }
}
const SUPPLIED: [&str; 2] = ["R66", "R68"];

/// What turns a cutoff and a knob into the sizes of the parts that move, and the formula's volts into the circuit's.
#[derive(Clone, Copy)]
struct Scale {
    /// Amperes in the ladder for each Hz.
    per_hz: f64,
    sample_rate: f64,
    level: f64,
    /// The resonance knob, VR4, in ohms.
    knob: f64,
    /// How much of the saw R62 and R70 leave.
    input: f64,
}
impl Scale {
    fn new(parts: &Parts, sample_rate: f64) -> Self {
        let list = List::read(parts.list);
        let [above, below, knob] = ["R62", "R70", "VR4a"].map(|n| list.part(n).number());
        Self { per_hz: parts.amperes(1.0), sample_rate, level: 1.0 / parts.volts(), knob, input: below / (above + below) }
    }
    /// The current for a cutoff, so that it comes out at `hz`: the steps of a sample press the top of the range together.
    fn amperes(&self, hz: f64) -> f64 {
        self.per_hz * (self.sample_rate / PI * (PI * hz.clamp(5.0, 0.45 * self.sample_rate) / self.sample_rate).tan())
    }
    fn knob(&self, at: f64) -> [f64; 2] {
        halves(self.knob, at)
    }
    fn volts(&self, x: f64) -> f64 {
        x * PAIR / self.input
    }
}

/// In three modules. `process` is as `DiodeLadder`'s, but the resonance is where the knob stands, 0..1.
#[derive(Clone)]
pub struct Linked {
    parts: Parts,
    ladder: Module<4, LADDER_PAIRS, 0, 2, 1>,
    amplifier: Module<1, 1, 0, 1, 2>,
    way_back: Module<6, 2, 1, 1, 2>,
    pub links: Links<4>,
    scale: Scale,
}

impl Linked {
    pub fn new(parts: Parts, sample_rate: f64) -> Self {
        let [l, a, w] = parts.pieces();
        let board = || Board::new(&[]);
        let mut b = board();
        let input = b.c.source();
        let top = ladder(&mut b, l, input, GROUND);
        let ladder = Module::new(&b.c, [], [In::Volts(input), In::Amps(top)], [Out::Volts(top, GROUND)], sample_rate);
        let mut b = board();
        // what its collector draws, it takes from a source, which hands that on
        let (top, collector) = (b.c.source(), b.c.source());
        amplifier(&mut b, a, &parts, top, collector);
        let amplifier = Module::new(&b.c, [], [In::Volts(top)], [Out::Amps(collector), Out::Amps(top)], sample_rate);
        let mut b = board();
        let (saw, out) = (w.edge("WAVE"), w.edge("OUT"));
        let (collector, saw) = (b.at("c21b"), b.source(saw));
        let back = way_back(&mut b, w, &parts, &SUPPLIED);
        let out = b.volts(out);
        let way_back = Module::new(&b.c, [In::Volts(saw)], [In::Amps(collector)], [Out::Volts(back.plus, back.minus), out], sample_rate);
        let links = Links::new([
            Link { from: (2, 0), to: (0, 0), gain: 1.0 },
            Link { from: (1, 1), to: (0, 1), gain: -1.0 },
            Link { from: (0, 0), to: (1, 0), gain: 1.0 },
            Link { from: (1, 0), to: (2, 0), gain: -1.0 },
        ], &[&ladder, &amplifier, &way_back]);
        Self { parts, ladder, amplifier, way_back, links, scale: Scale::new(&parts, sample_rate) }
    }
    pub fn parts(&self) -> &Parts {
        &self.parts
    }
    #[inline]
    pub fn process(&mut self, x: f64, hz: f64, resonance: f64) -> f64 {
        let amperes = self.scale.amperes(hz);
        for i in 0..LADDER_PAIRS { self.ladder.size(i, amperes) }
        for (i, g) in self.scale.knob(resonance).into_iter().enumerate() { self.way_back.size(i, g) }
        self.way_back.input(0, self.scale.volts(x));
        self.links.run(&mut [&mut self.ladder, &mut self.amplifier, &mut self.way_back]);
        self.scale.level * self.way_back.output(1)
    }
}

/// In one piece: the saw's node, the output, and C17's number. `loading`: what hangs on the output and the wiper, and its resistors that come from a supply.
fn whole(parts: &Parts, loading: Option<(List, &[&'static str])>) -> (Board, [Node; 2], usize) {
    let [l, a, w] = parts.pieces();
    let (w, more) = match loading { Some((list, supplied)) => (w.with(list), supplied), None => (w, &[][..]) };
    let mut b = Board::new(&[]);
    let (saw, out) = (b.source(w.edge("WAVE")), w.edge("OUT"));
    let (plus, minus) = (b.c.node(), b.c.node());
    let top = ladder(&mut b, l, plus, minus);
    let collector = b.at("c21b");
    amplifier(&mut b, a, parts, top, collector);
    let back = way_back(&mut b, w, parts, &[&SUPPLIED, more].concat());
    // the pair's bases take nothing here
    b.c.amplifier(back.plus, plus, plus);
    b.c.amplifier(back.minus, minus, minus);
    let out = b.at(out);
    (b, [saw, out], back.c17)
}

/// In one piece: slower, and what `Linked` is tested against.
#[derive(Clone)]
pub struct Whole {
    circuit: Module<11, 8, 1, 0, 1>,
    scale: Scale,
}

impl Whole {
    pub fn new(parts: Parts, sample_rate: f64) -> Self {
        let (b, [saw, out], _) = whole(&parts, None);
        Self { circuit: Module::new(&b.c, [In::Volts(saw)], [], [Out::Volts(out, GROUND)], sample_rate), scale: Scale::new(&parts, sample_rate) }
    }
    #[inline]
    pub fn process(&mut self, x: f64, hz: f64, resonance: f64) -> f64 {
        let amperes = self.scale.amperes(hz);
        for i in 0..LADDER_PAIRS { self.circuit.size(i, amperes) }
        for (i, g) in self.scale.knob(resonance).into_iter().enumerate() { self.circuit.size(LADDER_PAIRS + 1 + i, g) }
        self.scale.level * self.circuit.process([self.scale.volts(x)])[0]
    }
}

/// `N` voices of it, as a list of steps that is made while the plug-in runs: the fastest of the three.
#[derive(Clone)]
pub struct Together<const N: usize> {
    pub circuit: Steps<N>,
    scale: Scale,
}

impl<const N: usize> Together<N> {
    /// Takes memory, so not on the audio thread. None if the parts make no circuit.
    pub fn new(parts: Parts, sample_rate: f64) -> Option<Self> {
        let (b, [saw, out], _) = whole(&parts, None);
        Some(Self { circuit: Steps::new(&b.c, &[In::Volts(saw)], &[Out::Volts(out, GROUND)], sample_rate)?, scale: Scale::new(&parts, sample_rate) })
    }
    /// For the next sample of one voice.
    #[inline]
    pub fn set(&mut self, voice: usize, x: f64, hz: f64, resonance: f64) {
        let amperes = self.scale.amperes(hz);
        for i in 0..LADDER_PAIRS { self.circuit.size(i, voice, amperes) }
        for (i, g) in self.scale.knob(resonance).into_iter().enumerate() { self.circuit.size(LADDER_PAIRS + 1 + i, voice, g) }
        self.circuit.input(0, voice, self.scale.volts(x));
    }
    #[inline]
    pub fn process(&mut self) -> [f64; N] {
        self.circuit.process();
        self.circuit.output(0).map(|y| y * self.scale.level)
    }
}

/// One voice as it stands in the synth, in volts and amperes: with the amplifier after it, which takes the output and, past the resonance knob, a second
/// share of it, so that the bass isn't lost as the resonance goes up.
#[derive(Clone)]
pub struct Loaded {
    pub circuit: Steps<1>,
    c17: usize,
    collected: f64,
    scale: Scale,
}

/// The way into the amplifier: the first parts of its own list.
fn loading() -> List {
    let [l] = List::read(include_str!("../../../circuits/bassr81/amplifier.txt")).cut(["C21 R121 C22b R122 R124 R126 C37"], &[
        ("IC15 R125", "its inputs take no current here"),
        ("D36 R134 C41 Q32 R130 R132 R123 C42 D35 R133 R131 Q31 R119 C36 R120 D27b", "the volume's envelope: the plug-in's `control`"),
        ("R127 R129 R128 R162 C40 IC15b C38 VR8 R155 C59 Q34 R157 C52 R154 R158 Q33 R160 R153 R136 C53 C56 R161 R165", "what follows: the plug-in's `amplifier`"),
    ]);
    l
}

impl Loaded {
    /// It allocates. None if the parts make no circuit.
    pub fn new(parts: Parts, sample_rate: f64) -> Option<Self> {
        let loading = loading();
        let ends = [0, 1].map(|i| loading.part("R124").ends[i]);
        let (mut b, [saw, out], c17) = whole(&parts, Some((loading, &["R126"])));
        let [plus, minus] = ends.map(|n| b.at(n));
        let gain = List::read(parts.list).part("Q12a").of_type("gain");
        Some(Self { circuit: Steps::by(loaded_code::WRITTEN, &b.c, &[In::Volts(saw)], &[Out::Volts(plus, minus), Out::Volts(out, GROUND)], sample_rate)?, c17, collected: gain / (gain + 1.0), scale: Scale::new(&parts, sample_rate) })
    }
    /// Empties it, but for C17, which gets what the oscillator stands at on average: by itself that takes a second, and moves the input pair meanwhile.
    pub fn rest(&mut self, volts: f64) {
        self.circuit.reset();
        self.circuit.charge(self.c17, 0, volts);
    }
    /// Volts across the amplifier's inputs, for those of the oscillator, what is drawn from the input pair's emitters and where the resonance knob stands, 0..1.
    #[inline]
    pub fn process(&mut self, volts: f64, amperes: f64, resonance: f64) -> f64 {
        // the pair's bases give a little of it
        let amperes = self.scale.amperes(amperes * self.collected / self.scale.per_hz);
        for i in 0..LADDER_PAIRS { self.circuit.size(i, 0, amperes) }
        for (i, g) in self.scale.knob(resonance).into_iter().enumerate() { self.circuit.size(LADDER_PAIRS + 1 + i, 0, g) }
        self.circuit.input(0, 0, volts);
        self.circuit.process();
        self.circuit.output(0)[0]
    }
}

#[cfg(test)]
mod tests;
