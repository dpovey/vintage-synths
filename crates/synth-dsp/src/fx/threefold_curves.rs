//! What in the studio compressor remembers nothing, or only what a large capacitor holds: as curves, which its circuits are solved for when the plug-in starts. They
//! cost a small part of solving those circuits for every sample. The capacitors that lead a sound on end below 1.5 Hz and are left out; what charges by the sound
//! is kept. `notes/comp-ad72.md` says how near that is.
use super::circuit::{self, Board, CURVE_OHMS, DIODE, EXPANDER_REST_V, GAIN, IS, OPENS, PEAK_V, Parts, SPLITTER_REST_V, SUPPLY_V};

const VT: f64 = 0.02585;

/// One voltage by another, at places equally far apart, and between them by the cubic through four neighbours.
pub(super) struct Table { values: Vec<f64>, from: f64, per: f64 }
/// Where a walk along a circuit's input begins, where the circuit rests, and where it ends; and how many steps that makes.
type Way = ([f64; 3], usize);
impl Table {
    pub(super) fn of([from, _, to]: [f64; 3], steps: usize, f: impl FnMut(f64) -> f64) -> Self {
        let per = steps as f64 / (to - from);
        Self { values: (0..=steps).map(|i| from + i as f64 / per).map(f).collect(), from, per }
    }
    /// What a circuit gives at its outputs while input `which` goes from its rest up and then down, so fast that the capacitors stand still.
    pub(super) fn walk<const I: usize, const O: usize>(parts: Parts<I, O, 0>, which: usize, (way, steps): Way) -> [Self; O] {
        let [from, middle, to] = way;
        let mut board: Board<1, 0> = Board::new(parts, None, OPENS, 1e8);
        let mut values = [(); O].map(|_| vec![0.0; steps + 1]);
        let per = steps as f64 / (to - from);
        let first = ((middle - from) * per).round() as usize;
        let mut at = |i: usize, board: &mut Board<1, 0>| {
            board.steps.input(which, 0, from + i as f64 / per);
            board.steps.process();
            debug_assert!(board.steps.missed == 0);
            for (o, v) in values.iter_mut().enumerate() { v[i] = board.steps.output(o)[0] }
        };
        for i in first..=steps { at(i, &mut board) }
        board.steps.reset();
        for i in (0..first).rev() { at(i, &mut board) }
        values.map(|values| Self { values, from, per })
    }
    /// Another curve behind this one.
    fn then(mut self, f: impl Fn(f64) -> f64) -> Self {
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

/// The amplifier behind the cell, from what it would give if it didn't bend.
pub(super) fn amplifier() -> Table {
    let [mut t] = Table::walk(circuit::amplifier_b(), 0, ([-16.0 / GAIN, 0.0, 16.0 / GAIN], 2048));
    (t.from, t.per) = (t.from * GAIN, t.per / GAIN);
    t
}
/// What the line amplifier is to the pot before it.
pub(super) const LINE_OHMS: f64 = 25.55e3;
/// The line amplifier between its bass, which ends at 2 Hz twice. Under its feedback it is flat within 0.01 dB from 20 Hz to 100 kHz, and it has no grid or base that
/// a loud sound could charge.
pub(super) struct Line { curve: Table, pass: f64, held: [[f64; 2]; 2] }
impl Line {
    /// Further than the amplifier before it can go.
    const REACH_V: f64 = 16.0;
    /// Radians a second: 47 uF into 1 k, and 15 uF behind the feedback.
    const BASS: f64 = 14.18;
    pub(super) fn new(sample_rate: f64) -> Self {
        let [curve] = Table::walk(circuit::line(), 0, ([-Self::REACH_V, 0.0, Self::REACH_V], 512));
        Self { curve, pass: 1.0 - (-Self::BASS / sample_rate).exp(), held: [[0.0; 2]; 2] }
    }
    /// What is left of a sound behind a pot of so many ohms, its wiper there.
    pub(super) fn share(ohms: f64, at: f64) -> f64 { at * LINE_OHMS / (LINE_OHMS + ohms * at * (1.0 - at)) }
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        std::array::from_fn(|l| {
            let mut y = volts[l];
            for (i, held) in self.held[l].iter_mut().enumerate() {
                *held += (y - *held) * self.pass;
                y -= *held;
                // one before the curve, one behind it
                if i == 0 { y = self.curve.at(y) }
            }
            y
        })
    }
    pub(super) fn clear(&mut self) { self.held = [[0.0; 2]; 2]; }
}

/// From THRESHOLD's end to what the rectifier gets: a transistor that gives the sound both ways up, an amplifier behind each side, and behind that a capacitor
/// with a diode, which lifts the whole wave above 0 V. The amplifier's follower can push that capacitor but only 4.7 k pulls it, so the diode takes as much as
/// goes through those and no more.
pub(super) struct Clamps {
    amplified: [Table; 2],
    /// What stands behind a capacitor that holds so much while its diode conducts.
    held_up: Table,
    per: f64,
    rest: [f64; 2],
    held: [[f64; 2]; 2],
}
impl Clamps {
    const FARADS: f64 = 8e-6;
    const OHMS: f64 = 33e3;
    const PULLS: f64 = 4.7e3;
    /// What the splitter's base is to THRESHOLD: 330 k and 120 k, and 300 times what its emitter sees.
    pub(super) const INTO: f64 = 82.2e3;
    pub(super) fn new(sample_rate: f64) -> Self {
        let [amplifier] = Table::walk(circuit::compressor_amplifier(), 0, ([-5.0, 0.0, 5.0], 4096));
        let mut which = 0;
        let amplified = Table::walk(circuit::splitter(), 0, ([-4.0, 0.0, 4.0], 2048)).map(|t| { let rest = SPLITTER_REST_V[which]; which += 1; t.then(|v| amplifier.at(v - rest)) });
        let held_up = Table::of([0.0, 0.0, SUPPLY_V], 256, |held| zero(-1.0, 0.0, |r| (r + held) / Self::PULLS + r / Self::OHMS - DIODE.0 * ((-r / DIODE.1).exp() - 1.0)));
        let mut it = Self { rest: [0, 1].map(|k| amplified[k].at(0.0)), amplified, held_up, per: 1.0 / (Self::FARADS * sample_rate), held: [[0.0; 2]; 2] };
        it.clear();
        it
    }
    /// Both halves for each side.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2]) -> [[f64; 2]; 2] {
        std::array::from_fn(|l| std::array::from_fn(|k| {
            let held = &mut self.held[l][k];
            let free = self.amplified[k].at(volts[l]) - *held;
            // a diode takes nothing worth counting below that
            let least = if free > -0.1 { f64::MIN } else { self.held_up.at(*held) };
            let (r, amps) = if free > least {
                (free, free / Self::OHMS - if free < -0.1 { DIODE.0 * ((-free / DIODE.1).exp() - 1.0) } else { 0.0 })
            } else {
                (least, -(least + *held) / Self::PULLS)
            };
            *held += amps * self.per;
            r
        }))
    }
    pub(super) fn clear(&mut self) { self.held = [self.rest; 2]; }
}

