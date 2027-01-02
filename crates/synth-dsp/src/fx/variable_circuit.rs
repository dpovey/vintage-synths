//! Both circuits of `variable`, part by part: the sound path, whose four double valves pass less the further the control line pulls their grids down, and the control amplifier, which makes that
//! line from what comes out. They are solved one after the other. What the first hands the second are the volts at both wipers of AC THRESHOLD; what comes back a step later is the control
//! line, and where the first valves' cathodes stand, as their grids may draw current out of the sound path. The parts are in `circuits/compfa59`; `notes/comp-fa59.md` says where each is from.
use crate::{
    board::{Board, VT, halves},
    circuit::{Circuit, GROUND, Node},
    iron::Iron,
    parts::{Part, Parts},
    solver::{In, Out, Pentode, Triode, Which},
    steps::Steps,
};

#[path = "variable_written/stage.rs"]
mod stage_written;
#[path = "variable_written/control.rs"]
mod control_written;

/// The line that it plays into, and the ohms that the sound comes from: the input attenuator's, wherever it stands.
const LINE: f64 = 600.0;
/// Siemens of what is switched off.
const OFF: f64 = 1e-9;

pub(super) fn stage_list() -> Parts { Parts::read(include_str!("../../../../circuits/compfa59/stage.txt")) }
pub(super) fn control_list() -> Parts { Parts::read(include_str!("../../../../circuits/compfa59/control.txt")) }

/// A coil: its two ends, its turns, and its wire's ohms.
type Coil = (Node, Node, f64, f64);
/// Coils that share all of their field. `core` has the volts of one turn, and `henries` are those of one. Each coil is its wire's resistor with a voltage in series, which is its turns times the
/// core's; it takes as many ampere-turns from there. All of it is symmetric.
fn windings(c: &mut Circuit, core: Node, henries: f64, coils: &[Coil]) {
    for &(a, b, turns, ohms) in coils {
        let g = turns / ohms;
        c.resistor(a, b, ohms);
        c.resistor(core, GROUND, ohms / (turns * turns));
        let mut draws = |by: Node, from: Node, g: f64| if by != GROUND && from != GROUND { c.transistors.push((by, from, GROUND, g)) };
        for (by, from, g) in [(core, a, -g), (core, b, g), (a, core, -g), (b, core, g)] { draws(by, from, g) }
    }
    c.inductor(core, GROUND, henries);
}
fn valve(p: &Part) -> Triode {
    let n = |what: &str| p.of_type(what);
    Triode { amperes: n("amperes"), gain: n("gain"), soft: n("soft"), early: n("early"), power: n("power"), grid: n("grid") }
}
/// The four triodes that one half of a 6386 is made of.
pub(super) fn within(p: &Part) -> [Triode; 4] { [p.value, "6386:2", "6386:3", "6386:4"].map(|value| valve(&Part { value, ..p.clone() })) }
fn triode(b: &mut Board, list: &Parts, name: &str) {
    let p = list.take(name);
    let [g, a, k] = [0, 1, 2].map(|i| b.at(p.ends[i]));
    b.c.triode(g, a, k, valve(p), 1.0);
}

/// A track of AC THRESHOLD with what hangs on its tap, as three resistors between its two ends and its wiper.
#[derive(Clone, Copy)]
struct Track { whole: f64, tap: f64 }
impl Track {
    /// What is left at each end of the track, in ohms: with less, the written code's divisors lie too far apart just below the tap. 0.01 dB at the top.
    const END: f64 = 200.0;
    /// The fixed tap in the middle.
    const TAP: f64 = 0.5;
    fn read(list: &Parts) -> Self {
        for (a, b) in [("R115a", "R115b"), ("R113a", "R113b")] { assert_eq!(list.part(a).value, list.part(b).value) }
        Self { whole: list.part("R115a").number(), tap: list.part("R113a").number() }
    }
    /// Siemens from the top to the wiper, from there to ground, and from the top to ground.
    fn at(self, at: f64) -> [f64; 3] {
        let ohm = |share: f64| 1.0 / (self.whole * share + Self::END);
        let over = (at - Self::TAP).abs();
        let tap = 1.0 / self.tap;
        if at >= Self::TAP {
            // top, wiper, tap, ground
            let (top, mid, end) = (ohm(1.0 - at), ohm(over), ohm(Self::TAP) + tap);
            [top, mid * end / (mid + end), OFF]
        } else {
            // top, tap, wiper, ground: the tap is the star's middle
            let (top, mid, end) = (ohm(1.0 - Self::TAP), ohm(over), ohm(at));
            let all = top + mid + tap;
            [top * mid / all, end + mid * tap / all, top * tap / all]
        }
    }
}

