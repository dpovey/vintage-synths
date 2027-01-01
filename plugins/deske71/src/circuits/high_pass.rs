//! Filters 5 to 8 from their parts (32/01): two transconductance amplifiers that charge a capacitor each, a follower behind either, and an op-amp that adds
//! up the sound and what they give back. What the first one gives back damps the filter, past a p-channel transistor that RESPONSE shuts.
//!
//! From the knob's middle on, a little feedback the other way makes the filter sing. The transistor opens again by itself once the band swings further than the
//! knob has shut it, on one side only, and that holds what grows.
//!
//! The transistors that make the frequency's current aren't in it: the current is given.

use super::high_pass_code;
use std::f64::consts::{PI, TAU};
use synth_dsp::{
    circuit::{Circuit, GROUND, Node},
    made::Made,
    solver::{In, Module, Out, Which},
    steps::Steps,
};

const VT: f64 = 0.02585;
const SUPPLY: f64 = 12.0;
const SATURATION: f64 = 1e-14;
/// A 741: up to how many hertz it amplifies, volts a second, and how far it goes.
const OP_AMP: (f64, f64, f64) = (1e6, 0.5e6, 10.5);
/// A 3080: its input transistors' current gain, from its data sheet's 2 uA at 500 uA, and how far its output goes.
const GAIN: f64 = 125.0;
const REACH: f64 = 11.0;
/// Their capacitors, C2 and C3, and what of a voltage reaches their inputs, R19 beside R18.
const FARADS: f64 = 330e-12;
const DIVIDED: f64 = 220.0 / 27220.0;
/// The followers, T4 and T5: their current with gate and source together, and the volts that shut them, between the 2.5 and 3 that the drawing asks for.
const FOLLOWER: (f64, f64) = (6e-3, 2.75);
/// The damping transistor, T3: the least that its maker allows.
const DAMPER: (f64, f64) = (2e-3, 1.0);
/// PR2, where singing starts with RESPONSE in its middle.
const TRIM: f64 = 100e3;

/// Between which hertz it goes, and the most that `HighPass::step` stretches them by: tan(1.4) / 1.4.
const HZ: [f64; 2] = [1.0, 21e3];
const STRETCH: f64 = 4.15;
/// The amperes of either amplifier that turn it at so many hertz.
fn amperes(hz: f64) -> f64 { TAU * hz * HighPass::TUNE as f64 * FARADS * 2.0 * VT / DIVIDED }

/// Everything that is soldered; its inputs: sound, RESPONSE, what the amplifiers' input transistors take, and the supplies; where the sound is taken; and the two
/// parts whose size is the frequency's current.
fn drawn() -> (Circuit, [In; 6], Node, [Which; 2]) {
    let mut c = Circuit::default();
    let (sound, knob, plus, minus) = (c.source(), c.source(), c.source(), c.source());
    let mut n = || c.node();
    let (sum, back, high, gate, past) = (n(), n(), n(), n(), n());
    let (in1, in2, held1, held2, band, low) = (n(), n(), n(), n(), n(), n());
    c.capacitor(held1, GROUND, FARADS);
    c.capacitor(held2, GROUND, FARADS);
    // the sum
    c.resistor(sound, sum, 100e3);
    c.resistor(low, sum, 27e3);
    c.resistor(high, sum, 27e3);
    c.resistor(band, back, 100e3);
    c.resistor(back, GROUND, 1e3);
    c.op_amp(back, sum, high, OP_AMP.0, OP_AMP.1, OP_AMP.2);
    // the damping, and its gate
    c.resistor(band, past, 15e3);
    c.p_channel(gate, sum, past, DAMPER.0, DAMPER.1);
    c.diode(sum, gate, SATURATION, VT);
    c.diode(past, gate, SATURATION, VT);
    c.resistor(knob, gate, 1e6);
    c.resistor(plus, gate, 1e6);
    c.resistor(gate, GROUND, TRIM);
    // the two that charge, each with its follower
    let frequency = [(high, in1, held1, band), (band, in2, held2, low)].map(|(from, input, held, to)| {
        c.resistor(from, input, 27e3);
        c.resistor(input, GROUND, 220.0);
        let which = c.pair(input, GROUND, &[(GROUND, held, 1.0), (input, GROUND, 0.5 / GAIN)], 1.0, 2.0 * VT);
        c.goes(which, [HZ[0], STRETCH * HZ[1]].map(|hz| amperes(hz) * GAIN / (GAIN + 1.0)));
        c.limited(held, REACH, 1e-3);
        c.n_channel(held, plus, to, FOLLOWER.0, FOLLOWER.1);
        c.resistor(to, minus, 10e3);
        which
    });
    (c, [In::Volts(sound), In::Volts(knob), In::Amps(in1), In::Amps(in2), In::Volts(plus), In::Volts(minus)], high, frequency)
}
/// The output amplifier, on its own: nothing of it goes back, and an op-amp's output doesn't feel what hangs on it.
type Last = Module<1, 3, 1, 0, 1>;
fn last(sample_rate: f64) -> Last {
    let mut c = Circuit::default();
    let (high, fed, out) = (c.source(), c.node(), c.node());
    c.op_amp(high, fed, out, OP_AMP.0, OP_AMP.1, OP_AMP.2);
    c.resistor(out, fed, 10e3);
    c.resistor(fed, GROUND, 3.3e3);
    Module::new(&c, [In::Volts(high)], [], [Out::Volts(out, GROUND)], sample_rate)
}

