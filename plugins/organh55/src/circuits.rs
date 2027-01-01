//! The organ's circuits, from Hammond's service manual for the B-3 and C-3. `notes/organ-h55.md` says where each value is from.
//! Each runs at twice the host's rate. Where one drives the next and feels nothing of it, they are solved apart.
pub mod mixer;
mod mixer_code;
pub mod output;
mod output_code;
pub mod percussion;
mod percussion_code;
mod strike_code;
pub mod vibrato;
mod vibrato_code;

/// The supplies, as the drawing prints them.
pub const SUPPLY_V: f64 = 280.0;
/// The cathodes of the three valves that share one resistor and 30 uF rest here, and stay: two thirds of what flows there is from valves at 0.1 mA or less.
pub const CATHODE_V: f64 = 1.78;
/// Between a 12AX7's grid and plate, and grid and cathode, from its data sheet; and the same for half a 12BH7.
pub const AX7_PF: [f64; 2] = [1.7e-12, 1.6e-12];
pub const BH7_PF: [f64; 2] = [2.6e-12, 3.2e-12];

use synth_dsp::{
    circuit::{Circuit, GROUND, Node},
    solver::Which,
    steps::Steps,
};

/// The matching transformer's secondary, in turns; each drawbar has up to 64.
pub const SECONDARY: f64 = 30_500.0;
/// R1, which percussion puts in the way of the drawbars unless it is set to SOFT; and the stray capacitance across it, assumed: a shielded lead and the winding.
const R1: f64 = 3.9e6;
const STRAY: f64 = 1e-9;

/// What the drawbars bring to one of the two channels: the manual's transformer, whose lower end percussion lifts off the ground, and the pedals'.
pub struct Ways { bars: Which, lifted: Which, pedals: Which }
/// Gives the lower end as well.
fn ways(c: &mut Circuit, a: Node) -> (Ways, Node) {
    let low = c.node();
    let bars = c.swept(a, low, 1e6);
    c.resistor(a, low, 1e6);
    c.capacitor(a, low, 470e-12);
    let lifted = c.swept(low, GROUND, 100.0);
    c.resistor(low, GROUND, R1);
    c.capacitor(low, GROUND, STRAY);
    // the pedals have a transformer like it, whose own resistor and capacitor are left out
    (Ways { bars, lifted, pedals: c.swept(a, GROUND, 1e9) }, low)
}
/// What is on one channel at a time.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Load {
    /// Siemens of the closed contacts, seen from the secondary.
    pub bars: f64,
    pub pedals: f64,
    /// Percussion is on, and not SOFT.
    pub lifted: bool,
}
impl Default for Load {
    fn default() -> Self { Self { bars: 1e-6, pedals: 0.0, lifted: false } }
}
impl Ways {
    fn sizes(&self, l: Load) -> [(Which, f64); 3] {
        [(self.bars, l.bars.max(1e-9)), (self.lifted, if l.lifted { 1e-10 } else { 1e-2 }), (self.pedals, l.pedals.max(1e-9))]
    }
    fn slide(&self, steps: &mut Steps<1>, l: Load) { for (which, x) in self.sizes(l) { steps.size(which, 0, x) } }
}

#[cfg(test)]
mod tests;
