//! The original's fixed filters, as drawn in its service information (1979): each group of ten keys has its own low-pass, and each
//! register its own network after that. The stages load each other, so they are kept as circuits. The three transistors of the brass bend, and are solved.

use synth_dsp::{
    circuit::{Circuit, Filter, GROUND, Node},
    solver::{In, Module, Out},
};

pub const GROUPS: usize = 5;
/// The capacitor across each group's 10 k, and the resistor to one of two rails; the lowest keys first.
const EIGHT: [(f64, f64); GROUPS] = [(18e-9, 5.6e3), (12e-9, 8.2e3), (10e-9, 10e3), (4.7e-9, 12e3), (2.2e-9, 18e3)];
const FOUR: [(f64, f64); GROUPS] = [(68e-9, 5.6e3), (47e-9, 8.2e3), (22e-9, 5.6e3), (10e-9, 8.2e3), (5.6e-9, 10e3)];

/// The groups' inputs and the two rails: the two lowest groups are on the first.
fn groups(c: &mut Circuit, parts: &[(f64, f64); GROUPS]) -> ([Node; GROUPS], [Node; 2]) {
    let rails = [c.node(), c.node()];
    let inputs = std::array::from_fn(|i| {
        let (farads, ohms) = parts[i];
        let n = c.node();
        c.resistor(n, GROUND, 10e3);
        c.capacitor(n, GROUND, farads);
        c.resistor(n, rails[(i > 1) as usize], ohms);
        n
    });
    (inputs, rails)
}

/// The supply of the three transistors, in volts.
const SUPPLY: f64 = 13.0;
/// What a key's spike draws out of its group, in amperes: the gate chip is said to be transistors with their bases joined and their collectors joined,
/// so the 100k from the tone, some 10 V high, sets it. How hard the brass is driven hangs on it, and it isn't measured.
const KEY: f64 = 0.1e-3;
/// A small transistor's saturation current, its gain backwards, and its Early voltage, which is an estimate.
const SATURATION: f64 = 1.5e-14;
const BACK: f64 = 4.0;
const EARLY: f64 = 100.0;
/// How much larger a quiet sound is behind the preamplifier than before it.
const PREAMP: f64 = 13.2;

const CAPACITORS: usize = 21;
/// Three transistors, of two parts each.
const BENDS: usize = 6;
type Drawn = Module<CAPACITORS, BENDS, 6, 0, 2>;

/// The 8' filters, which start as they are at rest.
#[derive(Clone)]
pub struct Eight {
    net: Drawn,
    rest: [f64; 2],
}

/// The parts, with or without the capacitors, and between which nodes those are.
struct Parts {
    c: Circuit,
    capacitors: Vec<(Node, Node, f64)>,
    charged: bool,
}
impl Parts {
    fn capacitor(&mut self, a: Node, b: Node, farads: f64) {
        self.capacitors.push((a, b, farads));
        if !self.charged { self.c.capacitor(a, b, farads) }
    }
    fn transistor(&mut self, [b, c, e]: [Node; 3], gain: f64, amperes: f64) {
        self.c.npn(b, c, e, SATURATION, gain, BACK);
        self.c.resistor(c, e, EARLY / amperes);
    }
}

