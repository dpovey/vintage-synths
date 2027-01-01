//! The studio compressor, limiter and expander's circuits, part by part: the sound path with the transistor that turns down, the line amplifier, the three side
//! chains, and what makes the gate's volts of them. `threefold` plays them. `notes/comp-ad72.md` says where each value is from.
use crate::circuit::{Circuit, GROUND, Node};
use crate::solver::{In, Out, Which};
use crate::steps::{Steps, Written};

#[path = "threefold_written/sound.rs"]
mod sound_written;
#[path = "threefold_written/splitter.rs"]
mod splitter_written;
#[path = "threefold_written/compressor_amplifier.rs"]
mod compressor_amplifier_written;
#[path = "threefold_written/rectifier.rs"]
mod rectifier_written;
#[path = "threefold_written/limiter.rs"]
mod limiter_written;
#[path = "threefold_written/expander.rs"]
mod expander_written;
#[path = "threefold_written/expander_amplifier.rs"]
mod expander_amplifier_written;
#[path = "threefold_written/mix.rs"]
mod mix_written;

pub(super) const SUPPLY_V: f64 = 24.0;
/// What board A makes of it for its followers and for its last transistor, by zeners: as the drawing's circuit has them at rest.
pub(super) const INNER_V: f64 = 18.51;
/// Of that, behind 33 Ohm, the compressor's first transistors; and what 47 Ohm leave to board C when it turns down as far as it can.
const SPLITTER_V: f64 = 18.334;
pub(super) const EXPANDER_V: f64 = 23.39;
pub(super) const LAST_V: f64 = 14.84;

/// A 2N3820 as a resistor that the gate sets: amperes for a volt squared, and the volts that shut it. With these the meter's printed scale comes out; see the note.
const CELL: (f64, f64) = (1.25e-3, 2.02);
/// The 2N3819s, which only follow.
const FOLLOWER: (f64, f64) = (1.5e-3, 2.0);

/// Where the compressor's splitter, the expander's, and the amplifiers behind that rest: a test holds them to it.
pub(super) const SPLITTER_REST_V: [f64; 2] = [14.300_708, 4.046_737];
pub(super) const EXPANDER_REST_V: [f64; 2] = [18.814_785, 1.511_973];
pub(super) const LIFT_REST_V: f64 = 10.603_532;

/// What the drawings leave to a screwdriver, each as a share of its track.
pub(super) mod trim {
    pub const CONTROL: f64 = 0.5;
    pub const CURVE: f64 = 0.6;
    pub const INVERTER: f64 = 0.5;
    pub const BIAS: f64 = 0.75;
    pub const NULL: f64 = 0.73;
    pub const PEAK: f64 = 0.26;
    pub const BALANCE: f64 = 0.64;
    pub const LIMITER_BALANCE: f64 = 0.83;
    pub const GATE: f64 = 0.0;
    pub const SPAN: f64 = 0.85;
    pub const LAW: f64 = 0.0;
}

/// Of a small transistor by its data sheet, between base and collector, and base and emitter. The drawing doesn't have them, but without them nothing says how fast an
/// overdriven amplifier swings over, and such a sample has no answer that lasts.
const OWN_FARADS: (f64, f64) = (4e-12, 9e-12);
/// What the inverter gives when no side chain wants anything.
pub(super) const DRIVE_REST_V: f64 = 3.302_540;
const IS: f64 = 1.8e-14;
fn bc182(c: &mut Circuit, base: Node, collector: Node, emitter: Node) { c.npn(base, collector, emitter, IS, 300.0, 5.0); }
fn bc184(c: &mut Circuit, base: Node, collector: Node, emitter: Node) { c.npn(base, collector, emitter, IS, 500.0, 5.0); }
fn bc212(c: &mut Circuit, base: Node, collector: Node, emitter: Node) { c.pnp(base, collector, emitter, IS, 250.0, 5.0); }
/// One of each whose collector stays at the supply, in one part instead of two.
fn bc182_follower(c: &mut Circuit, base: Node, collector: Node, emitter: Node) { c.npn_follower(base, collector, emitter, IS, 300.0); }
fn bc184_follower(c: &mut Circuit, base: Node, collector: Node, emitter: Node) { c.npn_follower(base, collector, emitter, IS, 500.0); }
pub(super) const DIODE: (f64, f64) = (2.5e-9, 1.75 * 0.02585);
fn silicon(c: &mut Circuit, anode: Node, cathode: Node) { c.diode(anode, cathode, DIODE.0, DIODE.1); }
/// A pot or trimmer, its wiper at this share of the way from `bottom`.
fn pot(c: &mut Circuit, [top, wiper, bottom]: [Node; 3], ohms: f64, at: f64) {
    c.resistor(top, wiper, ohms * (1.0 - at) + 1.0);
    c.resistor(wiper, bottom, ohms * at + 1.0);
}
fn beside(a: f64, b: f64) -> f64 { a * b / (a + b) }

