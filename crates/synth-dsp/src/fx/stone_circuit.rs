//! The sound path of `stone`, part by part: an amplifier of two transistors, four stages that each turn the phase by a chip's gain, a mixer of two resistors, and the way back
//! that COLOR opens. `notes/phase-eh74.md` says where each value is from.
use crate::circuit::{Circuit, GROUND};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;
use crate::transconductance::{Ca3094, PER_BIAS};

#[path = "stone_written.rs"]
mod written;

/// A battery of 9 V behind 47 ohms, with the 3 mA that it gives.
const SUPPLY_V: f64 = 8.85;
/// Saturation current, gain and gain the wrong way round of a 2N5088 and a 2N5087.
const FIRST: (f64, f64) = (1e-14, 400.0);
const SECOND: (f64, f64, f64) = (6e-15, 200.0, 4.0);
const FARADS: f64 = 6.8e-9;
/// What the feedback's switch has between its contacts as it goes over: as many ohms as what is round it at the middle, and a wire or nothing at the ends.
const OVER: f64 = 50e3;
/// What follows the pedal: our assumption.
const NEXT: f64 = 1e6;

struct Moving { chips: [Which; 4], color: [Which; 2] }

fn sound_path() -> (Circuit, [In; 2], [Out; 1], Moving) {
    let mut c = Circuit::default();
    let (input, supply) = (c.source(), c.source());
    let [half, a, back] = std::array::from_fn(|_| c.node());
    c.resistor(supply, half, 15e3);
    c.resistor(half, GROUND, 10e3);
    c.capacitor(half, GROUND, 33e-6);

    c.resistor(input, a, 100e3);
    c.resistor(a, back, 270e3);
    let color = [c.swept(a, back, OVER), c.swept(back, GROUND, OVER)];
    let [base, collector, emitter, dry] = std::array::from_fn(|_| c.node());
    c.capacitor(a, base, 6.8e-9);
    c.resistor(base, half, 470e3);
    c.resistor(supply, collector, 10e3);
    c.npn_follower(base, collector, emitter, FIRST.0, FIRST.1);
    c.pnp(collector, dry, supply, SECOND.0, SECOND.1, SECOND.2);
    c.resistor(dry, emitter, 4.7e3);
    c.resistor(emitter, GROUND, 4.7e3);

    // each stage lets high pitches past its chip by the capacitor, and gives low ones turned over
    let first = c.node();
    c.capacitor(dry, first, 10e-6);
    let mut at = first;
    let chips = std::array::from_fn(|i| {
        let [minus, held, out] = std::array::from_fn(|_| c.node());
        c.capacitor(at, held, FARADS);
        c.resistor(at, minus, if i == 0 { 30e3 } else { 27e3 });
        c.resistor(minus, half, 1e3);
        c.resistor(minus, out, 27e3);
        c.resistor(out, GROUND, 10e3);
        at = out;
        c.ca3094(Ca3094 { plus: half, minus, held, out, supply: (supply, SUPPLY_V) })
    });

    let [divided, far, mix, out] = std::array::from_fn(|_| c.node());
    c.resistor(at, divided, 3.3e3);
    c.resistor(divided, GROUND, 4.7e3);
    c.resistor(divided, far, 27e3);
    c.capacitor(far, back, 6.8e-9);
    c.resistor(at, mix, 27e3);
    c.resistor(dry, mix, 30e3);
    c.capacitor(mix, out, 100e-9);
    c.resistor(out, GROUND, 470e3);
    c.resistor(out, GROUND, NEXT);
    (c, [input, supply].map(In::Volts), [Out::Volts(out, GROUND)], Moving { chips, color })
}
const GIVEN: [f64; 2] = [0.0, SUPPLY_V];
/// Siemens of the switch's two contacts, from COLOR off at 0 to on at 1.
fn contacts(color: f64) -> [f64; 2] {
    let on = (color / (1.0 - color).max(1e-9)).clamp(1e-6, 1e6);
    [on / OVER, 1.0 / (on * OVER)]
}

/// Left and right through one such circuit each, swept by one current.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    moving: Moving,
}
impl Path {
    /// `amperes`: for all four chips together. It begins at rest with them, and goes back there when it is cleared.
    pub(super) fn new(amperes: f64, color: f64, sample_rate: f64) -> Self {
        let (mut c, inputs, outputs, moving) = sound_path();
        for which in moving.chips { c.resize(which, 0.25 * PER_BIAS * amperes) }
        let steps = Steps::at_rest(Some(written::WRITTEN), &c, &inputs, &outputs, sample_rate, &GIVEN).expect("every node has a way through fixed parts");
        let mut it = Self { steps, moving };
        it.color(color);
        it.sweep(amperes);
        it
    }
    pub(super) fn color(&mut self, color: f64) {
        for (which, size) in self.moving.color.into_iter().zip(contacts(color)) { for l in 0..2 { self.steps.size(which, l, size) } }
    }
    /// Amperes for the four chips' bias pins together.
    #[inline]
    pub(super) fn sweep(&mut self, amperes: f64) {
        for which in self.moving.chips { for l in 0..2 { self.steps.size(which, l, 0.25 * PER_BIAS * amperes) } }
    }
    /// Volts at the jack, left and right; and what comes out.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() { self.steps.input(0, l, x) }
        self.steps.process();
        self.steps.output(0)
    }
    pub(super) fn clear(&mut self) {
        self.steps.reset();
    }
    #[cfg(test)]
    pub(super) fn netlist(amperes: f64, color: f64) -> String {
        let (mut c, inputs, outputs, moving) = sound_path();
        for which in moving.chips { c.resize(which, 0.25 * PER_BIAS * amperes) }
        for (which, size) in moving.color.into_iter().zip(contacts(color)) { c.resize(which, size) }
        c.netlist(&inputs, &outputs, &GIVEN)
    }
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
