//! The transistors that let noise through as far as a gate opens them, and the quijada's: two cymbals with a coil between them, hi-hat, two snares, tambourine. All their emitters stand on two
//! diodes, whose volts each of them moves, so what sounds together bends together: they are one circuit.

use super::{code, drawn::*, gates::{GATES, Gate, base, halves}};
use synth_dsp::{board::halves as divided, parts::Parts, solver::In};

/// What moves in it: the cymbals' trimmers, the quijada's tone (above and below its wiper), what tambourine and quijada go into.
pub const MOVES: usize = 6;
const CYMBALS: f64 = 5e3;
const TONE: f64 = 100e3;
/// Where a collector stands while nothing opens its transistor.
const SUPPLY: f64 = 15.0;

/// Where its sounds come out, and then the bases.
const OUT: [&str; 8 + GATES] = ["cymbals-coil", "hat-through", "snare-1-through", "snare-2-through", "tambourine-out", "quijada-out", "cymbal-1-collector", "cymbal-2-collector", "cymbal-1-base", "cymbal-2-base", "hat-base", "snare-1-base", "snare-2-base", "tambourine-base", "quijada-base"];

fn all() -> Parts {
    let [_, feet] = listed("supply").cut(["CSU1 RSU1 CSU2 QSU1 RSU2 CSU3 RSU3 CSU4 RSU4 CSU5 RSU6 CSU6 RSU7 CSU7", "RSU5 DSU1 DSU2"], &[]);
    Gate::ALL.iter().fold(feet.with(listed("cymbals-coil")), |l, g| { let [_, sound] = halves(*g); l.with(sound) })
}
/// Amperes for each volt at its first four outputs, into CT and into the bus.
fn by(l: &Parts) -> [f64; 4] { ["RCT2", "RHH9", "RSD17", "RSD27"].map(|r| 1.0 / l.part(r).number()) }
pub(super) fn noises(sr: f64) -> Drawn<MOVES> {
    let list = all();
    let mut b = list.board();
    let mut inputs = vec![(In::Volts(b.source(list.edge("WHITE-NOISE-OUT"))), 0.0), (In::Volts(b.source("quijada-right")), super::scrapes::EDGES)];
    for g in Gate::ALL {
        b.leak(base(g), "gnd", 1e9);
        inputs.push((In::Amps(b.at(base(g))), 0.0));
    }
    for (name, beside) in [("LCT1", "CCT1"), ("LHH1", "CHH5 CHH6"), ("LTAM1", "CTAM5"), ("LQUI1", "CQUI7")] { coil(&list, &mut b, name, beside, sr) }
    in_series(&list, &mut b, ["DSU1", "DSU2"], list.edge("TG-EMITTA"));
    for (name, to) in [("RCT2", "treble"), ("RHH9", "treble"), ("RSD17", "bus"), ("RSD27", "bus")] { sends(&list, &mut b, name, to) }
    let trims = ["VRCY1", "VRCY2"].map(|t| { let (t, ohms) = trimmer(&list, &mut b, t, "B"); assert!(ohms == CYMBALS); t });
    let tone = divider(&list, &mut b, "VRQT", TONE);
    let loads = [("tambourine-out", "VRVT", "RVT1"), ("quijada-out", "VRVQ", "RVQ1")].map(|(net, pot, on)| { let a = listed("amplifier"); knobs_load(&mut b, net, a.part(pot).number(), a.part(on).number()) });
    // These transistors short their collectors at the top of the noise and let them go within a few samples. Stepped by the trapezoidal rule, what was off in a number's last digit then grew in the
    // capacitors around them until two strokes alike were two sounds. Through those at the collectors a coil rings, which `emptied` would damp (F-2020).
    for (name, rings) in [("CTAM4", true), ("CQUI6", true), ("CTAM3", false), ("CQUI3", false)] {
        let [x, y] = list.part(name).ends[..] else { panic!("{name} has two ends") };
        let (x, y) = (b.at(x), b.at(y));
        if rings { b.c.damped(x, y) } else { b.c.emptied(x, y) }
    }
    list.place(&mut b, &[]);
    let [tambourine, quijada] = ["VRVT RVT1", "VRVQ RVQ1"].map(|n| { let (pot, on) = n.split_once(' ').unwrap(); let a = listed("amplifier"); knob(a.part(pot).number(), a.part(on).number(), 0.5)[0] });
    let rest = Moves::new([0.5; 3], tambourine, quijada).0;
    let moving = [trims[0], trims[1], tone[0], tone[1], loads[0], loads[1]];
    Drawn::new(b, code::noises::WRITTEN, &inputs, &OUT, std::array::from_fn(|i| (moving[i], rest[i])), sr)
}
/// The cymbals' coil with what leads to it, for the volts at the two collectors.
pub(super) fn tank(sr: f64) -> Drawn<0> {
    let list = ["CCY15 RCY18", "CCY24 RCY27"].iter().zip(["cymbal-1", "cymbal-2"]).fold(listed("cymbals-coil"), |l, (on, from)| { let [on, _] = listed(from).cut([on, REST[(from == "cymbal-2") as usize]], &[]); l.with(on) });
    let mut b = list.board();
    let inputs = ["cymbal-1-collector", "cymbal-2-collector"].map(|n| (In::Volts(b.source(n)), 0.0));
    coil(&list, &mut b, "LCT1", "CCT1", sr);
    sends(&list, &mut b, "RCT2", "treble");
    list.place(&mut b, &[]);
    Drawn::new(b, code::tank::WRITTEN, &inputs, &["cymbals-coil"], [], sr)
}
/// The cymbals' other parts.
const REST: [&str; 2] = [
    "RCY11 CCY11 RCY12 RCY13 RCY14 QCY11 DCY11 CCY12 RCY15 CCY13 RCY16 CCY14 QCY12 RCY17 VRCY1", "RCY21 CCY21 RCY22 RCY23 RCY24 QCY21 DCY21 CCY22 RCY25 CCY23 QCY22 RCY26 VRCY2",
];
/// Where its knobs are, as siemens.
#[derive(Clone, Copy, PartialEq)]
pub struct Moves([f64; MOVES]);
impl Moves {
    /// `trims`: the cymbals' and the quijada's tone; then what the tambourine and the quijada go into.
    pub fn new(trims: [f64; 3], tambourine: f64, quijada: f64) -> Self {
        let tone = divided(TONE, trims[2].clamp(0.0, 1.0));
        Self([track(CYMBALS, trims[0]), track(CYMBALS, trims[1]), tone[0], tone[1], tambourine, quijada])
    }
}