/// Inputs, what they are at rest, outputs, and the parts that move.
type Parts<const I: usize, const O: usize, const M: usize> = (Circuit, [(Node, f64); I], [Node; O], [Which; M]);

/// Board B, left: from INPUT's wiper, which is the first input, to where OUTPUT is connected. The second is what the inverter wants at the gate, with nothing
/// connected, through the ohms that the gate sees of it. What moves is the resistor behind the wiper.
fn sound() -> Parts<3, 1, 1> {
    let mut c = Circuit::default();
    let [input, drive, supply] = std::array::from_fn(|_| c.source());
    let [x1, x, gate] = std::array::from_fn(|_| c.node());
    let series = c.swept(input, x1, 47e3);
    c.capacitor(x1, x, 0.47e-6);
    c.capacitor(x, GROUND, 100e-12);
    c.resistor(x, GROUND, 560e3);
    c.soft_p_channel(gate, x, GROUND, CELL.0, CELL.1);
    c.resistor(drive, gate, 47e3 + INVERTER_OHMS);
    c.resistor(gate, GROUND, 100e3);
    c.capacitor(gate, GROUND, 100e-12);

    let [vb, vb2, b1, c1, e1, e1r, c2, e2, e2r, e3, out] = std::array::from_fn(|_| c.node());
    c.resistor(supply, vb, 100.0);
    c.capacitor(vb, GROUND, 220e-6);
    c.resistor(vb, vb2, 33e3);
    c.capacitor(vb2, GROUND, 15e-6);
    c.capacitor(x, b1, 15e-6);
    bc184(&mut c, b1, c1, e1);
    c.capacitor(b1, c1, OWN_FARADS.0);
    c.resistor(vb2, c1, 180e3);
    c.resistor(e1, e3, 33e3);
    c.resistor(e1, e1r, 560.0);
    c.resistor(e1r, GROUND, 4.7e3);
    c.capacitor(e1r, GROUND, 100e-6);
    c.resistor(b1, e2r, 220e3);
    bc184(&mut c, c1, c2, e2);
    c.capacitor(c1, c2, OWN_FARADS.0);
    c.resistor(vb, c2, 47e3);
    c.resistor(e2, e2r, 1.5e3);
    c.resistor(e2r, GROUND, 18e3);
    c.capacitor(e2r, GROUND, 100e-6);
    for (base, emitter) in [(b1, e1), (c1, e2), (c2, e3)] { c.capacitor(base, emitter, OWN_FARADS.1) }
    c.capacitor(c2, GROUND, OWN_FARADS.0);
    c.capacitor(gate, x, 8e-12);
    bc182_follower(&mut c, c2, vb, e3);
    c.resistor(e3, GROUND, 6.8e3);
    c.capacitor(e3, out, 15e-6);
    // OUTPUT, and the compressor's way in
    c.resistor(out, GROUND, beside(10e3, 68e3));
    // DIST NULL: some of the sound to the gate, so that the channel sees as much on either side
    let [top, wiper, far] = std::array::from_fn(|_| c.node());
    c.resistor(out, top, 33e3);
    pot(&mut c, [top, wiper, GROUND], 10e3, trim::NULL);
    c.resistor(wiper, far, 680e3);
    c.capacitor(far, gate, 0.1e-6);
    (c, [(input, 0.0), (drive, DRIVE_REST_V), (supply, SUPPLY_V)], [out], [series])
}

