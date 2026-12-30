//! Solves circuits with parts that are not linear, as whole circuits or as modules that are solved each on its own and linked.
//!
//! `Module` is a `Circuit` with its bending parts (`Circuit::pair`, `diode`) and resistors that move (`swept`). At each sample it takes every such part as
//! a straight line through where it was, solves, and repeats until nothing moves (Newton's method, trapezoidal rule).
//!
//! `Linked` joins modules. In each round a module only says what its outputs come to for what comes in: so much, and so much more for each unit. The
//! links are then a small system of their own, and what they find goes back into the modules. That is the same calculation as for the whole circuit in
//! one piece, in another order, so it gives the same answer. Two kinds of cut don't work. A module that has none by itself, such as an amplifier fed back exactly once with its load in another
//! module, can't be cut there. And a circuit with a memory, which has more than one answer, has to keep the loop that remembers inside one
//! module: the links know nothing of `hold`.
//!
//! A link goes one way. Where the next module loads this one, a second link takes the load back: the voltage goes over to a `source` there, and
//! the current out of that source (`Out::Amps`) comes back into the node here (`In::Amps`, by -1).
//!
//! Nothing allocates after `new`.

use crate::circuit::{Circuit, GROUND, Node, invert};

/// What a part's current is of the voltage that controls it.
#[derive(Clone, Copy, Debug)]
pub enum Curve {
    /// Two transistors that share a current: tanh. In volts for each unit of it.
    Pair(f64),
    /// exp - 1, in volts for each factor e.
    Diode(f64),
    /// A straight line: a resistor whose siemens are the part's `size`.
    Swept,
}
impl Curve {
    /// The current for a size of 1, and its slope.
    #[inline]
    fn at(self, v: f64) -> (f64, f64) {
        match self {
            Self::Pair(volts) => { let t = (v / volts).tanh(); (t, (1.0 - t * t) / volts) }
            Self::Diode(volts) => { let e = (v / volts).min(80.0).exp(); (e - 1.0, e / volts) }
            Self::Swept => (v, 1.0),
        }
    }
    /// Where to look next, if the straight line through `from` says `to`: not always so far.
    #[inline]
    fn step(self, from: f64, to: f64, round: usize) -> f64 {
        match self {
            // `tell` holds it back by then
            Self::Pair(_) if round > PATIENT => to,
            // from one flat end it can't tell how far the other is, so it stops at the steepest place
            Self::Pair(volts) if from * to < 0.0 && (to - from).abs() > volts => 0.0,
            // up a steep exponential by the logarithm of the step
            Self::Diode(volts) if to > from && to > 5.0 * volts && to - from > 2.0 * volts => {
                if from > 0.0 { from + volts * ((to - from) / volts).ln_1p() } else { volts * (to / volts).ln_1p() }
            }
            _ => to,
        }
    }
    /// How far a part may go in a sample and be expected to go on.
    #[inline]
    fn reach(self) -> f64 {
        match self { Self::Pair(volts) | Self::Diode(volts) => 0.5 * volts, Self::Swept => 0.0 }
    }
    /// How far two answers may differ and still be the same. What is left at the part is about the square of it, and more where a loop amplifies it.
    #[inline]
    fn near(self) -> f64 {
        match self { Self::Pair(volts) | Self::Diode(volts) => 5e-4 * volts, Self::Swept => f64::INFINITY }
    }
}

/// A part that is not linear, or moves.
#[derive(Clone, Debug)]
pub struct Bend {
    curve: Curve,
    /// The voltage between these controls it.
    across: (Node, Node),
    /// Its current flows from the first to the second, times the number.
    flows: Vec<(Node, Node, f64)>,
    size: f64,
}

/// Which bending part of a circuit, in the order they were added.
pub type Which = usize;

