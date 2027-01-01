//! The oscillators' waves from the VCS3's parts: EMS's drawings "Oscillator 1", "2" and "3", board C. notes/gride71.md says what is assumed.
//!
//! Each makes a ramp between the two volts at which a switch turns over. One transistor folds it: it turns the ramp over until it has no volts left, and from there on its
//! collector goes along with its base. SHAPE moves where that is in oscillators 2 and 3, and there another transistor makes the square of the same voltage, so the two lean
//! together. In oscillator 1 a row of diodes rounds the folded ramp to a sine, and SHAPE pushes it off the middle, into one side of them.
//!
//! Nothing there remembers anything from one sample to the next but the 1 nF across those diodes. So the circuits are solved once, by a test, for every place of the knob and
//! height of the ramp, and `oscillators_table.rs` keeps the answers. No wave has its middle at 0 V, as there.

use crate::oscillators_table::{BENT, ROUND, THREE, THREE_UP, TWO, TWO_UP};
use std::sync::Arc;
use synth_dsp::folded::{LeaningPair, SineRamp};

/// A level knob, which hangs on every output: 5 k.
const LEVEL: f32 = 5e3;
/// The saw at its lowest and highest, behind D30 and Q66, which is as straight as the ramp.
const SAW: (f32, f32) = (-2.002, 2.956);
/// The square's volts, down and up.
const SQUARE: (f32, f32) = (-2.566, 2.267);

/// R207 and C62, across the diodes.
const SOFT_S: f32 = 27e3 * 1e-9;
/// The diodes' curve is kept for so many volts that R207 alone would give, evenly from `-MOST` to `MOST`.
pub const ROUNDS: usize = 257;
const MOST: f32 = 16.0;
/// Places of the solved curve for one sample rate.
const FINE: usize = 1024;

/// The amplifier with the diodes and C62 across it. What goes in is what would come out with R207 alone.
#[derive(Clone)]
struct Rounded {
    /// C62's part in a step, by the trapezoidal rule.
    share: f32,
    /// What comes out for `y + share * (what goes back)`, from `-end` to `end`.
    out: Arc<[f32]>,
    end: f32,
    /// What came out, and what was left then to charge C62.
    was: [f32; 2],
}
impl Rounded {
    fn new(sr: f32) -> Self {
        let share = 0.5 / (sr * SOFT_S);
        let at = |i: usize| (MOST * (2.0 * i as f32 / (ROUNDS - 1) as f32 - 1.0), ROUND[i]);
        let sum = |i: usize| { let (u, y) = at(i); y + share * u };
        let end = sum(ROUNDS - 1).min(-sum(0));
        let mut i = 0;
        let out = (0..FINE).map(|k| {
            let x = end * (2.0 * k as f32 / (FINE - 1) as f32 - 1.0);
            while i + 2 < ROUNDS && sum(i + 1) < x { i += 1 }
            let part = (x - sum(i)) / (sum(i + 1) - sum(i));
            at(i).1 + (at(i + 1).1 - at(i).1) * part
        }).collect();
        Self { share, out, end, was: [0.0; 2] }
    }
    #[inline]
    fn next(&mut self, input: f32) -> f32 {
        let x = self.was[0] + self.share * (self.was[1] + input);
        let at = ((x / self.end + 1.0) * 0.5).clamp(0.0, 1.0) * (FINE - 1) as f32;
        let i = (at as usize).min(FINE - 2);
        let y = self.out[i] + (self.out[i + 1] - self.out[i]) * (at - i as f32);
        self.was = [y, input - (x - y) / self.share];
        y
    }
}

/// Two outputs on one row, each past its level knob, 0..1 of the volts, and its resistor.
#[inline]
fn mixed(volts: [f32; 2], levels: [f32; 2], ohms: [f32; 2]) -> f32 {
    let g: [f32; 2] = std::array::from_fn(|i| 1.0 / (ohms[i] + LEVEL * levels[i] * (1.0 - levels[i])));
    (volts[0] * levels[0] * g[0] + volts[1] * levels[1] * g[1]) / (g[0] + g[1])
}

