//! Filters 1 to 4 from their parts: a ladder of diodes, an amplifier across its top, and part of what that puts out fed back past a p-channel transistor.
//! Their sheet, 32/00/1, is missing: the parts are those of the board's layout, 33/00, connected as in the VCS3's filter. notes/deske71.md says what is assumed.
//!
//! RESPONSE runs from -12 V to +12 V and only a positive voltage shuts the transistor, so the lower half of the knob does little: there the gate conducts, and the
//! transistor takes a bit more of the feedback away. From the middle on the pass band sinks, and a little past the middle the filter sings.
//!
//! The ladder's two columns share one current, so what one gains the other loses, and only the difference between them is calculated. What both have in common
//! moves with the frequency alone. The amplifier has all its transistors.

use super::low_pass_code;
use std::{f64::consts::TAU, sync::Arc};
use synth_dsp::{
    circuit::{Circuit, GROUND, Node},
    solver::{In, Out},
    steps::Steps,
};

const VT: f64 = 0.02585;
/// The supplies, in volts.
const SUPPLY: f64 = 12.0;
/// A 1N4148: its saturation current, and how many times as wide as a transistor's its exponential is.
const DIODE: (f64, f64) = (2.52e-9, 1.752);
/// A small transistor's saturation current, and the current gains of the ladder's and the amplifier's.
const SATURATION: f64 = 1e-14;
const GAIN: f64 = 200.0;
const MUCH_GAIN: f64 = 400.0;
/// An estimate, in volts.
const EARLY: f64 = 100.0;
/// A capacitor of the ladder.
const FARADS: f64 = 100e-9;
/// Trimmer PR12, where singing is as pure as the specification says.
const TRIM: f64 = 2e3;
/// The response transistor: its current with gate and source together, and the volts that shut it.
const FET: (f64, f64) = (4.5e-3, 3.0);

const CAPACITORS: usize = 8;
/// The parts whose size is the ladder's current, in the order they are added: the input pair, three pairs of diodes, and the three in a row at the top.
const LADDER: usize = 5;

/// Of a pair of diodes that share a current, in volts.
const WIDE: f64 = 2.0 * DIODE.1 * VT;

/// Half of what the frequency's transistor draws: the ladder alone would ring at the root of 18/19 of its corner.
fn half(corner: f64) -> f64 {
    FARADS * TAU * corner * (19.0f64 / 18.0).sqrt() * WIDE
}
/// Volts of the ladder's top, and the current that the amplifier takes from each side of it, at a current in the ladder.
fn top(amperes: f64) -> (f64, f64) {
    // the follower that feeds the ladder: 1 k and 4.7 k across the supplies at its base, 8.2 k at its emitter
    let (open, ohms) = (SUPPLY - 2.0 * SUPPLY / 5.7, 1e3 * 4.7 / 5.7);
    let (mut volts, mut taken) = (5.0, 1e-6);
    for _ in 0..3 {
        let feeds = amperes + (volts + 3.0 * 0.5 + SUPPLY) / 8.2e3;
        let head = open - feeds / (GAIN + 1.0) * ohms - VT * (feeds * GAIN / (GAIN + 1.0) / SATURATION).ln();
        volts = head - 3.0 * DIODE.1 * VT * (1.0 + (0.5 * amperes + taken) / DIODE.0).ln();
        taken = (volts - 0.62 + SUPPLY) / 47e3 / (MUCH_GAIN + 1.0);
    }
    (volts, taken)
}

