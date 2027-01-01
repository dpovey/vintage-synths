//! The circuits of `fortyfive`, part by part: an amplifier of 1.5 times, two stages that each turn the phase by a transistor's resistance, and two resistors that mix; and what sweeps them, one
//! op-amp that charges and empties a capacitor through the SPEED pot. `notes/phase-mx75.md` says where each value is from.
use super::ninety::{SUPPLY_V, circuit::{Path, SHUT}, oscillator::{Made, Oscillator, Turns, chip}};
use crate::circuit::{Circuit, GROUND};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

#[path = "fortyfive_written.rs"]
mod written;

/// What the 2N5952s conduct, amperes for a volt squared, as fitted to recordings of one real pedal by `scripts/phase45_recording.py`: `ninety`'s come from another's.
pub(super) const BETA: f64 = 0.41e-3;
/// Half the supply, as a builder measured it, and how much its zener diode gives way.
const HALF_V: f64 = 4.0;
const ZENER_OHMS: f64 = 388.0;
/// How low and how high a TL072 goes on 9 V with 10 k on it, by a figure in its data sheet.
const STOPS: (f64, f64) = (1.0, 8.0);

/// From the oscillator's capacitor to the gates; from the trimmer's wiper, with what the trimmer itself comes to near where it is set; and what holds the two together's volts.
const TO_SWEEP: f64 = 3.9e6;
const TO_WIPER: f64 = 1e6 + 60e3;
const GATE_FARADS: f64 = 47e-9;
/// How far above what shuts the transistors the trimmer lets the gates down, as fitted to the same recordings: a little below it, so the notch rests at its lowest for a moment; and the capacitor's lowest at the slowest speed, by `scripts/phase45_circuit.py turns`.
const LEAST: f64 = -0.03;
const LOWEST: f64 = 3.328;
fn wiper() -> f64 {
    let gate = HALF_V - SHUT + LEAST;
    gate - (LOWEST - gate) * TO_WIPER / TO_SWEEP
}

fn sound_path(beta: f64) -> (Circuit, [In; 5], [Out; 1]) {
    let mut c = Circuit::default();
    let [input, supply, zener, wiper, sweep] = std::array::from_fn(|_| c.source());
    let half = c.node();
    c.resistor(supply, half, 10e3);
    c.resistor(zener, half, ZENER_OHMS);
    c.capacitor(half, GROUND, 10e-6);
    let bus = c.node();
    c.resistor(wiper, bus, TO_WIPER);
    c.resistor(sweep, bus, TO_SWEEP);
    c.capacitor(bus, half, GATE_FARADS);

    let [a, b, minus, loud, held, first] = std::array::from_fn(|_| c.node());
    c.capacitor(input, a, 10e-9);
    c.resistor(a, b, 10e3);
    c.resistor(b, half, 470e3);
    // one and a half times, and then a chip's stops: what `held` takes is not taken from `loud`
    c.resistor(loud, minus, 10e3);
    c.resistor(minus, half, 20e3);
    c.amplifier(b, minus, loud);
    c.resistor(loud, held, 10e3);
    c.limited_between(held, STOPS.0, STOPS.1, (supply, SUPPLY_V), 1e-4);
    c.amplifier(held, first, first);

    // each stage gives twice what is at its transistor, less what comes in. The gate gets half of what the transistor sees
    let mut at = first;
    for _ in 0..2 {
        let [m, p, middle, gate, out] = std::array::from_fn(|_| c.node());
        c.resistor(at, m, 10e3);
        c.resistor(m, out, 10e3);
        c.capacitor(at, p, 47e-9);
        c.resistor(p, middle, 10e3);
        c.resistor(middle, half, 10e3);
        c.capacitor(middle, gate, 10e-9);
        c.resistor(bus, gate, 470e3);
        c.n_channel(gate, p, half, beta * SHUT * SHUT, SHUT);
        c.amplifier(p, m, out);
        at = out;
    }
    let [mixed, last] = std::array::from_fn(|_| c.node());
    c.resistor(at, mixed, 10e3);
    c.resistor(first, mixed, 10e3);
    c.capacitor(mixed, last, 47e-9);
    c.resistor(last, GROUND, 150e3);
    (c, [input, supply, zener, wiper, sweep].map(In::Volts), [Out::Volts(last, GROUND)])
}
fn given([wiper, sweep]: [f64; 2]) -> [f64; 5] {
    [0.0, SUPPLY_V, HALF_V - (SUPPLY_V - HALF_V) / 10e3 * ZENER_OHMS, wiper, sweep]
}
fn steps(beta: f64, sweep: [f64; 2], rate: f64) -> Steps<2> {
    let (c, inputs, outputs) = sound_path(beta);
    let mut steps = Steps::at_rest(Some(written::WRITTEN), &c, &inputs, &outputs, rate, &given(sweep)).expect("every node has a way through fixed parts");
    steps.opens_at(1e-7);
    steps
}
/// `sweep`: the volts of the trimmer's wiper and of the oscillator's capacitor that it starts at.
pub(super) fn path(sweep: [f64; 2], rate: f64) -> Path {
    // the 47 nF, and the 10 nF at each gate, whose other end rests at half the supply
    Path::of(steps(BETA, sweep, rate), &[(1, 1.0), (4, -1.0), (6, -1.0)])
}