/// Oscillator 1: a sine and a saw.
#[derive(Clone)]
pub struct First {
    wave: SineRamp,
    round: Rounded,
}
impl First {
    pub fn new(sr: f32, phase: f32) -> Self {
        Self { wave: SineRamp::new(&BENT, phase), round: Rounded::new(sr) }
    }
    /// As a new one, without taking memory.
    pub fn renew(&mut self, phase: f32) {
        (self.wave, self.round.was) = (SineRamp::new(&BENT, phase), [0.0; 2]);
    }
    /// Volts at its two level knobs. `dt`: frequency over sample rate. `shape`: 0..1.
    #[inline]
    pub fn waves(&mut self, dt: f32, shape: f32) -> [f32; 2] {
        let [bent, ramp] = self.wave.next(dt, 2.0 * shape - 1.0, 0.0);
        [self.round.next(bent) * (LEVEL / (LEVEL + 220.0)), SAW.0 + (SAW.1 - SAW.0) * 0.5 * (ramp + 1.0)]
    }
    /// Volts on its row.
    #[inline]
    pub fn next(&mut self, dt: f32, shape: f32, levels: [f32; 2]) -> f32 {
        mixed(self.waves(dt, shape), levels, [2.7e3, 3.3e3])
    }
    /// The steady voltage on its row.
    pub fn middle(&mut self, shape: f32, levels: [f32; 2]) -> f32 {
        let sine = self.wave.mean(2.0 * shape - 1.0, |u| {
            let at = ((u / MOST + 1.0) * 0.5).clamp(0.0, 1.0) * (ROUNDS - 1) as f32;
            let i = (at as usize).min(ROUNDS - 2);
            ROUND[i] + (ROUND[i + 1] - ROUND[i]) * (at - i as f32)
        });
        mixed([sine * (LEVEL / (LEVEL + 220.0)), 0.5 * (SAW.0 + SAW.1)], levels, [2.7e3, 3.3e3])
    }
}