/// The expander's: two transistors that give its sound both ways up, and an amplifier behind each.
pub(super) struct Lifters([Table; 2]);
impl Lifters {
    /// What its input is to THRESHOLD: a test holds it to the circuit.
    pub(super) const INTO: f64 = 161e3;
    pub(super) fn new() -> Self {
        let [amplifier] = Table::walk(circuit::expander_amplifier(), 0, ([-8.0, 0.0, 8.0], 4096));
        let [a, b] = Table::walk(circuit::expander(1.0), 0, ([-1.0, 0.0, 1.0], 4096));
        Self([a.then(|v| amplifier.at(v - EXPANDER_REST_V[0])), b.then(|v| amplifier.at(v - EXPANDER_REST_V[1]))])
    }
    #[inline]
    pub(super) fn at(&self, volts: f64) -> [f64; 2] { [self.0[0].at(volts), self.0[1].at(volts)] }
}

/// The rectifier of the compressor: a transistor for each half of the wave, which lead to one node; a third one, on the supply, charges a small capacitor with 250 times
/// what goes through them, and a follower gives its volts out. RATIO feeds them back to the node.
///
/// Solved for that third transistor's current: what it needs at its base grows with it by logarithms and straight lines only, so that few rounds do.
pub(super) struct Rectifier {
    follower: Table,
    /// What is left in the capacitor after a step, and volts in it for each ampere.
    left: f64,
    per_amp: f64,
    held: [f64; 2],
    amps: [f64; 2],
    pub(super) volts: [f64; 2],
    #[cfg(test)]
    pub(super) rounds: usize,
}
impl Rectifier {
    const FARADS: f64 = 5000e-12;
    /// What lets it go: 1 k and 33 k, with the follower's base beside that.
    const OHMS: f64 = 33.25e3;
    const GAIN: f64 = 250.0;
    const NODE: f64 = 1.0 / 22e3;
    const BASE: f64 = 1.0 / 39e3;
    /// Each half's transistor takes this much more at its base.
    const MORE: f64 = 1.0 + 1.0 / 300.0;
    const LEAST: f64 = 1e-9;
    const TOP_V: f64 = SUPPLY_V - 0.05;
    pub(super) fn new(sample_rate: f64) -> Self {
        let left = (-1.0 / (Self::FARADS * Self::OHMS * sample_rate)).exp();
        let [follower] = Table::walk(circuit::follower(), 0, ([0.0, 0.0, SUPPLY_V], 512));
        Self { follower, left, per_amp: Self::OHMS * (1.0 - left), held: [0.0; 2], amps: [Self::LEAST; 2], volts: [0.0; 2], #[cfg(test)] rounds: 0 }
    }
    /// From both halves of each side; `ratio`: siemens.
    #[inline]
    pub(super) fn process(&mut self, halves: [[f64; 2]; 2], ratio: f64) -> [f64; 2] {
        let (amperes, volts) = circuit::HALF;
        for l in 0..2 {
            let [a, b] = halves[l];
            let (most, apart) = (a.max(b), (a - b).abs() / volts);
            let from = if apart < 20.0 { most + volts * (-apart).exp().ln_1p() } else { most };
            let bare = self.held[l] * self.left;
            let siemens = Self::NODE + ratio;
            // what is missing at the base for so many amperes, and how fast that grows
            let missing = |amps: f64| {
                let base = VT * (amps / IS).ln();
                let through = base * Self::BASE + amps / Self::GAIN;
                let back = ratio * self.follower.at(bare + amps * self.per_amp);
                let grows = VT * Self::BASE / amps + 1.0 / Self::GAIN;
                (siemens * (volts * (through / amperes).ln() - from) + through * Self::MORE + back, grows * (siemens * volts / through + Self::MORE) + ratio * self.per_amp)
            };
            let mut amps = 0.0;
            if missing(Self::LEAST).0 < 0.0 {
                amps = self.amps[l].max(Self::LEAST);
                for _ in 0..24 {
                    #[cfg(test)]
                    { self.rounds += 1 }
                    let (is, grows) = missing(amps);
                    let next = (amps - is / grows).clamp(0.1 * amps, 30.0 * amps + 1e-6);
                    let near = (next - amps).abs() < 1e-4 * next;
                    amps = next;
                    if near { break }
                }
                self.amps[l] = amps;
            }
            self.held[l] = (bare + amps * self.per_amp).min(Self::TOP_V);
            self.volts[l] = self.follower.at(self.held[l]);
        }
        self.volts
    }
    pub(super) fn clear(&mut self) { (self.held, self.amps, self.volts) = ([0.0; 2], [Self::LEAST; 2], [0.0; 2]); }
}

/// The limiter: two followers give its sound both ways up through a capacitor each, and two transistors on the supply charge the capacitor that says how far to turn
/// down. Only 12 k pull a follower down, so there is an end to how hard it drives them.
pub(super) struct Peak {
    both: [Table; 2],
    /// Volts between base and emitter when the follower has let go, by what its capacitor holds.
    most: Table,
    per: f64,
    /// Of the two capacitors, the supply's own behind its resistor as far below `PEAK_V`, and what comes out.
    held: [[f64; 2]; 2],
    below: [f64; 2],
    pub(super) volts: [f64; 2],
    rest: [f64; 2],
}
impl Peak {
    const COUPLING_FARADS: f64 = 15e-6;
    const COUPLING_OHMS: f64 = 22e3;
    const PULLS: f64 = 12e3;
    const GAIN: f64 = 250.0;
    const FARADS: f64 = 4.705e-6;
    const OHMS: f64 = 15e3;
    const SUPPLY_FARADS: f64 = 220e-6;
    const SUPPLY_OHMS: f64 = 33.0;
    pub(super) fn new(sample_rate: f64) -> Self {
        let both = Table::walk(circuit::limiter(), 0, ([-16.0, 0.0, 16.0], 2048));
        let most = Table::of([-PEAK_V, 0.0, 0.0], 256, |held| zero(-1.0, 1.0, |v| v / Self::COUPLING_OHMS + IS / Self::GAIN * ((v / VT).exp() - 1.0) - (PEAK_V - v + held) / Self::PULLS));
        let rest = [0, 1].map(|k| both[k].at(0.0) - PEAK_V);
        Self { both, most, per: 1.0 / sample_rate, held: [rest; 2], below: [0.0; 2], volts: [0.0; 2], rest }
    }
    #[inline]
    pub(super) fn process(&mut self, x: [f64; 2]) -> [f64; 2] {
        for l in 0..2 {
            let mut amps = 0.0;
            for k in 0..2 {
                let held = &mut self.held[l][k];
                // the first follower's base hangs on the supply and goes down with it, the other's doesn't
                let volts = PEAK_V - self.both[k].at(x[l]) + *held - if k == 1 { self.below[l] } else { 0.0 };
                // less than that always gets through
                let volts = if volts > 0.4 { volts.min(self.most.at(*held)) } else { volts };
                let base = if volts > 0.2 { IS / Self::GAIN * (volts / VT).exp() } else { 0.0 };
                *held -= (volts / Self::COUPLING_OHMS + base) * self.per / Self::COUPLING_FARADS;
                amps += base * Self::GAIN;
            }
            let (own, top) = (self.per / Self::FARADS, PEAK_V - self.below[l]);
            let before = self.volts[l];
            self.volts[l] = ((before + amps * own) / (1.0 + own / Self::OHMS)).min(top);
            let amps = (self.volts[l] - before) / own;
            self.below[l] += (amps.max(0.0) - self.below[l] / Self::SUPPLY_OHMS) * self.per / Self::SUPPLY_FARADS;
        }
        self.volts
    }
    pub(super) fn clear(&mut self) {
        (self.held, self.below, self.volts) = ([self.rest; 2], [0.0; 2], [0.0; 2]);
    }
}

/// Where the three side chains meet: each through a follower and a diode, of which the highest wins. What each would make alone is a curve, and together they are as
/// diodes to one node are, one from the logarithm of their sum.
pub(super) struct Meeting {
    /// Volts before one diode, of the compressor, the limiter and the expander.
    ways: [Table; 3],
    /// From those: the volts for the gate, and where they meet.
    gate: Table,
    node: Table,
    /// What the compressor's follower gives to the meter.
    held: Table,
}
/// The two resistors from both to the meter, and its own.
const METER_SHARE: f64 = 1.0 / 8.2e3 / (2.0 / 8.2e3 + 1.0 / 10e3);
impl Meeting {
    pub(super) fn new() -> Self {
        const WAY: Way = ([0.0, 0.0, SUPPLY_V], 1024);
        let amps = |node: f64| node.max(0.0) / (CURVE_OHMS + 470.0);
        let before = |node: f64| node + DIODE.1 * (amps(node) / DIODE.0).ln_1p();
        let [held] = Table::walk(circuit::held(), 0, WAY);
        let [opposite] = Table::walk(circuit::opposite(), 0, ([0.0, 20.0, SUPPLY_V], 1024));
        let [node, meter, ..] = Table::walk(circuit::mix(), 0, WAY);
        let follower = Table::of([0.0, 0.0, SUPPLY_V], 1024, |v| meter.at(v) / METER_SHARE - node.at(v));
        let ways = [0, 1, 2].map(|i| {
            let [node, ..] = Table::walk(circuit::mix(), i, WAY);
            match i { 0 => &held, 2 => &opposite, _ => return node.then(before) };
            let source = if i == 0 { &held } else { &opposite };
            Table::of([0.0, 0.0, SUPPLY_V], 1024, |v| before(node.at(source.at(v))))
        });
        let [inverter] = Table::walk(circuit::inverter(), 0, WAY);
        let node = Table::of([0.0, 0.0, SUPPLY_V], 2048, |x| if x <= 0.0 { 0.0 } else { zero(0.0, SUPPLY_V, |v| before(v) - x) });
        let gate = Table::of([0.0, 0.0, SUPPLY_V], 2048, |x| inverter.at(node.at(x)));
        Self { ways, gate, node, held: Table::of([0.0, 0.0, SUPPLY_V], 1024, |v| follower.at(held.at(v))) }
    }
    /// What way `i` brings.
    #[inline]
    pub(super) fn way(&self, i: usize, volts: f64) -> f64 { self.ways[i].at(volts) }
    #[inline]
    pub(super) fn together(x: [f64; 3]) -> f64 {
        let most = x[0].max(x[1]).max(x[2]);
        let more: f64 = x.iter().map(|x| most - x).filter(|d| *d > 0.0 && *d < 20.0 * DIODE.1).map(|d| (-d / DIODE.1).exp()).sum();
        if more > 0.0 { most + DIODE.1 * more.ln_1p() } else { most }
    }
    #[inline]
    pub(super) fn gate(&self, together: f64) -> f64 { self.gate.at(together) }
    /// Volts at the meter, and those that light the limiter's lamp and the expander's.
    pub(super) fn meter(&self, held: f64, together: f64) -> f64 { (self.held.at(held) + self.node.at(together)) * METER_SHARE }
}
