//! What sweeps the phaser: one op-amp that charges and empties a capacitor through the SPEED pot, and the resistors that take a fifth of that to the gates. Part by
//! part, as `ninety` plays it. `notes/phase-mx74.md` says where each value is from.
use super::{HALF_V, SUPPLY_V, circuit::SHUT};
use crate::circuit::{Circuit, GROUND};
use crate::parts::sharp_stops;
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

/// Between the pot's end and the chip, in the later version; what the older one has there more, which stops it at half the speed; and the pot, whose ohms fall as it is turned up.
const SERIES: f64 = 4.7e3;
pub(super) const OLDER_MORE: f64 = 10e3 - SERIES;
pub(super) const POT: f64 = 500e3;
const FARADS: f64 = 15e-6;
/// How low and how high the chip's output goes: it decides how far the capacitor swings.
const STOPS: (f64, f64) = (1.0, 8.0);
/// The trimmer, a quarter of a megohm between half the supply and ground. Where its wiper is was set as a builder does: at the slowest speed the lowest that the
/// gates go is `LEAST` volts above what shuts the transistors, as deep as the sweep goes without staying at its end.
const TRIMMER: f64 = 250e3;
const LEAST: f64 = 0.02;
/// The capacitor's lowest at the slowest speed, by `scripts/phase_circuit.py turns`; and with it the trimmer's volts, without load.
const LOWEST: f64 = 3.51;
/// From the wiper to the gates, with what the trimmer itself comes to near where it is set, and from the oscillator's capacitor.
pub(super) const TO_WIPER: f64 = 1e6 + 0.2436 * TRIMMER;
pub(super) const TO_SWEEP: f64 = 3.9e6;
pub(super) const GATE_FARADS: f64 = 47e-9;
pub(super) fn wiper(least: f64) -> f64 {
    let gate = HALF_V - SHUT + least;
    gate - (LOWEST - gate) * TO_WIPER / TO_SWEEP
}

/// Ohms of the pot, and turns a second with them: from the fastest to the slowest.
pub(in crate::fx) type Turns = [(f32, f32); 13];
/// How fast it turns with the pot at these ohms, as the test `how_fast_it_turns` prints it.
pub(super) const TURNS: Turns = [
   
    (0.0, 9.9815), (1000.0, 8.5555), (2000.0, 7.5008), (4000.0, 6.0354), (7000.0, 4.6875), (12000.0, 3.4309), (20000.0, 2.4123), (35000.0, 1.5568), (60000.0, 0.9820), (100e3, 0.6186), (180e3, 0.3561), (300e3, 0.2177), (500e3, 0.1318),
];
/// The other way round.
fn pot(turns: &Turns, hz: f32) -> f64 {
    let i = turns.iter().skip(1).position(|t| t.1 <= hz).unwrap_or(turns.len() - 2);
    let ((a, fast), (b, slow)) = (turns[i], turns[i + 1]);
    // nearly a straight line in what a turn takes
    let share = ((1.0 / hz - 1.0 / fast) / (1.0 / slow - 1.0 / fast)).clamp(0.0, 1.0) as f64;
    a as f64 + share * (b - a) as f64
}

/// The oscillator's chip, from its two inputs by a node of its own to its output: far slower than a real one, and still far quicker than what is round it. `stops`: how low and how high it goes.
pub(in crate::fx) fn chip(c: &mut Circuit, [plus, minus, inside, out]: [usize; 4], stops: (f64, f64), supply: usize) {
    const CHARGE: f64 = 30e-12;
    const HERTZ: f64 = 20e3;
    const SLEW: f64 = 0.5e6;
    c.capacitor(inside, GROUND, CHARGE);
    c.pair(plus, minus, &[(GROUND, inside, 1.0)], SLEW * CHARGE, SLEW / (std::f64::consts::TAU * HERTZ));
    sharp_stops(c, inside, stops, (supply, SUPPLY_V), SLEW * CHARGE);
    c.amplifier(inside, out, out);
}

