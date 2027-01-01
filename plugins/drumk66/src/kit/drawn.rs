//! What the voices' circuits share: a drawing that is solved, one that is solved only now and then while nothing in it is quick, and one whose transistors switch each other.
//!
//! Each circuit's parts are in its list in `circuits/drumk66`, from Korg's drawing of the MP-7; `scripts/drumk66_circuits.py` has the same circuits for ngspice, typed on their own.

use synth_dsp::{
    board::{Board, END, VT, halves},
    parts::Parts,
    solver::{In, Which},
    steps::{Steps, Written},
};

/// The flip-flops' volts as a rhythm rests, and while one strikes a voice.
pub const RESTS: f64 = 15.0;
pub const STRIKES: f64 = 0.2;
/// Volts for where a transistor's curves meet (the Early effect): usual for a small one.
pub const EARLY: f64 = 100.0;
/// Farads between a transistor's collector and its base with some volts there: its gain makes this count where a coil rings at the collector.
pub const INSIDE: f64 = 1.5e-12;

/// A circuit's list by its file's name.
pub fn listed(name: &str) -> Parts {
    Parts::read(match name {
        "amplifier" => include_str!("../../../../circuits/drumk66/amplifier.txt"),
        "bass" => include_str!("../../../../circuits/drumk66/bass.txt"),
        "claves" => include_str!("../../../../circuits/drumk66/claves.txt"),
        "conga" => include_str!("../../../../circuits/drumk66/conga.txt"),
        "cow-bell" => include_str!("../../../../circuits/drumk66/cow-bell.txt"),
        "cymbal-1" => include_str!("../../../../circuits/drumk66/cymbal-1.txt"),
        "cymbal-2" => include_str!("../../../../circuits/drumk66/cymbal-2.txt"),
        "cymbals-coil" => include_str!("../../../../circuits/drumk66/cymbals-coil.txt"),
        "guiro" => include_str!("../../../../circuits/drumk66/guiro.txt"),
        "hi-hat" => include_str!("../../../../circuits/drumk66/hi-hat.txt"),
        "large-bongo" => include_str!("../../../../circuits/drumk66/large-bongo.txt"),
        "noise" => include_str!("../../../../circuits/drumk66/noise.txt"),
        "quijada" => include_str!("../../../../circuits/drumk66/quijada.txt"),
        "rim" => include_str!("../../../../circuits/drumk66/rim.txt"),
        "small-bongo" => include_str!("../../../../circuits/drumk66/small-bongo.txt"),
        "snare-1" => include_str!("../../../../circuits/drumk66/snare-1.txt"),
        "snare-2" => include_str!("../../../../circuits/drumk66/snare-2.txt"),
        "supply" => include_str!("../../../../circuits/drumk66/supply.txt"),
        "tambourine" => include_str!("../../../../circuits/drumk66/tambourine.txt"),
        "trigger" => include_str!("../../../../circuits/drumk66/trigger.txt"),
        _ => panic!("no list {name}"),
    })
}

