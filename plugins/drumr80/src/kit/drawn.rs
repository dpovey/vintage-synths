//! Bass drum, cow bell, cymbal and hi-hats as the service notes draw them, part by part: every diode, transistor and capacitor between the pulse and the
//! amplifier that LEVEL belongs to. A knob is a resistor that moves, so one circuit does for all its places; `Steps` works out which sums that circuit needs, and the
//! `_code` files are those sums, compiled. Change a value here and they still fit; change a wire and the test `the_code_is_that_of_the_circuits` asks for new ones.
//!
//! Left out: a transistor's Early effect, the gate that lets the pulse onto a drum's line (it takes 2 % off the bass drum and under 1 % off the others), and base currents of
//! the output followers.

use synth_dsp::{
    board::{Board, END, VT, halves},
    circuit::{GROUND, Node},
    parts::Parts,
    solver::{In, Which},
    steps::{Steps, Written},
};
use super::{AMP, Knob, LEVEL, Metals, RESTS, without};

mod bass_code;
mod bell_code;
mod closed_code;
mod cymbal_code;
mod open_code;

/// What a small transistor has between its collector and its base, for nodes that hang on nothing else while it is shut.
const WITHIN: f64 = 3e-12;

fn track(ohms: f64, share: f32) -> f64 {
    1.0 / (ohms * share.clamp(0.0, 1.0) as f64 + END)
}

/// A circuit with its supply on, and the knobs as they were last set.
#[derive(Clone)]
pub struct Drawn<const K: usize> {
    pub steps: Steps<1>,
    /// The input that the pulse comes in at: the supplies are before it, and what else a drum gets follows.
    pulse: usize,
    /// What the pots' tracks have in all, in the order of the knobs, for a drum made from its list.
    tracks: [f64; 3],
    parts: [Which; K],
    sizes: [f64; K],
}
impl<const K: usize> Drawn<K> {
    /// `inputs` and `out` by the names of their nodes; `knobs` with the siemens they have at rest.
    fn new(mut b: Board, written: Written<1>, inputs: &[&'static str], out: &[&'static str], knobs: [(Which, f64); K], sr: f32) -> Self {
        let inputs: Vec<_> = inputs.iter().map(|n| (In::Volts(b.at(n)), 0.0)).collect();
        let out: Vec<_> = out.iter().map(|n| b.volts(n)).collect();
        let pulse = b.supplied();
        Self { pulse, steps: b.rested(written, &inputs, &out, &knobs, sr as f64), tracks: [0.0; 3], parts: knobs.map(|k| k.0), sizes: knobs.map(|k| k.1) }
    }
    #[inline]
    fn turn(&mut self, sizes: [f64; K]) {
        for i in 0..K { if sizes[i] != self.sizes[i] { self.steps.size(self.parts[i], 0, sizes[i]) } }
        self.sizes = sizes;
    }
    #[inline]
    fn next<const E: usize>(&mut self, x: [f64; E]) -> f32 {
        for (i, x) in x.into_iter().enumerate() { self.steps.input(self.pulse + i, 0, x) }
        self.steps.process();
        self.steps.output(0)[0] as f32
    }
    /// As it is now is how `settle` leaves it: when the oscillators, which never stop, have charged what they come through. Takes memory.
    pub fn begins_here(&mut self) {
        self.steps.begins_here();
    }
    /// Silent, with everything on for a while.
    pub fn settle(&mut self) {
        self.steps.reset();
    }
}

