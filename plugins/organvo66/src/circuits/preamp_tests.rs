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
        ("flutes", 8, [8, 0], [22.01, 21.64, 20.37, 17.03, 10.76, 1.63, -9.37, -21.11, -33.07]),
        ("reeds", 8, [0, 8], [19.84, 19.82, 19.75, 19.62, 19.51, 19.45, 19.42, 19.41, 19.41]),
        ("both", 8, [8, 8], [26.90, 26.54, 25.35, 22.43, 18.92, 18.43, 18.93, 19.14, 19.20]),
        ("both at 4", 8, [4, 4], [11.03, 10.59, 9.17, 5.89, 2.09, 1.43, 1.87, 2.05, 2.10]),
        ("feet at 4", 4, [8, 8], [3.63, 3.28, 2.10, -0.80, -4.28, -4.76, -4.25, -4.05, -3.99]),
        ("feet at 1", 1, [8, 8], [-2.58, -2.94, -4.12, -7.01, -10.50, -10.98, -10.47, -10.26, -10.20]),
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
        ([8, 8], 400.0, 0.05, [0.1995, -48.9, -76.6, -103.7], [0.6593, -47.9, -68.2, -91.3]), ([8, 8], 400.0, 0.2, [0.7911, -35.6, -50.8, -65.4], [2.5605, -32.4, -40.5, -50.8]),
        ([8, 8], 400.0, 0.5, [1.7067, -17.4, -24.8, -35.2], [3.9611, -13.8, -19.1, -39.5]), ([8, 8], 400.0, 2.0, [2.1872, -3.0, -12.7, -27.0], [3.7569, -11.2, -12.6, -19.6]),
        ([8, 0], 200.0, 0.5, [1.8257, -20.6, -27.5, -35.4], [3.9055, -19.3, -19.9, -33.0]), ([0, 8], 1000.0, 0.5, [1.8357, -20.9, -27.5, -35.0], [3.6510, -28.8, -18.7, -45.6]),
        ([4, 4], 400.0, 1.0, [2.4958, -9.0, -24.2, -26.5], [1.1942, -13.1, -27.8, -31.0]),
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
