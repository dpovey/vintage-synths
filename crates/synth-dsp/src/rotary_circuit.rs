//! The cabinet's amplifier, part by part, from Electro Music's drawing of the 122: two halves of a 12AU7 that both ends of the line drive, and two 6550s.
use crate::circuit::{Circuit, GROUND};
use crate::solver::{In, Out, Pentode, Triode, Which};
use crate::tangent::Tangent;

/// R2, across the line behind both resistors.
pub const VOLUME: f64 = 100e3;
/// The output transformer. The drawing names neither its turns nor its load: with 6.6 kOhm from plate to plate for 16 Ohm the pair gives the 40 W it was sold for.
const LOAD: f64 = 6.6e3;
const SPEAKERS: f64 = 16.0;
/// The square root of both.
pub const TURNS: f64 = 20.31;
/// Henries of half the primary, how much of them both halves share, and its wire: assumed, for 1 dB less at 30 Hz.
const HALF: (f64, f64, f64) = (10.0, 0.998, 70.0);

type Parts = (Circuit, [In; 5], [Out; 1], Which);
fn parts() -> Parts {
    let mut c = Circuit::default();
    let (up, down, low, screens, high) = (c.source(), c.source(), c.source(), c.source(), c.source());
    let [a, b, ga, gb, cathode, shared] = std::array::from_fn(|_| c.node());
    c.resistor(up, a, 10e3);
    c.resistor(down, b, 10e3);
    let volume = c.swept(a, b, VOLUME);
    c.capacitor(a, ga, 0.015e-6);
    c.capacitor(b, gb, 0.015e-6);
    c.capacitor(ga, gb, 0.001e-6);
    c.resistor(cathode, GROUND, 1.2e3);
    c.resistor(shared, GROUND, 150.0);
    c.capacitor(shared, GROUND, 200e-6);
    let [star, tap] = std::array::from_fn(|_| c.node());
    let (own, both) = (HALF.0, HALF.0 * HALF.1);
    let ends = [ga, gb].map(|grid| {
        let [plate, driven, back, end, inner] = std::array::from_fn(|_| c.node());
        c.resistor(grid, GROUND, 1e6);
        c.triode(grid, plate, cathode, Triode::AU7, 1.0);
        c.resistor(low, plate, 56e3);
        c.capacitor(plate, driven, 0.1e-6);
        c.resistor(driven, GROUND, 220e3);
        c.pentode(driven, screens, end, shared, Pentode::K6550);
        c.capacitor(end, back, 0.0047e-6);
        c.resistor(back, driven, 390e3);
        c.capacitor(end, GROUND, 0.0047e-6);
        // two halves of a coil that share their field are three coils, one of them of less than nothing
        c.resistor(end, inner, HALF.2);
        c.inductor(inner, star, own + both);
        inner
    });
    c.inductor(star, tap, -both);
    c.resistor(high, tap, 1.0);
    c.resistor(ends[0], ends[1], LOAD);
    (c, [In::Volts(up), In::Volts(down), In::Volts(low), In::Volts(screens), In::Volts(high)], [Out::Volts(ends[1], ends[0])], volume)
}
const GIVEN: [f64; 5] = [0.0, 0.0, 260.0, 310.0, 420.0];

/// 13 capacitors and coils, ten currents of its valves, and what comes out.
pub type Solved = Tangent<24, 2, 1>;
pub fn amplifier(rate: f64) -> (Solved, Which) {
    const { assert!(TURNS * TURNS > 0.999 * LOAD / SPEAKERS && TURNS * TURNS < 1.001 * LOAD / SPEAKERS) }
    let (c, inputs, outputs, volume) = parts();
    (Tangent::new(&c, &inputs, &GIVEN, [0, 1], outputs, rate).expect("every node is held"), volume)
}
/// The same by the solver, to compare with.
#[cfg(test)]
pub fn whole(rate: f64) -> (crate::steps::Steps<1>, Which) {
    let (c, inputs, outputs, volume) = parts();
    (crate::steps::Steps::at_rest(None, &c, &inputs, &outputs, rate, &GIVEN).unwrap(), volume)
}
#[cfg(test)]
pub fn netlist() -> String {
    let (c, inputs, outputs, _) = parts();
    c.netlist(&inputs, &outputs, &GIVEN)
}
