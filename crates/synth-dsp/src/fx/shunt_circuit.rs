//! The circuits of `shunt`, from the lists of their parts in `circuits/compur70`. The gain cell and its preamplifier are solved at every step, as one: some of the preamplifier's sound goes back to the
//! gain cell's transistor. What only bends is a curve. `notes/comp-ur70.md` says where each value is from.
use super::super::table::Table;
use crate::{
    board::Board,
    circuit::{Circuit, GROUND, Node},
    parts::{LeftOut, Part, Parts},
    solver::{In, Out},
    steps::Steps,
};

#[path = "shunt_written/cell.rs"]
mod cell_written;

pub(super) fn cell_list() -> Parts { Parts::read(include_str!("../../../../circuits/compur70/cell.txt")) }
pub(super) fn line_list() -> Parts { Parts::read(include_str!("../../../../circuits/compur70/line.txt")) }
pub(super) fn side_list() -> Parts { Parts::read(include_str!("../../../../circuits/compur70/side.txt")) }
pub(super) fn meter_list() -> Parts { Parts::read(include_str!("../../../../circuits/compur70/meter.txt")) }
fn beside(a: f64, b: f64) -> f64 { a * b / (a + b) }

/// Well below what any part that matters carries at rest.
const OPENS: f64 = 1e-5;
/// Volts with which the gate's junction conducts: the line that holds its volts can go further up, the gate can't.
pub(super) const GATE_TOP_V: f64 = 0.45;

/// From behind the input transformer's first coil to OUTPUT's upper end, for both sides. Its inputs: the sound, and the volts that the side chain holds.
/// Its outputs: the sound, and the gate's volts.
#[derive(Clone)]
pub(super) struct Cell {
    pub(super) steps: Steps<2>,
    sound: usize,
    turns: f64,
    /// The capacitor that leads the sound to the gate stands on what the side chain holds: which it is, its volts at rest, and those of the side chain then.
    leads: (usize, f64, f64),
}
impl Cell {
    /// `held`: the side chain's volts at rest.
    pub(super) fn new(sample_rate: f64, held: f64) -> Self { Self::with(sample_rate, held, true) }
    pub(super) fn with(sample_rate: f64, held: f64, written: bool) -> Self {
        let list = cell_list();
        let turns = list.take("T1").of_type("turns");
        let mut b = list.board();
        b.source("secondary");
        b.source("held");
        let q = list.take("Q1");
        let [gate, drain, source] = [0, 1, 2].map(|i| b.at(q.ends[i]));
        let shut = q.of_type("shut");
        b.c.soft_n_channel(gate, drain, source, q.of_type("amperes") / (shut * shut), shut);
        list.real_follower(&mut b, "Q14");
        let leads = list.numbered(&mut b, "C9", "back");
        // the preamplifier's load: OUTPUT's track, and the ladder for the ratio
        let side = side_list();
        let ladder: f64 = ["R78", "R19", "R20", "R21", "R22"].iter().map(|n| side.part(n).number()).sum();
        let after = list.edge("PREAMP");
        b.r(after, "gnd", beside(line_list().part("R23").number(), ladder));
        let inputs: Vec<In> = list.supplies().iter().map(|s| s.0).chain(["secondary", "held"]).map(|n| In::Volts(b.at(n))).collect();
        let sound = list.supplies().len();
        let given: Vec<f64> = list.supplies().iter().map(|s| s.1).chain([0.0, held]).collect();
        let outputs = [b.volts(after), b.volts("gate")];
        list.place(&mut b, &[("C2", "what it does is at 6 MHz, and steps as long as these would ring with it")]);
        // two that lie in one loop with C9 and next to no ohms: after a jump of the held volts the current there would go to and fro for ever
        for name in ["C3", "C6"] { let [x, y] = [0, 1].map(|i| cell_list().part(name).ends[i]).map(|n| b.at(n)); b.c.emptied(x, y) }
        let mut steps = Steps::at_rest(written.then_some(cell_written::WRITTEN), &b.c, &inputs, &outputs, sample_rate, &given).expect("every node has a way through fixed parts");
        steps.opens_at(OPENS);
        let leads = (leads, steps.charged(leads, 0), held);
        Self { steps, sound, turns, leads }
    }
    /// As it stands after some minutes without a sound, when the side chain holds so much: that hangs on the ratio.
    pub(super) fn rest(&mut self, held: f64) {
        self.steps.reset();
        let (which, volts, then) = self.leads;
        for l in 0..2 { self.steps.charge(which, l, volts + held - then) }
    }
    /// From volts at the input transformer, and from the side chain's.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2], held: [f64; 2]) -> [f64; 2] {
        for l in 0..2 {
            self.steps.input(self.sound, l, volts[l] * self.turns);
            self.steps.input(self.sound + 1, l, held[l].min(GATE_TOP_V));
        }
        self.steps.process();
        self.steps.output(0)
    }
    pub(super) fn gate(&self) -> [f64; 2] { self.steps.output(1) }
}

