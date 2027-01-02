//! The passive half of a studio equalizer of 1961, with the transformers at both its ends. Its parts are in `circuits/eqpu61/network.txt`.
//!
//! Nothing in it bends but the two transformers' iron, which takes its current one sample late: that current is small, and no quicker than the lowest notes. So a sample is one matrix, which is
//! made anew only when a knob moves. What a switch chooses are capacitors and coils; they glide to their new size, which a real switch doesn't, and so it makes no click.
use crate::iron::Iron;
use crate::parts::Parts;

/// The switches' steps, as they are called in the list.
pub const LOWS: [&str; 4] = ["20", "30", "60", "100"];
pub const HIGHS: [&str; 7] = ["3", "4", "5", "8", "10", "12", "16"];
pub const CUTS: [&str; 3] = ["5", "10", "20"];

/// Nodes: behind the first transformer, its wiper and so on, all seen from the second one's first coil.
const TOP: usize = 1;
const LINE: usize = 0;
const WIPER: usize = 2;
const PASSED: usize = 3;
const CUT: usize = 4;
const LOW: usize = 5;
const BEHIND: usize = 6;
const OUT: usize = 7;
const CORE: usize = 8;
const GRID: usize = 9;
const NODES: usize = 10;
const GROUND: usize = NODES;

/// What remembers: two coils of iron, the treble's coil and its capacitor, and five more capacitors.
const STATES: usize = 9;
/// The states, the source's volts, and what both irons take.
const WIDE: usize = 12;
/// What a sample gives besides the next states: volts from grid to grid, and both irons' flux.
const ROWS: usize = 12;

/// Where the knobs stand, each as a share of its ohms: and the sizes of what the switches choose.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Place {
    pub low_boost: f64,
    pub low_cut: f64,
    pub high_boost: f64,
    pub high_cut: f64,
    pub width: f64,
    pub chosen: Chosen,
}
/// Farads and henries.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Chosen {
    pub low: f64,
    pub low_cut: f64,
    pub high: f64,
    pub coil: f64,
    pub high_cut: f64,
}
impl Chosen {
    fn all(self) -> [f64; 5] { [self.low, self.low_cut, self.high, self.coil, self.high_cut] }
    fn from([low, low_cut, high, coil, high_cut]: [f64; 5]) -> Self { Self { low, low_cut, high, coil, high_cut } }
    /// A part of the way, by ratios; and exactly there in the end.
    pub fn towards(self, to: Self, share: f64) -> Self {
        let (a, b) = (self.all(), to.all());
        Self::from(std::array::from_fn(|i| { let next = a[i] * (b[i] / a[i]).powf(share); if (next / b[i] - 1.0).abs() < 1e-4 { b[i] } else { next } }))
    }
}

