//! The flanger's two circuits: what the sound goes through round the delay chip, and what moves that chip's clock. `notes/flange-eh78.md` has the sources, and
//! `scripts/mistress_circuit.py` the same in ngspice.
use crate::{bucket::{Buckets, Chip}, circuit::{Circuit, Filter, GROUND, Node}};

/// What stands between the chip's volts and the balance trimmer's wiper: its own outputs, and half of the trimmer.
const CHIP_OHMS: f64 = 900.0 + 500.0;
/// The two trimmers after the maker's alignment: as loud at the wiper as before the chip, and 3.5 times from the jack to the output with COLOR up.
const GAIN_TRIM: f64 = 7.7e3;
const FEEDBACK_TRIM: f64 = 18e3;

struct Nodes {
    circuit: Circuit,
    /// The jack, the chip's output and what COLOR's wiper gives.
    from: [Node; 3],
    /// The output, what goes into the chip, and the two ends of COLOR.
    to: [Node; 4],
}
fn drawn() -> Nodes {
    let mut c = Circuit::default();
    let from: [Node; 3] = std::array::from_fn(|_| c.source());
    let [jack, chip, wiper] = from;
    // a first amplifier that turns the sound over and adds what comes back
    let (a, minus, first) = (c.node(), c.node(), c.node());
    c.resistor(jack, GROUND, 120e3);
    c.capacitor(jack, a, 27e-9);
    c.resistor(a, minus, 390e3);
    c.resistor(minus, first, 390e3);
    c.amplifier(wiper, minus, first);
    // a second that lifts the treble by what it feeds back to its other input
    let (b, minus, plus, d, second) = (c.node(), c.node(), c.node(), c.node(), c.node());
    c.capacitor(first, b, 33e-9);
    c.resistor(b, minus, 100e3);
    c.resistor(minus, second, 100e3);
    c.capacitor(minus, second, 56e-12);
    c.resistor(plus, GROUND, 100e3);
    c.resistor(plus, d, 240e3);
    c.capacitor(d, second, 500e-12);
    c.amplifier(plus, minus, second);
    // the chip's output, and a third amplifier that mixes it with the dry sound and takes the treble back
    let (w, minus, plus, dry, e, out) = (c.node(), c.node(), c.node(), c.node(), c.node(), c.node());
    c.resistor(chip, w, CHIP_OHMS);
    c.resistor(w, GROUND, GAIN_TRIM);
    c.resistor(w, minus, 160e3);
    c.resistor(w, plus, 47e3);
    c.capacitor(plus, GROUND, 4.7e-6);
    c.capacitor(second, dry, 100e-9);
    c.resistor(dry, minus, 160e3);
    c.resistor(minus, out, 100e3);
    c.resistor(minus, e, 68e3);
    c.capacitor(e, out, 1e-9);
    c.capacitor(minus, out, 180e-12);
    c.amplifier(plus, minus, out);
    // the way back, with COLOR between `top` and `bottom`
    let (f, top, bottom) = (c.node(), c.node(), c.node());
    c.resistor(out, f, 68e3);
    c.capacitor(out, f, 33e-9);
    c.resistor(f, top, FEEDBACK_TRIM);
    c.resistor(top, bottom, 10e3);
    c.capacitor(bottom, GROUND, 33e-6);
    let jack_out = c.node();
    c.capacitor(out, jack_out, 4.7e-6);
    c.resistor(jack_out, GROUND, 47e3);
    Nodes { circuit: c, from, to: [jack_out, second, top, bottom] }
}

/// The sound's way through one side of the pedal.
pub(super) struct Path {
    filter: Filter<3, 4>,
    /// What COLOR's wiper would give by way of itself: volts at the ends for a volt there.
    itself: [f32; 2],
}
impl Path {
    pub(super) fn new(rate: f64) -> Self {
        let n = drawn();
        let filter = n.circuit.build(n.from, n.to, rate);
        Self { itself: [filter.through(2, 2), filter.through(3, 2)], filter }
    }
    /// The volts that come out and those that go to the chip, for the volts at the jack and from the chip.
    #[inline]
    pub(super) fn process(&mut self, jack: f32, chip: f32, color: f32) -> [f32; 2] {
        let y = self.filter.outputs([jack, chip, 0.0]);
        // the amplifier's input takes no current, so the wiper is a share of the two ends, which follow it in turn
        let share = |ends: [f32; 2]| ends[1] + color * (ends[0] - ends[1]);
        let wiper = share([y[2], y[3]]) / (1.0 - share(self.itself));
        self.filter.advance([jack, chip, wiper]);
        [y[0] + self.filter.through(0, 2) * wiper, y[1] + self.filter.through(1, 2) * wiper]
    }
    pub(super) fn clear(&mut self) {
        self.filter.reset();
    }
    #[cfg(test)]
    pub(super) fn netlist() -> String {
        use crate::solver::{In, Out};
        let n = drawn();
        n.circuit.netlist(&n.from.map(In::Volts), &n.to.map(|t| Out::Volts(t, GROUND)), &[0.0; 3])
    }
}

