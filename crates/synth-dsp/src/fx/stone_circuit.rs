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

/// Volts of the nine capacitors, in the order in which `sound_path` adds them, where the circuit rests with so many amperes for the four chips: from `PLACES[0]` to `PLACES[1]`, each the same
/// factor above the one before. COLOR makes no difference, as no steady current flows there.
pub(super) const RESTED: [[f64; 9]; 17] = [
    [3.522554, -3.442399, 1.870694, -0.636953, -0.665641, -0.637172, -0.667439, 2.058670, 4.398718],
    [3.525759, -3.445597, 1.873746, -0.639802, -0.662916, -0.639943, -0.668256, 2.062676, 4.405320],
    [3.528342, -3.448174, 1.876206, -0.642099, -0.660712, -0.642191, -0.668901, 2.065902, 4.410639],
    [3.530423, -3.450250, 1.878188, -0.643950, -0.658932, -0.644010, -0.669412, 2.068498, 4.414921],
    [3.532098, -3.451922, 1.879783, -0.645442, -0.657495, -0.645480, -0.669818, 2.070587, 4.418367],
    [3.533446, -3.453267, 1.881067, -0.646642, -0.656337, -0.646667, -0.670141, 2.072267, 4.421139],
    [3.534531, -3.454349, 1.882100, -0.647607, -0.655404, -0.647624, -0.670399, 2.073617, 4.423368],
    [3.535403, -3.455219, 1.882930, -0.648384, -0.654653, -0.648395, -0.670605, 2.074703, 4.425161],
    [3.536104, -3.455918, 1.883598, -0.649009, -0.654049, -0.649015, -0.670769, 2.075576, 4.426601],
    [3.536667, -3.456480, 1.884134, -0.649511, -0.653563, -0.649515, -0.670901, 2.076277, 4.427760],
    [3.537120, -3.456932, 1.884566, -0.649914, -0.653172, -0.649917, -0.671006, 2.076841, 4.428690],
    [3.537484, -3.457295, 1.884912, -0.650238, -0.652858, -0.650240, -0.671090, 2.077293, 4.429438],
    [3.537777, -3.457587, 1.885191, -0.650499, -0.652605, -0.650500, -0.671158, 2.077657, 4.430039],
    [3.538012, -3.457822, 1.885414, -0.650708, -0.652402, -0.650709, -0.671212, 2.077949, 4.430522],
    [3.538201, -3.458010, 1.885594, -0.650877, -0.652239, -0.650877, -0.671256, 2.078184, 4.430909],
    [3.538352, -3.458161, 1.885739, -0.651012, -0.652108, -0.651012, -0.671291, 2.078373, 4.431221],
    [3.538474, -3.458283, 1.885855, -0.651120, -0.652002, -0.651121, -0.671319, 2.078524, 4.431471],
];
pub(super) const PLACES: [f64; 2] = [30e-6, 1e-3];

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
    for (i, which) in color.into_iter().enumerate() { c.goes(which, [0.0, 1.0].map(|at| contacts(at)[i])) }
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
        let chip = c.ca3094(Ca3094 { plus: half, minus, held, out, supply: (supply, SUPPLY_V) });
        c.goes(chip, PLACES.map(|amperes| 0.25 * PER_BIAS * amperes));
        chip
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
    /// After a silence in which only the sweep went on: the capacitors as they rest with these amperes. The output's too, so that it goes on from nothing.
    pub(super) fn rested(&mut self, amperes: f64) {
        let last = RESTED.len() - 1;
        let at = ((amperes / PLACES[0]).ln() / (PLACES[1] / PLACES[0]).ln() * last as f64).clamp(0.0, last as f64);
        let below = (at as usize).min(last - 1);
        for (i, (a, b)) in RESTED[below].iter().zip(RESTED[below + 1]).enumerate() {
            for l in 0..2 { self.steps.charge(i, l, a + (b - a) * (at - below as f64)) }
        }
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
