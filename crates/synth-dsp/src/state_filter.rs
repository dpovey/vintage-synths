//! A two-pole state-variable filter from its parts: a summing op-amp and two CA3080s that each charge 300 pF, with field-effect transistors as followers, and the resonance held back by two
//! diodes. The parts' numbers are those of Oberheim's drawing for the SEM 1A. High-, band- and low-pass come out together; what mixes them is outside. `svf` and `multimode` are formulas for the same.
//!
//! What a sample is far too long for is left out as a part and kept in what it does: the op-amp and the CA3080s are late by a fraction of a microsecond, which takes away some of the damping
//! that C18 gives, so `LATE` makes C18 so much smaller. The CA3080s' own resistance grows as their current falls, so it is a share of what they put out that comes back: `EARLY`.

use crate::{
    circuit::{Circuit, GROUND, Node},
    solver::{In, Out},
    steps::Steps,
};
use std::f64::consts::{PI, TAU};
#[path = "state_filter_code.rs"]
mod code;

const VT: f64 = 0.02585;
const SUPPLY: f64 = 15.0;
/// Of a CA3080: 15 Mohm at 500 uA, by its data sheet. In volts.
const EARLY: f64 = 7500.0;
/// What a CA3080's output can reach, and an op-amp's.
const CHIP: f64 = 14.2;
const AMP: f64 = 13.5;
/// A 2N4302: amperes with gate and source together, and the volts that shut it. Both lie in the middle of its data sheet.
/// It lets no more through for more volts across it, which a real one does a little: that is worth up to 4 dB at the second harmonic.
const FET: (f64, f64) = (2e-3, 2.0);
/// A 1N4148: its saturation current, and how many times as wide as a transistor's its exponential is.
const DIODE: (f64, f64) = (2.52e-9, 1.752);
/// Into each CA3080, from its input's divider.
const DOWN: f64 = 220.0 / 100_220.0;
const FARADS: f64 = 302e-12;
/// The followers' loss at rest, for each of the two, which lowers the frequency.
const FOLLOWS: f64 = 0.9482;
/// In farads at C18: how late everything in the loop is, by its ohms.
const LATE: f64 = 2.15e-12;
/// A CA3080 gets no more than this: where the transistor that feeds both has run out of volts, 14.3 V over 15 k.
pub const MOST: f64 = 0.95e-3;

/// Between which hertz it goes, by the SEM 1A's own controls.
const HZ: [f64; 2] = [7.0, 21e3];
/// The most that `next` stretches a current by: tan(1.4) / 1.4.
const STRETCH: f64 = 4.15;

/// What comes out, in volts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Volts {
    pub high: f32,
    pub band: f32,
    pub low: f32,
}

struct Drawn {
    c: Circuit,
    inputs: [In; 3],
    outputs: [Out; 3],
}
/// The parts by the drawing's names. `wiper`: the RES knob's two sides, in ohms.
fn drawn() -> Drawn {
    let mut c = Circuit::default();
    let (plus, minus, sound) = (c.source(), c.source(), c.source());
    let mut n = || c.node();
    let (n2, inside, hp, a, am, g1, s1, bp) = (n(), n(), n(), n(), n(), n(), n(), n());
    let (b, bm, g2, s2, lp, w, q, d, v) = (n(), n(), n(), n(), n(), n(), n(), n(), n());
    // the two CA3080s, whose sizes are their currents
    for (p, m, g) in [(a, am, g1), (b, bm, g2)] {
        let chip = c.pair(p, m, &[(GROUND, g, 1.0)], 1e-4, 2.0 * VT);
        c.goes(chip, [HZ[0], STRETCH * HZ[1]].map(StateFilter::amperes));
    }
    // the knob: from the band-pass, and to ground
    c.swept(bp, w, 25e3);
    c.swept(w, GROUND, 25e3);
    // the sound, from the mixer's three resistors
    c.resistor(sound, n2, 220e3);
    // two more of them, with their knobs at rest
    for _ in 0..2 { c.resistor(n2, GROUND, 220e3) }
    c.resistor(n2, hp, 100e3);
    // the low-pass comes back from its transistor, before A16
    c.resistor(n2, s2, 100e3);
    c.capacitor(n2, s2, 10e-12 - LATE);
    // A12: so much gain that nothing is left to amplify, and an output that stops
    c.transistors.push((n2, inside, GROUND, 1.0));
    c.resistor(inside, GROUND, 1e4);
    c.limited(inside, AMP, 1.0);
    c.amplifier(inside, hp, hp);
    for (from, p, m, g, source, out) in [(hp, a, am, g1, s1, bp), (s1, b, bm, g2, s2, lp)] {
        c.resistor(from, p, 100e3);
        c.resistor(p, GROUND, 220.0);
        c.resistor(m, GROUND, 220.0);
        c.resistor(out, m, 220.0 * EARLY / (2.0 * VT));
        c.capacitor(g, GROUND, FARADS);
        c.limited(g, CHIP, MOST);
        c.n_channel(g, plus, source, FET.0, FET.1);
        c.resistor(source, minus, 15e3);
        // A14 and A16, without which the knob would load the transistor
        c.amplifier(source, out, out);
    }
    // back: straight from the knob, and past the diodes when it is loud
    c.resistor(w, q, 33e3);
    c.capacitor(q, n2, 0.33e-6);
    c.resistor(d, q, 100e3);
    for (x, y) in [(v, d), (d, v)] { c.diode(x, y, DIODE.0, DIODE.1 * VT); }
    c.resistor(bp, v, 47e3);
    c.resistor(v, GROUND, 10e3);
    let volts = |n: Node| Out::Volts(n, GROUND);
    Drawn { c, inputs: [In::Volts(sound), In::Volts(plus), In::Volts(minus)], outputs: [volts(hp), volts(bp), volts(lp)] }
}

