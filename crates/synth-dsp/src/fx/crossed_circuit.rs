//! The parts of a studio chorus that gives each side the other's delayed sound: the circuits round each side's delay chip, its compressor and its expander, what mixes both sides, and
//! what moves the clocks. `notes/chorus-r79.md` has the sources, and `scripts/crossed_circuit.py` the same in ngspice. Left is the first of two everywhere.
use crate::{bucket::{Buckets, Chip}, circuit::{Circuit, Filter, GROUND, Node}, compander::{Compressor, Expander, Parts}};

/// The transistors are of a kind with a gain of 200 to 400.
const GAIN: f64 = 300.0;
/// Both halves of a side's NE570 have 0.22 uF at the rectifier, and two resistors of 47 k that hold the amplifier at 7.4 V of 14; it stops a volt from either end, which is an assumption.
const SQUEEZE: Parts = Parts { rectifier: 0.22e-6, input: 10e-6, rest: [47e3, 10e-6], offset: 0.9e-3, rails: [-6.4, 5.6] };
const SPREAD: Parts = Parts { input: 4.7e-6, ..SQUEEZE };
/// Kilohms that an expander asks for: 10 and 20 side by side.
const EXPANDER_OHMS: f64 = 6667.0;
/// The transistor that lets the effect into the output amplifier, when it is on. An assumption, for a 2SK30A.
const SWITCH_OHMS: f64 = 300.0;

/// Two resistors of 12 k and two capacitors round a follower, which has `ohms` to -14 V or to ground and carries `amps`.
fn smooth(c: &mut Circuit, from: Node, [round, base_farads]: [f64; 2], ohms: f64, amps: f64) -> Node {
    let (a, base) = (c.node(), c.node());
    c.resistor(from, a, 12e3);
    c.resistor(a, base, 12e3);
    c.capacitor(base, GROUND, base_farads);
    let out = follower(c, base, ohms, amps);
    c.capacitor(a, out, round);
    out
}
fn follower(c: &mut Circuit, base: Node, ohms: f64, amps: f64) -> Node {
    let emitter = c.node();
    c.transistor(base, GROUND, emitter, amps, GAIN);
    c.resistor(emitter, GROUND, ohms);
    emitter
}

/// From the jack to the dry sound, turned over, and, with more treble and turned back, to the compressor.
fn before(rate: f64) -> Filter<1, 2> {
    let mut c = Circuit::default();
    let jack = c.source();
    let [a, minus, dry, d, e, lifting, lifted, squeezed] = std::array::from_fn(|_| c.node());
    // the amplifiers before this one give 0.753 of the jack's volts, which its 10 k make up for here
    c.capacitor(jack, a, 10e-6 * 0.753);
    c.resistor(a, minus, 10e3 / 0.753);
    c.resistor(minus, dry, 13.6e3);
    c.amplifier(GROUND, minus, dry);
    c.capacitor(dry, d, 3.3e-9);
    c.resistor(d, lifting, 47e3);
    c.capacitor(dry, e, 47e-9);
    c.resistor(e, lifting, 220e3);
    c.resistor(lifting, lifted, 22e3);
    c.capacitor(lifting, lifted, 47e-12);
    c.amplifier(GROUND, lifting, lifted);
    c.capacitor(lifted, squeezed, 4.7e-6);
    c.resistor(squeezed, GROUND, 20e3);
    c.build([jack], [dry, squeezed], rate)
}
/// From the compressor to the chip.
fn between(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let small = c.source();
    let first = smooth(&mut c, small, [4.7e-9, 330e-12], 12e3, 1.7e-3);
    let second = smooth(&mut c, first, [1.8e-9, 1.2e-9], 22e3, 0.9e-3);
    let (a, chip) = (c.node(), c.node());
    c.capacitor(second, a, 1e-6);
    c.resistor(a, chip, 4.7e3);
    c.capacitor(chip, GROUND, 1e-9);
    // 100 k and the bias trimmer, about in its middle
    c.resistor(chip, GROUND, 105e3);
    c.build([small], [chip], rate)
}
/// From the chip to the expander.
fn after(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let chip = c.source();
    let [a, plus, b, minus, louder, d, load] = std::array::from_fn(|_| c.node());
    c.capacitor(chip, a, 47e-9);
    c.resistor(a, plus, 1e3);
    c.resistor(plus, GROUND, 100e3);
    c.capacitor(plus, GROUND, 220e-12);
    c.capacitor(GROUND, b, 1e-6);
    c.resistor(b, minus, 10e3);
    c.resistor(minus, louder, 4.7e3);
    c.amplifier(plus, minus, louder);
    let first = smooth(&mut c, louder, [5.6e-9, 330e-12], 12e3, 1.1e-3);
    c.resistor(first, d, 12e3);
    c.capacitor(d, GROUND, 2.7e-9);
    let out = smooth(&mut c, d, [4.7e-9, 330e-12], 22e3, 0.58e-3);
    c.capacitor(out, load, 4.7e-6);
    c.resistor(load, GROUND, EXPANDER_OHMS);
    c.build([chip], [out], rate)
}
/// From the expander to the delayed sound: takes back the treble that was added, turned over.
fn lowered(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let big = c.source();
    let [a, held, d, minus, e, f, wet] = std::array::from_fn(|_| c.node());
    // 330 pF beside the 20 k in the expander
    c.resistor(big, a, 20e3);
    c.capacitor(a, GROUND, 330e-12);
    c.amplifier(a, held, held);
    c.capacitor(held, d, 47e-9);
    c.resistor(d, minus, 47e3);
    c.resistor(minus, wet, 680e3);
    c.resistor(minus, e, 330e3);
    c.capacitor(e, wet, 47e-9);
    c.resistor(minus, f, 47e3);
    c.capacitor(f, wet, 3.3e-9);
    c.capacitor(minus, wet, 150e-12);
    c.amplifier(GROUND, minus, wet);
    c.build([big], [wet], rate)
}