/// How fast it turns with the pot at these ohms, as the test `how_fast_it_turns` prints it.
const TURNS: Turns = [
    (0.0, 7.7788), (1000.0, 6.9827), (2000.0, 6.3358), (4000.0, 5.3526), (7000.0, 4.3478), (12000.0, 3.3186), (20000.0, 2.4116), (35000.0, 1.5983), (60000.0, 1.0250), (100e3, 0.6516), (180e3, 0.3768), (300e3, 0.2302), (500e3, 0.1386),
];
const SERIES: f64 = 7.5e3;
const POT: f64 = 500e3;

fn turning() -> (Circuit, [In; 3], [Out; 2], Which) {
    let mut c = Circuit::default();
    let [supply, half, wiper] = std::array::from_fn(|_| c.source());
    let [out, charged, minus, plus, inside, bus] = std::array::from_fn(|_| c.node());
    let speed = c.swept(out, charged, SERIES + POT);
    c.capacitor(charged, GROUND, 10e-6);
    c.resistor(charged, minus, 150e3);
    c.capacitor(minus, out, 10e-9);
    // it turns over at a third of the way between ground and the supply, more or less, and not round half the supply
    c.resistor(supply, plus, 150e3);
    c.resistor(plus, GROUND, 150e3);
    c.resistor(out, plus, 150e3);
    chip(&mut c, [plus, minus, inside, out], STOPS, supply);
    c.resistor(charged, bus, TO_SWEEP);
    c.resistor(wiper, bus, TO_WIPER);
    c.capacitor(bus, half, GATE_FARADS);
    let gates: [usize; 2] = std::array::from_fn(|_| {
        let gate = c.node();
        c.resistor(bus, gate, 470e3);
        c.capacitor(gate, half, 10e-9);
        gate
    });
    (c, [In::Volts(supply), In::Volts(half), In::Volts(wiper)], [Out::Volts(charged, GROUND), Out::Volts(gates[0], half)], speed)
}
/// So many steps a second, at so many turns.
pub(super) fn oscillator(rate: f64, hz: f32) -> Oscillator {
    Oscillator::of(Made { circuit: turning(), given: [SUPPLY_V, HALF_V, wiper()], series: SERIES, turns: &TURNS }, rate, hz)
}

#[cfg(test)]
pub(super) mod held {
    use super::*;
    /// Volts of the wiper and of the oscillator's capacitor that hold the gates `above` what shuts the transistors.
    fn holding(above: f64) -> [f64; 2] {
        [HALF_V + above - SHUT; 2]
    }
    pub fn steps(beta: f64, above: f64, rate: f64) -> Steps<2> {
        super::steps(beta, holding(above), rate)
    }
    pub fn netlist(above: f64) -> String {
        let (c, inputs, outputs) = sound_path(BETA);
        c.netlist(&inputs, &outputs, &given(holding(above)))
    }
    /// With the pot at its slowest end.
    pub fn oscillator_netlist() -> String {
        let (c, inputs, outputs, _) = turning();
        c.netlist(&inputs, &outputs, &[SUPPLY_V, HALF_V, wiper()])
    }
}