struct Drawn<const M: usize> {
    board: Board,
    inputs: Vec<In>,
    given: Vec<f64>,
    outputs: Vec<Out>,
    moves: [Which; M],
}
/// How far what stands for a track goes.
fn ends() -> [[f64; 2]; 3] {
    let list = control_list();
    let t = Track::read(&list);
    let mut ends = [[f64::MAX, 0.0f64]; 3];
    // the third is at its least just below the tap
    for at in (0..=1000).map(|i| i as f64 / 1000.0).chain([Track::TAP * (1.0 - 1e-15)]) { for (e, g) in ends.iter_mut().zip(t.at(at)) { *e = [e[0].min(0.9 * g), e[1].max(1.1 * g)] } }
    ends
}

fn stage() -> Drawn<6> {
    let list = stage_list();
    let mut b = list.board();
    let (input, line) = (b.source("generator"), b.source("line-in"));
    let [pad, out, side_a, side_b] = ["IN", "OUT", "SIDE-A", "SIDE-B"].map(|e| b.at(list.edge(e)));
    b.c.resistor(input, pad, LINE);
    b.c.resistor(out, GROUND, LINE);
    b.call(list.edge("CONTROL"), line);
    // eight halves of one kind, four side by side on each side
    for names in [["V101a", "V102a", "V103a", "V104a"], ["V101b", "V102b", "V103b", "V104b"]] {
        let all = names.map(|n| list.take(n).clone());
        assert!(all.iter().all(|p| (p.value, &p.ends) == (all[0].value, &all[0].ends)));
        let [g, a, k] = [0, 1, 2].map(|i| b.at(all[0].ends[i]));
        b.c.triodes(g, a, k, &within(&all[0]), all.len() as f64);
        b.stray(all[0].ends[0], all[0].ends[1], 1.2e-12 * all.len() as f64);
    }
    let t = list.take("T101").clone();
    let n = |what: &str| t.of_type(what);
    let e: Vec<Node> = t.ends.iter().map(|n| b.at(n)).collect();
    let core = b.at("core-1");
    let per = |whole: f64| whole / 4.0;
    windings(&mut b.c, core, per(n("henries")), &[(e[0], e[1], 1.0, n("first")), (e[1], e[2], 1.0, n("first")), (e[3], e[4], n("turns"), n("second")), (e[4], e[5], n("turns"), n("second"))]);
    let t = list.take("T102").clone();
    let n = |what: &str| t.of_type(what);
    let e: Vec<Node> = t.ends.iter().map(|n| b.at(n)).collect();
    let core = b.at("core-2");
    windings(&mut b.c, core, per(n("henries")), &[(e[0], e[1], 1.0, n("first")), (e[2], e[3], 1.0, n("first")), (e[4], e[5], n("turns"), n("second")), (e[5], e[6], n("turns"), n("second"))]);
    let t = list.take("T103").clone();
    let n = |what: &str| t.of_type(what);
    let e: Vec<Node> = t.ends.iter().map(|n| b.at(n)).collect();
    let core = b.at("core-3");
    windings(&mut b.c, core, per(n("henries")), &[(e[0], e[1], 1.0, n("first")), (e[2], e[3], 1.0, n("first")), (e[4], e[5], n("turns"), n("second")), (e[5], e[6], n("turns"), n("second"))]);
    // AC THRESHOLD, and the grids behind it
    let common = b.source("common-in");
    let other = control_list();
    let mut moves = [0; 6];
    for (k, (side, name)) in [(side_a, "V105a"), (side_b, "V105b")].into_iter().enumerate() {
        let wiper = b.at(["wiper-a", "wiper-b"][k]);
        for (i, (x, y)) in [(side, wiper), (wiper, GROUND), (side, GROUND)].into_iter().enumerate() {
            moves[3 * k + i] = b.c.swept(x, y, 1e5);
            b.c.goes(moves[3 * k + i], ends()[i]);
        }
        // the solver wants a fixed way for each node
        b.leak(["wiper-a", "wiper-b"][k], "gnd", 1e9);
        b.c.grid(wiper, common, valve(other.part(name)).grid);
    }
    let supplies: Vec<(In, f64)> = list.supplies().iter().map(|s| (In::Volts(b.at(s.0)), s.1)).collect();
    let cores = ["core-1", "core-2"].map(|n| b.at(n));
    let (mut inputs, mut given) = (vec![In::Volts(input), In::Volts(line), In::Volts(common), In::Amps(cores[0]), In::Amps(cores[1])], vec![0.0, 0.0, 10.0, 0.0, 0.0]);
    for (i, v) in supplies { inputs.push(i); given.push(v) }
    let mut outputs = ["line", "wiper-a", "wiper-b", "core-1", "core-2"].map(|n| b.volts(n)).to_vec();
    // both halves' current, for the meter
    let feed = list.part("R111").ends.iter().map(|n| b.at(n)).collect::<Vec<_>>();
    outputs.push(Out::Volts(feed[0], feed[1]));
    list.place(&mut b, &[]);
    Drawn { board: b, inputs, given, outputs, moves }
}