/// A voice's last resistor, which ends at a net that all voices share. Here that is ground: what flows then is what `amp` gets, and there the resistor is once more, with what is behind it.
/// That comes to the same as one circuit (Norton).
pub fn sends(list: &Parts, b: &mut Board, name: &str, to: &str) {
    let p = list.take(name);
    assert!(p.kind == "resistor", "{name} is no resistor");
    b.r(p.other(to), "gnd", p.number());
}
/// A coil. Solved in steps it would ring a little too low with the capacitors `beside` it, so it is made smaller by as much.
pub fn coil(list: &Parts, b: &mut Board, name: &str, beside: &str, sr: f64) {
    let (p, farads) = (list.take(name), beside.split(' ').map(|c| list.part(c).number()).sum::<f64>());
    let half = (0.5 / ((p.number() * farads).sqrt() * sr)).min(1.3);
    let [x, y] = [0, 1].map(|i| b.at(p.ends[i]));
    b.c.inductor(x, y, p.number() * (half / half.tan()).powi(2));
}
/// A trimmer with two ends, moved by the panel: and its ohms. `way`: whether it falls as it is turned up.
pub fn trimmer(list: &Parts, b: &mut Board, name: &str, way: &str) -> (Which, f64) {
    let (which, ohms) = list.track(b, name, way);
    b.c.goes(which, [track(ohms, 0.0), track(ohms, 1.0)]);
    (which, ohms)
}
/// A pot whose halves the panel moves, if it has so many ohms.
pub fn divider(list: &Parts, b: &mut Board, name: &str, ohms: f64) -> [Which; 2] {
    let (two, is) = list.divider(b, name, "B");
    assert!(is == ohms, "{name} has {is} ohms");
    for h in two { b.c.goes(h, halves(ohms, 1.0)) }
    two
}
/// What a track conducts with this share of its ohms.
#[inline]
pub fn track(ohms: f64, share: f64) -> f64 { 1.0 / (ohms * share.clamp(0.0, 1.0) + END) }
/// What a volume knob is to the voice before it, and the share of that voice's volts at its wiper, which goes on through so many ohms to the bus, which is ground to it as in `sends`.
#[inline]
pub fn knob(ohms: f64, on: f64, at: f64) -> [f64; 2] {
    let at = at.clamp(0.0, 1.0);
    let below = 1.0 / (1.0 / (ohms * at + END) + 1.0 / on);
    let all = ohms * (1.0 - at) + END + below;
    [1.0 / all, below / all]
}
/// The same as a moving resistor, at every place of the knob.
pub fn knobs_load(b: &mut Board, net: &'static str, ohms: f64, on: f64) -> Which {
    let which = b.moving(net, "gnd");
    b.c.goes(which, [0.9 / (ohms + 2.0 * END), 1.1 * knob(ohms, on, 1.0)[0]]);
    which
}
/// Two diodes of one type in series, as one of twice the volts.
pub fn in_series(list: &Parts, b: &mut Board, [first, second]: [&str; 2], from: &'static str) {
    let p = list.both(first, second);
    let at = b.at(from);
    b.c.diode(at, synth_dsp::circuit::GROUND, p.of_type("is"), 2.0 * p.of_type("slope") * VT);
}

