//! Percussion: one drawbar's harmonic, amplified 500 times by V5 and its transformers, goes through V7, a pair of valves that lets less and less through as the
//! charge on one capacitor leaks away. It only comes back while no key is down.

use synth_dsp::{
    circuit::{Circuit, GROUND},
    solver::{In, Out, Triode, Which},
    tangent::Tangent,
};

/// T4's turns, and what the drawbar's bus sees of it, in ohms.
pub const STEP_UP: f64 = 33.0;
pub const LOAD: f64 = 25.0;
/// The cathodes of V7, and the supply of V5 and V7.
const HELD_V: f64 = 37.0;
const PLATE_V: f64 = 205.0;
/// T5's primary and its wire. Each half of its secondary has as many turns.
const FIRST: (f64, f64) = (30.0, 500.0);
/// T6: the whole primary for each turn of the secondary. No source has it: with this, the pair amplifies 5.6 times at the volts the drawing prints, which says 5.5.
const TURNS: f64 = 1.5;
/// Henries of half its primary, how much of them both halves share, and its wire.
const HALF: (f64, f64, f64) = (40.0, 0.999, 300.0);

/// From behind T4 to one half of T5's secondary: V5, a 6C4.
fn strike() -> (Circuit, [In; 2], [Out; 1]) {
    let mut c = Circuit::default();
    let (supply, input) = (c.source(), c.source());
    let [grid, plate, cathode, back, core] = std::array::from_fn(|_| c.node());
    c.resistor(input, grid, 47e3);
    c.capacitor(grid, cathode, 100e-12 + 1.8e-12);
    c.capacitor(grid, plate, 1.6e-12);
    c.triode(grid, plate, cathode, Triode::AU7, 1.0);
    c.resistor(cathode, GROUND, 2.2e3);
    c.capacitor(cathode, GROUND, 25e-6);
    c.resistor(input, back, 470e3);
    c.capacitor(back, plate, 0.047e-6);
    c.resistor(supply, core, FIRST.1);
    c.inductor(core, plate, FIRST.0);
    (c, [In::Volts(supply), In::Volts(input)], [Out::Volts(core, plate)])
}
/// V7, and what follows it up to where the scanner's sound joins: in the primary's volts.
fn circuit() -> (Circuit, [In; 4], [Out; 1], Which) {
    let mut c = Circuit::default();
    let (supply, held, up, down) = (c.source(), c.source(), c.source(), c.source());
    // two halves of a coil that share their field are three coils, one of them of less than nothing
    let [a, b, star, tap] = std::array::from_fn(|_| c.node());
    let (own, both) = (HALF.0, HALF.0 * HALF.1);
    let [a, b] = [(up, a), (down, b)].map(|(grid, plate)| {
        let inner = c.node();
        c.triode(grid, plate, held, Triode::AU7_LOW, 1.0);
        c.capacitor(plate, held, 5e-12);
        c.resistor(plate, inner, HALF.2);
        c.inductor(inner, star, own + both);
        inner
    });
    c.inductor(star, tap, -both);
    c.resistor(supply, tap, 1.0);
    // the secondary's side, as the primary sees it
    const SQUARE: f64 = TURNS * TURNS;
    c.resistor(a, b, 33e3 * SQUARE);
    let soft = c.swept(a, b, 1e12);
    let [n, out] = std::array::from_fn(|_| c.node());
    c.resistor(a, n, 100e3 * SQUARE);
    c.capacitor(a, n, 390e-12 / SQUARE);
    c.capacitor(n, b, 3300e-12 / SQUARE);
    c.capacitor(n, out, 1000e-12 / SQUARE);
    c.resistor(out, b, 390e3 * SQUARE);
    c.capacitor(out, b, 150e-12 / SQUARE);
    (c, [In::Volts(supply), In::Volts(held), In::Volts(up), In::Volts(down)], [Out::Volts(out, b)], soft)
}
const GIVEN: [f64; 4] = [PLATE_V, HELD_V, SLOW_V, SLOW_V];
/// Where the charge rests with no key down, in SLOW and in FAST, and where it goes with one: to what the CUT-OFF trimmer gives, at which V7 is as good as shut.
const SLOW_V: f64 = 27.9;
const FAST_V: f64 = 31.4;
const SHUT_V: f64 = 15.0;
fn full(fast: bool) -> f64 { if fast { FAST_V } else { SLOW_V } }
/// C31; through what it leaks away in SLOW and FAST; and through what it is charged.
const FARADS: f64 = 0.33e-6;
const LEAKS: [f64; 2] = [4.7e6, 1.0 / (1.0 / 4.7e6 + 1.0 / 1.5e6)];
const CHARGES: f64 = 101e3;