/// Out come the viola and the brass behind its preamplifier. The horn is the trumpet with four more parts switched in. `charged`: as it is once every
/// capacitor is, and nothing flows into one.
fn drawn(horn: bool, charged: bool) -> (Parts, [In; 6], [Out; 2]) {
    let mut p = Parts { c: Circuit::default(), capacitors: Vec::new(), charged };
    let supply = p.c.source();
    let rails = [p.c.node(), p.c.node()];
    let inputs: [Node; GROUPS] = std::array::from_fn(|i| {
        let (farads, ohms) = EIGHT[i];
        let n = p.c.node();
        p.c.resistor(n, GROUND, 10e3);
        p.capacitor(n, GROUND, farads);
        p.c.resistor(n, rails[(i > 1) as usize], ohms);
        n
    });
    let [low, high] = rails;
    let mut n = || p.c.node();
    let (low2, high2, mix, viola, load) = (n(), n(), n(), n(), n());
    let (t, b4, c4, e4, x, b5, c5, e5, h5, h6) = (n(), n(), n(), n(), n(), n(), n(), n(), n(), n());
    let (m, h8, h9, h12, t1, t2, b6, c6, e6, out) = (n(), n(), n(), n(), n(), n(), n(), n(), n(), n());
    let switch = if horn { 1.0 } else { 100e3 };
    // the viola
    p.capacitor(low, low2, 180e-9);
    p.c.resistor(low2, GROUND, 22e3);
    p.c.resistor(low2, mix, 10e3);
    p.capacitor(high, high2, 270e-9);
    p.c.resistor(high2, GROUND, 22e3);
    p.c.resistor(high2, mix, 10e3);
    p.c.resistor(mix, viola, 6.8e3);
    p.c.resistor(viola, GROUND, 5.6e3 * 2.2e3 / 7.8e3);
    p.capacitor(viola, GROUND, 1e-9);
    p.capacitor(viola, load, 220e-9);
    p.c.resistor(load, GROUND, 11e3);
    // the brass: TR4, then TR5 with a resonance of its own
    p.c.resistor(low, t, 120e3);
    p.c.resistor(high, t, 120e3);
    p.capacitor(t, b4, 220e-9);
    p.c.resistor(b4, supply, 100e3);
    p.c.resistor(b4, GROUND, 8.2e3);
    p.c.resistor(c4, supply, 10e3);
    p.c.resistor(e4, GROUND, 470.0);
    p.transistor([b4, c4, e4], 350.0, 0.7e-3);
    p.capacitor(c4, x, 220e-9);
    p.c.resistor(x, b5, 10e3);
    p.capacitor(b5, GROUND, 10e-9);
    p.c.resistor(b5, GROUND, 5.6e3);
    p.c.resistor(b5, c5, 47e3);
    p.c.resistor(b5, supply, 27e3);
    p.c.resistor(b5, h5, switch);
    p.c.resistor(h5, h6, 2.2e3);
    p.capacitor(h6, GROUND, 12e-9);
    p.transistor([b5, c5, e5], 350.0, 3.8e-3);
    p.c.resistor(e5, GROUND, 470.0);
    p.capacitor(e5, m, 0.47e-6);
    p.c.resistor(c5, m, 1e3);
    p.c.resistor(m, supply, 1e3);
    p.c.resistor(e5, h8, 220.0);
    p.capacitor(c5, h8, 47e-9);
    p.capacitor(c5, h12, 120e-9);
    p.c.resistor(h8, h12, switch);
    p.capacitor(h8, GROUND, 47e-9);
    p.capacitor(h9, GROUND, 120e-9);
    p.c.resistor(h8, h9, switch);
    p.capacitor(c5, t1, 100e-9);
    p.c.resistor(t1, GROUND, 100e3);
    p.c.resistor(t1, t2, 22e3);
    p.c.resistor(t2, GROUND, 100e3);
    // the preamplifier, TR6, into the input of an op-amp that is held at ground
    p.capacitor(t2, b6, 1e-6);
    p.c.resistor(b6, supply, 100e3);
    p.c.resistor(b6, GROUND, 8.2e3);
    p.c.resistor(c6, supply, 10e3);
    p.c.resistor(e6, GROUND, 470.0);
    p.transistor([b6, c6, e6], 550.0, 0.7e-3);
    p.capacitor(c6, out, 47e-6);
    p.c.resistor(out, GROUND, 22e3);
    let [a, b, c, d, e] = inputs.map(In::Amps);
    (p, [a, b, c, d, e, In::Volts(supply)], [viola, out].map(|n| Out::Volts(n, GROUND)))
}

impl Eight {
    pub fn new(horn: bool, sample_rate: f32) -> Self {
        let rate = sample_rate as f64;
        let (still, inputs, _) = drawn(horn, true);
        let across: [Out; CAPACITORS] = std::array::from_fn(|i| Out::Volts(still.capacitors[i].0, still.capacitors[i].1));
        let mut still_net = Module::<0, BENDS, 6, 0, CAPACITORS>::new(&still.c, inputs, [], across, rate);
        // the solver starts from nothing and may take more than one go
        let volts = (0..50).fold([0.0; CAPACITORS], |_, _| still_net.process([0.0, 0.0, 0.0, 0.0, 0.0, SUPPLY]));
        let (p, inputs, outputs) = drawn(horn, false);
        let mut eight = Self {
            net: Module::new(&p.c, inputs, [], outputs, rate), rest: [0.0; 2],
        };
        for (i, v) in volts.iter().enumerate() { eight.net.charge(i, 2.0 * p.capacitors[i].2 * rate * v) }
        eight.net.begins_here();
        eight.rest = eight.net.process([0.0, 0.0, 0.0, 0.0, 0.0, SUPPLY]);
        eight.settle();
        eight
    }
    /// At rest, as new.
    pub fn settle(&mut self) { self.net.settle() }
    /// Takes over from the other of the two: the capacitors keep their charge.
    pub fn take_over(&mut self, other: &Self) { self.net.take_over(&other.net) }
    /// From the keys' spikes, a key's being 1 high, the viola and the brass; a quiet brass is as loud as it is before the preamplifier.
    #[inline]
    pub fn process(&mut self, spikes: [f32; GROUPS]) -> [f32; 2] {
        let [a, b, c, d, e] = spikes.map(|x| -KEY * x as f64);
        let [viola, brass] = self.net.process([a, b, c, d, e, SUPPLY]);
        [((self.rest[0] - viola) / KEY) as f32, ((brass - self.rest[1]) / (KEY * PREAMP)) as f32]
    }
}