/// The bass drum, page 9, from its list of parts.
pub fn bass(sr: f32) -> Drawn<4> {
    let mut list = Parts::read(include_str!("../../../../circuits/drumr80/bass.txt"));
    list.as_wire("R168", "no current flows into an ideal op-amp");
    list.as_wire("R175", "the socket's impedance: nothing hangs on it here");
    let (mut b, pulse, jack) = (list.board(), list.edge("T"), list.edge("BD-OUT"));
    b.source(pulse);
    // D53 empties C40 within a sample when the pulse ends: by the trapezoidal rule the drum would be struck again there, upwards
    let ends = [0, 1].map(|i| b.at(list.part("C40").ends[i]));
    b.c.emptied(ends[0], ends[1]);
    let inside = list.slow(&mut b, "IC12a");
    b.c.limited(inside, AMP as f64, 0.02);
    // 3 MHz is far from a drum's 50 Hz, and it gives less than IC12a, which stops first
    list.ideal(&mut b, "IC12b");
    list.ideal_follower(&mut b, "Q44");
    b.stray("leg", "gnd", WITHIN);
    b.stray("b43", "leg", WITHIN);
    b.leak("vr4", "gnd", 1e10);
    let ((decay, all_decay), (tone, all_tone), (level, all_level)) = (list.track(&mut b, "VR6", "B"), list.track(&mut b, "VR5", "C falls"), list.divider(&mut b, "VR4", "A"));
    list.place(&mut b, &[("R173 C48", "they load Q44, whose output is ideal")]);
    let half = halves(all_level, 0.5);
    let knobs = [(decay, track(all_decay, 0.5)), (tone, track(all_tone, 0.5)), (level[0], half[0]), (level[1], half[1])];
    Drawn { tracks: [all_decay, all_tone, all_level], ..Drawn::new(b, bass_code::WRITTEN, &[pulse], &[jack, "out"], knobs, sr) }
}
impl Drawn<4> {
    /// `tone`: `Knob::reversed`.
    #[inline]
    pub fn bass(&mut self, pulse: f32, tone: Knob, decay: Knob, level: Knob) -> f32 {
        let [all_decay, all_tone, all_level] = self.tracks;
        let [above, below] = halves(all_level, level.audio as f64);
        self.turn([track(all_decay, decay.at), track(all_tone, tone.audio), above, below]);
        self.next([pulse as f64])
    }
}

/// What chops an envelope with a sound: this diode, and the transistor after it, which is on by itself. Gives the envelope and the collector, for `shorted`.
/// `bare`: neither has a capacitor in the drawing, and both hang on nothing else while the transistor is shut.
fn chopped(list: &Parts, b: &mut Board, diode: &str, bare: bool) -> [Node; 2] {
    let ends = [0, 1].map(|i| list.part(diode).ends[i]);
    if bare { for n in ends { b.stray(n, "gnd", WITHIN); } }
    ends.map(|n| b.at(n))
}
/// The transistor shorts both within a sample. After `place`, when all the capacitors are there.
fn shorted<const N: usize>(b: &mut Board, choppers: [[Node; 2]; N]) {
    for n in choppers.into_iter().flatten() { b.c.emptied(n, GROUND) }
}
/// Two resistors in a row, from the supply to a chopper's base.
fn bias(list: &Parts, b: &mut Board, names: &str, base: &'static str) {
    list.as_one(b, names, ["+15", base], |r| r[0] + r[1]);
}
/// The amplifier that LEVEL belongs to, whose input stays at ground. What comes out at `sum` is in volts for 100k, upside down; `Level` does the rest.
fn into_level(list: &Parts, b: &mut Board, amplifier: &str) {
    let (x, out) = (b.at(list.take(amplifier).ends[1]), b.at("sum"));
    b.c.amplifier(GROUND, x, out);
    b.c.resistor(x, out, 100e3);
}