impl Circuit {
    fn bend(&mut self, curve: Curve, across: (Node, Node), flows: Vec<(Node, Node, f64)>, size: f64) -> Which {
        self.bends.push(Bend { curve, across, flows, size });
        self.bends.len() - 1
    }
    /// A pair of transistors that divides `amperes` between its two sides as the voltage across its bases says. Each of `flows` is a way that the
    /// difference takes, and how much of it.
    pub fn pair(&mut self, plus: Node, minus: Node, flows: &[(Node, Node, f64)], amperes: f64, volts: f64) -> Which {
        self.bend(Curve::Pair(volts), (plus, minus), flows.to_vec(), amperes)
    }
    /// `amperes`: its saturation current. `volts`: for each factor e.
    pub fn diode(&mut self, anode: Node, cathode: Node, amperes: f64, volts: f64) -> Which {
        self.bend(Curve::Diode(volts), (anode, cathode), vec![(anode, cathode, 1.0)], amperes)
    }
    /// A resistor that moves while it sounds: its size is in siemens.
    pub fn swept(&mut self, a: Node, b: Node, ohms: f64) -> Which {
        self.bend(Curve::Swept, (a, b), vec![(a, b, 1.0)], 1.0 / ohms)
    }
}

/// What comes in.
#[derive(Clone, Copy, Debug)]
pub enum In {
    /// The voltage of a `source`.
    Volts(Node),
    /// A current into a node.
    Amps(Node),
}
/// What goes out.
#[derive(Clone, Copy, Debug)]
pub enum Out {
    /// The first against the second.
    Volts(Node, Node),
    /// What a `source` delivers.
    Amps(Node),
}

/// Solves m * x = r for the columns of `r`, and for `one`; false if it can't.
#[inline]
fn solve<const B: usize, const N: usize>(m: &mut [[f64; B]; B], one: &mut [f64; B], r: &mut [[f64; N]; B]) -> bool {
    for i in 0..B {
        let mut best = i;
        for k in i + 1..B { if m[k][i].abs() > m[best][i].abs() { best = k } }
        if !(m[best][i].abs() > 1e-30) { return false }
        // most are fine as they stand, and swapping costs more than all the rest
        if m[i][i].abs() < 0.1 * m[best][i].abs() {
            m.swap(i, best);
            r.swap(i, best);
            one.swap(i, best);
        }
        let (d, row, right) = (1.0 / m[i][i], m[i], r[i]);
        for k in i + 1..B {
            let f = m[k][i] * d;
            if f == 0.0 { continue }
            for j in i + 1..B { m[k][j] -= f * row[j] }
            one[k] -= f * one[i];
            for j in 0..N { r[k][j] -= f * right[j] }
        }
    }
    for i in (0..B).rev() {
        let (mut x, mut y) = (r[i], one[i]);
        for k in i + 1..B {
            y -= m[i][k] * one[k];
            for j in 0..N { x[j] -= m[i][k] * r[k][j] }
        }
        let d = 1.0 / m[i][i];
        one[i] = y * d;
        r[i] = x.map(|x| x * d);
    }
    true
}

/// A circuit of `S` capacitors and `B` bending parts, with `E` inputs from outside, `L` that are linked, and `O` outputs.
#[derive(Clone)]
pub struct Module<const S: usize, const B: usize, const E: usize, const L: usize, const O: usize> {
    // what each of these comes to for a unit of: a capacitor's state, a part's current, an input from outside, a linked one
    states: Rows<S, B, E, L, S>,
    parts: Rows<S, B, E, L, B>,
    outs: Rows<S, B, E, L, O>,
    curves: [Curve; B],
    sizes: [f64; B],
    s: [f64; S],
    x: [f64; E],
    /// Volts at each part where its line touches, that line, and the volts it was last solved to.
    v: [f64; B],
    slope: [f64; B],
    rest: [f64; B],
    solved: [f64; B],
    /// The same before the links have said anything, and a sample ago.
    alone: [f64; B],
    before: [f64; B],
    linked: [f64; L],
    straight: bool,
    known: bool,
    round: usize,
    /// By how much each part is held to where it was.
    hold: [f64; B],
    tired: Tired,
    /// Without what is linked; and for a unit of each of that.
    open: [f64; B],
    open_outs: [f64; O],
    for_link: [[f64; L]; B],
    told: [f64; O],
    per: [[f64; L]; O],
}

