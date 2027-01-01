//! The wah's sound path, part by part, as `wah` plays it: the input's follower, the stage that amplifies with the coil beside it, and the follower that
//! feeds the coil's other end. Its parts are in `circuits/wahdu82/sound.txt`. `notes/wah-du82.md` says where each value is from and how it was settled where the sources differ.
use crate::{board::Board, parts::Parts};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

#[path = "wah_written.rs"]
mod written;

/// How much of the pot lies between its live end and its wiper with the pedal at the heel, and at the toe: the measured pedal's ends.
pub(super) const ENDS: [f64; 2] = [0.008, 0.999];
struct Drawn {
    board: Board,
    /// The sound and the supply, and what they are at rest.
    inputs: [In; 2],
    given: [f64; 2],
    out: Out,
    /// From the pot's live end to its wiper, and from there to ground; and all its ohms.
    pot: [Which; 2],
    ohms: f64,
}
fn sound_path() -> Drawn {
    let list = Parts::read(include_str!("../../../../circuits/wahdu82/sound.txt"));
    let (mut b, supply) = (list.board(), list.supplies()[0]);
    let inputs = [In::Volts(b.source(list.edge("IN"))), In::Volts(b.at(supply.0))];
    let (pot, ohms) = list.divider(&mut b, "VR1", "A");
    for (which, x) in pot.into_iter().zip(siemens(ohms, 0.5)) { b.stands(which, x) }
    // the junction's own: the solver needs something between two transistors that nothing else joins
    b.stray("between0", "emitter0", 10e-12);
    let out = b.volts(list.edge("OUT"));
    list.place(&mut b, &[]);
    Drawn { board: b, inputs, given: [0.0, supply.1], out, pot, ohms }
}
fn siemens(ohms: f64, share: f64) -> [f64; 2] {
    let share = share.clamp(1e-4, 1.0 - 1e-4);
    [1.0 / (ohms * share), 1.0 / (ohms * (1.0 - share))]
}

/// Left and right through one such circuit each, under the same foot.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    pot: [Which; 2],
    ohms: f64,
}
impl Path {
    pub(super) fn new(sample_rate: f64) -> Self {
        let d = sound_path();
        // the pot is between capacitors, so where it stands moves none of the volts at rest
        let mut steps = Steps::at_rest(Some(written::WRITTEN), &d.board.c, &d.inputs, &[d.out], sample_rate, &d.given).expect("every node has a way through fixed parts");
        steps.opens_at(1e-7);
        Self { steps, pot: d.pot, ohms: d.ohms }
    }
    /// How much of the pot lies between its live end and its wiper.
    #[inline]
    pub(super) fn wiper(&mut self, share: f64) {
        for (which, x) in self.pot.into_iter().zip(siemens(self.ohms, share)) { for l in 0..2 { self.steps.size(which, l, x) } }
    }
    /// Volts at the jack, left and right; and what comes out.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() { self.steps.input(0, l, x) }
        self.steps.process();
        self.steps.output(0)
    }
    /// As it is when nothing has played for long.
    pub(super) fn clear(&mut self) {
        self.steps.reset();
    }
    #[cfg(test)]
    pub(super) fn netlist(share: f64) -> String {
        let mut d = sound_path();
        for (which, x) in d.pot.into_iter().zip(siemens(d.ohms, share)) { d.board.c.resize(which, x) }
        d.board.c.netlist(&d.inputs, &[d.out], &d.given)
    }
    /// Samples that needed the slow way, and that weren't solved.
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
