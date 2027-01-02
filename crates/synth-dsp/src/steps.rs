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

#[cfg(debug_assertions)]
use std::sync::Arc;
use crate::{
    circuit::{Circuit, GROUND, Node},
    solver::{Breath, Curve, In, Linear, Out, PATIENT, STUCK, Hold, exp, ln, ln_1p, plus, solve_slices},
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
    fn with(self, n: impl Fn(Reg) -> Reg) -> Self {
        match self {
            Self::Add(d, a, b) => Self::Add(n(d), n(a), n(b)), Self::Sub(d, a, b) => Self::Sub(n(d), n(a), n(b)), Self::Mul(d, a, b) => Self::Mul(n(d), n(a), n(b)),
            Self::Less(d, a, b, c) => Self::Less(n(d), n(a), n(b), n(c)), Self::More(d, a, b, c) => Self::More(n(d), n(a), n(b), n(c)), Self::Inverse(d, a) => Self::Inverse(n(d), n(a)),
        }
    }
    /// About how many cycles until what it makes can be used.
    fn takes(self) -> u32 {
        match self { Self::Add(..) | Self::Sub(..) | Self::Mul(..) => 3, Self::Less(..) | Self::More(..) => 4, Self::Inverse(..) => 8 }
    }
}
/// The cycles until each register of a list is there, if only what it is made of holds it up; and the last of them.
#[cfg(any(test, debug_assertions))]
fn ready(list: &[Step], registers: usize) -> (Vec<u32>, u32) {
    let mut at = vec![0; registers];
    for s in list { let (d, of) = s.parts(); at[d as usize] = of.iter().flatten().map(|r| at[*r as usize]).max().unwrap_or(0) + s.takes() }
    let last = at.iter().copied().max().unwrap_or(0);
    (at, last)
}
/// The same sums with long ones added up in pairs, what is there first first: a processor does several sums at once, but not those that wait for each other. As many steps as before. `kept`: what
/// something else reads, which has to keep its register.
fn paired(list: &[Step], kept: &[bool]) -> Vec<Step> {
    let mut reads = vec![0u32; kept.len()];
    for r in list.iter().flat_map(|s| s.parts().1).flatten() { reads[r as usize] += 1 }
    let mut by = vec![None; kept.len()];
    for s in list { by[s.parts().0 as usize] = Some(*s) }
    let sum = |r: Reg| match by[r as usize] { Some(s @ (Step::Add(..) | Step::Sub(..) | Step::Less(..) | Step::More(..))) if reads[r as usize] == 1 && !kept[r as usize] => Some(s), _ => None };
    // what a sum is of, each with its sign: a number, or a product of two; and the registers that the sums within it had
    fn of(s: Step, minus: bool, sum: &impl Fn(Reg) -> Option<Step>, terms: &mut Vec<(bool, Reg, Option<Reg>)>, free: &mut Vec<Reg>) {
        let (d, x) = s.parts();
        free.push(d);
        let mut add = |r: Reg, minus: bool| match sum(r) { Some(s) => of(s, minus, sum, terms, free), None => terms.push((minus, r, None)) };
        add(x[0].unwrap(), minus);
        match s {
            Step::Add(_, _, b) => add(b, minus),
            Step::Sub(_, _, b) => add(b, !minus),
            Step::Less(_, _, b, c) => terms.push((!minus, b, Some(c))),
            Step::More(_, _, b, c) => terms.push((minus, b, Some(c))),
            _ => unreachable!(),
        }
    }
    let mut within = vec![false; kept.len()];
    for s in list.iter().rev().filter(|s| matches!(s, Step::Add(..) | Step::Sub(..) | Step::Less(..) | Step::More(..))) {
        let x = s.parts().1;
        let whole = if matches!(s, Step::Add(..) | Step::Sub(..)) { 2 } else { 1 };
        for r in x.iter().flatten().take(whole) { if sum(*r).is_some() { within[*r as usize] = true } }
    }
    let mut at = vec![0u32; kept.len()];
    let mut out = Vec::with_capacity(list.len());
    for s in list {
        let (d, x) = s.parts();
        if within[d as usize] { continue }
        let mut put = |s: Step, at: &mut Vec<u32>| { let (d, of) = s.parts(); at[d as usize] = of.iter().flatten().map(|r| at[*r as usize]).max().unwrap() + s.takes(); out.push(s) };
        if x.iter().flatten().count() < 2 || matches!(s, Step::Mul(..)) { put(*s, &mut at); continue }
        let (mut terms, mut free) = (vec![], vec![]);
        of(*s, false, &sum, &mut terms, &mut free);
        // its own register lies at the bottom, for the last step
        while terms.len() > 1 {
            let when = |t: &(bool, Reg, Option<Reg>)| at[t.1 as usize].max(t.2.map_or(0, |c| at[c as usize]));
            let least = |terms: &[(bool, Reg, Option<Reg>)], ok: &dyn Fn(&(bool, Reg, Option<Reg>)) -> bool| (0..terms.len()).filter(|i| ok(&terms[*i])).min_by_key(|i| (when(&terms[*i]), *i));
            // a product goes onto a number, so the first number takes whatever is there next. At least one of them has no minus, and so has what they end as
            let first = terms.remove(least(&terms, &|t| t.2.is_none()).expect("a sum starts from a number"));
            let next = terms.remove(least(&terms, &|_| true).unwrap());
            let to = free.pop().expect("as many steps as before");
            let (minus, step) = match next {
                (m, b, Some(c)) => (first.0, if m == first.0 { Step::More(to, first.1, b, c) } else { Step::Less(to, first.1, b, c) }),
                (m, b, None) if m == first.0 => (m, Step::Add(to, first.1, b)),
                (_, b, None) => (false, if first.0 { Step::Sub(to, b, first.1) } else { Step::Sub(to, first.1, b) }),
            };
            put(step, &mut at);
            terms.push((minus, to, None));
        }
        assert!(free.is_empty() && !terms[0].0 && terms[0].1 == d, "a sum keeps its sign, its register and its number of steps");
    }
    out
}