#[derive(Clone)]
pub struct Noises {
    circuit: Drawn<MOVES>,
    /// What the coil has less, or more, where a cymbal's stroke is not as loud as the original's: what it does is the sum of what either collector sends there. Still until there is such a stroke.
    less: Drawn<0>,
    uneven: bool,
    by: [f64; 4],
    bases: [f64; GATES],
}
impl Noises {
    pub fn new(sr: f64) -> Self {
        let list = all();
        Self { circuit: noises(sr), less: tank(sr), uneven: false, by: by(&list), bases: [0.0; GATES] }
    }
    /// `opens`: amperes into each base; `hiss`, and the quijada's right collector, in volts; `loud`: how loud either cymbal is. Gives amperes into CT from the cymbals and from the hi-hat, and into the bus from the snares, and the volts
    /// that tambourine and quijada give their knobs.
    #[inline]
    pub fn next(&mut self, opens: [f64; GATES], hiss: f64, edges: f64, moves: &Moves, loud: [f64; 2]) -> [f64; 6] {
        self.circuit.turn(moves.0);
        let mut y: [f64; 8 + GATES] = self.circuit.next([hiss, edges, opens[0], opens[1], opens[2], opens[3], opens[4], opens[5], opens[6]]);
        self.bases = std::array::from_fn(|i| y[8 + i]);
        self.uneven |= loud != [1.0; 2];
        if self.uneven {
            let [less] = self.less.next([0, 1].map(|i| (loud[i] - 1.0) * (y[6 + i] - SUPPLY)));
            y[0] += less;
        }
        [y[0] * self.by[0], y[1] * self.by[1], y[2] * self.by[2], y[3] * self.by[3], y[4], y[5]]
    }
    /// Volts at each base, which a gate's charge runs to.
    pub fn bases(&self) -> [f64; GATES] { self.bases }
    pub fn settle(&mut self) {
        self.circuit.settle();
        self.less.settle();
        self.uneven = false;
        self.bases = [0.0; GATES];
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.circuit.steps.missed + self.less.steps.missed }
}
