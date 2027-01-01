//! Two circuits of `widest`, part by part: the whole sound path round its delay chip, and what quiets the delayed sound while nothing plays. Their parts are in `circuits/flangean79`, and
//! `notes/flange-an79.md` says where each value is from.
use crate::{board::{VT, halves}, parts::{LeftOut, Parts, sharp_stops}, solver::{In, Out, Which}, steps::Steps};
#[cfg(test)]
use crate::circuit::Circuit;

#[path = "widest_written.rs"]
mod written;
#[path = "widest_gate_written.rs"]
mod gate_written;

/// The contact of HARMONICS, closed and open, in siemens.
const CONTACT: [f64; 2] = [1.0, 1e-9];
/// The most that a slow op-amp's inside is driven with here, in amperes: what its two inputs come apart by when its output stands at an end.
const DRIVES: f64 = 20e-3;
const SUPPLIES: [LeftOut; 3] = [
    ("R6 C4 R7 R8 C5 IC2D", "they make the supply and half of it, which stand still here"),
    ("R17 C12 R16 R15 C11", "the chip's own supply and a steady voltage for it"),
    ("R18 R19 R20 R21", "the chip's outputs are as loud as they are behind these"),
];

struct Drawn {
    board: crate::board::Board,
    inputs: Vec<In>,
    given: Vec<f64>,
    outputs: Vec<Out>,
    moves: Vec<Which>,
    numbers: Vec<f64>,
}

/// Half the supply, in volts; and the supplies as inputs, which come after the others.
fn rails(b: &mut crate::board::Board, list: &Parts) -> (f64, Vec<(In, f64)>) {
    (list.supplies().iter().find(|s| s.0 == "half").unwrap().1, list.supplies().iter().map(|(n, v)| (In::Volts(b.at(n)), *v)).collect())
}

fn sound() -> Drawn {
    let list = Parts::read(include_str!("../../../../circuits/flangean79/sound.txt"));
    let mut b = list.board();
    let [jack, wet] = [list.edge("B"), "chip-out"].map(|n| b.source(n));
    // of each row's two outputs one has the sound and the other rests, in turns: so half of the resistors behind them see it at any time
    let rests = b.at("half");
    for (row, [now, then]) in [("IC8a", ["wet1", "wet2"]), ("IC8b", ["wet3", "wet4"])] {
        assert_eq!(list.take(row).ends[3..], [now, then]);
        b.call(now, wet);
        b.call(then, rests);
    }
    // these two come to their ends. How quickly their outputs go at most is left out: a tone at full scale asks for that from 7 kHz up
    for loud in ["IC1A", "IC1B"] {
        let [plus, minus, out, supply] = [0, 1, 2, 3].map(|i| b.at(list.part(loud).ends[i]));
        let (ic, volts) = (list.take(loud), list.supplies().iter().find(|s| s.0 == "ic-supply").unwrap().1);
        let inside = b.c.slow_amplifier(plus, minus, out, ic.of_type("hertz"));
        sharp_stops(&mut b.c, inside, (ic.of_type("bottom"), volts - ic.of_type("top")), (supply, volts), DRIVES);
    }
    // two diodes in a row pass one current, so they are one that takes twice the volts
    for (pair, [from, to]) in [(["D1", "D2"], ["held", "clip"]), (["D3", "D4"], ["clip", "held"])] {
        let (d, [from, to]) = (list.both(pair[0], pair[1]), [from, to].map(|n| b.at(n)));
        b.c.diode(from, to, d.of_type("is"), 2.0 * d.of_type("slope") * VT);
    }
    // as fast as these are; they never come near their ends, as the delay chip's own window is narrower
    for quiet in ["IC2C", "IC1C", "IC1D", "IC2B"] {
        let [plus, minus, out] = [0, 1, 2].map(|i| b.at(list.part(quiet).ends[i]));
        b.c.slow_amplifier(plus, minus, out, list.take(quiet).of_type("hertz"));
    }
    let (enhance, all) = list.divider(&mut b, "P1", "B");
    // the transistor as the ohms that the volts at its gate give it, as little is across it
    let q = list.take("Q1");
    let (drain, source) = (b.at(q.ends[1]), b.at(q.ends[2]));
    let quiets = b.c.swept(drain, source, 0.5 * q.of_type("shut") / q.of_type("amperes"));
    let even = list.contact(&mut b, "SW1");
    for (which, [least, most]) in [(enhance[0], [1.0 / (1.1 * all), 1.0]), (enhance[1], [1.0 / (1.1 * all), 1.0]), (quiets, [1e-9, 0.1]), (even, [CONTACT[1], CONTACT[0]])] { b.c.goes(which, [least, most]) }
    for (which, size) in enhance.into_iter().zip(halves(all, 0.5)) { b.stands(which, size) }
    b.stands(quiets, 1e-9);
    b.stands(even, CONTACT[0]);
    let out = list.edge("C");
    let outputs = ["chip-in", "first"].map(|n| b.volts(n));
    let out = b.volts(out);
    let numbers = vec![all, q.of_type("amperes"), q.of_type("shut"), list.part("R37").number()];
    let (half, rails) = rails(&mut b, &list);
    let (inputs, given) = [(In::Volts(jack), 0.0), (In::Volts(wet), half)].into_iter().chain(rails).unzip();
    list.place(&mut b, &SUPPLIES);
    Drawn { board: b, inputs, given, outputs: vec![out, outputs[0], outputs[1]], moves: vec![enhance[0], enhance[1], quiets, even], numbers }
}