/// The iron of a transformer in the sound path, whose first coil has two halves of one turn each in the circuit: the ampere-turns that it takes beyond its henries, by the sum of its volts.
/// Both halves of every valve are alike here, so no steady current magnetises it.
#[derive(Clone)]
struct Core { iron: Iron, flux: f64, was: f64, half: f64, takes: f64 }
impl Core {
    fn new(name: &str, rate: f64) -> Self {
        let list = stage_list();
        let t = list.part(name);
        Self { iron: Iron::new(t.of_type("henries"), t.of_type("full"), 0.0), flux: 0.0, was: 0.0, half: 0.5 / rate, takes: 0.0 }
    }
    /// From the volts of one turn.
    #[inline]
    fn follow(&mut self, turn: f64) {
        let volts = 2.0 * turn;
        self.flux += (volts + self.was) * self.half;
        self.was = volts;
        self.takes = 2.0 * self.iron.process(self.flux);
    }
    fn clear(&mut self) { self.iron.clear(); (self.flux, self.was, self.takes) = (0.0, 0.0, 0.0) }
}

/// The control amplifier, up to the control line. What holds the line but for its first capacitor and resistor is a resistor and a current, which `Hold` gives.
fn control() -> (Drawn<3>, [usize; 2]) {
    let list = control_list();
    let mut b = list.board();
    let wipers = ["wiper-a", "wiper-b"].map(|n| b.source(n));
    for name in ["V105a", "V105b", "V106a", "V106b"] { triode(&mut b, &list, name) }
    // the first valve's own few picofarads do nothing below 200 kHz
    for (g, a, k, [x, y]) in [("second-grid-a", "second-a", "second-cathode-a", [2.6e-12, 3.2e-12]), ("second-grid-b", "second-b", "second-cathode-b", [2.6e-12, 3.2e-12])] {
        b.stray(a, g, x);
        b.stray(g, k, y);
    }
    for name in ["V107", "V108"] {
        let p = list.take(name);
        let [g, s, a, k] = [0, 1, 2, 3].map(|i| b.at(p.ends[i]));
        b.c.pentode(g, s, a, k, Pentode { cathode: valve(p), share: p.of_type("share"), slope: p.of_type("slope"), knee: p.of_type("knee") });
        b.stray(p.ends[2], p.ends[0], 0.5e-12);
        b.stray(p.ends[0], p.ends[3], 8e-12);
    }
    let t = list.take("T104").clone();
    let n = |what: &str| t.of_type(what);
    let e: Vec<Node> = t.ends.iter().map(|n| b.at(n)).collect();
    let core = b.at("core-4");
    windings(&mut b.c, core, n("henries") / 4.0, &[(e[0], e[1], 1.0, n("first")), (e[1], e[2], 1.0, n("first")), (e[3], e[4], 2.0 * n("turns"), n("second")), (e[5], e[6], 2.0 * n("third"), n("wire"))]);
    for name in ["CR101", "CR102", "CR103", "CR104"] {
        let p = list.take(name);
        let (a, k) = (b.at(p.ends[0]), b.at(p.ends[1]));
        b.c.diode(a, k, p.of_type("is"), p.of_type("slope") * VT);
    }
    b.leak("rectified-a", "gnd", 1e9);
    // the rectifiers' own, two for four: without them nothing holds the coil while all four are shut, and samples aren't solved.
    for end in ["rectified-a", "rectified-b"] { b.stray(end, "zero", 40e-12); }
    let ([upper, lower], ohms) = list.divider(&mut b, "R117", "B");
    for which in [upper, lower] { b.c.goes(which, [0.9 / (ohms + 10.0), 1.1 / 10.0]) }
    let (line, zero) = (b.at("control"), b.at("zero"));
    let held = b.c.swept(line, zero, 1e9);
    b.c.goes(held, [0.9 * OFF, 20.0]);
    let supplies: Vec<(In, f64)> = list.supplies().iter().map(|s| (In::Volts(b.at(s.0)), s.1)).collect();
    let mut inputs = vec![In::Volts(wipers[0]), In::Volts(wipers[1]), In::Amps(line), In::Amps(zero)];
    let mut given = vec![0.0; 4];
    for (i, v) in supplies { inputs.push(i); given.push(v) }
    let outputs = vec![b.volts("control"), b.volts("common"), Out::Volts(line, zero), b.volts("first-a")];
    let coupling = [("C103", "first-a"), ("C104", "first-b")].map(|(name, plus)| list.numbered(&mut b, name, plus));
    for name in ["S102-1", "R141", "S102-2", "R138", "S102-3", "C113", "S102-4", "C111", "S102-5", "R139", "C110", "S102-6", "R140", "C112", "R115a", "R113a", "R115b", "R113b"] { list.take(name); }
    list.place(&mut b, &[]);
    (Drawn { board: b, inputs, given, outputs, moves: [upper, lower, held] }, coupling)
}

