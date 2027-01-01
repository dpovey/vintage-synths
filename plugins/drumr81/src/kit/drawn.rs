//! What the circuits share: their lists, a drawing that is solved, and the parts of it that every voice has.
//!
//! Each circuit's parts are in its list in `circuits/drumr81`, from Roland's service notes; `scripts/drumr81_circuits.py` has the same circuits for ngspice, typed on their own.

use synth_dsp::{
    board::{Board, END, halves},
    circuit::{GROUND, Node},
    parts::Parts,
    solver::{In, Which},
    steps::{Steps, Written},
    taper::audio_taper,
};

/// A circuit's list by its file's name.
pub fn listed(name: &str) -> Parts {
    Parts::read(match name {
        "bass" => include_str!("../../../../circuits/drumr81/bass.txt"),
        "cymbal" => include_str!("../../../../circuits/drumr81/cymbal.txt"),
        "hats" => include_str!("../../../../circuits/drumr81/hats.txt"),
        "noise" => include_str!("../../../../circuits/drumr81/noise.txt"),
        "output" => include_str!("../../../../circuits/drumr81/output.txt"),
        "snare" => include_str!("../../../../circuits/drumr81/snare.txt"),
        "swell" => include_str!("../../../../circuits/drumr81/swell.txt"),
        "toms" => include_str!("../../../../circuits/drumr81/toms.txt"),
        "trigger" => include_str!("../../../../circuits/drumr81/trigger.txt"),
        _ => panic!("no list {name}"),
    })
}

/// What a small transistor has between its collector and its base, for nodes that hang on nothing else while it is shut.
pub const WITHIN: f64 = 3e-12;
/// Where the output of an op-amp stops on its single supply: an LM2904's comes nearly to ground, and to 1.5 V under the supply.
const STOPS: [f64; 2] = [0.02, 13.5];
/// An op-amp that is as fast as its list says and stops where its supply ends.
pub fn amplifier(list: &Parts, b: &mut Board, name: &str) {
    let (inside, supply) = (list.slow(b, name), b.at("+15"));
    b.c.limited_between(inside, STOPS[0], STOPS[1], (supply, 15.0), 0.02);
}
/// A voice's last resistor, which ends at the mixer's net. Here that is ground: what flows then is what `mixer` gets, and there the resistor is once more, with what is behind it. That comes to
/// the same as one circuit (Norton).
pub fn sends(list: &Parts, b: &mut Board, name: &str) {
    let p = list.take(name);
    assert!(p.kind == "resistor", "{name} is no resistor");
    b.r(p.other(list.edge("MIX")), "gnd", p.number());
}
/// What a diode passes on to a transistor that shorts it in time with a sound: the diode's two ends, which that empties within a sample.
pub fn chopped(list: &Parts, b: &mut Board, diode: &str) -> [Node; 2] { [0, 1].map(|i| b.at(list.part(diode).ends[i])) }
/// After `place`, when all the capacitors are there.
pub fn shorted<const N: usize>(b: &mut Board, choppers: [[Node; 2]; N]) {
    for n in choppers.into_iter().flatten() { b.c.emptied(n, GROUND) }
}

/// The ohms of every voice's knob and of VOLUME.
pub const KNOB: f64 = 50e3;
/// A voice's knob, and what its halves have in the middle.
pub fn knob(list: &Parts, b: &mut Board, name: &str) -> [(Which, f64); 2] {
    let (two, ohms) = list.divider(b, name, "B");
    assert!(ohms == KNOB, "{name} has {ohms} ohms");
    for w in two { b.c.goes(w, halves(KNOB, 1.0)) }
    let h = at(0.5);
    [(two[0], h[0]), (two[1], h[1])]
}
/// The siemens above and below the wiper, this far up.
pub fn at(up: f64) -> [f64; 2] { halves(KNOB, up.clamp(0.0, 1.0)) }
/// The same for VOLUME, which has an audio taper.
pub fn volume(up: f64) -> [f64; 2] { at(audio_taper(up.clamp(0.0, 1.0) as f32) as f64) }
/// What a track conducts with this share of its ohms.
pub fn track(ohms: f64, share: f64) -> f64 { 1.0 / (ohms * share.clamp(0.0, 1.0) + END) }

/// A circuit with its supply on, and `K` knobs as they were last set.
#[derive(Clone)]
pub struct Drawn<const K: usize> {
    pub steps: Steps<1>,
    parts: [Which; K],
    sizes: [f64; K],
    /// How many supplies come before its inputs.
    first: usize,
}
impl<const K: usize> Drawn<K> {
    /// `inputs` with what they are at rest, and `out`, by the names of their nodes; `knobs` with the siemens they have at rest.
    pub fn new(mut b: Board, written: Written<1>, inputs: &[(In, f64)], out: &[&'static str], knobs: [(Which, f64); K], sr: f64) -> Self {
        let out: Vec<_> = out.iter().map(|n| b.volts(n)).collect();
        let first = b.supplied();
        Self { steps: b.rested(written, inputs, &out, &knobs, sr), parts: knobs.map(|k| k.0), sizes: knobs.map(|k| k.1), first }
    }
    #[inline]
    pub fn turn(&mut self, sizes: [f64; K]) {
        for i in 0..K { if sizes[i] != self.sizes[i] { self.steps.size(self.parts[i], 0, sizes[i]) } }
        self.sizes = sizes;
    }
    #[inline]
    pub fn next<const E: usize, const O: usize>(&mut self, x: [f64; E]) -> [f64; O] {
        for (i, x) in x.into_iter().enumerate() { self.steps.input(self.first + i, 0, x) }
        self.steps.process();
        std::array::from_fn(|i| self.steps.output(i)[0])
    }
    pub fn settle(&mut self) { self.steps.reset() }
}
