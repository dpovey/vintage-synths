//! The Uni-Vibe's sound path, part by part, as `throb` plays it: preamplifier, four stages and the last follower. `notes/phase-se68.md` says where each
//! value is from and how it was settled where the sources differ.
use crate::circuit::{Circuit, GROUND, Node};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

#[path = "throb_written.rs"]
mod written;

/// What the drawing gives its supply; one measured clone had 15 V, and the unit that the paper simulated 17.
pub(super) const SUPPLY_V: f64 = 16.0;
/// The transistors are 2SC828s, sold with gains from 130 to 520. Between 100 and 500 the stages' gains stay within 1 %.
const GAIN: f64 = 300.0;
const REVERSE: f64 = 4.0;
const LEAK_A: f64 = 1e-14;

/// The capacitor of each stage that the sound turns through.
pub(super) const FARADS: [f64; 4] = [0.015e-6, 0.22e-6, 470e-12, 0.0047e-6];
/// In series with each light sensor, with a capacitor of 1 uF.
pub(super) const SERIES: f64 = 4.7e3;
/// From the jack to the volume, for a sound whose dry and wet halves are as loud and in step: the preamplifier makes it 2.52 times as loud after its 22 k
/// and 47 k, and the mixer leaves two thirds.
pub(super) const THROUGH: f64 = 2.52 * 2.0 / 3.0;

/// The volume's 100 k in siemens; and where the switch isn't.
const VOLUME: f64 = 1e-5;
const OPEN: f64 = 1e-12;

/// What moves: the four sensors, each together with its `SERIES`, and the volume's load at the switch's CHORUS and at its VIBRATO.
struct Moving { sensors: [Which; 4], volume: [Which; 2] }

fn sound_path() -> (Circuit, [In; 2], [Out; 2], Moving) {
    let mut c = Circuit::default();
    let (input, supply) = (c.source(), c.source());
    // without the Early effect: in `scripts/vibe_circuit.py` (early) it changes levels by 0.1 dB. The fixed resistor that stands for it elsewhere makes these
    // stages clip 0.4 dB too soon
    let transistor = |c: &mut Circuit, b: Node, k: Node, e: Node| { c.npn(b, k, e, LEAK_A, GAIN, REVERSE); };

    // the preamplifier: two transistors that amplify and a third whose two sides feed the first stage, all in one loop
    let [jack, b1, k1, e1, tap, e2, k2, e3, k3] = std::array::from_fn(|_| c.node());
    c.resistor(input, jack, 22e3);
    c.resistor(jack, GROUND, 47e3);
    c.capacitor(jack, b1, 1e-6);
    c.resistor(supply, tap, 100e3);
    c.capacitor(tap, GROUND, 1e-6);
    c.resistor(tap, k1, 1.2e6);
    transistor(&mut c, b1, k1, e1);
    c.resistor(b1, e2, 1.2e6);
    transistor(&mut c, k1, k2, e2);
    c.resistor(e2, GROUND, 6.8e3);
    c.capacitor(e2, GROUND, 1e-6);
    c.resistor(supply, k2, 47e3);
    c.capacitor(k2, GROUND, 330e-12);
    transistor(&mut c, k2, k3, e3);
    c.resistor(supply, k3, 4.7e3);
    c.resistor(e3, e1, 3.3e3);
    c.resistor(e1, GROUND, 1.2e3);

    // each stage: its base hears the last one's collector through a capacitor, and the last one's emitter through the sensor
    let mut sensors = [0; 4];
    let (mut upright, mut turned) = (e3, k3);
    for i in 0..4 {
        let last = i == 3;
        let [base, sensor, bias, e] = std::array::from_fn(|_| c.node());
        c.capacitor(turned, base, FARADS[i]);
        c.capacitor(upright, sensor, 1e-6);
        sensors[i] = c.swept(sensor, base, 1e6);
        c.resistor(base, bias, 100e3);
        c.resistor(supply, bias, if last { 68e3 } else { 100e3 });
        c.resistor(bias, GROUND, 47e3);
        c.capacitor(bias, e, 1e-6);
        if last {
            c.npn_follower(base, supply, e, LEAK_A, GAIN);
            c.resistor(e, GROUND, 22e3);
            upright = e;
        } else {
            let [middle, k] = std::array::from_fn(|_| c.node());
            c.npn_follower(base, supply, middle, LEAK_A, GAIN);
            transistor(&mut c, middle, k, e);
            // the junction's own, far too small to hear: the solver needs it between two transistors that nothing else joins
            c.capacitor(middle, e, 10e-12);
            c.resistor(supply, k, 4.7e3);
            c.resistor(e, GROUND, 4.7e3);
            (upright, turned) = (e, k);
        }
    }

    // the mixer: both sides into the volume, or the wet side alone
    let [dry, wet, chorus, vibrato] = std::array::from_fn(|_| c.node());
    c.capacitor(e3, dry, 1e-6);
    c.capacitor(upright, wet, 1e-6);
    c.resistor(dry, chorus, 100e3);
    c.resistor(wet, chorus, 100e3);
    c.resistor(wet, vibrato, 47e3);
    c.resistor(vibrato, GROUND, 220e3);
    let volume = [chorus, vibrato].map(|at| c.swept(at, GROUND, 1.0 / OPEN));
    (c, [In::Volts(input), In::Volts(supply)], [Out::Volts(chorus, GROUND), Out::Volts(vibrato, GROUND)], Moving { sensors, volume })
}

