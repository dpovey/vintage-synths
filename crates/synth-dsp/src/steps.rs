//! A circuit with bending parts as a list of steps, made while the plug-in runs: for circuits whose wiring may change, and for several voices at once.
//!
//! `solver::Module` multiplies whole matrices, whatever the circuit is. `Steps` writes down the sums that this one needs and leaves out what is zero. What
//! never changes is worked out when the list is made, what a moving resistor touches when it moves, what depends on the sound once in a
//! sample, and only what a bending part touches in every round. Each step is done for `N` voices together. No machine code is made.
//!
//! Making it takes memory, so never on the audio thread; `process` takes none. It has no links: a circuit is one piece here.
//!
//! The answers are `Module`'s (same rule, same `Curve`s, same limit). A voice that is done stays as it is while others go on, so what it plays doesn't
//! depend on them. The few samples that don't settle at once go to `Slow`, one voice at a time.

use crate::{
    circuit::{Circuit, GROUND, Node},
    solver::{Breath, Curve, In, Linear, Out, PATIENT, Hold, solve_slices},
};
use std::collections::HashMap;

/// How often something has to be worked out.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum When { Once, Moved, Sample, Round }

type Reg = u16;
/// `Less` is a - b * c and `More` a + b * c.
#[derive(Clone, Copy, Debug)]
enum Step { Add(Reg, Reg, Reg), Sub(Reg, Reg, Reg), Mul(Reg, Reg, Reg), Less(Reg, Reg, Reg, Reg), More(Reg, Reg, Reg, Reg), Inverse(Reg, Reg) }
impl Step {
    fn parts(self) -> (Reg, [Option<Reg>; 3]) {
        match self {
            Self::Add(d, a, b) | Self::Sub(d, a, b) | Self::Mul(d, a, b) => (d, [Some(a), Some(b), None]),
            Self::Less(d, a, b, c) | Self::More(d, a, b, c) => (d, [Some(a), Some(b), Some(c)]),
            Self::Inverse(d, a) => (d, [Some(a), None, None]),
        }
    }
}

/// A number that is known when the list is made, or a register, perhaps with the other sign.
#[derive(Clone, Copy, Debug)]
enum Val { Known(f64), In(Reg, bool) }
use Val::{In as Held, Known};
const NOTHING: Val = Known(0.0);
impl Val {
    fn is_nothing(self) -> bool {
        matches!(self, Known(x) if x == 0.0)
    }
    fn minus(self) -> Self {
        match self { Known(x) => Known(-x), Held(r, m) => Held(r, !m) }
    }
}

/// States of the bending parts in which a divisor must not vanish: all flat, all steep, and some of each.
const TRIALS: usize = 5;
type Trial = [f64; TRIALS];