fn circuit() -> (Circuit, [In; 3], [Out; 2], Which) {
    let mut c = Circuit::default();
    let [supply, half, wiper] = std::array::from_fn(|_| c.source());
    let [out, charged, minus, plus, inside, gate] = std::array::from_fn(|_| c.node());
    let speed = c.swept(out, charged, SERIES + POT);
    c.capacitor(charged, GROUND, FARADS);
    c.resistor(charged, minus, 150e3);
    c.capacitor(minus, out, 10e-9);
    c.resistor(out, plus, 470e3);
    c.resistor(plus, half, 150e3);
    chip(&mut c, [plus, minus, inside, out], STOPS, supply);
    c.resistor(charged, gate, TO_SWEEP);
    c.resistor(wiper, gate, TO_WIPER);
    c.capacitor(gate, half, GATE_FARADS);
    (c, [In::Volts(supply), In::Volts(half), In::Volts(wiper)], [Out::Volts(charged, GROUND), Out::Volts(gate, half)], speed)
}
fn given() -> [f64; 3] {
    [SUPPLY_V, HALF_V, wiper(LEAST)]
}
/// With the pot at its slowest end.
#[cfg(test)]
pub(super) fn netlist() -> String {
    let (c, inputs, outputs, _) = circuit();
    c.netlist(&inputs, &outputs, &given())
}

/// What an oscillator of this kind is made of: its circuit, whose outputs are the capacitor's volts and the gates' above half the supply, the volts of its inputs, of which the last is the
/// trimmer's wiper, and the resistor that the speed changes, with the ohms it has besides the pot's.
pub(in crate::fx) struct Made {
    pub(in crate::fx) circuit: (Circuit, [In; 3], [Out; 2], Which),
    pub(in crate::fx) given: [f64; 3],
    pub(in crate::fx) series: f64,
    pub(in crate::fx) turns: &'static Turns,
}

pub(in crate::fx) struct Oscillator {
    steps: Steps<1>,
    speed: Which,
    series: f64,
    turns: &'static Turns,
    wiper: f64,
}
impl Oscillator {
    /// Turning, as it has been for a while.
    pub(super) fn new(rate: f64, hz: f32) -> Self {
        Self::of(Made { circuit: circuit(), given: given(), series: SERIES, turns: &TURNS }, rate, hz)
    }
    /// Another pedal's.
    pub(in crate::fx) fn of(made: Made, rate: f64, hz: f32) -> Self {
        let (c, inputs, outputs, speed) = made.circuit;
        let mut steps = Steps::new(&c, &inputs, &outputs, rate).expect("every node has a way through fixed parts");
        for (i, x) in made.given.into_iter().enumerate() { steps.input(i, 0, x) }
        let mut it = Self { steps, speed, series: made.series, turns: made.turns, wiper: made.given[2] };
        // the slowest setting would take half a minute to get going from an empty capacitor
        for _ in 0..(2.0 * rate) as usize { it.step_at(0.0); }
        for _ in 0..(1.5 * rate) as usize { it.step(hz, 1.0); }
        it
    }
    /// The capacitor's volts, and the gates' above half the supply, one step on. `block`: 0 for the older version, which is no faster than its resistor lets it, 1 for the later. Only what
    /// charges the capacitor changes with either, so it goes on from where it is.
    pub(in crate::fx) fn step(&mut self, hz: f32, block: f32) -> [f64; 2] {
        self.step_at(pot(self.turns, hz).max(OLDER_MORE * (1.0 - block as f64)))
    }
    /// With so many ohms of the pot, in the later version.
    pub(in crate::fx) fn step_at(&mut self, ohms: f64) -> [f64; 2] {
        self.steps.size(self.speed, 0, 1.0 / (self.series + ohms));
        self.steps.process();
        [self.steps.output(0)[0], self.steps.output(1)[0]]
    }
    pub(super) fn wiper(&self) -> f64 {
        self.wiper
    }
    /// As `from` is, without taking memory.
    pub(super) fn take_over(&mut self, from: &Self) {
        self.steps.take_over(&from.steps);
    }
}
