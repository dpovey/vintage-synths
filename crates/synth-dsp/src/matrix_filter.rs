//! The low-pass filter of the British matrix synths from its parts: a ladder of diodes, an amplifier across its top, and part of what that puts out fed back past
//! a field-effect transistor. The parts' numbers are those of EMS's drawing for the VCS3. `Parts` has the values, `diode::EvenLadder` is a formula for the same.
//!
//! RESPONSE shuts the transistor, which leads part of the feedback to earth. A voltage of the wrong sign makes its gate conduct, and then it takes a bit more away.
//!
//! The ladder's two columns share one current, so what one gains the other loses, and only the difference between them is calculated. What both have in common
//! moves with the frequency alone. The amplifier has all its transistors.

use crate::{
    circuit::{Circuit, GROUND, Node},
    solver::{In, Out},
    steps::{Steps, Written},
};
use std::{f64::consts::TAU, sync::Arc};

const VT: f64 = 0.02585;
/// The upper supply, in volts.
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

/// Where one maker's filter differs from the other's. Ohms, volts, farads and amperes.
pub struct Parts {
    /// The lower supply.
    pub minus: f64,
    /// From the sound to earth, which takes most of it away.
    pub split: [f64; 2],
    /// Behind the feedback.
    pub back: f64,
    /// From the response transistor's gate to earth and to the knob.
    pub gate: [f64; 2],
    /// What the knob gives at either end.
    pub knob: [f64; 2],
    /// The response transistor: its current with gate and source together, and the volts that shut it.
    pub fet: (f64, f64),
    /// It is an n-channel one, which a voltage below earth shuts.
    pub n_channel: bool,
    /// The knob from which on it is as good as shut.
    pub shut: f32,
    /// The amplifier's first pair: at its collectors, at its emitters, and between those.
    pub first: [f64; 3],
    /// What the first pair carries, about: for its Early effect.
    pub carries: f64,
    /// The last transistor's current gain.
    pub last: f64,
    pub load: f64,
    /// Ohms from the input pair's emitters to earth, past the frequency's transistor, so that the ladder never quite shuts. 0 if there are none.
    pub past: f64,
    /// A trimmer sets the frequency; here so that the filter sings at its dial with RESPONSE turned up.
    pub tune: f32,
    pub written: Written<1>,
}

/// The input pair's bases, among the nodes of `drawn`.
const LEFT: Node = 6;
const RIGHT: Node = 7;
const CAPACITORS: usize = 8;
/// The parts whose size is the ladder's current, in the order they are added: the input pair and its bases, three pairs of diodes, and the three in a row at the top.
const LADDER: usize = 6;

/// Between which hertz the synths let it go.
pub const HZ: [f32; 2] = [1.0, 21e3];
/// The most that `MatrixFilter::warped` stretches them by: tan(1.4) / 1.4.
const STRETCH: f64 = 4.15;

/// Of a pair of diodes that share a current, in volts.
const WIDE: f64 = 2.0 * DIODE.1 * VT;

/// Half of what the frequency's transistor draws: the ladder alone would ring at the root of 18/19 of its corner.
fn half(corner: f64) -> f64 {
    FARADS * TAU * corner * (19.0f64 / 18.0).sqrt() * WIDE
}
/// The least and the most of that, past the bases. What the resistor at the emitters and the amplifier's bases add matters at the lowest notes only.
fn ends(parts: &Parts) -> [f64; 2] {
    let [low, high] = [HZ[0] as f64, STRETCH * HZ[1] as f64].map(|hz| half(hz * parts.tune as f64));
    [GAIN / (GAIN + 1.0) * low, 1.05 * high]
}
/// Volts of the ladder's top, and the current that the amplifier takes from each side of it, at a current in the ladder.
fn top(p: &Parts, amperes: f64) -> (f64, f64) {
    // the follower that feeds the ladder: 1 k and 4.7 k across the supplies at its base, 8.2 k at its emitter
    let (open, ohms) = (SUPPLY - (SUPPLY + p.minus) / 5.7, 1e3 * 4.7 / 5.7);
    let (mut volts, mut taken) = (5.0, 1e-6);
    for _ in 0..3 {
        let feeds = amperes + (volts + 3.0 * 0.5 + p.minus) / 8.2e3;
        let head = open - feeds / (GAIN + 1.0) * ohms - VT * (feeds * GAIN / (GAIN + 1.0) / SATURATION).ln();
        volts = head - 3.0 * DIODE.1 * VT * (1.0 + (0.5 * amperes + taken) / DIODE.0).ln();
        taken = (volts - 0.62 + p.minus) / p.first[1] / (MUCH_GAIN + 1.0);
    }
    (volts, taken)
}

