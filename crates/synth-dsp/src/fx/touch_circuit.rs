//! The parts of the envelope filter, as `touch` plays them: the sound path in the solver, and what turns the sound into light on its two sensors.
//! `notes/filter-mu72.md` says where each value is from.
use crate::circuit::{Circuit, GROUND};
use crate::follower::{self, Diode, Follower};
use crate::lamp::{Cell, Sensor};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;
use std::f64::consts::{PI, TAU};

#[path = "touch_written.rs"]
mod written;

/// Half a 4558 on 9 V either way: how often a second it could go round at a gain of one, volts a second, and where it stops.
const CHIP: (f64, f64, f64) = (3e6, 1e6, 8.0);
/// Amperes of the pair in each.
const CHARGES: f64 = CHIP.1 * Circuit::INSIDE;
/// Each integrator: its capacitor, the one that LOW adds, and the resistor beside its light sensor.
const FARADS: f64 = 1.8e-9;
const MORE_FARADS: f64 = 2.2e-9;
const BESIDE: f64 = 220e3;
/// The switch that adds a capacitor, in siemens.
const SHUT: f64 = 1.0 / 10.0;
const OPEN: f64 = 1e-10;
/// What stands before the first chip beside GAIN, its capacitor, and the resistor from its output back.
const FIRST: (f64, f64, f64) = (3.3e3, 4.7e-6, 120e3);
/// The GAIN and PEAK pots.
pub(super) const POTS: [f32; 2] = [1e6, 150e3];

struct Moved {
    gain: Which,
    peak: Which,
    range: [Which; 2],
    cells: [Which; 2],
    chips: [Which; 3],
}
fn sound_path() -> (Circuit, [In; 1], [Out; 4], Moved) {
    let mut c = Circuit::default();
    let (hertz, slew, rail) = CHIP;
    let input = c.source();

    // the first chip turns the sound round and amplifies it, by the pot from an eighth to 36 times
    let [turned, held, minus, plus, first] = std::array::from_fn(|_| c.node());
    let gain = c.swept(input, turned, 100e3);
    c.resistor(turned, held, FIRST.0);
    c.capacitor(held, minus, FIRST.1);
    c.resistor(minus, first, FIRST.2);
    c.capacitor(minus, first, 10e-12);
    c.resistor(plus, GROUND, 120e3);
    c.capacitor(plus, GROUND, 100e-9);
    c.op_amp(plus, minus, first, hertz, slew, rail);

    // the second adds: the sound, less what is low, and less as much of the band as the PEAK pot lets back
    let [adds, less, pot, high, band, low] = std::array::from_fn(|_| c.node());
    c.resistor(first, adds, 4.7e3);
    c.resistor(band, pot, 12e3);
    let peak = c.swept(pot, adds, 15e3);
    c.resistor(high, less, 22e3);
    c.resistor(low, less, 22e3);
    let adder = c.op_amp(adds, less, high, hertz, slew, rail);

    // and two that each charge a capacitor through a light sensor
    let mut integrator = |from, to| {
        let [minus, more] = std::array::from_fn(|_| c.node());
        c.resistor(from, minus, BESIDE);
        let cell = c.swept(from, minus, 13e3);
        c.capacitor(minus, to, FARADS);
        let range = c.swept(minus, more, 1.0 / SHUT);
        c.capacitor(more, to, MORE_FARADS);
        let pair = c.op_amp(GROUND, minus, to, hertz, slew, rail);
        (cell, range, pair)
    };
    let (one, two) = (integrator(high, band), integrator(band, low));
    let outputs = [high, band, low, first].map(|n| Out::Volts(n, GROUND));
    let chips = [adder, one.2, two.2];
    for which in chips { c.goes(which, [CHARGES, FASTEST * CHARGES]) }
    (c, [In::Volts(input)], outputs, Moved { gain, peak, range: [one.1, two.1], cells: [one.0, two.0], chips })
}
const GIVEN: [f64; 1] = [0.0];