#[derive(Clone)]
struct Rows<const S: usize, const B: usize, const E: usize, const L: usize, const R: usize> {
    s: [[f64; S]; R],
    b: [[f64; B]; R],
    e: [[f64; E]; R],
    l: [[f64; L]; R],
}

#[inline]
fn dot<const N: usize>(a: &[f64; N], b: &[f64; N]) -> f64 {
    let mut y = 0.0;
    for i in 0..N { y += a[i] * b[i] }
    y
}

impl<const S: usize, const B: usize, const E: usize, const L: usize, const O: usize> Module<S, B, E, L, O> {
    /// `outside`: the inputs that `input` sets. `linked`: those that come from other modules.
    pub fn new(c: &Circuit, outside: [In; E], linked: [In; L], outputs: [Out; O], sample_rate: f64) -> Self {
        let n = c.nodes;
        assert!(c.capacitors.len() == S && c.bends.len() == B, "{} capacitors and {} bending parts", c.capacitors.len(), c.bends.len());
        let mut y = vec![vec![0.0f64; n]; n];
        let mut add = |a: Node, b: Node, g: f64| if a != GROUND && b != GROUND { y[a][b] += g };
        let rate: Vec<f64> = c.capacitors.iter().map(|c| 2.0 * c.2 * sample_rate).collect();
        for (a, b, g) in c.resistors.iter().copied().chain(c.capacitors.iter().zip(&rate).map(|(c, g)| (c.0, c.1, *g))) {
            add(a, a, g);
            add(b, b, g);
            add(a, b, -g);
            add(b, a, -g);
        }
        for &(b, k, e, gm) in &c.transistors {
            add(k, b, gm);
            add(k, e, -gm);
            add(e, b, -gm);
            add(e, e, gm);
        }
        // what flows out of a node into the linear parts, before the rows of those that are held say something else
        let flows = y.clone();
        let mut held = vec![false; n];
        for s in &c.sources {
            held[*s] = true;
            y[*s].fill(0.0);
            y[*s][*s] = 1.0;
        }
        for &(plus, minus, out) in &c.amplifiers {
            held[out] = true;
            y[out].fill(0.0);
            for (node, x) in [(plus, 1.0), (minus, -1.0)] { if node != GROUND { y[out][node] += x } }
        }
        let z = invert(y);
        // each unit that drives the circuit: currents into nodes, or the voltage of a source
        let mut drives: Vec<(Vec<(Node, f64)>, Option<Node>)> = Vec::new();
        for &(a, b, _) in &c.capacitors { drives.push((vec![(a, 1.0), (b, -1.0)], None)) }
        for b in &c.bends { drives.push((b.flows.iter().flat_map(|&(from, to, x)| [(from, -x), (to, x)]).collect(), None)) }
        for i in outside.iter().chain(&linked) {
            drives.push(match *i {
                In::Volts(s) => { assert!(c.sources.contains(&s), "volts come in at a source"); (vec![], Some(s)) }
                In::Amps(a) => (vec![(a, 1.0)], None),
            });
        }
        // the voltage of every node for each of those
        let volts: Vec<Vec<f64>> = drives.iter().map(|(amps, source)| (0..n).map(|a| {
            let by_amps: f64 = amps.iter().filter(|(b, _)| *b != GROUND && !held[*b]).map(|(b, x)| z[a][*b] * x).sum();
            by_amps + source.map_or(0.0, |s| z[a][s])
        }).collect()).collect();
        let between = |d: usize, a: Node, b: Node| (if a == GROUND { 0.0 } else { volts[d][a] }) - if b == GROUND { 0.0 } else { volts[d][b] };
        let states = Rows::new(|r, d| 2.0 * rate[r] * between(d, c.capacitors[r].0, c.capacitors[r].1) - (r == d) as u8 as f64);
        let parts = Rows::new(|r, d| between(d, c.bends[r].across.0, c.bends[r].across.1));
        let outs = Rows::new(|r, d| match outputs[r] {
            Out::Volts(a, b) => between(d, a, b),
            Out::Amps(s) => {
                assert!(c.sources.contains(&s), "only a source delivers a current");
                let into: f64 = drives[d].0.iter().filter(|(b, _)| *b == s).map(|(_, x)| x).sum();
                (0..n).map(|a| flows[s][a] * volts[d][a]).sum::<f64>() - into
            }
        });
        Self {
            states, parts, outs,
            curves: std::array::from_fn(|i| c.bends[i].curve),
            sizes: std::array::from_fn(|i| c.bends[i].size),
            s: [0.0; S], x: [0.0; E], v: [0.0; B], slope: [0.0; B], rest: [0.0; B], solved: [0.0; B], alone: [0.0; B], before: [0.0; B], straight: c.bends.iter().all(|b| matches!(b.curve, Curve::Swept)), known: false, round: 0, hold: [0.0; B], tired: Tired::default(), linked: [0.0; L],
            open: [0.0; B], open_outs: [0.0; O], for_link: [[0.0; L]; B], told: [0.0; O], per: [[0.0; L]; O],
        }
    }
    /// A part's amperes, or its siemens if it is `swept`.
    #[inline]
    pub fn size(&mut self, which: Which, size: f64) {
        self.sizes[which] = size;
    }
    #[inline]
    pub fn input(&mut self, i: usize, x: f64) {
        self.x[i] = x;
    }
    /// What came out in the last sample, with what is linked.
    #[inline]
    pub fn output(&self, i: usize) -> f64 {
        self.told[i] + dot(&self.per[i], &self.linked)
    }
    /// One sample of a module that nothing is linked to.
    #[inline]
    pub fn process(&mut self, x: [f64; E]) -> [f64; O] {
        const { assert!(L == 0) }
        self.x = x;
        self.begin();
        for _ in 0..self.tired.rounds() {
            if !self.tell() { break }
            if self.hear(&[]) { self.end(); self.tired = Tired(0); return self.told }
        }
        self.tired.0 += 1;
        self.give_up();
        self.told
    }
}