/// One output, turned over: the dry sound, its bass once more, the other side's delayed sound and, upside down, its own, with `more` of that for
/// button 4.
fn mixed(more: bool, rate: f64) -> Filter<3, 1> {
    let mut c = Circuit::default();
    let [dry, own, other] = std::array::from_fn(|_| c.source());
    let [join, minus, out, a, turning, turned, b, d, e, base, f, g] = std::array::from_fn(|_| c.node());
    c.resistor(own, a, 22e3);
    c.capacitor(a, turning, 15e-9);
    c.resistor(turning, turned, if more { 21.8e3 } else { 6.8e3 });
    c.amplifier(GROUND, turning, turned);
    c.capacitor(turned, b, 27e-9);
    c.resistor(b, join, 10e3);
    c.capacitor(other, d, 0.1e-6);
    c.resistor(d, join, 10e3);
    c.resistor(dry, e, 47e3);
    c.capacitor(e, GROUND, 15e-9);
    c.resistor(e, base, 2.2e3);
    let bass = follower(&mut c, base, 12e3, 1.1e-3);
    c.capacitor(bass, f, 0.47e-6);
    c.resistor(f, join, 47e3);
    c.resistor(join, out, 22e3);
    c.resistor(join, minus, SWITCH_OHMS);
    c.capacitor(dry, g, 1e-6);
    c.resistor(g, minus, 10e3);
    c.resistor(minus, out, 10e3);
    c.capacitor(minus, out, 47e-12);
    c.amplifier(GROUND, minus, out);
    c.build([dry, own, other], [out], rate)
}

/// From a jack to that side's delayed sound.
struct Side {
    before: Filter<1, 2>,
    compressor: Compressor,
    /// 10 pF across the compressor: siemens in one sample, and its volts.
    across: [f32; 2],
    between: Filter<1, 1>,
    chip: Buckets<1>,
    after: Filter<1, 1>,
    expander: Expander,
    lowered: Filter<1, 1>,
}
impl Side {
    /// The dry sound and the delayed one.
    #[inline]
    fn process(&mut self, jack: f32, clock: f64) -> [f32; 2] {
        let [dry, x] = self.before.process([jack]);
        let [siemens, held] = self.across;
        let small = self.compressor.beside(x, |v| [siemens * (v - held), siemens]);
        self.across[1] = small;
        let [into] = self.between.process([small]);
        let [out] = self.chip.out(clock);
        self.chip.put([into]);
        let [out] = self.after.process([out]);
        let big = self.expander.process(out);
        let [wet] = self.lowered.process([big]);
        [dry, wet]
    }
}
pub(super) struct Sides([Side; 2]);
impl Sides {
    pub(super) fn new(rate: f64) -> Self {
        Self([0; 2].map(|_| Side {
            before: before(rate),
            compressor: Compressor::new(&SQUEEZE, rate),
            across: [(10e-12 * rate) as f32, 0.0],
            between: between(rate),
            chip: Buckets::new(&Chip::MN3007, rate),
            after: after(rate),
            expander: Expander::new(&SPREAD, rate),
            lowered: lowered(rate),
        }))
    }
    /// Both dry sounds and both delayed ones.
    #[inline]
    pub(super) fn process(&mut self, jacks: [f32; 2], clocks: [f64; 2]) -> [[f32; 2]; 2] {
        let [a, b] = std::array::from_fn(|i| self.0[i].process(jacks[i], clocks[i]));
        [[a[0], b[0]], [a[1], b[1]]]
    }
    pub(super) fn clear(&mut self) {
        for s in &mut self.0 {
            for f in [&mut s.between, &mut s.after, &mut s.lowered] { f.reset() }
            s.before.reset();
            s.compressor.clear();
            s.across[1] = 0.0;
            s.chip.clear();
            s.expander.clear();
        }
    }
    pub(super) fn renew(&mut self) {
        self.clear();
        for s in &mut self.0 { s.chip.renew() }
    }
    #[cfg(test)]
    pub(super) fn clock_for(&self, delay: f64) -> f64 {
        self.0[0].chip.clock_for(delay)
    }
}

