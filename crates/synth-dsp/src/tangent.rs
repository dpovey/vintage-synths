//! A circuit that plays round one place, worked out from there. For amplifiers with valves, whose parts bend a little all the time and none of which switches.
//!
//! At rest every bending part is a slope. With those the whole circuit is linear, and a sample of it is one matrix, as in `circuit::Filter`. What a part carries more or less than
//! its slope says is a current of its own, which comes from a table and reaches everything else through the same matrix. It depends on the voltage that it changes, so that
//! small system, of only the bending parts, is solved by Newton's method in each sample. This is the same calculation as `Steps` does, to where that stops. `Steps` is the
//! better one for a circuit whose parts switch, or for several voices; this one took less than half the time for each stage of an organ's preamplifier.
//!
//! Everything in it is counted from the rest: an input or an output of 0 is what it was there, so supplies never appear. Nothing allocates after `new`.
use crate::{
    circuit::{Circuit, Node},
    solver::{Bend, Curve, In, Linear, Out, Which, plus, solve_slices},
    steps::Steps,
};

/// At most, for a circuit: parts that bend.
const MOST: usize = 12;
const PLACES: usize = 512;
/// A table goes from so far below where a valve opens to so far above, in its `soft` volts.
const BELOW: f64 = 20.0;
const ABOVE: f64 = 31.2;
/// A round is the last if it moved no part by more than this share of its `soft` volts: what is left is about the square of it.
const NEAR: f64 = 1e-3;
const ROUNDS: usize = 60;
/// From how many places a sample is looked for that wasn't found from the last ones. Of some thirty that were, each had one answer, and
/// at least every fifth place led there. There are rare ones that are harder: one was seen with three answers, and two of 1,750 in noise at 192 kHz needed more places than
/// these. Such a one keeps the currents of the sample before. More places would take longer than a block lasts at that rate.
const TRIES: usize = 50;
/// Where a search begins: at what the parts carry, or at their voltages.
#[derive(Clone, Copy)]
enum Start { Amps([f64; MOST]), Volts([f64; MOST]) }

/// What a part carries beyond its slope at rest.
struct Beyond {
    curve: Curve,
    size: f64,
    /// Where it rests; what it carries there, and its slope.
    rest: f64,
    amps: f64,
    slope: f64,
    /// Where its table starts, from the rest: in volts, and in places of the table. And how many of those there are to a volt.
    low: f64,
    /// Below this it counts as shut, in volts from the rest.
    shut: f64,
    below: f64,
    per: f64,
    near: f64,
    /// The value at each place, and its slope times the distance to the next.
    table: Box<[[f64; 2]]>,
}
impl Beyond {
    fn new(b: &Bend, rest: f64) -> Self {
        let Curve::Valve(soft, early, _) = b.curve else { panic!("only valves have a table") };
        let (amps, slope) = b.curve.at(rest);
        let apart = (BELOW + ABOVE) * soft / PLACES as f64;
        // the rest is one of its places, so that nothing in is nothing out
        let below = ((rest + early + BELOW * soft) / apart).ceil();
        let mut it = Self { curve: b.curve, size: b.size, rest, amps, slope, low: -below * apart, shut: -below * apart, below, per: 1.0 / apart, near: NEAR * soft, table: Box::new([]) };
        it.table = (0..=PLACES).map(|i| { let (y, s) = it.exact(it.low + i as f64 * apart); [y, s * apart] }).collect();
        it
    }
    fn exact(&self, v: f64) -> (f64, f64) {
        let (amps, slope) = self.curve.at(self.rest + v);
        (self.size * (amps - self.amps - self.slope * v), self.size * (slope - self.slope))
    }
    /// The current, and its slope, for a voltage so far from the rest.
    #[inline]
    fn at(&self, v: f64) -> (f64, f64) {
        let x = plus(self.below, v, self.per);
        // shut: a billionth of what it carries when it opens
        if x < 0.0 { return (-self.size * (self.amps + self.slope * v), -self.size * self.slope) }
        let i = x as usize;
        if i >= PLACES { return self.exact(v) }
        let (t, [a, da], [b, db]) = (x - i as f64, self.table[i], self.table[i + 1]);
        let (c, d) = (3.0 * (b - a) - 2.0 * da - db, 2.0 * (a - b) + da + db);
        (a + t * (da + t * (c + t * d)), (da + t * (2.0 * c + 3.0 * t * d)) * self.per)
    }
    /// Whether it carries nothing, neither there nor at rest.
    #[inline]
    fn idle(&self, v: f64) -> bool { self.amps < 1e-8 && v < self.shut }
}

