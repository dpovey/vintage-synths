//! The whole sound path of a fuzz pedal with two transistors, one of which feeds the other's emitter back to its own base, and of a treble booster with one; part by
//! part, as `face` plays them. Before either is the guitar that its low input loads: the coil, the cable and the volume pot. `notes/fuzz-da66.md` says where each value is from.
//!
//! The germanium circuits are drawn with PNP transistors and -9 V. They are turned over here, which changes nothing but the sound's sign, and `Path` turns that back.
use crate::circuit::{Circuit, GROUND, Node};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

#[path = "face_written.rs"]
mod face_written;
#[path = "booster_written.rs"]
mod booster_written;

pub(super) const SUPPLY_V: f64 = 9.0;
const VT: f64 = 0.02585;
/// The guitar: the pickup's wire and coil, the coil's own capacitance, the volume pot, and the cable after it. And the ohms beside the coil, with it and without.
const COIL: (f64, f64) = (6e3, 2.5);
const TURNS: f64 = 130e-12;
const CABLE: f64 = 500e-12;
const GUITAR_POT: f64 = 250e3;
const PAST: [f64; 2] = [1e9, 10.0];
const FUZZ_POT: f64 = 1e3;

/// By Ebers and Moll's equations, with the leakage that is in them: from the collector to the base flow about `amperes / reverse`.
#[derive(Clone, Copy)]
struct Transistor {
    amperes: f64,
    gain: f64,
    reverse: f64,
    /// How much less steep the junctions are than an ideal one: base to emitter, base to collector.
    slope: [f64; 2],
    /// Farads from collector to base and from base to emitter.
    farads: [f64; 2],
}
impl Transistor {
    /// An AC128 with the junctions of a measured one, and gain and leakage of one that was picked. `leak`: amperes from collector to emitter with an open base.
    const fn picked(gain: f64, leak: f64) -> Self {
        let amperes = 23.75e-6;
        Self { amperes, gain, reverse: (gain + 1.0) / (leak / amperes - 1.0), slope: [1.168, 1.171], farads: [100e-12, 0.9e-9] }
    }
    const fn silicon(gain: f64) -> Self {
        Self { amperes: 7.6e-14, gain, reverse: 4.0, slope: [1.0; 2], farads: [2.5e-12, 9e-12] }
    }
    fn put(&self, c: &mut Circuit, base: Node, collector: Node, emitter: Node) {
        c.known.push(("npn", vec![collector, base, emitter], format!("is={:.7e} bf={}", self.amperes, self.gain)));
        c.junction(base, emitter, &[(collector, emitter, 1.0), (base, emitter, 1.0 / self.gain)], self.amperes, VT * self.slope[0]);
        c.junction(base, collector, &[(emitter, collector, 1.0), (base, collector, 1.0 / self.reverse)], self.amperes, VT * self.slope[1]);
        c.capacitor(collector, base, self.farads[0]);
        c.capacitor(base, emitter, self.farads[1]);
    }
}
/// The measured AC128 just as it is, which gains little and leaks much.
const MEASURED: Transistor = Transistor { amperes: 23.75e-6, gain: 44.9, reverse: 4.568, slope: [1.168, 1.171], farads: [100e-12, 0.9e-9] };
/// A measured OC44.
const OC44: Transistor = Transistor { amperes: 2.029e-6, gain: 108.1, reverse: 8.602, slope: [1.062, 1.105], farads: [10e-12, 410e-12] };

/// The fuzz pedal's transistors, and the resistor that its output is taken from. The booster comes after them.
const FUZZES: [([Transistor; 2], f64); 3] = [
    ([Transistor::picked(75.0, 100e-6), Transistor::picked(120.0, 100e-6)], 470.0),
    ([MEASURED; 2], 470.0),
    ([Transistor::silicon(420.0), Transistor::silicon(480.0)], 330.0),
];
pub(super) const CIRCUITS: usize = FUZZES.len() + 1;
pub(super) const SILICON: usize = 2;
pub(super) const BOOSTER: usize = FUZZES.len();