/// Everything that is soldered, the inputs in the order of `Inputs`, and where the sound is taken. `still`: to find where it rests, with seconds for steps.
fn drawn(parts: &Parts, still: bool) -> (Circuit, [In; 7], Node) {
    let mut c = Circuit::default();
    let (plus, minus, sound, knob, both) = (c.source(), c.source(), c.source(), c.source(), c.source());
    let mut n = || c.node();
    let (half, left, right, held) = (n(), n(), n(), n());
    debug_assert!((left, right) == (LEFT, RIGHT));
    let d: [Node; 4] = std::array::from_fn(|_| n());
    let (top, a, b, turn, third) = (n(), n(), n(), n(), n());
    let (c1, c2, e1, e2, p1, p2, o1, o2, out) = (n(), n(), n(), n(), n(), n(), n(), n(), n());
    let (gate, part, level) = (n(), n(), n());
    // the capacitors of the ladder are the first four, from the bottom up
    for d in d { c.capacitor(d, GROUND, FARADS) }
    // the input pair: in at the left base, back at the right one
    c.resistor(sound, half, parts.split[0]);
    c.resistor(half, GROUND, parts.split[1]);
    c.capacitor(half, left, 16e-6);
    c.resistor(plus, left, 150e3);
    c.resistor(left, GROUND, 27e3);
    let bases = [(GROUND, left, 1.0 / GAIN), (right, GROUND, 1.0 / GAIN)];
    if still {
        c.pair(right, left, &[(GROUND, d[0], 1.0)], 1.0, 2.0 * VT);
    } else {
        // the ohms at either base, with the response transistor shut: it is then that the pair is driven far
        let beside = |ohms: &[f64]| 1.0 / ohms.iter().map(|r| 1.0 / r).sum::<f64>();
        let ohms = beside(&[parts.split[0], parts.split[1], 150e3, 27e3]) + beside(&[22e3, 100e3]);
        c.switched(right, left, 0, ohms / GAIN, 1.0, 2.0 * VT);
    }
    // what the bases take isn't a mean: it pulls at the feedback at once, or high notes would be sharp
    c.pair(right, left, &bases, 1.0, 2.0 * VT);
    for i in 0..3 { c.pair(d[i + 1], d[i], &[(d[i + 1], d[i], 1.0)], 1.0, WIDE); }
    c.pair(GROUND, d[3], &[(GROUND, d[3], 1.0)], 1.0, 3.0 * WIDE);
    if !still {
        for i in 0..LADDER { c.goes(i, ends(parts)) }
    }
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
        c.resistor(plus, k, parts.first[0]);
        c.resistor(e, minus, parts.first[1]);
        c.resistor(k, e, EARLY / parts.carries);
    }
    c.resistor(e1, e2, parts.first[2]);
    c.junction(p1, c1, &[(p1, minus, 1.0), (p1, c1, 1.0 / GAIN)], SATURATION, VT);
    c.junction(p2, c2, &[(p2, o1, 1.0), (p2, c2, 1.0 / GAIN)], SATURATION, VT);
    c.resistor(p2, o1, EARLY / 0.95e-3);
    c.resistor(plus, p1, 2.7e3);
    c.resistor(plus, p2, 2.7e3);
    c.resistor(p1, p2, 470.0);
    c.resistor(o1, minus, 15e3);
    // the only one that is pulled down as far as it goes
    c.npn(o1, o2, out, SATURATION, parts.last, 2.0);
    c.resistor(plus, o2, 470.0);
    c.resistor(out, minus, 2.7e3);
    // back to the ladder, past the transistor that RESPONSE shuts; its gate gets a little of the sound, which straightens it
    c.resistor(out, right, 22e3);
    c.resistor(plus, right, 100e3);
    c.capacitor(right, held, parts.back);
    if parts.n_channel { c.n_channel(gate, held, GROUND, parts.fet.0, parts.fet.1) } else { c.p_channel(gate, held, GROUND, parts.fet.0, parts.fet.1) };
    for end in [GROUND, held] {
        let (a, k) = if parts.n_channel { (gate, end) } else { (end, gate) };
        c.diode(a, k, SATURATION, VT);
    }
    c.resistor(out, part, 68e3);
    c.resistor(part, GROUND, 1.8e3);
    c.capacitor(part, gate, 47e-9);
    c.resistor(gate, GROUND, parts.gate[0]);
    c.resistor(gate, knob, parts.gate[1]);
    // to the level
    c.capacitor(out, level, 16e-6);
    c.resistor(level, GROUND, parts.load);
    if still { for i in 0..CAPACITORS { let (a, b) = c.ends(i); c.emptied(a, b) } }
    (c, [In::Volts(sound), In::Volts(knob), In::Volts(both), In::Amps(left), In::Amps(right), In::Volts(plus), In::Volts(minus)], level)
}

