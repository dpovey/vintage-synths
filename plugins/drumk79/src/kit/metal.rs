//! What the cymbal, the hi-hats and the cow bell are made of: eight oscillators that never stop, and pairs of transistors on top of each other,
//! the upper one switched by the oscillators and the lower one opened by an envelope.
//!
//! The upper transistor is on or off, and changes far more often than there are samples to show it. So its changes are worked out between the
//! oscillators' edges, each at its own moment, and every jump and corner is then drawn with the bend that keeps it below half the sample rate.

use super::parts::VT;
use std::sync::LazyLock;

/// Volts from the supply to the lower transistor's base for a current into that: what is left across the upper one, and a junction.
#[inline]
pub fn junction(amps: f32) -> f32 {
    0.03 + VT * ((BETA * amps + 1e-7) / 1e-14).ln()
}
/// The voltage of the ring's own junction.
const JUNCTION: f32 = 0.6;
/// The most the transistors can put across the collector's resistor.
const FULL: f32 = 14.8;
/// Current gain, and the capacitance from collector to base, of the transistors.
const BETA: f32 = 400.0;
const MILLER: f32 = 4.5e-12;

/// The first six meet in pairs to make the ring that the cymbal and the hi-hats are cut from. They have a recorded unit's pitches; the drawing has
/// 272, 8529, 633, 9073, 1458 and 13500 Hz. The last two are the cow bell's, as printed.
pub const PITCHES: [f32; 8] = [281.5, 8998.0, 661.0, 9610.0, 1439.0, 14398.0, 731.0, 3946.0];
/// How long each takes to be seen as high: 10k into a capacitor that some of them have, up to half of 5 V.
const LATE: [f32; 8] = [32.6e-6, 0.0, 32.6e-6, 0.0, 15.2e-6, 0.0, 32.6e-6, 0.0];
/// 10k into that capacitor. The cow bell also hears the rise itself.
const ROUND: f32 = 47e-6;

/// Samples that a bend reaches to either side of a jump, and places between two samples that it is stored for.
const REACH: usize = 8;
const PLACES: usize = 64;
/// What is to be added to the samples around a jump of 1, and around a corner after which the slope is 1 more per sample. One list for each place
/// of the jump between two samples; the second of these is the first that has jumped.
struct Bends {
    jump: Vec<[f32; 2 * REACH]>,
    corner: Vec<[f32; 2 * REACH]>,
}
static BENDS: LazyLock<Bends> = LazyLock::new(|| {
    use std::f64::consts::PI;
    const FINE: usize = 512;
    let n = 2 * REACH * FINE;
    let at = |i: usize| i as f64 / FINE as f64 - REACH as f64;
    // a windowed low-pass well past what can be heard, which lets through nothing that would fold back into that
    let mut h: Vec<f64> = (0..=n).map(|i| {
        let (t, w) = (at(i), PI * i as f64 / n as f64);
        let sinc = if t == 0.0 { 1.0 } else { (CUT * PI * t).sin() / (CUT * PI * t) };
        sinc * (0.42 - 0.5 * (2.0 * w).cos() + 0.08 * (4.0 * w).cos())
    }).collect();
    let sum: f64 = h.iter().sum();
    h.iter_mut().for_each(|x| *x *= FINE as f64 / sum);
    let add_up = |x: &[f64]| -> Vec<f64> {
        let mut z = 0.0;
        std::iter::once(0.0).chain(x.windows(2).map(|w| { z += 0.5 * (w[0] + w[1]) / FINE as f64; z })).collect()
    };
    let step = add_up(&h);
    let ramp = add_up(&step);
    let table = |x: &[f64], plain: fn(f64) -> f64| (0..=PLACES).map(|p| std::array::from_fn(|k| {
        let j = k as f64 + 1.0 - REACH as f64;
        (x[(k + 1) * FINE - p * FINE / PLACES] - if j >= 1.0 { plain(j - p as f64 / PLACES as f64) } else { 0.0 }) as f32
    })).collect();
    Bends { jump: table(&step, |_| 1.0), corner: table(&ramp, |t| t) }
});
/// The bends' low-pass, as a share of half the rate this runs at.
const CUT: f64 = 0.75;

