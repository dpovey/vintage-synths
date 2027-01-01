//! Where everything meets: the matching transformer of the manual that has no vibrato into V1, and with it the scanner's sound and the percussion's into V4. Both amplify
//! by what leads back from their plates, so what comes in is a current. Then the ladder of resistors and capacitors before the expression pedal.

use super::{AX7_PF, CATHODE_V, Load, SUPPLY_V, Ways, ways};
use synth_dsp::{
    circuit::{Circuit, GROUND},
    solver::{In, Out, Pentode, Triode},
    tangent::Tangent,
};

/// Between the scanner's rotor and the plates it faces. No source has it. This makes the organ as loud with vibrato as without at 500 Hz, which the service manual's
/// gains ask for.
const SCANNER: f64 = 30e-12;
/// What the pedal's moving plate takes from the ladder's foot, on average.
const PEDAL: f64 = 100e-12;

fn circuit() -> (Circuit, [In; 6], [Out; 2], Ways) {
    let mut c = Circuit::default();
    let (supply, cathode, scan, drum) = (c.source(), c.source(), c.source(), c.source());
    let a = c.node();
    let (ways, low) = ways(&mut c, a);

    // V1, a 6AU6
    let [grid, plate, screen, back, shelf] = std::array::from_fn(|_| c.node());
    c.resistor(a, GROUND, 270e3);
    c.resistor(a, grid, 47e3);
    c.capacitor(grid, cathode, 100e-12 + 5.5e-12);
    c.resistor(supply, screen, 2.2e6);
    c.capacitor(screen, GROUND, 0.33e-6);
    c.resistor(supply, plate, 470e3);
    c.pentode(grid, screen, plate, cathode, Pentode::AU6);
    c.capacitor(plate, back, 0.01e-6);
    c.resistor(back, a, 10e6);
    c.resistor(a, shelf, 1.8e6);
    c.capacitor(shelf, back, 39e-12);

    // the meeting point, and V4's first half
    let [m, meet, grid, plate] = std::array::from_fn(|_| c.node());
    c.resistor(back, m, 820e3);
    c.resistor(m, GROUND, 3.9e6);
    c.capacitor(m, meet, 30e-12);
    c.capacitor(scan, meet, SCANNER);
    c.capacitor(drum, meet, 150e-12);
    c.resistor(meet, GROUND, 1.8e6);
    c.resistor(meet, grid, 270e3);
    c.capacitor(plate, meet, 51e-12);
    c.capacitor(grid, plate, AX7_PF[0]);
    c.capacitor(grid, cathode, AX7_PF[1]);
    c.resistor(supply, plate, 330e3);
    c.triode(grid, plate, cathode, Triode::AX7, 1.0);

    // the ladder
    let [top, n1, x1, foot, x2] = std::array::from_fn(|_| c.node());
    c.capacitor(plate, top, 0.033e-6);
    c.resistor(top, n1, 1.8e6);
    c.capacitor(top, n1, 220e-12);
    c.resistor(n1, x1, 68e3);
    c.capacitor(x1, GROUND, 2200e-12);
    c.resistor(n1, foot, 1.8e6);
    c.capacitor(n1, foot, 220e-12);
    c.resistor(foot, x2, 68e3);
    c.capacitor(x2, GROUND, 1000e-12);
    c.resistor(foot, GROUND, 15e6);
    c.capacitor(foot, GROUND, PEDAL);
    let inputs = [In::Volts(supply), In::Volts(cathode), In::Amps(a), In::Amps(low), In::Volts(scan), In::Volts(drum)];
    (c, inputs, [Out::Volts(top, GROUND), Out::Volts(foot, GROUND)], ways)
}
const GIVEN: [f64; 6] = [SUPPLY_V, CATHODE_V, 0.0, 0.0, 0.0, 0.0];

pub struct Mixer {
    /// 18 capacitors, five currents of its valves, and two volts that come out.
    pub solved: Tangent<26, 4, 2>,
    ways: Ways,
}
impl Mixer {
    pub fn new(rate: f64) -> Self {
        let (c, inputs, outputs, ways) = circuit();
        Self { solved: Tangent::new(&c, &inputs, &GIVEN, [2, 3, 4, 5], outputs, rate).expect("every node is held"), ways }
    }
    pub fn slide(&mut self, load: Load) { self.ways.slide(&mut self.solved, load) }
    /// From the amperes of the manual's drawbars and the pedals', and the scanner's and the percussion's volts, to the volts at the top and the foot of the ladder.
    #[inline]
    pub fn process(&mut self, bars: f64, pedals: f64, scan: f64, drum: f64) -> [f64; 2] {
        self.solved.process([bars + pedals, -bars, scan, drum])
    }
    /// The same by the solver, to compare with.
    #[cfg(test)]
    pub fn whole(rate: f64, load: Load) -> synth_dsp::steps::Steps<1> {
        let (c, inputs, outputs, ways) = circuit();
        let mut it = synth_dsp::steps::Steps::at_rest(None, &c, &inputs, &outputs, rate, &GIVEN).unwrap();
        for (which, x) in ways.sizes(load) { it.size(which, 0, x) }
        it
    }
    #[cfg(test)]
    pub fn netlist(load: Load) -> String {
        let (mut c, inputs, outputs, ways) = circuit();
        for (which, x) in ways.sizes(load) { c.resize(which, x) }
        c.netlist(&inputs, &outputs, &GIVEN)
    }
}