/// What TIME CONSTANT hangs on the control line, by hand: four capacitors, two of them behind resistors, and two resistors. To the line it is one resistor and one current.
#[derive(Clone)]
pub(super) struct Hold { farads: [f64; 4], volts: [f64; 4], siemens: [f64; 4], own: [f64; 2], on: [bool; 4], per: f64, pub(super) position: usize }
impl Hold {
    fn new(rate: f64) -> Self {
        let list = control_list();
        let n = |name: &str| list.part(name).number();
        let (farads, ohms) = (["C113", "C111", "C110", "C112"].map(n), [1.0, 1.0, n("R139"), n("R140")]);
        let mut it = Self { farads, volts: [0.0; 4], siemens: std::array::from_fn(|i| 1.0 / (ohms[i] + 1.0 / (farads[i] * rate))), own: ["R141", "R138"].map(|name| 1.0 / n(name)), on: [false; 4], per: 1.0 / rate, position: 0 };
        it.turn(0);
        it
    }
    /// 0 to 5, the original's 1 to 6.
    fn turn(&mut self, position: usize) {
        self.position = position;
        self.on = [matches!(position, 2..=4), position == 3, position >= 4, position == 5];
    }
    /// Siemens, and the amperes that flow into the line by themselves.
    fn loads(&self) -> [f64; 2] {
        let mut sum = [OFF + if self.position < 2 { self.own[self.position] } else { 0.0 }, 0.0];
        for i in 0..4 { if self.on[i] { sum[0] += self.siemens[i]; sum[1] += self.siemens[i] * self.volts[i] } }
        sum
    }
    fn follow(&mut self, line: f64) {
        for i in 0..4 { if self.on[i] { self.volts[i] += (line - self.volts[i]) * self.siemens[i] * self.per / self.farads[i] } }
    }
}