#[derive(Clone)]
pub struct HighPass {
    net: Steps<1>,
    last: Last,
    frequency: [Which; 2],
    hz: f32,
    rate: f64,
    /// Volts of the first capacitor at rest.
    rest: f64,
    /// It was left alone, and comes to rest at its frequency before it is heard.
    fresh: bool,
}
impl HighPass {
    /// The output amplifier, and of the input what reaches the sum: what brings the pass band to 1.
    pub const PASS: f32 = (1.0 + 10.0 / 3.3) * 0.27;
    /// A trimmer sets the frequency; here so that the filter in full song is at its dial. The followers lose some of the loop.
    pub const TUNE: f32 = 1.0 / 0.9164;

    pub fn new(sample_rate: f32) -> Self {
        static MADE: Made<HighPass> = Made::new();
        MADE.at(sample_rate, Self::at_rest)
    }
    fn at_rest(sample_rate: f32) -> Self {
        let (c, inputs, high, frequency) = drawn();
        let across = |i| { let (a, b) = c.ends(i); Out::Volts(a, b) };
        let make = |c: &Circuit, rate: f64| Steps::by(high_pass_code::WRITTEN, c, &inputs, &[Out::Volts(high, GROUND), across(0)], rate).expect("every node is held");
        let mut filter = Self { net: make(&c, sample_rate as f64), last: last(sample_rate as f64), frequency, hz: 0.0, rate: sample_rate as f64, rest: 0.0, fresh: false };
        // half a second at 1 kHz, damped, is long
        for _ in 0..(0.5 * sample_rate) as usize { filter.step(0.0, 1000.0, 0.0) }
        filter.rest = filter.net.output(1)[0];
        filter.net.begins_here();
        filter
    }
    /// As it is after it has been left alone with the knob here: a filter that sings needs a second to begin by itself.
    pub fn sing(&mut self, knob: f32) {
        self.net.reset();
        self.last.settle();
        self.fresh = true;
        if knob > 0.5 { self.net.charge(0, 0, self.rest + 2.0 * DAMPER.1 * (knob as f64 - 0.5)) }
    }
    fn step(&mut self, x: f32, hz: f32, knob: f32) {
        if hz != self.hz {
            self.hz = hz;
            // what a step of this length turns into the one wanted, where it sings
            let turn = (PI * hz as f64 / self.rate).min(1.4).tan() / PI * self.rate;
            let amperes = amperes(turn);
            for (i, which) in self.frequency.into_iter().enumerate() {
                self.net.size(which, 0, amperes * GAIN / (GAIN + 1.0));
                self.net.input(2 + i, 0, -0.5 * amperes / (GAIN + 1.0));
            }
            self.net.input(4, 0, SUPPLY);
            self.net.input(5, 0, -SUPPLY);
        }
        self.net.input(0, 0, x as f64);
        self.net.input(1, 0, 2.0 * SUPPLY * (knob as f64 - 0.5));
        self.net.process();
    }
    /// Volts in and out. `knob`: RESPONSE, 0..1. Run it oversampled.
    #[inline]
    pub fn next(&mut self, x: f32, hz: f32, knob: f32) -> f32 {
        // where it rests differs most at high frequencies, and there it is quick
        if std::mem::take(&mut self.fresh) { for _ in 0..64 { self.next(0.0, hz, knob); } }
        self.step(x, hz, knob);
        self.last.process([self.net.output(0)[0]])[0] as f32 / Self::PASS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A copy is as one that came to rest by itself.
    #[test]
    fn copies_are_fresh() {
        synth_dsp::bench::copies_are_fresh(&[88.2e3, 96e3, 192e3], |sr| HighPass::at_rest(sr), HighPass::new, |f| {
            let mut noise = synth_dsp::Noise::new(7);
            (0..5000).map(|i| f.next(5.0 * noise.next(), 200.0 + i as f32, 0.6)).collect()
        });
    }
    /// For `synthi_highpass_circuit.py wiring`.
    #[test]
    fn netlist() {
        let (c, inputs, high, _) = drawn();
        synth_dsp::bench::hand_over(&c.netlist(&inputs, &[Out::Volts(high, GROUND)], &[0.0, 0.0, 0.0, 0.0, SUPPLY, -SUPPLY]));
    }
    /// `WRITE=1` writes it anew.
    #[test]
    fn the_code_is_the_high_pass_circuit() {
        synth_dsp::bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/circuits/high_pass_code.rs"), "high_pass.rs", |rate| HighPass::new(rate as f32).net);
    }
    /// Loud noise, with the knobs in steps or moving as fast as a pin's sound can.
    #[test]
    fn nothing_is_missed() {
        for (sr, every) in [(88.2e3, 1700), (96e3, 1700), (384e3, 1700), (88.2e3, 1), (96e3, 1), (384e3, 1)] {
            let (mut f, mut noise) = (HighPass::new(sr), synth_dsp::Noise::new(5));
            let (mut most, mut rounds) = (0.0f32, 0);
            for i in 0..100_000 {
                let slow = |every: usize| (i / every) as f32 * 0.618 % 1.0;
                let hz = 20_171f32.powf(if every > 1 { slow(every) } else { 0.5 + 0.5 * noise.next() });
                let y = f.next(15.0 * slow(9000) * noise.next(), hz, slow(2300));
                (most, rounds) = (most.max(y.abs()), rounds + f.net.rounds);
            }
            println!("{sr}, {every}: {most} V, {:.2} rounds, {} strayed, {} missed", rounds as f32 / 1e5, f.net.strayed, f.net.missed);
            // one in fifty thousand may be, with a new frequency at every sample
            assert!(f.net.missed <= if every > 1 { 0 } else { 2 } && f.last.missed == 0 && most > 1.0 && most < 10.0, "{} missed, {most} V", f.net.missed);
        }
    }
    /// It comes in at what its input currents put there, more the higher it is, and not beyond.
    #[test]
    fn it_comes_in_at_rest() {
        for sr in [88.2e3, 96e3, 384e3] { for (hz, offset) in [(20.0, 0.0), (1000.0, 0.006), (10e3, 0.06), (20e3, 0.14)] {
            let mut f = HighPass::new(sr);
            f.sing(0.3);
            let y: Vec<f32> = (0..20_000).map(|_| f.next(0.0, hz, 0.3)).collect();
            let (first, last) = (y.iter().fold(0.0f32, |m, y| m.max(y.abs())), y[19_999].abs());
            println!("{sr} {hz}: {first:.4} V, then {last:.4}");
            assert!(first < last + 0.01 && (last - offset).abs() < 0.02 + 0.1 * offset);
        } }
    }
    /// `cargo test --release -p deske71 what_a_high_pass -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement"]
    fn what_a_high_pass_filter_costs() {
        let mut noise = synth_dsp::Noise::new(5);
        for (name, level, loud, hz, knob) in [("at rest", 0.0, 0.0, 1000.0, 0.0), ("a sine of 1 V", 1.0, 0.0, 1000.0, 0.0), ("a sine of 5 V", 5.0, 0.0, 1000.0, 0.45), ("singing at 1 kHz", 0.0, 0.0, 1000.0, 0.8), ("singing at 10 kHz", 0.0, 0.0, 10e3, 0.8), ("noise of 2 V", 0.0, 2.0, 1000.0, 0.3), ("noise of 5 V", 0.0, 5.0, 1000.0, 0.3), ("noise of 15 V", 0.0, 15.0, 1000.0, 0.3)] {
            let mut f = HighPass::new(96e3);
            f.sing(knob);
            let x: Vec<f32> = (0..96_000).map(|i| level * (TAU * 3000.0 * i as f64 / 96e3).sin() as f32 + loud * noise.next()).collect();
            let start = std::time::Instant::now();
            for x in x { std::hint::black_box(f.next(x, hz, knob)); }
            println!("{name}: {:.1} % of a core at 48 kHz, {} samples solved the slow way", 100.0 * start.elapsed().as_secs_f64(), f.net.strayed);
        }
    }
}
