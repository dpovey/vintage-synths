//! The oscillator that moves the pitch of all twelve cards: one transistor whose output goes back through three capacitors, and a follower. It is far slower than
//! sound, so it is solved some thousand times a second, with the cards on its wire.

use super::{coils::PULL, preamp::SUPPLY_V, vibrato_code};
use synth_dsp::{
    circuit::{Circuit, GROUND},
    solver::{In, Out, Which},
    steps::Steps,
};

/// R28, a variable resistor of 6 k, and the least of it that the slider goes down to: far below that the oscillator stops.
const RATE: (f64, f64) = (6e3, 1e3);
/// Amperes, gain, and gain the wrong way round.
const TRANSISTOR: (f64, f64, f64) = (1e-14, 130.0, 4.0);

fn circuit() -> (Circuit, [In; 1], [Out; 1], [Which; 2]) {
    let mut c = Circuit::default();
    let supply = c.source();
    let [k, b, p, s, b2, e, w, wire] = std::array::from_fn(|_| c.node());
    let npn = |c: &mut Circuit, b, k, e| c.npn(b, k, e, TRANSISTOR.0, TRANSISTOR.1, TRANSISTOR.2);
    c.resistor(supply, k, 5.6e3);
    c.resistor(k, b, 390e3);
    npn(&mut c, b, k, GROUND);
    c.capacitor(k, p, 2e-6);
    let rate = c.swept(p, GROUND, 3e3);
    c.capacitor(p, s, 2e-6);
    c.resistor(s, GROUND, 5.6e3);
    c.capacitor(s, b, 2e-6);
    c.resistor(k, b2, 220e3);
    npn(&mut c, b2, supply, e);
    c.resistor(e, GROUND, 5.6e3);
    c.capacitor(e, w, 25e-6);
    // the switch shorts what is otherwise 1 M in the way
    let on = c.swept(w, wire, 1e6);
    c.capacitor(wire, GROUND, 0.1e-6);
    c.resistor(wire, GROUND, 56e3 / 12.0);
    (c, [In::Volts(supply)], [Out::Volts(wire, GROUND)], [rate, on])
}
pub struct Vibrato {
    pub steps: Steps<1>,
    moves: [Which; 2],
    /// As it was made.
    settled: Steps<1>,
}
impl Vibrato {
    /// As it is some seconds after switching on.
    pub fn new(sample_rate: f64) -> Self {
        let (c, inputs, outputs, moves) = circuit();
        let mut steps = Steps::by(vibrato_code::WRITTEN, &c, &inputs, &outputs, sample_rate).expect("every node is held");
        steps.input(0, 0, SUPPLY_V);
        let mut it = Self { settled: steps.clone(), steps, moves };
        it.set(0.4, true);
        for _ in 0..(4.0 * sample_rate) as usize { it.next(); }
        it.settled.take_over(&it.steps);
        it
    }
    pub fn restart(&mut self) { self.steps.take_over(&self.settled) }
    /// Its speed, 0 to 1, and whether the switch is on.
    pub fn set(&mut self, rate: f32, on: bool) {
        self.steps.size(self.moves[0], 0, 1.0 / (RATE.0 * (RATE.1 / RATE.0).powf(rate.clamp(0.0, 1.0) as f64)));
        self.steps.size(self.moves[1], 0, if on { 10.0 } else { 1e-6 });
    }
    /// Volts on the cards' wire, against where it rests.
    #[inline]
    pub fn next(&mut self) -> f32 {
        self.steps.process();
        self.steps.output(0)[0] as f32
    }
}
/// Semitones that these volts move each card by: the curve of the fourth degree through what was solved at -2, -1, 0, 1 and 2 volts.
#[inline]
pub fn pulled(volts: f32) -> [f32; 12] {
    let v = volts.clamp(-2.5, 2.5);
    let by = [
        (v + 1.0) * v * (v - 1.0) * (v - 2.0) / 24.0, -(v + 2.0) * v * (v - 1.0) * (v - 2.0) / 6.0,
        -(v + 2.0) * (v + 1.0) * v * (v - 2.0) / 6.0, (v + 2.0) * (v + 1.0) * v * (v - 1.0) / 24.0,
    ];
    std::array::from_fn(|n| (0..4).map(|i| by[i] * PULL[n][i]).sum())
}

#[cfg(test)]
mod tests {
    use super::*;
    use synth_dsp::bench;

    #[test]
    fn the_code_is_that_of_the_circuit() {
        let make = |rate: f64| { let (c, i, o, _) = circuit(); Steps::by(vibrato_code::WRITTEN, &c, &i, &o, rate).unwrap() };
        bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/circuits/vibrato_code.rs"), "vibrato.rs", make);
    }
    #[test]
    fn it_swings_as_in_ngspice() {
        // ohms of R28, and hertz and volts from `scripts/organ_circuit.py vibrato`
        for (ohms, hz, volts) in [(1e3, 9.627, 1.4676), (3e3, 6.601, 1.5924), (6e3, 5.237, 1.5949)] {
            for sr in [1378.0, 1500.0, 3000.0] {
                let mut v = Vibrato::new(sr);
                v.set(((ohms / RATE.0) as f32).ln() / ((RATE.1 / RATE.0) as f32).ln(), true);
                for _ in 0..(3.0 * sr) as usize { v.next(); }
                let y: Vec<f32> = (0..(10.0 * sr) as usize).map(|_| v.next()).collect();
                let at: Vec<usize> = (1..y.len()).filter(|i| y[i - 1] < 0.0 && y[*i] >= 0.0).collect();
                let ours = (at.len() - 1) as f64 * sr / (at[at.len() - 1] - at[0]) as f64;
                let y = &y[at[0]..at[at.len() - 1]];
                let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (std::f64::consts::TAU * ours * i as f64 / sr).sin_cos(); (a + *y as f64 * s, b + *y as f64 * c) });
                let swing = 2.0 * f64::hypot(a, b) / y.len() as f64;
                let ends = y.iter().fold((9.0f32, -9.0f32), |m, x| (m.0.min(*x), m.1.max(*x)));
                println!("{ohms} ohm at {sr}: {ours:.3} Hz, ngspice {hz}; {swing:.4} V, ngspice {volts}; {ends:.3?}; missed {}", v.steps.missed);
                assert!((ours / hz - 1.0).abs() < 0.01 && (swing / volts - 1.0).abs() < 0.01 && v.steps.missed == 0);
            }
        }
    }
}