/// A signal whose jumps and corners lie between samples. It is late by `REACH` samples.
#[derive(Clone, Default)]
struct Drawn {
    z: [f32; 2 * REACH],
    at: usize,
}
impl Drawn {
    /// It has jumped by `jump` and got steeper by `corner` per sample, `ago` samples (0..1) before the one that is next.
    #[inline]
    fn bend(&mut self, bends: &Bends, ago: f32, jump: f32, corner: f32) {
        let place = (1.0 - ago).clamp(0.0, 1.0) * PLACES as f32;
        let p = (place as usize).min(PLACES - 1);
        let f = place - p as f32;
        let (j, j1, c, c1) = (&bends.jump[p], &bends.jump[p + 1], &bends.corner[p], &bends.corner[p + 1]);
        for k in 0..2 * REACH {
            self.z[(self.at + k) % (2 * REACH)] += jump * (j[k] + f * (j1[k] - j[k])) + corner * (c[k] + f * (c1[k] - c[k]));
        }
    }
    /// The plain signal in, the drawn one out.
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        self.z[(self.at + REACH) % (2 * REACH)] += x;
        let y = std::mem::take(&mut self.z[self.at]);
        self.at = (self.at + 1) % (2 * REACH);
        y
    }
}

/// From one edge to the next, by how much the ring pulls the upper transistor's base below what opens it: `a * exp(-t / tau) + b` volts. Below zero
/// it is shut.
#[derive(Clone, Copy, Default)]
struct Pull {
    a: f32,
    b: f32,
    tau: f32,
    /// What it pulls through.
    ohms: f32,
}
impl Pull {
    #[inline]
    fn at(&self, secs: f32) -> f32 {
        if self.a == 0.0 { self.b } else { self.a * (-secs / self.tau).exp() + self.b }
    }
    /// Seconds until it is down to `volts`, from a start above that.
    #[inline]
    fn until(&self, volts: f32) -> f32 {
        if self.a > 0.0 && volts > self.b { self.tau * (self.a / (volts - self.b)).ln() } else { f32::INFINITY }
    }
}
/// The stretches between edges that make up one sample, each with the part of the sample that is left at its start.
#[derive(Clone, Default)]
pub struct Stretches {
    at: [(f32, Pull); 20],
    n: usize,
    /// The part of the sample for which the gate was open.
    pub open: f32,
}
impl Stretches {
    fn add(&mut self, left: f32, pull: Pull) {
        self.at[self.n.min(19)] = (left, pull);
        self.n = (self.n + 1).min(20);
    }
}

/// The upper transistor. The ring comes to its base through a resistor and a capacitor, and 47k holds that base up. While the ring pulls enough
/// current out of it, the capacitor sees a junction instead of the 47k.
#[derive(Clone, Default)]
struct Gate {
    /// Volts by which the ring and the capacitor pull.
    pull: f32,
    ohms: f32,
    /// Seconds for the capacitor to follow while it is open, and while it is shut.
    taus: [f32; 2],
    /// The pull it takes.
    enough: f32,
    stretches: Stretches,
}
/// Volts at the base of an upper transistor that carries a milliampere.
const UPPER: f32 = 0.65;
impl Gate {
    fn new(ohms: f32, farads: f32) -> Self {
        let r = 47e3;
        Self { ohms, taus: [ohms * farads, (ohms + r) * farads], enough: UPPER * (1.0 + ohms / r), ..Self::default() }
    }
    /// `secs` without an edge, with `left` of the sample at their start.
    #[inline]
    fn wait(&mut self, mut secs: f32, left: f32, sr: f32) {
        let over = self.pull - self.enough;
        if over > 0.0 {
            let pull = Pull { a: self.pull - UPPER, b: UPPER - self.enough, tau: self.taus[0], ohms: self.ohms };
            self.stretches.add(left, pull);
            let shuts = pull.until(0.0);
            if shuts > secs {
                self.stretches.open += secs * sr;
                self.pull = pull.at(secs) + self.enough;
                return;
            }
            self.stretches.open += shuts * sr;
            self.pull = self.enough;
            secs -= shuts;
        } else {
            self.stretches.add(left, Pull { a: 0.0, b: over, tau: 1.0, ohms: self.ohms });
        }
        self.pull *= (-secs / self.taus[1]).exp();
    }
}

