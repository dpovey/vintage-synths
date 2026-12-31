//! A ring modulator from its parts (32/00/2): four transistors that A turns from one side to the other, on the two currents of a pair that B moves. A steady current is
//! shared out: with nothing at either input both sides get the same.
//!
//! A bends as a pair of transistors does. B has a resistor at each emitter and is clean for longer, until its pair has no volts left: its bases rest at 0 V and its collectors
//! hardly above. Past some 2 V at B it conducts straight through, and B itself comes out.
//!
//! In two pieces: the output transistor feels the four only as a current, so nothing goes back. The steady current comes from a transistor that nothing here disturbs, and is
//! worked out once.

use super::ring_code;
use synth_dsp::{
    circuit::{Circuit, GROUND, Node},
    solver::{In, Module, Out},
    steps::Steps,
};

const SUPPLY: f64 = 12.0;
const SATURATION: f64 = 1e-14;
/// Current gains: of the single transistors, 2N5172 and 2N4288, and of those in the two chips. And of any the wrong way round.
const SINGLE: f64 = 200.0;
const CHIP: f64 = 100.0;
const REVERSE: f64 = 2.0;
/// A 1N4148.
const DIODE: (f64, f64) = (2.5e-9, 1.75 * 0.02585);
/// R113, which turns the current into the output transistor's volts.
const LOAD: f64 = 47e3;
/// The level control that hangs on the output, which isn't on this drawing.
const LEVEL: f64 = 10e3;
/// How far from its middle, in ohms, the trimmer stands that balances B's pair, PR10, and that of A's four, PR11: a little of A and of B is left.
const LEFT: (f64, f64) = (5.5, 120e3);
/// And those that take the other octave away: A's, which PR9 lets into B's pair, and B's, which PR8 lets into the four. Here they are where the least is left.
const NULL: (f64, f64) = (-8e3, 2e3);

/// What a chip's transistors and pins have to earth where the pair meets the four: an estimate. Not heard, but without it nothing holds them when all are shut.
const PINS: f64 = 6e-12;

