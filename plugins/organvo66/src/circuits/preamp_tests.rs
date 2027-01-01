use super::*;
use std::f64::consts::TAU;
use synth_dsp::bench;

/// `WRITE=1 cargo test -p organvo66 the_code_is` after a change to the circuit or to the solver's `steps`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/circuits/preamp_code.rs"), "preamp.rs", |rate| Preamp::new(rate).steps);
}
fn db(x: f64) -> f64 { 20.0 * x.log10() }
const RATE: f64 = 96_000.0;
/// Volts of the first harmonics at the second output (0) or the first (1), for volts behind 1.5 k on one drawbar, as `scripts/organ_circuit.py` does it.
fn tone(feet: usize, tone: [usize; 2], volts: f64, hz: f64, out: usize) -> [f64; 4] {
    let mut p = Preamp::new(RATE);
    let ([share, ..], beside) = footage([(feet, 1.0 / 1.5e3), (0, 0.0), (0, 0.0), (0, 0.0)]);
    let y = bench::harmonics(RATE, hz, volts, if volts > 0.1 { 2.0 } else { 0.5 }, |x| { p.slide(beside, tone, 0.5); p.process(x / 1.5e3 * share); p.steps.output(out)[0] });
    assert_eq!(p.steps.missed, 0);
    y
}
/// The numbers are those that `scripts/organ_circuit.py tone` prints.
#[test]
fn it_answers_as_ngspice_does() {
    const HERTZ: [f64; 9] = [50.0, 100.0, 200.0, 400.0, 800.0, 1600.0, 3200.0, 6400.0, 12800.0];
    for (name, feet, at, theirs) in [
        ("flutes", 8, [8, 0], [21.92, 21.54, 20.27, 16.92, 10.63, 1.50, -9.50, -21.24, -33.20]),
        ("reeds", 8, [0, 8], [19.75, 19.72, 19.64, 19.51, 19.40, 19.32, 19.29, 19.29, 19.28]),
        ("both", 8, [8, 8], [26.80, 26.44, 25.24, 22.31, 18.80, 18.30, 18.80, 19.01, 19.06]),
        ("both at 4", 8, [4, 4], [10.94, 10.50, 9.07, 5.78, 1.98, 1.31, 1.75, 1.93, 1.98]),
        ("feet at 4", 4, [8, 8], [3.57, 3.22, 2.03, -0.87, -4.36, -4.85, -4.34, -4.13, -4.08]),
        ("feet at 1", 1, [8, 8], [-2.64, -2.99, -4.18, -7.09, -10.58, -11.06, -10.56, -10.35, -10.29]),
    ] {
        for (hz, theirs) in HERTZ.into_iter().zip(theirs) {
            let ours = db(tone(feet, at, 1e-3, hz, 0)[0] * 1e3);
            println!("{name}, {hz} Hz: {ours:.2} dB, ngspice {theirs}");
            // the step of double the host's rate makes the flutes' highest harmonics softer, 50 dB below the others
            assert!((ours - theirs).abs() < if hz > 10e3 { 1.6 } else if hz > 5e3 { 0.5 } else { 0.1 });
        }
    }
}
/// The numbers are those that `scripts/organ_circuit.py loud` prints: volts of the first harmonic, and the next three below it, at both outputs.
#[test]
fn it_runs_out_of_volts_as_in_ngspice() {
    for (at, hz, volts, first, second) in [
        ([8, 8], 400.0, 0.05, [0.1981, -47.8, -75.0, -101.6], [0.6501, -46.9, -66.7, -89.4]), ([8, 8], 400.0, 0.2, [0.7839, -34.3, -49.0, -63.1], [2.5076, -30.9, -38.6, -48.5]),
        ([8, 8], 400.0, 0.5, [1.6353, -15.8, -23.9, -37.0], [3.6946, -13.5, -18.8, -38.7]), ([8, 8], 400.0, 2.0, [2.0096, -2.6, -11.6, -30.9], [3.4763, -11.2, -12.3, -19.2]),
        ([8, 0], 200.0, 0.5, [1.7599, -18.7, -25.8, -34.9], [3.6601, -19.2, -19.1, -33.3]), ([0, 8], 1000.0, 0.5, [1.7707, -18.8, -25.6, -34.1], [3.4128, -32.2, -17.2, -42.3]),
        ([4, 4], 400.0, 1.0, [2.3593, -8.3, -26.0, -24.8], [1.1207, -12.5, -29.3, -29.1]),
    ] {
        for (out, theirs) in [(1, first), (0, second)] {
            let y = tone(8, at, volts, hz, out);
            let ours = [y[0], db(y[1] / y[0]), db(y[2] / y[0]), db(y[3] / y[0])];
            println!("{at:?}, {hz} Hz, {volts} V, output {}: {ours:.3?}, ngspice {theirs:?}", 2 - out);
            assert!((ours[0] / theirs[0] - 1.0).abs() < 0.01);
            for i in 1..4 { if theirs[i] > -70.0 { assert!((ours[i] - theirs[i]).abs() < 1.0) } }
        }
    }
}
/// `scripts/organ_circuit.py wiring` asks for it, and compares it with its own.
#[test]
fn netlist() {
    let (c, inputs, outputs, _) = circuit();
    bench::hand_over(&c.netlist(&inputs, &outputs, &[0.0, SUPPLY_V]));
}
#[test]
fn a_microvolt_is_not_heard() {
    let play = |nudge: f64| {
        let mut p = Preamp::new(RATE);
        (0..48_000).map(|i| {
            p.slide(1e-3, [8, 8], 0.5);
            p.process(3e-4 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge * 1e-3 } else { 0.0 })
        }).collect::<Vec<_>>()
    };
    let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    println!("{most:.1e} V");
    assert!(most < 1e-4);
}
/// Noise as from hundreds of keys, with every drawbar jumping: it finds an answer to each sample, and rests again.
#[test]
fn nothing_throws_it_off() {
    let mut p = Preamp::new(RATE);
    let mut noise = synth_dsp::Noise::new(3);
    for i in 0..200_000 {
        let k = i / 500;
        let (_, beside) = footage([(k % 9, 1e-3 * (k % 7) as f64), (k * 5 % 9, 2e-4), (k * 7 % 9, 1e-5), (0, 0.0)]);
        p.slide(beside, [k * 4 % 9, k * 2 % 9], (k % 11) as f64 / 10.0);
        let y = p.process(2e-2 * noise.next() as f64);
        assert!(y.abs() < 12.0);
    }
    println!("strayed {}, missed {}", p.steps.strayed, p.steps.missed);
    assert_eq!(p.steps.missed, 0);
    p.clear();
    for _ in 0..1000 { p.slide(1e-3, [3, 5], 0.5); assert!(p.process(0.0).abs() < 1e-6) }
}
/// Moving the drawbars by themselves makes no sound: no steady volts lie on them.
#[test]
fn drawbars_slide_in_silence() {
    let mut p = Preamp::new(RATE);
    for i in 0..48_000 {
        let k = i / 700;
        p.slide(footage([(k % 9, 1e-4), (k * 5 % 9, 2e-4), (0, 0.0), (0, 0.0)]).1, [k * 4 % 9, k * 2 % 9], (k % 11) as f64 / 10.0);
        assert!(p.process(0.0).abs() < 1e-6);
    }
}