#[derive(Default)]
struct Maker {
    steps: Vec<(When, Step)>,
    when: Vec<When>,
    trial: Vec<Trial>,
    known: HashMap<u64, Reg>,
    values: Vec<(Reg, f64)>,
}
impl Maker {
    fn reg(&mut self, when: When, trial: Trial) -> Reg {
        self.when.push(when);
        self.trial.push(trial);
        Reg::try_from(self.when.len() - 1).expect("a circuit of a sensible size")
    }
    fn leaf(&mut self, when: When, trial: Trial) -> Val {
        Held(self.reg(when, trial), false)
    }
    fn hold(&mut self, v: Val) -> (Reg, bool) {
        match v {
            Held(r, m) => (r, m),
            Known(x) => {
                if let Some(r) = self.known.get(&x.to_bits()) { return (*r, false) }
                let r = self.reg(When::Once, [x; TRIALS]);
                self.known.insert(x.to_bits(), r);
                self.values.push((r, x));
                (r, false)
            }
        }
    }
    fn trial(&self, v: Val) -> Trial {
        match v { Known(x) => [x; TRIALS], Held(r, m) => self.trial[r as usize].map(|x| if m { -x } else { x }) }
    }
    fn when(&self, v: Val) -> When {
        match v { Known(_) => When::Once, Held(r, _) => self.when[r as usize] }
    }
    fn step(&mut self, of: &[Reg], trial: Trial, step: impl Fn(Reg) -> Step) -> Reg {
        let when = of.iter().map(|r| self.when[*r as usize]).max().unwrap();
        let d = self.reg(when, trial);
        self.steps.push((when, step(d)));
        d
    }
    fn mul(&mut self, a: Val, b: Val) -> Val {
        match (a, b) {
            (Known(x), Known(y)) => Known(x * y),
            (Known(x), v) | (v, Known(x)) if x == 0.0 => { let _ = v; NOTHING }
            (Known(x), v) | (v, Known(x)) if x == 1.0 => v,
            (Known(x), v) | (v, Known(x)) if x == -1.0 => v.minus(),
            _ => {
                let (t, u) = (self.trial(a), self.trial(b));
                let ((a, m), (b, n)) = (self.hold(a), self.hold(b));
                let t = std::array::from_fn(|i| t[i] * u[i] * if m != n { -1.0 } else { 1.0 });
                Held(self.step(&[a, b], t, |d| Step::Mul(d, a, b)), m != n)
            }
        }
    }
    fn add(&mut self, a: Val, b: Val) -> Val {
        if let (Known(x), Known(y)) = (a, b) { return Known(x + y) }
        if a.is_nothing() { return b }
        if b.is_nothing() { return a }
        let (t, u) = (self.trial(a), self.trial(b));
        let sum: Trial = std::array::from_fn(|i| t[i] + u[i]);
        let ((a, m), (b, n)) = (self.hold(a), self.hold(b));
        match (m, n) {
            (false, false) => Held(self.step(&[a, b], sum, |d| Step::Add(d, a, b)), false),
            (false, true) => Held(self.step(&[a, b], sum, |d| Step::Sub(d, a, b)), false),
            (true, false) => Held(self.step(&[a, b], sum, |d| Step::Sub(d, b, a)), false),
            (true, true) => Held(self.step(&[a, b], sum.map(|x| -x), |d| Step::Add(d, a, b)), true),
        }
    }
    /// a - b * c
    fn less(&mut self, a: Val, b: Val, c: Val) -> Val {
        // in one step only if the product isn't needed less often than the sum
        let product = self.when(b).max(self.when(c));
        let whole = [a, b, c].iter().all(|v| !matches!(v, Known(x) if x.abs() == 1.0 || *x == 0.0));
        if !whole || product < self.when(a) || product == When::Once {
            let p = self.mul(b, c);
            return self.add(a, p.minus());
        }
        let (t, u, w) = (self.trial(a), self.trial(b), self.trial(c));
        let ((a, l), (b, m), (c, n)) = (self.hold(a), self.hold(b), self.hold(c));
        // with a's sign taken out
        let t = std::array::from_fn(|i| (t[i] - u[i] * w[i]) * if l { -1.0 } else { 1.0 });
        let r = if (m != n) == l { self.step(&[a, b, c], t, |d| Step::Less(d, a, b, c)) } else { self.step(&[a, b, c], t, |d| Step::More(d, a, b, c)) };
        Held(r, l)
    }
    fn inverse(&mut self, a: Val) -> Val {
        if let Known(x) = a { return Known(1.0 / x) }
        let (r, m) = self.hold(a);
        let t = self.trial[r as usize].map(|x| 1.0 / x);
        Held(self.step(&[r], t, |d| Step::Inverse(d, r)), m)
    }
}

/// A part that bends, as the rounds need it. Moving resistors aren't among them.
#[derive(Clone, Copy)]
struct Part { curve: Curve, size: Reg, slope: Reg, rest: Reg, solved: Reg }

