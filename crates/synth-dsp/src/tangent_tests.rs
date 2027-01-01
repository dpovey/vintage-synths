use super::*;
use crate::{Noise, circuit::GROUND, solver::{Pentode, Triode}};

const RATE: f64 = 96_000.0;
/// A triode and a pentode behind it, with a volume control between them and feedback round both.
fn amplifier() -> (Circuit, [In; 2], [Out; 2], Which) {
    let mut c = Circuit::default();
    let (supply, input) = (c.source(), c.source());
    let [g, grid, plate, cathode, next, pot, end, shared, screen, out] = std::array::from_fn(|_| c.node());
    c.capacitor(input, g, 0.1e-6);
    c.resistor(g, GROUND, 1e6);
    c.resistor(g, grid, 10e3);
    c.triode(grid, plate, cathode, Triode::AX7, 1.0);
    c.resistor(supply, plate, 220e3);
    c.resistor(cathode, GROUND, 1.5e3);
    c.capacitor(cathode, GROUND, 25e-6);
    c.capacitor(plate, pot, 0.022e-6);
    c.resistor(pot, GROUND, 470e3);
    let volume = c.swept(pot, GROUND, 1e6);
    c.resistor(pot, next, 4.7e3);
    c.pentode(next, screen, end, shared, Pentode::AQ5);
    c.resistor(supply, screen, 2.2e3);
    c.capacitor(screen, GROUND, 10e-6);
    c.resistor(shared, GROUND, 680.0);
    c.resistor(supply, end, 5e3);
    c.capacitor(end, out, 1e-6);
    c.resistor(out, GROUND, 100e3);
    c.resistor(out, cathode, 100e3);
    (c, [In::Volts(supply), In::Volts(input)], [Out::Volts(out, GROUND), Out::Volts(pot, GROUND)], volume)
}
const GIVEN: [f64; 2] = [275.0, 0.0];
type Small = Tangent<14, 1, 2>;
fn both() -> (Small, Steps<1>, Which) {
    let (c, inputs, outputs, volume) = amplifier();
    (Small::new(&c, &inputs, &GIVEN, [1], outputs, RATE).unwrap(), Steps::at_rest(None, &c, &inputs, &outputs, RATE, &GIVEN).unwrap(), volume)
}
fn db(x: f64) -> f64 { 20.0 * x.max(1e-15).log10() }

/// From a millivolt to far beyond what either valve can follow, and with the volume moving: the same as the solver.
#[test]
fn it_is_as_the_solver() {
    for volts in [1e-3, 0.01, 0.1, 1.0, 10.0] {
        let (mut a, mut b, volume) = both();
        // the solver gives whole volts
        b.process();
        let rest = b.output(0)[0];
        let (mut off, mut all, mut n) = (0.0, 0.0, Noise::new(3));
        for i in 0..96_000 {
            let t = i as f64 / RATE;
            let x = volts * ([110.0, 138.6, 1760.0].iter().map(|f| (std::f64::consts::TAU * f * t).sin()).sum::<f64>() / 3.0 + 0.1 * n.next() as f64);
            if i % 4800 == 0 { let s = 1e-6 * (1 + i / 4800) as f64; a.size(volume, s); b.size(volume, 0, s) }
            b.input(1, 0, x);
            b.process();
            let (y, z) = (a.process([x]), b.output(0)[0] - rest);
            (off, all) = (off + (y[0] - z).powi(2), all + z * z);
        }
        let far = db((off / all).sqrt());
        println!("{volts} V: {far:.1} dB below the sound; missed {} and {}", a.missed, b.missed);
        assert!(far < -90.0 && a.missed == 0);
    }
}
/// Silence is nothing at all, and after a reset it is as new.
#[test]
fn it_rests() {
    let (mut a, _, volume) = both();
    for _ in 0..100 { assert_eq!(a.process([0.0]), [0.0; 2]) }
    a.size(volume, 3e-6);
    let play = |a: &mut Small| -> Vec<f64> { (0..2000).map(|i| a.process([0.3 * (i as f64 * 0.07).sin()])[0]).collect() };
    let first = play(&mut a);
    a.reset();
    assert!(a.process([0.0]) == [0.0; 2] && { a.reset(); play(&mut a) } == first);
}
/// What is no number stays for one sample only: whoever sends it has to see to the rest.
#[test]
fn it_goes_on() {
    let (mut a, _, _) = both();
    let mut n = Noise::new(1);
    for _ in 0..20_000 { let y = a.process([1e4 * n.next() as f64]); assert!(y.iter().all(|y| y.is_finite())) }
    println!("{} samples of 10 kV of noise missed", a.missed);
}