/// Ours, not the circuit's. After something loud a 4558 can't keep up with a high and narrow peak, and the filter goes on howling by itself as loud as the chips go: in ngspice with PEAK full
/// from 22 kHz up, at 20.5 kHz. Solved at the ends of steps as long as ours, the same begins at 15.5 kHz and lands at 11 to 19 kHz, where it can be heard. So from the first of these hertz
/// up the filter's three chips get faster, by their own speed again for each time the second, up to `FASTEST`.
/// Twice as fast isn't enough above 23 kHz, and at four times the solver misses a few samples of the wildest noise.
const QUICKENS: [f64; 2] = [14e3, 3e3];
const FASTEST: f64 = 3.0;
fn quicker(hertz: f64) -> f64 {
    (1.0 + (hertz - QUICKENS[0]) / QUICKENS[1]).clamp(1.0, FASTEST)
}

/// `light` asks for no higher a peak than this, with RANGE at HIGH. The lamp gets it to 32 at most, where nobody hears it, and at 44.1 kHz asking for all that this takes would make HP
/// 11 dB too soft.
const HIGHEST: f64 = 36e3;

/// Where the filter's peak is with so many siemens in each sensor.
pub(super) fn peak_hz(cell: f64, low: bool) -> f64 {
    (cell + 1.0 / BESIDE) / (TAU * if low { FARADS + MORE_FARADS } else { FARADS })
}

/// Left and right through one such circuit each, with the same knobs and the same light.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    moved: Moved,
    rate: f64,
}
impl Path {
    pub(super) fn new(sample_rate: f64) -> Self {
        let (c, inputs, outputs, moved) = sound_path();
        // nothing that moves changes a voltage at rest: they are all 0
        let steps = Steps::at_rest(Some(written::WRITTEN), &c, &inputs, &outputs, sample_rate, &GIVEN).expect("every node has a way through fixed parts");
        let mut p = Self { steps, moved, rate: sample_rate };
        p.range(0.0);
        p
    }
    /// Ohms left of the pots GAIN and PEAK.
    #[inline]
    pub(super) fn pots(&mut self, [gain, peak]: [f64; 2]) {
        for (which, x) in [(self.moved.gain, gain), (self.moved.peak, peak)] { for l in 0..2 { self.steps.size(which, l, 1.0 / x.max(1.0)) } }
    }
    /// 0 for HIGH, 1 for LOW: the switch takes a few milliseconds, or what the capacitors hold would click.
    #[inline]
    pub(super) fn range(&mut self, low: f64) {
        let x = if low <= 0.0 { OPEN } else { OPEN * (SHUT / OPEN).powf(low) };
        for which in self.moved.range { for l in 0..2 { self.steps.size(which, l, x) } }
    }
    /// Siemens of each sensor. Steps of this length would leave the peak a little low, so it gets as much more as that takes, up to `HIGHEST`: at 44.1 kHz it then stays
    /// at 25 kHz.
    #[inline]
    pub(super) fn light(&mut self, siemens: f64, low: bool) {
        let hertz = peak_hz(siemens, low);
        let turn = (PI * hertz / self.rate).min(1.2);
        // tan(x) / x, to 0.1 % up to 0.8
        let q = turn * turn;
        let more = 1.0 + q * (1.0 / 3.0 + q * (2.0 / 15.0 + q * (17.0 / 315.0 + q * 0.035)));
        let x = ((siemens + 1.0 / BESIDE) * more).min(TAU * HIGHEST * FARADS) - 1.0 / BESIDE;
        for which in self.moved.cells { for l in 0..2 { self.steps.size(which, l, x) } }
        for which in self.moved.chips { for l in 0..2 { self.steps.size(which, l, CHARGES * quicker(hertz)) } }
    }
    /// Volts at the jack, left and right; what comes out high, in the band and low, and what the first chip gives.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [[f64; 2]; 4] {
        for (l, x) in volts.into_iter().enumerate() { self.steps.input(0, l, x) }
        self.steps.process();
        std::array::from_fn(|i| self.steps.output(i))
    }
    pub(super) fn clear(&mut self) {
        self.steps.reset();
    }
    #[cfg(test)]
    pub(super) fn netlist() -> String {
        let (c, inputs, outputs, _) = sound_path();
        c.netlist(&inputs, &outputs, &GIVEN)
    }
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}