/// The circuit's equations solved in whole for what the parts see, for one voice whose rounds go astray. Moving resistors are among the parts here.
#[derive(Clone)]
struct Slow {
    curves: Vec<Curve>,
    sizes: Vec<Reg>,
    /// Which of `Steps::parts` it is.
    part: Vec<Option<usize>>,
    by_state: Vec<Vec<f64>>,
    by_part: Vec<Vec<f64>>,
    by_input: Vec<Vec<f64>>,
    open: Vec<f64>,
    v: Vec<f64>,
    slope: Vec<f64>,
    rest: Vec<f64>,
    x: Vec<f64>,
    m: Vec<f64>,
}

/// `N` voices of a circuit.
#[derive(Clone)]
pub struct Steps<const N: usize> {
    moved: Vec<Step>,
    sample: Vec<Step>,
    round: Vec<Step>,
    end: Vec<Step>,
    r: Vec<[f64; N]>,
    parts: Vec<Part>,
    /// The size's register, for every bending part in the order of the circuit, and if it is a moving resistor.
    sizes: Vec<(Reg, bool)>,
    inputs: Vec<Reg>,
    /// Now, and what they come to.
    states: Vec<(Reg, Reg)>,
    rate: Vec<f64>,
    outputs: Vec<Reg>,
    v: Vec<[f64; N]>,
    before: Vec<[f64; N]>,
    told: Vec<[f64; N]>,
    slow: Option<Slow>,
    /// The divisors that change from round to round. As many are below 0 as when all is flat, or an even number more, where an answer lasts.
    divisors: Vec<Reg>,
    odd: bool,
    dirty: bool,
    breath: [Breath; N],
    /// Rounds in the last sample; and samples of a voice that needed the slow way, or didn't settle at all.
    pub rounds: usize,
    pub strayed: usize,
    pub missed: usize,
}