impl<const S: usize, const B: usize, const E: usize, const L: usize, const R: usize> Rows<S, B, E, L, R> {
    fn new(at: impl Fn(usize, usize) -> f64) -> Self {
        Self {
            s: std::array::from_fn(|r| std::array::from_fn(|d| at(r, d))),
            b: std::array::from_fn(|r| std::array::from_fn(|d| at(r, S + d))),
            e: std::array::from_fn(|r| std::array::from_fn(|d| at(r, S + B + d))),
            l: std::array::from_fn(|r| std::array::from_fn(|d| at(r, S + B + E + d))),
        }
    }
}

/// At most, for one sample.
const ROUNDS: usize = 100;
/// Samples in a row that didn't settle. After a few it tries less hard, or it would take longer than there is time.
#[derive(Clone, Copy, Default)]
struct Tired(usize);
impl Tired {
    #[inline]
    fn rounds(self) -> usize {
        // now and then with all it has, or it might never come back
        if self.0 < 4 || self.0 % 64 == 0 { ROUNDS } else { 4 }
    }
}
/// Rounds before the parts are held back: see `Module::tell`.
const PATIENT: usize = 15;

/// What `Linked` asks of a module, whatever its size. In a sample: `begin`, then `tell` and `hear` until all are content, then `end`.
pub trait Side: Send {
    fn begin(&mut self);
    /// Puts a line through every part and works out the outputs for it; false if that can't be solved.
    fn tell(&mut self) -> bool;
    /// An output, without what is linked.
    fn told(&self, output: usize) -> f64;
    /// What a unit at a linked input adds to it.
    fn per(&self, output: usize, input: usize) -> f64;
    /// Takes what the links came to; true if no part moved.
    fn hear(&mut self, linked: &[f64]) -> bool;
    fn end(&mut self);
    /// It didn't settle: it is silent for this sample and its capacitors keep their charge, or are empty if that is no number.
    fn give_up(&mut self);
    fn reset(&mut self);
    /// Outputs and linked inputs.
    fn ends(&self) -> (usize, usize);
}