/// The cow bell, page 13: two oscillators of 5 V chop one envelope.
pub fn bell(sr: f32) -> Drawn<2> {
    let list = Parts::read(include_str!("../../../../circuits/drumr80/bell.txt"));
    let mut b = list.board();
    let (inputs, jack) = (["T", "OSC-1", "OSC-2"].map(|e| list.edge(e)), list.part("C76").other("wiper"));
    for n in inputs { b.source(n); }
    // made in this order, its sums are fewer
    for n in ["d2", "envelope", "slow", "chopped1", "c15", "b15", "e15", "c32", "c30", "mid", "chopped2", "c14", "b14", "e14", "c33", "c31"] { b.at(n); }
    let both = ["D3", "D4"].map(|d| chopped(&list, &mut b, d, true));
    list.ideal(&mut b, "IC2b");
    let (level, all) = list.divider(&mut b, "VR5", "A");
    b.leak(list.part("VR5").ends[0], "gnd", 1e10);
    list.place(&mut b, &[("IC6a R163", "a follower for the socket, which takes nothing from R117")]);
    shorted(&mut b, both);
    let half = halves(all, 0.5);
    Drawn { tracks: [all, 0.0, 0.0], ..Drawn::new(b, bell_code::WRITTEN, &inputs, &[jack], [(level[0], half[0]), (level[1], half[1])], sr) }
}
impl Drawn<2> {
    /// `on`: how high each oscillator is, 0 to 1. Between those it is in an edge, which `Metal` spreads over two samples and `shared` counts for its share.
    #[inline]
    pub fn bell(&mut self, pulse: f32, on: [f32; 2], level: Knob) -> f32 {
        self.turn(halves(self.tracks[0], level.audio as f64));
        self.steps.input(self.pulse, 0, pulse as f64);
        let [a, b] = on.map(|x| x as f64);
        self.steps.shared([self.pulse + 1, self.pulse + 2], [([5.0, 5.0], a * b), ([5.0, 0.0], a * (1.0 - b)), ([0.0, 5.0], (1.0 - a) * b), ([0.0, 0.0], (1.0 - a) * (1.0 - b))]);
        self.steps.output(0)[0] as f32
    }
}

pub fn cymbal_parts() -> Parts {
    Parts::read(include_str!("../../../../circuits/drumr80/cymbal.txt"))
}
/// The cymbal, page 13.
pub fn cymbal(sr: f32) -> Drawn<3> {
    let list = cymbal_parts();
    let mut b = list.board();
    let inputs = ["T", "HIGH", "LOW"].map(|e| list.edge(e));
    for n in inputs { b.source(n); }
    b.stray(list.part("Q19").ends[2], "gnd", 10.0 * WITHIN);
    let choppers = [("D5", false), ("D11", false), ("D12", true)].map(|(d, bare)| chopped(&list, &mut b, d, bare));
    for (names, q) in [("R96 R97", "Q16"), ("R99 R100", "Q17"), ("R102 R103", "Q18")] { bias(&list, &mut b, names, list.part(q).ends[0]) }
    for q in ["Q20", "Q25"] { list.real_follower(&mut b, q); }
    for ic in ["IC5a", "IC5b"] { list.ideal(&mut b, ic) }
    into_level(&list, &mut b, "IC6b");
    let (decay, all_decay) = list.track(&mut b, "VR2", "B");
    b.leak(list.part("VR2").ends[0], "gnd", 1e10);
    // it shorts one end or the other, the lower bands' above its wiper
    let (tone, all_tone) = list.divider(&mut b, "VR4", "B");
    list.place(&mut b, &[("R83", RESTS), ("R128 C77 VR6 C78 R118 R166", LEVEL)]);
    shorted(&mut b, choppers);
    let half = halves(all_tone, 0.5);
    let knobs = [(decay, track(all_decay, 0.5)), (tone[0], half[0]), (tone[1], half[1])];
    Drawn { tracks: [all_decay, all_tone, 0.0], ..Drawn::new(b, cymbal_code::WRITTEN, &inputs, &["sum"], knobs, sr) }
}
impl Drawn<3> {
    #[inline]
    pub fn cymbal(&mut self, pulse: f32, m: Metals, tone: Knob, decay: Knob) -> f32 {
        let [all_decay, all_tone, _] = self.tracks;
        self.turn([track(all_decay, decay.at), track(all_tone, 1.0 - tone.at), track(all_tone, tone.at)]);
        self.next([pulse as f64, m.high as f64, m.low as f64])
    }
}

