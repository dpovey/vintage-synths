//! The leveling amplifier's two circuits, part by part: the valve amplifier from GAIN to the output transformer, and the side chain from PEAK REDUCTION to the
//! glowing panel. `leveler` plays the second as it is, and the first by what it does to a sound. `notes/comp-te62.md` says where each value is from.
use crate::circuit::{Circuit, GROUND};
use crate::solver::{In, Out, Pentode, Triode, Which};
use crate::steps::{Steps, Written};

#[path = "leveler_chain.rs"]
mod chain_written;
#[path = "leveler_curve.rs"]
mod curve_written;
pub(super) use curve_written::CURVE;

const SUPPLY_V: f64 = 275.0;
/// GAIN and PEAK REDUCTION.
pub(super) const POT: f64 = 100e3;
/// R37, the trimmer that lets the side chain hear less of what lies below the treble.
pub(super) const EMPHASIS: f64 = 1e6;
/// Between grid and plate of a 12AX7, from its data sheet.
#[cfg(test)]
const PLATE_GRID: f64 = 1.7e-12;
/// The output transformer: 15 kOhm to 600 Ohm, so 5 to 1 in turns.
pub(super) const TURNS: f64 = 5.0;
/// What its primary holds, so that 20 Hz are 0.1 dB down as the manual promises.
#[cfg(test)]
const PRIMARY: f64 = 300.0;
/// C4, a trimmer: as flat as the manual asks for.
#[cfg(test)]
pub(super) const TRIMMER: f64 = 100e-12;
/// The panel is a capacitor. No source gives its size; of 0.2, 1, 2 and 4 nF this one fits the recorded unit best.
const PANEL: f64 = 1e-9;

type Parts = (Circuit, [In; 2], [Out; 1], Which);

/// From GAIN's wiper to the output transformer's primary, with 600 Ohm at its other side. The part that is swept is what GAIN puts before the first grid.
#[cfg(test)]
fn amplifier(trimmer: f64) -> Parts {
    let mut c = Circuit::default();
    let (input, supply) = (c.source(), c.source());

    let [first, g1, p1, k1] = std::array::from_fn(|_| c.node());
    let pot = c.swept(input, g1, 1.0);
    c.resistor(supply, first, 68e3);
    c.capacitor(first, GROUND, 30e-6);
    c.resistor(first, p1, 220e3);
    c.triode(g1, p1, k1, Triode::AX7, 1.0);
    c.resistor(k1, GROUND, 1.5e3);
    c.capacitor(g1, p1, PLATE_GRID);

    let [g2, p2, k2] = std::array::from_fn(|_| c.node());
    c.capacitor(p1, g2, 0.02e-6);
    c.resistor(g2, GROUND, 470e3);
    c.resistor(first, p2, 220e3);
    c.triode(g2, p2, k2, Triode::AX7, 1.0);
    c.resistor(k2, GROUND, 2.7e3);
    c.capacitor(g2, p2, PLATE_GRID);

    // two halves on top of each other: the upper follows, and what its plate has left over drives the lower the other way
    let [g3, p3, k3, g4, k4, out] = std::array::from_fn(|_| c.node());
    c.capacitor(p2, g3, 0.1e-6);
    c.resistor(g3, out, 470e3);
    c.resistor(supply, p3, 10e3);
    c.triode(g3, p3, k3, Triode::BH7, 1.0);
    c.resistor(k3, out, 1e3);
    c.capacitor(p3, g4, 0.1e-6);
    c.resistor(g4, GROUND, 470e3);
    c.triode(g4, out, k4, Triode::BH7, 1.0);
    c.resistor(k4, GROUND, 1e3);

    // the feedback, to the first cathode
    let m = c.node();
    c.resistor(out, m, 100e3);
    c.resistor(m, GROUND, 33e3);
    c.capacitor(m, GROUND, trimmer);
    c.resistor(m, k1, 68e3);

    let primary = c.node();
    c.capacitor(out, primary, 10e-6);
    c.inductor(primary, GROUND, PRIMARY);
    c.resistor(primary, GROUND, 600.0 * TURNS * TURNS);
    (c, [In::Volts(input), In::Volts(supply)], [Out::Volts(primary, GROUND)], pot)
}

/// From PEAK REDUCTION's wiper to the panel. The part that is swept is the emphasis trimmer. What the pot puts before the grid is left out: 25 kOhm at most
/// against a grid that lets nothing through.
fn chain(panel_farads: f64) -> Parts {
    let mut c = Circuit::default();
    let (input, supply) = (c.source(), c.source());

    let [g1, p1, k1] = std::array::from_fn(|_| c.node());
    c.resistor(input, g1, 1e3);
    c.resistor(supply, p1, 220e3);
    // both halves side by side
    c.triode(g1, p1, k1, Triode::AX7, 2.0);
    c.resistor(k1, GROUND, 1e3);
    c.capacitor(k1, GROUND, 0.03e-6);

    let [a, g2, low] = std::array::from_fn(|_| c.node());
    c.capacitor(p1, a, 0.02e-6);
    let emphasis = c.swept(a, g2, 1.0);
    c.capacitor(a, g2, 1e-9);
    c.capacitor(g2, low, 0.01e-6);
    c.resistor(low, GROUND, 47e3);
    c.resistor(g2, GROUND, 1e6);

    let [screen, p2, k2, panel] = std::array::from_fn(|_| c.node());
    c.resistor(supply, screen, 220e3);
    c.capacitor(screen, GROUND, 30e-6);
    c.resistor(supply, p2, 22e3);
    c.pentode(g2, screen, p2, k2, Pentode::AQ5);
    c.resistor(k2, GROUND, 1e3);
    c.capacitor(k2, GROUND, 50e-6);
    c.capacitor(p2, panel, 0.01e-6);
    c.resistor(panel, GROUND, 2.2e6);
    c.capacitor(panel, GROUND, panel_farads);
    (c, [In::Volts(input), In::Volts(supply)], [Out::Volts(panel, GROUND)], emphasis)
}
const GIVEN: [f64; 2] = [0.0, SUPPLY_V];