impl<const S: usize, const B: usize, const E: usize, const L: usize, const O: usize> Side for Module<S, B, E, L, O> {
    #[inline]
    fn begin(&mut self) {
        (self.known, self.round, self.hold) = (false, 0, [0.0; B]);
        for i in 0..B { self.open[i] = dot(&self.parts.s[i], &self.s) + dot(&self.parts.e[i], &self.x) }
        for i in 0..O { self.open_outs[i] = dot(&self.outs.s[i], &self.s) + dot(&self.outs.e[i], &self.x) }
    }
    #[inline]
    fn tell(&mut self) -> bool {
        // straight lines stay as they are from round to round
        if self.straight && self.known { return true }
        self.known = true;
        for i in 0..B {
            let (amps, slope) = self.curves[i].at(self.v[i]);
            self.slope[i] = self.sizes[i] * slope;
            self.rest[i] = self.sizes[i] * amps - self.slope[i] * self.v[i];
        }
        let mut m = [[0.0; B]; B];
        let mut open = [0.0; B];
        for i in 0..B {
            for j in 0..B { m[i][j] = (i == j) as u8 as f64 - self.parts.b[i][j] * self.slope[j] }
            open[i] = self.open[i] + dot(&self.parts.b[i], &self.rest);
        }
        // Where parts feed themselves, the straight lines can point the wrong way for ever. Then each is held to where it was, by as much as the others push it, so
        // that it moves as the real one would, towards an answer that lasts.
        if self.round >= PATIENT {
            for i in 0..B {
                self.hold[i] = (0..B).map(|j| (self.parts.b[i][j] * self.slope[j]).abs()).sum();
                m[i][i] += self.hold[i];
                open[i] += self.hold[i] * self.v[i];
            }
        }
        self.for_link = self.parts.l;
        if !solve(&mut m, &mut open, &mut self.for_link) { return false }
        (self.solved, self.alone) = (open, open);
        let amps: [f64; B] = std::array::from_fn(|i| self.rest[i] + self.slope[i] * self.solved[i]);
        for o in 0..O {
            self.told[o] = self.open_outs[o] + dot(&self.outs.b[o], &amps);
            for l in 0..L {
                self.per[o][l] = self.outs.l[o][l];
                for i in 0..B { self.per[o][l] += self.outs.b[o][i] * self.slope[i] * self.for_link[i][l] }
            }
        }
        true
    }
    #[inline]
    fn told(&self, output: usize) -> f64 {
        self.told[output]
    }
    #[inline]
    fn per(&self, output: usize, input: usize) -> f64 {
        self.per[output][input]
    }
    #[inline]
    fn hear(&mut self, linked: &[f64]) -> bool {
        self.linked.copy_from_slice(linked);
        self.round += 1;
        // a part would notice, but there may be none
        // where an answer is about to vanish, the last of the way takes for ever
        let near = if self.round > ROUNDS / 2 { 50.0 } else { 1.0 };
        let mut content = self.linked.iter().chain(&self.x).all(|x| x.is_finite());
        for i in 0..B {
            self.solved[i] = self.alone[i] + dot(&self.for_link[i], &self.linked);
            // what is held goes less far than it is off; and also when it is no number
            if !((self.solved[i] - self.v[i]).abs() * (1.0 + self.hold[i]) <= near * self.curves[i].near()) { content = false }
        }
        if !content { for i in 0..B { self.v[i] = self.curves[i].step(self.v[i], self.solved[i], self.round) } }
        content
    }
    #[inline]
    fn end(&mut self) {
        let amps: [f64; B] = std::array::from_fn(|i| self.rest[i] + self.slope[i] * self.solved[i]);
        let s = self.s;
        for i in 0..S {
            self.s[i] = dot(&self.states.s[i], &s) + dot(&self.states.b[i], &amps) + dot(&self.states.e[i], &self.x) + dot(&self.states.l[i], &self.linked);
        }
        // the next sample starts from where this one was heading, unless that is far
        for i in 0..B {
            let (now, was) = (self.solved[i], self.before[i]);
            self.v[i] = if (now - was).abs() < self.curves[i].reach() { 2.0 * now - was } else { now };
        }
        self.before = self.solved;
    }
    fn give_up(&mut self) {
        (self.v, self.told, self.linked) = ([0.0; B], [0.0; O], [0.0; L]);
        if !self.s.iter().all(|s| s.is_finite()) { self.reset() }
    }
    fn reset(&mut self) {
        (self.s, self.v, self.before) = ([0.0; S], [0.0; B], [0.0; B]);
        (self.told, self.linked) = ([0.0; O], [0.0; L]);
    }
    fn ends(&self) -> (usize, usize) {
        (O, L)
    }
}

