//! A circuit with bending parts as a list of steps, made while the plug-in runs: for circuits whose wiring may change, and for several voices at once.
//!
//! `solver::Module` multiplies whole matrices, whatever the circuit is. `Steps` writes down the sums that this one needs and leaves out what is zero. What
//! never changes is worked out when the list is made, what a moving resistor touches when it moves, what depends on the sound once in a
//! sample, and only what a bending part touches in every round. Each step is done for `N` voices together. No machine code is made while it runs.
//!
//! For a circuit whose wiring stays, `Steps::write` writes the lists down as Rust, and `Steps::by` runs that in their place, several times as fast.
//!
//! Making it takes memory, so never on the audio thread; `process` takes none. It has no links: a circuit is one piece here.
//!
//! The answers are `Module`'s (same rule, same `Curve`s, same limit). A voice that is done stays as it is while others go on, so what it plays doesn't
//! depend on them. The few samples that don't settle at once go to `Slow`, one voice at a time.

use crate::{
    circuit::{Circuit, GROUND, Node},
    solver::{Breath, Curve, In, Linear, Out, PATIENT, STUCK, Hold, exp, plus, solve_slices},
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
    /// Two numbers that are the same get a register each. Whether two sums of the same parts are the same to the last bit depends on the sample rate, and
    /// `Written` code has to fit all of them.
    apart: bool,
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
                if !self.apart && let Some(r) = self.known.get(&x.to_bits()) { return (*r, false) }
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
struct Part {
    curve: Curve,
    size: Reg,
    slope: Reg,
    rest: Reg,
    solved: Reg,
    /// See `opens_at`.
    knee: f64,
}

/// The circuit's equations solved in whole for what the parts see, for one voice whose rounds go astray.
#[derive(Clone)]
struct Slow {
    /// Bending parts and moving resistors, in the order of the circuit.
    all: usize,
    /// For each of them, a row: what it sees of each capacitor's state, each part's current and each input.
    by_state: Vec<Vec<f64>>,
    by_part: Vec<Vec<f64>>,
    by_input: Vec<Vec<f64>>,
    /// Of those, the moving resistors, and the bending parts in the order of `Steps::parts`.
    moving: Vec<(usize, Reg)>,
    bending: Vec<(usize, Curve, Reg)>,
    /// The parts' currents, as columns, and what the capacitors and inputs give, when the moving resistors have done their part.
    folded: Vec<f64>,
    a: Vec<f64>,
    v: Vec<f64>,
    was: Vec<f64>,
    slope: Vec<f64>,
    rest: Vec<f64>,
    x: Vec<f64>,
    m: Vec<f64>,
}

/// The lists of one circuit as Rust code, made by `Steps::write`: the same sums, without looking each of them up. For `Steps::by`.
#[derive(Clone, Copy)]
pub struct Written<const N: usize> {
    /// Of the lists that it was written from.
    pub mark: u64,
    /// The equation and the node that each step of the elimination took. Left to itself it may choose otherwise at another sample rate.
    pub order: &'static [(usize, usize)],
    /// In a sample, in every round, and when all is settled.
    pub lists: [fn(&mut [[f64; N]]); 3],
}

/// So many parts, or voices of them, are worked out together.
const LANES: usize = 8;
type Lanes = [f64; LANES];

/// What the rounds need of `LANES` parts, each voice of each in a lane of its own. Lanes that are left over see 0 V and stay there.
#[derive(Clone)]
struct Bunch {
    /// Nothing but diodes and junctions, which are most of what there is.
    diodes: bool,
    /// `Curve::power`: what the volts are multiplied by, and between what that is kept.
    power: [Lanes; 3],
    /// 1 over the volts that two answers may differ by, and `Curve::plain`, and the parts' `knee`.
    near: Lanes,
    far: Lanes,
    high: Lanes,
    knee: Lanes,
    /// Where these are among all registers of all voices.
    size: [u32; LANES],
    slope: [u32; LANES],
    rest: [u32; LANES],
    solved: [u32; LANES],
    /// What the parts came to in this round.
    to: Lanes,
}
impl Bunch {
    /// `nothing` is a register that stays 0, and what is written to the one after it is not read.
    fn all<const N: usize>(parts: &[Part], nothing: usize) -> Vec<Self> {
        let lanes: Vec<(&Part, usize)> = parts.iter().flat_map(|p| (0..N).map(move |l| (p, l))).collect();
        lanes.chunks(LANES).map(|c| {
            let each = |f: &dyn Fn(&Part) -> f64, or: f64| std::array::from_fn(|i| c.get(i).map_or(or, |p| f(p.0)));
            let at = |f: &dyn Fn(&Part) -> Reg, or: usize| std::array::from_fn(|i| c.get(i).map_or(or * N, |p| f(p.0) as usize * N + p.1) as u32);
            Self {
                diodes: c.iter().all(|p| matches!(p.0.curve, Curve::Diode(_))),
                power: std::array::from_fn(|i| each(&|p| p.curve.power()[i], 0.0)),
                near: each(&|p| 1.0 / p.curve.near(), 0.0), far: each(&|p| p.curve.plain()[0], f64::INFINITY), high: each(&|p| p.curve.plain()[1], f64::INFINITY), knee: each(&|p| p.knee, f64::INFINITY),
                size: at(&|p| p.size, nothing), slope: at(&|p| p.slope, nothing + 1), rest: at(&|p| p.rest, nothing + 1), solved: at(&|p| p.solved, nothing), to: [0.0; LANES],
            }
        }).collect()
    }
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
    bunches: Vec<Bunch>,
    /// The size's register, for every bending part in the order of the circuit, and if it is a moving resistor.
    sizes: Vec<(Reg, bool)>,
    inputs: Vec<Reg>,
    /// Now, and what they come to.
    states: Vec<(Reg, Reg)>,
    rate: Vec<f64>,
    outputs: Vec<Reg>,
    /// Where each part is thought to be, and where it was a sample ago; with some to spare at the end, so that whole bunches fit.
    v: Vec<[f64; N]>,
    before: Vec<[f64; N]>,
    told: Vec<[f64; N]>,
    /// Which part's current a capacitor forgets after each sample: `Circuit::switched`.
    forgets: Vec<(usize, usize)>,
    /// How a voice starts: its capacitors, `v` and `before`, one after the other.
    first: Vec<f64>,
    /// For `shared`: how the sample began, and the sums.
    spare: Vec<[f64; N]>,
    slow: Slow,
    /// The divisors that change from round to round. Where an answer lasts, as many are below 0 as when every part is flat, or an even number more or
    /// fewer. `odd`: how it is when all are flat, with the moving resistors as they are.
    divisors: Vec<Reg>,
    odd: [bool; N],
    dirty: bool,
    /// See `by`.
    written: Option<Written<N>>,
    order: Vec<(usize, usize)>,
    breath: [Breath; N],
    /// Samples in a row that were silent.
    silent: [usize; N],
    /// Rounds in the last sample; and samples of a voice that needed the slow way, or didn't settle at all.
    pub rounds: usize,
    pub strayed: usize,
    /// Rounds of the slow way, over all voices: see `slow_sums`.
    pub slow_rounds: usize,
    pub missed: usize,
}

impl<const N: usize> Steps<N> {
    /// None if some node's voltage isn't determined, as when a wire is missing. Bending parts and moving resistors alone don't determine one: a node needs a
    /// way through fixed ones or a capacitor.
    pub fn new(c: &Circuit, inputs: &[In], outputs: &[Out], sample_rate: f64) -> Option<Self> {
        Self::made(c, inputs, outputs, sample_rate, None)
    }
    /// The same, going by code that was written from this circuit instead of by the lists. It goes by the lists if the circuit is another one by now, or if a
    /// part conducts exactly 1 at this sample rate, as 1 uF does at 500 kHz: then a sum less is needed.
    pub fn by(written: Written<N>, c: &Circuit, inputs: &[In], outputs: &[Out], sample_rate: f64) -> Option<Self> {
        let made = |order| Self::made(c, inputs, outputs, sample_rate, Some(order));
        match made(written.order) {
            Some(mut s) if s.mark() == written.mark => { s.written = Some(written); Some(s) }
            _ => made(&[]),
        }
    }
    /// The same with its supply on, as it is after some minutes: `given` are the inputs then, and stay until others are set. `reset` brings its capacitors back to this, and leaves inputs and sizes as they are.
    /// Not for an oscillator, which never rests, and mind the moving resistors: this is where it rests with the sizes that the circuit was drawn with.
    pub fn at_rest(written: Option<Written<N>>, c: &Circuit, inputs: &[In], outputs: &[Out], sample_rate: f64, given: &[f64]) -> Option<Self> {
        let make = |c: &Circuit, rate| match written { Some(w) => Self::by(w, c, inputs, outputs, rate), None => Self::new(c, inputs, outputs, rate) };
        // a step a second, with the rule that doesn't swing, and the supplies come up slowly
        let mut slow = c.clone();
        slow.all_emptied();
        // which `switched` can't do; at rest it is the pair that it was made from
        for bend in &mut slow.bends {
            let Curve::Mean(volts, _) = bend.curve else { continue };
            (bend.curve, bend.charges) = (Curve::Pair(volts), None);
        }
        let mut slow = make(&slow, 1.0)?;
        for i in 0..400 {
            for (k, x) in given.iter().enumerate() { for l in 0..N { slow.input(k, l, x * (i as f64 / 50.0).min(1.0)) } }
            slow.process();
        }
        let mut it = make(c, sample_rate)?;
        it.take_over(&slow);
        for (k, x) in given.iter().enumerate() { for l in 0..N { it.input(k, l, *x) } }
        // what such a pair sends into its capacitor is forgotten between samples, so that rests a little elsewhere
        if !it.forgets.is_empty() { for _ in 0..1000 { it.process() } }
        it.begins_here();
        Some(it)
    }
    fn made(c: &Circuit, inputs: &[In], outputs: &[Out], sample_rate: f64, order: Option<&[(usize, usize)]>) -> Option<Self> {
        let n = c.nodes;
        let mut k = Maker { apart: order.is_some(), ..Maker::default() };
        let mut a = vec![vec![NOTHING; n]; n];
        let mut b = vec![NOTHING; n];
        let rate = c.rates(sample_rate);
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
                parts.push((i, Part { curve: bend.curve, size, slope: g, rest, solved: 0, knee: f64::INFINITY }));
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

        let (volts, divisors, order) = eliminate(&mut k, a, b, order.unwrap_or(&[]))?;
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
        let damping = |i| c.steps(i);
        let states: Vec<(Reg, Reg)> = c.capacitors.iter().zip(&states).zip(&rate).enumerate().map(|(i, ((c, s), g))| {
            let (v, steps) = (between(&mut k, (c.0, c.1)), damping(i));
            let v = k.mul(v, Known(steps * g));
            let was = if steps == 2.0 { Held(*s, true) } else { k.mul(Held(*s, true), Known(steps - 1.0)) };
            let next = k.add(v, was);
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

        // two more for `Bunch`
        let mut r = vec![[0.0; N]; k.when.len() + 2];
        for (at, x) in &k.values { r[*at as usize] = [*x; N] }
        for (s, bend) in sizes.iter().zip(&c.bends) { r[s.0 as usize] = [bend.size; N] }
        let slow = Slow::new(c, inputs, &sizes, sample_rate)?;
        let bunches = Bunch::all::<N>(&parts, k.when.len());
        let (bends, outs) = ((bunches.len() * LANES).div_ceil(N), outputs.len());
        let forgets: Vec<_> = c.bends.iter().filter(|b| !matches!(b.curve, Curve::Swept)).enumerate().filter_map(|(i, b)| b.charges.map(|s| (s, i))).collect();
        assert!(forgets.iter().all(|f| c.steps(f.0) == 2.0), "a `switched` pair needs the trapezoidal rule");
        let first = vec![0.0; states.len() + 2 * bends];
        let spare = vec![[0.0; N]; 2 * (states.len() + bends) + outs];
        Some(Self {
            moved, sample, round, end, r, parts, bunches, sizes, inputs: xs, states, rate, outputs, forgets, first, spare, slow, divisors, odd: [false; N],
            v: vec![[0.0; N]; bends], before: vec![[0.0; N]; bends], told: vec![[0.0; N]; outs],
            dirty: true, written: None, order, breath: [Breath::default(); N], silent: [0; N], rounds: 0, strayed: 0, slow_rounds: 0, missed: 0,
        })
    }
    /// Sums of `count` that take as long as one of the `slow_rounds`: measured with about 10, 18 and 38 bending parts.
    pub fn slow_sums(&self) -> usize {
        3 * self.slow.bending.len().pow(2)
    }
    /// How many steps: when a resistor moved, in a sample, in every round, and when all is settled.
    pub fn count(&self) -> [usize; 4] {
        [&self.moved, &self.sample, &self.round, &self.end].map(Vec::len)
    }
    /// How many bending parts.
    pub fn bending(&self) -> usize {
        self.parts.len()
    }
    /// What tells these lists from any others: which sums, of which registers, in which order. The parts' values aren't in it.
    pub fn mark(&self) -> u64 {
        let text = format!("{:?}{:?}{:?}", self.sample, self.round, self.end);
        text.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
    }
    /// A diode or junction that opens goes to the volts at which it conducts so much at once, instead of creeping up to them: for a circuit that is overdriven,
    /// where such a sample would otherwise take more rounds than it gets, or be missed. An answer that both ways find is the same. Choose less than what the parts carry at rest,
    /// and call it again if their sizes change.
    pub fn opens_at(&mut self, amperes: f64) {
        for p in &mut self.parts { if let Curve::Diode(volts) = p.curve { p.knee = volts * (amperes / self.r[p.size as usize][0]).ln() } }
        self.bunches = Bunch::all::<N>(&self.parts, self.r.len() - 2);
    }
    pub fn is_written(&self) -> bool {
        self.written.is_some()
    }
    #[cfg(test)]
    pub(crate) fn by_lists(&mut self) {
        self.written = None;
    }
    /// The lists as Rust code, to go into a file: for a circuit that is always the same, and too slow otherwise.
    pub fn write(&self) -> String {
        let lists = [("sample", &self.sample), ("round", &self.round), ("end", &self.end)];
        let mut out = format!("pub const WRITTEN: Written<{N}> = Written {{\n    mark: {:#x},\n    order: &{:?},\n    lists: [sample, round, end],\n}};\n", self.mark(), self.order);
        // what anything but the list itself reads has to go back into the registers
        let read: Vec<Reg> = self.parts.iter().map(|p| p.solved).chain(self.divisors.iter().copied()).chain(self.outputs.iter().copied()).chain(self.states.iter().map(|s| s.1)).collect();
        for (i, (name, list)) in lists.iter().enumerate() {
            let elsewhere: std::collections::HashSet<Reg> = lists.iter().enumerate().filter(|(k, _)| *k != i)
                .flat_map(|(_, l)| l.1.iter().flat_map(|s| s.parts().1)).flatten().chain(read.iter().copied()).collect();
            let made: std::collections::HashSet<Reg> = list.iter().map(|s| s.parts().0).collect();
            out += &format!("\nfn {name}(r: &mut [[f64; {N}]]) {{\n    let r: &mut [[f64; {N}]; {}] = r.first_chunk_mut().unwrap();\n", self.r.len() - 2);
            let from = |x: Reg| if made.contains(&x) { format!("x{x}") } else { format!("r[{x}]") };
            for step in list.iter() {
                let (d, sum) = match *step {
                    Step::Add(d, a, b) => (d, format!("add({}, {})", from(a), from(b))),
                    Step::Sub(d, a, b) => (d, format!("sub({}, {})", from(a), from(b))),
                    Step::Mul(d, a, b) => (d, format!("mul({}, {})", from(a), from(b))),
                    Step::Less(d, a, b, c) => (d, format!("less({}, {}, {})", from(a), from(b), from(c))),
                    Step::More(d, a, b, c) => (d, format!("more({}, {}, {})", from(a), from(b), from(c))),
                    Step::Inverse(d, a) => (d, format!("inverse({})", from(a))),
                };
                out += &format!("    let x{d} = {sum};\n");
            }
            let mut kept: Vec<Reg> = made.intersection(&elsewhere).copied().collect();
            kept.sort();
            for d in kept { out += &format!("    r[{d}] = x{d};\n") }
            out += "}\n";
        }
        out
    }
    /// One of the lists: 0 in a sample, 1 in every round, 2 when all is settled.
    #[inline]
    fn go(&mut self, which: usize) {
        match &self.written {
            Some(w) => (w.lists[which])(&mut self.r),
            None => walk([&self.sample, &self.round, &self.end][which], &mut self.r),
        }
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
    /// The capacitors of `old`, in the order they were added, keep their volts, and new ones after them are empty. If its sample rate is another one, it must be at rest.
    /// Sizes and inputs are not taken over: set them. Nor is what `begins_here` kept: call it again once this has come to rest, or it will start empty.
    pub fn take_over(&mut self, old: &Self) {
        for i in 0..self.states.len().min(old.states.len()) {
            let x = self.rate[i] / old.rate[i];
            self.r[self.states[i].0 as usize] = old.r[old.states[i].0 as usize].map(|s| s * x);
        }
        // `v` is filled up to whole bunches, so its length doesn't tell
        if self.parts.len() == old.parts.len() {
            self.v.copy_from_slice(&old.v);
            self.before.copy_from_slice(&old.before);
        }
    }
    pub fn reset(&mut self) {
        for voice in 0..N { self.empty(voice) }
    }
    /// Charges capacitor `i` of one voice to these volts, with nothing flowing into it.
    pub fn charge(&mut self, i: usize, voice: usize, volts: f64) {
        self.r[self.states[i].0 as usize][voice] = self.rate[i] * volts;
    }
    /// The volts of capacitor `i` of one voice, as `charge` takes them: where they will be half a sample from now, if it goes on as it did. To carry them to a circuit
    /// whose capacitors are others, or in another order; `take_over` is for the same ones.
    pub fn charged(&self, i: usize, voice: usize) -> f64 {
        self.r[self.states[i].0 as usize][voice] / self.rate[i]
    }
    /// The first voice as it is now is how every voice starts from now on: for a circuit whose supply charges it.
    pub fn begins_here(&mut self) {
        let states = self.states.iter().map(|s| self.r[s.0 as usize][0]);
        self.first = states.chain(self.v.iter().chain(&self.before).map(|x| x[0])).collect();
        self.reset();
    }
    /// One voice, as at the start.
    pub fn empty(&mut self, voice: usize) {
        let (states, volts) = self.first.split_at(self.states.len());
        for (s, x) in self.states.iter().zip(states) { self.r[s.0 as usize][voice] = *x }
        for (v, x) in self.v.iter_mut().chain(&mut self.before).zip(volts) { v[voice] = *x }
        for x in &mut self.told { x[voice] = 0.0 }
        self.silent[voice] = 0;
    }

    /// One sample of every voice.
    #[inline]
    pub fn process(&mut self) {
        if self.dirty { self.moved() }
        self.go(0);
        let mut going = [true; N];
        for round in 1..=PATIENT {
            self.rounds = round;
            self.bend();
            self.go(1);
            self.compare(&mut going, round);
            if going == [false; N] { break }
        }
        // an answer that doesn't last is none
        let odd = self.odd();
        for l in 0..N { going[l] |= odd[l] != self.odd[l] }
        let mut lost = [false; N];
        // the same whatever the other voices do
        for l in 0..N { if !going[l] { self.breath[l].spent(1) } }
        if going != [false; N] {
            for voice in (0..N).filter(|l| going[*l]) {
                self.strayed += 1;
                lost[voice] = !self.slowly(voice);
            }
            self.bend();
            self.go(1);
        }
        self.go(2);
        for &(state, part) in &self.forgets {
            let (p, next) = (self.parts[part], self.states[state].1 as usize);
            for l in 0..N { self.r[next][l] -= self.r[p.rest as usize][l] + self.r[p.slope as usize][l] * self.r[p.solved as usize][l] }
        }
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
            self.silent = [0; N];
            return;
        }
        for l in 0..N {
            if !lost[l] && sum[l] == 0.0 {
                for (s, next) in &self.states { self.r[*s as usize][l] = self.r[*next as usize][l] }
                self.silent[l] = 0;
            } else {
                // silent for this sample, and the capacitors keep their charge, unless that leads nowhere
                self.missed += 1;
                self.silent[l] += 1;
                if self.silent[l] < STUCK && self.states.iter().all(|s| self.r[s.0 as usize][l].is_finite()) {
                    for x in self.v.iter_mut().chain(&mut self.before).chain(&mut self.told) { x[l] = 0.0 }
                } else {
                    self.empty(l);
                }
            }
        }
    }
    /// One sample in which inputs jump at some moment within it. `ways`: what the inputs `which` are, and for which share of the sample. Each is solved for the whole sample from the same
    /// start, and the capacitors and outputs get the mean. So an edge counts for as long as it lasts, though the parts that it switches bend: at one voltage in
    /// the middle they would do something else. A share of 0 costs nothing.
    pub fn shared<const K: usize, const W: usize>(&mut self, which: [usize; K], ways: [([f64; K], f64); W]) {
        if let Some((x, _)) = ways.iter().find(|w| w.1 == 1.0) {
            for (i, x) in which.iter().zip(x) { for l in 0..N { self.input(*i, l, *x) } }
            return self.process();
        }
        let (s, b, o) = (self.states.len(), self.v.len(), self.told.len());
        for (i, (now, _)) in self.states.iter().enumerate() { self.spare[i] = self.r[*now as usize] }
        self.spare[s..s + b].copy_from_slice(&self.v);
        self.spare[s + b..s + 2 * b].copy_from_slice(&self.before);
        self.spare[s + 2 * b..].fill([0.0; N]);
        for (x, share) in ways.iter().filter(|w| w.1 != 0.0) {
            for (i, (now, _)) in self.states.iter().enumerate() { self.r[*now as usize] = self.spare[i] }
            self.v.copy_from_slice(&self.spare[s..s + b]);
            self.before.copy_from_slice(&self.spare[s + b..s + 2 * b]);
            for (i, x) in which.iter().zip(x) { for l in 0..N { self.input(*i, l, *x) } }
            self.process();
            let sums = &mut self.spare[s + 2 * b..];
            for (sum, now) in sums.iter_mut().zip(self.states.iter().map(|s| &self.r[s.0 as usize]).chain(&self.told)) { for l in 0..N { sum[l] += share * now[l] } }
        }
        let sums = &self.spare[s + 2 * b..];
        for (i, (now, _)) in self.states.iter().enumerate() { self.r[*now as usize] = sums[i] }
        self.told.copy_from_slice(&sums[s..s + o]);
    }
    /// Works out what the moving resistors touch.
    fn moved(&mut self) {
        self.dirty = false;
        walk(&self.moved, &mut self.r);
        for p in &self.parts { (self.r[p.slope as usize], self.r[p.rest as usize]) = ([0.0; N], [0.0; N]) }
        self.go(1);
        self.odd = self.odd();
    }
    /// Which voices have an odd number of divisors below 0.
    #[inline]
    fn odd(&self) -> [bool; N] {
        self.divisors.iter().fold([false; N], |odd, d| { let d = &self.r[*d as usize]; std::array::from_fn(|l| odd[l] ^ (d[l] < 0.0)) })
    }
    /// A straight line through every part, where it was.
    #[inline]
    fn bend(&mut self) {
        let (r, v) = (self.r.as_flattened_mut(), self.v.as_flattened());
        for (i, (b, v)) in self.bunches.iter().zip(v.as_chunks::<LANES>().0).enumerate() {
            let [per, lo, hi] = &b.power;
            let e: Lanes = exp(std::array::from_fn(|l| (v[l] * per[l]).max(lo[l]).min(hi[l])));
            let size: Lanes = std::array::from_fn(|l| r[b.size[l] as usize]);
            let (amps, slope): (Lanes, Lanes) = if b.diodes { (std::array::from_fn(|l| e[l] - 1.0), std::array::from_fn(|l| e[l] * per[l])) } else {
                let (mut amps, mut slope) = ([0.0; LANES], [0.0; LANES]);
                for l in 0..LANES {
                    let at = i * LANES + l;
                    let Some(p) = self.parts.get(at / N) else { break };
                    (amps[l], slope[l]) = match p.curve { Curve::Mean(..) => p.curve.since(self.before[at / N][at % N], v[l], size[l]), curve => curve.at_power(v[l], e[l]) };
                }
                (amps, slope)
            };
            let slope: Lanes = std::array::from_fn(|l| size[l] * slope[l]);
            let rest: Lanes = std::array::from_fn(|l| size[l] * amps[l] - slope[l] * v[l]);
            for l in 0..LANES { (r[b.slope[l] as usize], r[b.rest[l] as usize]) = (slope[l], rest[l]) }
        }
    }
    /// Which voices have a part that moved, and moves those.
    #[inline]
    fn compare(&mut self, going: &mut [bool; N], round: usize) {
        let r = self.r.as_flattened();
        let v = self.v.as_flattened_mut().as_chunks_mut::<LANES>().0;
        let mut there = [true; N];
        for (i, (b, v)) in self.bunches.iter_mut().zip(&*v).enumerate() {
            b.to = std::array::from_fn(|l| r[b.solved[l] as usize]);
            let off: Lanes = std::array::from_fn(|l| (b.to[l] - v[l]).abs() * b.near[l]);
            // so that what is no number is far
            if N == 1 { there[0] &= off.iter().fold(0, |n, d| n + (*d <= 1.0) as u64) == LANES as u64 } else { for l in 0..LANES { there[(i * LANES + l) % N] &= off[l] <= 1.0 } }
        }
        for l in 0..N { going[l] &= !there[l] }
        if *going == [false; N] { return }
        for (i, (b, v)) in self.bunches.iter().zip(v).enumerate() {
            // nearly always a part goes the whole way
            let plain = |from: f64, to: f64, l: usize| ((to - from <= b.far[l]) | (to <= b.high[l])) & !((from < b.knee[l]) & (to > b.knee[l]));
            if N == 1 && (0..LANES).fold(0, |n, l| n + plain(v[l], b.to[l], l) as u64) == LANES as u64 { *v = b.to; continue }
            for l in (0..LANES).filter(|l| going[(i * LANES + l) % N]) {
                let (from, to) = (v[l], b.to[l]);
                v[l] = if plain(from, to, l) { to } else if from < b.knee[l] && to > b.knee[l] { b.knee[l] } else { self.parts[(i * LANES + l) / N].curve.step(from, to, round) };
            }
        }
    }
    /// Finds where one voice's parts come to rest, or false.
    #[cold]
    fn slowly(&mut self, voice: usize) -> bool {
        let r = &self.r;
        let at = |i: Reg| r[i as usize][voice];
        for ((v, was), before) in self.slow.v.iter_mut().zip(&mut self.slow.was).zip(&self.before) { (*v, *was) = (before[voice], before[voice]) }
        let most = self.breath[voice].rounds();
        let whole = self.slow.fold(self.states.iter().map(|s| at(s.0)), self.inputs.iter().map(|x| at(*x)), at);
        let found = if whole { self.slow.solve(at, most) } else { None };
        self.slow_rounds += found.unwrap_or(most);
        // the quick rounds before are not counted while there is little left, or it would never get more
        self.breath[voice].spent(if most <= PATIENT { PATIENT } else { PATIENT + found.unwrap_or(most) });
        for (v, found) in self.v.iter_mut().zip(&self.slow.v) { v[voice] = *found }
        found.is_some()
    }
}

/// Every node's voltage, and the divisors that change from round to round. Takes next what makes the fewest steps in every round, among the divisors that vanish in none of the trials; or what
/// `given` says, if that is for so many equations. Says what it took.
fn eliminate(k: &mut Maker, mut a: Vec<Vec<Val>>, mut b: Vec<Val>, given: &[(usize, usize)]) -> Option<(Vec<Val>, Vec<Reg>, Vec<(usize, usize)>)> {
    let n = b.len();
    let (mut rows, mut columns): (Vec<usize>, Vec<usize>) = ((0..n).collect(), (0..n).collect());
    let (mut order, mut divisors, mut taken) = (vec![], vec![], vec![]);
    let cost = |w: When| match w { When::Once => 0.0, When::Moved => 1e-3, When::Sample => 0.3, When::Round => 2.0 };
    while !rows.is_empty() {
        let mut best: Option<(bool, f64, usize, usize)> = None;
        let next = given.get(taken.len()).filter(|_| given.len() == n);
        for &c in columns.iter().filter(|c| next.is_none_or(|x| x.1 == **c)) {
            let most: Trial = std::array::from_fn(|t| rows.iter().map(|r| k.trial(a[*r][c])[t].abs()).fold(0.0, f64::max));
            for &r in rows.iter().filter(|r| next.is_none_or(|x| x.0 == **r)) {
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
        taken.push((r, c));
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
    Some((volts, divisors, taken))
}

/// The sums that `Written` code is made of.
pub mod sums {
    use crate::solver::plus;
    macro_rules! sum { ($name:ident($($a:ident),*) $of:expr) => {
        #[inline(always)]
        pub fn $name<const N: usize>($($a: [f64; N]),*) -> [f64; N] { let of = $of; std::array::from_fn(|l| of($($a[l]),*)) }
    } }
    sum!(add(a, b) |a: f64, b: f64| a + b);
    sum!(sub(a, b) |a: f64, b: f64| a - b);
    sum!(mul(a, b) |a: f64, b: f64| a * b);
    sum!(less(a, b, c) |a: f64, b: f64, c: f64| plus(a, -b, c));
    sum!(more(a, b, c) |a: f64, b: f64, c: f64| plus(a, b, c));
    sum!(inverse(a) |a: f64| 1.0 / a);
}

#[inline]
fn walk<const N: usize>(steps: &[Step], r: &mut [[f64; N]]) {
    for step in steps {
        let (d, x) = match *step {
            Step::Add(d, a, b) => { let (a, b) = (&r[a as usize], &r[b as usize]); (d, std::array::from_fn(|l| a[l] + b[l])) }
            Step::Sub(d, a, b) => { let (a, b) = (&r[a as usize], &r[b as usize]); (d, std::array::from_fn(|l| a[l] - b[l])) }
            Step::Mul(d, a, b) => { let (a, b) = (&r[a as usize], &r[b as usize]); (d, std::array::from_fn(|l| a[l] * b[l])) }
            Step::Less(d, a, b, c) => { let (a, b, c) = (&r[a as usize], &r[b as usize], &r[c as usize]); (d, std::array::from_fn(|l| plus(a[l], -b[l], c[l]))) }
            Step::More(d, a, b, c) => { let (a, b, c) = (&r[a as usize], &r[b as usize], &r[c as usize]); (d, std::array::from_fn(|l| plus(a[l], b[l], c[l]))) }
            Step::Inverse(d, a) => { let a = &r[a as usize]; (d, std::array::from_fn(|l| 1.0 / a[l])) }
        };
        r[d as usize] = x;
    }
}

impl Slow {
    /// None if a node hangs on nothing but bending parts and moving resistors.
    fn new(c: &Circuit, inputs: &[In], sizes: &[(Reg, bool)], sample_rate: f64) -> Option<Self> {
        let z = Linear::new(c, inputs, sample_rate)?;
        let (s, all) = (c.capacitors.len(), c.bends.len());
        let row = |i: usize, from: usize, n: usize| (from..from + n).map(|d| z.between(d, c.bends[i].across.0, c.bends[i].across.1)).collect::<Vec<f64>>();
        let bending: Vec<_> = (0..all).filter(|i| !sizes[*i].1).map(|i| (i, c.bends[i].curve, sizes[i].0)).collect();
        let b = bending.len();
        Some(Self {
            all,
            by_state: (0..all).map(|i| row(i, 0, s)).collect(),
            by_part: (0..all).map(|i| row(i, s, all)).collect(),
            by_input: (0..all).map(|i| row(i, s + all, inputs.len())).collect(),
            moving: (0..all).filter(|i| sizes[*i].1).map(|i| (i, sizes[i].0)).collect(),
            bending,
            folded: vec![0.0; all * (b + 1)], a: vec![0.0; all * all],
            v: vec![0.0; b], was: vec![0.0; b], slope: vec![0.0; b], rest: vec![0.0; b], x: vec![0.0; b], m: vec![0.0; b * b],
        })
    }
    /// Works out `folded` for these capacitors, inputs and moving resistors.
    fn fold(&mut self, states: impl Iterator<Item = f64> + Clone, inputs: impl Iterator<Item = f64> + Clone, size: impl Fn(Reg) -> f64) -> bool {
        let (n, b) = (self.all, self.bending.len());
        self.a.fill(0.0);
        for i in 0..n {
            self.a[i * n + i] = 1.0;
            for &(j, r) in &self.moving { self.a[i * n + j] -= self.by_part[i][j] * size(r) }
            for (c, (j, ..)) in self.bending.iter().enumerate() { self.folded[i * (b + 1) + c] = self.by_part[i][*j] }
            self.folded[i * (b + 1) + b] = self.by_state[i].iter().zip(states.clone()).map(|(a, s)| a * s).sum::<f64>()
                + self.by_input[i].iter().zip(inputs.clone()).map(|(a, x)| a * x).sum::<f64>();
        }
        self.moving.is_empty() || solve_slices(&mut self.a, &mut self.folded, n, b + 1) != 0.0
    }
    /// As a `Module` does it after `PATIENT` rounds, from what is in `v`: how many rounds it took.
    fn solve(&mut self, size: impl Fn(Reg) -> f64, most: usize) -> Option<usize> {
        let b = self.bending.len();
        let mut hold = Hold::all();
        for round in 1..=most {
            for (i, (_, curve, r)) in self.bending.iter().enumerate() {
                let size = size(*r);
                let (amps, slope) = curve.since(self.was[i], self.v[i], size);
                self.slope[i] = size * slope;
                self.rest[i] = size * amps - self.slope[i] * self.v[i];
            }
            loop {
                for (i, (at, ..)) in self.bending.iter().enumerate() {
                    let row = &self.folded[at * (b + 1)..(at + 1) * (b + 1)];
                    let held = hold.share() * row.iter().zip(&self.slope).map(|(k, g)| (k * g).abs()).sum::<f64>();
                    for j in 0..b { self.m[i * b + j] = (i == j) as u8 as f64 * (1.0 + held) - row[j] * self.slope[j] }
                    self.x[i] = row[b] + row.iter().zip(&self.rest).map(|(k, i)| k * i).sum::<f64>() + held * self.v[i];
                }
                if solve_slices(&mut self.m, &mut self.x, b, 1) > 0.0 { break }
                if !hold.more() { return None }
            }
            let near = self.bending.iter().enumerate().all(|(i, (_, curve, _))| (self.x[i] - self.v[i]).abs() <= curve.near());
            if near && hold.share() == 0.0 { return Some(round) }
            for (i, (_, curve, _)) in self.bending.iter().enumerate() { self.v[i] = curve.step(self.v[i], self.x[i], PATIENT + round) }
            if near && hold.stuck() { for (i, (_, curve, _)) in self.bending.iter().enumerate() { self.v[i] += Hold::nudge(i) * curve.volts() } }
            hold.less();
        }
        None
    }
}

#[cfg(test)]
mod tests;
