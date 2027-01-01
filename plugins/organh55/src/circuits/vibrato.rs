//! The vibrato: an amplifier of two valves, a line of eighteen coils and capacitors along which a sound takes 1 ms, and a scanner that runs to and fro over its
//! taps. Chorus opens the line's ground, so that some of the sound comes through without delay.

use super::{BH7_PF, CATHODE_V, Load, SUPPLY_V, Ways, ways};
use synth_dsp::{
    circuit::{Circuit, GROUND},
    solver::{In, Out, Pentode, Triode},
    tangent::Tangent,
};

/// From the second manual channel's transformer to the line: V2 and V3's first half, a follower, whose cathode leads back to the first grid.
fn circuit() -> (Circuit, [In; 5], [Out; 1], Ways) {
    let mut c = Circuit::default();
    let (supply, last, cathode) = (c.source(), c.source(), c.source());
    let [b, grid, plate, screen] = std::array::from_fn(|_| c.node());
    let (ways, low) = ways(&mut c, b);
    c.resistor(b, GROUND, 270e3);
    c.resistor(b, grid, 47e3);
    c.capacitor(grid, cathode, 100e-12 + 5.5e-12);
    c.resistor(supply, screen, 2.2e6);
    c.capacitor(screen, GROUND, 0.33e-6);
    c.resistor(supply, plate, 470e3);
    c.pentode(grid, screen, plate, cathode, Pentode::AU6);

    let [grid, above, k, q, line, s, y, z] = std::array::from_fn(|_| c.node());
    c.capacitor(plate, grid, 4700e-12);
    c.resistor(grid, q, 1e6);
    c.resistor(last, above, 100.0);
    c.triode(grid, above, k, Triode::BH7, 1.0);
    c.capacitor(grid, above, BH7_PF[0]);
    c.resistor(k, q, 820.0);
    c.resistor(q, GROUND, 11e3);
    c.capacitor(k, line, 1e-6);
    // the line as its driver feels it
    c.resistor(line, GROUND, LOAD);
    c.capacitor(k, s, 4700e-12);
    c.resistor(s, GROUND, 10e6);
    c.resistor(s, y, 10e6);
    c.resistor(y, b, 2.7e6);
    c.resistor(y, z, 4.7e6);
    c.capacitor(z, b, 24e-12);
    (c, [In::Volts(supply), In::Volts(last), In::Volts(cathode), In::Amps(b), In::Amps(low)], [Out::Volts(line, GROUND)], ways)
}
const GIVEN: [f64; 5] = [SUPPLY_V, 290.0, CATHODE_V, 0.0, 0.0];
const LOAD: f64 = 10e3;

pub struct Driver {
    /// Nine capacitors, five currents of its valves, and what comes out.
    pub solved: Tangent<16, 2, 1>,
    ways: Ways,
}
impl Driver {
    pub fn new(rate: f64) -> Self {
        let (c, inputs, outputs, ways) = circuit();
        Self { solved: Tangent::new(&c, &inputs, &GIVEN, [3, 4], outputs, rate).expect("every node is held"), ways }
    }
    pub fn slide(&mut self, load: Load) { self.ways.slide(&mut self.solved, load) }
    /// From the amperes of the manual's drawbars and the pedals' to the volts that go into the line.
    #[inline]
    pub fn process(&mut self, bars: f64, pedals: f64) -> f64 {
        self.solved.process([bars + pedals, -bars])[0]
    }
    /// The same by the solver.
    #[cfg(test)]
    pub fn whole(rate: f64, load: Load) -> synth_dsp::steps::Steps<1> {
        let (c, inputs, outputs, ways) = circuit();
        let mut it = synth_dsp::steps::Steps::at_rest(None, &c, &inputs, &outputs, rate, &GIVEN).unwrap();
        for (which, x) in ways.sizes(load) { it.size(which, 0, x) }
        it
    }
    #[cfg(test)]
    pub fn netlist() -> String {
        let (c, inputs, outputs, _) = circuit();
        c.netlist(&inputs, &outputs, &GIVEN)
    }
}

const COILS: usize = 18;
/// Each coil, its wire, each capacitor, the last one, and the resistor at the end. The drawing leaves out the coils' henries: builders measure 500 mH, and 435 ohms.
const COIL: (f64, f64) = (0.5, 435.0);
const FARADS: f64 = 4e-9;
const LAST: (f64, f64) = (1e-9, 15e3);
/// R44, in the line's ground while the chorus is on.
pub const GROUND_OHMS: f64 = 22e3;
/// The taps that lie behind dividers: what is above and what is below, at the line's first six places.
const DIVIDERS: [(f64, f64); 6] = [(27e3, 68e3), (56e3, 150e3), (39e3, 150e3), (33e3, 180e3), (18e3, 180e3), (12e3, 180e3)];
/// Which place on the line each of the scanner's nine plates is at, for settings 1, 2 and 3.
const TAPS: [[usize; 9]; 3] = [[0, 1, 2, 3, 4, 5, 6, 7, 8], [0, 1, 2, 4, 6, 8, 10, 11, 12], [0, 1, 3, 6, 9, 12, 15, 17, 18]];
/// Turns a second of the scanner: 412 a minute, by the gears.
pub const TURNS_HZ: f64 = 412.0 / 60.0;

