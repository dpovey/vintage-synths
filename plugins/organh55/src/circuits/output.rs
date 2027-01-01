//! From the expression pedal to the line: V4's second half, the tone control and V3's second half, whose transformer feeds the loudspeaker cabinet.
//!
//! The pedal turns the moving plate of a capacitor between two fixed ones, which hang on the ladder's top and its foot. What it faces of both together stays the same.

use super::{AX7_PF, BH7_PF, CATHODE_V, SUPPLY_V};
use synth_dsp::{
    circuit::{Circuit, GROUND},
    solver::{In, Out, Triode, Which},
    tangent::Tangent,
};

/// All of the pedal's capacitor, and how much of it faces the ladder's top with the pedal up, a quarter, half, three quarters and all the way down: fitted to four curves that
/// were measured on an AO-28, to 0.7 dB. Only the shares are certain; the whole was assumed.
const PEDAL: f64 = 200e-12;
const SHARES: [f64; 5] = [0.011, 0.069, 0.361, 0.58, 0.767];
/// C22, the trimmer that sets the organ's loudness at the factory. Its range is 24 to 90 pF; with this, four drawbars on one key give 4.5 V, where the shops aim at 3 to 5.
const TRIMMER: f64 = 75e-12;
/// T3: turns, what its primary holds, its wire, and what leaks between its windings: the last two behind the same measured curves.
pub const TURNS: f64 = 7.07;
const PRIMARY: f64 = 33.0;
const WIRE: f64 = 500.0;
const LEAK: f64 = 0.41;
/// The line: between both of its ends.
pub const LINE: f64 = 200.0;
const TONE: f64 = 300e3;

/// How much of the moving plate faces the ladder's top. The pedal goes from 0 to 1.
pub fn share(pedal: f64) -> f64 {
    let at = pedal.clamp(0.0, 1.0) * 4.0;
    let i = (at as usize).min(3);
    SHARES[i] + (at - i as f64) * (SHARES[i + 1] - SHARES[i])
}

struct Moves { soft: Which, tone: [Which; 2] }
fn circuit() -> (Circuit, [In; 4], [Out; 1], Moves) {
    let mut c = Circuit::default();
    let (supply, last, shared, input) = (c.source(), c.source(), c.source(), c.source());
    let [grid, plate, e, half, f] = std::array::from_fn(|_| c.node());
    c.capacitor(input, grid, PEDAL);
    c.resistor(grid, GROUND, 3.3e6);
    c.capacitor(e, grid, TRIMMER);
    c.capacitor(grid, plate, AX7_PF[0]);
    c.capacitor(grid, shared, AX7_PF[1]);
    c.resistor(supply, plate, 330e3);
    c.triode(grid, plate, shared, Triode::AX7, 1.0);
    c.capacitor(plate, e, 0.033e-6);
    // VOLUME: with the switch open, SOFT
    c.resistor(e, half, 270e3);
    c.resistor(half, GROUND, 390e3);
    c.resistor(half, f, 330e3);
    c.capacitor(e, f, 82e-12);
    let soft = c.swept(e, f, 10.0);

    let [grid, below, t2, plate, cathode, core] = std::array::from_fn(|_| c.node());
    let tone = [c.swept(f, grid, 0.18 * TONE), c.swept(grid, below, 0.82 * TONE)];
    c.resistor(below, t2, 100e3);
    c.capacitor(t2, GROUND, 1000e-12);
    c.capacitor(grid, plate, BH7_PF[0]);
    c.capacitor(grid, cathode, BH7_PF[1]);
    c.triode(grid, plate, cathode, Triode::BH7, 1.0);
    c.resistor(cathode, GROUND, 1.2e3);
    c.capacitor(cathode, GROUND, 30e-6);
    c.resistor(last, core, WIRE);
    c.inductor(core, plate, PRIMARY);
    // the line's load, as the primary sees it, behind what leaks
    let line = c.node();
    c.inductor(plate, line, LEAK);
    c.resistor(line, core, LINE * TURNS * TURNS);
    (c, [In::Volts(supply), In::Volts(last), In::Volts(shared), In::Volts(input)], [Out::Volts(line, core)], Moves { soft, tone })
}
const GIVEN: [f64; 4] = [SUPPLY_V, 290.0, CATHODE_V, 0.0];

pub struct Output {
    /// Twelve capacitors and coils, four currents of its valves, and what comes out.
    pub solved: Tangent<18, 1, 1>,
    moves: Moves,
    share: f64,
}
impl Output {
    pub fn new(rate: f64) -> Self {
        let (c, inputs, outputs, moves) = circuit();
        Self { solved: Tangent::new(&c, &inputs, &GIVEN, [3], outputs, rate).expect("every node is held"), moves, share: share(1.0) }
    }
    /// The tone control from 0 to 1, and the VOLUME tablet.
    pub fn slide(&mut self, tone: f64, soft: bool) {
        let tone = tone.clamp(0.0, 1.0) * TONE;
        for (which, ohms) in self.moves.tone.into_iter().zip([TONE - tone, tone]) { self.solved.size(which, 1.0 / (ohms + 1e3)) }
        self.solved.size(self.moves.soft, if soft { 1e-9 } else { 0.1 });
    }
    /// What `share` gives for the pedal.
    #[inline]
    pub fn press(&mut self, share: f64) { self.share = share }
    /// From the volts at the top and the foot of the ladder to those on the line.
    #[inline]
    pub fn process(&mut self, [top, foot]: [f64; 2]) -> f64 {
        self.solved.process([self.share * top + (1.0 - self.share) * foot])[0] * (1.0 / TURNS)
    }
    /// The same by the solver, at TONE 0.82.
    #[cfg(test)]
    pub fn whole(rate: f64) -> synth_dsp::steps::Steps<1> {
        let (c, inputs, outputs, moves) = circuit();
        let mut it = synth_dsp::steps::Steps::at_rest(None, &c, &inputs, &outputs, rate, &GIVEN).unwrap();
        for (which, ohms) in moves.tone.into_iter().zip([0.18 * TONE, 0.82 * TONE]) { it.size(which, 0, 1.0 / (ohms + 1e3)) }
        it.size(moves.soft, 0, 0.1);
        it
    }
    #[cfg(test)]
    pub fn netlist() -> String {
        let (c, inputs, outputs, _) = circuit();
        c.netlist(&inputs, &outputs, &GIVEN)
    }
}