/// How many places of DC THRESHOLD the rest is worked out at.
const PLACES: usize = 64;
/// What the first plates of the control amplifier, and their cathodes, rest at with DC THRESHOLD from 0 to 1. Only these move with a knob.
fn rests(c: &Drawn<3>, ohms: f64) -> Vec<[f64; 2]> {
    let mut slow = c.board.c.clone();
    slow.all_emptied();
    let mut slow = Steps::<1>::new(&slow, &c.inputs, &c.outputs, 1.0).expect("every node has a way through fixed parts");
    slow.size(c.moves[2], 0, 1.0 / 68e3);
    let mut at = |k: usize, times: usize| {
        let [top, bottom] = halves(ohms, 1.0 - k as f64 / PLACES as f64);
        for (which, g) in c.moves[..2].iter().zip([top, bottom]) { slow.size(*which, 0, g) }
        for _ in 0..times { for (i, x) in c.given.iter().enumerate() { slow.input(i, 0, *x) } slow.process() }
        [slow.output(3)[0], slow.output(1)[0]]
    };
    at(0, 400);
    (0..=PLACES).map(|k| at(k, 40)).collect()
}

/// Both circuits, for two channels.
#[derive(Clone)]
pub(super) struct Limiter {
    pub(super) stage: Steps<2>,
    pub(super) control: Steps<2>,
    moves: [Which; 6],
    threshold: [Which; 3],
    track: Track,
    dc: f64,
    coupling: [usize; 2],
    rests: std::sync::Arc<[[f64; 2]]>,
    /// Volts over R111 at rest.
    feed: f64,
    holds: [Hold; 2],
    /// T101's and T102's of each channel.
    cores: [[Core; 2]; 2],
    /// The control line's volts, and the first cathodes'.
    pub(super) line: [f64; 2],
    common: [f64; 2],
    was: [f64; 2],
}
impl Limiter {
    pub(super) fn new(rate: f64) -> Self {
        let s = stage();
        let stage = Steps::at_rest(Some(stage_written::WRITTEN), &s.board.c, &s.inputs, &s.outputs, rate, &s.given).expect("every node has a way through fixed parts");
        let (c, coupling) = control();
        let mut control = Steps::at_rest(Some(control_written::WRITTEN), &c.board.c, &c.inputs, &c.outputs, rate, &c.given).expect("every node has a way through fixed parts");
        control.opens_at(1e-4);
        control.leaves_shut_out();
        let list = control_list();
        let ohms = list.part("R117").number();
        let mut it = Self { stage, control, coupling, rests: rests(&c, ohms).into(), feed: 0.0, moves: s.moves, threshold: c.moves, track: Track::read(&list), dc: ohms, holds: std::array::from_fn(|_| Hold::new(rate)), cores: std::array::from_fn(|_| ["T101", "T102"].map(|n| Core::new(n, rate))), line: [0.0; 2], common: [0.0; 2], was: [0.0; 2] };
        for l in 0..2 { it.turn(l, 0.0, 0.5, 0) }
        it.rest([0.5; 2]);
        it.feed = it.stage.output(5)[0];
        it
    }
    /// As it stands when nothing has come in for long, with DC THRESHOLD where it is in each channel. The knobs' parts have been set by `turn`.
    pub(super) fn rest(&mut self, dc: [f64; 2]) {
        self.stage.reset();
        self.control.reset();
        for l in 0..2 {
            let at = dc[l].clamp(0.0, 1.0) * PLACES as f64;
            let i = (at as usize).min(PLACES - 1);
            let of = |k: usize| self.rests[i][k] + (self.rests[i + 1][k] - self.rests[i][k]) * (at - i as f64);
            for c in self.coupling { self.control.charge(c, l, of(0)) }
            self.common[l] = of(1);
            self.holds[l].volts = [0.0; 4];
            for c in &mut self.cores[l] { c.clear() }
        }
        (self.line, self.was) = ([0.0; 2], [0.0; 2]);
        // the few microvolts between two places go in these
        for _ in 0..8 { self.process([0.0; 2]); }
    }
    /// The share of its current at rest that a channel's pair still draws: what the original's meter shows.
    pub(super) fn draws(&self) -> [f64; 2] { self.stage.output(5).map(|v| v / self.feed) }
    /// AC and DC THRESHOLD from 0, all the way down, to 1, and TIME CONSTANT from 0 to 5, of one channel.
    pub(super) fn turn(&mut self, l: usize, ac: f64, dc: f64, time: usize) {
        for (i, g) in self.track.at(ac).into_iter().enumerate() { for k in 0..2 { self.stage.size(self.moves[3 * k + i], l, g) } }
        // its top is at the cathodes, and its wiper at the supply
        let [top, bottom] = halves(self.dc, 1.0 - dc);
        for (which, g) in self.threshold[..2].iter().zip([top, bottom]) { self.control.size(*which, l, g) }
        self.holds[l].turn(time);
        self.control.size(self.threshold[2], l, self.holds[l].loads()[0]);
    }
    /// From the generator's volts ahead of its 600 ohms to the line's.
    #[inline]
    pub(super) fn process(&mut self, x: [f64; 2]) -> [f64; 2] {
        for l in 0..2 {
            self.stage.input(0, l, x[l]);
            self.stage.input(1, l, self.line[l] + (self.line[l] - self.was[l]));
            self.stage.input(2, l, self.common[l]);
            for (i, c) in self.cores[l].iter().enumerate() { self.stage.input(3 + i, l, -c.takes) }
        }
        self.was = self.line;
        self.stage.process();
        for (i, turns) in [self.stage.output(3), self.stage.output(4)].into_iter().enumerate() { for l in 0..2 { self.cores[l][i].follow(turns[l]) } }
        let wipers = [self.stage.output(1), self.stage.output(2)];
        for l in 0..2 {
            let amperes = self.holds[l].loads()[1];
            for (i, x) in [wipers[0][l], wipers[1][l], amperes, -amperes].into_iter().enumerate() { self.control.input(i, l, x) }
        }
        self.control.process();
        (self.line, self.common) = (self.control.output(0), self.control.output(1));
        let held = self.control.output(2);
        for l in 0..2 { self.holds[l].follow(held[l]) }
        self.stage.output(0)
    }
    /// The iron left out, to compare with a netlist that has none.
    #[cfg(test)]
    pub(super) fn without_iron(mut self) -> Self {
        for c in self.cores.iter_mut().flatten() { c.iron = Iron::new(1e12, 1e12, 0.0) }
        self
    }
    /// What the next step hands the sound path: the line, where it was, the cathodes, and what each iron takes.
    #[cfg(test)]
    pub(super) fn stands(&self) -> ([f64; 2], [f64; 2], [f64; 2], [[f64; 2]; 2]) { (self.line, self.was, self.common, std::array::from_fn(|i| std::array::from_fn(|l| -self.cores[l][i].takes))) }
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 4] { [self.stage.strayed, self.stage.missed, self.control.strayed, self.control.missed] }
}

#[cfg(test)]
pub(super) fn bare(rate: f64) -> (Steps<2>, Steps<2>) {
    let (s, (c, _)) = (stage(), control());
    (Steps::at_rest(Some(stage_written::WRITTEN), &s.board.c, &s.inputs, &s.outputs, rate, &s.given).unwrap(), Steps::at_rest(Some(control_written::WRITTEN), &c.board.c, &c.inputs, &c.outputs, rate, &c.given).unwrap())
}