/// Board B, right: from OUTPUT's wiper to the socket, loaded as a line of 600 Ohm isn't any more. `Line` plays it. Without the capacitors of some picofarads, which are
/// for 100 kHz and up.
fn line() -> Parts<2, 1, 0> {
    let mut c = Circuit::default();
    let [input, supply] = std::array::from_fn(|_| c.source());
    let [wiper, vo, b1, c1, e1, oo, f, out] = std::array::from_fn(|_| c.node());
    c.resistor(input, wiper, 1.0);
    c.capacitor(wiper, b1, 15e-6);
    c.resistor(supply, vo, 18e3);
    c.capacitor(vo, GROUND, 15e-6);
    c.resistor(vo, b1, 47e3);
    c.resistor(b1, GROUND, 56e3);
    bc212(&mut c, b1, c1, e1);
    c.resistor(c1, GROUND, 12e3);
    c.resistor(e1, oo, 4.7e3);
    c.capacitor(e1, f, 15e-6);
    c.resistor(f, GROUND, 3.3e3);
    c.resistor(f, out, 4.7e3);
    let [d, up, mid, e3, e4] = std::array::from_fn(|_| c.node());
    bc182(&mut c, c1, d, GROUND);
    c.resistor(d, up, 470.0);
    c.resistor(up, mid, 1e3);
    c.resistor(mid, supply, 1e3);
    c.capacitor(mid, oo, 15e-6);
    c.capacitor(up, d, 15e-6);
    bc182_follower(&mut c, up, supply, e3);
    c.resistor(e3, oo, 68.0);
    c.resistor(oo, e4, 68.0);
    bc212(&mut c, d, GROUND, e4);
    c.capacitor(oo, out, 47e-6);
    c.resistor(out, GROUND, 1e3);
    (c, [(input, 0.0), (supply, SUPPLY_V)], [out], [])
}

/// One of the amplifiers before a rectifier, 14.7 times and upside down, from what a splitter gives to its output. Two stand on each side.
fn amplifier(supply_v: f64, series: f64, [first, second]: [fn(&mut Circuit, Node, Node, Node); 2]) -> Parts<2, 1, 0> {
    let mut c = Circuit::default();
    let [input, supply] = std::array::from_fn(|_| c.source());
    let [i, base, k, e, o] = std::array::from_fn(|_| c.node());
    c.capacitor(input, i, 15e-6);
    c.resistor(i, base, series);
    first(&mut c, base, k, e);
    c.resistor(supply, k, 22e3);
    c.resistor(e, GROUND, 2.7e3);
    c.capacitor(e, GROUND, 100e-6);
    c.resistor(base, GROUND, 56e3);
    c.resistor(base, o, 220e3);
    second(&mut c, k, supply, o);
    c.resistor(o, GROUND, 4.7e3);
    (c, [(input, 0.0), (supply, supply_v)], [o], [])
}
/// The compressor's two, with the capacitor and the diode behind each: nothing but 4.7 k pulls an amplifier down against them, so they belong to it. Only one has
/// a trimmer, which stands so that both are alike.
fn compressor_amplifier() -> Parts<2, 1, 0> {
    let (mut c, inputs, [o], moving) = amplifier(SPLITTER_V, 15e3, [bc182, bc182_follower]);
    let r = c.node();
    c.capacitor(o, r, 8e-6);
    c.resistor(r, GROUND, 33e3);
    silicon(&mut c, GROUND, r);
    (c, inputs, [r], moving)
}
/// The expander's.
fn expander_amplifier() -> Parts<2, 1, 0> { amplifier(EXPANDER_V, LIFT_SERIES, [bc184, bc184_follower]) }
const LIFT_SERIES: f64 = 5.6e3;
/// What such an amplifier is to what drives it.
fn load(c: &mut Circuit, from: Node, series: f64) {
    let i = c.node();
    c.capacitor(from, i, 15e-6);
    c.resistor(i, GROUND, series + AMPLIFIER_OHMS);
}
/// Into an amplifier's base, which hardly moves.
const AMPLIFIER_OHMS: f64 = 700.0;
/// A transistor's base and emitter with a diode behind them, as one junction: both carry the same current.
fn in_series(transistor: f64, diode: (f64, f64)) -> (f64, f64) {
    const VT: f64 = 0.02585;
    let volts = VT + diode.1;
    (((VT * transistor.ln() + diode.1 * diode.0.ln()) / volts).exp(), volts)
}