impl<const N: usize> Steps<N> {
    /// None if some node's voltage isn't determined, as when a wire is missing.
    pub fn new(c: &Circuit, inputs: &[In], outputs: &[Out], sample_rate: f64) -> Option<Self> {
        let n = c.nodes;
        let mut k = Maker::default();
        let mut a = vec![vec![NOTHING; n]; n];
        let mut b = vec![NOTHING; n];
        let rate: Vec<f64> = c.capacitors.iter().map(|c| 2.0 * c.2 * sample_rate).collect();
        // each current that depends on a voltage: from and to, controlled by the first against the second
        let stamp = |k: &mut Maker, a: &mut Vec<Vec<Val>>, (from, to): (Node, Node), (plus, minus): (Node, Node), g: Val| {
            for (row, g) in [(from, g), (to, g.minus())] {
                for (column, g) in [(plus, g), (minus, g.minus())] { if row != GROUND && column != GROUND { a[row][column] = k.add(a[row][column], g) } }
            }
        };
        for (x, y, g) in c.resistors.iter().copied().chain(c.capacitors.iter().zip(&rate).map(|(c, g)| (c.0, c.1, *g))) {
            stamp(&mut k, &mut a, (x, y), (x, y), Known(g));
        }
        for &(base, collector, emitter, gm) in &c.transistors { stamp(&mut k, &mut a, (collector, emitter), (base, emitter), Known(gm)) }
        let leaf = |k: &mut Maker, when, trial| match k.leaf(when, trial) { Held(r, _) => r, Known(_) => unreachable!() };
        let into = |k: &mut Maker, b: &mut Vec<Val>, node: Node, x: Val| if node != GROUND { b[node] = k.add(b[node], x) };
        let states: Vec<Reg> = c.capacitors.iter().map(|_| leaf(&mut k, When::Sample, [0.0; TRIALS])).collect();
        for (c, s) in c.capacitors.iter().zip(&states) {
            into(&mut k, &mut b, c.0, Held(*s, false));
            into(&mut k, &mut b, c.1, Held(*s, true));
        }
        let (mut parts, mut sizes) = (vec![], vec![]);
        for (i, bend) in c.bends.iter().enumerate() {
            let swept = matches!(bend.curve, Curve::Swept);
            let size = leaf(&mut k, When::Moved, [bend.size.abs().max(1e-6); TRIALS]);
            sizes.push((size, swept));
            let (g, rest) = if swept { (Held(size, false), NOTHING) } else {
                let steep = bend.curve.steep(bend.size);
                let g = leaf(&mut k, When::Round, [0.0, steep, if i % 2 == 0 { steep } else { 0.0 }, if i % 3 == 0 { 0.0 } else { steep }, 0.3 * steep]);
                let rest = leaf(&mut k, When::Round, [0.0; TRIALS]);
                parts.push((i, Part { curve: bend.curve, size, slope: g, rest, solved: 0 }));
                (Held(g, false), Held(rest, false))
            };
            for &(from, to, x) in &bend.flows {
                let g = k.mul(g, Known(x));
                stamp(&mut k, &mut a, (from, to), bend.across, g);
                let rest = k.mul(rest, Known(x));
                into(&mut k, &mut b, from, rest.minus());
                into(&mut k, &mut b, to, rest);
            }
        }
        let xs: Vec<Reg> = inputs.iter().map(|_| leaf(&mut k, When::Sample, [0.0; TRIALS])).collect();
        for (i, x) in inputs.iter().zip(&xs) { if let In::Amps(node) = i { into(&mut k, &mut b, *node, Held(*x, false)) } }
        // what flows out of a source into everything else: its row before it says something else
        let delivered: Vec<(Vec<Val>, Val)> = outputs.iter().map(|o| match o {
            Out::Amps(s) => { assert!(c.sources.contains(s), "only a source delivers a current"); (a[*s].clone(), b[*s]) }
            Out::Volts(..) => (vec![], NOTHING),
        }).collect();
        for s in &c.sources {
            a[*s].fill(NOTHING);
            (a[*s][*s], b[*s]) = (Known(1.0), NOTHING);
        }
        for (i, x) in inputs.iter().zip(&xs) { if let In::Volts(s) = i { assert!(c.sources.contains(s), "volts come in at a source"); b[*s] = Held(*x, false) } }
        for &(plus, minus, out) in &c.amplifiers {
            a[out].fill(NOTHING);
            b[out] = NOTHING;
            for (node, x) in [(plus, 1.0), (minus, -1.0)] { if node != GROUND { a[out][node] = k.add(a[out][node], Known(x)) } }
        }

        let (volts, divisors) = eliminate(&mut k, a, b)?;
        let odd = divisors.iter().filter(|d| k.trial[**d as usize][0] < 0.0).count() % 2 == 1;
        let between = |k: &mut Maker, (p, m): (Node, Node)| {
            let (p, m) = (if p == GROUND { NOTHING } else { volts[p] }, if m == GROUND { NOTHING } else { volts[m] });
            k.add(p, m.minus())
        };
        // a register that has it with its own sign
        let own = |k: &mut Maker, v: Val| match v {
            Held(r, false) => r,
            Held(r, true) => { let (z, _) = k.hold(NOTHING); let t = k.trial[r as usize].map(|x| -x); k.step(&[z, r], t, |d| Step::Sub(d, z, r)) }
            v => k.hold(v).0,
        };
        for (i, p) in &mut parts {
            let v = between(&mut k, c.bends[*i].across);
            p.solved = own(&mut k, v);
        }
        let states: Vec<(Reg, Reg)> = c.capacitors.iter().zip(&states).zip(&rate).map(|((c, s), g)| {
            let v = between(&mut k, (c.0, c.1));
            let v = k.mul(v, Known(2.0 * g));
            let next = k.add(v, Held(*s, true));
            (*s, own(&mut k, next))
        }).collect();
        let outputs: Vec<Reg> = outputs.iter().zip(delivered).map(|(o, (row, given))| {
            let v = match o {
                Out::Volts(p, m) => between(&mut k, (*p, *m)),
                Out::Amps(_) => row.iter().zip(&volts).fold(given.minus(), |sum, (g, v)| k.less(sum, g.minus(), *v)),
            };
            own(&mut k, v)
        }).collect();

        // backwards from what is wanted: the parts in every round, the rest when all is settled
        let parts: Vec<Part> = parts.into_iter().map(|p| p.1).collect();
        let mut often = vec![false; k.when.len()];
        let mut ever = vec![false; k.when.len()];
        for r in parts.iter().map(|p| &p.solved).chain(&divisors) { often[*r as usize] = true }
        for r in outputs.iter().chain(states.iter().map(|s| &s.1)) { ever[*r as usize] = true }
        let (mut moved, mut sample, mut round, mut end) = (vec![], vec![], vec![], vec![]);
        for (when, step) in k.steps.iter().rev() {
            let (d, of) = step.parts();
            let (o, e) = (often[d as usize], ever[d as usize]);
            for r in of.into_iter().flatten() { often[r as usize] |= o; ever[r as usize] |= e }
            if !o && !e { continue }
            match when { When::Once | When::Moved => &mut moved, When::Sample => &mut sample, When::Round if o => &mut round, When::Round => &mut end }.push(*step);
        }
        for list in [&mut moved, &mut sample, &mut round, &mut end] { list.reverse() }

        let mut r = vec![[0.0; N]; k.when.len()];
        for (at, x) in &k.values { r[*at as usize] = [*x; N] }
        for (s, bend) in sizes.iter().zip(&c.bends) { r[s.0 as usize] = [bend.size; N] }
        let slow = Slow::new(c, inputs, &sizes, sample_rate);
        let (bends, outs) = (parts.len(), outputs.len());
        Some(Self {
            moved, sample, round, end, r, parts, sizes, inputs: xs, states, rate, outputs, slow, divisors, odd,
            v: vec![[0.0; N]; bends], before: vec![[0.0; N]; bends], told: vec![[0.0; N]; outs],
            dirty: true, breath: [Breath::default(); N], rounds: 0, strayed: 0, missed: 0,
        })
    }
    /// How many steps: when a resistor moved, in a sample, in every round, and when all is settled.
    pub fn count(&self) -> [usize; 4] {
        [&self.moved, &self.sample, &self.round, &self.end].map(Vec::len)
    }
    /// As `Module::size`, for one voice.
    #[inline]
    pub fn size(&mut self, which: usize, voice: usize, size: f64) {
        let (r, swept) = self.sizes[which];
        let old = &mut self.r[r as usize][voice];
        self.dirty |= swept && *old != size;
        *old = size;
    }
    #[inline]
    pub fn input(&mut self, i: usize, voice: usize, x: f64) {
        self.r[self.inputs[i] as usize][voice] = x;
    }
    /// What came out in the last sample.
    #[inline]
    pub fn output(&self, i: usize) -> [f64; N] {
        self.told[i]
    }
    /// The capacitors of `old`, in the order they were added, keep their volts, and new ones after them are empty. It must have the same sample rate.
    pub fn take_over(&mut self, old: &Self) {
        for i in 0..self.states.len().min(old.states.len()) {
            let x = self.rate[i] / old.rate[i];
            self.r[self.states[i].0 as usize] = old.r[old.states[i].0 as usize].map(|s| s * x);
        }
        if self.v.len() == old.v.len() { (self.v, self.before) = (old.v.clone(), old.before.clone()) }
    }
    pub fn reset(&mut self) {
        for voice in 0..N { self.empty(voice) }
    }
    /// One voice, as at the start.
    pub fn empty(&mut self, voice: usize) {
        for s in &self.states { self.r[s.0 as usize][voice] = 0.0 }
        for x in self.v.iter_mut().chain(&mut self.before).chain(&mut self.told) { x[voice] = 0.0 }
    }