/// Everything that is soldered, the inputs in the order of `Inputs`, and where the sound is taken. `still`: to find where it rests, with seconds for steps.
fn drawn(still: bool) -> (Circuit, [In; 7], Node) {
    let mut c = Circuit::default();
    let (plus, minus, sound, knob, both) = (c.source(), c.source(), c.source(), c.source(), c.source());
    let mut n = || c.node();
    let (half, left, right, held) = (n(), n(), n(), n());
    let d: [Node; 4] = std::array::from_fn(|_| n());
    let (top, a, b, turn, third) = (n(), n(), n(), n(), n());
    let (c1, c2, e1, e2, p1, p2, o1, o2, out) = (n(), n(), n(), n(), n(), n(), n(), n(), n());
    let (gate, part, level) = (n(), n(), n());
    // the capacitors of the ladder are the first four, from the bottom up
    for d in d { c.capacitor(d, GROUND, FARADS) }
    // the input pair: in at the left base, back at the right one
    c.resistor(sound, half, 8.2e3);
    c.resistor(half, GROUND, 220.0);
    c.capacitor(half, left, 16e-6);
    c.resistor(plus, left, 150e3);
    c.resistor(left, GROUND, 27e3);
    let bases = [(GROUND, left, 1.0 / GAIN), (right, GROUND, 1.0 / GAIN)];
    if still {
        c.pair(right, left, &[(GROUND, d[0], 1.0), bases[0], bases[1]], 1.0, 2.0 * VT);
    } else {
        c.switched(right, left, 0, &bases, 1.0, 2.0 * VT);
    }
    for i in 0..3 { c.pair(d[i + 1], d[i], &[(d[i + 1], d[i], 1.0)], 1.0, WIDE); }
    c.pair(GROUND, d[3], &[(GROUND, d[3], 1.0)], 1.0, 3.0 * WIDE);
    // the two sides' voltages from what they have in common and their difference; no part of the circuit, and nothing loads the ladder here
    c.amplifier(d[3], top, top);
    c.resistor(top, a, 1e3);
    c.resistor(both, a, 1e3);
    c.resistor(both, third, 2e3);
    c.resistor(third, GROUND, 1e3);
    c.amplifier(third, turn, b);
    c.resistor(top, turn, 2e3);
    c.resistor(turn, b, 1e3);
    // the amplifier. What its first pair takes, it takes from the ladder
    let take = 1.0 / MUCH_GAIN;
    c.junction(a, e1, &[(c1, e1, 1.0), (GROUND, e1, take), (d[3], GROUND, 0.5 * take)], SATURATION, VT);
    c.junction(b, e2, &[(c2, e2, 1.0), (GROUND, e2, take), (GROUND, d[3], 0.5 * take)], SATURATION, VT);
    for (k, e) in [(c1, e1), (c2, e2)] {
        c.resistor(plus, k, 10e3);
        c.resistor(e, minus, 47e3);
        c.resistor(k, e, EARLY / 0.35e-3);
    }
    c.resistor(e1, e2, TRIM);
    c.junction(p1, c1, &[(p1, minus, 1.0), (p1, c1, 1.0 / GAIN)], SATURATION, VT);
    c.junction(p2, c2, &[(p2, o1, 1.0), (p2, c2, 1.0 / GAIN)], SATURATION, VT);
    c.resistor(p2, o1, EARLY / 0.95e-3);
    c.resistor(plus, p1, 2.7e3);
    c.resistor(plus, p2, 2.7e3);
    c.resistor(p1, p2, 470.0);
    c.resistor(o1, minus, 15e3);
    // the only one that is pulled down as far as it goes
    c.npn(o1, o2, out, SATURATION, MUCH_GAIN, 2.0);
    c.resistor(plus, o2, 470.0);
    c.resistor(out, minus, 2.7e3);
    // back to the ladder, past the transistor that RESPONSE shuts; its gate gets a little of the sound, which straightens it
    c.resistor(out, right, 22e3);
    c.resistor(plus, right, 100e3);
    c.capacitor(right, held, 80e-6);
    c.p_channel(gate, held, GROUND, FET.0, FET.1);
    c.diode(GROUND, gate, SATURATION, VT);
    c.diode(held, gate, SATURATION, VT);
    c.resistor(out, part, 68e3);
    c.resistor(part, GROUND, 1.8e3);
    c.capacitor(part, gate, 47e-9);
    c.resistor(gate, GROUND, 220e3);
    c.resistor(gate, knob, 47e3);
    // to the trimmer of the level's modulator
    c.capacitor(out, level, 16e-6);
    c.resistor(level, GROUND, 10e3);
    if still { for i in 0..CAPACITORS { let (a, b) = c.ends(i); c.emptied(a, b) } }
    (c, [In::Volts(sound), In::Volts(knob), In::Volts(both), In::Amps(left), In::Amps(right), In::Volts(plus), In::Volts(minus)], level)
}

