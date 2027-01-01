//! The phaser's sound path, part by part, as `ninety` plays it: a follower, four stages that each turn the phase by a transistor's resistance, and a mixer of one
//! transistor. `notes/phase-mx74.md` says where each value is from.
use super::{HALF_V, LOAD_A, SUPPLY_V, ZENER_OHMS};
use crate::circuit::{Circuit, GROUND};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

#[path = "ninety_written.rs"]
mod written;

/// The four 2N5952s: amperes for a volt squared, and the volts that shut them. Of one that was measured in a clone (see the note), within 0.6 V of its source.
pub(in crate::fx) const BETA: f64 = 1.21e-3;
pub(in crate::fx) const SHUT: f64 = 2.18;
/// How low and how high the first chip's output goes: 1 V short of its supplies.
const STOPS: (f64, f64) = (1.0, 8.0);
/// The mixer's 2N4125.
const MIXER: (f64, f64, f64) = (1e-14, 100.0, 4.0);
/// What turns in each stage besides the transistor, in farads; and beside it a resistor whose ohms are the first of each version's two. The second goes from the last
/// stage back to the second one, and the older version has none.
const FARADS: f64 = 47e-9;
const SCRIPT: (f64, f64) = (22e3, 1e12);
const BLOCK: (f64, f64) = (24e3, 24e3);

struct Moving { stages: [Which; 4], back: Which }

fn sound_path(shuts: [f64; 4], beta: f64) -> (Circuit, [In; 5], [Out; 1], Moving) {
    let mut c = Circuit::default();
    let [input, supply, zener, wiper, sweep] = std::array::from_fn(|_| c.source());
    // half the supply, as firm as its zener is with half a milliampere through it
    let half = c.node();
    c.resistor(supply, half, 10e3);
    c.resistor(zener, half, ZENER_OHMS);
    c.capacitor(half, GROUND, 10e-6);
    // the four gates, between the trimmer and the oscillator's capacitor
    let gate = c.node();
    c.resistor(wiper, gate, super::oscillator::TO_WIPER);
    c.resistor(sweep, gate, super::oscillator::TO_SWEEP);
    c.capacitor(gate, half, super::oscillator::GATE_FARADS);

    let [a, b, held, first] = std::array::from_fn(|_| c.node());
    c.resistor(input, a, 10e3);
    c.capacitor(a, b, 10e-9);
    c.resistor(b, half, 470e3);
    // a chip that amplifies once and stops short of its supplies: what `held` takes is not taken from `b`
    let copy = c.node();
    c.amplifier(b, copy, copy);
    c.resistor(copy, held, 10e3);
    c.limited_between(held, STOPS.0, STOPS.1, (supply, SUPPLY_V), 1e-4);
    c.amplifier(held, first, first);

    // each stage gives twice what is at its transistor, less what comes in
    let mut at = first;
    let mut minus = [0; 4];
    let stages = std::array::from_fn(|i| {
        let [m, p, out] = std::array::from_fn(|_| c.node());
        c.resistor(at, m, 10e3);
        c.resistor(m, out, 10e3);
        c.capacitor(at, p, FARADS);
        let beside = c.swept(p, half, SCRIPT.0);
        c.goes(beside, [1.0 / SCRIPT.0, 1.0 / BLOCK.0]);
        c.n_channel(gate, p, half, beta * shuts[i] * shuts[i], shuts[i]);
        c.amplifier(p, m, out);
        (at, minus[i]) = (out, m);
        beside
    });
    let back = c.swept(at, minus[1], SCRIPT.1);
    c.goes(back, [1.0 / SCRIPT.1, 1.0 / BLOCK.1]);

    let [base, collector, last] = std::array::from_fn(|_| c.node());
    c.resistor(at, base, 150e3);
    c.resistor(first, base, 150e3);
    c.resistor(base, collector, 150e3);
    c.pnp(base, collector, half, MIXER.0, MIXER.1, MIXER.2);
    c.resistor(collector, GROUND, 56e3);
    c.capacitor(collector, last, 47e-9);
    c.resistor(last, GROUND, 150e3);
    (c, [input, supply, zener, wiper, sweep].map(In::Volts), [Out::Volts(last, GROUND)], Moving { stages, back })
}
/// Volts of the wiper and of the oscillator's capacitor that hold the gates `above` what shuts the transistors.
#[cfg(test)]
fn holding(above: f64) -> [f64; 2] {
    [HALF_V + above - SHUT; 2]
}
fn given([wiper, sweep]: [f64; 2]) -> [f64; 5] {
    [0.0, SUPPLY_V, HALF_V - ((SUPPLY_V - HALF_V) / 10e3 - LOAD_A) * ZENER_OHMS, wiper, sweep]
}