/// Left and right through one such circuit each.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    swept: Which,
}
impl Path {
    /// The amplifier, with these farads for C4: what `Amplifier` is held to.
    #[cfg(test)]
    pub(super) fn trimmed(farads: f64, sample_rate: f64) -> Self {
        Self::of(amplifier(farads), None, sample_rate)
    }
    pub(super) fn chain(sample_rate: f64) -> Self {
        Self::of(chain(PANEL), Some(chain_written::WRITTEN), sample_rate)
    }
    fn of((c, inputs, outputs, swept): Parts, written: Option<Written<2>>, sample_rate: f64) -> Self {
        let steps = Steps::at_rest(written, &c, &inputs, &outputs, sample_rate, &GIVEN).expect("every node has a way through fixed parts");
        Self { steps, swept }
    }
    /// Of the part that is swept.
    pub(super) fn ohms(&mut self, ohms: f64) {
        for l in 0..2 { self.steps.size(self.swept, l, 1.0 / ohms.max(1.0)) }
    }
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() { self.steps.input(0, l, x) }
        self.steps.process();
        self.steps.output(0)
    }
    pub(super) fn clear(&mut self) {
        self.steps.reset();
    }
    #[cfg(test)]
    pub(super) fn netlist(which: &str, ohms: f64) -> String {
        let (mut c, inputs, outputs, swept) = if which == "chain" { chain(PANEL) } else { amplifier(TRIMMER) };
        c.resize(swept, 1.0 / ohms);
        c.netlist(&inputs, &outputs, &GIVEN)
    }
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}

/// The amplifier as it is played. Up to full scale it is all but straight, so it is the circuit's curve in the middle of the sound, which a test solves and writes to
/// `leveler_curve.rs`, between its treble and its bass. What a tube does over time when its grid is driven far beyond that is left out.
pub(super) struct Amplifier {
    /// By how much the neighbours of a sample are taken off, for the feedback's little lift of the treble.
    lift: f64,
    last: [[f64; 2]; 2],
    low: [Bass; 2],
}
/// The most volts at the first grid that the curve has, and how many steps it takes to there.
pub(super) const REACH: f64 = 1.0;
pub(super) const STEPS: usize = 128;
/// The louder at 15 kHz.
const TREBLE: f64 = 1.0236;
/// Where the bass ends, in radians a second, and how much each stands out: three capacitors between the stages and the transformer, inside and behind the feedback.
const BASS: [(f64, f64); 2] = [(18.835, 2.975), (5.432, 0.3536)];
/// Both ends of that together, for a ramp that is shorter than all of them.
#[cfg(test)]
pub(super) const SAG: f64 = 21.7;

#[derive(Clone, Copy)]
struct Bass {
    /// What is taken from the sample, and its share.
    step: f64,
    damp: f64,
    share: f64,
    held: [[f64; 2]; 2],
}
impl Amplifier {
    pub(super) fn new(sample_rate: f64) -> Self {
        let lift = (TREBLE - 1.0) / (2.0 * (1.0 - (std::f64::consts::TAU * 15e3 / sample_rate).cos()));
        let low = BASS.map(|(at, stands)| {
            let (step, damp) = ((0.5 * at / sample_rate).tan(), 1.0 / stands);
            Bass { step, damp, share: 1.0 / (1.0 + step * (step + damp)), held: [[0.0; 2]; 2] }
        });
        Self { lift, last: [[0.0; 2]; 2], low }
    }
    /// The primary's volts from those at the first grid.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        std::array::from_fn(|l| {
            let [one, two] = self.last[l];
            self.last[l] = [volts[l], one];
            let mut y = curve(one + self.lift * (2.0 * one - two - volts[l]));
            for b in &mut self.low {
                let [slow, slower] = b.held[l];
                let high = (y - (b.step + b.damp) * slow - slower) * b.share;
                let up = b.step * high;
                let middle = up + slow;
                let more = b.step * middle;
                b.held[l] = [middle + up, slower + 2.0 * more];
                y = high;
            }
            y
        })
    }
    pub(super) fn clear(&mut self) {
        self.last = [[0.0; 2]; 2];
        for b in &mut self.low { b.held = [[0.0; 2]; 2] }
    }
}
/// Between four neighbours of the table, by the cubic through them.
#[inline]
fn curve(volts: f64) -> f64 {
    let at = (volts.clamp(-REACH, REACH) + REACH) * (STEPS as f64 / REACH);
    let i = (at as usize).clamp(1, 2 * STEPS - 2);
    let x = at - i as f64;
    let [a, b, c, d]: [f64; 4] = std::array::from_fn(|k| CURVE[i + k - 1]);
    b + x * ((c - b) + (x - 1.0) * ((a - 2.0 * b + c) / 2.0 + (x + 1.0) / 6.0 * (d - 3.0 * c + 3.0 * b - a)))
}