    /// One sample of every voice.
    #[inline]
    pub fn process(&mut self) {
        if self.dirty { walk(&self.moved, &mut self.r); self.dirty = false }
        walk(&self.sample, &mut self.r);
        let mut going = [true; N];
        for round in 1..=PATIENT {
            self.rounds = round;
            self.bend();
            walk(&self.round, &mut self.r);
            self.compare(&mut going, round);
            if going == [false; N] { break }
        }
        // an answer that doesn't last is none
        for l in 0..N { going[l] |= self.divisors.iter().fold(self.odd, |odd, d| odd ^ (self.r[*d as usize][l] < 0.0)) }
        let mut lost = [false; N];
        if going != [false; N] {
            for voice in 0..N {
                if !going[voice] { self.breath[voice].spent(1); continue }
                self.strayed += 1;
                lost[voice] = !self.slowly(voice);
            }
            self.bend();
            walk(&self.round, &mut self.r);
        }
        walk(&self.end, &mut self.r);
        for (told, o) in self.told.iter_mut().zip(&self.outputs) { *told = self.r[*o as usize] }
        // the next sample starts from where this one was heading, unless that is far
        for ((p, v), before) in self.parts.iter().zip(&mut self.v).zip(&mut self.before) {
            let (now, reach) = (self.r[p.solved as usize], p.curve.reach());
            for l in 0..N {
                let far = now[l] - before[l];
                v[l] = now[l] + if far.abs() < reach { far } else { 0.0 };
            }
            *before = now;
        }
        // a sum over all is a number only if each is
        let mut sum = [0.0; N];
        for r in self.states.iter().map(|s| s.1).chain(self.outputs.iter().copied()) { for l in 0..N { sum[l] += self.r[r as usize][l] * 0.0 } }
        if lost == [false; N] && sum == [0.0; N] {
            for (s, next) in &self.states { self.r[*s as usize] = self.r[*next as usize] }
            return;
        }
        for l in 0..N {
            if !lost[l] && sum[l] == 0.0 {
                for (s, next) in &self.states { self.r[*s as usize][l] = self.r[*next as usize][l] }
            } else {
                // silent for this sample, and the capacitors keep their charge
                self.missed += 1;
                if self.states.iter().all(|s| self.r[s.0 as usize][l].is_finite()) {
                    for x in self.v.iter_mut().chain(&mut self.before).chain(&mut self.told) { x[l] = 0.0 }
                } else {
                    self.empty(l);
                }
            }
        }
    }
    /// A straight line through every part, where it was.
    #[inline]
    fn bend(&mut self) {
        for (p, v) in self.parts.iter().zip(&self.v) {
            let size = self.r[p.size as usize];
            let (amps, slope) = p.curve.at_all(v);
            let slope: [f64; N] = std::array::from_fn(|l| size[l] * slope[l]);
            self.r[p.slope as usize] = slope;
            self.r[p.rest as usize] = std::array::from_fn(|l| size[l] * amps[l] - slope[l] * v[l]);
        }
    }
    /// Which voices have a part that moved, and moves those.
    #[inline]
    fn compare(&mut self, going: &mut [bool; N], round: usize) {
        let mut far = [0.0f64; N];
        for (p, v) in self.parts.iter().zip(&self.v) {
            let (to, per) = (&self.r[p.solved as usize], 1.0 / p.curve.near());
            // so that what is no number is far
            for l in 0..N { let d = (to[l] - v[l]).abs() * per; far[l] = if d <= far[l] { far[l] } else { d } }
        }
        for l in 0..N { going[l] &= !(far[l] <= 1.0) }
        if *going == [false; N] { return }
        for (p, v) in self.parts.iter().zip(&mut self.v) {
            let to = &self.r[p.solved as usize];
            for l in 0..N { if going[l] { v[l] = p.curve.step(v[l], to[l], round) } }
        }
    }
    /// Finds where one voice's parts come to rest, or false.
    #[cold]
    fn slowly(&mut self, voice: usize) -> bool {
        let Some(slow) = &mut self.slow else { return false };
        let states = self.states.iter().map(|s| self.r[s.0 as usize][voice]);
        for (i, open) in slow.open.iter_mut().enumerate() {
            *open = slow.by_state[i].iter().zip(states.clone()).map(|(a, s)| a * s).sum::<f64>()
                + slow.by_input[i].iter().zip(&self.inputs).map(|(a, x)| a * self.r[*x as usize][voice]).sum::<f64>();
        }
        for (v, p) in slow.v.iter_mut().zip(&slow.part) { *v = p.map_or(0.0, |p| self.before[p][voice]) }
        let most = self.breath[voice].rounds();
        let sizes = |r: Reg| self.r[r as usize][voice];
        let found = slow.solve(sizes, most);
        self.breath[voice].spent(found.unwrap_or(most));
        for (i, p) in slow.part.iter().enumerate() { if let Some(p) = p { self.v[*p][voice] = slow.v[i] } }
        found.is_some()
    }
}