/// What of it moves.
#[derive(Clone, Copy)]
struct Moves {
    /// Past the coil and the cable.
    past: Which,
    /// The guitar's volume pot, from its live end to the wiper and from there on.
    guitar: [Which; 2],
    /// The same of FUZZ.
    fuzz: Option<[Which; 2]>,
}
/// Up to the pedal's jack.
///
/// What a guitar gives into an input of a megohm is what its jack would give with nothing in it, and that is what comes in here. So the coil stands only in its way, with its
/// own capacitance beside it. The pot and the cable were in that sound too, so a current makes up for what they draw with the pot all the way up (`Unload`), and the open jack
/// then has just what came in. Turned down, the pot stands between the coil and the cable, as in a guitar.
fn guitar(c: &mut Circuit) -> (Vec<In>, Node, Which, [Which; 2]) {
    let input = c.source();
    let [coil, live, jack] = std::array::from_fn(|_| c.node());
    c.resistor(input, coil, COIL.0);
    c.inductor(coil, live, COIL.1);
    c.capacitor(input, live, TURNS);
    let past = c.swept(input, live, PAST[0]);
    let pot = [c.swept(live, jack, 0.5 * GUITAR_POT), c.swept(jack, GROUND, 0.5 * GUITAR_POT)];
    c.capacitor(jack, GROUND, CABLE);
    (vec![In::Volts(input), In::Amps(live)], jack, past, pot)
}
/// What the pot and the cable draw from a guitar that is all the way up, as the solver would step them: by the trapezoidal rule. By itself that would swing on for ever after a
/// jump, so it forgets a hundredth each time, which nothing below 20 kHz shows.
#[derive(Clone, Copy, Default)]
struct Unload {
    siemens: f64,
    before: [f64; 2],
    cable: [f64; 2],
}
impl Unload {
    const KEEPS: f64 = 0.99;
    fn new(sample_rate: f64) -> Self {
        Self { siemens: (1.0 + Self::KEEPS) * sample_rate * CABLE, ..Self::default() }
    }
    fn amperes(&mut self, l: usize, volts: f64) -> f64 {
        self.cable[l] = self.siemens * (volts - self.before[l]) - Self::KEEPS * self.cable[l];
        self.before[l] = volts;
        self.cable[l] + volts / GUITAR_POT
    }
}
/// If `still`, FUZZ's capacitor stands on the volts that its wiper has at rest, and so never has to be charged when it turns, which thumps. What sounds is the same. The
/// inputs are the sound, the current for the guitar's pot, the supply, and those volts. Also gives the second emitter.
fn fuzz(which: usize, still: bool) -> (Circuit, Vec<In>, [Out; 1], Moves, Node) {
    let ([one, two], load) = FUZZES[which];
    let mut c = Circuit::default();
    let (mut inputs, jack, past, guitar) = guitar(&mut c);
    let supply = c.source();
    inputs.push(In::Volts(supply));
    let [base, middle, emitter, wiper, collector, tap, out] = std::array::from_fn(|_| c.node());
    c.capacitor(jack, base, 2.2e-6);
    one.put(&mut c, base, middle, GROUND);
    c.resistor(supply, middle, 33e3);
    two.put(&mut c, middle, collector, emitter);
    c.resistor(collector, tap, 8.2e3);
    c.resistor(tap, supply, load);
    c.resistor(emitter, base, 100e3);
    let pot = [c.swept(emitter, wiper, 0.5 * FUZZ_POT), c.swept(wiper, GROUND, 0.5 * FUZZ_POT)];
    // the solver needs a way for a steady current that isn't a pot
    c.resistor(emitter, GROUND, 1e9);
    let ground = if still { c.source() } else { GROUND };
    if still { inputs.push(In::Volts(ground)) }
    c.capacitor(wiper, ground, 20e-6);
    c.capacitor(tap, out, 10e-9);
    c.resistor(out, GROUND, 500e3);
    (c, inputs, [Out::Volts(out, GROUND)], Moves { past, guitar, fuzz: Some(pot) }, emitter)
}
fn booster() -> (Circuit, Vec<In>, [Out; 1], Moves) {
    let mut c = Circuit::default();
    let (mut inputs, jack, past, guitar) = guitar(&mut c);
    let supply = c.source();
    inputs.push(In::Volts(supply));
    let [base, collector, emitter, out] = std::array::from_fn(|_| c.node());
    c.capacitor(jack, base, 5e-9);
    c.resistor(supply, base, 470e3);
    c.resistor(base, GROUND, 68e3);
    OC44.put(&mut c, base, collector, emitter);
    c.resistor(emitter, GROUND, 3.9e3);
    c.capacitor(emitter, GROUND, 47e-6);
    c.resistor(supply, collector, 10e3);
    c.capacitor(collector, out, 10e-9);
    c.resistor(out, GROUND, 1e6);
    (c, inputs, [Out::Volts(out, GROUND)], Moves { past, guitar, fuzz: None })
}
/// What the halves of a pot conduct whose wiper is at this share.
fn halves(share: f64, ohms: f64) -> [f64; 2] {
    let s = share.clamp(1e-4, 1.0 - 1e-4);
    [1.0 - s, s].map(|x| 1.0 / (ohms * x))
}