/// From an output of one module to a linked input of another, or of the same.
#[derive(Clone, Copy, Debug)]
pub struct Link {
    /// Module and output.
    pub from: (usize, usize),
    /// Module and linked input. Every one has exactly one link.
    pub to: (usize, usize),
    pub gain: f64,
}

/// The `N` links between some modules, which are the caller's: it keeps their types, and with them `input` and `size`.
#[derive(Clone)]
pub struct Links<const N: usize> {
    /// In the order of the modules' linked inputs, the first module's first.
    links: [Link; N],
    /// Where each module's begin.
    first: Vec<usize>,
    /// Rounds in the last sample, and samples that didn't settle.
    pub rounds: usize,
    pub missed: usize,
    tired: Tired,
}

impl<const N: usize> Links<N> {
    pub fn new(mut links: [Link; N], modules: &[&dyn Side]) -> Self {
        links.sort_by_key(|l| l.to);
        let inputs: Vec<(usize, usize)> = modules.iter().enumerate().flat_map(|(m, x)| (0..x.ends().1).map(move |i| (m, i))).collect();
        assert!(links.iter().map(|l| l.to).eq(inputs.iter().copied()), "every linked input has one link");
        assert!(links.iter().all(|l| l.from.0 < modules.len() && l.from.1 < modules[l.from.0].ends().0), "a link comes from an output");
        let mut first: Vec<usize> = vec![0];
        for m in modules { first.push(first.last().unwrap() + m.ends().1) }
        Self { links, first, rounds: 0, missed: 0, tired: Tired::default() }
    }
    /// One sample. Set the modules' inputs before; false if it didn't settle, and then all are silent for this sample.
    #[inline]
    pub fn run(&mut self, modules: &mut [&mut dyn Side]) -> bool {
        for m in modules.iter_mut() { m.begin() }
        for round in 1..=self.tired.rounds() {
            self.rounds = round;
            if !modules.iter_mut().all(|m| m.tell()) { break }
            // each link is what its module says, which is so much more for each link into that module
            let (mut a, mut x) = ([[0.0; N]; N], [0.0; N]);
            for (i, l) in self.links.iter().enumerate() {
                let from = &modules[l.from.0];
                a[i][i] = 1.0;
                x[i] = l.gain * from.told(l.from.1);
                for (input, k) in (self.first[l.from.0]..self.first[l.from.0 + 1]).enumerate() { a[i][k] -= l.gain * from.per(l.from.1, input) }
            }
            if !solve(&mut a, &mut x, &mut [[]; N]) { break }
            let mut content = true;
            for (i, m) in modules.iter_mut().enumerate() { content &= m.hear(&x[self.first[i]..self.first[i + 1]]) }
            if content {
                for m in modules.iter_mut() { m.end() }
                self.tired = Tired(0);
                return true;
            }
        }
        for m in modules.iter_mut() { m.give_up() }
        self.missed += 1;
        self.tired.0 += 1;
        false
    }
}

#[cfg(test)]
mod tests;