/// Every node's voltage, and the divisors that change from round to round. Takes next what makes the fewest steps in every round, among the divisors that vanish in none of the trials.
fn eliminate(k: &mut Maker, mut a: Vec<Vec<Val>>, mut b: Vec<Val>) -> Option<(Vec<Val>, Vec<Reg>)> {
    let n = b.len();
    let (mut rows, mut columns): (Vec<usize>, Vec<usize>) = ((0..n).collect(), (0..n).collect());
    let (mut order, mut divisors) = (vec![], vec![]);
    let cost = |w: When| match w { When::Once => 0.0, When::Moved => 1e-3, When::Sample => 0.3, When::Round => 2.0 };
    while !rows.is_empty() {
        let mut best: Option<(bool, f64, usize, usize)> = None;
        for &c in &columns {
            let most: Trial = std::array::from_fn(|t| rows.iter().map(|r| k.trial(a[*r][c])[t].abs()).fold(0.0, f64::max));
            for &r in &rows {
                if a[r][c].is_nothing() { continue }
                let trial = k.trial(a[r][c]);
                if trial.iter().any(|x| !(x.abs() > 1e-18)) { continue }
                let sound = trial.iter().zip(most).all(|(x, most)| x.abs() >= 1e-3 * most);
                let p = k.when(a[r][c]);
                let mut sum = cost(p);
                for &q in rows.iter().filter(|q| **q != r && !a[**q][c].is_nothing()) {
                    let f = p.max(k.when(a[q][c]));
                    sum += cost(f);
                    for v in columns.iter().filter(|x| **x != c).map(|x| a[r][*x]).chain([b[r]]) { if !v.is_nothing() { sum += cost(f.max(k.when(v))) } }
                }
                if best.is_none_or(|(s, x, ..)| (sound, -sum) > (s, -x)) { best = Some((sound, sum, r, c)) }
            }
        }
        let (_, _, r, c) = best?;
        rows.retain(|x| *x != r);
        columns.retain(|x| *x != c);
        let inverse = k.inverse(a[r][c]);
        if let Held(d, _) = a[r][c] && k.when[d as usize] == When::Round { divisors.push(d) }
        for &q in &rows {
            if a[q][c].is_nothing() { continue }
            let f = k.mul(a[q][c], inverse);
            for &x in &columns { if !a[r][x].is_nothing() { a[q][x] = k.less(a[q][x], f, a[r][x]) } }
            if !b[r].is_nothing() { b[q] = k.less(b[q], f, b[r]) }
        }
        order.push((r, c, inverse, columns.clone()));
    }
    let mut volts = vec![NOTHING; n];
    for (r, c, inverse, later) in order.into_iter().rev() {
        let mut x = b[r];
        for j in later { if !a[r][j].is_nothing() { x = k.less(x, a[r][j], volts[j]) } }
        volts[c] = k.mul(x, inverse);
    }
    Some((volts, divisors))
}

