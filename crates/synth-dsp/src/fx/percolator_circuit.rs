//! The whole sound path of a rare fuzz pedal of the 1970s, part by part, as `percolator` plays it: a PNP germanium transistor and an NPN silicon one whose emitters meet, so that one
//! current runs through both, each with its collector fed back to its base; and after them two germanium diodes, one of which has a resistor in its way. Before it stands the guitar.
//! Its parts are in `circuits/fuzzif75/sound.txt`, in two sets of values, and `notes/fuzz-if75.md` says where each is from.
use super::super::guitar::{GUITAR_POT, Unload, guitar, halves, past};
use crate::{board::Board, made::Made, parts::{Part, Parts}};
#[cfg(test)]
use crate::circuit::{GROUND, Node};
use crate::solver::{In, Out, Which};
use crate::steps::{Steps, Written};

#[path = "percolator_written.rs"]
mod percolator_written;
#[path = "percolator_usual_written.rs"]
mod percolator_usual_written;

const LIST: &str = include_str!("../../../../circuits/fuzzif75/sound.txt");
/// The two sets of values, and each one's sums as code.
const SETS: [(&str, Written<2>); 2] = [("measured", percolator_written::WRITTEN), ("usual", percolator_usual_written::WRITTEN)];
pub(super) const CIRCUITS: usize = SETS.len();

/// The ohms between the diodes and ground with them and without.
const DIODE_OHMS: [f64; 2] = [1.0, 1e9];

/// With the farads that it has from collector to base and from base to emitter.
fn transistor(b: &mut Board, q: &Part) {
    let [base, collector, emitter] = [0, 1, 2].map(|i| b.at(q.ends[i]));
    match q.kind {
        "npn" => b.c.npn(base, collector, emitter, q.of_type("is"), q.of_type("gain"), q.of_type("reverse")),
        _ => b.c.pnp(base, collector, emitter, q.of_type("is"), q.of_type("gain"), q.of_type("reverse")),
    };
    b.c.capacitor(collector, base, q.of_type("cb"));
    b.c.capacitor(base, emitter, q.of_type("be"));
}

/// What of it moves: the way past the guitar's coil, the halves of HARMONICS, and the diodes' way to ground.
#[derive(Clone)]
struct Moves {
    past: Which,
    harmonics: [Which; 2],
    diodes: Which,
}
/// The whole of it, with the guitar.
struct Drawn {
    board: Board,
    /// The sound, the current for the guitar's pot, and the supply; and what they are at rest.
    inputs: Vec<In>,
    given: [f64; 3],
    out: Out,
    moves: Moves,
    /// Those of HARMONICS.
    ohms: f64,
}
fn pedal(which: usize) -> Drawn {
    let list = Parts::version(LIST, SETS[which].0);
    let (mut b, supply) = (list.board(), list.supplies()[0]);
    // the guitar's own volume stays all the way up: HARMONICS does what it would
    let (mut inputs, jack, past, pot) = guitar(&mut b.c);
    for (which, size) in pot.into_iter().zip(halves(1.0, GUITAR_POT)) { b.stands(which, size) }
    b.call(list.edge("IN"), jack);
    inputs.push(In::Volts(b.at(supply.0)));
    let (harmonics, ohms) = list.divider(&mut b, "HARMONICS", "A");
    for (which, size) in harmonics.into_iter().zip(halves(0.5, ohms)) { b.stands(which, size) }
    for q in ["Q1", "Q2"] { transistor(&mut b, list.take(q)) }
    let diodes = list.contact(&mut b, "DIODES");
    b.stands(diodes, 1.0 / DIODE_OHMS[0]);
    // the solver needs a way for a steady current that isn't a pot or a switch
    for n in ["harmonics-wiper", "foot"] { b.leak(n, "gnd", 1e9) }
    // its whole track, as a factor after all this is where its wiper stands
    let balance = list.take("BALANCE");
    assert!(balance.ends[1] == list.edge("OUT"), "the sound leaves at its wiper");
    assert_eq!(balance.taper(), "A", "what `percolator` turns it by");
    b.r(balance.ends[0], balance.ends[2], balance.number());
    let out = b.volts(balance.ends[0]);
    list.place(&mut b, &[]);
    Drawn { board: b, inputs, given: [0.0, 0.0, supply.1], out, moves: Moves { past, harmonics, diodes }, ohms }
}