const CAPACITORS: usize = 6;
fn drawn() -> (Circuit, [In; 5], [Node; 2]) {
    let mut c = Circuit::default();
    let (a, b, plus, minus) = (c.source(), c.source(), c.source(), c.source());
    let mut n = || c.node();
    let [ea, eb, ca, cb, xa, xb, ya, yb, wa, wb] = [(); 10].map(|_| n());
    let [base, outer, inner, left, right, e4, e8, t4, t7, u, w, tail, out, other] = [(); 14].map(|_| n());
    c.capacitor(ea, xa, 2.5e-6);
    c.capacitor(eb, xb, 2.5e-6);
    c.capacitor(ea, ya, 47e-9);
    c.capacitor(eb, yb, 47e-9);
    for node in [e4, e8] { c.capacitor(node, GROUND, PINS) }
    // a follower for each
    for (input, collector, emitter) in [(a, ca, ea), (b, cb, eb)] {
        c.resistor(plus, collector, 470.0);
        c.npn(input, collector, emitter, SATURATION, SINGLE, REVERSE);
        c.resistor(emitter, minus, 6.8e3);
    }
    c.resistor(xa, inner, 6.8e3);
    c.resistor(xb, left, 6.8e3);
    // what the trimmers PR9 and PR8 take of either to the other's side
    for (y, wiper, [one, two], off) in [(ya, wb, [left, right], NULL.0), (yb, wa, [outer, inner], NULL.1)] {
        c.resistor(y, wiper, 220e3);
        c.resistor(wiper, one, 50e3 + off);
        c.resistor(wiper, two, 50e3 - off);
    }
    // where A's four rest
    c.resistor(plus, base, 2.2e3);
    c.diode(base, GROUND, DIODE.0, DIODE.1);
    c.resistor(base, outer, 470.0);
    c.resistor(base, inner, 470.0);
    c.resistor(outer, GROUND, 1.25e6 + LEFT.1);
    c.resistor(inner, GROUND, 1.25e6 - LEFT.1);
    c.resistor(left, GROUND, 2.7e3);
    c.resistor(right, GROUND, 2.7e3);
    // the four, whose collectors stay volts above their bases
    for (b, k, e) in [(outer, out, e4), (inner, other, e4), (inner, out, e8), (outer, other, e8)] { c.npn_follower(b, k, e, SATURATION, CHIP); }
    c.resistor(plus, out, LOAD);
    c.resistor(plus, other, 33e3);
    // the pair
    c.npn(left, e4, t4, SATURATION, CHIP, REVERSE);
    c.npn(right, e8, t7, SATURATION, CHIP, REVERSE);
    c.resistor(t4, u, 1e3);
    c.resistor(t7, w, 1e3);
    c.resistor(u, w, 220.0);
    c.resistor(u, tail, 500.0 + LEFT.0);
    c.resistor(w, tail, 500.0 - LEFT.0);
    // nothing but transistors holds these, and none of them when B's pair is out of volts. So little that it doesn't count
    for node in [e4, e8, tail] { c.resistor(node, GROUND, 1e8) }
    (c, [In::Volts(a), In::Volts(b), In::Volts(plus), In::Volts(minus), In::Amps(tail)], [plus, out])
}
/// Q36's collector current, which the pair shares.
fn steady() -> f64 {
    let mut c = Circuit::default();
    let (minus, b, e, d, k) = (c.source(), c.node(), c.node(), c.node(), c.source());
    c.resistor(GROUND, b, 8.2e3);
    c.resistor(b, d, 1.8e3);
    c.diode(d, minus, DIODE.0, DIODE.1);
    c.npn_follower(b, k, e, SATURATION, SINGLE);
    c.resistor(e, minus, 10e3);
    let mut steps = Steps::<1>::new(&c, &[In::Volts(minus), In::Volts(k)], &[Out::Volts(e, minus)], 48e3).expect("every node is held");
    steps.input(0, 0, -SUPPLY);
    for _ in 0..50 { steps.process() }
    steps.output(0)[0] / 10e3 * SINGLE / (SINGLE + 1.0)
}
/// The output transistor, Q37, and the level control.
type Last = Module<1, 2, 3, 0, 1>;
fn last(sample_rate: f64) -> Last {
    let mut c = Circuit::default();
    let (plus, minus, base, e, k, out) = (c.source(), c.source(), c.node(), c.node(), c.node(), c.node());
    c.capacitor(k, out, 16e-6);
    c.resistor(plus, base, LOAD);
    c.resistor(plus, e, 220.0);
    c.pnp(base, k, e, SATURATION, SINGLE, REVERSE);
    c.resistor(k, minus, 680.0);
    c.resistor(out, GROUND, LEVEL);
    Module::new(&c, [In::Amps(base), In::Volts(plus), In::Volts(minus)], [], [Out::Volts(out, GROUND)], sample_rate)
}

#[derive(Clone)]
pub struct Ring {
    net: Steps<1>,
    last: Last,
    /// What the four sent on: once more for a sample that isn't solved, or the output transistor would shut and click.
    sent: f64,
    missed: usize,
}
impl Ring {
    /// Makes the sum and the difference of two sines of a volt as loud as in Grid-E71; the original has a level control.
    pub const LOUD: f32 = 0.188;

