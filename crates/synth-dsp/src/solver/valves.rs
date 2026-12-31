//! Valves. What a cathode gives depends on one voltage: the grid's, and a share of the plate's, or in a pentode of the screen's. It opens softly there and then
//! grows by a power near 3/2.
//!
//! That is Norman Koren's equation (normankoren.com/Audio/Tubemodspice_article.html) with one change: how softly a valve opens is so many volts here, and in his a share of the
//! plate's. With his, a part would need two voltages. The published curves of a 12AX7A lie on one line this way.
//!
//! The values are fitted to points read off General Electric's data sheets: ET-T3030, ET-T985 and ET-T1288A. A valve differs from the next by more than a
//! tenth, and so do the makers' curves.
use super::{Curve, Which};
use crate::circuit::{Circuit, GROUND, Node};

/// `amperes` at one volt open; `gain`: how many of the plate's volts do as much as one of the grid's; `soft` and `early`, in volts, and `power` as in `Curve::Valve`;
/// `grid`: the ohms of a grid that is above the cathode.
#[derive(Clone, Copy, Debug)]
pub struct Triode {
    pub amperes: f64,
    pub gain: f64,
    pub soft: f64,
    pub early: f64,
    pub power: f64,
    pub grid: f64,
}
impl Triode {
    /// One half. 1 % of full scale from the sheet's 25 points. The grid's ohms are Koren's.
    pub const AX7: Self = Self { amperes: 1.1935e-3, gain: 98.794, soft: 0.3037, early: 0.4648, power: 1.4534, grid: 2000.0 };
    /// One half, for a plate at 75 to 200 V and up to 15 mA: 12 % from the sheet there. Its gain changes with the grid's volts, which this leaves out.
    pub const BH7: Self = Self { amperes: 1.496e-3, gain: 17.474, soft: 1.4703, early: 0.0, power: 1.4707, grid: 1000.0 };
}

/// The screen does here what the plate does in a triode. `share`: what it takes of the cathode's current; and it takes over from a plate within `knee` volts
/// of the cathode, which then gets less for each volt that it falls: `slope`, in siemens.
#[derive(Clone, Copy, Debug)]
pub struct Pentode {
    pub cathode: Triode,
    pub share: f64,
    pub slope: f64,
    pub knee: f64,
}
impl Pentode {
    /// For a screen at 50 to 120 V: 5 % from the sheet's plate currents there.
    pub const AQ5: Self = Self { cathode: Triode { amperes: 1.203e-3, gain: 8.4525, soft: 1.002, early: 0.0, power: 1.3364, grid: 1000.0 }, share: 0.09, slope: 1.1e-3, knee: 15.0 };
}