/// The line, by the trapezoidal rule: every place's volts against the line's own ground.
#[derive(Clone)]
pub struct Line {
    volts: [f64; COILS + 1],
    /// What each coil carries and each capacitor remembers.
    coil: [f64; COILS],
    charge: [f64; COILS + 1],
    /// Of a coil with its wire: what it conducts, and what it keeps. Of each place: what its capacitor conducts.
    conducts: f64,
    keeps: f64,
    farads: [f64; COILS + 1],
    /// The elimination, from the far end to the near one: by grounded and by open ground.
    down: [[f64; COILS + 1]; 2],
    open: usize,
    ground: f64,
}
impl Line {
    pub fn new(rate: f64) -> Self {
        let (l, r) = (2.0 * COIL.0 * rate, COIL.1);
        let (conducts, keeps) = (1.0 / (l + r), (l - r) / (l + r));
        let farads: [f64; COILS + 1] = std::array::from_fn(|i| 2.0 * rate * if i == 0 { 0.0 } else if i == COILS { LAST.0 } else { FARADS });
        let beside = |i: usize| if i == COILS { 1.0 / LAST.1 } else { DIVIDERS.get(i).map_or(0.0, |(a, b)| 1.0 / (a + b)) };
        // at every place: 1 over what it conducts with all that lies beyond it
        let down = [1e9, 1.0 / GROUND_OHMS].map(|source| {
            let mut d = [0.0; COILS + 1];
            for i in (0..=COILS).rev() {
                let mut g = farads[i] + beside(i);
                if i < COILS { g += conducts - conducts * conducts * d[i + 1] }
                g += if i > 0 { conducts } else { source };
                d[i] = 1.0 / g;
            }
            d
        });
        Self { volts: [0.0; COILS + 1], coil: [0.0; COILS], charge: [0.0; COILS + 1], conducts, keeps, farads, down, open: 0, ground: 0.0 }
    }
    /// Whether the line's ground is open.
    pub fn open(&mut self, open: bool) { self.open = open as usize }
    #[inline]
    pub fn process(&mut self, volts: f64) {
        let g = self.conducts;
        let d = &self.down[self.open];
        // `coil` is what flows on by itself, towards the far end
        let mut sum = [0.0; COILS + 1];
        for i in (0..=COILS).rev() {
            let mut s = self.charge[i];
            if i > 0 { s += self.coil[i - 1] }
            if i < COILS { s += g * d[i + 1] * sum[i + 1] - self.coil[i] }
            sum[i] = s;
        }
        let source = if self.open == 1 { 1.0 / GROUND_OHMS } else { 1e9 };
        self.volts[0] = (sum[0] + source * volts) * d[0];
        for i in 1..=COILS { self.volts[i] = (sum[i] + g * self.volts[i - 1]) * d[i] }
        for i in 0..COILS {
            let across = self.volts[i] - self.volts[i + 1];
            let now = g * across + self.coil[i];
            // the wire has its share of the volts
            self.coil[i] = g * across + self.keeps * now;
        }
        for i in 1..=COILS { self.charge[i] = 2.0 * self.farads[i] * self.volts[i] - self.charge[i] }
        self.ground = if self.open == 1 { volts - self.volts[0] } else { 0.0 };
    }
    /// The volts at one of the scanner's plates, for a setting from 0 to 2.
    #[inline]
    pub fn plate(&self, setting: usize, plate: usize) -> f64 {
        self.at(TAPS[setting][plate])
    }
    /// The volts at a place on the line, from 0 to 18, behind its divider.
    #[inline]
    pub fn at(&self, at: usize) -> f64 {
        self.ground + self.volts[at] * DIVIDERS.get(at).map_or(1.0, |(a, b)| b / (a + b))
    }
    /// What the rotor picks up at `turn`, from 0 to 1: it goes up the plates and down again, and always faces two.
    #[inline]
    pub fn scan(&self, setting: usize, turn: f64) -> f64 {
        let at = turn * 16.0;
        let i = at as usize;
        let plate = |i: usize| { let i = i % 16; if i <= 8 { i } else { 16 - i } };
        let (a, b) = (self.plate(setting, plate(i)), self.plate(setting, plate(i + 1)));
        a + (at - i as f64) * (b - a)
    }
    pub fn clear(&mut self) {
        (self.volts, self.coil, self.charge, self.ground) = ([0.0; COILS + 1], [0.0; COILS], [0.0; COILS + 1], 0.0);
    }
}