/// A number that is known when the list is made; 1 where the equations have it, whatever the parts are; or a register. The last two perhaps with the other sign.
/// A number that only comes out as 1 is `Known`: that hangs on its last bits, and so on the sample rate and the parts' values, and `Written` code has to fit all of them.
#[derive(Clone, Copy, Debug)]
enum Val { Known(f64), One(bool), In(Reg, bool) }
use Val::{In as Held, Known, One};
const NOTHING: Val = Known(0.0);
impl Val {
    fn is_nothing(self) -> bool {
        matches!(self, Known(x) if x == 0.0)
    }
    fn minus(self) -> Self {
        match self { Known(x) => Known(-x), One(m) => One(!m), Held(r, m) => Held(r, !m) }
    }
    fn number(self) -> Option<f64> {
        match self { Known(x) => Some(x), One(m) => Some(if m { -1.0 } else { 1.0 }), Held(..) => None }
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
    /// See `ready`: of what changes from round to round.
    ready: Vec<u32>,
}
impl Maker {
    fn reg(&mut self, when: When, trial: Trial) -> Reg {
        self.when.push(when);
        self.trial.push(trial);
        self.ready.push(0);
        Reg::try_from(self.when.len() - 1).expect("a circuit of a sensible size")
    }
    fn leaf(&mut self, when: When, trial: Trial) -> Val {
        Held(self.reg(when, trial), false)
    }
    fn hold(&mut self, v: Val) -> (Reg, bool) {
        match v {
            Held(r, m) => (r, m),
            Known(_) | One(_) => {
                let x = v.number().unwrap();
                if !self.apart && let Some(r) = self.known.get(&x.to_bits()) { return (*r, false) }
                let r = self.reg(When::Once, [x; TRIALS]);
                self.known.insert(x.to_bits(), r);
                self.values.push((r, x));
                (r, false)
            }
        }
    }
    fn trial(&self, v: Val) -> Trial {
        match v { Held(r, m) => self.trial[r as usize].map(|x| if m { -x } else { x }), _ => [v.number().unwrap(); TRIALS] }
    }
    fn when(&self, v: Val) -> When {
        match v { Held(r, _) => self.when[r as usize], _ => When::Once }
    }
    fn step(&mut self, of: &[Reg], trial: Trial, step: impl Fn(Reg) -> Step) -> Reg {
        let when = of.iter().map(|r| self.when[*r as usize]).max().unwrap();
        let d = self.reg(when, trial);
        if when == When::Round { self.ready[d as usize] = of.iter().map(|r| self.ready[*r as usize]).max().unwrap() + step(d).takes() }
        self.steps.push((when, step(d)));
        d
    }
    fn mul(&mut self, a: Val, b: Val) -> Val {
        match (a, b) {
            (One(m), v) | (v, One(m)) => if m { v.minus() } else { v },
            (Known(x), Known(y)) => Known(x * y),
            (Known(x), v) | (v, Known(x)) if x == 0.0 => { let _ = v; NOTHING }
            _ => {
                let (t, u) = (self.trial(a), self.trial(b));
                let ((a, m), (b, n)) = (self.hold(a), self.hold(b));
                let t = std::array::from_fn(|i| t[i] * u[i] * if m != n { -1.0 } else { 1.0 });
                Held(self.step(&[a, b], t, |d| Step::Mul(d, a, b)), m != n)
            }
        }
    }
    fn add(&mut self, a: Val, b: Val) -> Val {
        if a.is_nothing() { return b }
        if b.is_nothing() { return a }
        if let (Some(x), Some(y)) = (a.number(), b.number()) {
            // what cancels comes to exactly 0 at some sample rates and to a last digit at others, and then these would have other lists than those
            let sum = x + y;
            return if sum.abs() <= 1e-14 * x.abs() { NOTHING } else { Known(sum) };
        }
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
        let whole = [a, b, c].iter().all(|v| !v.is_nothing() && !matches!(v, One(_)));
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
        match a { Known(x) => return Known(1.0 / x), One(_) => return a, _ => () }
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
    /// Which of the circuit's bending parts and moving resistors, or None for one that fills up a bunch.
    index: Option<usize>,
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
    /// Of those, the moving resistors, and the bending parts; `slots`: where these are in `Steps::parts`.
    moving: Vec<(usize, Reg)>,
    bending: Vec<(usize, Curve, Reg)>,
    slots: Vec<usize>,
    /// The parts' currents, as columns, and what the capacitors and inputs give, when the moving resistors have done their part.
    folded: Vec<f64>,
    a: Vec<f64>,
    v: Vec<f64>,
    was: Vec<f64>,
    slope: Vec<f64>,
    rest: Vec<f64>,
    x: Vec<f64>,
    m: Vec<f64>,
    /// See `Steps::saves_rounds`; and which parts are open in this round, if so: so many of `open`. Not a `Vec` that grows, as a copy of it would have to take memory for that while it plays.
    narrow: bool,
    open: Vec<usize>,
    opens: usize,
    got: Vec<f64>,
}

/// The lists of one circuit as Rust code, made by `Steps::write`: the same sums, without looking each of them up. For `Steps::by`.
#[derive(Clone, Copy)]
pub struct Written<const N: usize> {
    /// Of the lists that it was written from.
    pub mark: u64,
    /// The equation and the node that each step of the elimination took. Left to itself it may choose otherwise at another sample rate.
    pub order: &'static [(usize, usize)],
    /// In a sample, in every round, when all is settled, and when a resistor moved.
    pub lists: [fn(&mut [[f64; N]]); 4],
    /// How many of everything there are, and a whole sample of exactly so many: `Steps::play`.
    pub shape: Shape,
    pub play: fn(&mut Steps<N>),
}
impl<const N: usize> Written<N> {
    /// Tells it from all others.
    pub(crate) fn which(&self) -> (u64, usize) { (self.mark, self.play as usize) }
}

/// Volts that a shut part may move any other by without being asked again.
const NOTHING_V: f64 = 1e-9;
/// So many parts, or voices of them, are worked out together. What the rounds need of every part lies side by side in `r`: see `Side`.
const LANES: usize = 4;
type Lanes = [f64; LANES];

/// Parts whose sums are the same.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Kind { Diode, Pair, Bent, Valve, Soft, Mean }
impl Kind {
    fn of(curve: Curve) -> Self {
        // each by name: one that is taken for another carries the wrong current, and nothing says so
        match curve {
            Curve::Diode(_) => Self::Diode, Curve::Pair(_) => Self::Pair, Curve::Mean(..) => Self::Mean, Curve::Square(_) | Curve::Limit(_) => Self::Bent,
            // a power of 1 saves a logarithm and an exponential: a grid, and what a pentode's screen takes over
            Curve::Valve(_, _, power) => if power == 1.0 { Self::Soft } else { Self::Valve },
            // its size is a sum's, and no round works it out: only a place that fills up a bunch says so
            Curve::Swept => Self::Bent,
        }
    }
}
/// `LANES` voices of parts of one kind. Lanes that are left over have a size of 0, see 0 V and stay there.
#[derive(Clone)]
struct Bunch {
    /// `Curve::power`: what the volts are multiplied by, and between what that is kept. Of a `Kind::Bent`, what is added to it. Of a valve, what is added
    /// before that, and its power.
    power: [Lanes; 3],
    /// 1 over the volts that two answers may differ by, and `Curve::plain`, and the parts' `knee`.
    near: Lanes,
    far: Lanes,
    high: Lanes,
    knee: Lanes,
    /// Below this a part conducts next to nothing, wherever it goes: see `Curve::still`.
    still: Lanes,
    /// `Curve::reach`.
    reach: Lanes,
}
#[inline(always)]
fn each(f: impl Fn(usize) -> f64) -> Lanes { std::array::from_fn(f) }
/// All ones in each lane where it is so, and nothing in the others.
#[inline(always)]
fn where_so(f: impl Fn(usize) -> bool) -> [u64; LANES] { std::array::from_fn(|l| (f(l) as u64).wrapping_neg()) }
/// `a` in the lanes of ones, and `b` in the others.
#[inline(always)]
fn pick(of: [u64; LANES], a: Lanes, b: Lanes) -> Lanes { each(|l| f64::from_bits(a[l].to_bits() & of[l] | b[l].to_bits() & !of[l])) }
impl Bunch {
    /// `Curve::at` of each, for one kind: what flows, and the slope.
    #[inline(always)]
    fn diodes(&self, v: &Lanes) -> (Lanes, Lanes) {
        let e = self.powers(v);
        (each(|l| e[l] - 1.0), each(|l| e[l] * self.power[0][l]))
    }
    #[inline(always)]
    fn pairs(&self, v: &Lanes) -> (Lanes, Lanes) {
        let e = self.powers(v);
        let t = each(|l| (e[l] - 1.0) / (e[l] + 1.0));
        (t, each(|l| (1.0 - t[l] * t[l]) * 0.5 * self.power[0][l]))
    }
    #[inline(always)]
    fn bent(&self, v: &Lanes) -> (Lanes, Lanes) {
        let [per, add, _] = &self.power;
        let w = each(|l| (v[l] * per[l] + add[l]).max(0.0));
        (each(|l| w[l] * w[l]), each(|l| 2.0 * w[l] * per[l]))
    }
    #[inline(always)]
    fn valves(&self, v: &Lanes) -> (Lanes, Lanes) {
        let (w, open) = self.opened(v);
        let power = &self.power[2];
        let up = ln(w);
        let y = exp(each(|l| power[l] * up[l]));
        (y, each(|l| power[l] * y[l] / w[l] * open[l]))
    }
    /// How far a valve is open, in volts, and how much further for each volt more.
    #[inline(always)]
    fn opened(&self, v: &Lanes) -> (Lanes, Lanes) {
        let [per, early, _] = &self.power;
        // what is no number stays none
        let u = each(|l| ((v[l] + early[l]) * per[l]).clamp(-200.0, f64::INFINITY));
        let e = exp(each(|l| -u[l].abs().min(700.0)));
        let more = ln_1p(e);
        (each(|l| (u[l].max(0.0) + more[l]) / per[l] + 0.0 * u[l]), each(|l| if u[l] > 0.0 { 1.0 } else { e[l] } / (1.0 + e[l])))
    }
    #[inline(always)]
    fn powers(&self, v: &Lanes) -> Lanes {
        let [per, lo, hi] = &self.power;
        exp(each(|l| (v[l] * per[l]).max(lo[l]).min(hi[l])))
    }
    fn all<const N: usize>(parts: &[Part], still: &[[f64; N]]) -> Vec<Self> {
        (0..parts.len() * N / LANES).map(|k| {
            let of = |f: &dyn Fn(&Part) -> f64| each(|l| f(&parts[(k * LANES + l) / N]));
            let mut power: [Lanes; 3] = std::array::from_fn(|i| of(&|p| p.curve.power()[i]));
            // valves divide by it, and nothing should be no number in the lanes that are left over either
            if power[2] != [0.0; LANES] { for per in &mut power[0] { if *per == 0.0 { *per = 1.0 } } }
            Self {
                power,
                near: of(&|p| 1.0 / p.curve.near()), far: of(&|p| p.curve.plain()[0]), high: of(&|p| p.curve.plain()[1]), knee: of(&|p| p.knee),
                still: each(|l| still[(k * LANES + l) / N][(k * LANES + l) % N]), reach: of(&|p| p.curve.reach()),
            }
        }).collect()
    }
}
/// A straight line through each of these parts, where it is: its slope, and what flows at 0 V.
#[inline(always)]
fn lines(bunches: &[Bunch], [v, size]: [&[Lanes]; 2], [slope, rest]: [&mut [Lanes]; 2], at: impl Fn(usize, &Bunch, &Lanes, &Lanes) -> (Lanes, Lanes)) {
    for (i, ((((b, v), size), slope), rest)) in bunches.iter().zip(v).zip(size).zip(slope).zip(rest).enumerate() {
        let (amps, steep) = at(i, b, v, size);
        *slope = each(|l| size[l] * steep[l]);
        *rest = each(|l| plus(size[l] * amps[l], -slope[l], v[l]));
    }
}
/// How many registers there are, bunches, where the kinds end among them, and where what is where.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Shape { pub registers: usize, pub bunches: usize, pub kinds: [usize; 5], pub side: Side, pub outputs: usize }
/// Where in `r` the parts' numbers begin, a register for each part in the order of `Steps::parts`: size, slope, rest, and what is solved for. Then the
/// capacitors' as they are, and as they will be, and the divisors.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Side { pub slope: usize, pub rest: usize, pub solved: usize, pub now: usize, pub next: usize, pub divisors: usize, pub end: usize }



/// `N` voices of a circuit.
#[derive(Clone)]
pub struct Steps<const N: usize> {
    /// The circuit that it was made from.
    #[cfg(debug_assertions)]
    from: Arc<Drawn>,
    /// How many volts an ampere of each part makes anywhere, at most, with all others flat.
    most: Vec<f64>,
    side: Side,
    moved: Vec<Step>,
    sample: Vec<Step>,
    round: Vec<Step>,
    end: Vec<Step>,
    r: Vec<[f64; N]>,
    parts: Vec<Part>,
    bunches: Vec<Bunch>,
    /// Where each `Kind` ends among them, in that order. The rest are `Kind::Mean`.
    kinds: [usize; 5],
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
    /// How far each part went in the last sample, and how much further than in the one before.
    gone: Vec<[f64; N]>,
    more: Vec<[f64; N]>,
    told: Vec<[f64; N]>,
    /// Which part's current a capacitor forgets after each sample: `Circuit::switched`.
    forgets: Vec<(usize, usize)>,
    /// The capacitors that are `Circuit::damped`: each with its state as it was left, and the volts that it then had.
    damped: Vec<(usize, [f64; N], [f64; N])>,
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
    /// The same, going by code that was written from this circuit instead of by the lists. The sample rate can be any. It goes by the lists, which is right
    /// but slower, if the parts are joined in another way by now, or if their values are so far from what they were that the code's order of divisors is no longer `SOUND`: with some
    /// parts taken out, as a resistor that alone holds a node.
    pub fn by(written: Written<N>, c: &Circuit, inputs: &[In], outputs: &[Out], sample_rate: f64) -> Option<Self> {
        let made = |order| Self::made(c, inputs, outputs, sample_rate, Some(order));
        match made(written.order) {
            Some(mut s) if s.mark() == written.mark && s.shape() == written.shape && !searching(c) => { s.written = Some(written); Some(s) }
            #[cfg(debug_assertions)]
            _ if searching(c) => Self::searched(&SEARCH.with_borrow(Vec::clone), sample_rate).or_else(|| made(&[])),
            _ => made(&[]),
        }
    }
    /// The same with its supply on, as it is after some minutes: `given` are the inputs then, and stay until others are set. `reset` brings its capacitors back to this, and leaves inputs and sizes as they are.
    /// Not for an oscillator, which never rests, and mind the moving resistors: this is where it rests with the sizes that the circuit was drawn with.
    pub fn at_rest(written: Option<Written<N>>, c: &Circuit, inputs: &[In], outputs: &[Out], sample_rate: f64, given: &[f64]) -> Option<Self> {
        let new = || Self::new_at_rest(written, c, inputs, outputs, sample_rate, given);
        if searching(c) { return new() }
        crate::rested::kept(format!("{N} {:?} {c:?} {inputs:?} {outputs:?} {sample_rate:?} {given:?}", written.map(|w| w.which())), new)
    }
    fn new_at_rest(written: Option<Written<N>>, c: &Circuit, inputs: &[In], outputs: &[Out], sample_rate: f64, given: &[f64]) -> Option<Self> {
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
    /// The order of divisors whose rounds are probably the quickest, among many that are chosen partly by chance, always the same ones. Only those count that are sound in each of `alike`, by `MARGIN`, and in
    /// circuits like them no less often than the solver's own, which makes the fewest sums. In some circuits that feed themselves a divisor goes through 0 on the way from flat to steep
    /// whatever the order; there it only has to keep its sign as the knobs move.
    #[cfg(debug_assertions)]
    fn searched(alike: &[Arc<Drawn>], sample_rate: f64) -> Option<Self> {
        let (c, inputs, outputs, _) = &**alike.first()?;
        let margin = |s: &Self| alike.iter().map(|d| s.margin(d)).fold([1.0f64; 2], |a, b| [a[0].min(b[0]), a[1].min(b[1])]);
        let unsound = |s: &Self| alike.iter().map(|d| s.unsound(d)).sum::<usize>();
        let most = unsound(&Self::made(c, inputs, outputs, sample_rate, Some(&[]))?);
        let mut best = [const { None::<(f64, Self)> }; 2];
        for chance in 0..300 {
            let Some(s) = Self::made_by(c, inputs, outputs, sample_rate, Some(&[]), &mut Taking { chance, ..Taking::default() }) else { continue };
            let score = s.score();
            let quicker = |best: &Option<(f64, Self)>, score: f64| best.as_ref().is_none_or(|b| score < b.0);
            if !quicker(&best[0], score) { continue }
            let margin = margin(&s);
            if margin[1] < MARGIN { continue }
            let n = unsound(&s);
            if n > most { continue }
            // one that is always unsound would have to be a third quicker
            let score = score * (1.0 + 0.5 * n as f64 / (LIKE * alike.len()) as f64);
            let kind = (margin[0] < MARGIN) as usize;
            if quicker(&best[kind], score) { best[kind] = Some((score, s)) }
        }
        best.into_iter().flatten().next().map(|b| b.1)
    }
    /// How long a sample takes, more or less: a round can't be quicker than its longest chain of sums that wait for each other, and a sample has one or more rounds.
    #[cfg(debug_assertions)]
    fn score(&self) -> f64 {
        let n = self.count();
        ready(&self.round, self.r.len()).1 as f64 + 0.2 * n[2] as f64 + 0.05 * (n[1] + n[3]) as f64
    }
    /// The least of this order's divisors, beside the largest that could be taken in its place, at every rate that is played and with what moves at its ends: each by itself, and all.
    /// 0 or less where one has another sign than in the circuit as drawn at the same rate, because in between it is 0, and where the lists would be others. The second: if a divisor may have
    /// another sign where the parts that bend have another slope.
    #[cfg(debug_assertions)]
    fn margin(&self, (c, inputs, outputs, made): &Drawn) -> [f64; 2] {
        let moving: Vec<usize> = (0..c.bends.len()).filter(|i| ends(&c.bends[*i]).is_some()).collect();
        let c = within(c);
        let mut all = vec![c.clone()];
        for end in 0..2 {
            for which in moving.iter().map(std::slice::from_ref).chain([&moving[..]]) {
                let mut c = c.clone();
                for i in which { c.bends[*i].size = ends(&c.bends[*i]).unwrap()[end] }
                all.push(c);
            }
        }
        RATES.into_iter().flat_map(|rate| {
            // the drawn one is the first
            let (rate, mut signs) = (rate * quicker(*made), vec![]);
            all.iter().map(|c| self.least(c, inputs, outputs, rate, 0, &mut signs).filter(|x| x.1 == self.mark()).map_or([0.0; 2], |x| x.0)).collect::<Vec<_>>()
        }).fold([1.0f64; 2], |a, b| [a[0].min(b[0]), a[1].min(b[1])])
    }
    /// For how many of `LIKE` circuits like this one its order of divisors is not sound: each has every part up to twice or half as large, what moves anywhere between its ends,
    /// the bending parts at any slope, and a sample rate from the lowest host's own to the highest's at 8 steps a sample.
    #[cfg(debug_assertions)]
    fn unsound(&self, (c, inputs, outputs, made): &Drawn) -> usize {
        let (c, mut signs) = (within(c), vec![]);
        self.least(&c, inputs, outputs, quicker(*made) * RATES[0], 0, &mut signs);
        let mut seed = 0x9e3779b97f4a7c15;
        let mut dice = || (throw(&mut seed) >> 11) as f64 / (1u64 << 52) as f64 - 1.0;
        (1..=LIKE as u64).filter(|i| {
            let mut c = c.clone();
            for x in c.resistors.iter_mut().chain(&mut c.capacitors) { x.2 *= 2f64.powf(dice()) }
            for x in &mut c.transistors { x.3 *= 2f64.powf(dice()) }
            for b in &mut c.bends { if let Some([from, to]) = ends(b) { b.size = from * (to / from).powf(0.5 + 0.5 * dice()) } else { b.size *= 2f64.powf(dice()) } }
            self.least(&c, inputs, outputs, quicker(*made) * 8e3 * 200f64.powf(0.5 + 0.5 * dice()), i.wrapping_mul(0x9e3779b97f4a7c15), &mut signs).is_none_or(|x| x.0[0] < 10.0 * SOUND_GIVEN)
        }).count()
    }
    /// The least of this order's divisors in this circuit, as in `margin`, and the lists' mark. `signs`: which signs they should have, or none yet. `slopes`: see `Taking`.
    #[cfg(debug_assertions)]
    fn least(&self, c: &Circuit, inputs: &[In], outputs: &[Out], rate: f64, slopes: u64, signs: &mut Vec<Trial>) -> Option<([f64; 2], u64)> {
        let mut taking = Taking { least: 0.0, smallest: 0.0, slopes, ..Taking::default() };
        let made = Self::made_by(c, inputs, outputs, rate, Some(&self.order), &mut taking)?;
        if signs.is_empty() { *signs = taking.ratios.iter().map(|x| x.map(f64::signum)).collect() }
        let all = taking.ratios.iter().zip(signs.iter()).flat_map(|(x, sign)| (0..TRIALS).map(move |t| [x[t] * sign[0], x[t] * sign[t]]));
        Some((all.fold([1.0f64; 2], |a, b| [a[0].min(b[0]), a[1].min(b[1])]), made.mark()))
    }
    /// For `bench::code_is_current`: what this was made from, how sound its order is (`margin`), and how sound the solver's own is.
    #[cfg(debug_assertions)]
    pub(crate) fn soundness(&self) -> (Arc<Drawn>, [f64; 2], [f64; 2]) {
        let (c, inputs, outputs, _) = &*self.from;
        let own = Self::made(c, inputs, outputs, 96e3, Some(&[])).expect("it was made before");
        (self.from.clone(), self.margin(&self.from), own.margin(&self.from))
    }
    fn made(c: &Circuit, inputs: &[In], outputs: &[Out], sample_rate: f64, order: Option<&[(usize, usize)]>) -> Option<Self> {
        Self::made_by(c, inputs, outputs, sample_rate, order, &mut Taking::default())
    }
    fn made_by(c: &Circuit, inputs: &[In], outputs: &[Out], sample_rate: f64, order: Option<&[(usize, usize)]>, taking: &mut Taking) -> Option<Self> {
        #[cfg(debug_assertions)]
        let from = Arc::new((c.clone(), inputs.to_vec(), outputs.to_vec(), sample_rate));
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
        let leaf = |k: &mut Maker, when, trial| match k.leaf(when, trial) { Held(r, _) => r, _ => unreachable!() };
        let into = |k: &mut Maker, b: &mut Vec<Val>, node: Node, x: Val| if node != GROUND { b[node] = k.add(b[node], x) };
        let states: Vec<Reg> = c.capacitors.iter().map(|_| leaf(&mut k, When::Sample, [0.0; TRIALS])).collect();
        for (c, s) in c.capacitors.iter().zip(&states) {
            into(&mut k, &mut b, c.0, Held(*s, false));
            into(&mut k, &mut b, c.1, Held(*s, true));
        }
        let (mut parts, mut sizes) = (vec![], vec![]);
        for (i, bend) in c.bends.iter().enumerate() {
            let swept = matches!(bend.curve, Curve::Swept);
            let size = leaf(&mut k, When::Moved, [bend.size.abs().max(taking.smallest); TRIALS]);
            sizes.push((size, swept));
            let (g, rest) = if swept { (Held(size, false), NOTHING) } else {
                let steep = bend.curve.steep(bend.size);
                let g = leaf(&mut k, When::Round, taking.trials(i, steep));
                let rest = leaf(&mut k, When::Round, [0.0; TRIALS]);
                parts.push((i, Part { curve: bend.curve, size, slope: g, rest, solved: 0, knee: match bend.curve { Curve::Limit(volts) => volts, Curve::Valve(_, early, _) => -early, _ => f64::INFINITY }, index: Some(i) }));
                (Held(g, false), Held(rest, false))
            };
            for &(from, to, x) in &bend.flows {
                let x = if x.abs() == 1.0 { One(x < 0.0) } else { Known(x) };
                let g = k.mul(g, x);
                stamp(&mut k, &mut a, (from, to), bend.across, g);
                let rest = k.mul(rest, x);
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
            (a[*s][*s], b[*s]) = (One(false), NOTHING);
        }
        for (i, x) in inputs.iter().zip(&xs) { if let In::Volts(s) = i { assert!(c.sources.contains(s), "volts come in at a source"); b[*s] = Held(*x, false) } }
        for &(plus, minus, out) in &c.amplifiers {
            a[out].fill(NOTHING);
            b[out] = NOTHING;
            for (node, minus) in [(plus, false), (minus, true)] { if node != GROUND { a[out][node] = k.add(a[out][node], One(minus)) } }
        }

        let (volts, divisors, order) = eliminate(&mut k, a, b, order.unwrap_or(&[]), taking)?;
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
        // each of what the rounds read, and of the capacitors' next, has a register of its own, which a sum writes
        let alone = |k: &mut Maker, v: Val, taken: &mut Vec<Reg>| {
            let r = own(k, v);
            let made = k.steps.iter().any(|(_, s)| s.parts().0 == r);
            let r = if made && !taken.contains(&r) { r } else { let (z, _) = k.hold(NOTHING); let t = k.trial[r as usize]; k.step(&[r, z], t, |d| Step::Add(d, r, z)) };
            taken.push(r);
            r
        };
        let mut taken = divisors.clone();
        for (i, p) in &mut parts {
            let v = between(&mut k, c.bends[*i].across);
            p.solved = alone(&mut k, v, &mut taken);
        }
        let damping = |i| c.steps(i);
        let states: Vec<(Reg, Reg)> = c.capacitors.iter().zip(&states).zip(&rate).enumerate().map(|(i, ((c, s), g))| {
            let (v, steps) = (between(&mut k, (c.0, c.1)), damping(i));
            let v = k.mul(v, Known(steps * g));
            let was = if steps == 2.0 { Held(*s, true) } else { k.mul(Held(*s, true), Known(steps - 1.0)) };
            let next = k.add(v, was);
            (*s, alone(&mut k, next, &mut taken))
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
        let mut kept = vec![false; k.when.len()];
        for r in parts.iter().map(|p| p.solved).chain(divisors.iter().copied()).chain(outputs.iter().copied()).chain(states.iter().map(|s| s.1)).chain(end.iter().flat_map(|s| s.parts().1).flatten()) { kept[r as usize] = true }
        let mut round = paired(&round, &kept);
        // what the rounds need lies side by side, parts of one kind together
        let mut slots: Vec<Option<Part>> = vec![];
        let ends = [Kind::Diode, Kind::Pair, Kind::Bent, Kind::Valve, Kind::Soft, Kind::Mean].map(|kind| {
            slots.extend(parts.iter().filter(|p| Kind::of(p.curve) == kind).map(|p| Some(*p)));
            while slots.len() * N % LANES != 0 { slots.push(None) }
            slots.len() * N / LANES
        });
        assert_eq!(slots.iter().flatten().count(), parts.len(), "a kind of part has no place among them");
        let kinds = std::array::from_fn(|i| ends[i]);
        let mut to = vec![Reg::MAX; k.when.len()];
        let mut len = 0;
        let mut place = |all: &[Option<Reg>]| -> usize { let at = len; for r in all { if let Some(r) = r { to[*r as usize] = len as Reg } len += 1 } at };
        let of = |f: fn(&Part) -> Reg| -> Vec<Option<Reg>> { slots.iter().map(|p| p.as_ref().map(f)).collect() };
        place(&of(|p| p.size));
        let side = Side {
            slope: place(&of(|p| p.slope)), rest: place(&of(|p| p.rest)), solved: place(&of(|p| p.solved)),
            now: place(&states.iter().map(|s| Some(s.0)).collect::<Vec<_>>()), next: place(&states.iter().map(|s| Some(s.1)).collect::<Vec<_>>()),
            divisors: place(&divisors.iter().map(|d| Some(*d)).collect::<Vec<_>>()), end: 0,
        };
        let side = Side { end: len, ..side };
        for r in &mut to { if *r == Reg::MAX { *r = len as Reg; len += 1 } }
        let new = |r: Reg| to[r as usize];
        for list in [&mut moved, &mut sample, &mut round, &mut end] { for step in list.iter_mut() { *step = step.with(new) } }
        let parts: Vec<Part> = slots.iter().enumerate().map(|(i, p)| {
            let at = |from: usize| (from + i) as Reg;
            Part { size: at(0), slope: at(side.slope), rest: at(side.rest), solved: at(side.solved), ..p.unwrap_or(Part { curve: Curve::Swept, size: 0, slope: 0, rest: 0, solved: 0, knee: f64::INFINITY, index: None }) }
        }).collect();
        for (_, r) in &mut k.values.iter_mut().map(|(r, x)| (x, r)) { *r = new(*r) }
        for (r, _) in &mut sizes { *r = new(*r) }
        let [xs, outputs, divisors] = [xs, outputs, divisors].map(|all| all.into_iter().map(new).collect::<Vec<Reg>>());
        let states: Vec<(Reg, Reg)> = states.into_iter().map(|(a, b)| (new(a), new(b))).collect();

        let mut r = vec![[0.0; N]; len];
        for (at, x) in &k.values { r[*at as usize] = [*x; N] }
        for (s, bend) in sizes.iter().zip(&c.bends) { r[s.0 as usize] = [bend.size; N] }
        let slow = Slow::new(c, inputs, &sizes, &parts, sample_rate)?;
        let most: Vec<f64> = (0..c.bends.len()).map(|j| slow.by_part.iter().map(|row| row[j].abs()).fold(0.0, f64::max)).collect();
        let still: Vec<[f64; N]> = parts.iter().map(|p| [p.index.map_or(f64::INFINITY, |i| p.curve.still(c.bends[i].size, NOTHING_V / most[i])); N]).collect();
        let bunches = Bunch::all(&parts, &still);
        let (bends, outs) = (parts.len(), outputs.len());
        let forgets: Vec<_> = parts.iter().enumerate().filter_map(|(at, p)| c.bends[p.index?].charges.map(|s| (s, at))).collect();
        assert!(forgets.iter().all(|f| c.steps(f.0) == 2.0), "a `switched` pair needs the trapezoidal rule");
        let damped = (0..c.capacitors.len()).filter(|i| c.is_damped(*i)).map(|i| (i, [f64::NAN; N], [0.0; N])).collect();
        let first = vec![0.0; states.len() + 2 * bends];
        let spare = vec![[0.0; N]; 2 * states.len() + 4 * bends + outs];
        let it = Self {
            #[cfg(debug_assertions)]
            from,
            most, side, moved, sample, round, end, r, parts, bunches, kinds, sizes, inputs: xs, states, rate, outputs, forgets, damped, first, spare, slow, divisors, odd: [false; N],
            v: vec![[0.0; N]; bends], before: vec![[0.0; N]; bends], gone: vec![[0.0; N]; bends], more: vec![[0.0; N]; bends], told: vec![[0.0; N]; outs],
            dirty: true, written: None, order, breath: [Breath::default(); N], silent: [0; N], rounds: 0, strayed: 0, slow_rounds: 0, missed: 0,
        };
        #[cfg(debug_assertions)]
        it.clone().each_is_its_kind();
        Some(it)
    }
    /// That every part is in the loop of its own kind: in another's it would carry the wrong current, and nothing would say so.
    #[cfg(debug_assertions)]
    fn each_is_its_kind(&mut self) {
        for volts in [-0.3, 0.02, 0.6, 5.0] {
            self.v.fill([volts; N]);
            self.bend(self.shape());
            for (i, p) in self.parts.iter().enumerate().filter(|p| p.1.index.is_some()) {
                let (size, slope) = (self.r[p.size as usize][0], self.r[p.slope as usize][0]);
                let right = size * p.curve.since(self.before[i][0], volts, size).1;
                assert!((slope - right).abs() <= 1e-9 * (right.abs() + size.abs() / p.curve.volts()), "{:?} is worked out as another kind of part: a slope of {slope} for {right}", p.curve);
            }
        }
    }
    /// Sums of `count` that take as long as one of the `slow_rounds`: `examples/breadboard.rs` measures it, with 9 to 33 bending parts.
    pub fn slow_sums(&self) -> usize {
        4 * self.slow.bending.len().pow(2)
    }
    /// How many steps: when a resistor moved, in a sample, in every round, and when all is settled.
    pub fn count(&self) -> [usize; 4] {
        [&self.moved, &self.sample, &self.round, &self.end].map(Vec::len)
    }
    /// How many bending parts.
    pub fn bending(&self) -> usize {
        self.parts.iter().filter(|p| p.index.is_some()).count()
    }
    /// What tells these lists from any others: which sums, of which registers, in which order. The parts' values aren't in it.
    pub fn mark(&self) -> u64 {
        let text = format!("{:?}{:?}{:?}{:?}", self.sample, self.round, self.end, self.moved);
        text.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
    }
    /// A diode or junction that opens goes to the volts at which it conducts so much at once, instead of creeping up to them: for a circuit that is overdriven,
    /// where such a sample would otherwise take more rounds than it gets, or be missed. An answer that both ways find is the same. Choose less than what the parts carry at rest,
    /// and call it again if their sizes change.
    pub fn opens_at(&mut self, amperes: f64) {
        for p in &mut self.parts { if let Curve::Diode(volts) = p.curve { p.knee = volts * (amperes / self.r[p.size as usize][0]).ln() } }
        for (b, parts) in self.bunches.iter_mut().zip(0..) { b.knee = std::array::from_fn(|l| self.parts[(parts * LANES + l) / N].knee) }
    }
    /// The slow way then solves only for the parts that conduct, and works out the others from those. The answer is the same to about the twelfth digit, and the quicker the more parts are shut: for a circuit
    /// with many grids and rectifiers. And voices that ask the same get one answer.
    /// Each circuit asks for it: the answer isn't the same to the bit, and its rounds with two voices alike no longer say what it costs with two that differ, by which the breadboard judges a circuit.
    pub fn saves_rounds(&mut self) { self.slow.narrow = true }
    pub fn is_written(&self) -> bool {
        self.written.is_some()
    }
    #[cfg(test)]
    pub(crate) fn by_lists(&mut self) {
        self.written = None;
    }
    /// The lists as Rust code, to go into a file: for a circuit that is always the same, and too slow otherwise.
    pub fn write(&self) -> String {
        assert!(cfg!(debug_assertions) || std::env::var_os("WRITE").is_none(), "without --release: only there is a quick order looked for");
        let lists = [("sample", &self.sample), ("round", &self.round), ("end", &self.end), ("moved", &self.moved)];
        let mut out = format!("pub const WRITTEN: Written<{N}> = Written {{\n    mark: {:#x},\n    order: &{:?},\n    lists: [sample, round, end, moved],\n    shape: SHAPE,\n    play: |s| s.play(SHAPE, sample, round, end),\n}};\nconst SHAPE: Shape = {:?};\n", self.mark(), self.order, self.shape());
        // what anything but the list itself reads has to go back into the registers
        let read: Vec<Reg> = self.parts.iter().map(|p| p.solved).chain(self.divisors.iter().copied()).chain(self.outputs.iter().copied()).chain(self.states.iter().map(|s| s.1)).collect();
        for (i, (name, list)) in lists.iter().enumerate() {
            let elsewhere: std::collections::HashSet<Reg> = lists.iter().enumerate().filter(|(k, _)| *k != i)
                .flat_map(|(_, l)| l.1.iter().flat_map(|s| s.parts().1)).flatten().chain(read.iter().copied()).collect();
            let made: std::collections::HashSet<Reg> = list.iter().map(|s| s.parts().0).collect();
            if list.is_empty() { out += &format!("\nfn {name}(_: &mut [[f64; {N}]]) {{}}\n"); continue }
            out += &format!("\nfn {name}(r: &mut [[f64; {N}]]) {{\n    let r: &mut [[f64; {N}]; {}] = r.first_chunk_mut().unwrap();\n", self.r.len());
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
    /// One of the lists: 0 in a sample, 1 in every round, 2 when all is settled, 3 when a resistor moved.
    #[inline]
    fn go(&mut self, which: usize) {
        match &self.written {
            Some(w) => (w.lists[which])(&mut self.r),
            None => walk([&self.sample, &self.round, &self.end, &self.moved][which], &mut self.r),
        }
    }
    /// As `Module::size`, for one voice.
    #[inline]
    pub fn size(&mut self, which: usize, voice: usize, size: f64) {
        let (r, swept) = self.sizes[which];
        #[cfg(debug_assertions)]
        {
            let bend = &self.from.0.bends[which];
            match ends(bend) {
                // one that bends and is at 0 is flat, as in one of the trials
                Some([from, to]) => assert!((0.999 * from..=1.001 * to).contains(&size) || !swept && size == 0.0, "a part of the size {size} that is said to go from {from} to {to}: `Circuit::goes`"),
                None => assert!(self.written.is_none() || size == bend.size, "part {which} goes from {} to {size}, and the test of its circuit's code doesn't know how far it may: `Circuit::goes`", bend.size),
            }
        }
        let old = &mut self.r[r as usize][voice];
        if *old == size { return }
        *old = size;
        if swept { self.dirty = true; return }
        let at = r as usize * N + voice;
        let ([diodes, _, bent, _, valves], bunch) = (self.kinds, at / LANES);
        if bunch < diodes || (bent..valves).contains(&bunch) { self.bunches[at / LANES].still[at % LANES] = self.parts[r as usize].curve.still(size, NOTHING_V / self.most[which]) }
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
        if self.sizes.len() == old.sizes.len() {
            for (i, p) in self.parts.iter().enumerate().filter(|(_, p)| p.index.is_some()) {
                let Some(j) = old.parts.iter().position(|q| q.index == p.index) else { continue };
                (self.v[i], self.before[i], self.gone[i], self.more[i]) = (old.v[j], old.before[j], [0.0; N], [0.0; N]);
            }
        }
    }
    pub fn reset(&mut self) {
        self.breath = [Breath::default(); N];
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
        for x in self.told.iter_mut().chain(&mut self.gone).chain(&mut self.more) { x[voice] = 0.0 }
        self.silent[voice] = 0;
    }

    fn shape(&self) -> Shape {
        Shape { registers: self.r.len(), bunches: self.bunches.len(), kinds: self.kinds, side: self.side, outputs: self.outputs.len() }
    }
    /// One sample of every voice.
    #[inline]
    pub fn process(&mut self) {
        match &self.written {
            Some(w) => (w.play)(self),
            None => self.by_list(),
        }
    }
    #[cold]
    fn by_list(&mut self) {
        // while the lists are still there
        if self.dirty { self.moved() }
        let lists = [&mut self.sample, &mut self.round, &mut self.end].map(std::mem::take);
        let [sample, round, end] = &lists;
        self.play(self.shape(), |r| walk(sample, r), |r| walk(round, r), |r| walk(end, r));
        [self.sample, self.round, self.end] = lists;
    }
    /// A sample by these sums. `shape` is this circuit's. Written code has it as a constant, so that every loop here has a length that the compiler knows.
    #[inline(always)]
    pub fn play(&mut self, shape: Shape, sample: impl Fn(&mut [[f64; N]]), round: impl Fn(&mut [[f64; N]]), end: impl Fn(&mut [[f64; N]])) {
        if self.dirty { self.moved() }
        sample(&mut self.r[..shape.registers]);
        let mut going = [u64::MAX; N];
        for n in 1..=PATIENT {
            self.rounds = n;
            self.bend(shape);
            round(&mut self.r[..shape.registers]);
            if self.compare(shape, &mut going) { break }
        }
        let mut going = going.map(|g| g != 0);
        // an answer that doesn't last is none
        let odd = self.odd(shape.side);
        for l in 0..N { going[l] |= odd[l] != self.odd[l] }
        let [mut lost, mut asked] = [[false; N]; 2];
        // the same whatever the other voices do
        for l in 0..N { if !going[l] { self.breath[l].spent(1) } }
        if going != [false; N] {
            let breath = self.breath;
            for voice in (0..N).filter(|l| going[*l]) {
                self.strayed += 1;
                // both sides of a sound in the middle ask the same question
                if let Some(l) = (0..voice).find(|l| self.slow.narrow && asked[*l] && breath[*l] == breath[voice] && self.asks_as(voice, *l)) {
                    for v in &mut self.v { v[voice] = v[l] }
                    (self.breath[voice], lost[voice]) = (self.breath[l], lost[l]);
                    continue;
                }
                asked[voice] = true;
                lost[voice] = !self.slowly(voice);
            }
            self.bend(shape);
            round(&mut self.r[..shape.registers]);
        }
        end(&mut self.r[..shape.registers]);
        for &(state, part) in &self.forgets {
            let (p, next) = (self.parts[part], self.states[state].1 as usize);
            for l in 0..N { self.r[next][l] -= self.r[p.rest as usize][l] + self.r[p.slope as usize][l] * self.r[p.solved as usize][l] }
        }
        for (i, left, volts) in &mut self.damped {
            // it conducts `rate`, 1.5 times its farads by the sample rate. The sums have made 1.5 `rate` v less half of what it was; the two-step rule wants the farads by the sample rate
            // times twice v less half of the volts before
            let ((now, next), rate) = (self.states[*i], self.rate[*i]);
            for l in 0..N {
                let was = self.r[now as usize][l];
                // a state from elsewhere, as after a reset, stands for a voltage that stood still
                let before = if was == left[l] { volts[l] } else { was / rate };
                volts[l] = (self.r[next as usize][l] + 0.5 * was) / (1.5 * rate);
                left[l] = rate / 1.5 * (2.0 * volts[l] - 0.5 * before);
                self.r[next as usize][l] = left[l];
            }
        }
        for (told, o) in self.told.iter_mut().zip(&self.outputs) { *told = self.r[*o as usize] }
        // the next sample starts from where this one was heading, unless that is far
        let (side, caps) = (shape.side, shape.side.divisors - shape.side.next);
        let solved = self.r[side.solved..side.now].as_flattened().as_chunks::<LANES>().0;
        let [v, before, gone, more] = [&mut self.v, &mut self.before, &mut self.gone, &mut self.more].map(|x| x.as_flattened_mut().as_chunks_mut::<LANES>().0);
        for (((((b, v), before), gone), more), now) in self.bunches[..shape.bunches].iter().zip(&mut v[..shape.bunches]).zip(&mut before[..shape.bunches]).zip(&mut gone[..shape.bunches]).zip(&mut more[..shape.bunches]).zip(&solved[..shape.bunches]) {
            // on in a straight line, or in a curve if that would have been closer the last time
            let far = each(|l| now[l] - before[l]);
            let new = each(|l| far[l] - gone[l]);
            let to = each(|l| far[l] + if (new[l] - more[l]).abs() < new[l].abs() { new[l] } else { 0.0 });
            *v = each(|l| now[l] + if to[l].abs() < b.reach[l] { to[l] } else { 0.0 });
            (*before, *gone, *more) = (*now, far, new);
        }
        const ALL: u64 = 0x7ff0_0000_0000_0000;
        let odd = |x: &[f64]| x.iter().fold(0, |odd, x| odd | (x.to_bits() & ALL == ALL) as u64) != 0;
        if lost == [false; N] && !odd(self.r[side.next..side.next + caps].as_flattened()) && !odd(self.told.as_flattened()) {
            self.r.copy_within(side.next..side.next + caps, side.now);
            self.silent = [0; N];
            return;
        }
        // a sum over all is a number only if each is
        let mut sum = [0.0; N];
        for r in self.states.iter().map(|s| s.1).chain(self.outputs.iter().copied()) { for l in 0..N { sum[l] += self.r[r as usize][l] * 0.0 } }
        for l in 0..N {
            if !lost[l] && sum[l] == 0.0 {
                for (s, next) in &self.states { self.r[*s as usize][l] = self.r[*next as usize][l] }
                self.silent[l] = 0;
            } else {
                // silent for this sample, and the capacitors keep their charge, unless that leads nowhere
                self.missed += 1;
                self.silent[l] += 1;
                if self.silent[l] < STUCK && self.states.iter().all(|s| self.r[s.0 as usize][l].is_finite()) {
                    for x in self.v.iter_mut().chain(&mut self.before).chain(&mut self.gone).chain(&mut self.more).chain(&mut self.told) { x[l] = 0.0 }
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
        // it would have to go back to where they stood two samples ago, for each way
        assert!(self.damped.is_empty(), "`shared` has no `damped` capacitors");
        if let Some((x, _)) = ways.iter().find(|w| w.1 == 1.0) {
            for (i, x) in which.iter().zip(x) { for l in 0..N { self.input(*i, l, *x) } }
            return self.process();
        }
        let (s, b, o, side) = (self.states.len(), self.v.len(), self.told.len(), self.side);
        let sums = s + 4 * b;
        self.spare[..s].copy_from_slice(&self.r[side.now..side.now + s]);
        for (kept, x) in self.spare[s..sums].chunks_mut(b.max(1)).zip([&self.v, &self.before, &self.gone, &self.more]) { kept.copy_from_slice(x) }
        self.spare[sums..].fill([0.0; N]);
        for (x, share) in ways.iter().filter(|w| w.1 != 0.0) {
            self.r[side.now..side.now + s].copy_from_slice(&self.spare[..s]);
            for (kept, x) in self.spare[s..sums].chunks(b.max(1)).zip([&mut self.v, &mut self.before, &mut self.gone, &mut self.more]) { x.copy_from_slice(kept) }
            for (i, x) in which.iter().zip(x) { for l in 0..N { self.input(*i, l, *x) } }
            self.process();
            for (sum, now) in self.spare[sums..].iter_mut().zip(self.r[side.now..side.now + s].iter().chain(&self.told)) { for l in 0..N { sum[l] += share * now[l] } }
        }
        self.r[side.now..side.now + s].copy_from_slice(&self.spare[sums..sums + s]);
        self.told.copy_from_slice(&self.spare[sums + s..sums + s + o]);
    }
    /// Works out what the moving resistors touch.
    fn moved(&mut self) {
        self.dirty = false;
        self.go(3);
        for p in &self.parts { (self.r[p.slope as usize], self.r[p.rest as usize]) = ([0.0; N], [0.0; N]) }
        self.go(1);
        self.odd = self.odd(self.side);
    }
    /// Which voices have an odd number of divisors below 0.
    #[inline]
    fn odd(&self, side: Side) -> [bool; N] {
        self.r[side.divisors..side.end].iter().fold([0; N], |odd, d| std::array::from_fn(|l| odd[l] ^ d[l].to_bits())).map(|b: u64| b >> 63 == 1)
    }
    /// A straight line through every part, where it was.
    #[inline(always)]
    fn bend(&mut self, shape: Shape) {
        let (side, all) = (shape.side, shape.bunches);
        let n = side.slope * N;
        let (size, r) = self.r.as_flattened_mut().split_at_mut(n);
        let (slope, r) = r.split_at_mut(n);
        let (size, slope, rest) = (size.as_chunks().0, slope.as_chunks_mut().0, r[..n].as_chunks_mut().0);
        let v = self.v.as_flattened().as_chunks().0;
        let [a, b, c, d, e] = shape.kinds;
        // a loop for each kind: what they have in common stays in the processor's registers
        macro_rules! kind { ($range:expr, $at:expr) => { lines(&self.bunches[$range], [&v[$range], &size[$range]], [&mut slope[$range], &mut rest[$range]], $at) } }
        kind!(..a, |_, b, v, _| b.diodes(v));
        kind!(a..b, |_, b, v, _| b.pairs(v));
        kind!(b..c, |_, b, v, _| b.bent(v));
        // most circuits have no valves
        if c < e {
            kind!(c..d, |_, b, v, _| b.valves(v));
            kind!(d..e, |_, b, v, _| b.opened(v));
        }
        kind!(e..all, |i, _, v, size| {
            let at: [(f64, f64); LANES] = std::array::from_fn(|l| {
                let at = (e + i) * LANES + l;
                let p = &self.parts[at / N];
                if p.index.is_none() { (0.0, 0.0) } else { p.curve.since(self.before[at / N][at % N], v[l], size[l]) }
            });
            (at.map(|a| a.0), at.map(|a| a.1))
        });
    }
    /// Which voices have a part that moved, and moves those; and whether there are none.
    #[inline(always)]
    fn compare(&mut self, shape: Shape, going: &mut [u64; N]) -> bool {
        const { assert!(LANES % N == 0 || N % LANES == 0, "every bunch has the same voices, or a voice's are all in others") }
        let solved = &self.r[shape.side.solved..shape.side.now].as_flattened().as_chunks::<LANES>().0[..shape.bunches];
        let v = &mut self.v.as_flattened_mut().as_chunks_mut::<LANES>().0[..shape.bunches];
        let bunches = &self.bunches[..shape.bunches];
        // how many bunches until the voices come round again
        let turns = N.div_ceil(LANES);
        // all ones for a voice that goes on, and for what is so in a lane: the processor picks by such words without a question
        let mut far = [0u64; N];
        for (i, ((b, v), to)) in bunches.iter().zip(&*v).zip(solved).enumerate() {
            // so that what is no number is far
            let near = where_so(|l| (to[l] - v[l]).abs() * b.near[l] <= 1.0);
            let [now, then] = [to, v].map(|x| where_so(|l| x[l] <= b.still[l]));
            for l in 0..LANES { far[(i % turns * LANES + l) % N] |= !(near[l] | (now[l] & then[l])) }
        }
        for l in 0..N { going[l] &= far[l] }
        if going.iter().fold(0, |any, g| any | g) == 0 { return true }
        let [a, b, c, _, e] = shape.kinds;
        for (i, ((bunch, v), to)) in bunches.iter().zip(v).zip(solved).enumerate() {
            let goes: [u64; LANES] = std::array::from_fn(|l| going[(i % turns * LANES + l) % N]);
            let from = *v;
            let (at, stops) = if (a..b).contains(&i) {
                // from one flat end of a pair to the other: see `Curve::step`
                let [other, flat] = [where_so(|l| from[l] * to[l] < 0.0), where_so(|l| (to[l] - from[l]).abs() * bunch.power[0][l] > 2.0)];
                ([0.0; LANES], std::array::from_fn(|l| other[l] & flat[l]))
            } else if (c..e).contains(&i) {
                // and from well below where a valve opens to there
                let [below, above] = [where_so(|l| (bunch.knee[l] - from[l]) * bunch.power[0][l] > 2.0), where_so(|l| to[l] > bunch.knee[l])];
                (bunch.knee, std::array::from_fn(|l| below[l] & above[l]))
            } else {
                let [below, above] = [where_so(|l| from[l] < bunch.knee[l]), where_so(|l| to[l] > bunch.knee[l])];
                (bunch.knee, std::array::from_fn(|l| below[l] & above[l]))
            };
            *v = pick(goes, pick(stops, at, *to), from);
            if i >= a { continue }
            // nearly always a diode goes the whole way
            let [more, high] = [where_so(|l| to[l] - from[l] > bunch.far[l]), where_so(|l| to[l] > bunch.high[l])];
            let steep: [u64; LANES] = std::array::from_fn(|l| more[l] & high[l] & goes[l] & !stops[l]);
            if steep.iter().fold(0, |any, s| any | s) == 0 { continue }
            for l in (0..LANES).filter(|l| steep[*l] != 0) { v[l] = self.parts[(i * LANES + l) / N].curve.step(from[l], to[l], 1) }
        }
        false
    }
    /// Everything that `slowly` goes by but for the breath is the same to the bit in both voices: then its answer is too.
    fn asks_as(&self, a: usize, b: usize) -> bool {
        let same = |x: &[f64; N]| x[a].to_bits() == x[b].to_bits();
        self.inputs.iter().all(|r| same(&self.r[*r as usize])) && self.states.iter().all(|s| same(&self.r[s.0 as usize]))
            && self.before.iter().all(same) && self.slow.moving.iter().map(|m| m.1).chain(self.slow.bending.iter().map(|b| b.2)).all(|r| same(&self.r[r as usize]))
    }
    /// Finds where one voice's parts come to rest, or false.
    #[cold]
    fn slowly(&mut self, voice: usize) -> bool {
        let r = &self.r;
        let at = |i: Reg| r[i as usize][voice];
        for ((v, was), at) in self.slow.v.iter_mut().zip(&mut self.slow.was).zip(&self.slow.slots) { let before = self.before[*at][voice]; (*v, *was) = (before, before) }
        let most = self.breath[voice].rounds();
        let whole = self.slow.fold(self.states.iter().map(|s| at(s.0)), self.inputs.iter().map(|x| at(*x)), at);
        let found = if whole { self.slow.solve(at, most) } else { None };
        self.slow_rounds += found.unwrap_or(most);
        // the quick rounds before are not counted while there is little left, or it would never get more
        self.breath[voice].spent(if most <= PATIENT { PATIENT } else { PATIENT + found.unwrap_or(most) });
        for (at, found) in self.slow.slots.iter().zip(&self.slow.v) { self.v[*at][voice] = *found }
        found.is_some()
    }
}

/// A part is shut for the slow way if what a volt over it changes anywhere is no more volts than this.
const SHUT: f64 = 1e-13;
/// Rounds of the slow way after which everything is held again.
const AGAIN: usize = 40;
/// How large a divisor has to be, beside the largest that could be taken in its place. Smaller ones lose that much of every number's precision.
const SOUND: f64 = 1e-3;
/// The same where the order is given: less, because a part may have changed since. Then it goes by the lists. With parts taken out, bridged or changed up to 1000 times,
/// answers were off by up to 310 V at 1.6e-6 and below. What is written has `MARGIN` with the circuit as drawn.
const SOUND_GIVEN: f64 = 1e-5;

/// See `Steps::unsound`.
#[cfg(debug_assertions)]
const LIKE: usize = 190;
/// How large the divisors of code that is written have to be, with the knobs anywhere: nothing looks at them while it plays. All our circuits have orders like that that are about as quick as the quickest.
#[cfg(debug_assertions)]
pub(crate) const MARGIN: f64 = 1e-4;
#[cfg(debug_assertions)]
const RATES: [f64; 10] = [8e3, 16e3, 32e3, 44.1e3, 88.2e3, 176.4e3, 352.8e3, 384e3, 768e3, 1.6e6];
/// A circuit that the test makes for more than 96 kHz always runs at so many times the others' rates.
#[cfg(debug_assertions)]
fn quicker(made: f64) -> f64 { (made / 96e3).max(1.0) }
/// What one is made from, and for which sample rate.
#[cfg(debug_assertions)]
pub(crate) type Drawn = (Circuit, Vec<In>, Vec<Out>, f64);
#[cfg(debug_assertions)]
thread_local!(static SEARCH: std::cell::RefCell<Vec<Arc<Drawn>>> = const { std::cell::RefCell::new(vec![]) });
/// What `make` makes, with a new order for the circuits that are `alike`, only the values of their parts differ: one that is sound in all of them.
#[cfg(debug_assertions)]
pub(crate) fn search<T>(alike: Vec<Arc<Drawn>>, make: impl FnOnce() -> T) -> T {
    SEARCH.set(alike);
    let it = make();
    SEARCH.take();
    it
}
#[cfg(debug_assertions)]
pub(crate) fn searching(c: &Circuit) -> bool {
    SEARCH.with_borrow(|all| all.iter().any(|d| (d.0.nodes, &d.0.resistors, &d.0.capacitors) == (c.nodes, &c.resistors, &c.capacitors)))
}
#[cfg(not(debug_assertions))]
pub(crate) fn searching(_: &Circuit) -> bool { false }
/// Between which sizes a part moves: from a photocell in the dark to a contact of a tenth of an ohm, if nobody said it of a resistor (`Circuit::goes`).
#[cfg(debug_assertions)]
fn ends(b: &crate::solver::Bend) -> Option<[f64; 2]> {
    b.ends.or(matches!(b.curve, Curve::Swept).then_some([1e-12, 10.0]))
}
/// The circuit with what moves no further than it goes: some are drawn with nothing.
#[cfg(debug_assertions)]
fn within(c: &Circuit) -> Circuit {
    let mut c = c.clone();
    for b in &mut c.bends { if let Some([from, to]) = ends(b) { b.size = b.size.clamp(from, to) } }
    c
}

/// How `eliminate` goes about it, and what it found.
struct Taking {
    /// 0, or a number that stands for another choice among the sound divisors, which also minds how late one is there.
    chance: u64,
    least: f64,
    /// A moving resistor that is drawn with fewer siemens than this, as an open switch, counts as one with so many: it will have more.
    smallest: f64,
    /// 0 for the usual trials, or a number that stands for others.
    slopes: u64,
    /// Each divisor beside the largest in its place, with its own sign, in each trial.
    ratios: Vec<Trial>,
}
impl Default for Taking {
    fn default() -> Self { Self { chance: 0, least: SOUND_GIVEN, smallest: 1e-6, slopes: 0, ratios: vec![] } }
}
impl Taking {
    /// What slopes a bending part has in the trials: all flat, all steep, and some of each.
    fn trials(&mut self, i: usize, steep: f64) -> Trial {
        if self.slopes == 0 { return [0.0, steep, if i % 2 == 0 { steep } else { 0.0 }, if i % 3 == 0 { 0.0 } else { steep }, 0.3 * steep] }
        std::array::from_fn(|_| steep * 10f64.powf(-5.0 * (throw(&mut self.slopes) % 1000) as f64 / 1000.0))
    }
}
/// The next number by chance.
fn throw(x: &mut u64) -> u64 {
    for by in [13, -7, 17i32] { *x ^= if by > 0 { *x << by } else { *x >> -by } }
    *x
}

/// Every node's voltage, and the divisors that change from round to round. Takes next what makes the fewest steps in every round, among the divisors that vanish in none of the trials; or what
/// `given` says, if that is for so many equations. Says what it took. None if there is no way, or if a divisor of the given order is less than `Taking::least` of what could be taken in its place.
fn eliminate(k: &mut Maker, mut a: Vec<Vec<Val>>, mut b: Vec<Val>, given: &[(usize, usize)], taking: &mut Taking) -> Option<(Vec<Val>, Vec<Reg>, Vec<(usize, usize)>)> {
    // 0: none. Else how much it minds a divisor that is there late, and how much is left to chance
    let late = [0.0, 0.1, 0.3, 1.0][taking.chance as usize % 4];
    let mut chance = taking.chance.wrapping_mul(0x9e3779b97f4a7c15);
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
                let sound = |least: f64| trial.iter().zip(most).all(|(x, most)| x.abs() >= least * most);
                if next.is_some() && !sound(taking.least) { return None }
                let sound = sound(SOUND);
                let p = k.when(a[r][c]);
                let mut sum = cost(p);
                for &q in rows.iter().filter(|q| **q != r && !a[**q][c].is_nothing()) {
                    let f = p.max(k.when(a[q][c]));
                    sum += cost(f);
                    for v in columns.iter().filter(|x| **x != c).map(|x| a[r][*x]).chain([b[r]]) { if !v.is_nothing() { sum += cost(f.max(k.when(v))) } }
                }
                if chance != 0 {
                    if let Held(r, _) = a[r][c] { sum += late * k.ready[r as usize] as f64 }
                    sum = (sum + 1.0) * (1.0 + 0.5 * (throw(&mut chance) % 1000) as f64 / 1000.0);
                }
                if best.is_none_or(|(s, x, ..)| (sound, -sum) > (s, -x)) { best = Some((sound, sum, r, c)) }
            }
        }
        let (_, _, r, c) = best?;
        let trial = k.trial(a[r][c]);
        taking.ratios.push(std::array::from_fn(|t| trial[t] / rows.iter().map(|r| k.trial(a[*r][c])[t].abs()).fold(0.0, f64::max)));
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
    fn new(c: &Circuit, inputs: &[In], sizes: &[(Reg, bool)], parts: &[Part], sample_rate: f64) -> Option<Self> {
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
            slots: bending.iter().map(|b| parts.iter().position(|p| p.index == Some(b.0)).expect("each has one")).collect(),
            bending,
            folded: vec![0.0; all * (b + 1)], a: vec![0.0; all * all],
            v: vec![0.0; b], was: vec![0.0; b], slope: vec![0.0; b], rest: vec![0.0; b], x: vec![0.0; b], m: vec![0.0; b * b], narrow: false, open: vec![0; b], opens: 0, got: vec![0.0; b],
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
    /// As a `Module` does it after `PATIENT` rounds, from what is in `v`, but that all is held again after every `AGAIN`: how many rounds it took.
    fn solve(&mut self, size: impl Fn(Reg) -> f64, most: usize) -> Option<usize> {
        let b = self.bending.len();
        let mut hold = Hold::all();
        for round in 1..=most {
            // once nothing is held any more the lines may go to and fro between the same places for ever; held again from there, they get on
            if round % AGAIN == 0 { hold = Hold::all() }
            for (i, (_, curve, r)) in self.bending.iter().enumerate() {
                let size = size(*r);
                let (amps, slope) = curve.since(self.was[i], self.v[i], size);
                self.slope[i] = size * slope;
                self.rest[i] = size * amps - self.slope[i] * self.v[i];
            }
            if self.narrow {
                self.opens = 0;
                // what is no number counts as open
                for j in 0..b { if !(self.bending.iter().all(|(at, ..)| (self.folded[at * (b + 1) + j] * self.slope[j]).abs() <= SHUT)) { self.open[self.opens] = j; self.opens += 1 } }
            }
            while self.narrow && !self.narrowly(hold.share()) { if !hold.more() { return None } }
            while !self.narrow {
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
    /// The same sums for the parts in `open` alone, and then what the others see of them; false if that can't be solved or points away from an answer.
    fn narrowly(&mut self, share: f64) -> bool {
        let (b, n) = (self.bending.len(), self.opens);
        let open = &self.open[..n];
        let row = |at: usize| &self.folded[at * (b + 1)..(at + 1) * (b + 1)];
        for (k, i) in open.iter().enumerate() {
            let row = row(self.bending[*i].0);
            let held = share * open.iter().map(|j| (row[*j] * self.slope[*j]).abs()).sum::<f64>();
            for (l, j) in open.iter().enumerate() { self.m[k * n + l] = (k == l) as u8 as f64 * (1.0 + held) - row[*j] * self.slope[*j] }
            self.got[k] = row[b] + row.iter().zip(&self.rest).map(|(k, i)| k * i).sum::<f64>() + held * self.v[*i];
        }
        if !(solve_slices(&mut self.m[..n * n], &mut self.got[..n], n, 1) > 0.0) { return false }
        for (i, (at, ..)) in self.bending.iter().enumerate() {
            let row = row(*at);
            let (held, sum) = open.iter().zip(&self.got).fold((0.0, 0.0), |(held, sum), (j, x)| { let y = row[*j] * self.slope[*j]; (held + y.abs(), sum + y * x) });
            self.x[i] = (row[b] + row.iter().zip(&self.rest).map(|(k, i)| k * i).sum::<f64>() + share * held * self.v[i] + sum) / (1.0 + share * held);
        }
        for (k, i) in open.iter().enumerate() { self.x[*i] = self.got[k] }
        true
    }
}

#[cfg(test)]
mod tests;