/// Left and right through one such circuit each, with the same knobs.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    moves: Moves,
    /// The second emitter's volts at rest, if FUZZ's capacitor stands on a share of them.
    rests: Option<f64>,
    unload: Unload,
    sign: f64,
}
impl Path {
    pub(super) fn new(which: usize, sample_rate: f64) -> Self {
        let whole = "every node has a way through fixed parts";
        let sign = if which == SILICON { 1.0 } else { -1.0 };
        let (mut steps, moves, rests) = if which == BOOSTER {
            let (c, inputs, outputs, moves) = booster();
            (Steps::at_rest(Some(booster_written::WRITTEN), &c, &inputs, &outputs, sample_rate, &[0.0, 0.0, SUPPLY_V]).expect(whole), moves, None)
        } else {
            let (c, inputs, _, _, emitter) = fuzz(which, false);
            let mut drawn = Steps::<1>::at_rest(None, &c, &inputs, &[Out::Volts(emitter, GROUND)], sample_rate, &[0.0, 0.0, SUPPLY_V]).expect(whole);
            drawn.process();
            let level = drawn.output(0)[0];
            let (c, inputs, outputs, moves, _) = fuzz(which, true);
            // no steady current runs through that capacitor, so where FUZZ stands moves none of the volts at rest
            let given = [0.0, 0.0, SUPPLY_V, 0.5 * level];
            (Steps::at_rest(Some(face_written::WRITTEN), &c, &inputs, &outputs, sample_rate, &given).expect(whole), moves, Some(level))
        };
        steps.opens_at(if which == SILICON { 1e-6 } else { 1e-4 });
        Self { steps, moves, rests, unload: Unload::new(sample_rate), sign }
    }
    /// `fuzz`: how far FUZZ is turned; its pot is linear. `guitar`: the share of its sound that the guitar's pot lets through. `pickup`: 1 with the coil and the cable, 0 without.
    #[inline]
    pub(super) fn turn(&mut self, fuzz: f64, guitar: f64, pickup: f64) {
        let mut set = |which: [Which; 2], sizes: [f64; 2]| for (w, x) in which.into_iter().zip(sizes) { for l in 0..2 { self.steps.size(w, l, x) } };
        set(self.moves.guitar, halves(guitar, GUITAR_POT));
        if let Some(pot) = self.moves.fuzz { set(pot, halves(fuzz, FUZZ_POT)) }
        // by even factors, as it goes over eight decades
        let past = 1.0 / (PAST[1] * (PAST[0] / PAST[1]).powf(pickup));
        for l in 0..2 {
            self.steps.size(self.moves.past, l, past);
            if let Some(level) = self.rests { self.steps.input(3, l, level * fuzz.clamp(1e-4, 1.0 - 1e-4)) }
        }
    }
    /// Volts of the guitar, left and right; and what comes to the live end of the volume pot.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        for (l, x) in volts.into_iter().enumerate() {
            self.steps.input(0, l, self.sign * x);
            let amperes = self.unload.amperes(l, self.sign * x);
            self.steps.input(1, l, amperes);
        }
        self.steps.process();
        self.steps.output(0).map(|y| self.sign * y)
    }
    /// As it is when nothing has played for long.
    pub(super) fn clear(&mut self) {
        self.steps.reset();
        (self.unload.before, self.unload.cable) = ([0.0; 2], [0.0; 2]);
    }
    /// As it is drawn.
    #[cfg(test)]
    pub(super) fn drawn(which: usize, sample_rate: f64) -> Self {
        let (c, inputs, outputs, moves, _) = fuzz(which, false);
        let steps = Steps::at_rest(None, &c, &inputs, &outputs, sample_rate, &[0.0, 0.0, SUPPLY_V]).unwrap();
        Self { steps, moves, rests: None, unload: Unload::new(sample_rate), sign: if which == SILICON { 1.0 } else { -1.0 } }
    }
    /// The guitar with nothing in its jack, whose volts come out; its pot lets through this share.
    #[cfg(test)]
    pub(super) fn open_jack(share: f64, sample_rate: f64) -> impl FnMut(f64) -> f64 {
        let mut c = Circuit::default();
        let (inputs, jack, _, pot) = guitar(&mut c);
        let mut steps = Steps::<1>::new(&c, &inputs, &[Out::Volts(jack, GROUND)], sample_rate).unwrap();
        for (w, x) in pot.into_iter().zip(halves(share, GUITAR_POT)) { steps.size(w, 0, x) }
        let mut unload = Unload::new(sample_rate);
        move |x| {
            steps.input(0, 0, x);
            steps.input(1, 0, unload.amperes(0, x));
            steps.process();
            steps.output(0)[0]
        }
    }
    #[cfg(test)]
    pub(super) fn netlist(which: usize) -> String {
        if which == BOOSTER {
            let (c, inputs, outputs, _) = booster();
            return c.netlist(&inputs, &outputs, &[0.0, 0.0, SUPPLY_V]);
        }
        let (c, inputs, outputs, _, _) = fuzz(which, false);
        c.netlist(&inputs, &outputs, &[0.0, 0.0, SUPPLY_V])
    }
    /// Volts at rest: of each transistor its collector, base and emitter.
    #[cfg(test)]
    pub(super) fn at_rest(which: usize) -> Vec<f64> {
        let (c, inputs) = if which == BOOSTER { let x = booster(); (x.0, x.1) } else { let x = fuzz(which, false); (x.0, x.1) };
        let nodes: Vec<Node> = c.known.iter().flat_map(|k| k.1.clone()).collect();
        let outputs: Vec<Out> = nodes.iter().map(|n| Out::Volts(*n, GROUND)).collect();
        let mut s = Steps::<1>::at_rest(None, &c, &inputs, &outputs, 48e3, &[0.0, 0.0, SUPPLY_V]).unwrap();
        s.process();
        (0..nodes.len()).map(|i| s.output(i)[0]).collect()
    }
    /// Samples that needed the slow way, and that weren't solved.
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}
