//! Solves circuits with parts that are not linear, as whole circuits or as modules that are solved each on its own and linked.
//!
//! `Module` is a `Circuit` with its bending parts (`Circuit::pair`, `diode`) and resistors that move (`swept`). At each sample it takes every such part as
//! a straight line through where it was, solves, and repeats until nothing moves (Newton's method; the trapezoidal rule, but for what is `emptied`).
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

mod curve;
mod valves;
pub use curve::Curve;
pub(crate) use curve::{exp, ln, ln_1p, plus};
pub use valves::{Pentode, Triode};

/// A part that is not linear, or moves.
#[derive(Clone, Debug)]
pub struct Bend {
    pub(crate) curve: Curve,
    /// The voltage between these controls it.
    pub(crate) across: (Node, Node),
    /// Its current flows from the first to the second, times the number.
    pub(crate) flows: Vec<(Node, Node, f64)>,
    pub(crate) size: f64,
    /// The capacitor that a `Curve::Mean` charges.
    pub(crate) charges: Option<usize>,
    /// The least and the most that its size becomes, if that was said: `goes`.
    pub(crate) ends: Option<[f64; 2]>,
}

/// Which bending part of a circuit, in the order they were added.
pub type Which = usize;

impl Circuit {
    fn bend(&mut self, curve: Curve, across: (Node, Node), flows: Vec<(Node, Node, f64)>, size: f64) -> Which {
        self.bends.push(Bend { curve, across, flows, size, charges: None, ends: None });
        self.bends.len() - 1
    }
    /// A pair of transistors that divides `amperes` between its two sides as the voltage across its bases says. Each of `flows` is a way that the
    /// difference takes, and how much of it.
    pub fn pair(&mut self, plus: Node, minus: Node, flows: &[(Node, Node, f64)], amperes: f64, volts: f64) -> Which {
        self.bend(Curve::Pair(volts), (plus, minus), flows.to_vec(), amperes)
    }
    /// A pair that may turn over within a sample, as in a loop with much gain: at a sample's end alone, the moment would be lost, and what rings would lock to
    /// whole samples. So the capacitor `charges` gets the mean of its current over the sample, into its first node. The trapezoidal rule would halve that and
    /// bring the other half a sample late, so it is given twice, and forgotten after it. `Steps` solves it.
    ///
    /// What the bases take pulls at their own voltage at once: that is no mean, but a `pair` of its own with those flows. `ohms`: how many volts it pulls down for
    /// each ampere that the pair divides. They say how the voltage gets from one sample to the next: slowly while the pair turns over, and quickly before and after.
    pub fn switched(&mut self, plus: Node, minus: Node, charges: usize, ohms: f64, amperes: f64, volts: f64) -> Which {
        let (a, b, _) = self.capacitors[charges];
        let which = self.bend(Curve::Mean(volts, ohms), (plus, minus), vec![(b, a, 1.0)], amperes);
        self.bends[which].charges = Some(charges);
        which
    }
    /// An exponential whose current flows somewhere else than between the nodes that control it: a transistor that never saturates, as its collector's current
    /// and its base's, or one in a circuit that is only the difference of two sides.
    pub fn junction(&mut self, plus: Node, minus: Node, flows: &[(Node, Node, f64)], amperes: f64, volts: f64) -> Which {
        self.bend(Curve::Diode(volts), (plus, minus), flows.to_vec(), amperes)
    }
    /// The channel of a p-channel field-effect transistor, without its gate's diodes. `amperes`: with gate and source together; `shut`: the gate's volts above
    /// the source at which nothing flows. Source and drain may change places.
    pub fn p_channel(&mut self, gate: Node, drain: Node, source: Node, amperes: f64, shut: f64) -> [Which; 2] {
        [(source, drain), (drain, source)].map(|(a, b)| self.bend(Curve::Square(shut), (a, gate), vec![(a, b, 1.0)], amperes / (shut * shut)))
    }
    /// The same for an n-channel one, which shuts with its gate that far below the source.
    pub fn n_channel(&mut self, gate: Node, drain: Node, source: Node, amperes: f64, shut: f64) -> [Which; 2] {
        [(source, drain), (drain, source)].map(|(a, b)| self.bend(Curve::Square(shut), (gate, a), vec![(b, a, 1.0)], amperes / (shut * shut)))
    }
    /// The same for a p-channel one that opens softly round `shut`, as a junction does, instead of at once: for a compressor, which holds it there. `amperes`: for each
    /// volt squared.
    pub fn soft_p_channel(&mut self, gate: Node, drain: Node, source: Node, amperes: f64, shut: f64) -> [Which; 2] {
        [(source, drain), (drain, source)].map(|(a, b)| self.bend(Curve::Valve(2.0 * 0.02585, shut, 2.0), (a, gate), vec![(a, b, 1.0)], amperes))
    }
    /// The same for an n-channel one.
    pub fn soft_n_channel(&mut self, gate: Node, drain: Node, source: Node, amperes: f64, shut: f64) -> [Which; 2] {
        [(source, drain), (drain, source)].map(|(a, b)| self.bend(Curve::Valve(2.0 * 0.02585, shut, 2.0), (gate, a), vec![(b, a, 1.0)], amperes))
    }
    /// Holds its anode no more than `volts` below its cathode: what it passes there is `amperes`. The other way round it passes nothing here.
    pub fn zener(&mut self, cathode: Node, anode: Node, volts: f64, amperes: f64) -> Which {
        self.bend(Curve::Limit(volts), (cathode, anode), vec![(cathode, anode, 1.0)], amperes)
    }
    /// Lets a node go only so many volts either way, where `amperes`, the most that anything drives it with, are held: where an amplifier's output runs out of supply.
    pub fn limited(&mut self, node: Node, volts: f64, amperes: f64) -> [Which; 2] {
        [(node, GROUND), (GROUND, node)].map(|(a, b)| self.bend(Curve::Limit(volts), (a, b), vec![(a, b, 1.0)], amperes))
    }
    /// The same for a node that stops at other volts below than above, both from ground, as a chip's output on a single supply does. `supply`: a node, and how
    /// many volts it is held at.
    pub fn limited_between(&mut self, node: Node, low: f64, high: f64, supply: (Node, f64), amperes: f64) -> [Which; 2] {
        [((node, GROUND), high), ((supply.0, node), supply.1 - low)].map(|((a, b), volts)| {
            let flow = if a == node { (node, GROUND, 1.0) } else { (GROUND, node, 1.0) };
            self.bend(Curve::Limit(volts), (a, b), vec![flow], amperes)
        })
    }
    /// Farads inside an `op_amp`.
    pub const INSIDE: f64 = 30e-12;
    /// An op-amp that isn't ideal: it amplifies up to `hertz`, moves by no more than `slew` volts a second, and stops at `rail` volts either way. Inside, a
    /// pair of transistors charges a capacitor. Gives that pair: its size is `slew` times `Self::INSIDE`, and both speeds go with it.
    pub fn op_amp(&mut self, plus: Node, minus: Node, out: Node, hertz: f64, slew: f64, rail: f64) -> Which {
        let inside = self.node();
        self.capacitor(inside, GROUND, Self::INSIDE);
        let pair = self.pair(plus, minus, &[(GROUND, inside, 1.0)], slew * Self::INSIDE, slew / (std::f64::consts::TAU * hertz));
        self.limited(inside, rail, slew * Self::INSIDE);
        self.amplifier(inside, out, out);
        pair
    }
    /// `amperes`: its saturation current. `volts`: for each factor e.
    pub fn diode(&mut self, anode: Node, cathode: Node, amperes: f64, volts: f64) -> Which {
        self.known.push(("diode", vec![anode, cathode], format!("is={amperes:.7e} n={:.7}", volts / 0.02585)));
        self.bend(Curve::Diode(volts), (anode, cathode), vec![(anode, cathode, 1.0)], amperes)
    }
    /// An NPN transistor as a whole, for one that shuts or is pulled down as far as it goes (Ebers and Moll's equations). `amperes`: its saturation
    /// current; `gain`: collector for base current, and `reverse` the same with the transistor the wrong way round. Its two junctions are two parts.
    pub fn npn(&mut self, base: Node, collector: Node, emitter: Node, amperes: f64, gain: f64, reverse: f64) -> [Which; 2] {
        const VT: f64 = 0.02585;
        self.known.push(("npn", vec![collector, base, emitter], format!("is={amperes:.7e} bf={gain}")));
        [
            self.bend(Curve::Diode(VT), (base, emitter), vec![(collector, emitter, 1.0), (base, emitter, 1.0 / gain)], amperes),
            self.bend(Curve::Diode(VT), (base, collector), vec![(emitter, collector, 1.0), (base, collector, 1.0 / reverse)], amperes),
        ]
    }
    /// The same for one whose collector never falls below its base, as with a follower's at the supply: one part instead of two.
    pub fn npn_follower(&mut self, base: Node, collector: Node, emitter: Node, amperes: f64, gain: f64) -> Which {
        self.known.push(("npn", vec![collector, base, emitter], format!("is={amperes:.7e} bf={gain}")));
        self.bend(Curve::Diode(0.02585), (base, emitter), vec![(collector, emitter, 1.0), (base, emitter, 1.0 / gain)], amperes)
    }
    /// The same for a PNP transistor, whose currents and voltages all go the other way.
    pub fn pnp(&mut self, base: Node, collector: Node, emitter: Node, amperes: f64, gain: f64, reverse: f64) -> [Which; 2] {
        const VT: f64 = 0.02585;
        self.known.push(("pnp", vec![collector, base, emitter], format!("is={amperes:.7e} bf={gain}")));
        [
            self.bend(Curve::Diode(VT), (emitter, base), vec![(emitter, collector, 1.0), (emitter, base, 1.0 / gain)], amperes),
            self.bend(Curve::Diode(VT), (collector, base), vec![(collector, emitter, 1.0), (collector, base, 1.0 / reverse)], amperes),
        ]
    }
    /// A resistor that moves while it sounds: its size is in siemens.
    pub fn swept(&mut self, a: Node, b: Node, ohms: f64) -> Which {
        self.bend(Curve::Swept, (a, b), vec![(a, b, 1.0)], 1.0 / ohms)
    }
    /// Between which sizes a part moves, for the search for quick code and the test of that code, which try it at both. A moving resistor of which nothing is said may go
    /// from 1e-12 to 10 siemens, and not every circuit has an order of divisors that is sound all over that. The other parts have to stay as they are drawn, if nothing is said.
    pub fn goes(&mut self, which: Which, [a, b]: [f64; 2]) {
        assert!(a > 0.0 && b > 0.0);
        self.bends[which].ends = Some([a.min(b), a.max(b)]);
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

/// What the parts that don't bend make of the rest: every node's voltage for a unit of each capacitor's state, of each bending part's current and of each
/// input, in this order.
pub(crate) struct Linear {
    volts: Vec<Vec<f64>>,
    flows: Vec<Vec<f64>>,
    drives: Vec<(Vec<(Node, f64)>, Option<Node>)>,
    /// Of each capacitor: what it conducts.
    pub rate: Vec<f64>,
}
impl Linear {
    /// None if some node's voltage isn't determined.
    pub fn new(c: &Circuit, inputs: &[In], sample_rate: f64) -> Option<Self> {
        let n = c.nodes;
        let mut y = vec![vec![0.0f64; n]; n];
        let mut add = |a: Node, b: Node, g: f64| if a != GROUND && b != GROUND { y[a][b] += g };
        let rate = c.rates(sample_rate);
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
        let z = invert(y)?;
        // each unit that drives the circuit: currents into nodes, or the voltage of a source
        let mut drives: Vec<(Vec<(Node, f64)>, Option<Node>)> = Vec::new();
        for &(a, b, _) in &c.capacitors { drives.push((vec![(a, 1.0), (b, -1.0)], None)) }
        for b in &c.bends { drives.push((b.flows.iter().flat_map(|&(from, to, x)| [(from, -x), (to, x)]).collect(), None)) }
        for i in inputs {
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
        Some(Self { volts, flows, drives, rate })
    }
    #[inline]
    pub fn between(&self, d: usize, a: Node, b: Node) -> f64 {
        (if a == GROUND { 0.0 } else { self.volts[d][a] }) - if b == GROUND { 0.0 } else { self.volts[d][b] }
    }
    fn delivered(&self, d: usize, source: Node) -> f64 {
        let into: f64 = self.drives[d].0.iter().filter(|(b, _)| *b == source).map(|(_, x)| x).sum();
        self.flows[source].iter().zip(&self.volts[d]).map(|(g, v)| g * v).sum::<f64>() - into
    }
}

/// Solves m * x = r for the columns of `r`, and for `one`. Gives the determinant's sign, or 0 if it can't.
#[inline]
fn solve<const B: usize, const N: usize>(m: &mut [[f64; B]; B], one: &mut [f64; B], r: &mut [[f64; N]; B]) -> f64 {
    let mut sign = 1.0f64;
    for i in 0..B {
        let mut best = i;
        for k in i + 1..B { if m[k][i].abs() > m[best][i].abs() { best = k } }
        if !(m[best][i].abs() > 1e-30) { return 0.0 }
        // most are fine as they stand, and swapping costs more than all the rest
        if m[i][i].abs() < 0.1 * m[best][i].abs() {
            m.swap(i, best);
            r.swap(i, best);
            one.swap(i, best);
            sign = -sign;
        }
        if m[i][i] < 0.0 { sign = -sign }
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
    sign
}

/// The same without `r`, and for three parts by determinants: one division instead of six that wait for each other.
#[inline]
fn solve_quick<const B: usize>(m: &mut [[f64; B]; B], one: &mut [f64; B]) -> f64 {
    if B != 3 { return solve(m, one, &mut [[]; B]) }
    let ([a, b, c], [d, e, f], [g, h, i]) = ([m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]], [m[2][0], m[2][1], m[2][2]]);
    let (x, y, z) = (one[0], one[1], one[2]);
    let (p, q, r) = (e * i - f * h, f * g - d * i, d * h - e * g);
    let whole = a * p + b * q + c * r;
    if !(whole.abs() > 1e-30) { return 0.0 }
    let per = 1.0 / whole;
    one[0] = (x * p + y * (c * h - b * i) + z * (b * f - c * e)) * per;
    one[1] = (x * q + y * (a * i - c * g) + z * (c * d - a * f)) * per;
    one[2] = (x * r + y * (b * g - a * h) + z * (a * e - b * d)) * per;
    whole.signum()
}

/// The same for a matrix whose size isn't known before: `m` by rows, and the `w` columns of `x`, by rows too, become the answers.
pub(crate) fn solve_slices(m: &mut [f64], x: &mut [f64], n: usize, w: usize) -> f64 {
    let mut sign = 1.0f64;
    for i in 0..n {
        let best = (i..n).fold(i, |b, k| if m[k * n + i].abs() > m[b * n + i].abs() { k } else { b });
        if !(m[best * n + i].abs() > 1e-30) { return 0.0 }
        if best != i {
            for j in i..n { m.swap(i * n + j, best * n + j) }
            for j in 0..w { x.swap(i * w + j, best * w + j) }
            sign = -sign;
        }
        if m[i * n + i] < 0.0 { sign = -sign }
        for k in i + 1..n {
            let f = m[k * n + i] / m[i * n + i];
            if f == 0.0 { continue }
            for j in i + 1..n { m[k * n + j] -= f * m[i * n + j] }
            for j in 0..w { x[k * w + j] -= f * x[i * w + j] }
        }
    }
    for i in (0..n).rev() {
        for k in i + 1..n { for j in 0..w { x[i * w + j] -= m[i * n + k] * x[k * w + j] } }
        for j in 0..w { x[i * w + j] /= m[i * n + i] }
    }
    sign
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
    /// The capacitors' charges when nothing has happened yet: see `begins_here`.
    first: [f64; S],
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
    hold: Hold,
    /// The determinant's sign, and what it is while every part but the moving resistors is flat. An answer lasts where they are the same.
    sign: f64,
    flat: f64,
    moved: bool,
    breath: Breath,
    /// Samples in a row that were silent.
    pub(crate) silent: usize,
    /// Samples that didn't settle.
    pub missed: usize,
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
        assert!(c.capacitors.len() == S && c.bends.len() == B, "{} capacitors and {} bending parts", c.capacitors.len(), c.bends.len());
        assert!(c.bends.iter().all(|b| b.charges.is_none()), "only `Steps` has `switched` pairs");
        assert!((0..c.capacitors.len()).all(|i| !c.is_damped(i)), "only `Steps` has `damped` capacitors");
        let inputs: Vec<In> = outside.iter().chain(&linked).copied().collect();
        let z = Linear::new(c, &inputs, sample_rate).expect("a node of the circuit goes nowhere");
        let between = |d, a, b| z.between(d, a, b);
        let rate = &z.rate;
        let states = Rows::new(|r, d| {
            let ((a, b, _), steps) = (c.capacitors[r], c.steps(r));
            steps * rate[r] * between(d, a, b) - if r == d { steps - 1.0 } else { 0.0 }
        });
        let parts = Rows::new(|r, d| between(d, c.bends[r].across.0, c.bends[r].across.1));
        let outs = Rows::new(|r, d| match outputs[r] {
            Out::Volts(a, b) => between(d, a, b),
            Out::Amps(s) => {
                assert!(c.sources.contains(&s), "only a source delivers a current");
                z.delivered(d, s)
            }
        });
        Self {
            states, parts, outs,
            curves: std::array::from_fn(|i| c.bends[i].curve),
            sizes: std::array::from_fn(|i| c.bends[i].size),
            s: [0.0; S], first: [0.0; S], x: [0.0; E], v: [0.0; B], slope: [0.0; B], rest: [0.0; B], solved: [0.0; B], alone: [0.0; B], before: [0.0; B], straight: c.bends.iter().all(|b| matches!(b.curve, Curve::Swept)), known: false, round: 0, hold: Hold::default(), sign: 1.0, flat: 1.0, moved: true, breath: Breath::default(), silent: 0, missed: 0, linked: [0.0; L],
            open: [0.0; B], open_outs: [0.0; O], for_link: [[0.0; L]; B], told: [0.0; O], per: [[0.0; L]; O],
        }
    }
    /// As new, but for the parts' sizes, the count of what was missed and the charges of `begins_here`.
    pub fn settle(&mut self) {
        (self.s, self.x, self.linked) = (self.first, [0.0; E], [0.0; L]);
        for v in [&mut self.v, &mut self.slope, &mut self.rest, &mut self.solved, &mut self.alone, &mut self.before, &mut self.open] { *v = [0.0; B] }
        (self.open_outs, self.told, self.per, self.for_link) = ([0.0; O], [0.0; O], [[0.0; L]; O], [[0.0; L]; B]);
        (self.known, self.round, self.hold, self.sign, self.flat, self.moved) = (false, 0, Hold::default(), 1.0, 1.0, true);
        (self.breath, self.silent) = (Breath::default(), 0);
    }
    /// The parts' equations with all flat but the moving resistors.
    fn resistors(&self) -> [[f64; B]; B] {
        std::array::from_fn(|i| std::array::from_fn(|j| {
            (i == j) as u8 as f64 - if matches!(self.curves[j], Curve::Swept) { self.parts.b[i][j] * self.sizes[j] } else { 0.0 }
        }))
    }
    /// A part's amperes, or its siemens if it is `swept`.
    #[inline]
    pub fn size(&mut self, which: Which, size: f64) {
        self.moved |= self.sizes[which] != size && matches!(self.curves[which], Curve::Swept);
        self.sizes[which] = size;
    }
    #[inline]
    pub fn input(&mut self, i: usize, x: f64) {
        self.x[i] = x;
    }
    /// Charges the capacitor that was added as the `i`th: `x` is twice its farads by the sample rate by the volts across it, once if it is
    /// `emptied`.
    pub fn charge(&mut self, i: usize, x: f64) {
        self.s[i] = x;
    }
    /// The capacitors' charges now are those to `settle` to, for a circuit whose supply charges them.
    pub fn begins_here(&mut self) {
        self.first = self.s;
    }
    /// Takes over from `other`, the same circuit with some resistors changed: the capacitors keep their charge, and the solver starts from its answer.
    pub fn take_over(&mut self, other: &Self) {
        (self.s, self.v, self.solved, self.before) = (other.s, other.v, other.solved, other.before);
    }
    /// What came out in the last sample, with what is linked.
    #[inline]
    pub fn output(&self, i: usize) -> f64 {
        self.told[i] + dot(&self.per[i], &self.linked)
    }
    /// The sample as `tell` and `hear` would solve it, if it is one of nearly all that need no holding back; otherwise nothing has changed.
    /// Most of the time goes here, so it leaves out what only links and held parts need, and works out no output before all is settled. Gives the rounds.
    #[inline]
    fn quick(&mut self) -> Option<usize> {
        // what is left when many samples in a row are hard goes to the thorough way
        if self.straight || self.breath.rounds() == PATIENT || !self.x.iter().all(|x| x.is_finite()) { return None }
        let (curves, sizes, near) = (self.curves, self.sizes, self.curves.map(|c| c.near()));
        let mut v = self.v;
        for round in 1..=PATIENT {
            let (mut slope, mut rest) = ([0.0; B], [0.0; B]);
            for i in 0..B {
                let (amps, steep) = curves[i].at(v[i]);
                slope[i] = sizes[i] * steep;
                rest[i] = sizes[i] * amps - slope[i] * v[i];
            }
            let (mut m, mut open) = ([[0.0; B]; B], [0.0; B]);
            for i in 0..B {
                for j in 0..B { m[i][j] = (i == j) as u8 as f64 - self.parts.b[i][j] * slope[j] }
                open[i] = self.open[i] + dot(&self.parts.b[i], &rest);
            }
            let sign = solve_quick(&mut m, &mut open);
            if sign == 0.0 { return None }
            // not so when one is no number
            if (0..B).all(|i| (open[i] - v[i]).abs() <= near[i]) {
                if !(sign * self.flat > 0.0) { return None }
                (self.solved, self.slope, self.rest) = (open, slope, rest);
                let amps: [f64; B] = std::array::from_fn(|i| rest[i] + slope[i] * open[i]);
                for o in 0..O { self.told[o] = self.open_outs[o] + dot(&self.outs.b[o], &amps) }
                return Some(round);
            }
            for i in 0..B { v[i] = curves[i].step(v[i], open[i], round) }
        }
        None
    }
    /// One sample of a module that nothing is linked to.
    #[inline]
    pub fn process(&mut self, x: [f64; E]) -> [f64; O] {
        const { assert!(L == 0) }
        self.x = x;
        self.begin();
        if let Some(rounds) = self.quick() { self.end(); self.breath.spent(rounds); return self.told }
        for round in 1..=self.breath.rounds() {
            if !self.tell() { break }
            if self.hear(&[]) { self.end(); self.breath.spent(round); return self.told }
        }
        self.breath.spent(self.breath.rounds());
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
/// Rounds that a sample may take. One that is hard gets `ROUNDS`, but all together they get no more than about 16 each, or it would take longer than
/// there is time. The up to `PATIENT` that a hard one first takes the short way come on top.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Breath(usize);
impl Default for Breath {
    fn default() -> Self {
        Self(4 * ROUNDS)
    }
}
impl Breath {
    #[inline]
    pub fn rounds(self) -> usize {
        if self.0 >= ROUNDS { ROUNDS } else { PATIENT }
    }
    #[inline]
    pub fn spent(&mut self, rounds: usize) {
        self.0 = (self.0 + 16).saturating_sub(rounds).min(4 * ROUNDS);
    }
}
/// Rounds before the parts are held back: see `Hold`.
pub(crate) const PATIENT: usize = 12;
/// Samples in a row without an answer before the capacitors are as at first. They keep their charge until then, so with a steady input every sample is the
/// same question again.
pub(crate) const STUCK: usize = 256;
/// Where parts feed themselves, the straight lines can point the wrong way for ever. After `PATIENT` rounds each starts again from where it was a sample
/// ago, and is held there by as much as the others push it, so that it moves as the real one would, towards an answer that lasts. That is slow,
/// so it is held less and less, for as long as the determinant is positive: past 0, the lines point away from such an answer.
#[derive(Clone, Copy, Default)]
pub(crate) struct Hold(f64, usize);
impl Hold {
    pub fn all() -> Self {
        Self(1.0, 0)
    }
    /// After a round in which nothing moved although it is held. True if that goes on: it stands on the top between two answers, off which a real circuit's
    /// noise would push it. `nudge` does.
    pub fn stuck(&mut self) -> bool {
        self.1 += 1;
        self.1 % 4 == 0
    }
    /// For the part `i`, in its own volts.
    pub fn nudge(i: usize) -> f64 {
        0.1 + 0.037 * i as f64
    }
    /// The share of what the others push.
    #[inline]
    pub fn share(self) -> f64 {
        self.0
    }
    /// After the determinant was not positive; false if it can't be held more.
    pub fn more(&mut self) -> bool {
        let more = self.0 < 1.0;
        self.0 = (4.0 * self.0).clamp(1.0 / 16.0, 1.0);
        more
    }
    pub fn less(&mut self) {
        self.0 = if self.0 > 0.1 { self.0 / 4.0 } else { 0.0 };
    }
}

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
    /// It didn't settle: it is silent for this sample and its capacitors keep their charge, or are empty if that is no number or it has been silent for `STUCK`.
    fn give_up(&mut self);
    fn reset(&mut self);
    /// Outputs and linked inputs.
    fn ends(&self) -> (usize, usize);
}

impl<const S: usize, const B: usize, const E: usize, const L: usize, const O: usize> Side for Module<S, B, E, L, O> {
    #[inline]
    fn begin(&mut self) {
        (self.known, self.round, self.hold) = (false, 0, Hold::default());
        if self.moved { self.moved = false; self.flat = solve(&mut self.resistors(), &mut [0.0; B], &mut [[]; B]) }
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
        let mut open;
        loop {
            let mut m = [[0.0; B]; B];
            open = [0.0; B];
            for i in 0..B {
                for j in 0..B { m[i][j] = (i == j) as u8 as f64 - self.parts.b[i][j] * self.slope[j] }
                open[i] = self.open[i] + dot(&self.parts.b[i], &self.rest);
            }
            if self.hold.share() > 0.0 {
                // what the others push when the moving resistors have done their part; those are straight, so they aren't held
                let (mut a, mut k) = (self.resistors(), self.parts.b);
                if solve(&mut a, &mut [0.0; B], &mut k) == 0.0 { return false }
                for i in (0..B).filter(|i| !matches!(self.curves[*i], Curve::Swept)) {
                    let hold = self.hold.share() * (0..B).filter(|j| !matches!(self.curves[*j], Curve::Swept)).map(|j| (k[i][j] * self.slope[j]).abs()).sum::<f64>();
                    m[i][i] += hold;
                    open[i] += hold * self.v[i];
                }
            }
            self.for_link = self.parts.l;
            let sign = solve(&mut m, &mut open, &mut self.for_link);
            if self.round >= PATIENT && !(sign * self.flat > 0.0) && self.hold.more() { continue }
            if sign == 0.0 { return false }
            self.sign = sign;
            break;
        }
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
        // a part would notice what is no number, but there may be none
        let mut content = self.hold.share() == 0.0 && self.linked.iter().chain(&self.x).all(|x| x.is_finite());
        for i in 0..B {
            self.solved[i] = self.alone[i] + dot(&self.for_link[i], &self.linked);
            // also when it is no number
            if !((self.solved[i] - self.v[i]).abs() <= self.curves[i].near()) { content = false }
        }
        // an answer that doesn't last is none, but with links that isn't for one module to say
        let lasts = L > 0 || self.sign * self.flat > 0.0;
        if content && lasts { return true }
        let still = self.hold.share() > 0.0 && (0..B).all(|i| (self.solved[i] - self.v[i]).abs() <= self.curves[i].near());
        if self.round == PATIENT || content && self.round < PATIENT {
            self.round = PATIENT;
            (self.v, self.hold) = (self.before, Hold::all());
        } else {
            for i in 0..B { self.v[i] = self.curves[i].step(self.v[i], self.solved[i], self.round) }
            if still && self.hold.stuck() { for i in 0..B { self.v[i] += Hold::nudge(i) * self.curves[i].volts() } }
            self.hold.less();
        }
        false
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
        self.silent = 0;
    }
    fn give_up(&mut self) {
        (self.v, self.told, self.linked) = ([0.0; B], [0.0; O], [0.0; L]);
        self.silent += 1;
        self.missed += 1;
        if self.silent >= STUCK || !self.s.iter().all(|s| s.is_finite()) { self.reset() }
    }
    fn reset(&mut self) {
        (self.s, self.v, self.before) = (self.first, [0.0; B], [0.0; B]);
        (self.told, self.linked) = ([0.0; O], [0.0; L]);
        self.silent = 0;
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
    breath: Breath,
}

impl<const N: usize> Links<N> {
    pub fn new(mut links: [Link; N], modules: &[&dyn Side]) -> Self {
        links.sort_by_key(|l| l.to);
        let inputs: Vec<(usize, usize)> = modules.iter().enumerate().flat_map(|(m, x)| (0..x.ends().1).map(move |i| (m, i))).collect();
        assert!(links.iter().map(|l| l.to).eq(inputs.iter().copied()), "every linked input has one link");
        assert!(links.iter().all(|l| l.from.0 < modules.len() && l.from.1 < modules[l.from.0].ends().0), "a link comes from an output");
        let mut first: Vec<usize> = vec![0];
        for m in modules { first.push(first.last().unwrap() + m.ends().1) }
        Self { links, first, rounds: 0, missed: 0, breath: Breath::default() }
    }
    /// One sample. Set the modules' inputs before; false if it didn't settle, and then all are silent for this sample.
    #[inline]
    pub fn run(&mut self, modules: &mut [&mut dyn Side]) -> bool {
        for m in modules.iter_mut() { m.begin() }
        for round in 1..=self.breath.rounds() {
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
            if solve(&mut a, &mut x, &mut [[]; N]) == 0.0 { break }
            let mut content = true;
            for (i, m) in modules.iter_mut().enumerate() { content &= m.hear(&x[self.first[i]..self.first[i + 1]]) }
            if content {
                for m in modules.iter_mut() { m.end() }
                self.breath.spent(round);
                return true;
            }
        }
        for m in modules.iter_mut() { m.give_up() }
        self.missed += 1;
        self.breath.spent(self.breath.rounds());
        false
    }
}

#[cfg(test)]
mod tests;