/// Left and right through one such circuit each, with the same knobs. Volts are those from the chip's resting point.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    drawn: Moving,
    /// Where the chip's input and the first op-amp rest.
    rests: [f64; 2],
    half: f64,
}
struct Moving {
    enhance: [Which; 2],
    quiets: Which,
    even: Which,
    /// Ohms of ENHANCE and between the contact and what it switches; and the transistor's amperes and volts.
    ohms: [f64; 2],
    transistor: [f64; 2],
}
impl Path {
    pub(super) fn new(sample_rate: f64) -> Self {
        let d = sound();
        let mut steps = Steps::at_rest(Some(written::WRITTEN), &d.board.c, &d.inputs, &d.outputs, sample_rate, &d.given).expect("every node has a way through fixed parts");
        steps.opens_at(1e-7);
        steps.process();
        let rests = [steps.output(1)[0], steps.output(2)[0]];
        steps.reset();
        Self { steps, drawn: Moving { enhance: [d.moves[0], d.moves[1]], quiets: d.moves[2], even: d.moves[3], ohms: [d.numbers[0], d.numbers[3]], transistor: [d.numbers[1], d.numbers[2]] }, rests, half: d.given[1] }
    }
    /// `even`: the contact's share of the way over.
    #[inline]
    pub(super) fn turn(&mut self, enhance: f64, even: f64) {
        let m = &self.drawn;
        let [a, b] = halves(m.ohms[0], enhance);
        // so that what gets past it goes in a straight line as it goes over, and nothing clicks
        let contact = (even / (1.0 - even).max(1e-9) / m.ohms[1]).clamp(CONTACT[1], CONTACT[0]);
        for (which, size) in [(m.enhance[0], a), (m.enhance[1], b), (m.even, contact)] { for l in 0..2 { self.steps.size(which, l, size) } }
    }
    /// Volts at the transistor's gate, left and right.
    #[inline]
    pub(super) fn gate(&mut self, volts: [f64; 2]) {
        let [amperes, shut] = self.drawn.transistor;
        for (l, v) in volts.into_iter().enumerate() {
            let open = 1.0 + (v - self.half).min(0.0) / shut;
            self.steps.size(self.drawn.quiets, l, (2.0 * amperes / shut * open).max(1e-9));
        }
    }
    /// Volts at the jack and out of the chip. Gives what comes out, what goes into the chip, and what the first op-amp gives.
    #[inline]
    pub(super) fn process(&mut self, jack: [f64; 2], wet: [f64; 2]) -> [[f64; 2]; 3] {
        for l in 0..2 {
            self.steps.input(0, l, jack[l]);
            self.steps.input(1, l, self.half + wet[l]);
        }
        self.steps.process();
        let [into, first] = [0, 1].map(|i| self.steps.output(1 + i).map(|v| v - self.rests[i]));
        [self.steps.output(0), into, first]
    }
    pub(super) fn clear(&mut self) { self.steps.reset() }
}

/// So many ohms and a tenth of one stay in THRESHOLD at its end.
fn gate() -> Drawn {
    let list = Parts::read(include_str!("../../../../circuits/flangean79/gate.txt"));
    let mut b = list.board();
    let first = b.source(list.edge("FIRST"));
    for chip in ["IC3A", "IC3B"] { list.chip(&mut b, chip) }
    let (threshold, all) = list.track(&mut b, "P2", "B falls");
    b.c.goes(threshold, [0.9 / all, 10.0]);
    b.stands(threshold, 1.0 / all);
    let out = b.volts(list.edge("GATE"));
    let (half, rails) = rails(&mut b, &list);
    let (inputs, given) = [(In::Volts(first), half)].into_iter().chain(rails).unzip();
    list.place(&mut b, &[]);
    Drawn { board: b, inputs, given, outputs: vec![out], moves: vec![threshold], numbers: vec![all, half] }
}
/// What THRESHOLD lets through, left and right.
pub(super) struct Gate {
    pub(super) steps: Steps<2>,
    threshold: Which,
    ohms: f64,
    half: f64,
}
impl Gate {
    pub(super) fn new(sample_rate: f64) -> Self {
        let d = gate();
        let mut steps = Steps::at_rest(Some(gate_written::WRITTEN), &d.board.c, &d.inputs, &d.outputs, sample_rate, &d.given).expect("every node has a way through fixed parts");
        steps.opens_at(1e-7);
        Self { steps, threshold: d.moves[0], ohms: d.numbers[0], half: d.numbers[1] }
    }
    #[inline]
    pub(super) fn turn(&mut self, threshold: f64) {
        for l in 0..2 { self.steps.size(self.threshold, l, 1.0 / (self.ohms * (1.0 - threshold) + 0.1)) }
    }
    /// What the first op-amp gives, from where it rests; volts at the transistor's gate.
    #[inline]
    pub(super) fn process(&mut self, first: [f64; 2]) -> [f64; 2] {
        for l in 0..2 { self.steps.input(0, l, self.half + first[l]) }
        self.steps.process();
        self.steps.output(0)
    }
    pub(super) fn clear(&mut self) { self.steps.reset() }
}
#[cfg(test)]
pub(super) fn netlists() -> [String; 2] {
    [sound(), gate()].map(|d| { let c: &Circuit = &d.board.c; c.netlist(&d.inputs, &d.outputs, &d.given) })
}