/// The lower transistor's surroundings.
#[derive(Clone, Copy)]
pub struct Base {
    /// Of the collector, with what hangs on it.
    pub ohms: f32,
    /// Farads at its base, and the seconds in which they fill up while the upper one is shut.
    pub farads: f32,
    pub fills: f32,
    /// Seconds in which the pair follows, over and above what the two do in this model. This and the farads are fitted to the calculation of the whole circuit.
    pub slow: f32,
}
/// The lower transistor. What its base holds decides the voltage across the collector's resistor, as far as the upper one carries that.
#[derive(Clone)]
pub struct Stack {
    base: Base,
    charge: f32,
    /// The collector's voltage and how fast it changed at the end of the last stretch.
    pub volts: f32,
    slope: f32,
    drawn: Drawn,
    soft: f32,
}
impl Stack {
    pub fn new(base: Base) -> Self {
        Self { base, charge: 0.0, volts: 0.0, slope: 0.0, drawn: Drawn::default(), soft: 0.0 }
    }
    pub fn reset(&mut self) {
        *self = Self::new(self.base);
    }
    /// Volts by which its base has sunk below where it is while the upper one is open, on average over a sample of which that was `open`.
    pub fn sunk(&self, open: f32) -> f32 {
        (1.0 - open) * self.charge / self.base.farads
    }
    /// Now it is at `volts` and changes by `slope` a second.
    #[inline]
    fn turn(&mut self, volts: f32, slope: f32, left: f32, sr: f32) {
        let (jump, corner) = (volts - self.volts, (slope - self.slope) / sr);
        if jump.abs() + corner.abs() > 1e-6 { self.drawn.bend(&BENDS, left, jump, corner) }
        (self.volts, self.slope) = (volts, slope);
    }
    /// The base alone, for `secs`.
    #[inline]
    fn fill(&mut self, secs: f32, amps: f32) {
        let full = amps * self.base.fills;
        self.charge = full + (self.charge - full) * (-secs / self.base.fills).exp();
        self.charge = self.charge.max(0.0);
    }
    /// One stretch.
    fn run(&mut self, pull: &Pull, secs: f32, left: f32, amps: f32, less: f32, sr: f32) {
        // shut, or with nothing left at its base worth a hundredth of a millivolt
        if pull.at(0.0) <= 0.0 || amps == 0.0 && self.charge < 1e-5 * MILLER {
            self.turn(0.0, 0.0, left, sr);
            self.fill(secs, amps);
            return;
        }
        // for an ampere into this base, and for a volt of pull: the upper one's gain
        let gain = BETA * self.base.ohms;
        let follow = gain * MILLER;
        let carries = gain / pull.ohms;
        let limit = |t: f32| carries * pull.at(t);
        let falls = |t: f32| if pull.a == 0.0 { 0.0 } else { -carries * pull.a * (-t / pull.tau).exp() / pull.tau };
        // what the base holds beyond the most the collector can do is lost through the collector at once
        self.charge = self.charge.min(MILLER * FULL);
        let start = self.charge / MILLER;
        let goal = gain * amps;
        let own = |x: f32| (goal + (start - goal) * (-x / follow).exp()).min(FULL);
        let slope = |v: f32| if v < FULL || goal < FULL { (goal - v) / follow } else { 0.0 };
        let mut t = 0.0;
        // first as the base has it
        if start < limit(0.0) {
            self.turn(start - less, slope(start), left, sr);
            t = secs;
            if limit(secs) < own(secs) {
                // until the two cross, to well under a microsecond
                let (mut lo, mut hi) = (0.0, secs);
                let (mut over, mut under) = (limit(lo) - own(lo), limit(hi) - own(hi));
                for _ in 0..4 {
                    let x = lo + (hi - lo) * (over / (over - under)).clamp(0.05, 0.95);
                    let d = limit(x) - own(x);
                    if d > 0.0 { (lo, over) = (x, d) } else { (hi, under) = (x, d) }
                }
                t = 0.5 * (lo + hi);
                // and from there along their slopes, for a soft sound's error is to be soft too
                t = (t + (limit(t) - own(t)) / (slope(own(t)) - falls(t)).max(1.0)).clamp(lo, hi);
            }
            let v = own(t);
            self.charge = MILLER * v;
            (self.volts, self.slope) = (v - less, slope(v));
            if t == secs { return }
        }
        // then as far as the upper one goes along, down to nothing
        self.turn(limit(t) - less, falls(t), left - t * sr, sr);
        let shuts = pull.until(0.0);
        // it takes the base's current for that, and the rest fills the base
        let mean = |secs: f32| 0.5 * (limit(t) + limit(secs).max(0.0)) / gain;
        if shuts < secs {
            self.fill(shuts - t, amps - mean(shuts));
            self.fill(secs - shuts, amps);
            (self.volts, self.slope) = (-less, falls(shuts));
            self.turn(0.0, 0.0, left - shuts * sr, sr);
        } else {
            self.fill(secs - t, amps - mean(secs));
            (self.volts, self.slope) = (limit(secs) - less, falls(secs));
        }
    }
    /// One sample of the collector's voltage; `amps` is the base's current, from its envelope, and `less` what the voltage is short of while it is
    /// open, for what hangs on it is held less firmly while it is shut.
    #[inline]
    pub fn next(&mut self, gate: &Stretches, amps: f32, less: f32, sr: f32) -> f32 {
        for i in 0..gate.n {
            let (left, pull) = gate.at[i];
            let end = if i + 1 < gate.n { gate.at[i + 1].0 } else { 0.0 };
            self.run(&pull, (left - end) / sr, left, amps, less, sr);
        }
        let x = self.drawn.next(self.volts);
        self.soft += (x - self.soft) * (1.0 - (-1.0 / (self.base.slow * sr)).exp());
        self.soft
    }
}