/// Board A, left: the transistor that gives the compressor its sound both ways up, from what stands before OUTPUT. What moves is the way from its input to 0 V, which is
/// THRESHOLD.
fn splitter() -> Parts<2, 2, 1> {
    let mut c = Circuit::default();
    let [input, inner] = std::array::from_fn(|_| c.source());
    let [a6, b, k, e] = std::array::from_fn(|_| c.node());
    c.resistor(input, a6, 68e3);
    let threshold = c.swept(a6, GROUND, 1.0);
    c.capacitor(a6, b, 15e-6);
    c.resistor(inner, b, 330e3);
    c.resistor(b, GROUND, 120e3);
    bc182(&mut c, b, k, e);
    c.resistor(inner, k, 5.6e3);
    c.resistor(e, GROUND, 5.6e3);
    for from in [k, e] { load(&mut c, from, 15e3) }
    (c, [(input, 0.0), (inner, SPLITTER_V)], [k, e], [threshold])
}
/// Board A, middle: from the two amplifiers to the follower behind the rectifier. What moves is RATIO, which feeds the follower's volts back to the rectifier.
fn rectifier() -> Parts<3, 1, 1> {
    let mut c = Circuit::default();
    let [up, down, supply] = std::array::from_fn(|_| c.source());
    // the two halves of the wave, each by a transistor that only conducts one way
    let [sum, b] = std::array::from_fn(|_| c.node());
    let (amperes, volts) = in_series(IS, DIODE);
    for from in [up, down] { c.junction(from, sum, &[(b, sum, 1.0), (from, sum, 1.0 / 300.0)], amperes, volts); }
    c.resistor(sum, GROUND, 22e3);
    let [h, hb, out] = std::array::from_fn(|_| c.node());
    // 5.6 k between the two collectors and the next base carries microamperes
    c.resistor(supply, b, 39e3);
    bc212(&mut c, b, h, supply);
    c.capacitor(h, GROUND, 5000e-12);
    c.resistor(h, hb, 1e3);
    c.resistor(hb, GROUND, 33e3);
    bc182_follower(&mut c, hb, supply, out);
    c.resistor(out, GROUND, 4.7e3);
    let ratio = c.swept(out, sum, 1e12);
    (c, [(up, 0.0), (down, 0.0), (supply, SUPPLY_V)], [out], [ratio])
}

/// Board B, middle: from the PEAK LIMIT switch to the base of its last follower.
fn limiter() -> Parts<2, 1, 0> {
    let mut c = Circuit::default();
    let [input, supply] = std::array::from_fn(|_| c.source());
    let [vl, w, b1, c1, e1, c2, e2, r, r2, e3] = std::array::from_fn(|_| c.node());
    c.resistor(supply, vl, 33.0);
    c.capacitor(vl, GROUND, 220e-6);
    pot(&mut c, [input, w, GROUND], 1e6, trim::PEAK);
    c.capacitor(w, b1, 15e-6);
    c.resistor(vl, b1, 330e3);
    c.resistor(b1, GROUND, 82e3);
    bc184(&mut c, b1, c1, e1);
    c.resistor(vl, c1, 33e3);
    c.resistor(e1, GROUND, 10e3);
    bc182(&mut c, c1, c2, e2);
    c.resistor(vl, c2, 3.3e3);
    c.resistor(e2, GROUND, 6.8e3);
    c.resistor(e2, r, 15e3 * (1.0 - trim::LIMITER_BALANCE) + 1.0);
    c.resistor(r, r2, 3.9e3);
    c.capacitor(r2, GROUND, 15e-6);
    let [p1, b4, e4, p2, h] = std::array::from_fn(|_| c.node());
    bc182_follower(&mut c, c2, vl, e3);
    c.resistor(e3, GROUND, 12e3);
    c.capacitor(e3, p1, 15e-6);
    c.resistor(vl, p1, 22e3);
    c.resistor(e2, b4, 2.7e3);
    bc182_follower(&mut c, b4, vl, e4);
    c.resistor(e4, GROUND, 12e3);
    c.capacitor(e4, p2, 15e-6);
    c.resistor(vl, p2, 22e3);
    for base in [p1, p2] { bc212(&mut c, base, h, vl) }
    c.capacitor(vl, h, 5000e-12);
    c.capacitor(h, GROUND, 4.7e-6);
    c.resistor(h, GROUND, 15e3);
    (c, [(input, 0.0), (supply, SUPPLY_V)], [h], [])
}