/// What the amplifiers at either end can give, with 14 V either way.
pub(super) const MOST_V: f32 = 12.5;
/// Seconds from one way of wiring the outputs to the other: the original's transistors open and close over 1 megohm and 0.1 uF.
const FADE_S: f64 = 0.02;
/// Both outputs, without and with more of a side's own delayed sound, and how much is heard of the latter.
pub(super) struct Mixer {
    sides: [[Filter<3, 1>; 2]; 2],
    more: f32,
    step: f32,
}
impl Mixer {
    pub(super) fn new(rate: f64) -> Self {
        Self { sides: [0; 2].map(|_| [false, true].map(|m| mixed(m, rate))), more: 0.0, step: (1.0 / (FADE_S * rate)) as f32 }
    }
    /// After silence: button 4 is in or out at once.
    pub(super) fn settle(&mut self, more: bool) {
        let goal = more as u8 as f32;
        for [less, much] in &mut self.sides {
            if self.more == 0.0 && more { much.take_over(less) } else if self.more == 1.0 && !more { less.take_over(much) }
        }
        self.more = goal;
    }
    #[inline]
    pub(super) fn process(&mut self, dry: [f32; 2], wet: [f32; 2], more: bool) -> [f32; 2] {
        let goal = more as u8 as f32;
        if self.more != goal {
            for [less, much] in &mut self.sides {
                // the one that starts goes on from where the other's capacitors are
                if self.more == 0.0 { much.take_over(less) } else if self.more == 1.0 { less.take_over(much) }
            }
            self.more = if more { (self.more + self.step).min(1.0) } else { (self.more - self.step).max(0.0) };
        }
        std::array::from_fn(|i| {
            let x = [dry[i], wet[i], wet[1 - i]];
            let [less, much] = &mut self.sides[i];
            let a = if self.more < 1.0 { less.process(x)[0] } else { 0.0 };
            let b = if self.more > 0.0 { much.process(x)[0] } else { 0.0 };
            (a + self.more * (b - a)).clamp(-MOST_V, MOST_V)
        })
    }
    pub(super) fn clear(&mut self) {
        for m in self.sides.iter_mut().flatten() { m.reset() }
    }
}

/// What the comparator gives either way: the volts with which the printed 6.8 V of the triangle come out.
const SQUARE: f64 = 12.7;
/// Two ohms on the way from the square to the integrator, for buttons 3 and 4, and for 1 and 2, which come before them. Behind is 3.9 k to ground, with 1 megohm beside it.
const TO_LOW: f64 = 100e3;
const TO_HIGH: f64 = 33e3;
const LOW: f64 = 3.885e3;
/// From the first of those places back to the comparator, which has 15 k to the triangle.
const BACK: f64 = 56e3;
const FROM_TRIANGLE: f64 = 15e3;
/// 1 megohm and 0.1 uF.
const INTEGRATOR_S: f64 = 0.1;

/// A triangle, and the two delays made of it.
#[derive(Clone, Copy)]
pub(super) struct Modulator {
    seconds: f64,
    triangle: f64,
    square: f64,
}
impl Modulator {
    pub(super) fn new(rate: f64) -> Self {
        Self { seconds: 1.0 / rate, triangle: 0.0, square: SQUARE }
    }
    /// The seconds that the left and the right chip take. Button 1 puts 3.9 k more before both oscillators.
    #[inline]
    pub(super) fn step(&mut self, buttons: u8) -> [f64; 2] {
        let v = self.volts(buttons);
        let curve = if buttons & 1 == 1 { &NARROW } else { &WIDE };
        [delay(curve, v), delay(curve, -v)]
    }
    /// The triangle: 1 and 2 set how far it goes, 3 and 4 how fast; with one of each, both do.
    #[inline]
    pub(super) fn volts(&mut self, buttons: u8) -> f64 {
        let (wide, fast) = (buttons & 3 != 0, buttons & 12 != 0);
        // with no button the square goes nowhere, and the triangle runs down through the same resistors
        let (drive, back) = match (wide, fast) {
            (_, true) => (self.square * LOW / (LOW + TO_LOW), if wide { BACK } else { BACK + TO_HIGH }),
            (true, false) => (self.square * LOW / (LOW + TO_LOW + TO_HIGH), BACK),
            _ => (self.triangle * LOW / (LOW + TO_LOW + TO_HIGH + BACK + FROM_TRIANGLE), f64::INFINITY),
        };
        self.triangle -= drive / INTEGRATOR_S * self.seconds;
        if back.is_finite() {
            let top = SQUARE * FROM_TRIANGLE / back;
            if self.triangle * self.square.signum() < -top { self.square = -self.square }
        }
        self.triangle
    }
}

/// Milliseconds that a chip takes: with no volts, more for each volt, and for each volt squared. The oscillators run far too fast to be solved here: this goes within 0.01 ms through what
/// `scripts/crossed_circuit.py clock` makes of them in ngspice, where the volts at which their gates turn are fitted to the printed delays.
type Curve = [f64; 3];
const NARROW: Curve = [10.42, -0.4871, -0.00367];
const WIDE: Curve = [7.57, -0.7271, -0.00612];
#[inline]
fn delay([rest, slope, bend]: &Curve, volts: f64) -> f64 {
    1e-3 * (rest + volts * (slope + volts * bend))
}
