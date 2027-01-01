//! The parts of a chorus with two delay chips on clocks that move in opposite directions, a compressor before them and an expander after each: the circuits between the chips, the
//! limiter round the compressor, and what moves the clocks. `notes/chorus-bo85.md` has the sources, and `scripts/dimension_circuit.py` the same in ngspice.
use crate::{bucket::{Buckets, Chip}, circuit::{Circuit, Filter, GROUND, Node}, compander::{Compressor, Expander, Parts}};

/// Every follower's emitter rests at about 3.9 V on 10 kilohms. The transistors are of a kind with a gain of 200 to 400.
const FOLLOWER: f64 = 0.39e-3;
const GAIN: f64 = 300.0;
/// The capacitor at each rectifier; one half of a chip like any other.
const PARTS: Parts = Parts { rectifier: 0.47e-6, input: 10e-6, rest: [10e3, 10e-6], offset: 0.9e-3, rails: [-2.0, 5.0] };
/// The delay chips at 6.7 V. Their data sheet has a window at 5 V, and lets twice as much in at 10; this is on the line between.
const CHIP: Chip = Chip { window: 1.3, ..Chip::MN3207 };
/// The bias trimmer's wiper, about in the middle, behind 100 k.
const BIAS_OHMS: f64 = 125e3;
/// Kilohms that an expander asks for: 10 and 20 side by side.
const EXPANDER_OHMS: f64 = 6667.0;

fn follower(c: &mut Circuit, base: Node) -> Node {
    let emitter = c.node();
    c.transistor(base, GROUND, emitter, FOLLOWER, GAIN);
    c.resistor(emitter, GROUND, 10e3);
    emitter
}
/// Three resistors and three capacitors round a follower, before and after each chip.
fn smooth(c: &mut Circuit, from: Node) -> Node {
    let [a, b, base] = std::array::from_fn(|_| c.node());
    c.resistor(from, a, 10e3);
    c.capacitor(a, GROUND, 470e-12);
    c.resistor(a, b, 10e3);
    c.resistor(b, base, 10e3);
    c.capacitor(base, GROUND, 220e-12);
    let out = follower(c, base);
    c.capacitor(b, out, 1.8e-9);
    out
}