    pub fn new(sample_rate: f32) -> Self {
        let (c, inputs, [plus, out]) = drawn();
        let feed = |net: &mut Steps<1>| for (i, x) in [0.0, 0.0, SUPPLY, -SUPPLY, -steady()].into_iter().enumerate() { net.input(i, 0, x) };
        // where its capacitors rest, by steps of 20 ms
        let across: Vec<Out> = (0..CAPACITORS).map(|i| c.ends(i)).map(|(a, b)| Out::Volts(a, b)).collect();
        let mut still = Steps::<1>::new(&c, &inputs, &across, 50.0).expect("every node is held");
        feed(&mut still);
        for _ in 0..40 { still.process() }
        let rate = sample_rate as f64;
        let mut net = Steps::by(ring_code::WRITTEN, &c, &inputs, &[Out::Volts(plus, out)], rate).expect("every node is held");
        feed(&mut net);
        // a small part of what the four carry at rest: loud sounds shut and open them at every turn
        net.opens_at(1e-6);
        for i in 0..CAPACITORS { net.charge(i, 0, still.output(i)[0]) }
        for _ in 0..200 { net.process() }
        let rest = net.output(0)[0] / LOAD;
        net.begins_here();
        let mut last = last(rate);
        // the level control takes a sixth of a second
        for _ in 0..(2.0 * rate) as usize { last.process([-rest, SUPPLY, -SUPPLY]); }
        last.begins_here();
        Self { net, last, sent: rest, missed: 0 }
    }
    /// As it is after a while with nothing at its inputs.
    pub fn settle(&mut self) {
        self.net.reset();
        self.last.settle();
    }
    /// Volts at A and B, and at the output amplifier. Run it oversampled.
    #[inline]
    pub fn next(&mut self, x: [f32; 2]) -> f32 {
        for (i, x) in x.into_iter().enumerate() { self.net.input(i, 0, x as f64) }
        self.net.process();
        if self.net.missed == self.missed { self.sent = self.net.output(0)[0] / LOAD }
        self.missed = self.net.missed;
        Self::LOUD * self.last.process([-self.sent, SUPPLY, -SUPPLY])[0] as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// `WRITE=1` writes it anew.
    #[test]
    fn the_code_is_the_ring_modulator() {
        let ring = Ring::new(96e3);
        let code = format!("//! Made by `the_code_is_the_ring_modulator` in `ring.rs`: change that instead.\nuse synth_dsp::steps::{{Written, sums::*}};\n\n{}", ring.net.write());
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/circuits/ring_code.rs");
        if std::env::var_os("WRITE").is_some() { return std::fs::write(path, code).unwrap() }
        assert!(code == std::fs::read_to_string(path).unwrap().replace('\r', ""), "run this test with WRITE=1");
        for sr in [44.1e3, 48e3, 88.2e3, 96e3, 176.4e3, 192e3] { assert!(Ring::new(2.0 * sr).net.is_written(), "{sr} Hz") }
    }
    /// Loud noise at both inputs, and whatever a column can hold.
    #[test]
    fn nothing_is_missed() {
        for sr in [88.2e3, 96e3, 384e3] { for level in [1.0, 5.0, 15.0] {
            let (mut r, mut noise) = (Ring::new(sr), synth_dsp::Noise::new(5));
            let (mut most, mut rounds) = (0.0f32, 0);
            for _ in 0..50_000 {
                most = most.max(r.next([level * noise.next(), level * noise.next()]).abs());
                rounds += r.net.rounds;
            }
            println!("{sr}, {level} V: {most} V, {:.2} rounds, {} strayed, {} and {} missed", rounds as f32 / 5e4, r.net.strayed, r.net.missed, r.last.missed);
            assert!(r.net.missed == 0 && r.last.missed == 0 && most > 0.1 && most < 5.0);
        } }
    }
    /// What isn't a number costs a sample and doesn't click.
    #[test]
    fn a_missed_sample_does_not_click() {
        let mut r = Ring::new(96e3);
        let mut most = 0.0f32;
        for i in 0..50_000 { most = most.max(r.next([if i == 500 { f32::NAN } else { 0.0 }, 0.0]).abs()) }
        assert!(r.net.missed == 1 && most < 1e-3, "{} missed, {most} V", r.net.missed);
    }
    /// `cargo test --release -p deske71 what_a_ring -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement"]
    fn what_a_ring_modulator_costs() {
        let mut noise = synth_dsp::Noise::new(5);
        for (name, sine, loud) in [("at rest", 0.0, 0.0), ("sines of 1 V", 1.0, 0.0), ("sines of 5 V", 5.0, 0.0), ("the noise generator's", 0.0, 0.87), ("noise of 5 V", 0.0, 5.0), ("noise of 15 V", 0.0, 15.0)] {
            let mut r = Ring::new(96e3);
            let x: Vec<[f32; 2]> = (0..96_000).map(|i| [1000.0, 300.0].map(|hz| sine * (std::f64::consts::TAU * hz * i as f64 / 96e3).sin() as f32 + loud * noise.next())).collect();
            let start = std::time::Instant::now();
            for x in x { std::hint::black_box(r.next(x)); }
            println!("{name}: {:.1} % of a core at 48 kHz", 100.0 * start.elapsed().as_secs_f64());
        }
    }
}
