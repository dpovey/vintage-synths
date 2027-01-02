//! A linear circuit from its parts list: resistors, capacitors, ideal op-amps and transistors at a fixed operating point, driven by
//! currents and voltages.
//! For a network whose stages load each other, where separate filters would be wrong. `Circuit` is the drawing; `build`
//! turns it into a small state-space filter with one state for each capacitor (trapezoidal rule, but for those that are `emptied`).
//!
//! A part that is not linear can join in from outside. Make its current an input; `outputs` without that current then gives the voltage
//! the part sees and `through` the resistance it sees it through, from which the part works out its current for `advance`.
//! For several such parts at once there is `solver`.

/// A node by number; `GROUND` is not one of the circuit's own.
pub type Node = usize;
pub const GROUND: Node = usize::MAX;
/// What a `damped` capacitor conducts, in farads by the sample rate.
const TWO_STEP: f64 = 1.5;

#[derive(Clone, Default, Debug)]
pub struct Circuit {
    pub(crate) nodes: usize,
    pub(crate) resistors: Vec<(Node, Node, f64)>,
    pub(crate) capacitors: Vec<(Node, Node, f64)>,
    /// See `emptied` and `damped`, and `steps` for the number.
    emptied: Vec<(Node, Node, f64)>,
    /// Base, collector, emitter and transconductance.
    pub(crate) transistors: Vec<(Node, Node, Node, f64)>,
    /// What is not linear, for `solver`; `build` knows nothing of them.
    pub(crate) bends: Vec<crate::solver::Bend>,
    /// Its two inputs and its output.
    pub(crate) amplifiers: Vec<(Node, Node, Node)>,
    pub(crate) sources: Vec<Node>,
    /// Its two nodes, its henries, and the capacitor that stands for it: see `inductor`.
    pub(crate) inductors: Vec<(Node, Node, f64, usize)>,
    /// The kind, the nodes and the model of each diode and transistor, for a netlist.
    pub(crate) known: Vec<(&'static str, Vec<Node>, String)>,
    taps: Vec<(&'static str, Node)>,
}

impl Circuit {
    pub fn node(&mut self) -> Node {
        self.nodes += 1;
        self.nodes - 1
    }
    pub fn resistor(&mut self, a: Node, b: Node, ohms: f64) {
        self.resistors.push((a, b, 1.0 / ohms));
    }
    /// How many there are so far, which is the number the next one gets.
    pub fn capacitors(&self) -> usize {
        self.capacitors.len()
    }
    /// The nodes of capacitor `i`.
    pub fn ends(&self, i: usize) -> (Node, Node) {
        (self.capacitors[i].0, self.capacitors[i].1)
    }
    pub fn capacitor(&mut self, a: Node, b: Node, farads: f64) {
        self.capacitors.push((a, b, farads));
    }
    /// A coil, without its wire's resistance: put that in series. A capacitor of its own stands for it, whose voltage is the coil's current in milliamperes, so
    /// it counts as one, and `capacitors` tells which. It doesn't saturate. As in any circuit, a coil straight across a source or another coil has no
    /// steady state.
    pub fn inductor(&mut self, a: Node, b: Node, henries: f64) {
        const GM: f64 = 1e-3;
        let inside = self.node();
        self.inductors.push((a, b, henries, self.capacitors.len()));
        self.capacitor(inside, GROUND, henries * GM * GM);
        // the voltage across it charges the capacitor, and the capacitor's voltage draws the current
        for (node, gm) in [(a, GM), (b, -GM)] {
            self.transistors.push((node, inside, GROUND, -gm));
            self.transistors.push((inside, node, GROUND, gm));
        }
    }
    /// Says that something changes the charge between these two nodes within a sample, as a transistor does that shorts it. The trapezoidal rule, which is
    /// right for all else, then swings from sample to sample, and a transistor there amplifies the swing until the sound is another one. So the capacitors
    /// between them step by one that only follows (backward Euler).
    pub fn emptied(&mut self, a: Node, b: Node) {
        self.emptied.push((a, b, 1.0));
    }
    /// For a transistor that shorts a capacitor in some samples and lets it go in others, while something rings through that capacitor: where `emptied` would damp what rings, and the trapezoidal
    /// rule makes the last digit of a number as large as the sound. The capacitors between these two nodes go by their last two voltages (the two-step rule, BDF2), which doesn't swing either. At a
    /// twentieth of the sample rate it damps some twenty times less. Only `Steps` can do it.
    pub fn damped(&mut self, a: Node, b: Node) {
        self.emptied.push((a, b, TWO_STEP));
    }
    /// The same for every capacitor: to let a circuit come to rest in few long steps.
    pub fn all_emptied(&mut self) {
        self.emptied = self.capacitors.iter().map(|c| (c.0, c.1, 1.0)).collect();
    }
    /// How capacitor `i` steps. With `k` for this, it conducts `g`, `k` times its farads by the sample rate, and after a sample at `v` volts its state is
    /// `k g v` less `k - 1` times what it was. 2 is the trapezoidal rule, 1 backward Euler, and `TWO_STEP` needs more: `Steps::play`.
    pub(crate) fn steps(&self, i: usize) -> f64 {
        let (a, b, _) = self.capacitors[i];
        self.emptied.iter().find(|e| (e.0, e.1) == (a, b) || (e.0, e.1) == (b, a)).map_or(2.0, |e| e.2)
    }
    /// Whether capacitor `i` is `damped`.
    pub(crate) fn is_damped(&self, i: usize) -> bool { self.steps(i) == TWO_STEP }
    pub(crate) fn rates(&self, sample_rate: f64) -> Vec<f64> {
        self.capacitors.iter().enumerate().map(|(i, c)| self.steps(i) * c.2 * sample_rate).collect()
    }
    /// Small-signal, at this collector current in amperes and current gain. PNP and NPN are alike.
    pub fn transistor(&mut self, base: Node, collector: Node, emitter: Node, amperes: f64, gain: f64) {
        let gm = amperes / 0.026;
        self.resistor(base, emitter, gain / gm);
        self.transistors.push((base, collector, emitter, gm));
    }

    /// An ideal op-amp. It needs feedback from `out` to `minus`; the two may be the same node, which makes it a buffer.
    pub fn amplifier(&mut self, plus: Node, minus: Node, out: Node) {
        self.amplifiers.push((plus, minus, out));
    }
    /// An op-amp that is only as fast as `hertz`, its gain times its bandwidth. Gives the node inside, which `limited` can stop where its supply ends.
    pub fn slow_amplifier(&mut self, plus: Node, minus: Node, out: Node, hertz: f64) -> Node {
        const FARADS: f64 = 1e-9;
        let (inside, gm) = (self.node(), std::f64::consts::TAU * hertz * FARADS);
        self.capacitor(inside, GROUND, FARADS);
        for (node, gm) in [(plus, -gm), (minus, gm)] { if node != GROUND { self.transistors.push((node, inside, GROUND, gm)) } }
        self.amplifier(inside, out, out);
        inside
    }
    /// A node held at a voltage. As one of the `inputs` it takes volts instead of amperes; otherwise it is at 0.
    pub fn source(&mut self) -> Node {
        let n = self.node();
        self.sources.push(n);
        n
    }

    /// Gives a node a name, to find it by when blocks have made it (`schematic`).
    pub fn tap(&mut self, id: &'static str, n: Node) {
        self.taps.push((id, n));
    }
    pub fn tapped(&self, id: &str) -> Node {
        self.taps.iter().find(|t| t.0 == id).unwrap_or_else(|| panic!("no node is called {id}")).1
    }

    /// `N` currents flow into the nodes `inputs`; the results are the voltages at `outputs`.
    pub fn build<const N: usize, const M: usize>(&self, inputs: [Node; N], outputs: [Node; M], sample_rate: f64) -> Filter<N, M> {
        assert!(self.bends.is_empty(), "what bends needs a solver::Module");
        assert!((0..self.capacitors.len()).all(|i| !self.is_damped(i)), "only `Steps` has `damped` capacitors");
        let n = self.nodes;
        let mut y = vec![vec![0.0f64; n]; n];
        let mut add = |a: Node, b: Node, g: f64| if a != GROUND && b != GROUND { y[a][b] += g };
        let rate = self.rates(sample_rate);
        let pairs = self.capacitors.iter().zip(&rate).map(|(c, g)| (c.0, c.1, *g));
        for (a, b, g) in self.resistors.iter().copied().chain(pairs) {
            add(a, a, g);
            add(b, b, g);
            add(a, b, -g);
            add(b, a, -g);
        }
        for &(b, c, e, gm) in &self.transistors {
            add(c, b, gm);
            add(c, e, -gm);
            add(e, b, -gm);
            add(e, e, gm);
        }
        // what holds a node takes up any current that flows there, so the node's row says instead where it is held
        let mut held = vec![false; n];
        for (out, to) in self.sources.iter().map(|s| (*s, [(*s, 1.0), (GROUND, 0.0)])).chain(self.amplifiers.iter().map(|(p, m, o)| (*o, [(*p, 1.0), (*m, -1.0)]))) {
            held[out] = true;
            y[out].fill(0.0);
            for (node, x) in to { if node != GROUND { y[out][node] += x } }
        }
        let z = invert(y).expect("a node of the circuit goes nowhere");
        let at = |a: Node, b: Node| if a == GROUND || b == GROUND || held[b] { 0.0 } else { z[a][b] };
        let drive = |a: Node, b: Node| if a == GROUND || b == GROUND { 0.0 } else { z[a][b] };
        // the voltage across capacitor i (or at an output) for a current into node b
        let across = |i: usize, b: Node| at(self.capacitors[i].0, b) - at(self.capacitors[i].1, b);
        let caps = self.capacitors.len();
        let states = caps.next_multiple_of(4).max(4);
        let mut f = Filter { a: vec![0.0; states * states], b: vec![[0.0; N]; states], c: vec![[0.0; M]; states], d: [[0.0; N]; M], s: vec![0.0; states], next: vec![0.0; states] };
        for i in 0..caps {
            let steps = self.steps(i);
            let g = steps * rate[i];
            for (j, c) in self.capacitors.iter().enumerate() {
                // by column, so that the sum runs over the states next to each other
                f.a[j * states + i] = (g * (across(i, c.0) - across(i, c.1)) - if i == j { steps - 1.0 } else { 0.0 }) as f32;
            }
            for (k, u) in inputs.iter().enumerate() { f.b[i][k] = (g * (drive(self.capacitors[i].0, *u) - drive(self.capacitors[i].1, *u))) as f32 }
            let c = &self.capacitors[i];
            for (m, o) in outputs.iter().enumerate() { f.c[i][m] = (at(*o, c.0) - at(*o, c.1)) as f32 }
        }
        for (m, o) in outputs.iter().enumerate() {
            for (k, u) in inputs.iter().enumerate() { f.d[m][k] = drive(*o, *u) as f32 }
        }
        f
    }
}

pub(crate) fn invert(mut m: Vec<Vec<f64>>) -> Option<Vec<Vec<f64>>> {
    let n = m.len();
    for (i, row) in m.iter_mut().enumerate() { row.extend((0..n).map(|j| (i == j) as u8 as f64)) }
    for i in 0..n {
        let best = (i..n).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs())).unwrap();
        m.swap(i, best);
        let p = m[i][i];
        if !(p.abs() > 1e-15) { return None }
        m[i].iter_mut().for_each(|x| *x /= p);
        let row = m[i].clone();
        for (k, r) in m.iter_mut().enumerate().filter(|(k, _)| *k != i) {
            debug_assert!(k != i);
            let f = r[i];
            if f != 0.0 { r.iter_mut().zip(&row).for_each(|(x, y)| *x -= f * y) }
        }
    }
    Some(m.into_iter().map(|r| r[n..].to_vec()).collect())
}