/// From the jack to the sound with more treble, turned over, which is also the dry one, and to the compressor.
fn before(rate: f64) -> Filter<1, 2> {
    let mut c = Circuit::default();
    let jack = c.source();
    let [a, b, buffered, d, minus, dry, e, squeezed] = std::array::from_fn(|_| c.node());
    c.resistor(jack, a, 10e3);
    c.capacitor(a, b, 47e-9);
    c.resistor(b, GROUND, 1e6);
    c.amplifier(b, buffered, buffered);
    c.resistor(buffered, minus, 47e3);
    c.capacitor(buffered, d, 4.7e-9);
    c.resistor(d, minus, 10e3);
    c.resistor(minus, dry, 33e3);
    c.capacitor(minus, dry, 100e-12);
    // switched in with the effect: the dry sound gets quieter
    c.resistor(minus, e, 100e3);
    c.capacitor(e, dry, 1e-6);
    c.amplifier(GROUND, minus, dry);
    c.capacitor(dry, squeezed, 10e-6);
    c.resistor(squeezed, GROUND, 20e3);
    c.build([jack], [dry, squeezed], rate)
}
/// From the compressor to either chip.
fn between(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let small = c.source();
    let a = c.node();
    c.capacitor(small, a, 1e-6);
    c.resistor(a, GROUND, 100e3);
    let low = smooth(&mut c, a);
    // the other chip hangs on the same follower with the same parts, and takes as much
    let mut chip = GROUND;
    for _ in 0..2 {
        let (base, into) = (c.node(), c.node());
        c.resistor(low, base, 10e3);
        let out = follower(&mut c, base);
        c.capacitor(out, into, 1e-6);
        c.resistor(into, GROUND, BIAS_OHMS);
        chip = into;
    }
    c.build([small], [chip], rate)
}
/// From a chip to its expander.
fn after(rate: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let chip = c.source();
    let (a, load) = (c.node(), c.node());
    c.capacitor(chip, a, 22e-9);
    c.resistor(a, GROUND, 340e3);
    let out = smooth(&mut c, a);
    c.capacitor(out, load, 10e-6);
    c.resistor(load, GROUND, EXPANDER_OHMS);
    c.build([chip], [out], rate)
}
/// The two outputs. Each adds the dry sound, its bass once more, and one delayed sound, takes the treble back that was added at the front, and turns all of it over; and it gets a
/// little of the other output, which so takes away what both have alike. `together`: with no plug in the second jack a transistor lets the second delayed sound into the first output too.
fn mixed(together: bool, rate: f64) -> Filter<3, 2> {
    let mut c = Circuit::default();
    let [dry, first, second] = std::array::from_fn(|_| c.source());
    let [a, base, low] = std::array::from_fn(|_| c.node());
    c.resistor(dry, a, 68e3);
    c.capacitor(a, GROUND, 22e-9);
    c.resistor(a, base, 2.2e3);
    let bass = follower(&mut c, base);
    c.capacitor(bass, low, 1e-6);
    c.resistor(low, GROUND, 1e6);
    let sums: [Node; 2] = std::array::from_fn(|_| c.node());
    let outs: [Node; 2] = std::array::from_fn(|_| c.node());
    let jacks: [Node; 2] = std::array::from_fn(|_| c.node());
    for (i, wet) in [first, second].into_iter().enumerate() {
        let (minus, out) = (sums[i], outs[i]);
        let [d, e, f, g] = std::array::from_fn(|_| c.node());
        c.resistor(dry, minus, 33e3);
        c.resistor(minus, out, 47e3);
        c.capacitor(minus, out, 47e-12);
        c.capacitor(minus, d, 4.7e-9);
        c.resistor(d, out, 10e3);
        c.amplifier(GROUND, minus, out);
        c.resistor(low, minus, 220e3);
        c.capacitor(wet, e, 18e-9);
        c.resistor(e, minus, 47e3);
        // from the other output
        c.capacitor(outs[1 - i], f, 3.3e-9);
        c.resistor(f, minus, 180e3);
        c.capacitor(f, g, 1.2e-9);
        c.resistor(g, minus, 33e3);
        c.capacitor(out, jacks[i], 1e-6);
        c.resistor(jacks[i], GROUND, 100e3);
    }
    let (joined, h) = (c.node(), c.node());
    // the transistor's own ohms are nothing beside the 39 k; off, it is as good as open
    c.resistor(second, joined, if together { 500.0 } else { 1e9 });
    c.resistor(joined, GROUND, 1e6);
    c.capacitor(joined, h, 18e-9);
    c.resistor(h, sums[0], 39e3);
    c.build([dry, first, second], jacks, rate)
}

/// Two Zener diodes back to back and 1 nF, across the compressor. At the microamperes that flow here such diodes give in far below the 3 V they are sold as: 2 V, one of them the
/// other way round, is an assumption.
#[derive(Clone, Copy)]
struct Limiter {
    held: f32,
    siemens: f32,
}
impl Limiter {
    const VOLTS: f32 = 2.0;
    #[inline]
    fn amperes(self, volts: f32) -> [f32; 2] {
        let over = (volts - self.held).abs() - Self::VOLTS;
        if over > 0.0 { [self.siemens * over.copysign(volts - self.held), self.siemens] } else { [0.0; 2] }
    }
    #[inline]
    fn follow(&mut self, volts: f32) {
        self.held = self.held.clamp(volts - Self::VOLTS, volts + Self::VOLTS);
    }
}

/// Seconds from STEREO to MONO.
const FADE_S: f64 = 0.02;

