//! The amplifier behind a studio equalizer of 1961, part by part, from Pulse Techniques' drawing E-72,658-2: two halves of a 12AX7, two of a 12AU7, and a transformer whose third coil feeds back to the
//! first cathodes. Its parts are in `circuits/eqpu61/amplifier.txt`. Its supplies stand still here: both halves together always draw about the same.
use crate::board::Board;
use crate::circuit::{Circuit, GROUND, Node};
use crate::iron::Iron;
use crate::parts::{Part, Parts};
use crate::solver::{In, Out, Triode};
use crate::steps::Steps;
use crate::tangent::Tangent;

/// The line that it plays into.
const LINE: f64 = 600.0;
/// By how much the second valve's halves differ from what is usual, one up and one down: an assumption. The drawing's cathode resistors are "selected alike", and nothing is said of the valves.
/// It makes the even harmonics.
const UNLIKE: f64 = 0.05;

/// Coils that share all of their field, with the iron at `core`, whose volts are those of one turn. Each has its two ends and its turns. What a coil carries is the voltage of a node of its own.
fn windings(c: &mut Circuit, core: Node, coils: &[(Node, Node, f64)]) {
    const G: f64 = 1e-3;
    for &(a, b, turns) in coils {
        let carries = c.node();
        let mut drives = |by: Node, into: Node, g: f64| if by != GROUND && into != GROUND { c.transistors.push((by, into, GROUND, g)) };
        for (by, g) in [(a, G), (b, -G), (core, -turns * G)] { drives(by, carries, g) }
        for (into, g) in [(a, G), (b, -G), (core, -turns * G)] { drives(carries, into, g) }
    }
}

struct Drawn {
    board: Board,
    inputs: [In; 5],
    given: [f64; 5],
    /// What comes out, and the volts of a turn; and the plates' volts over their halves of the winding's ohms.
    outputs: [Out; 4],
    t: Part,
}
fn parts(before_grids: f64, unlike: f64) -> Drawn {
    let list = Parts::read(include_str!("../../../../circuits/eqpu61/amplifier.txt"));
    let mut b = list.board();
    let volts: Vec<f64> = list.supplies().iter().map(|s| s.1).collect();
    let drives = [("GRID-A", "drives-a"), ("GRID-B", "drives-b")].map(|(called, source)| {
        let (s, g) = (b.source(source), b.at(list.edge(called)));
        b.c.resistor(s, g, 0.5 * before_grids);
        s
    });
    for (name, more) in [("V2a", 1.0 + unlike), ("V2b", 1.0 - unlike)] {
        let p = list.take(name);
        let [g, a, k] = [0, 1, 2].map(|i| b.at(p.ends[i]));
        let n = |what: &str| p.of_type(what);
        b.c.triode(g, a, k, Triode { amperes: n("amperes") * more, gain: n("gain"), soft: n("soft"), early: n("early"), power: n("power"), grid: n("grid") }, 1.0);
    }
    let t = list.take("T3").clone();
    let n = |what: &str| t.of_type(what);
    let [out, cold, end_a, centre, end_b, back_a, tap, back_b] = t.ends[..] else { unreachable!("a transformer with three coils has eight ends") };
    let core = b.at("core");
    let [inner_a, inner_b, coil_a, coil_b, loads] = ["inner-a", "inner-b", "coil-a", "coil-b", "loads"].map(|x| b.at(x));
    let [out, cold, end_a, centre, end_b, back_a, tap, back_b] = [out, cold, end_a, centre, end_b, back_a, tap, back_b].map(|x| b.at(x));
    b.c.resistor(end_a, inner_a, n("first"));
    b.c.resistor(end_b, inner_b, n("first"));
    // the sheet's leakage is that from plate to plate
    b.c.inductor(inner_a, coil_a, 0.5 * n("leakage"));
    b.c.inductor(inner_b, coil_b, 0.5 * n("leakage"));
    b.c.resistor(loads, out, n("second"));
    let half = 0.5 * n("turns");
    windings(&mut b.c, core, &[(coil_a, centre, half), (centre, coil_b, half), (loads, cold, n("loads")), (back_a, tap, 0.5 * n("third")), (tap, back_b, 0.5 * n("third"))]);
    b.c.inductor(core, GROUND, n("henries") / (n("turns") * n("turns")));
    b.c.resistor(out, GROUND, LINE);
    let supplies: Vec<In> = list.supplies().iter().map(|s| In::Volts(b.at(s.0))).collect();
    let inputs = [In::Volts(drives[0]), In::Volts(drives[1]), In::Amps(core), supplies[0], supplies[1]];
    list.place(&mut b, &[]);
    Drawn { board: b, inputs, given: [0.0, 0.0, 0.0, volts[0], volts[1]], outputs: [Out::Volts(out, GROUND), Out::Volts(core, GROUND), Out::Volts(inner_a, end_a), Out::Volts(inner_b, end_b)], t }
}