/// A board's circuit, its supplies and inputs with what they are at rest.
type Drawn = (Circuit, Vec<(Node, f64)>);
fn drawn(mut b: Board, list: &Parts, input: &'static str, rest: f64) -> Drawn {
    let inputs = list.supplies().iter().copied().chain([(input, rest)]).map(|(n, volts)| (b.at(n), volts)).collect();
    (b.c, inputs)
}
fn walk<const O: usize>((c, inputs): Drawn, outputs: [Node; O], way: [f64; 3], steps: usize) -> [Table; O] {
    let which = inputs.len() - 1;
    Table::walk(&c, &inputs, outputs, which, (way, steps), OPENS)
}

/// One of the output transformer's windings: as many turns as `t` says for each of the primary's. All share their field, so there is one coil, at `core`. Two windings that are joined by ohms only through
/// that field are six resistors, of which some come out negative; together they give nothing that the core didn't.
fn winding(b: &mut Board, t: &Part, core: Node) {
    let supply = b.at(t.ends[1]);
    let [high, low] = [b.at(t.ends[2]), b.at(t.ends[4])];
    let n = t.of_type("turns");
    for (x, y, share) in [(core, supply, 1.0 / (n * n)), (high, low, 1.0), (core, high, 1.0 / n), (supply, low, 1.0 / n), (core, low, -1.0 / n), (supply, high, -1.0 / n)] { b.c.resistor(x, y, share * t.of_type("second")) }
}
/// The output transformer, all of it.
pub(super) fn transformer(b: &mut Board, list: &Parts) {
    let t = list.take("T2");
    let (primary, core) = (b.at(t.ends[0]), b.at("core"));
    b.c.resistor(primary, core, t.of_type("first"));
    let supply = b.at(t.ends[1]);
    b.c.inductor(core, supply, t.of_type("henries"));
    for t in [t, list.take("T2-third"), list.take("T2-fourth")] { winding(b, t, core) }
}
/// The line amplifier, from OUTPUT's wiper to the terminals with their 600 Ohm, without what only counts above 50 kHz.
pub(super) fn line() -> Table {
    const QUICK: &[LeftOut] = &[("C11 C13 R31 C14 C15 R33", "they turn the sound down by 0.4 dB at 50 kHz, and would be wires for a walk in which capacitors stand still")];
    let list = line_list();
    let mut b = list.board();
    b.source("wiper");
    list.take("R23");
    transformer(&mut b, &list);
    // the solver wants a way through fixed parts to where one transistor's emitter meets the next one's base
    b.leak("emitter5", "emitter6", 1e8);
    let out = b.at(list.edge("OUTPUT"));
    let again = line_list();
    list.place(&mut b, QUICK);
    let [t] = walk(drawn(b, &again, "wiper", 0.0), [out], [-2.5, 0.0, 2.5], 1024);
    t
}
/// What the line amplifier is to OUTPUT's wiper: a test holds it to ngspice.
pub(super) const LINE_OHMS: f64 = 614e3;

/// The ratio buttons that a setting of RATIO presses, from 4:1 to 20:1.
pub(super) const PRESSED: [&[usize]; 5] = [&[0], &[1], &[2], &[3], &[0, 1, 2, 3]];
const TAPS: [&str; 4] = ["S1A", "S2A", "S3A", "S4A"];
const LEVELS: [&str; 4] = ["S1B", "S2B", "S3B", "S4B"];
const AMPLIFIER: &str = "R78 R19 R20 R21 R22 S1A S2A S3A S4A C17 R36 R37 Q7 R38 R51 C18 Q8 R39 R40 R41 R46 R42 R43 R45 Q9 R47 R48 Q10 R49 R50";
const LADDER: &str = "R58 R61 R62 R63 R64 S1B S2B S3B S4B C21 R59 R35 R60";
const RECTIFIER: &str = "C19 C20 R52 R53 CR2 CR3 R54 C27 R55 C22 R56 R57";
/// The amplifier before the rectifier, the ladder that says from which volts on that conducts, and the rectifier.
pub(super) fn pieces() -> [Parts; 3] { side_list().cut([AMPLIFIER, LADDER, RECTIFIER], &[("S9", "at ATTACK's end the amplifier gets no sound")]) }
/// The buttons of one ladder: those pressed are closed, the others aren't there.
fn press(b: &mut Board, list: &Parts, buttons: &[&str], pressed: &[usize]) {
    for (i, name) in buttons.iter().enumerate() {
        if pressed.contains(&i) { list.closed(b, name) } else { list.take(name); }
    }
}
/// From the preamplifier to the rectifier's two capacitors, the sound the right way up and upside down.
pub(super) fn amplifier(pressed: &[usize]) -> [Table; 2] {
    let [list, ..] = pieces();
    let mut b = list.board();
    b.source("before-output");
    press(&mut b, &list, &TAPS, pressed);
    for q in ["Q8", "Q10"] { list.real_follower(&mut b, q); }
    let outputs = ["up", "down"].map(|n| b.at(n));
    let [again, ..] = pieces();
    list.place(&mut b, &[]);
    walk(drawn(b, &again, "before-output", 0.0), outputs, [-16.0, 0.0, 22.0], 2432)
}
/// What the amplifier's two followers put before a diode, on average: 69 and 126 in ngspice.
pub(super) const FOLLOWER_OHMS: f64 = 98.0;