const RAIL_V: f32 = CHIP.2 as f32;
const BATTERY_V: f32 = 9.0;
/// 1N914, as in the other pedals. Nothing but a resistor to the lower battery empties the capacitor, so there is no leak to ground: that is a load.
const FOLLOWER: follower::Parts = follower::Parts {
    back: 1e6, into: 330.0, farads: 4.7e-6, leak: 1e12, rail: RAIL_V, output: 0.0, diode: Diode(2.52e-9, 1.752 * 0.02585), hertz: CHIP.0 as f32, slew: CHIP.1 as f32,
};
const PULLS: f32 = 47e3;
/// What the first chip drives the envelope through: always, and beside it in DOWN; and the capacitor before them.
const INTO: [f32; 2] = [22e3, 12e3];
const BEFORE: f32 = 2.2e-6;
/// What DOWN starts from: twice what 180 k and 120 k leave of the battery.
const DOWN_V: f32 = 2.0 * BATTERY_V * 120.0 / 300.0;
/// The lamp, red and of its time: 1.8 V at 10 mA. Amperes that it leaks, and volts for each factor e.
const LAMP: Diode = Diode(7.6e-18, 2.0 * 0.02585);
/// The resistors round the chip that drives it, from the envelope and back from the lamp.
const ROUND: f32 = 120e3;
/// A Hamamatsu P873-13: what its data sheet's curve comes to, in kiloohms by milliamperes. The law of how it gets there is that of `lamp`. How fast is ours: the middle of what its data
/// sheet and its maker's catalogue leave open, and when it gets darker so many times as fast.
const CELL: (f32, f32, f32) = (20.5, 1.1, 1.3);
const FORGETS: Cell = Cell { gain: 0.35, loss: 0.35, dark: 0.1, least: 0.0 };
const DARKER: f32 = 1.3 / 0.35;

/// Siemens of a sensor after long in the light of so many amperes.
pub(super) fn lit(amperes: f32) -> f32 {
    1e-3 / (CELL.0 * (amperes * 1e3).max(1e-6).powf(-CELL.1) + CELL.2)
}

/// The first chip by itself, for the lamp while the effect is off. It holds its input at ground until its output is at the rail; that it takes time matters to no envelope.
#[derive(Clone, Copy)]
pub(super) struct First {
    /// On its capacitor, left and right.
    held: [f32; 2],
    /// Of a sample, by the capacitor.
    step: f32,
}
impl First {
    pub(super) fn new(sample_rate: f32) -> Self {
        Self { held: [0.0; 2], step: 1.0 / (sample_rate * FIRST.1 as f32) }
    }
    /// Volts at the jack and ohms of GAIN; what it gives.
    #[inline]
    pub(super) fn next(&mut self, volts: [f32; 2], gain: f32) -> [f32; 2] {
        let (before, back) = (gain + FIRST.0 as f32, FIRST.2 as f32);
        std::array::from_fn(|l| {
            let over = volts[l] - self.held[l];
            let y = (-over * back / before).clamp(-RAIL_V, RAIL_V);
            self.held[l] += self.step * (over - y) / (before + back);
            y
        })
    }
    pub(super) fn clear(&mut self) {
        self.held = [0.0; 2];
    }
}

