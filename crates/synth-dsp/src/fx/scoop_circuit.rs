//! The whole sound path of a small Japanese fuzz pedal of the 1970s, part by part, as `scoop` plays it: two transistors one after the other, a pot between the sounds of the two,
//! and a filter that takes the middle out. Before it stands the guitar. Its parts are in `circuits/fuzzse73/sound.txt`, and
//! `notes/fuzz-se73.md` says where each value is from.
use super::super::guitar::{GUITAR_POT, Unload, guitar, halves, past};
use crate::{board::Board, parts::{Part, Parts}};
#[cfg(test)]
use crate::circuit::{GROUND, Node};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

#[path = "scoop_written.rs"]
mod scoop_written;

/// The ohm that is left of SCOOP where the pedal is as it was made.
const SCOOPED: f64 = 1.0;

/// With the farads that it has from collector to base and from base to emitter.
fn transistor(b: &mut Board, q: &Part) {
    let [base, collector, emitter] = [0, 1, 2].map(|i| b.at(q.ends[i]));
    b.c.npn(base, collector, emitter, q.of_type("is"), q.of_type("gain"), q.of_type("reverse"));
    b.c.capacitor(collector, base, q.of_type("cb"));
    b.c.capacitor(base, emitter, q.of_type("be"));
}

/// What of it moves: the way past the guitar's coil, the guitar's volume pot, FUZZ's two halves, and SCOOP.
struct Moves {
    past: Which,
    guitar: [Which; 2],
    fuzz: [Which; 2],
    scoop: Which,
}
/// The whole of it, with the guitar.
struct Drawn {
    board: Board,
    /// The sound, the current for the guitar's pot, and the supply; and what they are at rest.
    inputs: Vec<In>,
    given: [f64; 3],
    out: Out,
    moves: Moves,
    /// Of FUZZ and of SCOOP.
    ohms: [f64; 2],
}
fn pedal() -> Drawn {
    let list = Parts::read(include_str!("../../../../circuits/fuzzse73/sound.txt"));
    let (mut b, supply) = (list.board(), list.supplies()[0]);
    let (mut inputs, jack, past, guitar) = guitar(&mut b.c);
    b.call(list.edge("IN"), jack);
    inputs.push(In::Volts(b.at(supply.0)));
    let (fuzz, all_fuzz) = list.divider(&mut b, "FUZZ", "B");
    let (scoop, all_scoop) = list.track(&mut b, "SCOOP", "B falls");
    for (which, size) in fuzz.into_iter().zip(halves(0.5, all_fuzz)) { b.stands(which, size) }
    b.stands(scoop, 2.0 / all_scoop);
    for q in ["Q1", "Q2"] { transistor(&mut b, list.take(q)) }
    // the solver needs a way for a steady current that isn't a pot
    for n in ["fuzz-bottom", "fuzz-wiper", "filter-foot"] { b.leak(n, "gnd", 1e9) }
    // its whole track, as a factor after all this is where its wiper stands
    let volume = list.take("VOLUME");
    assert!(volume.ends[1] == list.edge("OUT"), "the sound leaves at its wiper");
    assert_eq!(volume.taper(), "B", "what `scoop` turns it by");
    b.r(volume.ends[0], volume.ends[2], volume.number());
    let out = b.volts(volume.ends[0]);
    list.place(&mut b, &[]);
    Drawn { board: b, inputs, given: [0.0, 0.0, supply.1], out, moves: Moves { past, guitar, fuzz, scoop }, ohms: [all_fuzz, all_scoop] }
}

/// Left and right through one such circuit each, with the same knobs.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    moves: Moves,
    ohms: [f64; 2],
    unload: Unload,
}
impl Path {
    pub(super) fn new(sample_rate: f64) -> Self {
        let d = pedal();
        let mut steps = Steps::at_rest(Some(scoop_written::WRITTEN), &d.board.c, &d.inputs, &[d.out], sample_rate, &d.given).expect("every node has a way through fixed parts");
        steps.opens_at(1e-6);
        Self { steps, moves: d.moves, ohms: d.ohms, unload: Unload::new(sample_rate) }
    }
    /// `fuzz`: how near FUZZ's wiper is to the filter. `scoop`: 1 as the pedal was made, 0 with all of the pot in the way. `guitar`: the share of its sound that the guitar's pot
    /// lets through. `pickup`: 1 with the coil, 0 without.
    #[inline]
    pub(super) fn turn(&mut self, fuzz: f64, scoop: f64, guitar: f64, pickup: f64) {
        let [[a, b], [top, rest]] = [halves(fuzz, self.ohms[0]), halves(guitar, GUITAR_POT)];
        let m = &self.moves;
        // `fuzz` at 1 leaves all of the pot between the second transistor and the wiper
        for (which, size) in [(m.fuzz[0], a), (m.fuzz[1], b), (m.guitar[0], top), (m.guitar[1], rest), (m.scoop, 1.0 / (self.ohms[1] * (1.0 - scoop) + SCOOPED)), (m.past, past(pickup))] {
            for l in 0..2 { self.steps.size(which, l, size) }
        }
    }
    /// Volts of the guitar, left and right; and what comes to the live end of the volume pot.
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
    pub(super) fn netlist() -> String {
        let d = pedal();
        d.board.c.netlist(&d.inputs, &[d.out], &d.given)
    }
    /// Volts at rest: collector and base of each transistor.
    #[cfg(test)]
    pub(super) fn at_rest() -> Vec<f64> {
        let d = pedal();
        let c = &d.board.c;
        let nodes: Vec<Node> = c.known.iter().filter(|k| k.1.len() == 3).flat_map(|k| k.1[..2].to_vec()).collect();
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
