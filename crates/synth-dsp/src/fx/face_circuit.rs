//! The whole sound path of a fuzz pedal with two transistors, one of which feeds the other's emitter back to its own base, and of a treble booster with one; part by
//! part, as `face` plays them. Before either is the guitar that its low input loads: the coil, the cable and the volume pot. Their parts are in
//! `circuits/fuzzda66`, and `notes/fuzz-da66.md` says where each value is from.
//!
//! The germanium circuits are drawn with PNP transistors and -9 V. They are turned over here, which changes nothing but the sound's sign, and `Path` turns that back.
use crate::{board::{Board, VT}, parts::{Part, Parts}};
#[cfg(test)]
use crate::circuit::{GROUND, Node};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;
use super::super::guitar::{GUITAR_POT, Unload, guitar, halves, past};

#[path = "face_written.rs"]
mod face_written;
#[path = "booster_written.rs"]
mod booster_written;

/// The lists, and the version of one that has several. The booster comes after the fuzzes.
const LISTS: [(&str, Option<&str>); 4] = [
    (include_str!("../../../../circuits/fuzzda66/germanium.txt"), Some("germanium")), (include_str!("../../../../circuits/fuzzda66/germanium.txt"), Some("unsorted")),
    (include_str!("../../../../circuits/fuzzda66/silicon.txt"), None), (include_str!("../../../../circuits/fuzzda66/booster.txt"), None),
];
pub(super) const CIRCUITS: usize = LISTS.len();
pub(super) const SILICON: usize = 2;
pub(super) const BOOSTER: usize = 3;
pub(super) fn parts(which: usize) -> Parts {
    let (text, version) = LISTS[which];
    version.map_or_else(|| Parts::read(text), |v| Parts::version(text, v))
}

/// A transistor by Ebers and Moll's equations, with the leakage that is in them: from the collector to the base flow about its amperes over its reverse gain. Always as an NPN.
fn transistor(b: &mut Board, q: &Part) {
    let [base, collector, emitter] = [0, 1, 2].map(|i| b.at(q.ends[i]));
    let c = &mut b.c;
    c.known.push(("npn", vec![collector, base, emitter], format!("is={:.7e} bf={}", q.of_type("is"), q.of_type("gain"))));
    c.junction(base, emitter, &[(collector, emitter, 1.0), (base, emitter, 1.0 / q.of_type("gain"))], q.of_type("is"), VT * q.of_type("forward"));
    c.junction(base, collector, &[(emitter, collector, 1.0), (base, collector, 1.0 / q.of_type("reverse"))], q.of_type("is"), VT * q.of_type("backward"));
    c.capacitor(collector, base, q.of_type("cb"));
    c.capacitor(base, emitter, q.of_type("be"));
}