pub struct Percussion {
    /// Five and nine capacitors and coils, two and four currents of valves, and what comes out.
    pub strike: Tangent<8, 1, 1>,
    pub pair: Tangent<14, 2, 1>,
    soft: Which,
    rate: f64,
    pub charge: f64,
}
impl Percussion {
    pub fn new(rate: f64) -> Self {
        let (c, inputs, outputs) = strike();
        let strike = Tangent::new(&c, &inputs, &[PLATE_V, 0.0], [1], outputs, rate).expect("every node is held");
        let (c, inputs, outputs, soft) = circuit();
        let pair = Tangent::new(&c, &inputs, &GIVEN, [2, 3], outputs, rate).expect("every node is held");
        Self { strike, pair, soft, rate, charge: SLOW_V }
    }
    pub fn slide(&mut self, soft: bool) { self.pair.size(self.soft, if soft { 1.0 / (12e3 * TURNS * TURNS) } else { 1e-12 }) }
    /// Where the charge goes, and through how many ohms.
    #[inline]
    fn way(&self, held: bool, fast: bool) -> (f64, f64) {
        let to = if held { SHUT_V } else { full(fast) };
        // the diode only lets it up; from FAST to SLOW it leaks down
        (to, if held || self.charge > to { LEAKS[fast as usize] } else { CHARGES })
    }
    /// As it is when no key has been down for long.
    pub fn settle(&mut self, fast: bool) { self.charge = full(fast) }
    /// From the drawbar's volts to those that join the rest. `held`: a key is down; `fast`: the decay.
    #[inline]
    pub fn process(&mut self, volts: f64, held: bool, fast: bool) -> f64 {
        let (to, ohms) = self.way(held, fast);
        self.charge += (to - self.charge) / (ohms * FARADS * self.rate);
        let y = self.strike.process([volts * STEP_UP])[0];
        let gone = self.charge - SLOW_V;
        self.pair.process([gone + y, gone - y])[0] * (1.0 / TURNS)
    }
    /// What it is doing nothing with but the charge.
    #[inline]
    pub fn rest(&mut self, samples: f64, held: bool, fast: bool) {
        let (to, ohms) = self.way(held, fast);
        self.charge = to + (self.charge - to) * (-samples / (ohms * FARADS * self.rate)).exp();
    }
    /// The charge stays: it is the keys' doing.
    pub fn clear(&mut self) {
        self.strike.reset();
        self.pair.reset();
    }
    /// V7's circuit by the solver.
    #[cfg(test)]
    pub fn whole(rate: f64) -> synth_dsp::steps::Steps<1> {
        let (c, inputs, outputs, _) = circuit();
        synth_dsp::steps::Steps::at_rest(None, &c, &inputs, &outputs, rate, &GIVEN).unwrap()
    }
    #[cfg(test)]
    pub fn netlist(which: &str) -> String {
        if which == "strike" { let (c, i, o) = strike(); return c.netlist(&i, &o, &[PLATE_V, 0.0]) }
        let (c, i, o, _) = circuit();
        c.netlist(&i, &o, &GIVEN)
    }
}