#[inline]
fn walk<const N: usize>(steps: &[Step], r: &mut [[f64; N]]) {
    for step in steps {
        let (d, x) = match *step {
            Step::Add(d, a, b) => { let (a, b) = (&r[a as usize], &r[b as usize]); (d, std::array::from_fn(|l| a[l] + b[l])) }
            Step::Sub(d, a, b) => { let (a, b) = (&r[a as usize], &r[b as usize]); (d, std::array::from_fn(|l| a[l] - b[l])) }
            Step::Mul(d, a, b) => { let (a, b) = (&r[a as usize], &r[b as usize]); (d, std::array::from_fn(|l| a[l] * b[l])) }
            Step::Less(d, a, b, c) => { let (a, b, c) = (&r[a as usize], &r[b as usize], &r[c as usize]); (d, std::array::from_fn(|l| a[l] - b[l] * c[l])) }
            Step::More(d, a, b, c) => { let (a, b, c) = (&r[a as usize], &r[b as usize], &r[c as usize]); (d, std::array::from_fn(|l| a[l] + b[l] * c[l])) }
            Step::Inverse(d, a) => { let a = &r[a as usize]; (d, std::array::from_fn(|l| 1.0 / a[l])) }
        };
        r[d as usize] = x;
    }
}

impl Slow {
    fn new(c: &Circuit, inputs: &[In], sizes: &[(Reg, bool)], sample_rate: f64) -> Option<Self> {
        let z = Linear::new(c, inputs, sample_rate)?;
        let (s, b) = (c.capacitors.len(), c.bends.len());
        let row = |i: usize, from: usize, n: usize| (from..from + n).map(|d| z.between(d, c.bends[i].across.0, c.bends[i].across.1)).collect::<Vec<f64>>();
        let mut parts = 0;
        Some(Self {
            curves: c.bends.iter().map(|b| b.curve).collect(),
            sizes: sizes.iter().map(|s| s.0).collect(),
            part: sizes.iter().map(|s| (!s.1).then(|| { parts += 1; parts - 1 })).collect(),
            by_state: (0..b).map(|i| row(i, 0, s)).collect(),
            by_part: (0..b).map(|i| row(i, s, b)).collect(),
            by_input: (0..b).map(|i| row(i, s + b, inputs.len())).collect(),
            open: vec![0.0; b], v: vec![0.0; b], slope: vec![0.0; b], rest: vec![0.0; b], x: vec![0.0; b], m: vec![0.0; b * b],
        })
    }
    /// As a `Module` does it after `PATIENT` rounds, from what is in `v`: how many rounds it took.
    fn solve(&mut self, size: impl Fn(Reg) -> f64, most: usize) -> Option<usize> {
        let b = self.curves.len();
        let mut hold = Hold::all();
        for round in 1..=most {
            for i in 0..b {
                let (amps, slope) = self.curves[i].at(self.v[i]);
                let size = size(self.sizes[i]);
                self.slope[i] = size * slope;
                self.rest[i] = size * amps - self.slope[i] * self.v[i];
            }
            loop {
                for i in 0..b {
                    let row = &self.by_part[i];
                    let held = hold.share() * row.iter().zip(&self.slope).map(|(k, g)| (k * g).abs()).sum::<f64>();
                    for j in 0..b { self.m[i * b + j] = (i == j) as u8 as f64 * (1.0 + held) - row[j] * self.slope[j] }
                    self.x[i] = self.open[i] + row.iter().zip(&self.rest).map(|(k, i)| k * i).sum::<f64>() + held * self.v[i];
                }
                let sign = solve_slices(&mut self.m, &mut self.x, b);
                if sign > 0.0 { break }
                if !hold.more() { return None }
            }
            let near = (0..b).all(|i| (self.x[i] - self.v[i]).abs() <= self.curves[i].near());
            if near && hold.share() == 0.0 { return Some(round) }
            for i in 0..b { self.v[i] = self.curves[i].step(self.v[i], self.x[i], PATIENT + round) }
            hold.less();
        }
        None
    }
}

#[cfg(test)]
mod tests;
