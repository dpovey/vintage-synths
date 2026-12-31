//! The Uni-Vibe's oscillator and what drives its lamp, part by part, as `throb` plays them. `notes/phase-se68.md` says where each value is from, and why two
//! of them are not the drawn ones.
use crate::circuit::{Circuit, GROUND};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

pub(super) const SUPPLY_V: f64 = 21.0;
/// Of the oscillator's two transistors, and of the lamp's: the second sets how bright the lamp is at rest, as a trimmer does in some units, and was fitted.
const GAIN: f64 = 300.0;
const LAMP_GAIN: f64 = 514.0;
const REVERSE: f64 = 4.0;
const LEAK_A: f64 = 1e-14;
/// Beside each half of the pedal. Drawn as 4.7 k, which goes no faster than 4.3 Hz; the measured unit reached 7.6, and no other part that was tried
/// gives that and leaves the slowest speed where it is.
const SERIES: f64 = 2.2e3;
const PEDAL: f64 = 100e3;
/// The two diodes that hold the swing: the original's are not known, a clone has 1N4148s. These drop 0.5 V at 10 uA. With a 1N4148's 0.37 slow turns are too
/// weak for the notches that were measured.
const DIODE: [f64; 2] = [1e-12, 1.2 * 0.02585];
const INTENSITY: f64 = 50e3;

/// How fast it turns with the pedal at these ohms, as calculated at full INTENSITY: the knob loads the oscillator, and at the pedal's fast end makes it up to
/// 7 % slower when turned down.
const TURNS: [(f32, f32); 15] = [
    (0.0, 7.605), (200.0, 7.077), (500.0, 6.428), (1e3, 5.607), (2e3, 4.538), (3e3, 3.869), (4e3, 3.411), (6e3, 2.821),
    (8e3, 2.454), (12e3, 2.017), (16e3, 1.761), (25e3, 1.441), (40e3, 1.182), (60e3, 1.009), (100e3, 0.842),
];
/// The other way round.
fn pedal(hz: f32) -> f64 {
    let i = TURNS.iter().skip(1).position(|t| t.1 <= hz).unwrap_or(TURNS.len() - 2);
    let ((a, fast), (b, slow)) = (TURNS[i], TURNS[i + 1]);
    // nearly a straight line in what the resistors conduct
    let siemens = |ohms: f32| 1.0 / (ohms as f64 + SERIES);
    let share = ((hz - slow) / (fast - slow)).clamp(0.0, 1.0) as f64;
    1.0 / (siemens(b) + share * (siemens(a) - siemens(b))) - SERIES
}

struct Moving {
    pedal: [Which; 2],
    /// Above and below the wiper of INTENSITY.
    knob: [Which; 2],
    lamp: Which,
    cancel: Which,
}

fn circuit() -> (Circuit, [In; 1], [Out; 1], Moving) {
    let mut c = Circuit::default();
    let supply = c.source();
    let [bias, top, base, high, low, middle, out] = std::array::from_fn(|_| c.node());
    c.resistor(supply, bias, 3.3e3);
    c.resistor(bias, GROUND, 4.7e3);
    c.resistor(bias, base, 2.2e6);
    // three capacitors in a row from the base to ground, and what comes out pulls at both places between them
    c.capacitor(base, high, 1e-6);
    c.capacitor(high, low, 1e-6);
    c.capacitor(low, GROUND, 1e-6);
    c.diode(high, low, DIODE[0], DIODE[1]);
    c.diode(low, high, DIODE[0], DIODE[1]);
    let pedal = [high, low].map(|at| {
        c.resistor(at, out, 220e3);
        c.swept(at, out, SERIES + PEDAL)
    });
    c.npn_follower(base, supply, middle, LEAK_A, GAIN);
    c.npn_follower(middle, supply, out, LEAK_A, GAIN);
    // the junction's own: the solver needs it between two transistors that nothing else joins
    c.capacitor(middle, out, 10e-12);
    c.resistor(out, GROUND, 4.7e3);
    // `top` is the intensity knob's upper end
    let [wiper, after, driven, hot, emitter] = std::array::from_fn(|_| c.node());
    c.capacitor(out, top, 10e-6);
    let knob = [c.swept(top, wiper, INTENSITY), c.swept(wiper, GROUND, INTENSITY)];
    c.capacitor(wiper, after, 10e-6);
    c.resistor(after, driven, 4.7e3);
    c.resistor(driven, hot, 100e3);
    c.resistor(driven, GROUND, 47e3);
    let cancel = c.swept(driven, GROUND, 1e12);
    let lamp = c.swept(supply, hot, 400.0);
    c.npn(driven, hot, emitter, LEAK_A, LAMP_GAIN, REVERSE);
    c.resistor(emitter, GROUND, 150.0);
    (c, [In::Volts(supply)], [Out::Volts(supply, hot)], Moving { pedal, knob, lamp, cancel })
}

/// With the pedal at 100 k, INTENSITY at its most and the lamp at 400 ohms.
#[cfg(test)]
pub(super) fn netlist() -> String {
    let (mut c, inputs, outputs, moving) = circuit();
    c.resize(moving.knob[0], 1.0);
    c.netlist(&inputs, &outputs, &[SUPPLY_V])
}

pub(super) struct Oscillator {
    steps: Steps<1>,
    moving: Moving,
}
impl Oscillator {
    /// Going, as it has been for a while.
    pub(super) fn new(rate: f64) -> Self {
        let make = |rate| {
            let (c, inputs, outputs, moving) = circuit();
            let mut steps = Steps::new(&c, &inputs, &outputs, rate).expect("every node has a way through fixed parts");
            steps.input(0, 0, SUPPLY_V);
            Self { steps, moving }
        };
        // it takes some seconds from being switched on, in longer steps
        let mut slow = make(500.0);
        for _ in 0..5000 { slow.step(1.9, 0.7, false, 450.0); }
        let mut it = make(rate);
        // it isn't at rest, so a few millivolts are off at first: `Light::new` lets it run on
        it.steps.take_over(&slow.steps);
        it
    }
    /// The lamp's current, one step on. `intensity`: how far its knob is turned.
    pub(super) fn step(&mut self, hz: f32, intensity: f32, cancel: bool, lamp_ohms: f32) -> f32 {
        self.step_at(pedal(hz), intensity, cancel, lamp_ohms)
    }
    /// With the pedal at so many ohms.
    pub(super) fn step_at(&mut self, pedal: f64, intensity: f32, cancel: bool, lamp_ohms: f32) -> f32 {
        let siemens = 1.0 / (SERIES + pedal);
        let end = |share: f32| 1.0 / (INTENSITY * share as f64).max(1.0);
        let m = &self.moving;
        for (which, x) in [
            (m.pedal[0], siemens), (m.pedal[1], siemens), (m.knob[0], end(1.0 - intensity)), (m.knob[1], end(intensity)),
            // the switch in the pedal shorts the base
            (m.cancel, if cancel { 1.0 } else { 1e-12 }), (m.lamp, 1.0 / lamp_ohms as f64),
        ] { self.steps.size(which, 0, x) }
        self.steps.process();
        (self.steps.output(0)[0] as f32 / lamp_ohms).max(0.0)
    }
    /// As `from` is, without taking memory.
    pub(super) fn take_over(&mut self, from: &Self) {
        self.steps.take_over(&from.steps);
    }
}