/// A grid that carries less has nothing to say: over the ohms before the first grids this is 10 microvolts, 100 dB below what makes the line's +4 dBu.
const QUIET: f64 = 1e-9;

/// Ten capacitors and coils, eight currents of its valves, what comes out and a turn's volts.
pub struct Amplifier {
    solved: Tangent<20, 3, 2>,
    iron: Iron,
    turns: f64,
    /// The iron's flux over the whole of the plates' winding, and its volts a sample ago.
    flux: f64,
    was: f64,
    /// Half a sample in seconds, and what is left of a flux after one.
    half: f64,
    keeps: f64,
    takes: f64,
}
/// The flux is a sum without an end, so that it has to forget its rounding. Any faster, and it would forget what stands in the iron after a loud sound, which then is a sound of its own.
const FORGETS_HZ: f64 = 0.005;
impl Amplifier {
    pub fn new(rate: f64, before_grids: f64) -> Self {
        Self::with(rate, before_grids, UNLIKE)
    }
    pub fn with(rate: f64, before_grids: f64, unlike: f64) -> Self {
        let d = parts(before_grids, unlike);
        let n = |what: &str| d.t.of_type(what);
        let mut still = Steps::<1>::at_rest(None, &d.board.c, &d.inputs, &d.outputs, rate, &d.given).expect("every node is held");
        still.process();
        // what one half draws more than the other stands in the iron, through half of the turns
        let more = (still.output(2)[0] - still.output(3)[0]) / n("first");
        let stands = 0.5 * more * n("henries");
        Self {
            solved: Tangent::new(&d.board.c, &d.inputs, &d.given, [0, 1, 2], [d.outputs[0], d.outputs[1]], rate).expect("every node is held").hush(QUIET),
            iron: Iron::new(n("henries"), n("full"), stands), turns: n("turns"), flux: 0.0, was: 0.0, half: 0.5 / rate, keeps: 1.0 - std::f64::consts::TAU * FORGETS_HZ / rate, takes: 0.0,
        }
    }
    /// The volts from grid to grid in, and those of the line out.
    #[inline]
    pub fn process(&mut self, grids: f64) -> f64 {
        let [out, turn] = self.solved.process([0.5 * grids, -0.5 * grids, -self.turns * self.takes]);
        let volts = turn * self.turns;
        self.flux = self.flux * self.keeps + (volts + self.was) * self.half;
        self.was = volts;
        self.takes = self.iron.process(self.flux);
        out
    }
    /// To where the other side's is now.
    pub fn follow(&mut self, other: &Self) {
        self.solved.follow(&other.solved);
        self.iron.follow(&other.iron);
        (self.flux, self.was, self.takes) = (other.flux, other.was, other.takes);
    }
    pub fn clear(&mut self) {
        self.solved.reset();
        self.iron.clear();
        (self.flux, self.was, self.takes) = (0.0, 0.0, 0.0);
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.solved.missed }
    /// The iron left out, to compare with a netlist that has none.
    #[cfg(test)]
    pub fn without_iron(mut self) -> Self { self.iron = Iron::new(1e12, 1e12, 0.0); self }
}
/// Volts at rest: the first plates, the first cathodes, the third coil's tap, the second grids' supply and cathodes.
#[cfg(test)]
pub fn volts() -> [f64; 5] {
    let mut d = parts(1e4, 0.0);
    let outs = ["plate-a", "cathode-a", "back-tap", "bias", "cathode-c"].map(|n| Out::Volts(d.board.at(n), GROUND));
    let mut s = Steps::<1>::at_rest(None, &d.board.c, &d.inputs, &outs, 192e3, &d.given).unwrap();
    s.process();
    std::array::from_fn(|i| s.output(i)[0])
}