/// Left and right through one such circuit each, swept by one oscillator.
pub(in crate::fx) struct Path {
    pub(in crate::fx) steps: Steps<2>,
    /// What the switch moves, if there is one.
    moving: Option<Moving>,
    /// Which of its capacitors hold the gates' volts above half the supply, and which way round.
    gates: &'static [(usize, f64)],
}
impl Path {
    /// Another pedal's sound path without a switch, whose inputs are in the same order: the sound, the supply, the zener diode, the trimmer's wiper and the oscillator's capacitor.
    pub(in crate::fx) fn of(steps: Steps<2>, gates: &'static [(usize, f64)]) -> Self {
        Self { steps, moving: None, gates }
    }
    /// `sweep`: the volts it starts at, as for `Path::sweep`.
    pub(super) fn new(sweep: [f64; 2], sample_rate: f64) -> Self {
        Self::with([SHUT; 4], BETA, sweep, sample_rate)
    }
    /// The gates held `above` what shuts the transistors.
    #[cfg(test)]
    pub(super) fn held(shut: f64, beta: f64, above: f64, sample_rate: f64) -> Self {
        // the volts are for the usual transistors
        Self::with([shut; 4], beta, holding(above + SHUT - shut), sample_rate)
    }
    fn with(shuts: [f64; 4], beta: f64, sweep: [f64; 2], sample_rate: f64) -> Self {
        let (c, inputs, outputs, moving) = sound_path(shuts, beta);
        let mut steps = Steps::at_rest(Some(written::WRITTEN), &c, &inputs, &outputs, sample_rate, &given(sweep)).expect("every node has a way through fixed parts");
        steps.opens_at(1e-7);
        Self { steps, moving: Some(moving), gates: &[(1, 1.0)] }
    }
    /// 0 for the older version, 1 for the later, and between them only as the switch goes over.
    pub(super) fn version(&mut self, block: f64) {
        let Some(moving) = &self.moving else { return };
        let siemens = |old: f64, new: f64| (1.0 - block) / old + block / new;
        for l in 0..2 {
            for which in moving.stages { self.steps.size(which, l, siemens(SCRIPT.0, BLOCK.0)) }
            self.steps.size(moving.back, l, siemens(SCRIPT.1, BLOCK.1));
        }
    }
    /// Volts of the trimmer's wiper and of the oscillator's capacitor.
    #[inline]
    pub(super) fn sweep(&mut self, wiper: f64, sweep: f64) {
        for l in 0..2 {
            self.steps.input(3, l, wiper);
            self.steps.input(4, l, sweep);
        }
    }
    /// The gates are so far above half the supply after a silence in which only the oscillator went on. Nothing else in the path depends on where they are while it is silent.
    pub(super) fn gates(&mut self, volts: f64) {
        for l in 0..2 { for &(i, sign) in self.gates { self.steps.charge(i, l, sign * volts) } }
    }
    /// Volts at the jack, left and right; and what comes out.
    #[inline]
    pub(in crate::fx) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() { self.steps.input(0, l, x) }
        self.steps.process();
        self.steps.output(0)
    }
    pub(super) fn clear(&mut self) {
        self.steps.reset();
    }
    #[cfg(test)]
    pub(super) fn netlist(above: f64, block: bool) -> String {
        let (mut c, inputs, outputs, moving) = sound_path([SHUT; 4], BETA);
        let (stage, back) = if block { BLOCK } else { SCRIPT };
        for which in moving.stages { c.resize(which, 1.0 / stage) }
        c.resize(moving.back, 1.0 / back);
        c.netlist(&inputs, &outputs, &given(holding(above)))
    }
    #[cfg(test)]
    pub(in crate::fx) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
    #[cfg(test)]
    pub(in crate::fx) fn count(&self) -> [usize; 4] {
        self.steps.count()
    }
}