impl Circuit {
    /// The voltage that a valve goes by, at a node of its own.
    fn control(&mut self, grid: Node, helper: Node, cathode: Node, gain: f64) -> Node {
        let at = self.node();
        self.resistor(at, GROUND, 1.0);
        for (node, share) in [(grid, 1.0), (helper, 1.0 / gain), (cathode, -1.0 - 1.0 / gain)] { self.transistors.push((node, at, GROUND, -share)) }
        at
    }
    /// The plate's current and the grid's. Without the capacitance between its parts. `halves`: how many in parallel.
    pub fn triode(&mut self, grid: Node, plate: Node, cathode: Node, of: Triode, halves: f64) -> [Which; 2] {
        let at = self.control(grid, plate, cathode, of.gain);
        [
            self.bend(Curve::Valve(of.soft, of.early, of.power), (at, GROUND), vec![(plate, cathode, 1.0)], halves * of.amperes),
            self.bend(Curve::Valve(0.1, 0.0, 1.0), (grid, cathode), vec![(grid, cathode, 1.0)], halves / of.grid),
        ]
    }
    /// What the cathode gives, what the screen takes from a plate that is too low, and the grid's current.
    pub fn pentode(&mut self, grid: Node, screen: Node, plate: Node, cathode: Node, of: Pentode) -> [Which; 3] {
        let k = of.cathode;
        let at = self.control(grid, screen, cathode, k.gain);
        [
            self.bend(Curve::Valve(k.soft, k.early, k.power), (at, GROUND), vec![(plate, cathode, 1.0), (screen, cathode, of.share)], k.amperes),
            self.bend(Curve::Valve(4.0, of.knee, 1.0), (cathode, plate), vec![(screen, plate, 1.0)], of.slope),
            self.bend(Curve::Valve(0.3, 0.0, 1.0), (grid, cathode), vec![(grid, cathode, 1.0)], 1.0 / k.grid),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bench, solver::{In, Out}, steps::Steps};

    /// Each valve as an amplifier from 275 V: volts in, and the first five harmonics out.
    fn stage(which: &str) -> (Circuit, [In; 2], [Out; 1]) {
        let mut c = Circuit::default();
        let (input, supply, grid, plate, cathode) = (c.source(), c.source(), c.node(), c.node(), c.node());
        c.resistor(input, grid, 10e3);
        let (load, bias) = match which { "12AX7A" => (220e3, 1.5e3), "12BH7A" => (10e3, 1e3), _ => (22e3, 1e3) };
        c.resistor(supply, plate, load);
        c.resistor(cathode, GROUND, bias);
        c.capacitor(cathode, GROUND, 50e-6);
        match which {
            "12AX7A" => { c.triode(grid, plate, cathode, Triode::AX7, 1.0); }
            "12BH7A" => { c.triode(grid, plate, cathode, Triode::BH7, 1.0); }
            _ => {
                let screen = c.node();
                c.resistor(supply, screen, 220e3);
                c.capacitor(screen, GROUND, 1e-6);
                c.pentode(grid, screen, plate, cathode, Pentode::AQ5);
            }
        }
        (c, [In::Volts(input), In::Volts(supply)], [Out::Volts(plate, GROUND)])
    }
    #[test]
    fn netlist() {
        let (c, inputs, outputs) = stage(&std::env::var("VALVE").unwrap_or("12AX7A".into()));
        bench::hand_over(&c.netlist(&inputs, &outputs, &[0.0, 275.0]));
    }
    /// The numbers are ngspice's, with a netlist typed apart: `scripts/valve_stages.py`.
    #[test]
    fn stages_are_as_ngspice_has_them() {
        for (which, volts, rest, want) in STAGES {
            let (c, inputs, outputs) = stage(which);
            let rate = 384e3;
            let mut steps = Steps::<1>::at_rest(None, &c, &inputs, &outputs, rate, &[0.0, 275.0]).unwrap();
            steps.process();
            let still = steps.output(0)[0];
            assert!((still - rest).abs() < 0.02, "{which} rests at {still}, not {rest}");
            let got = bench::harmonics::<5>(rate, 1000.0, volts, 1.0, |x| { steps.input(0, 0, x); steps.process(); steps.output(0)[0] });
            assert_eq!(steps.missed, 0);
            println!("{which} {volts}: {got:.4?} for {want:.4?}, {} the slow way", steps.strayed);
            for (g, w) in got.iter().zip(want) { assert!((g - w).abs() < 2e-3 * want[0] && (w < 1e-2 * want[0] || (g / w - 1.0).abs() < 0.02), "{which} {volts}: {got:?} for {want:?}") }
        }
    }
    const STAGES: [(&str, f64, f64, [f64; 5]); 7] = [
        ("12AX7A", 0.1, 122.518, [7.3586, 0.0108, 0.0002, 0.0000, 0.0000]),
        ("12AX7A", 3.0, 122.518, [143.9390, 14.4878, 18.6806, 5.2351, 3.2786]),
        ("12BH7A", 1.0, 196.235, [11.4008, 0.0748, 0.0024, 0.0001, 0.0000]),
        ("12BH7A", 12.0, 196.235, [102.4865, 8.5902, 13.6893, 3.1038, 0.7904]),
        ("6AQ5A", 1.0, 99.379, [55.5219, 1.2499, 0.1675, 0.0797, 0.0604]),
        ("6AQ5A", 10.0, 99.379, [150.6988, 41.2649, 28.3576, 27.2478, 1.6267]),
        ("6AQ5A", 30.0, 99.379, [153.3961, 34.8111, 35.8216, 24.6703, 11.8797]),
    ];
}
