//! The sound path of `twofold`: a phasor, from its jack to its socket, worked out from the list of its parts in `circuits/phasemu75/phasor.txt`. `notes/phase-mu75.md` says where each value is from.
//!
//! Its ten op-amps cut it into pieces that each do one sum, and all that closes a loop round them is the FEEDBACK pot. So nothing searches here: a step is worked out straight on, by the
//! trapezoidal rule, and only where a chip runs out of volts is one number looked for, which always is there and is the only one. `twofold_tests` holds it against the solver with the same list.
#[cfg(test)]
use crate::lamp::Coupled;
use crate::{board::END, parts::Parts};

pub(super) const LIST: &str = include_str!("../../../../circuits/phasemu75/phasor.txt");
/// Where a 4558 on 15 V either way stops, in volts.
pub(super) const RAIL: f64 = 13.3;
const STAGES: usize = 6;

/// The parts that one number each says enough of.
#[derive(Clone)]
struct Values {
    /// Ohms from the fed side of the pot to the chip that turns the sound, the chip's own two, and the one to ground.
    r7: f64,
    r4: f64,
    r5: f64,
    r6: f64,
    pot: f64,
    r26: f64,
    /// A stage's, beside its light sensor, in siemens.
    beside: f64,
    /// Into the mixer: in a row with the foot switch's sensor, and for the sound as it came.
    wet: f64,
    r31: f64,
}
/// What each capacitor conducts at this rate, which is the trapezoidal rule's.
#[derive(Clone)]
struct Conducts { c1: f64, c4: f64, c5: f64, stage: f64, c12: f64, c13: f64, c14: f64, c15: f64 }

/// What a step needs of the parts that only the FEEDBACK pot moves.
#[derive(Clone, Copy, Default)]
struct Round {
    /// The volts after the 0.47 uF, for the last stage's, and for that capacitor's and `c5`'s charge.
    turned: [f64; 3],
    /// The volts that come back, for those and for `c5`'s charge.
    back: [f64; 2],
}

/// One side's charges: what each capacitor would drive if it were shorted, in amperes.
#[derive(Clone, Copy, Default)]
struct Held { c1: f64, c4: f64, c5: f64, stages: [f64; STAGES], c12: f64, c13: f64, c14: f64, c15: f64 }