/// From the jack to both outputs.
pub(super) struct Sound {
    before: Filter<1, 2>,
    compressor: Compressor,
    limiter: Limiter,
    between: Filter<1, 1>,
    chips: [Buckets<1>; 2],
    after: [Filter<1, 1>; 2],
    expanders: [Expander; 2],
    /// With and without a plug in the second jack, how much is heard of the one without, and how far that gets in a sample. Nobody pulls the original's plug without a crack.
    mixed: [Filter<3, 2>; 2],
    together: f32,
    fade: f32,
    /// Nothing played yet, or not for a while: the switch is where it is, without a fade.
    settled: bool,
}
impl Sound {
    pub(super) fn new(rate: f64) -> Self {
        Self {
            before: before(rate),
            compressor: Compressor::new(&PARTS, rate),
            limiter: Limiter { held: 0.0, siemens: (1e-9 * rate) as f32 },
            between: between(rate),
            chips: [0; 2].map(|_| Buckets::new(&CHIP, rate)),
            after: [0; 2].map(|_| after(rate)),
            expanders: [0; 2].map(|_| Expander::new(&PARTS, rate)),
            mixed: [false, true].map(|together| mixed(together, rate)),
            together: 0.0,
            fade: (1.0 / (FADE_S * rate)) as f32,
            settled: false,
        }
    }
    /// Left and right: the two outputs, or the first of them twice when it has both delayed sounds.
    #[inline]
    pub(super) fn process(&mut self, jack: f32, clocks: [f64; 2], stereo: bool) -> [f32; 2] {
        let [dry, wet] = self.apart(jack, clocks);
        let x = [dry[0], wet[0], wet[1]];
        let goal = if stereo { 0.0 } else { 1.0 };
        if self.together != goal {
            // the one that starts goes on from where the other's capacitors are
            let [two, one] = &mut self.mixed;
            if self.together == 0.0 { one.take_over(two) } else if self.together == 1.0 { two.take_over(one) }
            self.together = if !self.settled { goal } else if stereo { (self.together - self.fade).max(0.0) } else { (self.together + self.fade).min(1.0) };
        }
        self.settled = true;
        let apart = if self.together < 1.0 { self.mixed[0].process(x) } else { [0.0; 2] };
        let [one, _] = if self.together > 0.0 { self.mixed[1].process(x) } else { [0.0; 2] };
        apart.map(|y| y + self.together * (one - y))
    }
    /// What is at the two jacks, for the tests.
    #[cfg(test)]
    pub(super) fn jacks(&mut self, jack: f32, clocks: [f64; 2], stereo: bool) -> [f32; 2] {
        let [dry, wet] = self.apart(jack, clocks);
        self.mixed[!stereo as usize].process([dry[0], wet[0], wet[1]])
    }
    /// The dry sound, twice, and the two delayed ones.
    #[inline]
    pub(super) fn apart(&mut self, jack: f32, clocks: [f64; 2]) -> [[f32; 2]; 2] {
        let [dry, x] = self.before.process([jack]);
        let limiter = self.limiter;
        let small = self.compressor.beside(x, |v| limiter.amperes(v));
        self.limiter.follow(small);
        let [into] = self.between.process([small]);
        let wet = std::array::from_fn(|i| {
            let [out] = self.chips[i].out(clocks[i]);
            self.chips[i].put([into]);
            let [out] = self.after[i].process([out]);
            self.expanders[i].process(out)
        });
        [[dry; 2], wet]
    }
    /// After silence: nobody hears the switch move.
    pub(super) fn wake(&mut self) {
        self.settled = false;
    }
    pub(super) fn clear(&mut self) {
        self.settled = false;
        self.before.reset();
        self.between.reset();
        self.compressor.clear();
        self.limiter.held = 0.0;
        for c in &mut self.chips { c.clear() }
        for f in &mut self.after { f.reset() }
        for e in &mut self.expanders { e.clear() }
        for m in &mut self.mixed { m.reset() }
    }
    pub(super) fn renew(&mut self) {
        self.clear();
        for c in &mut self.chips { c.renew() }
    }
    #[cfg(test)]
    pub(super) fn clock_for(&self, delay: f64) -> f64 {
        self.chips[0].clock_for(delay)
    }
}