/// The list's numbers.
#[derive(Clone)]
pub struct Values {
    lows: [[f64; 2]; 4],
    highs: [[f64; 2]; 7],
    cuts: [f64; 3],
    pots: [f64; 5],
    load: f64,
    damps: f64,
    behind: f64,
    back: f64,
    first: [f64; 3],
    second: [f64; 4],
    fulls: [f64; 2],
    zobel: [f64; 2],
}
impl Values {
    pub fn read() -> Self {
        let list = Parts::read(include_str!("../../../../circuits/eqpu61/network.txt"));
        let number = |name: &str| list.take(name).number();
        let pot = |name: &str, taper: &str| { let p = list.take(name); assert!(p.taper() == taper, "{name}"); p.number() };
        // a contact that only says which step a part belongs to
        let with = |name: &str, says: &str| assert!(list.take(name).value == says, "{name}");
        let (low, cut) = (number("CB100"), number("CA100"));
        let lows = LOWS.map(|hz| if hz == "100" { [low, cut] } else {
            for s in ["SB", "SA"] { with(&format!("{s}{hz}"), &format!("LOW={hz}")) }
            [low + number(&format!("CB{hz}")), cut + number(&format!("CA{hz}"))]
        });
        let highs = HIGHS.map(|khz| { with(&format!("S{khz}"), &format!("HIGH={khz}")); [number(&format!("C{khz}")), number(&format!("L{khz}"))] });
        let least = number("C20K");
        let cuts = CUTS.map(|khz| if khz == "20" { least } else { with(&format!("S{khz}K"), &format!("SEL={khz}")); least + number(&format!("C{khz}K")) });
        let pots = [pot("LOW-BOOST", "A"), pot("LOW-ATTEN", "A"), pot("HIGH-BOOST", "B"), pot("HIGH-ATTEN", "B"), pot("BAND-WIDTH", "B")];
        let (t1, t2) = (list.take("T1"), list.take("T2"));
        assert!(t1.of_type("turns") == 1.0);
        let it = Self {
            lows, highs, cuts, pots, load: number("R1"), damps: number("R2"), behind: number("R3"), back: number("R4"),
            first: [t1.of_type("henries"), t1.of_type("first"), t1.of_type("second")],
            second: [t2.of_type("henries"), t2.of_type("first"), t2.of_type("second"), t2.of_type("turns")],
            fulls: [t1.of_type("full"), t2.of_type("full")],
            zobel: [number("C1"), number("R5")],
        };
        list.spent();
        it
    }
    pub fn chosen(&self, low: usize, high: usize, cut: usize) -> Chosen {
        let ([low, low_cut], [high, coil]) = (self.lows[low], self.highs[high]);
        Chosen { low, low_cut, high, coil, high_cut: self.cuts[cut] }
    }
    /// The ohms behind which the grids stand, for what they draw when they are driven too far.
    pub fn before_grids(&self) -> f64 {
        let [_, first, second, turns] = self.second;
        second + turns * turns * first
    }
}

/// What the line's other end has: volts behind 600 ohms.
pub const SOURCE: f64 = 600.0;
/// The coil's wire, about the middle of the 14 to 34 ohms that a winder measured on originals.
const WIRE: f64 = 24.0;
/// What the first valve's grids have to ground and to their plates, 60 times over, from grid to grid: 1.6 and 1.7 pF by the sheet, and no wiring.
const GRIDS: f64 = 0.5 * (1.6e-12 + 61.0 * 1.7e-12);
/// A pot's end, for the solver.
const LEAST: f64 = 1e-2;

/// One channel's memory.
#[derive(Clone)]
pub struct Path {
    states: [f64; STATES],
    irons: [Iron; 2],
    takes: [f64; 2],
}
impl Path {
    pub fn new(v: &Values) -> Self {
        Self { states: [0.0; STATES], irons: [Iron::new(v.first[0], v.fulls[0], 0.0), Iron::new(v.second[0], v.fulls[1], 0.0)], takes: [0.0; 2] }
    }
    /// To where the other side's is now.
    pub fn follow(&mut self, other: &Self) {
        (self.states, self.takes) = (other.states, other.takes);
        for (i, o) in self.irons.iter_mut().zip(&other.irons) { i.follow(o) }
    }
    /// Only the first transformer's iron, or the second's.
    #[cfg(test)]
    pub fn with_only(mut self, which: usize) -> Self { self.irons[1 - which] = Iron::new(1e12, 1e12, 0.0); self }
    #[cfg(test)]
    pub fn without_iron(mut self) -> Self { self.irons = [0, 1].map(|_| Iron::new(1e12, 1e12, 0.0)); self }
    pub fn clear(&mut self) {
        (self.states, self.takes) = ([0.0; STATES], [0.0; 2]);
        self.irons.iter_mut().for_each(Iron::clear);
    }
}