/// Left and right through one such circuit each, with the same knobs.
#[derive(Clone)]
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    moves: Moves,
    ohms: f64,
    unload: Unload,
}
impl Path {
    /// At rest, a copy of one that came to rest once.
    pub(super) fn at(which: usize, sample_rate: f64) -> Self {
        static MADE: [Made<Path>; CIRCUITS] = [Made::new(), Made::new()];
        const MAKE: [fn(f32) -> Path; CIRCUITS] = [|rate| Path::new(0, rate as f64), |rate| Path::new(1, rate as f64)];
        MADE[which].at(sample_rate as f32, MAKE[which])
    }
    pub(super) fn new(which: usize, sample_rate: f64) -> Self {
        let d = pedal(which);
        let mut steps = Steps::at_rest(Some(SETS[which].1), &d.board.c, &d.inputs, &[d.out], sample_rate, &d.given).expect("every node has a way through fixed parts");
        steps.opens_at(1e-6);
        Self { steps, moves: d.moves, ohms: d.ohms, unload: Unload::new(sample_rate) }
    }
    /// `harmonics`: the share of the sound that its wiper lets through. `diodes`: 1 with them, 0 without. `pickup`: 1 with the coil, 0 without.
    #[inline]
    pub(super) fn turn(&mut self, harmonics: f64, diodes: f64, pickup: f64) {
        let [top, rest] = halves(harmonics, self.ohms);
        let way = DIODE_OHMS[1] * (DIODE_OHMS[0] / DIODE_OHMS[1]).powf(diodes);
        for (which, size) in [(self.moves.harmonics[0], top), (self.moves.harmonics[1], rest), (self.moves.diodes, 1.0 / way), (self.moves.past, past(pickup))] {
            for l in 0..2 { self.steps.size(which, l, size) }
        }
    }
    /// Volts of the guitar, left and right; and what comes to the live end of BALANCE.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() {
            self.steps.input(0, l, x);
            let amperes = self.unload.amperes(l, x);
            self.steps.input(1, l, amperes);
        }
        self.steps.process();
        self.steps.output(0)
    }
    /// As it is when nothing has played for long.
    pub(super) fn clear(&mut self) {
        self.steps.reset();
        self.unload.clear();
    }
    #[cfg(test)]
    pub(super) fn netlist(which: usize) -> String {
        let d = pedal(which);
        d.board.c.netlist(&d.inputs, &[d.out], &d.given)
    }
    /// Volts at rest: collector, base and emitter of each transistor. `hangs` puts a meter on each as it is read.
    #[cfg(test)]
    pub(super) fn at_rest(which: usize, supply: f64, hangs: impl Fn(&mut crate::circuit::Circuit, Node)) -> Vec<f64> {
        let nodes = |c: &crate::circuit::Circuit| -> Vec<Node> { c.known.iter().filter(|k| k.1.len() == 3).flat_map(|k| k.1.clone()).collect() };
        let count = nodes(&pedal(which).board.c).len();
        (0..count).map(|i| {
            let mut d = pedal(which);
            let n = nodes(&d.board.c)[i];
            hangs(&mut d.board.c, n);
            let mut s = Steps::<1>::at_rest(None, &d.board.c, &d.inputs, &[Out::Volts(n, GROUND)], 48e3, &[0.0, 0.0, supply]).unwrap();
            s.process();
            s.output(0)[0]
        }).collect()
    }
    /// Samples that needed the slow way, and that weren't solved.
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