/// The sound, and the input pair's bases where a resistor hangs on its emitters.
fn heard(parts: &Parts, level: Node) -> Vec<Out> {
    let mut all = vec![Out::Volts(level, GROUND)];
    if parts.past > 0.0 { all.extend([LEFT, RIGHT].map(|n| Out::Volts(n, GROUND))) }
    all
}

/// What every capacitor is charged to when it has been left alone: for the frequency with RESPONSE in its middle, in half octaves from 1 Hz, and for
/// RESPONSE at 1 kHz, in steps of a twentieth.
#[derive(Clone)]
struct Rest {
    hz: [[f64; KEPT]; 31],
    knob: [[f64; KEPT]; 21],
}
/// The capacitors, and the volts of the input pair's bases if anything needs them.
const KEPT: usize = CAPACITORS + 2;
/// The capacitors behind the feedback, and at the response transistor's gate: those that RESPONSE recharges.
const BACK: usize = 5;
const GATE: usize = 6;
impl Rest {
    fn new(parts: &'static Parts) -> Self {
        let (c, inputs, _) = drawn(parts, true);
        let mut across: Vec<Out> = (0..CAPACITORS).map(|i| c.ends(i)).map(|(a, b)| Out::Volts(a, b)).collect();
        across.extend(&heard(parts, GROUND)[1..]);
        // a hundred seconds a step
        let mut still = MatrixFilter { parts, past: 0.0, first: 0.0, bases: CAPACITORS, held: [0.0; 2], turn: 0, net: Steps::new(&c, &inputs, &across, 1e-2).expect("every node is held"), hz: 0.0, rate: f64::INFINITY, rest: Arc::new(Self { hz: Default::default(), knob: Default::default() }) };
        let mut at = |hz: f32, knob: f32| {
            for _ in 0..12 { still.step(0.0, hz, knob) }
            std::array::from_fn(|i| if i < across.len() { still.net.output(i)[0] } else { 0.0 })
        };
        // from where it is easily found
        at(1000.0, 0.5);
        let knob = std::array::from_fn(|i| at(1000.0, 0.05 * i as f32));
        let mut hz = [[0.0; KEPT]; 31];
        for i in (0..31).rev() { hz[i] = at((0.5 * i as f32).exp2(), 0.5) }
        Self { hz, knob }
    }
    fn at(&self, hz: f32, knob: f32, shut: f32) -> [f64; KEPT] {
        fn between<const N: usize>(all: &[[f64; KEPT]; N], at: f32) -> [f64; KEPT] {
            let at = at.clamp(0.0, (N - 1) as f32);
            let i = (at as usize).min(N - 2);
            std::array::from_fn(|k| all[i][k] + (at - i as f32) as f64 * (all[i + 1][k] - all[i][k]))
        }
        let mut volts = between(&self.hz, 2.0 * hz.max(1.0).log2());
        volts[GATE] = between(&self.knob, 20.0 * knob)[GATE];
        // a transistor that is shut would let the large one run empty, but that takes far longer than anyone leaves it so
        volts[BACK] += between(&self.knob, 20.0 * knob.min(shut))[BACK] - self.knob[10][BACK];
        volts
    }
}

#[derive(Clone)]
pub struct MatrixFilter {
    parts: &'static Parts,
    /// Half of what goes that way, and which outputs the bases are.
    past: f64,
    /// The same of a new filter.
    first: f64,
    bases: usize,
    /// The bases' volts when they were last known.
    held: [f64; 2],
    turn: u8,
    net: Steps<1>,
    hz: f32,
    rate: f64,
    rest: Arc<Rest>,
}