pub struct Filter<const N: usize, const M: usize> {
    a: Vec<f32>,
    b: Vec<[f32; N]>,
    c: Vec<[f32; M]>,
    d: [[f32; N]; M],
    s: Vec<f32>,
    next: Vec<f32>,
}

impl<const N: usize, const M: usize> Clone for Filter<N, M> {
    fn clone(&self) -> Self {
        Self { a: self.a.clone(), b: self.b.clone(), c: self.c.clone(), d: self.d, s: self.s.clone(), next: self.next.clone() }
    }
    /// Without a new allocation from a filter of the same circuit.
    fn clone_from(&mut self, other: &Self) {
        self.a.clone_from(&other.a);
        self.b.clone_from(&other.b);
        self.c.clone_from(&other.c);
        self.d = other.d;
        self.s.clone_from(&other.s);
    }
}

impl<const N: usize, const M: usize> Filter<N, M> {
    #[inline]
    pub fn process(&mut self, x: [f32; N]) -> [f32; M] {
        let y = self.outputs(x);
        self.advance(x);
        y
    }
    /// The first half of `process`.
    #[inline]
    pub fn outputs(&self, x: [f32; N]) -> [f32; M] {
        let mut y = std::array::from_fn(|m| (0..N).map(|k| self.d[m][k] * x[k]).sum::<f32>());
        for (s, c) in self.s.iter().zip(&self.c) {
            for (y, c) in y.iter_mut().zip(c) { *y += s * c }
        }
        y
    }
    /// The second half of `process`.
    #[inline]
    pub fn advance(&mut self, x: [f32; N]) {
        for (n, b) in self.next.iter_mut().zip(&self.b) { *n = b.iter().zip(&x).map(|(b, x)| b * x).sum() }
        for (s, col) in self.s.iter().zip(self.a.chunks_exact(self.s.len())) {
            for (n, a) in self.next.iter_mut().zip(col) { *n += a * s }
        }
        std::mem::swap(&mut self.s, &mut self.next);
    }
    /// What input `k` adds to output `m` at once: a resistance, if one is a current and the other a voltage.
    pub fn through(&self, m: usize, k: usize) -> f32 {
        self.d[m][k]
    }
    /// Takes over from `other`, the same circuit with some resistors changed: the capacitors keep their charge.
    pub fn take_over(&mut self, other: &Self) {
        self.s.copy_from_slice(&other.s);
    }
    pub fn reset(&mut self) {
        self.s.fill(0.0);
    }
    /// Charges the capacitor that was added as the `i`th: `x` is twice its farads by the sample rate by the volts across it, once if it is
    /// `emptied`.
    pub fn charge(&mut self, i: usize, x: f32) {
        self.s[i] = x;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gain(f: &mut Filter<1, 1>, hz: f32, sr: f32) -> f32 {
        f.reset();
        let (mut a, mut b) = (0.0f64, 0.0f64);
        let n = sr as usize;
        for i in 0..2 * n {
            let w = std::f64::consts::TAU * hz as f64 * i as f64 / sr as f64;
            let y = f.process([w.sin() as f32])[0] as f64;
            if i >= n { (a, b) = (a + y * w.sin(), b + y * w.cos()) }
        }
        (a.hypot(b) * 2.0 / n as f64) as f32
    }

    #[test]
    fn what_is_emptied_only_follows() {
        let mut c = Circuit::default();
        let (a, b) = (c.node(), c.node());
        c.resistor(a, GROUND, 1e3);
        c.capacitor(a, GROUND, 10e-9);
        c.emptied(a, GROUND);
        // one from there to elsewhere, and another node's, are as they were
        c.capacitor(a, b, 1e-9);
        c.resistor(b, GROUND, 1e6);
        assert_eq!([c.steps(0), c.steps(1)], [1.0, 2.0]);
        let mut c = Circuit { capacitors: vec![(a, GROUND, 10e-9)], ..c };
        c.resistors.truncate(1);
        c.resistor(b, GROUND, 1.0);
        let mut f = c.build([a], [a], 48000.0);
        // backward Euler: what flows in is what the resistor and the change take
        let (g, mut v) = (10e-9 * 48000.0, 0.0);
        for i in 0..50 {
            let x = if i < 20 { 1e-3 } else { 0.0 };
            v = (x + g * v) / (g + 1e-3);
            let [y] = f.process([x as f32]);
            assert!((y as f64 - v).abs() < 1e-6, "{y} for {v}");
        }
    }

    #[test]
    fn stages_load_each_other() {
        // a current into 10k beside 10n, then 10k into another 10n
        let mut c = Circuit::default();
        let (a, b) = (c.node(), c.node());
        c.resistor(a, GROUND, 10e3);
        c.capacitor(a, GROUND, 10e-9);
        c.resistor(a, b, 10e3);
        c.capacitor(b, GROUND, 10e-9);
        let mut f = c.build([a], [b], 96000.0);
        for hz in [50.0f32, 700.0, 3000.0] {
            // H = R / (1 + 3sT + (sT)^2)
            let x = std::f32::consts::TAU * hz * 1e-4;
            let want = 1e4 / (1.0 - x * x).hypot(3.0 * x);
            let got = gain(&mut f, hz, 96000.0);
            assert!((got / want - 1.0).abs() < 0.01, "{hz}: {got} {want}");
        }
    }

    /// A coil and a capacitor with a resistor, between two nodes that both move: where it turns and how sharp it is, by the textbook. And its direct current.
    #[test]
    fn a_coil_rings_with_a_capacitor() {
        let (l, farads, wire, load) = (0.5, 10e-9, 15.0, 33e3);
        let mut c = Circuit::default();
        let (input, a, mid, b) = (c.source(), c.node(), c.node(), c.node());
        c.resistor(input, a, load);
        c.inductor(a, mid, l);
        c.resistor(mid, b, wire);
        c.capacitor(a, b, farads);
        c.resistor(b, GROUND, load);
        let mut f = c.build([input], [a, b], 192_000.0);
        let w0 = 1.0 / (l * farads).sqrt();
        for hz in [100.0, 1000.0, w0 / std::f64::consts::TAU, 3500.0] {
            let w = std::f64::consts::TAU * hz;
            // coil with its wire beside the capacitor
            let (re, im) = (1.0 - w * w * l * farads, w * wire * farads);
            let (x, y) = ((wire * re + w * l * im) / (re * re + im * im), (w * l * re - wire * im) / (re * re + im * im));
            let want = x.hypot(y) / (2.0 * load + x).hypot(y);
            f.reset();
            let (mut p, mut q) = (0.0f64, 0.0f64);
            for i in 0..384_000 {
                let (s, k) = (w * i as f64 / 192_000.0).sin_cos();
                let [u, v] = f.process([s as f32]);
                if i >= 192_000 { (p, q) = (p + (u - v) as f64 * s, q + (u - v) as f64 * k) }
            }
            let got = p.hypot(q) / 96_000.0;
            println!("{hz:.0} Hz: {got:.5}, by the textbook {want:.5}");
            assert!((got / want - 1.0).abs() < 0.01);
        }
        let [u, v] = (0..400_000).fold([0.0; 2], |_, _| f.process([1.0]));
        assert!(((u - v) as f64 / (wire / (2.0 * load + wire)) - 1.0).abs() < 0.01);
    }

    #[test]
    fn a_transistor_amplifies() {
        let mut c = Circuit::default();
        let (b, k, e) = (c.node(), c.node(), c.node());
        c.resistor(b, GROUND, 1e3);
        c.resistor(k, GROUND, 4.7e3);
        c.resistor(e, GROUND, 470.0);
        c.capacitor(k, GROUND, 1e-12);
        c.transistor(b, k, e, 1e-3, 350.0);
        // about 1 k in, times 4.7 k over 470 + 26 ohm
        let got = gain(&mut c.build([b], [k], 96000.0), 1000.0, 96000.0);
        assert!((got / 9400.0 - 1.0).abs() < 0.05, "{got}");
    }

    #[test]
    fn an_op_amp_rings_with_a_bridged_t_around_it() {
        // two capacitors in series with a resistor from their middle to ground, and a resistor across both
        let (c1, r, leg) = (15e-9, 1e6, 20e3);
        let mut c = Circuit::default();
        let (input, minus, mid, out) = (c.source(), c.node(), c.node(), c.node());
        c.amplifier(input, minus, out);
        c.resistor(minus, out, r);
        c.capacitor(minus, mid, c1);
        c.capacitor(mid, out, c1);
        c.resistor(mid, GROUND, leg);
        let mut f = c.build([input], [out], 96000.0);
        let hz = (1.0 / (std::f64::consts::TAU * (r * leg).sqrt() * c1)) as f32;
        // at its own pitch it is 1 + r / (2 leg) times louder
        let got = gain(&mut f, hz, 96000.0);
        assert!((got / 26.0 - 1.0).abs() < 0.01, "{got}");
        assert!((gain(&mut f, 1.0, 96000.0) - 1.0).abs() < 0.01);
    }

    #[test]
    fn a_current_from_outside_sees_the_circuit_as_one_resistor() {
        // 10 V through 30k, with 15k to ground there: 3.33 V behind 10k
        let mut c = Circuit::default();
        let (v, x) = (c.source(), c.node());
        c.resistor(v, x, 30e3);
        c.resistor(x, GROUND, 15e3);
        c.capacitor(x, GROUND, 1e-15);
        let f = c.build([v, x], [x], 48000.0);
        assert!((f.outputs([10.0, 0.0])[0] - 10.0 / 3.0).abs() < 1e-3);
        assert!((f.through(0, 1) - 10e3).abs() < 10.0);
        // a buffer passes on the voltage and not the load
        let (o, load) = (c.node(), c.node());
        c.amplifier(x, o, o);
        c.resistor(o, load, 1e3);
        c.resistor(load, GROUND, 1e3);
        assert!((c.build([v], [load], 48000.0).outputs([10.0])[0] - 10.0 / 6.0).abs() < 1e-3);
    }
}