/// The matrix for where the knobs stand, which both channels share.
pub struct Network {
    values: Values,
    rate: f64,
    columns: [[f64; ROWS]; WIDE],
    /// What the coil's capacitor, the bass's two and the treble cut's conduct in a sample.
    conducts: [f64; 4],
}
/// A branch that remembers: from, to, its ohms, and for a capacitor and a coil in it what they conduct in a sample and which state is theirs.
struct Branch { a: usize, b: usize, ohms: f64, c: Option<(f64, usize)>, l: Option<(f64, usize)> }
impl Branch {
    /// All of it as siemens, and each state's share in its current.
    fn siemens(&self) -> f64 { 1.0 / (self.ohms + self.c.map_or(0.0, |c| 1.0 / c.0) + self.l.map_or(0.0, |l| 1.0 / l.0)) }
}
impl Network {
    pub fn new(values: Values, rate: f64) -> Self {
        Self { values, rate, columns: [[0.0; ROWS]; WIDE], conducts: [0.0; 4] }
    }
    pub fn values(&self) -> &Values { &self.values }
    fn branches(&self, p: &Place) -> [Branch; 8] {
        let v = &self.values;
        let farads = |f: f64| 2.0 * f * self.rate;
        let siemens = |h: f64| 1.0 / (2.0 * h * self.rate);
        // the coil and its capacitor meet where they should, which the steps would otherwise put a little lower
        let turn = 0.5 / ((p.chosen.high * p.chosen.coil).sqrt() * self.rate);
        let here = if turn < 1.5 { turn / turn.tan() } else { 0.1 };
        let [zc, zr] = v.zobel;
        // the second transformer's other side, seen from its first
        let k = v.second[3] * v.second[3];
        [
            Branch { a: LINE, b: GROUND, ohms: 0.0, c: None, l: Some((siemens(v.first[0]), 0)) },
            Branch { a: CORE, b: GROUND, ohms: 0.0, c: None, l: Some((siemens(v.second[0]), 1)) },
            Branch { a: WIPER, b: PASSED, ohms: WIRE + v.pots[4] * p.width, c: Some((farads(p.chosen.high * here), 2)), l: Some((siemens(p.chosen.coil * here), 3)) },
            Branch { a: CUT, b: LOW, ohms: v.damps, c: Some((farads(p.chosen.high_cut), 4)), l: None },
            Branch { a: LOW, b: GROUND, ohms: 0.0, c: Some((farads(p.chosen.low), 5)), l: None },
            Branch { a: PASSED, b: OUT, ohms: 0.0, c: Some((farads(p.chosen.low_cut), 6)), l: None },
            Branch { a: GRID, b: GROUND, ohms: zr / k, c: Some((farads(zc * k), 7)), l: None },
            Branch { a: GRID, b: GROUND, ohms: 0.0, c: Some((farads(GRIDS * k), 8)), l: None },
        ]
    }
    /// The knobs are here now. `paths`: whose capacitors change their size under them, and keep their volts.
    pub fn set(&mut self, p: &Place, paths: &mut [Path]) {
        let v = &self.values;
        let branches = self.branches(p);
        let mut m = [[0.0f64; NODES + 1]; NODES + 1];
        let mut add = |a: usize, b: usize, g: f64| { m[a][a] += g; m[b][b] += g; m[a][b] -= g; m[b][a] -= g };
        let pot = |ohms: f64, share: f64| [1.0 / (ohms * (1.0 - share) + LEAST), 1.0 / (ohms * share + LEAST)];
        let source = 1.0 / (SOURCE + v.first[1]);
        add(LINE, GROUND, source);
        add(LINE, TOP, 1.0 / v.first[2]);
        add(TOP, GROUND, 1.0 / v.load);
        let [above, below] = pot(v.pots[2], p.high_boost);
        add(TOP, WIPER, above);
        add(WIPER, PASSED, below);
        let [above, below] = pot(v.pots[3], p.high_cut);
        add(PASSED, CUT, above);
        add(CUT, LOW, below);
        add(LOW, GROUND, 1.0 / (v.pots[0] * p.low_boost + LEAST));
        add(PASSED, BEHIND, 1.0 / (v.pots[1] * p.low_cut + LEAST));
        add(BEHIND, OUT, 1.0 / v.behind);
        add(OUT, LOW, 1.0 / v.back);
        add(OUT, CORE, 1.0 / v.second[1]);
        let turns = v.second[3];
        add(CORE, GRID, turns * turns / v.second[2]);
        for b in &branches { add(b.a, b.b, b.siemens()) }
        let inverse = inverted(&m);
        // what each state and each input does by itself
        for (d, column) in self.columns.iter_mut().enumerate() {
            let state = |i: usize| (i == d) as u8 as f64;
            // what a branch drives by itself: a capacitor's state pulls its current back, a coil's pushes it on
            let drives = |b: &Branch| b.siemens() * (b.l.map_or(0.0, |(g, i)| state(i) / g) - b.c.map_or(0.0, |(g, i)| state(i) / g));
            let mut amps = [0.0; NODES + 1];
            for b in &branches { let i = drives(b); amps[b.a] -= i; amps[b.b] += i }
            amps[LINE] += source * state(STATES) - state(STATES + 1);
            amps[CORE] -= state(STATES + 2);
            let volts: [f64; NODES + 1] = std::array::from_fn(|n| if n == GROUND { 0.0 } else { (0..NODES).map(|j| inverse[n][j] * amps[j]).sum() });
            *column = [0.0; ROWS];
            for b in &branches {
                let i = b.siemens() * (volts[b.a] - volts[b.b]) + drives(b);
                if let Some((_, s)) = b.c { column[s] = 2.0 * i + state(s) }
                if let Some((_, s)) = b.l { column[s] = 2.0 * i - state(s) }
                if b.a == LINE { column[STATES + 1] = i * v.first[0] }
                if b.a == CORE { column[STATES + 2] = i * v.second[0] }
            }
            column[STATES] = turns * volts[GRID];
        }
        let now = [2, 4, 5, 6].map(|i| branches[if i == 2 { 2 } else { i - 1 }].c.unwrap().0);
        for ((i, now), was) in [2, 4, 5, 6].into_iter().zip(now).zip(self.conducts) { if was > 0.0 { for p in paths.iter_mut() { p.states[i] *= now / was } } }
        self.conducts = now;
    }
    /// One sample: the source's volts in, and the volts from grid to grid.
    #[inline]
    pub fn process(&self, path: &mut Path, volts: f64) -> f64 {
        let mut x = [0.0; WIDE];
        x[..STATES].copy_from_slice(&path.states);
        x[STATES] = volts;
        x[STATES + 1..].copy_from_slice(&path.takes);
        let mut y = [0.0; ROWS];
        for (c, x) in self.columns.as_chunks::<4>().0.iter().zip(x.as_chunks::<4>().0) {
            for r in 0..ROWS { y[r] += c[0][r] * x[0] + c[1][r] * x[1] + c[2][r] * x[2] + c[3][r] * x[3] }
        }
        path.states.copy_from_slice(&y[..STATES]);
        path.takes = [path.irons[0].process(y[STATES + 1]), path.irons[1].process(y[STATES + 2])];
        y[STATES]
    }
}
/// The first `NODES` rows and columns, by Gauss and Jordan. Every node has siemens of its own, so none of them fails.
fn inverted(m: &[[f64; NODES + 1]; NODES + 1]) -> [[f64; NODES]; NODES] {
    let mut a: [[f64; NODES]; NODES] = std::array::from_fn(|i| std::array::from_fn(|j| m[i][j]));
    let mut b: [[f64; NODES]; NODES] = std::array::from_fn(|i| std::array::from_fn(|j| (i == j) as u8 as f64));
    for i in 0..NODES {
        let by = 1.0 / a[i][i];
        for j in 0..NODES { a[i][j] *= by; b[i][j] *= by }
        let (row, one) = (a[i], b[i]);
        for k in 0..NODES { if k != i { let x = a[k][i]; for j in 0..NODES { a[k][j] -= x * row[j]; b[k][j] -= x * one[j] } } }
    }
    b
}
