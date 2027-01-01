//! The whole sound path of an octave fuzz of the 1970s, part by part, as `octave` plays it: three transistors with a feedback loop round them, a transformer with a tap in the
//! middle, and a diode at each of its ends, which between them turn every swing of the sound the same way up. Before it stands the guitar. Its parts are in `circuits/fuzzty75/sound.txt`.
//! Those of an older pedal, which it was made after, are in `traced.txt` there. `notes/fuzz-ty75.md` says where each value is from.
use super::super::guitar::{GUITAR_POT, Unload, guitar_with_tone, halves, tone};
use crate::{board::Board, circuit::GROUND, parts::{Part, Parts}};
#[cfg(test)]
use crate::circuit::Node;
use crate::solver::{In, Out, Which};
use crate::made::Made;
use crate::steps::{Steps, Written};

#[path = "octave_written.rs"]
mod octave_written;
#[path = "traced_written.rs"]
mod traced_written;

/// The list of each, and its sums as code.
const LISTS: [(&str, Written<2>); 2] = [
    (include_str!("../../../../circuits/fuzzty75/sound.txt"), octave_written::WRITTEN), (include_str!("../../../../circuits/fuzzty75/traced.txt"), traced_written::WRITTEN),
];
pub(super) const CIRCUITS: usize = LISTS.len();
#[cfg(test)]
pub(super) const OLDER: usize = 1;

/// The ohm that is left of the boost pot when it is all the way up.
const BOOSTED: f64 = 1.0;
/// The second diode's ohms with the octave and without.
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

/// From one winding to the two halves of another, whose middle is at ground. The coils share all of their field, and so there is only one coil here, at `core`, and the halves
/// have its volts times their turns behind their ohms. Such a source that also draws its share from the core is symmetric, and so it can be written down with resistors alone;
/// the ones that come out negative are as they should be, and together they give nothing that the core didn't.
fn transformer(b: &mut Board, t: &Part) {
    let &[from, _, high, _, low] = &t.ends[..] else { unreachable!("a transformer has five ends") };
    assert!([t.ends[1], t.ends[3]] == ["gnd"; 2], "the first coil's other end and the second's tap are at ground here");
    let (c, core) = (b.at(from), b.at("core"));
    b.c.resistor(c, core, t.of_type("first"));
    b.c.inductor(core, GROUND, t.of_type("henries"));
    let (ratio, ohms) = (0.5 * t.of_type("turns"), 0.5 * t.of_type("second"));
    b.r("core", "gnd", 0.5 * ohms / (ratio * ratio));
    for (end, n) in [(high, ratio), (low, -ratio)] {
        b.r("core", end, ohms / n);
        b.r(end, "gnd", ohms / (1.0 - n));
    }
}

/// What of it moves: the guitar's volume pot and its tone pot, the boost, and the second diode's way.
#[derive(Clone)]
struct Moves {
    guitar: [Which; 3],
    boost: Which,
    second: Which,
}
/// The whole of it, with the guitar.
struct Drawn {
    board: Board,
    /// The sound, the current for the guitar's pots, and the supply; and what they are at rest.
    inputs: Vec<In>,
    given: [f64; 3],
    out: Out,
    moves: Moves,
    /// The boost pot's.
    ohms: f64,
}
fn pedal(which: usize) -> Drawn {
    let list = Parts::read(LISTS[which].0);
    let (mut b, supply) = (list.board(), list.supplies()[0]);
    let (mut inputs, jack, guitar) = guitar_with_tone(&mut b.c);
    b.call(list.edge("IN"), jack);
    inputs.push(In::Volts(b.at(supply.0)));
    for q in ["Q1", "Q2", "Q3"] { transistor(&mut b, list.take(q)) }
    let (boost, ohms) = list.track(&mut b, "BOOST", "C falls");
    b.stands(boost, 2.0 / ohms);
    transformer(&mut b, list.take("T1"));
    let [low, switched] = list.take("OCTAVE").ends[..] else { unreachable!("a contact has two ends") };
    let second = b.moving(low, switched);
    b.stands(second, 1.0 / DIODE_OHMS[0]);
    // the solver needs a way for a steady current that isn't a pot or a switch
    for n in ["boost-top", switched] { b.leak(n, "gnd", 1e9) }
    // its whole track, as a factor after all this is where its wiper stands
    let volume = list.take("VOLUME");
    assert!(volume.ends[1] == list.edge("OUT"), "the sound leaves at its wiper");
    assert_eq!(volume.taper(), "A", "what `octave` turns it by");
    b.r(volume.ends[0], volume.ends[2], volume.number());
    let out = b.volts(volume.ends[0]);
    list.place(&mut b, &[]);
    Drawn { board: b, inputs, given: [0.0, 0.0, supply.1], out, moves: Moves { guitar, boost, second }, ohms }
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
        let mut steps = Steps::at_rest(Some(LISTS[which].1), &d.board.c, &d.inputs, &[d.out], sample_rate, &d.given).expect("every node has a way through fixed parts");
        steps.opens_at(1e-5);
        Self { steps, moves: d.moves, ohms: d.ohms, unload: Unload::with_tone(sample_rate) }
    }
    /// `boost`: the share of the boost pot that is out of the way. `guitar`: the share of its sound that the guitar's volume pot lets through, and `tone`: the share of its tone
    /// pot that is in the way of the capacitor. `octave`: 1 with the second diode, 0 without.
    #[inline]
    pub(super) fn turn(&mut self, boost: f64, guitar: f64, tone_pot: f64, octave: f64) {
        let [top, rest] = halves(guitar, GUITAR_POT);
        let way = DIODE_OHMS[1] * (DIODE_OHMS[0] / DIODE_OHMS[1]).powf(octave);
        let [a, b, t] = self.moves.guitar;
        for (which, size) in [(a, top), (b, rest), (t, tone(tone_pot)), (self.moves.boost, 1.0 / (self.ohms * (1.0 - boost) + BOOSTED)), (self.moves.second, 1.0 / way)] {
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
    /// The same circuit, heard before the transformer, where a small sound is still one.
    #[cfg(test)]
    pub(super) fn before_the_transformer(which: usize, sample_rate: f64) -> Self {
        let mut d = pedal(which);
        let primary = d.board.volts("primary");
        let steps = Steps::at_rest(None, &d.board.c, &d.inputs, &[primary], sample_rate, &d.given).unwrap();
        Self { steps, moves: d.moves, ohms: d.ohms, unload: Unload::with_tone(sample_rate) }
    }
    #[cfg(test)]
    pub(super) fn netlist(which: usize) -> String {
        let d = pedal(which);
        d.board.c.netlist(&d.inputs, &[d.out], &d.given)
    }
    /// Volts at rest: collector, base and emitter of each transistor.
    #[cfg(test)]
    pub(super) fn at_rest(which: usize) -> Vec<f64> {
        let d = pedal(which);
        let c = &d.board.c;
        let nodes: Vec<Node> = c.known.iter().filter(|k| k.1.len() == 3).flat_map(|k| k.1.clone()).collect();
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