/// The parts whose sizes are the CA3080s' currents, and the knob's two sides.
const CHIPS: [usize; 2] = [0, 1];
const KNOB: [usize; 2] = [2, 3];
/// What is left of the RES knob at its end, in ohms: a guess, which decides the height of the peak at RES 10. The drawing has none.
const END: f64 = 30.0;

#[derive(Clone)]
pub struct StateFilter {
    net: Steps<1>,
    rate: f64,
    hz: f32,
    resonance: f32,
}
impl StateFilter {
    /// Volts out for a volt in, far below the frequency: 100 k over 220 k.
    pub const PASS: f32 = 100.0 / 220.0;

    fn made(sample_rate: f64) -> Steps<1> {
        let Drawn { c, inputs, outputs } = drawn();
        Steps::at_rest(Some(code::WRITTEN), &c, &inputs, &outputs, sample_rate, &[0.0, SUPPLY, -SUPPLY]).expect("every node is held")
    }
    /// Run it at double the host's rate or more.
    pub fn new(sample_rate: f32) -> Self {
        let mut new = Self { net: Self::made(sample_rate as f64), rate: sample_rate as f64, hz: 0.0, resonance: -1.0 };
        // At rest every output is at nought, and the gates as far below as 15 V over 15 k asks of the transistors. Put there, the loop needn't find it, which it does slowly and with a thump.
        let gate = -FET.1 * (1.0 - (SUPPLY / 15e3 / FET.0).sqrt());
        for (i, volts) in [0.0, gate, gate, 0.0].into_iter().enumerate() { new.net.charge(i, 0, volts) }
        for _ in 0..1000 { new.next(0.0, 1000.0, 0.5); }
        new.net.begins_here();
        new
    }
    /// As it was new; the knobs stay where they are.
    pub fn reset(&mut self) {
        self.net.reset();
    }
    /// The current into each CA3080 that puts the frequency there, when nothing is late.
    pub fn amperes(hz: f64) -> f64 {
        TAU * hz * FARADS * 2.0 * VT / (DOWN * FOLLOWS)
    }
    /// Volts in and out. `resonance`: the knob, 0..1.
    #[inline]
    pub fn next(&mut self, x: f32, hz: f32, resonance: f32) -> Volts {
        if hz != self.hz {
            self.hz = hz;
            // the corner that a step of this length turns into `hz`
            let step = (PI * hz as f64 / self.rate).clamp(1e-6, 1.4);
            let amperes = Self::amperes(hz as f64 * step.tan() / step);
            for i in CHIPS { self.net.size(i, 0, amperes) }
        }
        if resonance != self.resonance {
            self.resonance = resonance;
            let up = 50e3 * resonance.clamp(0.0, 1.0) as f64;
            for (i, ohms) in KNOB.into_iter().zip([up, 50e3 - up]) { self.net.size(i, 0, 1.0 / ohms.max(END)) }
        }
        self.net.input(0, 0, x as f64);
        self.net.process();
        let [high, band, low] = [0, 1, 2].map(|i| self.net.output(i)[0] as f32);
        Volts { high, band, low }
    }
    /// How many samples weren't solved.
    pub fn missed(&self) -> usize {
        self.net.missed
    }
}

#[cfg(test)]
#[path = "state_filter_tests.rs"]
mod tests;