/// What of it moves.
#[derive(Clone, Copy)]
struct Moves {
    /// Past the coil and the cable.
    past: Which,
    /// The guitar's volume pot, from its live end to the wiper and from there on.
    guitar: [Which; 2],
    /// The same of FUZZ.
    fuzz: Option<[Which; 2]>,
}
/// One of them, with the guitar.
struct Drawn {
    board: Board,
    /// The sound, the current for the guitar's pot, the supply, and if FUZZ's capacitor stands on them, the volts that are its foot; and what the first three are at rest.
    inputs: Vec<In>,
    given: [f64; 3],
    out: Out,
    moves: Moves,
    /// FUZZ's, and the second emitter.
    ohms: f64,
    emitter: Option<Out>,
}
/// If `still`, FUZZ's capacitor stands on the volts that its wiper has at rest, and so never has to be charged when it turns, which thumps. What sounds is the same.
fn pedal(which: usize, still: bool) -> Drawn {
    let list = parts(which);
    // below ground for the germanium ones: turned over, all three supplies are above it
    let (mut b, (battery, volts)) = (list.board(), list.supplies()[0]);
    let (mut inputs, jack, past, guitar) = guitar(&mut b.c);
    b.call(list.edge("IN"), jack);
    inputs.push(In::Volts(b.at(battery)));
    let (mut fuzz, mut ohms, mut emitter) = (None, 0.0, None);
    if which == BOOSTER {
        transistor(&mut b, list.take("Q1"));
        // its whole track, as a factor after all this is where its wiper stands
        let (boost, c2) = (list.take("BOOST"), list.take("C2"));
        assert_eq!(boost.taper(), "A", "what `face` turns it by");
        b.r(boost.ends[0], boost.ends[2], boost.number());
        b.c(boost.ends[0], c2.other(boost.ends[1]), c2.number());
    } else {
        for q in ["Q1", "Q2"] { transistor(&mut b, list.take(q)) }
        let (pot, all) = list.divider(&mut b, "FUZZ", "B");
        for (w, x) in pot.into_iter().zip(halves(0.5, all)) { b.stands(w, x) }
        // the solver needs a way for a steady current that isn't a pot
        b.leak("emitter2", "gnd", 1e9);
        (fuzz, ohms, emitter) = (Some(pot), all, Some(b.volts("emitter2")));
        if still {
            inputs.push(In::Volts(b.source("fuzz-foot")));
            let c2 = list.take("C2");
            b.c(c2.other("gnd"), "fuzz-foot", c2.number());
        }
    }
    let out = if which == BOOSTER { list.edge("OUT") } else {
        // as with BOOST
        let volume = list.take("VOLUME");
        assert!(volume.ends[1] == list.edge("OUT"), "the sound leaves at its wiper");
        assert_eq!(volume.taper(), "A", "what `face` turns it by");
        b.r(volume.ends[0], volume.ends[2], volume.number());
        volume.ends[0]
    };
    let out = b.volts(out);
    list.place(&mut b, &[]);
    Drawn { board: b, inputs, given: [0.0, 0.0, volts.abs()], out, moves: Moves { past, guitar, fuzz }, ohms, emitter }
}
/// Left and right through one such circuit each, with the same knobs.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    moves: Moves,
    /// FUZZ's.
    ohms: f64,
    /// The second emitter's volts at rest, if FUZZ's capacitor stands on a share of them.
    rests: Option<f64>,
    unload: Unload,
    sign: f64,
}
impl Path {
    pub(super) fn new(which: usize, sample_rate: f64) -> Self {
        let whole = "every node has a way through fixed parts";
        let sign = if which == SILICON { 1.0 } else { -1.0 };
        let Drawn { board, inputs, given, emitter, .. } = pedal(which, false);
        let level = emitter.map(|emitter| {
            let mut drawn = Steps::<1>::at_rest(None, &board.c, &inputs, &[emitter], sample_rate, &given).expect(whole);
            drawn.process();
            drawn.output(0)[0]
        });
        let d = pedal(which, true);
        // no steady current runs through that capacitor, so where FUZZ stands moves none of the volts at rest
        let given: Vec<f64> = given.into_iter().chain(level.map(|x| 0.5 * x)).collect();
        let written = if which == BOOSTER { booster_written::WRITTEN } else { face_written::WRITTEN };
        let mut steps = Steps::at_rest(Some(written), &d.board.c, &d.inputs, &[d.out], sample_rate, &given).expect(whole);
        steps.opens_at(if which == SILICON { 1e-6 } else { 1e-4 });
        Self { steps, moves: d.moves, ohms: d.ohms, rests: level, unload: Unload::new(sample_rate), sign }
    }
    /// `fuzz`: how far FUZZ is turned; its pot is linear. `guitar`: the share of its sound that the guitar's pot lets through. `pickup`: 1 with the coil and the cable, 0 without.
    #[inline]
    pub(super) fn turn(&mut self, fuzz: f64, guitar: f64, pickup: f64) {
        let mut set = |which: [Which; 2], sizes: [f64; 2]| for (w, x) in which.into_iter().zip(sizes) { for l in 0..2 { self.steps.size(w, l, x) } };
        set(self.moves.guitar, halves(guitar, GUITAR_POT));
        if let Some(pot) = self.moves.fuzz { set(pot, halves(fuzz, self.ohms)) }
        let past = past(pickup);
        for l in 0..2 {
            self.steps.size(self.moves.past, l, past);
            if let Some(level) = self.rests { self.steps.input(3, l, level * fuzz.clamp(1e-4, 1.0 - 1e-4)) }
        }
    }
    /// Volts of the guitar, left and right; and what comes to the live end of the volume pot.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() {
            self.steps.input(0, l, self.sign * x);
            let amperes = self.unload.amperes(l, self.sign * x);
            self.steps.input(1, l, amperes);
        }
        self.steps.process();
        self.steps.output(0).map(|y| self.sign * y)
    }
    /// As it is when nothing has played for long.
    pub(super) fn clear(&mut self) {
        self.steps.reset();
        self.unload.clear();
    }
    /// As it is drawn.
    #[cfg(test)]
    pub(super) fn drawn(which: usize, sample_rate: f64) -> Self {
        let d = pedal(which, false);
        let steps = Steps::at_rest(None, &d.board.c, &d.inputs, &[d.out], sample_rate, &d.given).unwrap();
        Self { steps, moves: d.moves, ohms: d.ohms, rests: None, unload: Unload::new(sample_rate), sign: if which == SILICON { 1.0 } else { -1.0 } }
    }
    #[cfg(test)]
    pub(super) fn netlist(which: usize) -> String {
        let d = pedal(which, false);
        d.board.c.netlist(&d.inputs, &[d.out], &d.given)
    }
    /// Volts at rest: of each transistor its collector, base and emitter.
    #[cfg(test)]
    pub(super) fn at_rest(which: usize) -> Vec<f64> {
        let d = pedal(which, false);
        let c = &d.board.c;
        let nodes: Vec<Node> = c.known.iter().flat_map(|k| k.1.clone()).collect();
        let outputs: Vec<Out> = nodes.iter().map(|n| Out::Volts(*n, GROUND)).collect();
        let mut s = Steps::<1>::at_rest(None, c, &d.inputs, &outputs, 48e3, &d.given).unwrap();
        s.process();
        (0..nodes.len()).map(|i| s.output(i)[0]).collect()
    }
    /// Samples that needed the slow way, and that weren't solved.
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