/// The regulator's 6 V and what a diode puts under it; and how near to that and to ground the modulator's amplifiers get.
const SUPPLY: f64 = 6.7;
const HIGH: f64 = SUPPLY - 1.35;
const LOW: f64 = 0.02;
const MIDDLE: f64 = 0.5 * SUPPLY;
/// For each button: the ohms into the integrator, which set how fast the triangle goes, and those into the amplifier after it, which set how much of it moves the clocks.
const MODES: [[f64; 2]; 4] = [
    [510e3, 55e3],
    [510e3, 33e3],
    [180e3 + 330e3 * 82e3 / 412e3, 33e3 + 22e3 * 470e3 / 492e3],
    [180e3, 33e3 + 22e3 * 220e3 / 242e3],
];
/// Two capacitors of 10 uF, end to end.
const FARADS: f64 = 5e-6;

/// A triangle, and the two delays made of it.
#[derive(Clone, Copy)]
pub(super) struct Modulator {
    seconds: f64,
    triangle: f64,
    square: f64,
}
impl Modulator {
    pub(super) fn new(rate: f64) -> Self {
        Self { seconds: 1.0 / rate, triangle: MIDDLE, square: LOW }
    }
    /// The seconds that the first and the second chip take.
    #[inline]
    pub(super) fn step(&mut self, mode: usize) -> [f64; 2] {
        let [first, second] = self.volts(mode);
        [delay(&FIRST, first), delay(&SECOND, second)]
    }
    /// The volts of the two amplifiers before the clocks' oscillators.
    #[inline]
    pub(super) fn volts(&mut self, mode: usize) -> [f64; 2] {
        let [slow, share] = MODES[mode];
        // an amplifier that falls while the square is high; and one that turns where 100 k from its own output and 33 k from the triangle meet the middle, held back by 10 nF, so that
        // it takes some 10 ms from one end to the other
        self.triangle += (MIDDLE - self.square) / (slow * FARADS) * self.seconds;
        let over = (33.0 * self.square + 100.0 * self.triangle) / 133.0 - MIDDLE;
        self.square = (self.square + over / (100e3 * 10e-9 * 100.0 / 133.0) * self.seconds).clamp(LOW, HIGH);
        let turned = (MIDDLE - (self.triangle - MIDDLE) * 47e3 / share).clamp(LOW, HIGH);
        // and turned once more for the other clock, which is the first output's
        [(2.0 * MIDDLE - turned).clamp(LOW, HIGH), turned]
    }
}

/// Milliseconds that a chip takes at so many volts, for the oscillator behind 5.6 k, which is the first output's, and the one behind 4.7 k. The oscillators run far too fast to be
/// solved here: this is what `scripts/dimension_circuit.py clock` makes of them in ngspice.
type Curve = [[f64; 2]; 13];
const FIRST: Curve = [[1.6, 0.68], [1.8, 1.02], [2.0, 1.47], [2.2, 1.92], [2.5, 2.64], [2.8, 3.36], [3.1, 4.09], [3.4, 4.80], [3.7, 5.51], [4.0, 6.21], [4.3, 6.85], [4.6, 7.15], [5.0, 7.57]];
const SECOND: Curve = [[1.6, 0.90], [1.8, 1.42], [2.0, 1.88], [2.2, 2.40], [2.5, 3.18], [2.8, 3.94], [3.1, 4.76], [3.4, 5.54], [3.7, 6.32], [4.0, 6.90], [4.3, 7.25], [4.6, 7.60], [5.0, 8.09]];
#[inline]
fn delay(curve: &Curve, volts: f64) -> f64 {
    let i = curve[1..12].partition_point(|p| p[0] < volts);
    let ([a, b], [c, d]) = (curve[i], curve[i + 1]);
    1e-3 * (b + (d - b) * (volts - a) / (c - a)).max(0.5)
}