/// What the ladder and the bias trimmer are to the capacitor that holds the threshold, and to RELEASE, which ends at the trimmer's wiper: amperes into the capacitor and volts at the wiper, each where the
/// capacitor holds nothing, and how much more for a volt on it and for an ampere from RELEASE.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ladder { pub(super) amps: [f64; 3], pub(super) bias: [f64; 3] }
impl Ladder {
    pub(super) fn of(pressed: &[usize]) -> Self {
        // volts at the threshold and at the wiper, for amperes into each
        let at = |into: [f64; 2]| {
            let [_, list, _] = pieces();
            let mut b = list.board();
            list.take("C21");
            press(&mut b, &list, &LEVELS, pressed);
            b.straight("bias");
            let outputs = [b.volts("threshold"), b.volts("bias")];
            let (mut inputs, mut given): (Vec<In>, Vec<f64>) = list.supplies().iter().copied().map(|(n, v)| (In::Volts(b.at(n)), v)).unzip();
            for (net, amps) in [("threshold", into[0]), ("bias", into[1])] {
                inputs.push(In::Amps(b.at(net)));
                given.push(amps);
            }
            list.place(&mut b, &[]);
            let mut s = Steps::<1>::at_rest(None, &b.c, &inputs, &outputs, 48e3, &given).expect("every node has a way through fixed parts");
            s.process();
            [0, 1].map(|i| s.output(i)[0])
        };
        const SMALL: f64 = 1e-4;
        let none = at([0.0; 2]);
        let [capacitor, release] = [[SMALL, 0.0], [0.0, SMALL]].map(|into| { let y = at(into); [0, 1].map(|i| (y[i] - none[i]) / SMALL) });
        // turned round: the capacitor holds its volts, and the amperes follow
        let amps = [none[0] / capacitor[0], -1.0 / capacitor[0], release[0] / capacitor[0]];
        Self { amps, bias: [none[1] - capacitor[1] * amps[0], -capacitor[1] * amps[1], release[1] - capacitor[1] * amps[2]] }
    }
    /// Partly this one, partly another: while a button goes in.
    pub(super) fn towards(&self, to: &Self, share: f64) -> Self {
        let mix = |a: [f64; 3], b: [f64; 3]| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * share);
        Self { amps: mix(self.amps, to.amps), bias: mix(self.bias, to.bias) }
    }
    /// The threshold's volts and the bias at rest.
    pub(super) fn rest(&self) -> [f64; 2] {
        let threshold = -self.amps[0] / self.amps[1];
        [threshold, self.bias[0] + self.bias[1] * threshold]
    }
}

/// The needle by the volts that are held: 1 is 0 VU, at which a VU meter takes so many amperes.
const VU_AMPS: f64 = 1.228 / 7.5e3 * 0.9003;
pub(super) fn meter() -> Table {
    let list = meter_list();
    let mut b = list.board();
    b.source("held");
    let ohms = list.part("M1").number();
    let [rest, low] = ["rest", "low"].map(|n| b.at(n));
    let again = meter_list();
    list.place(&mut b, &[("R16 R77", "the needle's other two positions, which `shunt` works out")]);
    let [rest, low] = walk(drawn(b, &again, "held", -2.0), [rest, low], [-8.0, -2.0, 3.0], 704);
    Table { values: rest.values.iter().zip(&low.values).map(|(a, b)| (a - b) / ohms / VU_AMPS).collect(), from: rest.from, per: rest.per }
}