/// The envelope follower, what drives the lamp, and a sensor. Both sensors are taken to be alike.
#[derive(Clone)]
pub(super) struct Mover {
    follower: Follower,
    sensor: Sensor,
    seconds: f32,
    /// On the capacitor before the follower.
    held: f32,
    amperes: f32,
    /// What the envelope gives to the two resistors round the lamp's chip, which the lamp then doesn't get.
    past: f32,
}
impl Mover {
    pub(super) fn new(sample_rate: f32) -> Self {
        let mut follower = Follower::new(FOLLOWER);
        follower.clear(Self::empty(false));
        Self { follower, sensor: Sensor::steady(FORGETS, 0.0), seconds: 1.0 / sample_rate, held: 0.0, amperes: 0.0, past: 0.0 }
    }
    /// Where the envelope rests: the lower battery pulls a little out of the diode, so just below ground, where the lamp is dark in UP.
    fn empty(down: bool) -> f32 {
        let (pulls, lamp) = (1.0 / PULLS, if down { 1.0 / ROUND } else { 0.0 });
        (lamp * 0.5 * DOWN_V - pulls * BATTERY_V) / (1.0 / FOLLOWER.into + pulls + lamp)
    }
    /// One step. `sound`: volts out of the first chip. `down`: whether loud playing darkens. `ohms`: between the lamp and ground. Gives a sensor's siemens.
    #[inline]
    pub(super) fn next(&mut self, sound: f32, down: bool, ohms: f32) -> f32 {
        let into = if down { 1.0 / (1.0 / INTO[0] + 1.0 / INTO[1]) } else { INTO[0] };
        let volts = sound - self.held;
        let v = self.follower.next(volts, into, (self.follower.volts() + BATTERY_V) / PULLS + self.past, self.seconds);
        self.held += self.seconds / BEFORE * self.follower.takes(volts, into);
        // the chip holds the resistor at this, as far as it can with the lamp in between
        let wants = if down { DOWN_V - v } else { v };
        let gets = wants.min(RAIL_V - LAMP.volts(self.amperes));
        // the envelope and the lamp are joined by both resistors round the chip, and nothing goes into the chip
        self.past = (v - gets) / (2.0 * ROUND);
        self.amperes = gets / ohms - self.past;
        if self.amperes <= 0.0 { (self.amperes, self.past) = (0.0, v / (2.0 * ROUND + ohms)) }
        let faster = if 1e6 * lit(self.amperes) < 1e6 / self.sensor.ohms() - FORGETS.dark { DARKER } else { 1.0 };
        self.sensor.step(Self::light(self.amperes), faster * self.seconds);
        1.0 / self.sensor.ohms()
    }
    /// What comes from the first chip stands so many volts higher from now on, and the envelope is to hear nothing of it.
    pub(super) fn shift(&mut self, volts: f32) {
        self.held += volts;
    }
    fn light(amperes: f32) -> f32 {
        Sensor::light_for(1e6 * lit(amperes))
    }
    /// Whether the light is what it is after long silence, within a semitone of the filter's peak.
    pub(super) fn rests(&self, down: bool, ohms: f32) -> bool {
        let empty = Self::empty(down);
        let gets = (DOWN_V - empty).min(RAIL_V - LAMP.volts(self.amperes));
        let amperes = if down { gets / ohms - (empty - gets) / (2.0 * ROUND) } else { 0.0 };
        let goes = if amperes > 0.0 { lit(amperes) } else { 0.0 } + 1e-6 * FORGETS.dark;
        let beside = 1.0 / BESIDE as f32;
        (self.follower.volts() - empty).abs() < 3e-3 && ((1.0 / self.sensor.ohms() + beside) / (goes + beside) - 1.0).abs() < 0.06
    }
    /// As after long silence.
    pub(super) fn clear(&mut self, down: bool, ohms: f32) {
        *self = Self::new(1.0 / self.seconds);
        self.follower.clear(Self::empty(down));
        for _ in 0..40 { self.next(0.0, down, ohms); }
        self.sensor = Sensor::steady(FORGETS, Self::light(self.amperes));
    }
}
#[cfg(test)]
impl Mover {
    /// Of the envelope; milliamperes in the lamp; kiloohms of a sensor.
    pub(super) fn shows(&self) -> [f32; 3] {
        [self.follower.volts(), self.amperes * 1e3, self.sensor.ohms() * 1e-3]
    }
    pub(super) fn siemens(&self) -> f32 {
        1.0 / self.sensor.ohms()
    }
}