/// Board C, left: the expander's first two transistors, which give its sound both ways up. What moves is what THRESHOLD puts before them.
fn expander() -> Parts<2, 2, 1> {
    let mut c = Circuit::default();
    let [input, supply] = std::array::from_fn(|_| c.source());
    let [n, b1, c1, e1, t, c2, e2, m] = std::array::from_fn(|_| c.node());
    let threshold = c.swept(input, n, 220e3);
    c.capacitor(n, b1, 15e-6);
    bc184(&mut c, b1, c1, e1);
    c.resistor(supply, c1, 100e3);
    c.resistor(e1, GROUND, 1e3);
    c.resistor(e1, t, 5e3 * (1.0 - trim::GATE) + 1.0);
    c.capacitor(t, GROUND, 100e-6);
    c.resistor(e1, c2, 33e3);
    bc184(&mut c, c1, c2, e2);
    c.resistor(supply, c2, 5.6e3);
    c.resistor(e2, GROUND, 5.6e3);
    c.resistor(e2, m, 180e3);
    c.capacitor(m, GROUND, 15e-6);
    c.resistor(m, b1, 180e3);
    for from in [c2, e2] { load(&mut c, from, LIFT_SERIES) }
    (c, [(input, 0.0), (supply, EXPANDER_V)], [c2, e2], [threshold])
}

/// The compressor's way to the mix point, as far as it is one of volts only: a follower, and CONTROL VOLTS. Nothing that hangs on it pulls it down.
fn held() -> Parts<2, 1, 0> {
    let mut c = Circuit::default();
    let [a15, supply] = std::array::from_fn(|_| c.source());
    let [s, w, x] = std::array::from_fn(|_| c.node());
    c.n_channel(a15, supply, s, FOLLOWER.0 * FOLLOWER.1 * FOLLOWER.1, FOLLOWER.1);
    pot(&mut c, [s, w, x], 4.7e3, trim::CONTROL);
    c.resistor(x, GROUND, 27e3);
    (c, [(a15, 0.0), (supply, SUPPLY_V)], [w], [])
}
/// The same for the expander, whose transistor turns it over: the less it holds, the more comes out.
fn opposite() -> Parts<2, 1, 0> {
    let mut c = Circuit::default();
    let [c4, supply] = std::array::from_fn(|_| c.source());
    let [s, l, f] = std::array::from_fn(|_| c.node());
    c.n_channel(c4, supply, s, FOLLOWER.0 * FOLLOWER.1 * FOLLOWER.1, FOLLOWER.1);
    c.resistor(s, GROUND, 33e3);
    bc212(&mut c, s, f, l);
    c.resistor(supply, l, 22e3 * (1.0 - trim::LAW) + 1.0);
    c.resistor(f, GROUND, 56e3);
    (c, [(c4, 20.0), (supply, EXPANDER_V)], [f], [])
}
/// Board A, right: from the mix point to the volts for the gate. The first transistor follows, 6.8 V above it the second's base is one end of a divider, and the
/// second turns it over.
fn inverter() -> Parts<3, 1, 0> {
    let mut c = Circuit::default();
    let [a14, inner, last] = std::array::from_fn(|_| c.source());
    let [ib, ie, iz, t1, t2, iw, e2, ic, out] = std::array::from_fn(|_| c.node());
    c.resistor(a14, ib, CURVE_OHMS);
    c.resistor(ib, GROUND, 470.0);
    bc212(&mut c, ib, GROUND, ie);
    // a 6.8 V one, at the 1.3 mA that flows here
    c.zener(iz, ie, 6.82, 5e-3);
    c.resistor(ie, GROUND, HELD);
    c.resistor(iz, t1, 2.2e3);
    c.resistor(t1, t2, 2.2e3);
    pot(&mut c, [t2, iw, t1], 4.7e3, trim::INVERTER);
    c.resistor(t2, inner, 2.2e3);
    c.resistor(last, e2, 3.3e3);
    bc212(&mut c, iw, ic, e2);
    c.resistor(ic, out, beside(22.0, 1e5 * (1.0 - trim::BIAS)));
    c.resistor(out, GROUND, INVERTER_OHMS);
    (c, [(a14, 0.0), (inner, INNER_V), (last, LAST_V)], [out], [])
}
/// COMP CURVE beside its resistor.
const CURVE_OHMS: f64 = 39e3 * 22e3 * trim::CURVE / (39e3 + 22e3 * trim::CURVE);
/// Ohms to ground for a node that only bending parts lead to: so many that they change nothing.
const HELD: f64 = 10e6;
/// What the gate sees of the inverter behind its own two resistors. The distortion's null hangs on it: 9 % more of the sound at the gate make up for 15 dB.
const INVERTER_OHMS: f64 = 10e3 * 1e5 * trim::BIAS / (10e3 + 1e5 * trim::BIAS);