/// Both sides with their chips.
pub(super) struct Sound {
    paths: [Path; 2],
    chips: Buckets<2>,
}
impl Sound {
    pub(super) fn new(rate: f64) -> Self {
        Self { paths: [0; 2].map(|_| Path::new(rate)), chips: Buckets::new(&Chip::SAD1024, rate) }
    }
    #[inline]
    pub(super) fn process(&mut self, jack: [f32; 2], clock: f64, color: f32) -> [f32; 2] {
        let wet = self.chips.out(clock);
        let y: [[f32; 2]; 2] = std::array::from_fn(|i| self.paths[i].process(jack[i], wet[i], color));
        self.chips.put([y[0][1], y[1][1]]);
        [y[0][0], y[1][0]]
    }
    #[cfg(test)]
    pub(super) fn clock_for(&self, delay: f64) -> f64 {
        self.chips.clock_for(delay)
    }
    pub(super) fn clear(&mut self) {
        for p in &mut self.paths { p.clear() }
        self.chips.clear();
    }
    pub(super) fn renew(&mut self) {
        self.clear();
        self.chips.renew();
    }
}

/// The supply after its 27 ohms, and how near to it and to ground the amplifiers of the modulator get.
const SUPPLY: f64 = 14.4;
const HIGH: f64 = SUPPLY - 1.3;
const LOW: f64 = 0.65;
/// Three resistors divide the supply: the volts at `VB` and `VA`, and the ohms that a current into `VB` meets, there and as far as it moves `VA`.
const VA: f64 = SUPPLY * (2.4 + 0.82) / (3.9 + 2.4 + 0.82);
const VB: f64 = SUPPLY * 0.82 / (3.9 + 2.4 + 0.82);
const VB_OHMS: f64 = 820.0 * 6.3e3 / 7.12e3;
const VA_OHMS: f64 = VB_OHMS * 3.9 / 6.3;

/// A triangle, a share of it, and what smooths it: the volts that set the clock.
#[derive(Clone, Copy)]
pub(super) struct Modulator {
    seconds: f64,
    triangle: f64,
    falling: bool,
    /// Volts across the capacitor of the RANGE amplifier, and the last one.
    lifted: f64,
    volts: f64,
    /// What the RANGE amplifier sends into the divider.
    amperes: f64,
}
impl Modulator {
    pub(super) fn new(rate: f64) -> Self {
        Self { seconds: 1.0 / rate, triangle: (4.0 * VA - LOW) / 3.0, falling: true, lifted: 0.0, volts: 4.0, amperes: 0.0 }
    }
    /// `rate`: ohms of its pot. `range`: how far up that one is. `matrix`: the switch at FILTER MATRIX, where RANGE sets the delay by hand.
    #[inline]
    pub(super) fn step(&mut self, rate: f64, range: f64, matrix: bool) -> f64 {
        // a comparator that turns where 30 k from its own output and 10 k from the triangle meet VA; what runs into the integrator is the same all the way
        let square = if self.falling { HIGH } else { LOW };
        let middle = VA + self.amperes * VA_OHMS;
        self.triangle -= (square - middle) / (rate + 3.9e3) / 16.5e-6 * self.seconds;
        if (square + 3.0 * self.triangle < 4.0 * middle) == self.falling { self.falling = !self.falling }
        let (into, amperes) = if matrix { (VB, VB / 22e3) } else {
            let share = self.triangle * 27.0 / 74.0;
            (share, (share - VB) / (22e3 + VB_OHMS))
        };
        // the integrator holds its other input at VA, so its output goes along with it
        let now = if matrix { 0.0 } else { amperes };
        self.triangle += (now - self.amperes) * VA_OHMS;
        self.amperes = now;
        let ohms = (range * 100e3).max(1.0);
        self.lifted += (amperes * ohms - self.lifted) * (1.0 - (-self.seconds / (ohms * 220e-9)).exp());
        self.volts += ((into + self.lifted).clamp(LOW, HIGH) - self.volts) * (1.0 - (-self.seconds / 33e-3).exp());
        self.volts
    }
    /// The knobs are where they are: what they set by hand has arrived.
    pub(super) fn settle(&mut self, range: f64, matrix: bool) {
        if matrix { (self.lifted, self.volts) = (VB / 22e3 * range * 100e3, VB + VB / 22e3 * range * 100e3) }
    }
}
/// Seconds that the chip's 512 stages take at so many volts. The clock's oscillator runs far too fast to be solved here: this is a curve through what ngspice makes of it.
#[inline]
pub(super) fn delay(volts: f64) -> f64 {
    // it never goes lower than this, where the oscillator would soon stop
    let v = volts.max(1.15);
    1e-3 * (0.90503 * v - 1.0301 + 0.110 / (v * v))
}