/// Left and right through one such circuit each, in the same light.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    rested: Steps<2>,
    moving: Moving,
}
impl Path {
    pub(super) fn new(sample_rate: f64) -> Self {
        let (c, inputs, outputs, moving) = sound_path();
        let make = |c: &Circuit, rate| Steps::by(written::WRITTEN, c, &inputs, &outputs, rate).expect("every node has a way through fixed parts");
        // switched on, and left for some minutes at a step a second, with the rule that doesn't swing
        let mut slow = c.clone();
        slow.all_emptied();
        let mut slow = make(&slow, 1.0);
        for i in 0..400 {
            for l in 0..2 { slow.input(1, l, SUPPLY_V * (i as f64 / 50.0).min(1.0)) }
            slow.process();
        }
        let mut rested = make(&c, sample_rate);
        rested.opens_at(1e-6);
        rested.take_over(&slow);
        for l in 0..2 { rested.input(1, l, SUPPLY_V) }
        Self { steps: rested.clone(), rested, moving }
    }
    /// What each sensor and the resistor in series with it conduct, in siemens.
    #[inline]
    pub(super) fn sensors(&mut self, siemens: [f64; 4]) {
        for (which, x) in self.moving.sensors.into_iter().zip(siemens) { for l in 0..2 { self.steps.size(which, l, x) } }
    }
    /// The switch: 0 at CHORUS, 1 at VIBRATO, and between them only as it goes over.
    #[inline]
    pub(super) fn switch(&mut self, vibrato: f64) {
        for (which, x) in self.moving.volume.into_iter().zip([1.0 - vibrato, vibrato]) { for l in 0..2 { self.steps.size(which, l, OPEN + VOLUME * x) } }
    }
    /// Volts at the jack, left and right; and what is at the switch's CHORUS and at its VIBRATO, left and right.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [[f64; 2]; 2] {
        for (l, x) in volts.into_iter().enumerate() { self.steps.input(0, l, x) }
        self.steps.process();
        [self.steps.output(0), self.steps.output(1)]
    }
    /// As it is when nothing has played for long.
    pub(super) fn clear(&mut self) {
        self.steps.take_over(&self.rested);
    }
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
    #[cfg(test)]
    pub(super) fn count(&self) -> [usize; 4] {
        self.steps.count()
    }
}
