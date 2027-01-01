//! What the drums' circuits share: a drawing that is solved, the triangle oscillators that never pass through the solver, and the noise generator.
//!
//! Each drum's parts are in its list in `circuits/drumr83`, from Roland's service notes for the TR-909 of 15 June 1984; `scripts/drumr83_circuits.py` has the same circuits for ngspice, typed on their own.

use synth_dsp::{
    board::{Board, END, VT},
    circuit::GROUND,
    parts::Parts,
    solver::{In, Which},
    steps::{Steps, Written},
};

/// What a small transistor has between its collector and its base, for nodes that hang on nothing else while it is shut.
pub const WITHIN: f64 = 3e-12;
/// How far an op-amp's output goes on 15 V.
pub const SWING: f64 = 14.0;

/// What a knob's track conducts at this share of it.
pub fn track(ohms: f64, share: f32) -> f64 {
    1.0 / (ohms * share.clamp(0.0, 1.0) as f64 + END)
}
/// The gain that a transistor has forwards where only its base counts: that of a 2SD1469. The two that are of another type, Q11 and Q18, pass for one (F-1711).
const GAIN: f64 = 300.0;
/// What a transistor's base takes when its collector is about as low as its emitter, as a junction to ground: for a circuit that only sees the base.
pub fn takes(list: &Parts, b: &mut Board, name: &str) {
    let q = list.take(name);
    assert!(q.kind == "npn", "{name} is no npn");
    let base = b.at(q.ends[0]);
    b.c.diode(base, GROUND, q.of_type("is") * (1.0 / GAIN + 1.0 / q.of_type("reverse")), VT);
}
/// `WITHIN` at each of these nets.
pub fn within(b: &mut Board, nets: &[&'static str]) {
    for n in nets { b.stray(n, "gnd", WITHIN); }
}
/// An amplifier whose feedback is a knob: out come volts for all of its track, so the knob itself is only a number.
pub fn into_level(list: &Parts, b: &mut Board, amplifier: &str, knob: &str) {
    list.ideal(b, amplifier);
    let p = list.take(knob);
    assert!(p.kind == "pot" && p.ends.len() == 2 && p.taper() == "B", "{knob} is no such knob");
    b.r(p.ends[0], p.ends[1], p.number());
}
/// What several resistors come to side by side.
pub fn beside(ohms: impl IntoIterator<Item = f64>) -> f64 {
    1.0 / ohms.into_iter().map(|r| 1.0 / r).sum::<f64>()
}
/// What share of the way an integrator's capacitor goes in a sample while a transistor holds it through a resistor.
pub fn held(ohms: f64, farads: f64, sr: f64) -> f64 {
    1.0 - (-1.0 / (ohms * farads * sr)).exp()
}

// OLD
/// One of the transistors that turn a drum down, marked (S) on the drawing: collector, base, and an emitter at the amplifier's input, which stays at ground. They work backwards for half of
/// every wave, so their gain that way round counts: 3.3 gives the recorded unit's balance of noise and body in the snare drum (F-1122).
pub fn turns_down(b: &mut Board, collector: &'static str, base: &'static str, sum: &'static str, reverse: f64) {
    let [k, b_, e] = [collector, base, sum].map(|n| b.at(n));
    b.c.npn(b_, k, e, 1e-14, 300.0, reverse);
    b.c(base, "gnd", WITHIN);
}
pub const S: f64 = 3.3;
/// What a transistor's base takes when its collector is about as low as its emitter, as a junction to ground: for a circuit that only sees the base. `reverse`: its gain backwards.
pub fn old_takes(b: &mut Board, base: &'static str, reverse: f64) {
    let base = b.at(base);
    b.c.diode(base, GROUND, 1e-14 * (1.0 / 300.0 + 1.0 / reverse), VT);
}
/// Two diodes against each other, which make a triangle nearly a sine.
pub fn round(b: &mut Board, x: &'static str) {
    b.d("gnd", x);
    b.d(x, "gnd");
}
/// The amplifier with LEVEL: out come volts for `ohms`, all of the knob, so the knob itself is only a number.
pub fn old_into_level(b: &mut Board, sum: &'static str, ohms: f64) {
    let (sum, out) = (b.at(sum), b.at("out"));
    b.c.amplifier(GROUND, sum, out);
    b.c.resistor(sum, out, ohms);
}

// END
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
    /// `inputs` with what they are at rest, and `out`, by the names of their nodes; `knobs` with the siemens they have at rest. `next` sets the first of the inputs, and the others stay as they are.
    pub fn new(mut b: Board, written: Written<1>, inputs: &[(&'static str, f64)], out: &[&'static str], knobs: [(Which, f64); K], sr: f64) -> Self {
        let inputs: Vec<_> = inputs.iter().map(|(n, x)| (In::Volts(b.at(n)), *x)).collect();
        let out: Vec<_> = out.iter().map(|n| b.volts(n)).collect();
        let first = b.supplied();
        Self { steps: b.rested(written, &inputs, &out, &knobs, sr), parts: knobs.map(|k| k.0), sizes: knobs.map(|k| k.1), first }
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
    pub fn settle(&mut self) {
        self.steps.reset();
    }
}

/// The circuit that makes a drum's envelopes, with the trigger as its first input. While that lasts, and until its edges have settled, it is solved at each sample. After that its capacitors
/// only run down, over tens of milliseconds, so the same circuit is solved `SLOW_HZ` times a second, with straight lines between.
#[derive(Clone)]
pub struct Control<const K: usize, const O: usize> {
    pub quick: Drawn<K>,
    slow: Drawn<K>,
    /// Samples since the trigger ended, and how many until `slow` takes over; how many it stands for, and how many of those have passed.
    since: u32,
    settled: u32,
    each: u32,
    at: u32,
    from: [f64; O],
    to: [f64; O],
}
const SLOW_HZ: f64 = 12e3;
const SETTLED_S: f64 = 0.01;
/// `at` before there is anything to go on from.
const AT_REST: u32 = u32::MAX;
/// `at` when `slow` has just taken over.
const HANDED: u32 = u32::MAX - 1;
impl<const K: usize, const O: usize> Control<K, O> {
    pub fn new(circuit: impl Fn(f64) -> Drawn<K>, sr: f64) -> Self {
        let each = (sr / SLOW_HZ).round().max(1.0);
        let settled = (SETTLED_S * sr) as u32;
        Self { quick: circuit(sr), slow: circuit(sr / each), since: settled + 1, settled, each: each as u32, at: AT_REST, from: [0.0; O], to: [0.0; O] }
    }
    #[inline]
    pub fn next<const E: usize>(&mut self, x: [f64; E], knobs: [f64; K]) -> [f64; O] {
        if x[0] > 0.0 {
            if self.since > self.settled { self.quick.steps.take_over(&self.slow.steps) }
            self.since = 0;
        } else { self.since = self.since.saturating_add(1) }
        if self.since <= self.settled {
            self.quick.turn(knobs);
            self.to = self.quick.next(x);
            if self.since == self.settled {
                self.slow.steps.take_over(&self.quick.steps);
                self.at = HANDED;
            }
            return self.to;
        }
        if self.at >= self.each {
            self.slow.turn(knobs);
            let to = self.slow.next(x);
            // What a capacitor hands over is its volts without its current, which is where it stood half a step before: so the first step ends after half of one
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

/// A Schmitt trigger and an integrator that chase each other: straight up to one threshold and straight down to the other. Between them there is nothing to solve, so the moment it turns falls
/// between two samples, where the solver would round it to one.
#[derive(Clone, Copy, Debug, Default)]
pub struct Triangle {
    pub volts: f64,
    pub down: bool,
}
impl Triangle {
    /// One sample on. `rise` and `fall`: volts it goes in a sample, both above 0; `low` and `high`: where it turns.
    #[inline]
    pub fn next(&mut self, rise: f64, fall: f64, low: f64, high: f64) -> f64 {
        let (mut left, mut turns) = (1.0, 0);
        loop {
            let (rate, end) = if self.down { (-fall, low) } else { (rise, high) };
            let to = (end - self.volts) / rate;
            if to >= left || turns == 8 {
                self.volts += rate * left;
                return self.volts;
            }
            // a threshold that has come nearer than where it is turns it at once
            left -= to.max(0.0);
            if to > 0.0 { self.volts = end }
            self.down = !self.down;
            turns += 1;
        }
    }
    /// While a transistor holds the capacitor through a resistor, it goes to `to` by this share of the way in a sample. Which way it then goes is `down`'s to say.
    #[inline]
    pub fn held(&mut self, to: f64, share: f64) -> f64 {
        self.volts += (to - self.volts) * share;
        self.volts
    }
}

/// The noise that snare drum, bass drum, toms and hand clap share: 31 stages of shift register with an exclusive or of the 13th and the last, clocked by two inverters.
#[derive(Clone)]
pub struct Bits {
    stages: u32,
    clock: f64,
    each: f64,
}
/// IC31 with R184 and C47: 1 / 2.2 RC.
const CLOCK_HZ: f64 = 1.0 / (2.2 * 10e3 * 100e-12);
impl Bits {
    pub fn new(sr: f64) -> Self {
        Self { stages: 0x2a5b_31c7, clock: 0.0, each: CLOCK_HZ / sr }
    }
    pub fn renew(&mut self) { *self = Self { each: self.each, ..Self::new(1.0) } }
    /// Volts, 0 or 15, as the mean over one sample.
    #[inline]
    pub fn next(&mut self) -> f64 {
        let (mut left, mut sum) = (self.each, 0.0);
        while left > 0.0 {
            let part = left.min(1.0 - self.clock);
            if self.stages >> 30 & 1 == 1 { sum += part }
            self.clock += part;
            left -= part;
            if self.clock >= 1.0 - 1e-12 {
                self.clock = 0.0;
                self.stages = self.stages << 1 | (self.stages >> 30 ^ self.stages >> 12) & 1;
            }
        }
        15.0 * sum / self.each
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_triangle_turns_between_samples() {
        let (mut t, mut last, mut ups) = (Triangle::default(), 0.0, vec![]);
        // 3 V a second in steps of 0.7: up to 4 and down to -4 at half the speed
        for i in 0..2000 {
            let v = t.next(0.7, 0.35, -4.0, 4.0);
            assert!((-4.0..=4.0).contains(&v));
            if last < 0.0 && v >= 0.0 { ups.push(i as f64 - v / 0.7) }
            last = v;
        }
        for w in ups.windows(2) { assert!((w[1] - w[0] - (8.0 / 0.7 + 8.0 / 0.35)).abs() < 1e-9) }
    }
    /// White up to its clock, half of the time high, and as loud whatever the rate it is solved at.
    #[test]
    fn the_noise_is_even() {
        for sr in [96e3, 384e3] {
            let mut n = Bits::new(sr);
            let y: Vec<f64> = (0..200_000).map(|_| n.next()).collect();
            let mean = y.iter().sum::<f64>() / y.len() as f64;
            let power = y.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / y.len() as f64;
            // bits of 15 V, averaged over so many
            let of = CLOCK_HZ / sr;
            let want = 56.25 * if of >= 1.0 { (of - 1.0 / 3.0) / (of * of) } else { 1.0 - of / 3.0 };
            println!("{sr}: mean {mean:.2} V, {power:.2} for {want:.2}");
            assert!((mean - 7.5).abs() < 0.1 && (power / want - 1.0).abs() < 0.03);
        }
    }
}
