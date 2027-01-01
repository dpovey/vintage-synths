//! The fuzz pedal's whole sound path, part by part, as `muff` plays it: a stage that amplifies, two that amplify and clip with diodes from output to input, a
//! tone control that crosses over from a low-pass to a high-pass, and a stage that makes up for it. Four versions of it are one circuit with other
//! values: `circuits/fuzzeh70/sound.txt`. `notes/fuzz-eh70.md` says where each value is from.
use crate::{board::Board, parts::Parts};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

#[path = "muff_written.rs"]
mod written;

/// The triangle, as made in 1972; the ram's head of 1976; the black and red one of the later 1970s; the green Russian of the 1990s.
pub(super) const VERSIONS: [&str; 4] = ["triangle", "rams-head", "late-1970s", "green-russian"];
fn parts(version: usize) -> Parts {
    Parts::version(include_str!("../../../../circuits/fuzzeh70/sound.txt"), VERSIONS[version])
}

/// The whole sound path.
struct Drawn {
    board: Board,
    inputs: Vec<In>,
    out: Out,
    /// The last clipping stage's collector.
    clipped: Out,
    /// SUSTAIN's halves, from the live end to the wiper and from there on, and TONE's; and the ohms of both pots.
    pots: [Which; 4],
    ohms: [f64; 2],
    /// The supply's volts, and the ohms of the way from the last clipping stage's collector through TONE to ground.
    supply: f64,
    through_tone: f64,
}
/// As drawn, a steady current runs from the last clipping stage's collector through TONE to ground, so that the volts at its wiper depend on where it stands, and turning it thumps.
/// If `still`, two more inputs take that away without changing anything else: what TONE's ground is at, for the collector's own volts, and a current into the collector, for the one
/// that TONE no longer takes. Both ends of TONE are then at the same volts at rest, and as its parts are linear, what sounds is the same (`the_tone_control_is_only_quieter`).
fn sound_path(version: usize, still: bool) -> Drawn {
    let list = parts(version);
    let (mut b, supply) = (list.board(), list.supplies()[0]);
    let mut inputs = vec![In::Volts(b.source(list.edge("IN"))), In::Volts(b.at(supply.0))];
    if still { inputs.extend([In::Volts(b.source("tone-ground")), In::Amps(b.at("collector2"))]) }
    let (sustain, all_sustain) = list.divider(&mut b, "SUSTAIN", "B");
    let (tone, all_tone) = list.divider(&mut b, "TONE", "B");
    let through_tone = list.part("R8").number() + all_tone + list.part("R5").number();
    if still {
        let (r, c) = (list.take("R5"), list.take("C8"));
        b.r(r.other("gnd"), "tone-ground", r.number());
        b.c(c.other("gnd"), "tone-ground", c.number());
    }
    // the solver needs a way for a steady current that isn't a diode; theirs is a hundred times as easy
    for (clipper, collector) in [("clipper3", "collector3"), ("clipper2", "collector2")] { b.leak(clipper, collector, 1e9) }
    // its whole track, as a factor after all this is where its wiper stands
    let volume = list.take("VOLUME");
    assert!(volume.ends[1] == list.edge("OUT"), "the sound leaves at its wiper");
    assert_eq!(volume.taper(), "B", "what `muff` turns it by");
    b.r(volume.ends[0], volume.ends[2], volume.number());
    let (out, clipped) = (b.volts(volume.ends[0]), b.volts("collector2"));
    list.place(&mut b, &[]);
    let (pots, ohms) = ([sustain[0], sustain[1], tone[0], tone[1]], [all_sustain, all_tone]);
    for (which, x) in pots.into_iter().zip(siemens(ohms, [0.5; 2])) { b.stands(which, x) }
    Drawn { board: b, inputs, out, clipped, pots, ohms, supply: supply.1, through_tone }
}
/// What the halves of the pots conduct. `turned`: how far SUSTAIN and TONE are, 0 to 1; the pots are linear.
fn siemens(ohms: [f64; 2], turned: [f64; 2]) -> [f64; 4] {
    let [s, t] = turned.map(|x| x.clamp(1e-4, 1.0 - 1e-4));
    [(1.0 - s, 0), (s, 0), (1.0 - t, 1), (t, 1)].map(|(x, pot)| 1.0 / (ohms[pot] * x))
}

/// Left and right through one such circuit each, with the same knobs.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    pots: [Which; 4],
    ohms: [f64; 2],
}
impl Path {
    pub(super) fn new(version: usize, sample_rate: f64) -> Self {
        let whole = "every node has a way through fixed parts";
        let d = sound_path(version, false);
        let mut drawn = Steps::<1>::at_rest(None, &d.board.c, &d.inputs, &[d.clipped], sample_rate, &[0.0, d.supply]).expect(whole);
        drawn.process();
        let level = drawn.output(0)[0];
        let d = sound_path(version, true);
        // no steady current runs through either pot, so where they stand moves none of the volts at rest
        let given = [0.0, d.supply, level, -level / d.through_tone];
        let mut steps = Steps::at_rest(Some(written::WRITTEN), &d.board.c, &d.inputs, &[d.out], sample_rate, &given).expect(whole);
        steps.opens_at(1e-7);
        Self { steps, pots: d.pots, ohms: d.ohms }
    }
    #[inline]
    pub(super) fn turn(&mut self, turned: [f64; 2]) {
        for (which, x) in self.pots.into_iter().zip(siemens(self.ohms, turned)) { for l in 0..2 { self.steps.size(which, l, x) } }
    }
    /// Volts at the jack, left and right; and what comes to the live end of the volume pot.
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
    /// As it is drawn.
    #[cfg(test)]
    pub(super) fn drawn(version: usize, sample_rate: f64) -> Self {
        let d = sound_path(version, false);
        Self { steps: Steps::at_rest(None, &d.board.c, &d.inputs, &[d.out], sample_rate, &[0.0, d.supply]).unwrap(), pots: d.pots, ohms: d.ohms }
    }
    #[cfg(test)]
    pub(super) fn netlist(version: usize, turned: [f64; 2]) -> String {
        let mut d = sound_path(version, false);
        for (which, x) in d.pots.into_iter().zip(siemens(d.ohms, turned)) { d.board.c.resize(which, x) }
        d.board.c.netlist(&d.inputs, &[d.out], &[0.0, d.supply])
    }
    /// Samples that needed the slow way, and that weren't solved.
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
