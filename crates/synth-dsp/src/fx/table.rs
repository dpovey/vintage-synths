//! One voltage by another, for circuits that remember nothing while a sound goes through them: solved for when a plug-in starts, and looked up for every sample.
use crate::{
    circuit::{Circuit, GROUND, Node},
    solver::{In, Out},
    steps::Steps,
};

/// At places equally far apart, and between them by the cubic through four neighbours.
#[derive(Clone)]
pub(super) struct Table { pub(super) values: Vec<f64>, pub(super) from: f64, pub(super) per: f64 }
/// Where a walk along a circuit's input begins, where the circuit rests, and where it ends; and how many steps that makes.
pub(super) type Way = ([f64; 3], usize);
impl Table {
    pub(super) fn of([from, _, to]: [f64; 3], steps: usize, f: impl FnMut(f64) -> f64) -> Self {
        let per = steps as f64 / (to - from);
        Self { values: (0..=steps).map(|i| from + i as f64 / per).map(f).collect(), from, per }
    }
    /// What a circuit gives at its outputs while input `which` goes from its rest up and then down, so fast that the capacitors stand still. `inputs`: with their volts at rest.
    /// `opens`: amperes, as `Steps::opens_at` has them.
    pub(super) fn walk<const O: usize>(c: &Circuit, inputs: &[(Node, f64)], outputs: [Node; O], which: usize, (way, steps): Way, opens: f64) -> [Self; O] {
        let [from, middle, to] = way;
        let (nodes, given): (Vec<In>, Vec<f64>) = inputs.iter().map(|i| (In::Volts(i.0), i.1)).unzip();
        let mut board = Steps::<1>::at_rest(None, c, &nodes, &outputs.map(|o| Out::Volts(o, GROUND)), 1e8, &given).expect("every node has a way through fixed parts");
        board.opens_at(opens);
        let mut values = [(); O].map(|_| vec![0.0; steps + 1]);
        let per = steps as f64 / (to - from);
        let first = ((middle - from) * per).round() as usize;
        let mut at = |i: usize, board: &mut Steps<1>| {
            board.input(which, 0, from + i as f64 / per);
            board.process();
            debug_assert!(board.missed == 0);
            for (o, v) in values.iter_mut().enumerate() { v[i] = board.output(o)[0] }
        };
        for i in first..=steps { at(i, &mut board) }
        board.reset();
        for i in (0..first).rev() { at(i, &mut board) }
        values.map(|values| Self { values, from, per })
    }
    /// Another curve behind this one.
    pub(super) fn then(mut self, f: impl Fn(f64) -> f64) -> Self {
        for v in &mut self.values { *v = f(*v) }
        self
    }
    #[inline]
    pub(super) fn at(&self, volts: f64) -> f64 {
        let last = self.values.len() - 1;
        let x = ((volts - self.from) * self.per).clamp(0.0, last as f64);
        let i = (x as usize).clamp(1, last - 2);
        let x = x - i as f64;
        let [a, b, c, d] = *self.values[i - 1..].first_chunk::<4>().unwrap();
        b + x * ((c - b) + (x - 1.0) * ((a - 2.0 * b + c) / 2.0 + (x + 1.0) / 6.0 * (d - 3.0 * c + 3.0 * b - a)))
    }
}
/// Where `f`, which rises, goes through 0 between two volts.
pub(super) fn zero(mut low: f64, mut high: f64, f: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..60 { let x = 0.5 * (low + high); if f(x) < 0.0 { low = x } else { high = x } }
    0.5 * (low + high)
}

/// Diodes that lead to one node, each from volts of its own, where that node's own current is `siemens` times its volts less `rest`. Diodes to one node are as one
/// from the logarithm of their sum, and what goes through that one, y siemens VT, is where y + ln y = z.
#[derive(Clone)]
pub(super) struct Meet { y: Table, amperes: f64, volts: f64, siemens: f64, offset: f64 }
impl Meet {
    /// The diodes' saturation current, and the volts that make theirs e times larger.
    pub(super) fn new((amperes, volts): (f64, f64)) -> Self {
        // from where next to nothing flows to more volts than there are
        const TO: f64 = 600.0;
        Self { y: Table::of([-16.0, 0.0, TO], 6160, |z| zero(-20.0, 7.0, |w| w + w.exp() - z).exp()), amperes, volts, siemens: 0.0, offset: 0.0 }
    }
    /// The current through all of them together, the node's volts, and each one's share.
    #[inline]
    pub(super) fn at<const N: usize>(&mut self, from: [f64; N], siemens: f64, rest: f64) -> (f64, f64, [f64; N]) {
        let vt = self.volts;
        if siemens != self.siemens { (self.siemens, self.offset) = (siemens, vt * (self.amperes / (siemens * vt)).ln()) }
        let most = from.iter().fold(f64::MIN, |m, x| m.max(*x));
        let shares = from.map(|x| if x == most { 1.0 } else if most - x < 20.0 * vt { ((x - most) / vt).exp() } else { 0.0 });
        let sum: f64 = shares.iter().sum();
        let more = if sum > 1.0 { vt * sum.ln() } else { 0.0 };
        let back = N as f64 * self.amperes;
        let amps = siemens * vt * self.y.at((most + more + self.offset - (rest - back) / siemens) / vt) - back;
        (amps, (amps + rest) / siemens, shares.map(|s| s / sum))
    }
}
