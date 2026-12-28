//! The original's fixed filters, as drawn in its service information (1979): each group of ten keys has its own low-pass, and each
//! register its own network after that. The stages load each other, so they are kept as circuits.

use synth_dsp::circuit::{Circuit, Filter, GROUND, Node};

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

/// The 8' registers: out come the viola and the brass. The horn is the trumpet with four more parts switched in.
pub fn eight(horn: bool, sample_rate: f32) -> Filter<GROUPS, 2> {
    let mut c = Circuit::default();
    let (inputs, [low, high]) = groups(&mut c, &EIGHT);
    let mut n = || c.node();
    let (low2, high2, mix, viola, load) = (n(), n(), n(), n(), n());
    let (t, b4, c4, e4, x, b5, c5, e5, h5, h6) = (n(), n(), n(), n(), n(), n(), n(), n(), n(), n());
    let (m, h8, h9, h12, t1, t2, brass) = (n(), n(), n(), n(), n(), n(), n());
    let switch = if horn { 1.0 } else { 100e3 };
    // the viola
    c.capacitor(low, low2, 180e-9);
    c.resistor(low2, GROUND, 22e3);
    c.resistor(low2, mix, 10e3);
    c.capacitor(high, high2, 270e-9);
    c.resistor(high2, GROUND, 22e3);
    c.resistor(high2, mix, 10e3);
    c.resistor(mix, viola, 6.8e3);
    c.resistor(viola, GROUND, 5.6e3 * 2.2e3 / 7.8e3);
    c.capacitor(viola, GROUND, 1e-9);
    c.capacitor(viola, load, 220e-9);
    c.resistor(load, GROUND, 11e3);
    // the brass: two transistor stages, the second with a resonance of its own
    c.resistor(low, t, 120e3);
    c.resistor(high, t, 120e3);
    c.capacitor(t, b4, 220e-9);
    c.resistor(b4, GROUND, 7.58e3);
    c.resistor(c4, GROUND, 10e3);
    c.resistor(e4, GROUND, 470.0);
    c.transistor(b4, c4, e4, 0.8e-3, 350.0);
    c.capacitor(c4, x, 220e-9);
    c.resistor(x, b5, 10e3);
    c.capacitor(b5, GROUND, 10e-9);
    c.resistor(b5, GROUND, 5.6e3);
    c.resistor(b5, c5, 47e3);
    c.resistor(b5, GROUND, 27e3);
    c.resistor(b5, h5, switch);
    c.resistor(h5, h6, 2.2e3);
    c.capacitor(h6, GROUND, 12e-9);
    c.transistor(b5, c5, e5, 3e-3, 350.0);
    c.resistor(e5, GROUND, 470.0);
    c.capacitor(e5, m, 0.47e-6);
    c.resistor(c5, m, 1e3);
    c.resistor(m, GROUND, 1e3);
    c.resistor(e5, h8, 220.0);
    c.capacitor(c5, h8, 47e-9);
    c.capacitor(c5, h12, 120e-9);
    c.resistor(h8, h12, switch);
    c.capacitor(h8, GROUND, 47e-9);
    c.capacitor(h9, GROUND, 120e-9);
    c.resistor(h8, h9, switch);
    c.capacitor(c5, t1, 100e-9);
    c.resistor(t1, GROUND, 100e3);
    c.resistor(t1, t2, 22e3);
    c.resistor(t2, GROUND, 100e3);
    c.capacitor(t2, brass, 1e-6);
    c.resistor(brass, GROUND, 7.58e3);
    c.build(inputs, [viola, brass], sample_rate as f64)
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