/// The open hi-hat's parts of the list, which is for both, and the closed one's. The original has one R136 and C61 for both hats; here each has its own, so two struck at once don't
/// share what C61 holds. It is a hundred times as large as what it fills. CHOKE is where the closed one stops the open one: it is in both.
const SUPPLY: &str = "R136 C61";
const CHOKE: &str = "Q23 R173";
const OPEN: &str = "Q23 R173 R137 R135 Q24 C62 R139 R134 Q22 R133 R131 R130 Q21 C60 R132 VR3 R140 Q29 R143 R144 D13 Q27 R145 R148 R149 C67 C64 C65 C66 C68 R147 R146 Q26 R156 C80 R160 IC7a";
const CLOSED: &str = "R138 R141 Q28 C63 R142 D14 Q30 R152 R150 R151 C71 C69 C70 C72 C73 R153 R155 Q31 R154 C74 R162 IC7b";
const OPEN_LEVEL: &str = "R159 C79 VR7 C81 R158 R169";
const CLOSED_LEVEL: &str = "R161 C82 VR8 C83 R157 R172";
pub fn hat_parts() -> Parts {
    Parts::read(include_str!("../../../../circuits/drumr80/hats.txt"))
}
/// The open hi-hat, page 13. CHOKE is the closed one's envelope.
pub fn open(sr: f32) -> Drawn<1> {
    let [supply, list] = hat_parts().cut([SUPPLY, OPEN], &[("R13", RESTS), (CLOSED, "the closed one's"), (CLOSED_LEVEL, LEVEL), (OPEN_LEVEL, LEVEL)]);
    let list = supply.with(list);
    let mut b = list.board();
    let inputs = ["OPEN", "HIGH", "CHOKE"].map(|e| list.edge(e));
    for n in inputs { b.source(n); }
    // made in this order, its sums are fewer
    for n in ["c24", "ring", "stop", "b22", "b23", "c60", "b21", "vr3", "b29", "e29", "chopped"] { b.at(n); }
    b.stray(list.part("Q22").ends[1], "gnd", 2.0 * WITHIN);
    let choppers = [chopped(&list, &mut b, "D13", false)];
    bias(&list, &mut b, "R148 R149", list.part("Q27").ends[0]);
    for q in ["Q29", "Q26"] { list.real_follower(&mut b, q); }
    into_level(&list, &mut b, "IC7a");
    let (decay, all) = list.track(&mut b, "VR3", "B");
    b.leak(list.part("VR3").ends[0], "+15", 1e10);
    list.place(&mut b, &[]);
    shorted(&mut b, choppers);
    Drawn { tracks: [all, 0.0, 0.0], ..Drawn::new(b, open_code::WRITTEN, &inputs, &["sum"], [(decay, track(all, 0.5))], sr) }
}
impl Drawn<1> {
    #[inline]
    pub fn open(&mut self, pulse: f32, m: Metals, choke: f32, decay: Knob) -> f32 {
        self.turn([track(self.tracks[0], decay.at)]);
        self.next([pulse as f64, m.high as f64, choke as f64])
    }
}
/// The closed hi-hat, page 13. Its second output is its envelope, which stops the open one.
pub fn closed(sr: f32) -> Drawn<0> {
    let open = without(OPEN, CHOKE);
    let [supply, list, choke] = hat_parts().cut([SUPPLY, CLOSED, CHOKE], &[("R13", RESTS), (open, "the open one's"), (CLOSED_LEVEL, LEVEL), (OPEN_LEVEL, LEVEL)]);
    let list = supply.with(list).with(choke);
    let mut b = list.board();
    let (inputs, envelope) = (["CLOSED", "HIGH"].map(|e| list.edge(e)), list.edge("CHOKE"));
    for n in inputs { b.source(n); }
    let choppers = [chopped(&list, &mut b, "D14", false)];
    bias(&list, &mut b, "R150 R151", list.part("Q30").ends[0]);
    list.real_follower(&mut b, "Q31");
    into_level(&list, &mut b, "IC7b");
    // what the open one's transistor takes from this envelope: only its base counts here
    let q23 = list.take("Q23");
    let base = b.at(q23.ends[0]);
    b.c.diode(base, GROUND, q23.of_type("is"), VT);
    list.place(&mut b, &[]);
    shorted(&mut b, choppers);
    Drawn::new(b, closed_code::WRITTEN, &inputs, &["sum", envelope], [], sr)
}
impl Drawn<0> {
    #[inline]
    pub fn closed(&mut self, pulse: f32, m: Metals) -> [f32; 2] {
        [self.next([pulse as f64, m.high as f64]), self.steps.output(1)[0] as f32]
    }
}

#[cfg(test)]
mod tests;