/// Oscillators 2 and 3: a triangle and a square.
#[derive(Clone)]
pub struct Other(LeaningPair);
impl Other {
    pub fn second(phase: f32) -> Self { Self(LeaningPair::new(&TWO, &TWO_UP, phase)) }
    pub fn third(phase: f32) -> Self { Self(LeaningPair::new(&THREE, &THREE_UP, phase)) }
    /// Volts at its level knobs: the triangle and the square.
    #[inline]
    pub fn waves(&mut self, dt: f32, shape: f32) -> [f32; 2] {
        Self::volts(self.0.next(dt, 2.0 * shape - 1.0))
    }
    #[inline]
    fn volts([triangle, square]: [f32; 2]) -> [f32; 2] {
        [triangle, SQUARE.0 + (SQUARE.1 - SQUARE.0) * 0.5 * (square + 1.0)]
    }
    /// The steady voltages at its level knobs.
    pub fn middles(&mut self, shape: f32) -> [f32; 2] {
        Self::volts(self.0.means(2.0 * shape - 1.0))
    }
    /// Volts on oscillator 2's one row. `levels`: the triangle's and the square's.
    #[inline]
    pub fn next(&mut self, dt: f32, shape: f32, levels: [f32; 2]) -> f32 {
        mixed(self.waves(dt, shape), levels, [2.7e3; 2])
    }
    /// The steady voltage there.
    pub fn middle(&mut self, shape: f32, levels: [f32; 2]) -> f32 {
        mixed(self.middles(shape), levels, [2.7e3; 2])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use synth_dsp::{
        bench,
        circuit::{Circuit, GROUND, Node},
        folded::{KNOBS, POINTS, REACH},
        solver::{In, Out},
        steps::Steps,
    };

    const PLUS: f64 = 12.0;
    const MINUS: f64 = -9.0;
    /// Where the ramp turns round, from the whole oscillator in ngspice: at the top the switch turns over. Its fall overtakes the switch in oscillators 1 and 2, and ends only
    /// where the transistor that makes it has no volts left; oscillator 3's capacitor is 67 times as large and falls no further than to the switch's other end.
    const RAMP: [(f64, f64); 3] = [(0.605, 6.806), (0.61, 7.64), (2.18, 7.64)];
    /// What R227's 27 k becomes with the resistor across it that makes the triangle even with SHAPE in the middle.
    const PADDED: f64 = 18.3e3;
    const SATURATION: f64 = 1e-14;
    const VT: f64 = 0.02585;
    const GAIN: f64 = 200.0;
    const REVERSE: f64 = 2.0;

    fn diode(c: &mut Circuit, a: Node, k: Node) { c.diode(a, k, 2.5e-9, 1.75 * VT); }
    /// SHAPE's 10 k between the supplies.
    fn knob(c: &mut Circuit, plus: Node, minus: Node, wiper: Node, shape: f64) {
        c.resistor(plus, wiper, 10e3 * (1.0 - shape) + 1.0);
        c.resistor(minus, wiper, 10e3 * shape + 1.0);
    }
    fn npn(c: &mut Circuit, base: Node, collector: Node, emitter: Node) { c.npn(base, collector, emitter, SATURATION, GAIN, REVERSE); }
    fn pnp(c: &mut Circuit, base: Node, collector: Node, emitter: Node) { c.pnp(base, collector, emitter, SATURATION, GAIN, REVERSE); }

    /// Outputs: the amplifier's volts, its summing point's, those of the folding transistor's collector, and SHAPE's.
    fn first(shape: f64) -> Steps<1> {
        let mut c = Circuit::default();
        let (ramp, plus, minus) = (c.source(), c.source(), c.source());
        let mut n = || c.node();
        let [w, x, e69, c69, s, e70, b71, b72, o, x1, x2, x3] = [(); 12].map(|_| n());
        knob(&mut c, plus, minus, w, shape);
        c.diode(ramp, x, 1e-6, VT);
        c.resistor(x, minus, 4.7e3);
        // the way to the saw's follower
        c.resistor(x, minus, 57e3);
        c.resistor(plus, e69, 9.1e3);
        pnp(&mut c, x, c69, e69);
        c.resistor(c69, minus, 22e3);
        c.resistor(c69, s, 15e3);
        c.resistor(s, minus, 47e3);
        c.resistor(w, s, 68e3);
        npn(&mut c, s, plus, e70);
        npn(&mut c, b71, b72, e70);
        c.resistor(b71, GROUND, 10e3);
        c.resistor(e70, minus, 5.6e3);
        c.resistor(plus, b72, 1e3);
        pnp(&mut c, b72, o, plus);
        c.resistor(o, minus, 2.7e3);
        c.resistor(o, s, 27e3);
        for (a, k) in [(o, x1), (x1, x2), (x2, x3), (x3, s)] { for (a, k) in [(a, k), (k, a)] { diode(&mut c, a, k) } }
        c.resistor(o, x2, 68e3);
        // C62 steadies the amplifier's loop; here only the volts at rest are taken
        c.capacitor(o, s, 1e-9);
        for x in [x1, x3] { c.resistor(x, GROUND, 1e9) }
        c.resistor(o, GROUND, 5.22e3);
        Steps::new(&c, &[ramp, plus, minus].map(In::Volts), &[o, s, c69, w].map(|n| Out::Volts(n, GROUND)), 1e3).expect("every node is held")
    }
    /// Outputs: the triangle, the square, and the volts that both are made of.
    fn other(third: bool, shape: f64) -> Steps<1> {
        let (into, down) = if third { (12e3, 15e3) } else { (15e3, PADDED) };
        let mut c = Circuit::default();
        let (ramp, plus, minus) = (c.source(), c.source(), c.source());
        let mut n = || c.node();
        let [w, s, e83, b85, v, e86, c86, c87, out, b88, c88, b89, c89, square] = [(); 14].map(|_| n());
        knob(&mut c, plus, minus, w, shape);
        c.resistor(ramp, s, into);
        c.resistor(s, minus, down);
        c.resistor(s, w, 36e3);
        npn(&mut c, s, plus, e83);
        npn(&mut c, GROUND, b85, e83);
        c.resistor(e83, minus, 8.2e3);
        c.resistor(plus, b85, 1.8e3);
        pnp(&mut c, b85, v, plus);
        c.capacitor(v, b85, 330e-12);
        c.resistor(v, s, 18e3);
        c.resistor(v, minus, 2.7e3);
        // the fold
        c.resistor(plus, e86, 15e3);
        pnp(&mut c, v, c86, e86);
        c.resistor(c86, minus, 33e3);
        c.resistor(c86, GROUND, 27e3);
        c.resistor(plus, c87, 470.0);
        npn(&mut c, c86, c87, out);
        c.resistor(out, minus, 2.7e3);
        c.resistor(out, GROUND, LEVEL as f64);
        // the square
        c.resistor(v, b88, 10e3);
        c.resistor(b88, minus, 36e3);
        npn(&mut c, b88, c88, GROUND);
        c.resistor(plus, c88, 3.9e3);
        c.resistor(c88, b89, 2.2e3);
        c.resistor(b89, minus, 8.2e3);
        c.resistor(plus, c89, 470.0);
        npn(&mut c, b89, c89, square);
        c.resistor(square, minus, 2.7e3);
        c.resistor(square, GROUND, LEVEL as f64);
        Steps::new(&c, &[ramp, plus, minus].map(In::Volts), &[out, square, v].map(|n| Out::Volts(n, GROUND)), 1e3).expect("every node is held")
    }

    /// Heights are solved this finely, and from this far below the ramp's start.
    const HEIGHTS: usize = 512;
    const BELOW: usize = 200;
    const ABOVE: usize = (HEIGHTS as f32 * REACH) as usize;
    /// What the circuit puts out at each height from `-BELOW` to `ABOVE`.
    fn swept(mut steps: Steps<1>, ramp: (f64, f64), outs: usize) -> Vec<[f64; 4]> {
        let volts = |h: i64| ramp.0 + (ramp.1 - ramp.0) * h as f64 / HEIGHTS as f64;
        // switches on, a little at a time
        for k in 1..=200 {
            for (i, x) in [volts(-(BELOW as i64)), PLUS, MINUS].into_iter().enumerate() { steps.input(i, 0, x * k as f64 / 200.0) }
            steps.process();
        }
        (-(BELOW as i64)..=ABOVE as i64).map(|h| {
            steps.input(0, 0, volts(h));
            let missed = steps.missed;
            for _ in 0..8 { steps.process() }
            assert!(steps.missed == missed, "height {h}");
            std::array::from_fn(|i| if i < outs { steps.output(i)[0] } else { 0.0 })
        }).collect()
    }
    fn place(i: usize) -> f64 { i as f64 / (KNOBS - 1) as f64 }

    /// `WRITE=1` writes it anew.
    #[test]
    fn the_table_is_the_circuits() {
        let mut text = String::from("//! Made by `the_table_is_the_circuits` in `oscillators.rs`: change that instead.\nuse synth_dsp::folded::{Edges, Table};\n");
        let list = |y: &[f64]| y.iter().map(|y| format!("{y:.5}")).collect::<Vec<_>>().join(", ");
        let row = |(fold, sides): (f64, [[f64; POINTS]; 2])| format!("    ({fold:.5}, [{}],\n        [{}]),\n", list(&sides[0]), list(&sides[1]));
        // oscillator 1: what would come out with R207 alone, and what comes out for it
        let (mut bent, mut curve) = (String::new(), Vec::new());
        for i in 0..KNOBS {
            let y = swept(first(place(i)), RAMP[0], 4);
            let alone: Vec<f64> = y.iter().map(|[_, s, c69, w]| -27e3 * ((c69 - s) / 15e3 + (w - s) / 68e3 + (MINUS - s) / 47e3)).collect();
            curve.extend(y.iter().zip(&alone).map(|(y, u)| (*u, y[0])));
            bent += &row(bench::folded(&alone, BELOW + HEIGHTS / 4..BELOW + HEIGHTS * 3 / 4, BELOW, HEIGHTS));
        }
        curve.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("R207 alone would give {:.2} to {:.2} V", curve[0].0, curve[curve.len() - 1].0);
        let round: Vec<f64> = (0..ROUNDS).map(|i| {
            let u = MOST as f64 * (2.0 * i as f64 / (ROUNDS - 1) as f64 - 1.0);
            let at = curve.partition_point(|c| c.0 < u).clamp(1, curve.len() - 1);
            // the curve's ends go on level
            let (a, b) = (curve[at - 1], curve[at]);
            a.1 + (b.1 - a.1) * ((u - a.0) / (b.0 - a.0).max(1e-9)).clamp(0.0, 1.0)
        }).collect();
        text += &format!("\n#[rustfmt::skip]\npub static BENT: Table = [\n{bent}];\n\n#[rustfmt::skip]\npub static ROUND: [f32; super::oscillators::ROUNDS] = [{}];\n", list(&round));
        for (name, third) in [("TWO", false), ("THREE", true)] {
            let (mut table, mut edges) = (String::new(), String::new());
            for i in 0..KNOBS {
                let y = swept(other(third, place(i)), RAMP[1 + third as usize], 3);
                let triangle: Vec<f64> = y.iter().map(|y| y[0]).collect();
                let top = (0..y.len()).max_by(|a, b| triangle[*a].total_cmp(&triangle[*b])).unwrap();
                table += &row(bench::folded(&triangle, top - 8..top + 8, BELOW, HEIGHTS));
                // a straight line through a quarter and three quarters of the way up
                let at = |share: f64| {
                    let volts = SQUARE.0 as f64 + (SQUARE.1 - SQUARE.0) as f64 * share;
                    let k = y.iter().position(|y| y[1] > volts).unwrap_or_else(|| panic!("{name}, SHAPE {}: the square stays down", place(i)));
                    assert!(k > 0, "{name}, SHAPE {}: the square is up from the start", place(i));
                    (k as f64 - 1.0 + (volts - y[k - 1][1]) / (y[k][1] - y[k - 1][1]) - BELOW as f64) / HEIGHTS as f64
                };
                let (a, b) = (at(0.25), at(0.75));
                edges += &format!("({:.5}, {:.5}), ", 1.5 * a - 0.5 * b, 1.5 * b - 0.5 * a);
            }
            text += &format!("\n#[rustfmt::skip]\npub static {name}: Table = [\n{table}];\n\n#[rustfmt::skip]\npub static {name}_UP: Edges = [{}];\n", edges.trim_end_matches(", "));
        }
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/oscillators_table.rs");
        if std::env::var_os("WRITE").is_some() { return std::fs::write(path, text).unwrap() }
        // another computer's last digit may differ
        let numbers = |s: &str| s.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).filter_map(|s| s.parse::<f64>().ok()).collect::<Vec<_>>();
        let (new, old) = (numbers(&text), numbers(&std::fs::read_to_string(path).unwrap()));
        assert!(new.len() == old.len() && new.iter().zip(&old).all(|(a, b)| (a - b).abs() < 5e-5), "run this test with WRITE=1");
    }
    /// The first three harmonics of a cycle, in volts.
    fn parts(y: &[f32; 48]) -> [f64; 3] {
        std::array::from_fn(|n| {
            let part = |f: fn(f64) -> f64| y.iter().enumerate().map(|(i, y)| *y as f64 * f(std::f64::consts::TAU * (n + 1) as f64 * i as f64 / 48.0)).sum::<f64>() / 24.0;
            part(f64::cos).hypot(part(f64::sin))
        })
    }
    /// Means and first harmonics in volts, against the whole oscillators in ngspice (`scripts/vcs3_oscillator_circuit.py waves`).
    #[test]
    fn the_waves_are_those_of_the_whole_oscillators() {
        for (o, which, shape, mean, want) in [
            (1, 0, 0.0, 1.71, [0.221, 0.074, 0.053]), (1, 0, 0.25, 1.11, [0.931, 0.365, 0.144]), (1, 0, 0.5, -0.01, [1.591, 0.012, 0.008]),
            (1, 1, 0.5, 0.48, [1.580, 0.790, 0.526]), (1, 0, 0.75, -1.13, [0.973, 0.379, 0.147]), (1, 0, 1.0, -1.76, [0.232, 0.083, 0.060]),
            (2, 0, 0.1, -0.94, [2.502, 1.246, 0.829]), (2, 1, 0.1, -2.41, [0.293, 0.287, 0.282]), (2, 0, 0.25, 0.25, [2.360, 0.984, 0.516]),
            (2, 1, 0.25, -1.5, [1.950, 1.499, 0.894]), (2, 0, 0.5, 0.99, [1.631, 0.023, 0.176]), (2, 1, 0.5, -0.07, [3.061, 0.133, 1.006]),
            (2, 0, 0.75, 0.32, [2.390, 0.898, 0.438]), (2, 1, 0.75, 1.36, [1.716, 1.417, 0.989]), (2, 0, 0.9, -0.88, [2.640, 1.312, 0.871]),
            (3, 0, 0.1, -0.54, [2.433, 1.211, 0.803]), (3, 1, 0.1, -2.21, [0.696, 0.672, 0.639]), (3, 0, 0.25, 0.53, [2.188, 0.787, 0.367]),
            (3, 1, 0.25, -1.27, [2.277, 1.519, 0.602]), (3, 0, 0.5, 1.03, [1.618, 0.037, 0.200]), (3, 1, 0.5, 0.19, [2.991, 0.642, 0.807]),
            (3, 0, 0.75, 0.08, [2.460, 1.092, 0.622]), (3, 1, 0.75, 1.66, [1.179, 1.085, 0.939]), (3, 0, 0.9, -1.31, [2.567, 1.279, 0.851]),
        ] {
            let y = cycle(o, shape, if o == 3 { 20.0 } else { 262.0 })[which];
            let (got, middle) = (parts(&y), y.iter().map(|y| *y as f64).sum::<f64>() / 48.0);
            println!("{o} {which} {shape}: {middle:.2} for {mean}, {got:.3?} for {want:?}");
            assert!((middle - mean).abs() < 0.05 && got.iter().zip(&want).all(|(a, b)| (a - b).abs() < 0.04), "oscillator {o}, {which}, SHAPE {shape}");
        }
    }
    #[test]
    fn a_waves_middle_is_known_ahead() {
        for i in 0..=10 {
            let shape = i as f32 / 10.0;
            let mean = |o: usize, w: usize| cycle(o, shape, 262.0)[w].iter().sum::<f32>() / 48.0;
            let one = First::new(96000.0, 0.0).middle(shape, [1.0, 0.0]);
            // the other output's resistor halves it
            assert!((one - mean(1, 0) * 3.3 / 6.0).abs() < 0.01, "sine, SHAPE {shape}: {one}");
            for (o, mut it) in [(2, Other::second(0.0)), (3, Other::third(0.0))] {
                let got = it.middles(shape);
                for w in 0..2 { assert!((got[w] - mean(o, w)).abs() < 0.03, "oscillator {o}, {w}, SHAPE {shape}: {got:?}") }
            }
        }
    }
    #[test]
    fn moving_shape_on_high_notes_leaves_no_spikes() {
        for hz in [2093.0, 8372.0, 12543.0] {
            let still = |shape: f32| {
                let mut o = Other::second(0.0);
                (0..96000).map(|_| o.waves(hz / 96000.0, shape)[1]).fold((0.0f32, 0.0f32), |(a, b), y| (a.min(y), b.max(y)))
            };
            let ends = [0.3, 0.5, 0.7].map(still).into_iter().fold((0.0f32, 0.0f32), |e, x| (e.0.min(x.0), e.1.max(x.1)));
            let mut o = Other::second(0.0);
            for i in 0..960_000 {
                let turn = (i as f32 / 48000.0).fract();
                let y = o.waves(hz / 96000.0, 0.3 + 0.8 * turn.min(1.0 - turn))[1];
                assert!(y > ends.0 - 0.15 && y < ends.1 + 0.15, "{y} V at {hz} Hz, {ends:?} at rest");
            }
        }
    }
    #[test]
    fn the_square_follows_shape_when_it_jumps() {
        for hz in [262.0, 1047.0, 4187.0] { for (from, to) in [(0.0, 1.0), (1.0, 0.0), (0.05, 0.95), (0.0, 0.9), (0.3, 0.7)] {
            let mean = |o: &mut Other| (0..9600).map(|_| o.waves(hz / 96000.0, to)[1]).sum::<f32>() / 9600.0;
            let (mut jumps, mut stays) = (Other::second(0.0), Other::second(0.0));
            for _ in 0..1000 { jumps.waves(hz / 96000.0, from); stays.waves(hz / 96000.0, to); }
            // a cycle of 262 Hz to get there
            for _ in 0..400 { jumps.waves(hz / 96000.0, to); }
            let (a, b) = (mean(&mut jumps), mean(&mut stays));
            assert!((a - b).abs() < 0.06, "{from} to {to} at {hz} Hz: {a} V for {b}");
        } }
    }
    /// C62 takes a high sine's edge off: ngspice's first two harmonics at 5 kHz.
    #[test]
    fn a_high_sine_is_softer() {
        for (shape, want) in [(0.0, [0.214, 0.064]), (0.25, [0.798, 0.224]), (0.5, [1.415, 0.005]), (0.75, [0.834, 0.237]), (1.0, [0.223, 0.073])] {
            let got = parts(&cycle(1, shape, 5000.0)[0]);
            println!("{shape}: {got:.3?} for {want:?}");
            assert!((got[0] / want[0] - 1.0).abs() < 0.04 && (got[1] - want[1]).abs() < 0.02, "SHAPE {shape}: {got:?}");
        }
    }
    #[test]
    fn little_of_the_waves_folds_back() {
        const SR: f64 = 96000.0;
        for hz in [2093.0, 4187.0] { for shape in [0.0, 0.2, 0.5, 0.8, 1.0] {
            let (mut one, mut two) = (First::new(SR as f32, 0.0), Other::second(0.0));
            let y: Vec<[f32; 4]> = (0..2 * SR as usize).map(|_| {
                let ([a, b], [c, d]) = (one.waves((hz / SR) as f32, shape), two.waves((hz / SR) as f32, shape));
                [a, b, c, d]
            }).collect();
            for (w, name) in ["sine", "saw", "triangle", "square"].iter().enumerate() {
                let volts = |f: f64| {
                    let (mut re, mut im) = (0.0, 0.0);
                    for (i, y) in y[SR as usize..].iter().enumerate() { let (s, c) = (std::f64::consts::TAU * f * i as f64 / SR).sin_cos(); re += y[w] as f64 * c; im += y[w] as f64 * s }
                    2.0 * re.hypot(im) / SR
                };
                let half = (0.5 * SR / hz) as usize;
                let worst = (half + 1..2 * half).map(|n| (SR - n as f64 * hz).abs()).filter(|f| *f < 20e3).map(volts).fold(0.0, f64::max);
                let most = if w == 0 { -78.0 } else { -43.0 };
                assert!(20.0 * worst.log10() < most, "{name} at {hz} Hz, SHAPE {shape}: {:.0} dB of a volt", 20.0 * worst.log10());
            }
        } }
    }
    /// `cargo test -p gride71 print_the_waves -- --ignored --nocapture`: 48 moments of a cycle, for `scripts/vcs3_oscillator_circuit.py beside`.
    #[test]
    #[ignore = "a listing"]
    fn print_the_waves() {
        for (o, hz) in [(1, 262.0), (1, 5000.0), (2, 262.0), (2, 5000.0), (3, 20.0)] { for shape in [0.0, 0.1, 0.25, 0.4, 0.5, 0.6, 0.75, 0.9, 1.0] { for (which, y) in cycle(o, shape, hz).iter().enumerate() {
            println!("wave {o} {hz} {shape} {which} {}", y.map(|y| format!("{y:.4}")).join(" "));
        } } }
    }
    /// 48 moments of a cycle, from the first 96th of it on: read from many cycles of a tone that isn't in step with the samples.
    fn cycle(o: usize, shape: f32, hz: f64) -> [[f32; 48]; 2] {
        const SR: f64 = 96000.0;
        let dt = (hz / SR) as f32;
        let (mut one, mut other) = (First::new(SR as f32, 0.0), if o == 3 { Other::third(0.0) } else { Other::second(0.0) });
        let (mut sums, mut n) = ([[0.0f64; 48]; 2], [0.0f64; 48]);
        for i in 1..(4.0 * SR) as usize {
            let y = if o == 1 { one.waves(dt, shape) } else { other.waves(dt, shape) };
            // one sample late
            let at = (i as f64 - 1.0) * dt as f64;
            let slot = (at.fract() * 48.0) as usize;
            if at > 3.0 { n[slot] += 1.0; for w in 0..2 { sums[w][slot] += y[w] as f64 } }
        }
        std::array::from_fn(|w| std::array::from_fn(|i| (sums[w][i] / n[i]) as f32))
    }
}