/// Left and right through one phasor each, with the same knobs and the same light.
#[derive(Clone)]
pub(super) struct Phasor {
    v: Values,
    g: Conducts,
    round: Round,
    held: [Held; 2],
    #[cfg(test)]
    pub(super) searched: usize,
}
impl Phasor {
    pub(super) fn new(rate: f64) -> Self {
        let list = Parts::read(LIST);
        let n = |name: &str| list.part(name).number();
        // the six stages are alike
        let alike = |names: &str| {
            let all: Vec<f64> = names.split(' ').map(n).collect();
            assert!(all.iter().all(|x| *x == all[0]), "{names} differ");
            all[0]
        };
        alike("R8 R9 R11 R12 R14 R15 R17 R18 R20 R21 R23 R24 R26 R27");
        let g = |farads: f64| 2.0 * farads * rate;
        let at = list.part("R123").at.unwrap();
        let mut p = Self {
            v: Values { r7: n("R7"), r4: n("R4"), r5: n("R5"), r6: n("R6"), pot: n("R133"), r26: n("R26"), beside: 1.0 / alike("R10 R13 R16 R19 R22 R25"), wet: n("R123") * at + END + n("R29"), r31: n("R31") },
            g: Conducts { c1: g(n("C1")) * n("R1"), c4: g(n("C4")), c5: g(n("C5")), stage: g(alike("C6 C7 C8 C9 C10 C11")), c12: g(n("C12")), c13: g(n("C13")), c14: g(n("C14")), c15: g(n("C15")) },
            round: Round::default(), held: Default::default(),
            #[cfg(test)]
            searched: 0,
        };
        p.feedback(0.0);
        p
    }
    /// How far up the FEEDBACK pot's wiper is, as a share of its ohms.
    pub(super) fn feedback(&mut self, share: f64) {
        let (v, g) = (&self.v, &self.g);
        let [top, rest] = [1.0 / (v.pot * (1.0 - share) + END), 1.0 / (v.pot * share + END)];
        // from the far end: the volts that come back, by the wiper's and by c5
        let sum = 1.0 / (1.0 / v.r7 + 1.0 / v.r6 + g.c5);
        // the wiper's, by the pot's upper end and by c5
        let wiper = 1.0 / (top + rest + (1.0 - sum / v.r7) / v.r7);
        let (by_top, by_c5) = (wiper * top, wiper * sum / v.r7);
        let whole = 1.0 / (1.0 / v.r26 + top * (1.0 - by_top) + g.c12);
        self.round = Round { turned: [whole * g.c12, whole, whole * top * by_c5], back: [sum / v.r7 * by_top, sum / v.r7 * by_c5 + sum] };
    }
    /// One step. `light`: siemens of the six sensors. `through`: of the one that the foot switch lights.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2], light: f64, through: f64) -> [f64; 2] {
        let (v, g, round) = (&self.v, &self.g, &self.round);
        let stage = 1.0 / (g.stage + v.beside + light);
        // a stage gives so much of what comes in, and so much of its charge
        let (a, b) = (2.0 * g.stage * stage - 1.0, -2.0 * stage);
        let (a2, fed) = (a * a, 1.0 / (1.0 / v.r5 + g.c4));
        let six = a2 * a2 * a2;
        let to_mix = 1.0 / (v.wet + 1.0 / through + 1.0 / g.c14);
        let mix = 1.0 / (to_mix + 1.0 / v.r31 + g.c15);
        let mut out = [0.0; 2];
        for (side, (x, y)) in volts.into_iter().zip(&mut out).enumerate() {
            let h = &mut self.held[side];
            // the input's capacitor, and a follower. Its charge is in volts at the resistor
            let dry = ((g.c1 * x - h.c1) / (1.0 + g.c1)).clamp(-RAIL, RAIL);
            h.c1 = 2.0 * (g.c1 * x - (g.c1 * x - h.c1) / (1.0 + g.c1) * g.c1) - h.c1;

            // all but the first chip's own answer: it gives `near` and `loop_` of the last stage's volts
            let turned = round.turned[2] * h.c5 - round.turned[1] * h.c12;
            let more = 1.0 + fed / v.r4;
            let near = more * (round.back[0] * turned + round.back[1] * h.c5) - fed * (dry / v.r4 + h.c4);
            let back = more * round.back[0] * round.turned[0];
            let rest = h.stages.iter().fold(0.0, |s, j| a * s + b * j);
            let mut first = (near + back * rest) / (1.0 - back * six);
            let mut ends = [0.0; STAGES + 1];
            let go = |first: f64, ends: &mut [f64; STAGES + 1]| {
                ends[0] = first.clamp(-RAIL, RAIL);
                let mut most = first.abs();
                for i in 0..STAGES {
                    let y = a * ends[i] + b * h.stages[i];
                    most = most.max(y.abs());
                    ends[i + 1] = y.clamp(-RAIL, RAIL);
                }
                most > RAIL
            };
            if go(first, &mut ends) {
                // what the chip is asked for grows by less than what it gives, so there is one answer, between the stops
                #[cfg(test)]
                { self.searched += 1 }
                let [mut low, mut high] = [-RAIL, RAIL];
                first = first.clamp(-RAIL, RAIL);
                for _ in 0..60 {
                    let stops = go(first, &mut ends);
                    let asked = (near + back * ends[STAGES]).clamp(-RAIL, RAIL);
                    let off = asked - first;
                    if off.abs() < 1e-10 { break }
                    if off > 0.0 { low = first } else { high = first }
                    // straight on, with a stage that has stopped passing nothing on
                    let next = first + off / if stops { 1.0 } else { 1.0 - back * six };
                    first = if next > low && next < high { next } else { 0.5 * (low + high) };
                }
                go(first, &mut ends);
            }

            let last = ends[STAGES];
            let turned = round.turned[0] * last + turned;
            let back = round.back[0] * turned + round.back[1] * h.c5;
            // the first chip's other input follows what comes back, as long as its output can go
            let minus = (dry / v.r4 + ends[0] / fed + h.c4) / (1.0 / v.r4 + 1.0 / fed);
            h.c4 = 2.0 * g.c4 * (minus - ends[0]) - h.c4;
            h.c5 = 2.0 * g.c5 * back - h.c5;
            for (i, j) in h.stages.iter_mut().enumerate() {
                let plus = (g.stage * ends[i] - *j) * stage;
                *j = 2.0 * g.stage * (ends[i] - plus) - *j;
            }
            h.c12 = 2.0 * g.c12 * (last - turned) - h.c12;

            let wet = (-(turned / v.r26 + h.c13) / (1.0 / v.r26 + g.c13)).clamp(-RAIL, RAIL);
            h.c13 = -2.0 * g.c13 * wet - h.c13;
            let drives = wet - h.c14 / g.c14;
            *y = mix * (drives * to_mix + dry / v.r31 + h.c15);
            h.c14 = 2.0 * (drives - *y) * to_mix + h.c14;
            h.c15 = 2.0 * g.c15 * *y - h.c15;
        }
        out
    }
    pub(super) fn clear(&mut self) {
        self.held = Default::default();
    }
}

/// Amperes of the LED that lets the turned sound through while a foot switch is on: from ground to the lower supply, less what an LED takes.
pub(super) fn foot_amperes() -> f32 {
    let list = Parts::read(LIST);
    let (ohms, lamp) = (list.part("R30").number(), list.part("PM1-lamp"));
    let (is, slope) = (lamp.of_type("is"), lamp.of_type("slope") * crate::board::VT);
    let mut amperes: f64 = 5e-3;
    for _ in 0..20 { amperes = (15.0 - slope * (amperes / is).ln()) / ohms }
    amperes as f32
}
/// Siemens of that sensor once it is lit.
#[cfg(test)]
pub(super) fn lit() -> f64 {
    1.0 / Coupled::steady(foot_amperes()).ohms() as f64
}