/// What every capacitor is charged to when it has been left alone: for the frequency with RESPONSE in its middle, in half octaves from 1 Hz, and for
/// RESPONSE at 1 kHz, in steps of a twentieth.
#[derive(Clone)]
struct Rest {
    hz: [[f64; CAPACITORS]; 31],
    knob: [[f64; CAPACITORS]; 21],
}
/// The capacitors behind the feedback, and at the response transistor's gate: those that RESPONSE recharges.
const BACK: usize = 5;
const GATE: usize = 6;
impl Rest {
    fn new() -> Self {
        let (c, inputs, _) = drawn(true);
        let across: Vec<Out> = (0..CAPACITORS).map(|i| c.ends(i)).map(|(a, b)| Out::Volts(a, b)).collect();
        // a hundred seconds a step
        let mut still = LowPass { net: Steps::new(&c, &inputs, &across, 1e-2).expect("every node is held"), hz: 0.0, rate: f64::INFINITY, rest: Arc::new(Self { hz: Default::default(), knob: Default::default() }) };
        let mut at = |hz: f32, knob: f32| {
            for _ in 0..12 { still.step(0.0, hz, knob) }
            std::array::from_fn(|i| still.net.output(i)[0])
        };
        // from where it is easily found
        at(1000.0, 0.5);
        let knob = std::array::from_fn(|i| at(1000.0, 0.05 * i as f32));
        let mut hz = [[0.0; CAPACITORS]; 31];
        for i in (0..31).rev() { hz[i] = at((0.5 * i as f32).exp2(), 0.5) }
        Self { hz, knob }
    }
    fn at(&self, hz: f32, knob: f32) -> [f64; CAPACITORS] {
        fn between<const N: usize>(all: &[[f64; CAPACITORS]; N], at: f32) -> [f64; CAPACITORS] {
            let at = at.clamp(0.0, (N - 1) as f32);
            let i = (at as usize).min(N - 2);
            std::array::from_fn(|k| all[i][k] + (at - i as f32) as f64 * (all[i + 1][k] - all[i][k]))
        }
        let mut volts = between(&self.hz, 2.0 * hz.max(1.0).log2());
        volts[GATE] = between(&self.knob, 20.0 * knob)[GATE];
        // a transistor that is shut would let the large one run empty, but that takes far longer than anyone leaves it so
        volts[BACK] += between(&self.knob, 20.0 * knob.min(0.5))[BACK] - self.knob[10][BACK];
        volts
    }
}

#[derive(Clone)]
pub struct LowPass {
    net: Steps<1>,
    hz: f32,
    rate: f64,
    rest: Arc<Rest>,
}

impl LowPass {
    /// The pass band where RESPONSE begins to matter, a little before its middle, which is brought to 1: it goes from 2.9 at 0 to 1.6 in the middle.
    pub const PASS: f32 = 1.995;
    /// A trimmer sets the frequency; here so that the filter sings at its dial with RESPONSE turned up, where it is a semitone below where it begins to.
    pub const TUNE: f32 = 1.0 / 0.9389;

