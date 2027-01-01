//! A high-pass and a four-pole low-pass filter from their parts, for several voices at once: the Jupiter-8's. The module board's drawing, voice A, in
//! Roland's service notes (JP-8, second edition, p. 12), has every value but the chips' insides.
//!
//! The low-pass is an IR3109: four stages, each a pair of transistors that charges 240 pF, and a follower. Each stage turns the sound over and is fed
//! back through 68 k, into 560 ohms, which is what keeps the pairs nearly straight. A BA662 takes the sound after all four back to the first,
//! for the resonance, and some of the input with it, so that less of the bass is lost. 24 dB listens after the fourth stage and 12 dB after the second: the
//! resonance goes round all four either way.
//!
//! The high-pass is another BA662 with 680 pF. Both chips are taken as a plain pair of transistors, and their followers and the FET as perfect.

use crate::{circuit::{Circuit, GROUND, Node}, solver::{In, Out}, steps::Steps};

/// Volts across a pair's bases for each unit of its tanh: twice the thermal voltage.
pub const PAIR: f64 = 0.0517;
const STAGE: f64 = 240e-12;
const ROUND: f64 = 68e3;
const FOOT: f64 = 560.0;
const HIGH: f64 = 680e-12;
const HIGH_ROUND: f64 = 150e3;
const HIGH_FOOT: f64 = 470.0;
const BACK: f64 = 100e3;
const BACK_FOOT: f64 = 1.5e3;
/// What comes from the mixer when one oscillator is all the way up: 10 V from top to bottom.
pub const VOLTS: f64 = 5.0;

const RESONANCE: usize = 4;
const HIGH_PASS: usize = 5;