/// From what the three side chains say to the mix point: a follower and a diode each, of which the highest wins. Nothing in it remembers. Comes out: the mix point,
/// what the meter shows, and the volts that light the limiter's and the expander's lamps.
fn mix() -> Parts<4, 4, 0> {
    let mut c = Circuit::default();
    let [held, peak, opposite, supply] = std::array::from_fn(|_| c.source());
    let a14 = c.node();
    c.resistor(a14, GROUND, CURVE_OHMS + 470.0);
    let [m, me] = std::array::from_fn(|_| c.node());
    bc182_follower(&mut c, held, supply, m);
    silicon(&mut c, m, a14);
    c.resistor(m, me, 8.2e3);
    c.resistor(a14, me, 8.2e3);
    c.resistor(me, GROUND, 10e3);
    let [e7, lamp] = std::array::from_fn(|_| c.node());
    bc182_follower(&mut c, peak, supply, e7);
    c.resistor(e7, lamp, 10e3);
    c.resistor(lamp, GROUND, 10e3);
    silicon(&mut c, e7, a14);
    let o = c.node();
    bc184_follower(&mut c, opposite, supply, o);
    c.resistor(o, GROUND, 10e3);
    silicon(&mut c, o, a14);
    (c, [(held, 0.0), (peak, 0.0), (opposite, 0.0), (supply, SUPPLY_V)], [a14, me, lamp, o], [])
}

/// What a circuit that remembers nothing makes of one voltage: solved at so many places when the plug-in starts.
pub(super) struct Table { values: Vec<f64>, from: f64, per: f64 }
impl Table {
    const STEPS: usize = 512;
    /// `rate`: so many steps a second from one place to the next, which are all from `middle` up and then from there down again. Capacitors stand still if that is short.
    fn new<const I: usize>(parts: Parts<I, 1, 0>, [from, middle, to]: [f64; 3], rate: f64) -> Self {
        let per = Self::STEPS as f64 / (to - from);
        let mut board: Board<1, 0> = Board::new(parts, None, OPENS, rate);
        let mut values = vec![0.0; Self::STEPS + 1];
        let first = ((middle - from) * per).round() as usize;
        let mut at = |i: usize, board: &mut Board<1, 0>| {
            board.steps.input(0, 0, from + i as f64 / per);
            board.steps.process();
            debug_assert!(board.steps.missed == 0);
            values[i] = board.steps.output(0)[0];
        };
        for i in first..=Self::STEPS { at(i, &mut board) }
        board.steps.reset();
        for i in (0..first).rev() { at(i, &mut board) }
        Self { values, from, per }
    }
    pub(super) fn held() -> Self { Self::new(held(), [0.0, 0.0, SUPPLY_V], 1.0) }
    pub(super) fn opposite() -> Self { Self::new(opposite(), [0.0, 0.0, SUPPLY_V], 1.0) }
    pub(super) fn inverter() -> Self { Self::new(inverter(), [0.0, 0.0, SUPPLY_V], 1.0) }
    /// Between its ends, by the cubic through four neighbours.
    #[inline]
    pub(super) fn at(&self, volts: f64) -> f64 {
        let x = ((volts - self.from) * self.per).clamp(0.0, Self::STEPS as f64);
        let i = (x as usize).clamp(1, Self::STEPS - 2);
        let x = x - i as f64;
        let [a, b, c, d] = *self.values[i - 1..].first_chunk::<4>().unwrap();
        b + x * ((c - b) + (x - 1.0) * ((a - 2.0 * b + c) / 2.0 + (x + 1.0) / 6.0 * (d - 3.0 * c + 3.0 * b - a)))
    }
}

