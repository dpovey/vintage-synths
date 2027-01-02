//! The whole sound path of a filter pedal of 1975, part by part, as `energizer` plays it: three slow amplifiers in a ring, which ring at one frequency, and a fourth that makes what comes out up
//! to 51 times louder and runs out of supply. Its parts are in `circuits/filtersy75/sound.txt`, and `notes/filter-sy75.md` says where each is from.
use crate::{board::Board, made::Made, parts::Parts, solver::{In, Out, Which}, steps::Steps};

#[path = "energizer_written.rs"]
mod written;

const LIST: &str = include_str!("../../../../circuits/filtersy75/sound.txt");

/// What of it moves: FREQUENCY, the halves of BANDWIDTH, and GAIN.
#[derive(Clone)]
struct Moves {
    frequency: Which,
    bandwidth: [Which; 2],
    gain: Which,
}
struct Drawn {
    board: Board,
    /// The sound, the supply and half of it; and what they are at rest.
    inputs: Vec<In>,
    given: [f64; 3],
    out: Out,
    moves: Moves,
    /// Those of the three pots.
    ohms: [f64; 3],
}
/// What a pot that is a resistor conducts with this share of its ohms in the way. A wiper never quite gets to its end.
fn track(share: f64, ohms: f64) -> f64 {
    1.0 / (ohms * share.clamp(1e-4, 1.0))
}
/// What the halves of BANDWIDTH conduct: from the capacitor to the wiper, and from there to the first amplifier. All the way up, the wiper is at the capacitor, and the resistor there does nothing.
fn halves(share: f64, ohms: f64) -> [f64; 2] {
    let s = share.clamp(1e-4, 1.0 - 1e-4);
    [1.0 - s, s].map(|x| 1.0 / (ohms * x))
}
fn pedal() -> Drawn {
    let list = Parts::read(LIST);
    let (mut b, [supply, half]) = (list.board(), [0, 1].map(|i| list.supplies()[i]));
    let inputs = [list.edge("IN"), supply.0, half.0].map(|n| In::Volts(if n == list.edge("IN") { b.source(n) } else { b.at(n) })).to_vec();
    let (frequency, f) = list.track(&mut b, "FREQUENCY", "A");
    let (bandwidth, w) = list.divider(&mut b, "BANDWIDTH", "B");
    let (gain, g) = list.track(&mut b, "GAIN", "A");
    for (which, [least, most]) in [(frequency, [track(0.0, f), track(1.0, f)]), (bandwidth[0], [0.0, 1.0].map(|x| halves(x, w)[0])), (bandwidth[1], [0.0, 1.0].map(|x| halves(x, w)[1])), (gain, [track(0.0, g), track(1.0, g)])] {
        b.stands(which, least);
        b.c.goes(which, [least, most]);
    }
    let out = b.volts(list.edge("OUT"));
    for name in ["IC1A", "IC2B", "IC2A", "IC1B"] { list.chip(&mut b, name) }
    list.place(&mut b, &[]);
    Drawn { board: b, inputs, given: [0.0, supply.1, half.1], out, moves: Moves { frequency, bandwidth, gain }, ohms: [f, w, g] }
}

/// Left and right through one such circuit each, with the same knobs.
#[derive(Clone)]
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    moves: Moves,
    ohms: [f64; 3],
}
impl Path {
    /// At rest, a copy of one that came to rest once.
    pub(super) fn at(sample_rate: f64) -> Self {
        static MADE: Made<Path> = Made::new();
        MADE.at(sample_rate as f32, |rate| Path::new(rate as f64))
    }
    pub(super) fn new(sample_rate: f64) -> Self {
        let d = pedal();
        let steps = Steps::at_rest(Some(written::WRITTEN), &d.board.c, &d.inputs, &[d.out], sample_rate, &d.given).expect("every node has a way through fixed parts");
        Self { steps, moves: d.moves, ohms: d.ohms }
    }
    /// The shares of the pots that are turned up.
    #[inline]
    pub(super) fn turn(&mut self, [frequency, bandwidth, gain]: [f64; 3]) {
        let [top, rest] = halves(bandwidth, self.ohms[1]);
        for (which, size) in [(self.moves.frequency, track(frequency, self.ohms[0])), (self.moves.bandwidth[0], top), (self.moves.bandwidth[1], rest), (self.moves.gain, track(gain, self.ohms[2]))] {
            for l in 0..2 { self.steps.size(which, l, size) }
        }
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
    pub(super) fn netlist(at: [f64; 3]) -> String {
        let mut d = pedal();
        let [top, rest] = halves(at[1], d.ohms[1]);
        for (which, size) in [(d.moves.frequency, track(at[0], d.ohms[0])), (d.moves.bandwidth[0], top), (d.moves.bandwidth[1], rest), (d.moves.gain, track(at[2], d.ohms[2]))] { d.board.c.resize(which, size) }
        d.board.c.netlist(&d.inputs, &[d.out], &d.given)
    }
    /// Samples that needed the slow way, and that weren't solved.
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