/// `R`: at least as many as its capacitors, its bending parts but for the moving resistors, and its outputs together. `E` inputs that move, and `O` outputs.
pub struct Tangent<const R: usize, const E: usize, const O: usize> {
    /// For each state, each input that moves and each part's current beyond its slope: what the parts' voltages, the outputs and the next states come to, in this order.
    columns: Box<[[f64; R]]>,
    states: [f64; R],
    capacitors: usize,
    parts: Box<[Beyond]>,
    /// What the parts carry beyond their slopes, in the last sample and in the one before.
    beyond: [[f64; MOST]; 2],
    bare: Bare,
    dirty: bool,
    /// Samples that were looked for from other places than the last ones, and those that weren't found.
    pub hard: usize,
    pub missed: usize,
}
/// The circuit with every bending part and every moving resistor taken out: what currents in their places do.
struct Bare {
    /// By rows: the voltage at every part, then the outputs and the next states; for each state, input and part.
    rows: Box<[f64]>,
    wide: usize,
    /// Of each part: its slope at rest or its siemens, and which it is among those that bend.
    slopes: Box<[f64]>,
    places: Box<[Option<usize>]>,
    /// Room to solve in.
    square: Box<[f64]>,
    right: Box<[f64]>,
}

impl<const R: usize, const E: usize, const O: usize> Tangent<R, E, O> {
    /// `given`: the volts and amperes of all inputs at rest. `moving`: which of them `process` takes. None if a node's voltage isn't determined.
    pub fn new(c: &Circuit, inputs: &[In], given: &[f64], moving: [usize; E], outputs: [Out; O], sample_rate: f64) -> Option<Self> {
        assert!(c.bends.iter().all(|b| matches!(b.curve, Curve::Valve(..) | Curve::Swept)), "only valves and moving resistors bend here");
        // where it rests is the solver's business
        let across: Vec<Out> = c.bends.iter().map(|b| Out::Volts(b.across.0, b.across.1)).collect();
        let mut still = Steps::<1>::at_rest(None, c, inputs, &across, sample_rate, given)?;
        still.process();
        let rest: Vec<f64> = (0..c.bends.len()).map(|i| still.output(i)[0]).collect();
        let z = Linear::new(c, &moving.map(|i| inputs[i]), sample_rate)?;
        let (n, all) = (c.capacitors.len(), c.bends.len());
        let wide = n + E + all;
        // `Linear` has the parts before the inputs
        let from = |d: usize| if d < n { d } else if d < n + E { d + all } else { d - E };
        let between = |d: usize, (a, b): (Node, Node)| z.between(from(d), a, b);
        let mut rows = Vec::new();
        for b in &c.bends { rows.extend((0..wide).map(|d| between(d, b.across))) }
        for o in outputs {
            let Out::Volts(a, b) = o else { panic!("only volts come out") };
            rows.extend((0..wide).map(|d| between(d, (a, b))));
        }
        for (i, &(a, b, _)) in c.capacitors.iter().enumerate() {
            assert!(!c.is_damped(i), "only `Steps` has `damped` capacitors");
            let steps = c.steps(i);
            rows.extend((0..wide).map(|d| steps * z.rate[i] * between(d, (a, b)) - if d == i { steps - 1.0 } else { 0.0 }));
        }
        let (mut parts, mut places, mut slopes) = (Vec::new(), Vec::new(), Vec::new());
        for (b, rest) in c.bends.iter().zip(rest) {
            if matches!(b.curve, Curve::Swept) {
                assert!(rest.abs() < 1e-3, "a moving resistor with {rest} V across it would move the rest");
                places.push(None);
                slopes.push(b.size);
            } else {
                places.push(Some(parts.len()));
                parts.push(Beyond::new(b, rest));
                slopes.push(b.size * parts.last().unwrap().slope);
            }
        }
        assert!(parts.len() <= MOST && parts.len() + O + n <= R, "{} parts that bend, {O} outputs and {n} capacitors", parts.len());
        let bare = Bare { rows: rows.into(), wide, slopes: slopes.into(), places: places.into(), square: vec![0.0; all * all].into(), right: vec![0.0; all * wide].into() };
        let mut it = Self { columns: vec![[0.0; R]; n + E + parts.len()].into(), states: [0.0; R], capacitors: n, parts: parts.into(), beyond: [[0.0; MOST]; 2], bare, dirty: true, hard: 0, missed: 0 };
        it.join();
        Some(it)
    }
    /// The siemens of a moving resistor, for what moves: the rest stays where it was with the resistor as it was drawn.
    pub fn size(&mut self, which: Which, size: f64) {
        debug_assert!(self.bare.places[which].is_none());
        self.dirty |= self.bare.slopes[which] != size;
        self.bare.slopes[which] = size;
    }
    /// A part that rests shut counts as shut up to where it carries this many amperes. The next one down the line has to be deaf to a step of that size, and then a grid that
    /// hardly ever carries anything costs nothing until it does.
    pub fn hush(mut self, amps: f64) -> Self {
        for p in &mut self.parts {
            let carries = |v: f64| p.size * p.curve.at(p.rest + v).0;
            if carries(0.0) >= amps { continue }
            p.shut = (0..PLACES).map(|i| p.low + i as f64 / p.per).take_while(|v| carries(*v) < amps).last().unwrap_or(p.low);
        }
        self
    }
    /// Puts the parts back into the circuit, each as its slope.
    fn join(&mut self) {
        self.dirty = false;
        let b = &mut self.bare;
        let (all, wide) = (b.slopes.len(), b.wide);
        for i in 0..all { for j in 0..all { b.square[i * all + j] = (i == j) as u8 as f64 - b.rows[i * wide + wide - all + j] * b.slopes[j] } }
        b.right.copy_from_slice(&b.rows[..all * wide]);
        // every part's voltage, with all of them in place
        solve_slices(&mut b.square, &mut b.right, all, wide);
        let (n, bent) = (self.capacitors, self.parts.len());
        for d in 0..wide {
            let at = if d < n + E { d } else { match b.places[d - n - E] { Some(i) => n + E + i, None => continue } };
            let column = &mut self.columns[at];
            for (i, place) in b.places.iter().enumerate() { if let Some(p) = place { column[*p] = b.right[i * wide + d] } }
            for r in 0..O + n {
                let row = &b.rows[(all + r) * wide..][..wide];
                column[bent + r] = row[d] + (0..all).map(|i| row[wide - all + i] * b.slopes[i] * b.right[i * wide + d]).sum::<f64>();
            }
        }
    }
    /// One sample: how far the moving inputs and the outputs are from where they rest.
    #[inline]
    pub fn process(&mut self, x: [f64; E]) -> [f64; O] {
        if self.dirty { self.join() }
        let (n, bent) = (self.capacitors, self.parts.len());
        let linear = &self.columns[..n + E];
        let mut sums = [0.0f64; R];
        let (fours, rest) = linear[..n].as_chunks::<4>();
        for (c, s) in fours.iter().zip(self.states.as_chunks::<4>().0) {
            for r in 0..R { sums[r] = plus(plus(plus(plus(sums[r], c[0][r], s[0]), c[1][r], s[1]), c[2][r], s[2]), c[3][r], s[3]) }
        }
        for (c, s) in rest.iter().zip(&self.states[n - rest.len()..]) { for r in 0..R { sums[r] = plus(sums[r], c[r], *s) } }
        for (c, x) in linear[n..].iter().zip(x) { for r in 0..R { sums[r] = plus(sums[r], c[r], x) } }

        let amps = self.bend(&sums);
        let (mut on, mut many) = ([0usize; MOST], 0);
        for i in 0..bent { if amps[i] != 0.0 { (on[many], many) = (i, many + 1) } }
        let bends = &self.columns[n + E..][..bent];
        let (fours, rest) = on[..many].as_chunks::<4>();
        for f in fours {
            let (c, a) = (f.map(|i| &bends[i]), f.map(|i| amps[i]));
            for r in 0..R { sums[r] = plus(plus(plus(plus(sums[r], c[0][r], a[0]), c[1][r], a[1]), c[2][r], a[2]), c[3][r], a[3]) }
        }
        for &i in rest { for r in 0..R { sums[r] = plus(sums[r], bends[i][r], amps[i]) } }
        self.states[..n].copy_from_slice(&sums[bent + O..][..n]);
        std::array::from_fn(|i| sums[bent + i])
    }
    /// What each part carries beyond its slope, where the linear circuit alone would have it at the first of `open`.
    #[inline]
    fn bend(&mut self, open: &[f64; R]) -> [f64; MOST] {
        let bent = self.parts.len();
        let to: [f64; MOST] = std::array::from_fn(|i| if i < bent { open[i] } else { 0.0 });
        let [last, older] = self.beyond;
        // it goes on as it went
        if let Some(amps) = self.search(&to, Start::Amps(std::array::from_fn(|i| 2.0 * last[i] - older[i]))) {
            self.beyond = [amps, last];
            return amps;
        }
        let amps = self.insist(&to, last);
        self.beyond = [amps, amps];
        amps
    }
    /// For a sample that jumps so far that Newton's method runs round in circles from there: the same from other places, each voltage somewhere between its rest and where the linear
    /// circuit alone would have it. They come in the same order each time, so that a sound does too.
    #[cold]
    fn insist(&mut self, open: &[f64; MOST], last: [f64; MOST]) -> [f64; MOST] {
        self.hard += 1;
        let mut dice = 1u32;
        for _ in 0..TRIES {
            let from = open.map(|o| { dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); o * dice as f64 / u32::MAX as f64 });
            if let Some(amps) = self.search(open, Start::Volts(from)) { return amps }
        }
        self.missed += 1;
        last
    }
    #[inline]
    fn search(&self, open: &[f64; MOST], from: Start) -> Option<[f64; MOST]> {
        // written out for each number of parts, which takes half the time
        macro_rules! counted { ($($n:literal)*) => { match self.parts.len() { $($n => self.search_of::<$n>(open, from),)* _ => unreachable!("at most {MOST} parts") } } }
        counted!(1 2 3 4 5 6 7 8 9 10 11 12)
    }
    /// By Newton's method.
    #[inline]
    fn search_of<const N: usize>(&self, open: &[f64; MOST], from: Start) -> Option<[f64; MOST]> {
        const { assert!(N <= MOST) };
        let parts: &[Beyond; N] = self.parts.as_ref().try_into().expect("as many as were counted");
        // what each part's current does to every part's voltage
        let beyond: [&[f64; N]; N] = { let c = &self.columns[self.capacitors + E..]; std::array::from_fn(|j| c[j].first_chunk().expect("a row for each part")) };
        let mut v: [f64; N] = std::array::from_fn(|i| open[i]);
        let open = v;
        match from {
            Start::Amps(guess) => for j in 0..N { if guess[j] != 0.0 { for i in 0..N { v[i] += beyond[j][i] * guess[j] } } },
            Start::Volts(at) => v.copy_from_slice(&at[..N]),
        }
        let mut best = f64::INFINITY;
        for round in 0..ROUNDS {
            // those that carry something decide, and the others follow
            let (mut amps, mut slope, mut on) = ([0.0; N], [0.0; N], [false; N]);
            for i in 0..N { if !parts[i].idle(v[i]) { ((amps[i], slope[i]), on[i]) = (parts[i].at(v[i]), true) } }
            // how far each voltage is from what these currents make of it
            let mut off: [f64; N] = std::array::from_fn(|i| open[i] - v[i]);
            for j in 0..N { if on[j] { for i in 0..N { off[i] += beyond[j][i] * amps[j] } } }
            // by columns, and a part that carries nothing has an empty one
            let mut m: [[f64; N]; N] = std::array::from_fn(|j| std::array::from_fn(|i| (i == j) as u8 as f64 - beyond[j][i] * slope[j]));
            let mut go = off;
            if !eliminate(&mut m, &mut go, &on) { break }
            let far = (0..N).filter(|i| !(parts[*i].idle(v[*i]) && parts[*i].idle(v[*i] + go[*i]))).fold(0.0f64, |m, i| m.max(go[i].abs() / parts[i].near));
            if far <= 1.0 {
                return Some(std::array::from_fn(|i| if i < N { amps[i] + slope[i] * go[i] } else { 0.0 }));
            }
            // not a number, or round and round: then shorter steps
            if !far.is_finite() { break }
            let share = if round > 12 && far > 0.5 * best { 0.5 } else { 1.0 };
            best = best.min(far);
            for i in 0..N { v[i] += share * go[i] }
        }
        None
    }
    /// Back to its rest. The moving resistors stay as they are.
    pub fn reset(&mut self) {
        self.states = [0.0; R];
        self.beyond = [[0.0; MOST]; 2];
    }
    /// To where another of the same circuit is now.
    pub fn follow(&mut self, other: &Self) {
        (self.states, self.beyond) = (other.states, other.beyond);
    }
    /// Its capacitors, and its parts that bend.
    pub fn count(&self) -> [usize; 2] { [self.capacitors, self.parts.len()] }
}
/// Solves `m x = x`, with `m` by columns. A column that isn't `on` is that of a part that stands alone, a 1 in its own row. Where the diagonal is small it looks for a better row;
/// false if there is none.
#[inline]
fn eliminate<const N: usize>(m: &mut [[f64; N]; N], x: &mut [f64; N], on: &[bool; N]) -> bool {
    for i in 0..N {
        if !on[i] { continue }
        let best = (i + 1..N).filter(|k| on[*k]).fold(i, |b, k| if m[i][k].abs() > m[i][b].abs() { k } else { b });
        if !(m[i][best].abs() > 1e-30) { return false }
        if best != i { for c in m.iter_mut() { c.swap(i, best) } x.swap(i, best) }
        let d = 1.0 / m[i][i];
        // from every other row at once, those above too: then nothing is left to put in
        let mut by: [f64; N] = m[i].map(|f| f * d);
        by[i] = 0.0;
        for j in i + 1..N { if on[j] { let f = m[j][i]; for k in 0..N { m[j][k] -= by[k] * f } } }
        let f = x[i];
        for k in 0..N { x[k] -= by[k] * f }
        x[i] = f * d;
        for j in i + 1..N { m[j][i] *= d }
    }
    true
}

#[cfg(test)]
#[path = "tangent_tests.rs"]
mod tests;