/// A circuit with its supply on, and `K` knobs as they were last set.
#[derive(Clone)]
pub struct Drawn<const K: usize> {
    pub steps: Steps<1>,
    parts: [Which; K],
    sizes: [f64; K],
    /// How many supplies come before its inputs.
    first: usize,
}
impl<const K: usize> Drawn<K> {
    /// `inputs` with what they are at rest, and `out`, by the names of their nodes; `knobs` with the siemens they have at rest.
    pub fn new(mut b: Board, written: Written<1>, inputs: &[(In, f64)], out: &[&'static str], knobs: [(Which, f64); K], sr: f64) -> Self {
        let out: Vec<_> = out.iter().map(|n| b.volts(n)).collect();
        let first = b.supplied();
        Self { steps: b.rested(written, inputs, &out, &knobs, sr), parts: knobs.map(|k| k.0), sizes: knobs.map(|k| k.1), first }
    }
    #[inline]
    pub fn turn(&mut self, sizes: [f64; K]) {
        for i in 0..K { if sizes[i] != self.sizes[i] { self.steps.size(self.parts[i], 0, sizes[i]) } }
        self.sizes = sizes;
    }
    #[inline]
    pub fn next<const E: usize, const O: usize>(&mut self, x: [f64; E]) -> [f64; O] {
        for (i, x) in x.into_iter().enumerate() { self.steps.input(self.first + i, 0, x) }
        self.steps.process();
        std::array::from_fn(|i| self.steps.output(i)[0])
    }
    pub fn settle(&mut self) { self.steps.reset() }
}

/// A circuit that a stroke moves at once and that then only runs down, over tens of milliseconds. For `QUICK_S` after the stroke it is solved at each sample, and then `SLOW_HZ` times a
/// second, with straight lines between.
#[derive(Clone)]
pub struct Paced<const K: usize, const O: usize> {
    quick: Drawn<K>,
    slow: Drawn<K>,
    /// Samples since the stroke, and how many until `slow` takes over; how many one step of that stands for, and how many of those have passed.
    since: u32,
    settled: u32,
    each: u32,
    at: u32,
    from: [f64; O],
    to: [f64; O],
}
const SLOW_HZ: f64 = 12e3;
/// As long as a key's stroke lasts, and its end.
const QUICK_S: f64 = 0.007;
/// `at` before there is anything to go on from.
const AT_REST: u32 = u32::MAX;
/// `at` when `slow` has just taken over.
const HANDED: u32 = u32::MAX - 1;
impl<const K: usize, const O: usize> Paced<K, O> {
    pub fn new(circuit: impl Fn(f64) -> Drawn<K>, sr: f64) -> Self {
        let each = (sr / SLOW_HZ).round().max(1.0);
        let settled = (QUICK_S * sr) as u32;
        Self { quick: circuit(sr), slow: circuit(sr / each), since: settled + 1, settled, each: each as u32, at: AT_REST, from: [0.0; O], to: [0.0; O] }
    }
    /// The next sample has a stroke.
    pub fn strike(&mut self) {
        if self.since > self.settled { self.quick.steps.take_over(&self.slow.steps) }
        self.since = 0;
    }
    #[inline]
    pub fn next<const E: usize>(&mut self, x: [f64; E], knobs: [f64; K]) -> [f64; O] {
        if self.since <= self.settled {
            self.quick.turn(knobs);
            self.to = self.quick.next(x);
            if self.since == self.settled {
                self.slow.steps.take_over(&self.quick.steps);
                self.at = HANDED;
            }
            self.since += 1;
            return self.to;
        }
        if self.at >= self.each {
            self.slow.turn(knobs);
            let to = self.slow.next(x);
            // what a capacitor hands over is its volts without its current, which is where it stood half a step before: so the first step ends after half of one
            (self.at, self.from) = match self.at {
                AT_REST => (0, to),
                HANDED => (self.each / 2, std::array::from_fn(|i| 2.0 * self.to[i] - to[i])),
                _ => (0, self.to),
            };
            self.to = to;
        }
        self.at += 1;
        let share = self.at as f64 / self.each as f64;
        std::array::from_fn(|i| self.from[i] + (self.to[i] - self.from[i]) * share)
    }
    pub fn settle(&mut self) {
        self.quick.settle();
        self.slow.settle();
        (self.since, self.at) = (self.settled + 1, AT_REST);
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.quick.steps.missed + self.slow.steps.missed }
}

/// A circuit whose transistors switch each other. In a sample in which no answer is found it goes on in steps a sixteenth as long.
#[derive(Clone)]
pub struct Switches<const K: usize> {
    circuit: Drawn<K>,
    fine: Drawn<K>,
}
pub const FINER: usize = 16;
impl<const K: usize> Switches<K> {
    pub fn new(circuit: impl Fn(f64) -> Drawn<K>, sr: f64) -> Self { Self { circuit: circuit(sr), fine: circuit(FINER as f64 * sr) } }
    #[inline]
    pub fn next<const E: usize, const O: usize>(&mut self, x: [f64; E], knobs: [f64; K]) -> [f64; O] {
        self.circuit.turn(knobs);
        let was = self.circuit.steps.missed;
        let y = self.circuit.next(x);
        if self.circuit.steps.missed == was { return y }
        // the capacitors still have what they had before it
        self.circuit.steps.missed = was;
        self.fine.turn(knobs);
        self.fine.steps.take_over(&self.circuit.steps);
        // between two of these the switching may still have no answer. That is over by the last, and the capacitors wait for it
        let was = self.fine.steps.missed;
        for _ in 1..FINER { self.fine.next::<E, O>(x); }
        self.fine.steps.missed = was;
        let y = self.fine.next(x);
        self.circuit.steps.take_over(&self.fine.steps);
        y
    }
    /// Puts a capacitor at these volts.
    pub fn charge(&mut self, which: usize, volts: f64) { self.circuit.steps.charge(which, 0, volts) }
    pub fn settle(&mut self) { self.circuit.settle() }
    /// Samples without an answer.
    pub fn lost(&self) -> [usize; 2] { [self.circuit.steps.missed, self.fine.steps.missed] }
    /// There were only so many after all.
    pub fn found(&mut self, lost: [usize; 2]) { [self.circuit.steps.missed, self.fine.steps.missed] = lost }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.lost().iter().sum() }
    /// Where it is now is where it starts from.
    pub fn begins_here(&mut self) { self.circuit.steps.begins_here() }
}
