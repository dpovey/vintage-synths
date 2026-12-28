//! A linear circuit from its parts list: resistors, capacitors and transistors at a fixed operating point, driven by currents.
//! For a network whose stages load each other, where separate filters would be wrong. `Circuit` is the drawing; `build`
//! turns it into a small state-space filter with one state for each capacitor (trapezoidal rule).

/// A node by number; `GROUND` is not one of the circuit's own.
pub type Node = usize;
pub const GROUND: Node = usize::MAX;

#[derive(Clone, Default)]
pub struct Circuit {
    nodes: usize,
    resistors: Vec<(Node, Node, f64)>,
    capacitors: Vec<(Node, Node, f64)>,
    /// Base, collector, emitter and transconductance.
    transistors: Vec<(Node, Node, Node, f64)>,
}

impl Circuit {
    pub fn node(&mut self) -> Node {
        self.nodes += 1;
        self.nodes - 1
    }
    pub fn resistor(&mut self, a: Node, b: Node, ohms: f64) {
        self.resistors.push((a, b, 1.0 / ohms));
    }
    pub fn capacitor(&mut self, a: Node, b: Node, farads: f64) {
        self.capacitors.push((a, b, farads));
    }
    /// Small-signal, at this collector current in amperes and current gain. PNP and NPN are alike.
    pub fn transistor(&mut self, base: Node, collector: Node, emitter: Node, amperes: f64, gain: f64) {
        let gm = amperes / 0.026;
        self.resistor(base, emitter, gain / gm);
        self.transistors.push((base, collector, emitter, gm));
    }

    /// `N` currents flow into the nodes `inputs`; the results are the voltages at `outputs`.
    pub fn build<const N: usize, const M: usize>(&self, inputs: [Node; N], outputs: [Node; M], sample_rate: f64) -> Filter<N, M> {
        let n = self.nodes;
        let mut y = vec![vec![0.0f64; n]; n];
        let mut add = |a: Node, b: Node, g: f64| if a != GROUND && b != GROUND { y[a][b] += g };
        let rate: Vec<f64> = self.capacitors.iter().map(|c| 2.0 * c.2 * sample_rate).collect();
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
        let z = invert(y);
        let at = |a: Node, b: Node| if a == GROUND || b == GROUND { 0.0 } else { z[a][b] };
        // the voltage across capacitor i (or at an output) for a current into node b
        let across = |i: usize, b: Node| at(self.capacitors[i].0, b) - at(self.capacitors[i].1, b);
        let caps = self.capacitors.len();
        let states = caps.next_multiple_of(4).max(4);
        let mut f = Filter { a: vec![0.0; states * states], b: vec![[0.0; N]; states], c: vec![[0.0; M]; states], d: [[0.0; N]; M], s: vec![0.0; states], next: vec![0.0; states] };
        for i in 0..caps {
            let g = 2.0 * rate[i];
            for (j, c) in self.capacitors.iter().enumerate() {
                // by column, so that the sum runs over the states next to each other
                f.a[j * states + i] = (g * (across(i, c.0) - across(i, c.1)) - (i == j) as u8 as f64) as f32;
            }
            for (k, u) in inputs.iter().enumerate() { f.b[i][k] = (g * across(i, *u)) as f32 }
            let c = &self.capacitors[i];
            for (m, o) in outputs.iter().enumerate() { f.c[i][m] = (at(*o, c.0) - at(*o, c.1)) as f32 }
        }
        for (m, o) in outputs.iter().enumerate() {
            for (k, u) in inputs.iter().enumerate() { f.d[m][k] = at(*o, *u) as f32 }
        }
        f
    }
}

fn invert(mut m: Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let n = m.len();
    for (i, row) in m.iter_mut().enumerate() { row.extend((0..n).map(|j| (i == j) as u8 as f64)) }
    for i in 0..n {
        let best = (i..n).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs())).unwrap();
        m.swap(i, best);
        let p = m[i][i];
        assert!(p.abs() > 1e-15, "a node of the circuit goes nowhere");
        m[i].iter_mut().for_each(|x| *x /= p);
        let row = m[i].clone();
        for (k, r) in m.iter_mut().enumerate().filter(|(k, _)| *k != i) {
            debug_assert!(k != i);
            let f = r[i];
            if f != 0.0 { r.iter_mut().zip(&row).for_each(|(x, y)| *x -= f * y) }
        }
    }
    m.into_iter().map(|r| r[n..].to_vec()).collect()
}

#[derive(Clone)]
pub struct Filter<const N: usize, const M: usize> {
    a: Vec<f32>,
    b: Vec<[f32; N]>,
    c: Vec<[f32; M]>,
    d: [[f32; N]; M],
    s: Vec<f32>,
    next: Vec<f32>,
}

impl<const N: usize, const M: usize> Filter<N, M> {
    #[inline]
    pub fn process(&mut self, x: [f32; N]) -> [f32; M] {
        let mut y = std::array::from_fn(|m| (0..N).map(|k| self.d[m][k] * x[k]).sum::<f32>());
        for (s, c) in self.s.iter().zip(&self.c) {
            for (y, c) in y.iter_mut().zip(c) { *y += s * c }
        }
        for (n, b) in self.next.iter_mut().zip(&self.b) { *n = b.iter().zip(&x).map(|(b, x)| b * x).sum() }
        for (s, col) in self.s.iter().zip(self.a.chunks_exact(self.s.len())) {
            for (n, a) in self.next.iter_mut().zip(col) { *n += a * s }
        }
        std::mem::swap(&mut self.s, &mut self.next);
        y
    }
    /// Takes over from `other`, the same circuit with some resistors changed: the capacitors keep their charge.
    pub fn take_over(&mut self, other: &Self) {
        self.s.copy_from_slice(&other.s);
    }
    pub fn reset(&mut self) {
        self.s.fill(0.0);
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
}
