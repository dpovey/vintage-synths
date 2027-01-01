//! What the voices' circuits share: a drawing that is solved, and one that is solved only now and then while nothing in it is quick.
//!
//! Values and wiring are from Roland's service notes for the CR-78 of 20 June 1979; `scripts/drumr78_circuits.py` has the same circuits for ngspice, typed on their own.

use synth_dsp::{
    board::Board,
    solver::{In, Which},
    steps::{Steps, Written},
};

/// The voices' supply.
pub const SUPPLY: f64 = 15.0;
/// What a trigger's driver leaves when it pulls its wire down.
pub const DOWN: f64 = 0.05;
/// Gains of the transistors that amplify, 2SC900, and of those that switch, 2SC1815: in the middle of their types' ranges.
pub const AMPLIFIES: f64 = 400.0;
pub const SWITCHES: f64 = 300.0;
/// The first at a collector that stays at the supply: the Early effect, with the 100 V that are usual, lets that much more through.
pub const LIFTED: f64 = AMPLIFIES * 1.145;
const SATURATION: f64 = 1e-14;
/// The amplifier's input with all that hangs on the bus: what a voice is solved into. Between this and the real bus, `amp::Input`, only the small sources' own resistances differ.
pub const BUS: f64 = 3.3e3;

/// A transistor of the kind that can shut or saturate.
pub fn npn(b: &mut Board, collector: &'static str, base: &'static str, emitter: &'static str, gain: f64) {
    let [k, b_, e] = [collector, base, emitter].map(|n| b.at(n));
    b.c.npn(b_, k, e, SATURATION, gain, 1.0);
}
/// One whose collector stays far above its base.
pub fn amplifies(b: &mut Board, collector: &'static str, base: &'static str, emitter: &'static str, gain: f64) {
    let [k, b_, e] = [collector, base, emitter].map(|n| b.at(n));
    b.c.npn_follower(b_, k, e, SATURATION, gain);
}
/// What a transistor's collector lets through for the volts across it, as a resistor at the current it rests with: 100 V is usual for where its curves meet (the Early effect).
pub fn leaks(b: &mut Board, collector: &'static str, emitter: &'static str, amperes: f64) { b.r(collector, emitter, 104.0 / amperes) }
/// Between collector and base, at some 10 V: its gain makes this count for the treble.
pub const INSIDE: f64 = 1.3e-12;
/// A coil with its wire's resistance behind it. Solved in steps it would ring a little too low with `farads`, so it is made smaller by as much.
pub fn coil(b: &mut Board, from: &'static str, inside: &'static str, to: &'static str, [henries, ohms, farads]: [f64; 3], sr: f64) {
    let half = 0.5 / ((henries * farads).sqrt() * sr);
    let [x, y] = [from, inside].map(|n| b.at(n));
    b.c.inductor(x, y, henries * (half / half.tan()).powi(2));
    b.r(inside, to, ohms);
}

/// A circuit with its supply on, and `K` knobs as they were last set.
#[derive(Clone)]
pub struct Drawn<const K: usize> {
    pub steps: Steps<1>,
    parts: [Which; K],
    sizes: [f64; K],
    /// How many supplies come before its inputs.
    first: usize,
}
impl<const K: usize> Drawn<K> {
    /// `inputs` with what they are at rest, and `out`, by the names of their nodes; `knobs` with the siemens they have at rest.
    pub fn new(mut b: Board, written: Written<1>, supplies: usize, inputs: &[(In, f64)], out: &[&'static str], knobs: [(Which, f64); K], sr: f64) -> Self {
        let out: Vec<_> = out.iter().map(|n| b.volts(n)).collect();
        Self { steps: b.rested(written, inputs, &out, &knobs, sr), parts: knobs.map(|k| k.0), sizes: knobs.map(|k| k.1), first: supplies }
    }
    #[inline]
    pub fn turn(&mut self, sizes: [f64; K]) {
        for i in 0..K { if sizes[i] != self.sizes[i] { self.steps.size(self.parts[i], 0, sizes[i]) } }
        self.sizes = sizes;
    }
    #[inline]
    pub fn next<const E: usize, const O: usize>(&mut self, x: [f64; E]) -> [f64; O] {
        for (i, x) in x.into_iter().enumerate() { self.steps.input(self.first + i, 0, x) }
        self.steps.process();
        std::array::from_fn(|i| self.steps.output(i)[0])
    }
    pub fn settle(&mut self) { self.steps.reset() }
}

/// A circuit that a stroke moves at once and that then only runs down, over tens of milliseconds. For `QUICK_S` after the stroke it is solved at each sample, and then `SLOW_HZ` times a
/// second, with straight lines between.
#[derive(Clone)]
pub struct Paced<const K: usize, const O: usize> {
    quick: Drawn<K>,
    slow: Drawn<K>,
    /// Samples since the stroke, and how many until `slow` takes over; how many one step of that stands for, and how many of those have passed.
    since: u32,
    settled: u32,
    each: u32,
    at: u32,
    from: [f64; O],
    to: [f64; O],
}
const SLOW_HZ: f64 = 12e3;
const QUICK_S: f64 = 0.003;
/// `at` before there is anything to go on from.
const AT_REST: u32 = u32::MAX;
/// `at` when `slow` has just taken over.
const HANDED: u32 = u32::MAX - 1;
impl<const K: usize, const O: usize> Paced<K, O> {
    pub fn new(circuit: impl Fn(f64) -> Drawn<K>, sr: f64) -> Self {
        let each = (sr / SLOW_HZ).round().max(1.0);
        let settled = (QUICK_S * sr) as u32;
        Self { quick: circuit(sr), slow: circuit(sr / each), since: settled + 1, settled, each: each as u32, at: AT_REST, from: [0.0; O], to: [0.0; O] }
    }
    /// The next sample has a stroke.
    pub fn strike(&mut self) {
        if self.since > self.settled { self.quick.steps.take_over(&self.slow.steps) }
        self.since = 0;
    }
    #[inline]
    pub fn next<const E: usize>(&mut self, x: [f64; E], knobs: [f64; K]) -> [f64; O] {
        if self.since <= self.settled {
            self.quick.turn(knobs);
            self.to = self.quick.next(x);
            if self.since == self.settled {
                self.slow.steps.take_over(&self.quick.steps);
                self.at = HANDED;
            }
            self.since += 1;
            return self.to;
        }
        if self.at >= self.each {
            self.slow.turn(knobs);
            let to = self.slow.next(x);
            // what a capacitor hands over is its volts without its current, which is where it stood half a step before: so the first step ends after half of one
            (self.at, self.from) = match self.at {
                AT_REST => (0, to),
                HANDED => (self.each / 2, std::array::from_fn(|i| 2.0 * self.to[i] - to[i])),
                _ => (0, self.to),
            };
            self.to = to;
        }
        self.at += 1;
        let share = self.at as f64 / self.each as f64;
        std::array::from_fn(|i| self.from[i] + (self.to[i] - self.from[i]) * share)
    }
    pub fn settle(&mut self) {
        self.quick.settle();
        self.slow.settle();
        (self.since, self.at) = (self.settled + 1, AT_REST);
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.quick.steps.missed + self.slow.steps.missed }
}