/// A resistor or a capacitor of the drawing, by its number there, between two of `NODES`.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub number: &'static str,
    pub capacitor: bool,
    /// Ohms or farads.
    pub value: f64,
    pub ends: [&'static str; 2],
}
const fn ohms(number: &'static str, value: f64, a: &'static str, b: &'static str) -> Part { Part { number, capacitor: false, value, ends: [a, b] } }
const fn farads(number: &'static str, value: f64, a: &'static str, b: &'static str) -> Part { Part { number, capacitor: true, value, ends: [a, b] } }

/// `mix` comes from the mixer. `two` and `four` are the outputs for 12 and 24 dB.
pub const NODES: [&str; 22] = [
    "ground", "mix", "high", "high foot", "high out", "foot 1", "cap 1", "one", "foot 2", "cap 2", "two", "foot 3", "cap 3", "three", "foot 4", "cap 4", "four",
    "share", "divider", "plus", "back", "minus",
];
/// All its parts but the chips. The circuit that sounds is made from them, and so is the page that draws it.
pub const PARTS: [Part; 27] = [
    farads("C45A", HIGH, "mix", "high"), ohms("R141A", HIGH_ROUND, "high out", "high foot"), ohms("R142A", HIGH_FOOT, "high foot", "ground"),
    ohms("R145A", 150e3, "high out", "foot 1"),
    ohms("R139A", FOOT, "foot 1", "ground"), farads("C47A", STAGE, "cap 1", "ground"), ohms("R146A", ROUND, "foot 1", "one"), ohms("R147A", ROUND, "one", "foot 2"),
    ohms("R148A", FOOT, "foot 2", "ground"), farads("C48A", STAGE, "cap 2", "ground"), ohms("R149A", ROUND, "foot 2", "two"), ohms("R150A", ROUND, "two", "foot 3"),
    ohms("R155A", FOOT, "foot 3", "ground"), farads("C50A", STAGE, "cap 3", "ground"), ohms("R154A", ROUND, "foot 3", "three"), ohms("R153A", ROUND, "three", "foot 4"),
    ohms("R152A", FOOT, "foot 4", "ground"), farads("C49A", STAGE, "cap 4", "ground"), ohms("R151A", ROUND, "foot 4", "four"),
    farads("C46A", 0.1e-6, "high out", "share"), ohms("R137A", 150e3, "share", "divider"), ohms("R138A", 10e3, "divider", "ground"), ohms("R136A", BACK, "divider", "plus"), ohms("R134A", BACK_FOOT, "plus", "ground"),
    farads("C44A", 0.47e-6, "four", "back"), ohms("R135A", BACK, "back", "minus"), ohms("R133A", BACK_FOOT, "minus", "ground"),
];
/// The followers in and after the chips, from and to. They are perfect.
pub const FOLLOWERS: [[&str; 2]; 5] = [["high", "high out"], ["cap 1", "one"], ["cap 2", "two"], ["cap 3", "three"], ["cap 4", "four"]];
/// The chips' pairs of transistors: their bases, and from where to where they send a current.
pub const PAIRS: [[&str; 4]; 6] = [
    ["foot 1", "ground", "cap 1", "ground"], ["foot 2", "ground", "cap 2", "ground"], ["foot 3", "ground", "cap 3", "ground"], ["foot 4", "ground", "cap 4", "ground"],
    ["plus", "minus", "ground", "foot 1"], ["high foot", "ground", "high", "ground"],
];
/// Between which hertz the low-pass and the high-pass go, and how much goes round at most: what the Jupiter-8's controls ask for and a little more, and twice as much round, which its page shows.
const HZ: [f64; 2] = [4.5, 38e3];
const HIGH_HZ: [f64; 2] = [0.5, 3.1e3];
const MOST_BACK: f64 = 8.0;
/// What a pair is stretched by at most, where `JetFilter::amperes` holds it: tan(x) / x at 0.45 of a turn.
const STRETCH: f64 = 4.5;
/// What the pairs of a stage, the resonance and the high-pass pass for a small voltage, in amperes a volt, at a cutoff, so much going round, and a high-pass.
pub fn siemens(hz: f64, back: f64, high_hz: f64) -> [f64; 3] {
    let turn = |hz: f64, farads: f64, share: f64| std::f64::consts::TAU * hz * farads / share;
    [turn(hz, STAGE, FOOT / (ROUND + 2.0 * FOOT)), back * (BACK + BACK_FOOT) / (BACK_FOOT * ROUND), turn(high_hz, HIGH, HIGH_FOOT / (HIGH_ROUND + HIGH_FOOT))]
}

/// The circuit, its input, and its outputs after two stages and after four.
fn drawing() -> (Circuit, Node, [Node; 2]) {
    let mut c = Circuit::default();
    let nodes = NODES.map(|n| match n { "ground" => GROUND, "mix" => c.source(), _ => c.node() });
    let at = |name: &str| nodes[NODES.iter().position(|n| *n == name).expect("a node of the drawing")];
    for p in PARTS {
        let [a, b] = p.ends.map(at);
        if p.capacitor { c.capacitor(a, b, p.value) } else { c.resistor(a, b, p.value) }
    }
    for [from, to] in FOLLOWERS { c.amplifier(at(from), at(to), at(to)) }
    for (i, [plus, minus, from, to]) in PAIRS.into_iter().enumerate() {
        c.pair(at(plus), at(minus), &[(at(from), at(to), 1.0)], if i < RESONANCE { 1e-5 } else { 0.0 }, PAIR);
    }
    let ends = [0, 1].map(|i| siemens(HZ[i], [1e-6, MOST_BACK][i], HIGH_HZ[i]).map(|x| x * PAIR));
    for i in 0..PAIRS.len() {
        let kind = i.saturating_sub(RESONANCE - 1);
        c.goes(i, [ends[0][kind], ends[1][kind] * if i == RESONANCE { 1.0 } else { STRETCH }]);
    }
    (c, at("mix"), [at("two"), at("four")])
}

mod code;

/// How many voices one of them plays.
pub const VOICES: usize = 4;
/// `VOICES` of it. Run it oversampled.
#[derive(Clone)]
pub struct JetFilter {
    pub circuit: Steps<VOICES>,
    sample_rate: f64,
}

impl JetFilter {
    /// Takes memory, so not on the audio thread.
    pub fn new(sample_rate: f64) -> Self {
        let (c, mix, [two, four]) = drawing();
        let circuit = Steps::by(code::WRITTEN, &c, &[In::Volts(mix)], &[Out::Volts(two, GROUND), Out::Volts(four, GROUND)], sample_rate).expect("the drawing is whole");
        Self { circuit, sample_rate }
    }
    pub fn reset(&mut self) {
        self.circuit.reset();
    }
    /// What the pair of a stage needs to turn at `hz`, stretched as the trapezoidal rule squeezes it.
    fn amperes(&self, hz: f64, farads: f64, share: f64) -> f64 {
        let w = 2.0 * self.sample_rate * (std::f64::consts::PI * hz.min(0.45 * self.sample_rate) / self.sample_rate).tan();
        w * farads * PAIR / share
    }
    /// For the next sample of one voice. `x` in volts at the mixer. `back`: how much goes round, which rings from about 4.
    #[inline]
    pub fn set(&mut self, voice: usize, x: f64, high_hz: f64, hz: f64, back: f64) {
        let low = self.amperes(hz, STAGE, FOOT / (ROUND + 2.0 * FOOT));
        for i in 0..4 { self.circuit.size(i, voice, low) }
        self.circuit.size(RESONANCE, voice, back * PAIR * (BACK + BACK_FOOT) / (BACK_FOOT * ROUND));
        let high = self.amperes(high_hz, HIGH, HIGH_FOOT / (HIGH_ROUND + HIGH_FOOT));
        self.circuit.size(HIGH_PASS, voice, high);
        self.circuit.input(0, voice, x);
    }
    /// After two stages, and after four, in volts.
    #[inline]
    pub fn process(&mut self) -> [[f64; VOICES]; 2] {
        self.circuit.process();
        [self.circuit.output(0), self.circuit.output(1)]
    }
}

#[cfg(test)]
mod tests;