    pub fn new(sample_rate: f32) -> Self {
        let (c, inputs, level) = drawn(false);
        let net = Steps::by(low_pass_code::WRITTEN, &c, &inputs, &[Out::Volts(level, GROUND)], sample_rate as f64).expect("every node is held");
        let mut filter = Self { net, hz: 0.0, rate: sample_rate as f64, rest: Arc::new(Rest::new()) };
        filter.settle(1000.0, 0.5);
        for _ in 0..100 { filter.step(0.0, 1000.0, 0.5) }
        filter.net.begins_here();
        filter
    }
    /// As it is after it has been left alone with these settings, without a sound: the original is never off.
    pub fn settle(&mut self, hz: f32, knob: f32) {
        self.net.reset();
        let corner = self.warped(hz * Self::TUNE);
        let mut volts = self.rest.at(corner as f32 / Self::TUNE, knob);
        // what the pair above sends into the first one, which the input pair's mean takes out again: `Circuit::switched`
        volts[0] += half(corner) * ((volts[1] - volts[0]) / WIDE).tanh() / (2.0 * FARADS * self.rate);
        for (i, volts) in volts.into_iter().enumerate() { self.net.charge(i, 0, volts) }
    }
    /// The corner that a step of this length turns into `hz`.
    fn warped(&self, hz: f32) -> f64 {
        let step = std::f64::consts::PI * hz as f64 / self.rate;
        hz as f64 * if step < 1e-3 { 1.0 } else { step.min(1.4).tan() / step }
    }
    fn step(&mut self, x: f32, hz: f32, knob: f32) {
        if hz != self.hz {
            self.hz = hz;
            let half = half(self.warped(hz * Self::TUNE));
            let (volts, taken) = top(2.0 * half);
            // the bases of the input pair take a little of it
            for i in 0..LADDER { self.net.size(i, 0, half * GAIN / (GAIN + 1.0) + if i == LADDER - 1 { taken } else { 0.0 }) }
            self.net.input(2, 0, 2.0 * volts);
            for i in 3..5 { self.net.input(i, 0, -half / (GAIN + 1.0)) }
            self.net.input(5, 0, SUPPLY);
            self.net.input(6, 0, -SUPPLY);
        }
        self.net.input(0, 0, x as f64);
        self.net.input(1, 0, 2.0 * SUPPLY * (knob as f64 - 0.5));
        self.net.process();
    }
    /// Volts in and out. `knob`: RESPONSE, 0..1. Run it oversampled.
    #[inline]
    pub fn next(&mut self, x: f32, hz: f32, knob: f32) -> f32 {
        self.step(x, hz, knob);
        self.net.output(0)[0] as f32 / Self::PASS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// `WRITE=1` writes it anew.
    #[test]
    fn the_code_is_the_circuits() {
        let (c, inputs, level) = drawn(false);
        let is = |sr: f64| Steps::<1>::by(low_pass_code::WRITTEN, &c, &inputs, &[Out::Volts(level, GROUND)], sr).unwrap();
        let code = format!("//! Made by `the_code_is_the_circuits` in `low_pass.rs`: change that instead.\nuse synth_dsp::steps::{{Written, sums::*}};\n\n{}", is(96e3).write());
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/circuits/low_pass_code.rs");
        if std::env::var_os("WRITE").is_some() { return std::fs::write(path, code).unwrap() }
        assert!(code == std::fs::read_to_string(path).unwrap().replace('\r', ""), "run this test with WRITE=1");
        for sr in [44.1e3, 48e3, 88.2e3, 96e3, 176.4e3, 192e3] { assert!(is(2.0 * sr).is_written(), "{sr} Hz") }
    }
    /// It starts where it stays.
    #[test]
    fn it_settles_at_rest() {
        for sr in [88.2e3, 96e3, 192e3] {
            let mut f = LowPass::new(sr);
            for (hz, knob) in [(1.0, 0.0), (5.0, 0.3), (30.0, 0.5), (1000.0, 0.3), (5000.0, 0.3), (20e3, 0.3), (20e3, 0.0)] {
                f.settle(hz, knob);
                let most = (0..2000).fold(0.0f32, |m, _| m.max(f.next(0.0, hz, knob).abs()));
                assert!(most < 0.02, "{sr} {hz} {knob}: {most} V");
            }
        }
    }
    /// Whatever the knobs do, every sample is solved.
    #[test]
    fn nothing_is_missed() {
        for sr in [88.2e3, 96e3, 384e3] {
            let (mut f, mut noise) = (LowPass::new(sr), synth_dsp::Noise::new(5));
            let (mut most, mut rounds) = (0.0f32, 0);
            for i in 0..200_000 {
                let slow = |every: usize| (i / every) as f32 * 0.618 % 1.0;
                // jumps at once, which the synth's slews don't let through, and up to the matrix's 15 V
                let y = f.next(15.0 * slow(9000) * noise.next(), 20_171f32.powf(slow(1700)), slow(2300));
                (most, rounds) = (most.max(y.abs()), rounds + f.net.rounds);
            }
            println!("{sr}: {most} V, {:.2} rounds, {} strayed", rounds as f32 / 2e5, f.net.strayed);
            assert!(f.net.missed == 0 && most > 1.0 && most < 12.0, "{} missed, {most} V", f.net.missed);
        }
    }
}
