//! The transistors that let noise through as far as a gate opens them, and the quijada's: two cymbals with a coil between them, hi-hat, two snares, tambourine. All their emitters stand on two
//! diodes, whose volts each of them moves, so what sounds together bends together: they are one circuit.

use super::{code, drawn::*, gates::{GATES, Gate, base, halves}};
use synth_dsp::{board::halves as divided, parts::Parts, solver::In};

/// What moves in it: the cymbals' trimmers, the quijada's tone (above and below its wiper), what tambourine and quijada go into, and what the two snares' transistors let through by themselves.
pub const MOVES: usize = 8;
const CYMBALS: f64 = 5e3;
const TONE: f64 = 100e3;
/// What a snare's transistor lets through for the volts across it, in siemens, at most and when it is shut.
const MOST: f64 = 1e-4;
const LEAST: f64 = 1e-9;

/// Where its sounds come out, and then the bases.
const OUT: [&str; 6 + GATES] = ["cymbals-coil", "hat-through", "snare-1-through", "snare-2-through", "tambourine-out", "quijada-out", "cymbal-1-base", "cymbal-2-base", "hat-base", "snare-1-base", "snare-2-base", "tambourine-base", "quijada-base"];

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
    for (name, beside) in [("LCT1", "CCT1"), ("LHH1", "CHH5 CHH6"), ("LSD1", "CSD15 CSD16"), ("LSD2", "CSD25 CSD26"), ("LTAM1", "CTAM5"), ("LQUI1", "CQUI7")] { coil(&list, &mut b, name, beside, sr) }
    in_series(&list, &mut b, ["DSU1", "DSU2"], list.edge("TG-EMITTA"));
    for (name, to) in [("RCT2", "treble"), ("RHH9", "treble"), ("RSD17", "bus"), ("RSD27", "bus")] { sends(&list, &mut b, name, to) }
    let trims = ["VRCY1", "VRCY2"].map(|t| { let (t, ohms) = trimmer(&list, &mut b, t, "B falls"); assert!(ohms == CYMBALS); t });
    let tone = divider(&list, &mut b, "VRQT", TONE);
    let loads = [("tambourine-out", "VRVT", "RVT1"), ("quijada-out", "VRVQ", "RVQ1")].map(|(net, pot, on)| { let a = listed("amplifier"); knobs_load(&mut b, net, a.part(pot).number(), a.part(on).number()) });
    let snares = [("snare-1-collector", "snare-1-base"), ("snare-2-collector", "snare-2-base")].map(|(k, n)| {
        b.stray(k, n, INSIDE);
        let early = b.moving(k, "emitters");
        b.c.goes(early, [LEAST, MOST]);
        early
    });
    list.place(&mut b, &[]);
    let [tambourine, quijada] = ["VRVT RVT1", "VRVQ RVQ1"].map(|n| { let (pot, on) = n.split_once(' ').unwrap(); let a = listed("amplifier"); knob(a.part(pot).number(), a.part(on).number(), 0.5)[0] });
    let rest = Moves::new([0.5; 3], tambourine, quijada).sizes([0.0; 2]);
    let moving = [trims[0], trims[1], tone[0], tone[1], loads[0], loads[1], snares[0], snares[1]];
    Drawn::new(b, code::noises::WRITTEN, &inputs, &OUT, std::array::from_fn(|i| (moving[i], rest[i])), sr)
}
/// Where its knobs are, as siemens.
#[derive(Clone, Copy, PartialEq)]
pub struct Moves([f64; MOVES - 2]);
impl Moves {
    /// `trims`: the cymbals' and the quijada's tone; then what the tambourine and the quijada go into.
    pub fn new(trims: [f64; 3], tambourine: f64, quijada: f64) -> Self {
        let tone = divided(TONE, trims[2].clamp(0.0, 1.0));
        Self([track(CYMBALS, 1.0 - trims[0]), track(CYMBALS, 1.0 - trims[1]), tone[0], tone[1], tambourine, quijada])
    }
    fn sizes(&self, snares: [f64; 2]) -> [f64; MOVES] { std::array::from_fn(|i| if i < MOVES - 2 { self.0[i] } else { snares[i + 2 - MOVES].clamp(LEAST, MOST) }) }
}

#[derive(Clone)]
pub struct Noises {
    circuit: Drawn<MOVES>,
    by: [f64; 4],
    bases: [f64; GATES],
    /// What the snares' transistors let through, worked out anew every `each` samples.
    early: [f64; 2],
    each: u32,
    at: u32,
}
const EARLY_HZ: f64 = 6e3;
/// What a 2SC828's collector passes for each ampere into its base.
const GAIN: f64 = 250.0;
impl Noises {
    pub fn new(sr: f64) -> Self {
        let list = all();
        assert!(list.part("QSD12").of_type("gain") == GAIN && list.part("QSD22").of_type("gain") == GAIN);
        Self { circuit: noises(sr), by: by(&list), bases: [0.0; GATES], early: [0.0; 2], each: (sr / EARLY_HZ).round().max(1.0) as u32, at: 0 }
    }
    /// `opens`: amperes into each base; `hiss`, and the quijada's right collector, in volts. Gives amperes into CT from the cymbals and from the hi-hat, and into the bus from the snares, and the volts
    /// that tambourine and quijada give their knobs.
    #[inline]
    pub fn next(&mut self, opens: [f64; GATES], hiss: f64, edges: f64, moves: &Moves) -> [f64; 6] {
        if self.at == 0 {
            self.at = self.each;
            for (e, g) in self.early.iter_mut().zip([Gate::Snare1, Gate::Snare2]) {
                let goes = (GAIN * opens[g as usize] / EARLY).clamp(LEAST, MOST);
                // as long as it is about the same it isn't worth telling the solver
                if (goes / e.max(1e-12) - 1.0).abs() > 0.03 { *e = goes }
            }
        }
        self.at -= 1;
        self.circuit.turn(moves.sizes(self.early));
        let y: [f64; 6 + GATES] = self.circuit.next([hiss, edges, opens[0], opens[1], opens[2], opens[3], opens[4], opens[5], opens[6]]);
        self.bases = std::array::from_fn(|i| y[6 + i]);
        [y[0] * self.by[0], y[1] * self.by[1], y[2] * self.by[2], y[3] * self.by[3], y[4], y[5]]
    }
    /// Volts at each base, which a gate's charge runs to.
    pub fn bases(&self) -> [f64; GATES] { self.bases }
    pub fn settle(&mut self) {
        self.circuit.settle();
        (self.bases, self.early, self.at) = ([0.0; GATES], [0.0; 2], 0);
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.circuit.steps.missed }
}