/// The 4' register, the violin.
pub fn four(sample_rate: f32) -> Filter<GROUPS, 1> {
    let mut c = Circuit::default();
    let (inputs, rails) = groups(&mut c, &FOUR);
    let (violin, load) = (c.node(), c.node());
    for (rail, farads, ohms) in [(rails[0], 4.7e-9, 10e3), (rails[1], 1e-9, 18e3)] {
        let n = c.node();
        c.capacitor(rail, n, 47e-9);
        c.resistor(n, GROUND, 22e3);
        c.capacitor(n, violin, farads);
        c.resistor(n, violin, ohms);
    }
    c.resistor(violin, GROUND, 1.58e3);
    c.capacitor(violin, GROUND, 1e-9);
    c.capacitor(violin, load, 220e-9);
    c.resistor(load, GROUND, 11e3);
    c.build(inputs, [violin], sample_rate as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 96000.0;
    /// So many keys on the same note of 220 Hz.
    fn spikes(keys: f32, i: usize) -> [f32; GROUPS] { [0.0, 0.0, keys * (-((220 * i % SR as usize) as f32 / SR) / 0.1).exp(), 0.0, 0.0] }
    fn played(eight: &mut Eight, x: impl Fn(usize) -> [f32; GROUPS], n: usize) -> Vec<[f32; 2]> { (0..n).map(|i| eight.process(x(i))).collect() }

    #[test]
    fn it_starts_at_rest_and_stays_there() {
        for horn in [false, true] {
            let mut e = Eight::new(horn, SR);
            // a key is some hundreds
            let most = played(&mut e, |_| [0.0; GROUPS], 96_000).iter().flatten().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(most < 1e-2 && e.net.missed == 0, "{most}, {} missed", e.net.missed);
        }
    }
    /// Every 40th sample from the 9000th, from a calculation that shares no code with the solver, times the preamplifier's gain.
    #[test]
    fn the_brass_is_the_drawn_circuit_solved_another_way() {
        for (horn, keys, want) in [
            (false, 0.01, [-2.442, -1.825, -1.304, -0.8748, -0.5236, 22.86, -2.816, -5.976, -5.022, -3.939, -3.1]),
            (false, 1.0, [-244.3, -182.5, -130.4, -87.46, -52.33, 2302.0, -276.6, -597.7, -502.6, -394.1, -310.0]),
            (false, 8.0, [-1940.0, -1444.0, -1027.0, -683.4, -402.1, 18870.0, -2007.0, -4759.0, -4013.0, -3142.0, -2467.0]),
            (true, 0.01, [-3.881, -1.629, -0.929, -1.218, -0.2529, 47.92, -18.51, -8.442, 2.102, -9.672, -0.2345]),
            (true, 1.0, [-388.2, -163.1, -93.22, -121.7, -25.43, 4777.0, -1852.0, -846.4, 208.3, -966.9, -24.48]),
            (true, 8.0, [-3091.0, -1289.0, -772.2, -950.7, -206.3, 35810.0, -14980.0, -6551.0, 1306.0, -7572.0, -277.7]),
        ] {
            let mut e = Eight::new(horn, SR);
            let y = played(&mut e, |i| spikes(keys, i), 9440);
            let most = want.iter().fold(0.0f64, |m, x: &f64| m.max(x.abs()));
            for (k, w) in want.iter().enumerate() {
                let is = y[9000 + 40 * k][1] as f64 * PREAMP;
                assert!((is - w).abs() < 0.001 * most, "horn {horn}, {keys} keys, {k}: {is}, not {w}");
            }
            assert_eq!(e.net.missed, 0);
        }
    }
    /// The capacitors keep what the notes have put on them. The switched resistors move the output at once, by up to a third here.
    #[test]
    fn the_horn_goes_on_from_the_trumpet() {
        for horn in [false, true] {
            let (mut a, mut b) = (Eight::new(horn, SR), Eight::new(!horn, SR));
            let before = played(&mut a, |i| spikes(8.0, i), 20_150)[20_149][1];
            let cold = b.clone().process(spikes(8.0, 20_150))[1];
            b.take_over(&a);
            let on = b.process(spikes(8.0, 20_150))[1];
            assert!((on - before).abs() < 0.5 * (cold - before).abs(), "horn {horn}: from {before} to {on}, or {cold} without");
        }
    }
    #[test]
    fn a_nudge_stays_a_nudge() {
        for horn in [false, true] {
            let (mut a, mut b) = (Eight::new(horn, SR), Eight::new(horn, SR));
            let nudged = |i| spikes(8.0, i).map(|x| x + if i == 100 { 1e-3 } else { 0.0 });
            let (a, b) = (played(&mut a, |i| spikes(8.0, i), 20_000), played(&mut b, nudged, 20_000));
            let off = |k: std::ops::Range<usize>| k.map(|i| (a[i][1] - b[i][1]).abs()).fold(0.0, f32::max);
            assert!(off(0..20_000) < 3.0 && off(19_000..20_000) < 0.1, "{} then {}", off(0..20_000), off(19_000..20_000));
        }
    }
    #[test]
    fn far_more_keys_than_fingers_are_solved() {
        for horn in [false, true] {
            let mut e = Eight::new(horn, SR);
            let y = played(&mut e, |i| spikes(49.0, i).map(|x| x + 5.0 * ((i / 30) % 2) as f32), 48_000);
            assert!(e.net.missed == 0 && y.iter().flatten().all(|x| x.is_finite()), "{} missed", e.net.missed);
        }
    }
}