/// The gates: the hi-hats' and the cymbal's upper one, the cymbal's lower one, the cow bell's.
pub const HAT: usize = 0;
pub const LOW: usize = 1;
pub const BELL: usize = 2;
/// The cow bell's gate is given its two oscillators' difference, the lower and the higher one through three resistors. Volts for each.
const BELL_G: f32 = 1.0 / 680e3 + 1.0 / 220e3 + 1.0 / 100e3;
const EITHER: f32 = 5.0 / 680e3 / BELL_G;
const LOWER: f32 = 5.0 / 220e3 / BELL_G;
const HIGHER: f32 = 5.0 / 100e3 / BELL_G;

/// What an edge is of: one of the oscillators as its gates see it, or the moment the cow bell's lower one begins to rise.
const RISES: usize = 8;

/// The eight oscillators and the three gates they turn.
#[derive(Clone)]
pub struct Metal {
    phase: [f32; 8],
    high: [bool; 8],
    /// Volts of the ring, which comes from the first six.
    ring: f32,
    gates: [Gate; 3],
    /// Seconds since the cow bell's lower one began to rise, while it is up.
    rise: Option<f32>,
}

impl Metal {
    pub fn new() -> Self {
        // now rather than at the first stroke, which must not wait for it
        std::sync::LazyLock::force(&BENDS);
        Self {
            phase: [0.0, 0.31, 0.67, 0.12, 0.83, 0.45, 0.21, 0.58], high: [false; 8], ring: 0.0, rise: None,
            gates: [Gate::new(33e3, 0.001e-6), Gate::new(33e3, 0.01e-6), Gate::new(1.0 / BELL_G, 1e-6)],
        }
    }
    pub fn stretches(&self, gate: usize) -> &Stretches {
        &self.gates[gate].stretches
    }
    /// One sample on. `tune`: the ring's and the cow bell's pitches, as multiples; `on`: which of the two are heard.
    pub fn next(&mut self, tune: [f32; 2], on: [bool; 2], sr: f32) {
        let mut edges = [(0.0f32, 0usize, false); 18];
        let mut n = 0;
        for i in if on[0] { 0 } else { 6 }..if on[1] { 8 } else { 6 } {
            let dt = PITCHES[i] * tune[(i > 5) as usize] / sr;
            let late = (LATE[i] * sr * dt).min(0.45);
            let (from, to) = (self.phase[i], self.phase[i] + dt);
            for (at, what, high) in [(late, i, true), (0.5, i, false), (1.0, RISES, true), (1.0 + late, i, true)] {
                if from < at && at <= to && (what < RISES || i == 6) {
                    // into the order they come in, of which there are few
                    let left = (to - at) / dt;
                    let mut k = n;
                    while k > 0 && edges[k - 1].0 < left {
                        edges[k] = edges[k - 1];
                        k -= 1;
                    }
                    edges[k] = (left, what, high);
                    n += 1;
                }
            }
            self.phase[i] = if to >= 1.0 { to - 1.0 } else { to };
        }
        for g in &mut self.gates { (g.stretches.n, g.stretches.open) = (0, 0.0) }
        let mut left = 1.0;
        for &(at, what, high) in &edges[..n] {
            self.wait(left, at, on, sr);
            left = at;
            if what == RISES { self.rise = Some(0.0) } else { self.edge(what, high) }
        }
        self.wait(left, 0.0, on, sr);
    }
    fn wait(&mut self, from: f32, to: f32, on: [bool; 2], sr: f32) {
        let secs = (from - to) / sr;
        if secs <= 0.0 { return }
        if on[0] { for g in &mut self.gates[..BELL] { g.wait(secs, from, sr) } }
        if !on[1] { return }
        // the cow bell's capacitor hardly moves in so short a time, but its lower oscillator rises slowly enough to shut the gate on its way
        let g = &mut self.gates[BELL];
        let over = g.pull - g.enough;
        let pull = match &mut self.rise {
            Some(t) => {
                let a = LOWER * (-*t / ROUND).exp();
                *t += secs;
                Pull { a, b: over - LOWER, tau: ROUND, ohms: g.ohms }
            }
            None => Pull { a: 0.0, b: over, tau: 1.0, ohms: g.ohms },
        };
        g.stretches.add(from, pull);
        let start = pull.at(0.0);
        let open = if start > 0.0 { pull.until(0.0).min(secs) } else { 0.0 };
        g.stretches.open += open * sr;
        let mean = 0.5 * (start + pull.at(secs)) + g.enough;
        g.pull -= open * (mean - UPPER) / g.taus[0] + (secs - open) * mean / g.taus[1];
    }
    fn edge(&mut self, i: usize, high: bool) {
        let was = self.bell();
        self.high[i] = high;
        if i < 6 {
            let h = &self.high;
            let x = (h[0] ^ h[1]) as u8 + (h[2] ^ h[3]) as u8 + (h[4] ^ h[5]) as u8;
            // 5 V through 10k each and the junction of a follower
            let ring = (5.0 / 3.0 * x as f32 - JUNCTION).max(0.0);
            let fall = std::mem::replace(&mut self.ring, ring) - ring;
            for g in &mut self.gates[..BELL] { g.pull += fall }
            return;
        }
        // its rounded side falls at once
        if i == 6 && !high { self.rise = None }
        self.gates[BELL].pull += was - self.bell();
    }
    fn bell(&self) -> f32 {
        EITHER * (self.high[6] ^ self.high[7]) as u8 as f32 + HIGHER * self.high[7] as u8 as f32
    }
}