impl MatrixFilter {
    pub fn new(parts: &'static Parts, sample_rate: f32) -> Self {
        let (c, inputs, level) = drawn(parts, false);
        let net = Steps::by(parts.written, &c, &inputs, &heard(parts, level), sample_rate as f64).expect("every node is held");
        let mut filter = Self { parts, past: 0.0, first: 0.0, bases: 1, held: [0.0; 2], turn: 0, net, hz: 0.0, rate: sample_rate as f64, rest: Arc::new(Rest::new(parts)) };
        filter.settle(1000.0, 0.5);
        for _ in 0..100 { filter.step(0.0, 1000.0, 0.5) }
        filter.net.begins_here();
        filter.first = filter.past;
        filter
    }
    /// As a new one, without taking memory; `settle` then brings it to its settings.
    pub fn renew(&mut self) {
        self.net.reset();
        (self.past, self.turn, self.hz) = (self.first, 0, 0.0);
    }
    /// As it is after it has been left alone with these settings, without a sound: the original is never off.
    pub fn settle(&mut self, hz: f32, knob: f32) {
        self.net.reset();
        let corner = self.warped(hz * self.parts.tune);
        let mut volts = self.rest.at(corner as f32 / self.parts.tune, knob, self.parts.shut);
        self.held = [volts[CAPACITORS], volts[CAPACITORS + 1]];
        self.hz = 0.0;
        if self.parts.past > 0.0 { for _ in 0..4 { self.past = self.past(half(corner)) } }
        // what the pair above sends into the first one, which the input pair's mean takes out again: `Circuit::switched`
        volts[0] += (half(corner) + self.past) * ((volts[1] - volts[0]) / WIDE).tanh() / (2.0 * FARADS * self.rate);
        for (i, volts) in volts[..CAPACITORS].iter().enumerate() { self.net.charge(i, 0, *volts) }
    }
    /// The corner that a step of this length turns into `hz`.
    fn warped(&self, hz: f32) -> f64 {
        let step = std::f64::consts::PI * hz as f64 / self.rate;
        hz as f64 * if step < 1e-3 { 1.0 } else { step.min(1.4).tan() / step }
    }
    /// Half of what the resistor at the emitters lets past the frequency's transistor, which draws twice `half`.
    fn past(&self, half: f64) -> f64 {
        // the emitters go along with the higher base. From the last sample: it is slow, and next to nothing but at the lowest notes
        let [l, r] = self.held;
        let up = l.max(r) + VT * (0.5 + 0.5 * (-(l - r).abs() / VT).exp()).ln();
        0.5 * ((up - VT * ((half + self.past).max(1e-9) / SATURATION).ln()) / self.parts.past).max(0.0)
    }
    fn step(&mut self, x: f32, hz: f32, knob: f32) {
        // at the bases is a sound, but it moves this current little: every fourth sample is enough
        self.turn = (self.turn + 1) % 4;
        let moves = self.parts.past > 0.0 && self.turn == 0;
        if hz != self.hz || moves {
            self.hz = hz;
            let mut half = half(self.warped(hz * self.parts.tune));
            if self.parts.past > 0.0 {
                self.past = self.past(half);
                half += self.past;
            }
            let (volts, taken) = top(self.parts, 2.0 * half);
            // the bases of the input pair take a little of it
            for i in 0..LADDER { self.net.size(i, 0, half * GAIN / (GAIN + 1.0) + if i == LADDER - 1 { taken } else { 0.0 }) }
            self.net.input(2, 0, 2.0 * volts);
            for i in 3..5 { self.net.input(i, 0, -half / (GAIN + 1.0)) }
            self.net.input(5, 0, SUPPLY);
            self.net.input(6, 0, -self.parts.minus);
        }
        self.net.input(0, 0, x as f64);
        self.net.input(1, 0, self.parts.knob[0] + (self.parts.knob[1] - self.parts.knob[0]) * knob as f64);
        let missed = self.net.missed;
        self.net.process();
        // a sample that wasn't solved says nothing
        if self.parts.past > 0.0 && self.net.missed == missed { self.held = [self.bases, self.bases + 1].map(|i| self.net.output(i)[0]) }
    }
    /// Volts in and out. `knob`: RESPONSE, 0..1. Run it oversampled.
    #[inline]
    pub fn next(&mut self, x: f32, hz: f32, knob: f32) -> f32 {
        self.step(x, hz, knob);
        self.net.output(0)[0] as f32
    }
    /// How many samples weren't solved.
    pub fn missed(&self) -> usize {
        self.net.missed as usize
    }
    /// The circuit alone, by `Parts::written` where that fits: for the test that writes it.
    pub fn steps(parts: &Parts, sample_rate: f64) -> Steps<1> {
        let (c, inputs, level) = drawn(parts, false);
        Steps::by(parts.written, &c, &inputs, &heard(parts, level), sample_rate).expect("every node is held")
    }
    /// For a test: with one of its resistors taken out, how many of 2000 loud samples the written code's way and the solver's own don't solve, and the most volts between them.
    pub fn without(parts: &'static Parts, resistor: usize, sample_rate: f32) -> ([usize; 2], f32) {
        let (mut c, inputs, level) = drawn(parts, false);
        c.resistors[resistor].2 = 1e-12;
        // what nothing holds any more may be at kilovolts, and the current past the frequency's transistor follows it
        for i in 0..LADDER { c.goes(i, [ends(parts)[0], 1.0]) }
        let outputs = heard(parts, level);
        let play = |net: Option<Steps<1>>| {
            let mut f = Self::new(parts, sample_rate);
            f.net = net.expect("every node is held");
            f.settle(1000.0, 0.5);
            let mut noise = crate::Noise::new(1);
            let y: Vec<f32> = (0..2000).map(|_| f.next(5.0 * noise.next(), 1000.0, 0.5)).collect();
            (f.missed(), y)
        };
        let (missed, y) = play(Steps::by(parts.written, &c, &inputs, &outputs, sample_rate as f64));
        let (own_missed, own) = play(Steps::new(&c, &inputs, &outputs, sample_rate as f64));
        ([missed, own_missed], y.iter().zip(&own).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max))
    }
}
