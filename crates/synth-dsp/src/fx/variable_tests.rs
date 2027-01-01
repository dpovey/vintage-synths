use super::circuit::{self, Limiter};
use crate::bench;

const DBM: f64 = 0.7746;
fn db(x: f64) -> f64 { 20.0 * x.log10() }
/// A tone so many dBm loud at the attenuator, which takes `loss` dB, as the generator's own volts behind it.
fn volts(dbm: f64, loss: f64) -> f64 { 2.0 * DBM * 2f64.sqrt() * 10f64.powf((dbm - loss) / 20.0) }
/// The last part of a tone: its level in dBm and its harmonics from the second on, in percent together.
fn heard(y: &[f64], rate: f64, hz: f64) -> [f64; 2] {
    let n = (rate / hz * 20.0).round() as usize;
    let y = &y[y.len() - n..];
    let part = |k: f64| {
        let w = std::f64::consts::TAU * hz * k / rate;
        let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (w * i as f64).sin_cos(); (a + y * s, b + y * c) });
        2.0 * a.hypot(b) / n as f64
    };
    let first = part(1.0);
    [db(first / 2f64.sqrt() / DBM), 100.0 * (2..8).map(|k| part(k as f64).powi(2)).sum::<f64>().sqrt() / first]
}
/// Level, distortion and control volts after each of some levels in, 60 ms each.
fn stairs(rate: f64, levels: &[f64], loss: f64, ac: f64, dc: f64) -> Vec<[f64; 3]> {
    let mut it = Limiter::new(rate);
    for l in 0..2 { it.turn(l, ac, dc, 0) }
    for _ in 0..(0.4 * rate) as usize { it.process([0.0; 2]); }
    let mut i = 0usize;
    levels.iter().map(|level| {
        let a = volts(*level, loss);
        let y: Vec<f64> = (0..(0.06 * rate) as usize).map(|_| { i += 1; it.process([a * (std::f64::consts::TAU * 1000.0 * i as f64 / rate).sin(); 2])[0] }).collect();
        let [level, bent] = heard(&y, rate, 1000.0);
        println!("   {level:.2} dBm, {bent:.2} %, {:.1} V, {:?}", it.line[0], it.troubles());
        [level, bent, it.line[0]]
    }).collect()
}
#[test]
fn the_code_is_that_of_the_stage() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/variable_written/stage.rs"), "variable_circuit.rs", |rate| circuit::bare(rate).0);
}
#[test]
fn the_code_is_that_of_the_control_amplifier() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/variable_written/control.rs"), "variable_circuit.rs", |rate| circuit::bare(rate).1);
}
#[test]
fn it_limits_as_ngspice_says() {
    println!("without");
    stairs(96e3, &[-10.0], 0.0, 0.0, 0.6);
    for (curve, ac, dc) in [(2, 0.36, 1.0), (3, 1.0, 0.598), (4, 1.0, 0.92), (5, 1.0, 0.12)] { println!("curve {curve}"); stairs(96e3, &[0.0, 5.0, 10.0, 15.0, 20.0, 25.0], 12.1, ac, dc); }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_variable_costs() {
    for rate in [96e3] {
        for (name, level, ac, dc) in [("silence", -200.0, 1.0, 0.6), ("a tone, not limited", 0.0, 0.0, 0.6), ("a tone, limited by 10 dB", 15.0, 1.0, 0.6), ("far too loud", 40.0, 1.0, 0.6)] {
            let mut it = Limiter::new(rate);
            for l in 0..2 { it.turn(l, ac, dc, 0) }
            let a = volts(level, 12.1);
            let (mut best, mut rounds) = (f64::MAX, [0, 0]);
            for k in 0..20 {
                let t = std::time::Instant::now();
                for i in 0..9600 { std::hint::black_box(it.process([0.5, 0.45].map(|s| a * s * ((i as f64 * 0.05).sin() + (i as f64 * 0.0831).sin())))); if k == 19 { rounds[0] += it.stage.rounds; rounds[1] += it.control.rounds } }
                best = best.min(t.elapsed().as_secs_f64());
            }
            // each circuit by itself, with the last input standing
            let alone = |f: &mut dyn FnMut()| (0..20).map(|_| { let t = std::time::Instant::now(); for _ in 0..9600 { f() } t.elapsed().as_secs_f64() }).fold(f64::MAX, f64::min) * 1e3;
            let mut copy = it.clone();
            println!("one round each: the sound path {:.1} %, the control amplifier {:.1} %; {:?} and {:?} sums", alone(&mut || copy.stage.process()), alone(&mut || it.control.process()), it.stage.count(), it.control.count());
            println!("{name}: {:.1} % of a core; rounds {:.2} and {:.2}; {:?}", best * 1e3, rounds[0] as f64 / 9600.0, rounds[1] as f64 / 9600.0, it.troubles());
        }
    }
}
/// Levels and control volts for high tones, limited.
#[test]
fn high_tones_are_limited_too() {
    for hz in [5e3, 10e3, 15e3, 20e3] {
        for rate in [96e3, 384e3] {
            let mut it = Limiter::new(rate);
            for l in 0..2 { it.turn(l, 1.0, 0.6, 0) }
            let a = volts(15.0, 12.1);
            let y: Vec<f64> = (0..(0.1 * rate) as usize).map(|i| it.process([a * (std::f64::consts::TAU * hz * i as f64 / rate).sin(); 2])[0]).collect();
            println!("{hz} Hz at {rate}: {:.2?}, {:.3} V, {:?}", heard(&y, rate, hz), it.line[0], it.troubles());
            if hz == 15e3 && rate == 96e3 {
                for k in 0..40 {
                    let x = [a * (std::f64::consts::TAU * hz * (9600 + k) as f64 / rate).sin(); 2];
                    let y = it.process(x)[0];
                    println!("  {:.4} {:.4} | {:.3} {:.3} | {:.3}", x[0], y, it.stage.output(1)[0], it.stage.output(2)[0], it.line[0]);
                }
            }
        }
    }
}