/// The line amplifier as it is played: its curve between its bass, which ends at 2 Hz twice. Under its feedback it is flat within 0.01 dB from 20 Hz to 100 kHz, and it
/// has no grid or base that a loud sound could charge.
pub(super) struct Line { curve: Table, pass: f64, held: [[f64; 2]; 2] }
impl Line {
    /// Further than the amplifier before it can go.
    const REACH_V: f64 = 16.0;
    /// What it is to the pot before it.
    const OHMS: f64 = 25.55e3;
    /// Radians a second: 47 uF into 1 k, and 15 uF behind the feedback.
    const BASS: f64 = 14.18;
    pub(super) fn new(sample_rate: f64) -> Self {
        Self { curve: Table::new(line(), [-Self::REACH_V, 0.0, Self::REACH_V], 1e8), pass: 1.0 - (-Self::BASS / sample_rate).exp(), held: [[0.0; 2]; 2] }
    }
    /// What is left of a sound behind a pot of so many ohms, its wiper there.
    pub(super) fn share(ohms: f64, at: f64) -> f64 { at * Self::OHMS / (Self::OHMS + ohms * at * (1.0 - at)) }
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

/// One of them at rest, running.
pub(super) struct Board<const N: usize, const M: usize> {
    pub(super) steps: Steps<N>,
    moving: [Which; M],
}
impl<const N: usize, const M: usize> Board<N, M> {
    fn new<const I: usize, const O: usize>((c, inputs, outputs, moving): Parts<I, O, M>, written: Option<Written<N>>, opens: f64, sample_rate: f64) -> Self {
        let given = inputs.map(|i| i.1);
        let mut steps = Steps::at_rest(written, &c, &inputs.map(|i| In::Volts(i.0)), &outputs.map(|o| Out::Volts(o, GROUND)), sample_rate, &given).expect("every node has a way through fixed parts");
        steps.opens_at(opens);
        Self { steps, moving }
    }
    /// Of the `i`th part that moves.
    pub(super) fn ohms(&mut self, i: usize, voice: usize, ohms: f64) {
        self.steps.size(self.moving[i], voice, 1.0 / ohms.max(1.0));
    }
}
/// Well below what any part that matters carries at rest.
const OPENS: f64 = 1e-6;
macro_rules! boards { ($($name:ident: $voices:literal, $moving:literal, $opens:expr, $written:ident;)*) => { $(
    pub(super) mod $name {
        #[allow(unused_imports)]
        use super::OPENS;
        pub(in super::super) type Board = super::Board<$voices, $moving>;
        pub(in super::super) fn board(sample_rate: f64) -> Board { Board::new(super::$name(), Some(super::$written::WRITTEN), $opens, sample_rate) }
        #[cfg(test)]
        pub(in super::super) fn slow(sample_rate: f64) -> Board { Board::new(super::$name(), None, $opens, sample_rate) }
    }
)* } }
boards! {
    sound: 2, 1, 1e-5, sound_written;
    splitter: 2, 1, OPENS, splitter_written;
    compressor_amplifier: 4, 0, OPENS, compressor_amplifier_written;
    rectifier: 2, 1, OPENS, rectifier_written;
    limiter: 2, 0, OPENS, limiter_written;
    expander: 2, 1, OPENS, expander_written;
    expander_amplifier: 4, 0, OPENS, expander_amplifier_written;
    mix: 2, 0, OPENS, mix_written;
}
