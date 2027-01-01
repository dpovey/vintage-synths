use super::*;
use crate::{bench, oversample::Doubled, steps::Steps};
use circuit::{BETA, held, oscillator};
use ninety::circuit::{Path, SHUT};
use std::f64::consts::TAU;

/// `fortyfive_written.rs` is the circuit's list of sums as code. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp fortyfive::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/fortyfive_written.rs"), "fortyfive_circuit.rs", |rate| held::steps(BETA, 0.1, rate));
}
/// `scripts/phase45_circuit.py wiring` asks for these, and compares them with its own.
#[test]
fn netlist_of_the_sound_path() {
    bench::hand_over(&held::netlist(0.1));
}
#[test]
fn netlist_of_the_oscillator() {
    bench::hand_over(&held::oscillator_netlist());
}
/// `scripts/fxmatch.py` plays it by this. What shuts the transistors is fixed: with the gates given above it, it changes nothing.
#[test]
fn plays() {
    bench::play(|job| {
        assert_eq!(job.knob("shut"), SHUT);
        let mut path = Path::of(held::steps(job.knob("beta"), job.knob("above"), job.rate), &[]);
        move |volts| path.process([volts; 2])[0]
    });
}

/// What the effect runs the circuit at, from a host at 48 kHz.
const RATE: f64 = 96_000.0;
fn db(x: f64) -> f64 {
    20.0 * x.log10()
}
fn rms(x: &[f32]) -> f64 {
    db((x.iter().map(|x| (x * x) as f64).sum::<f64>() / x.len() as f64).sqrt().max(1e-12))
}
fn most(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, x| m.max(x.abs()))
}
fn sine(sr: f64, hz: f64, loud: f64, seconds: f64) -> Vec<f32> {
    (0..(sr * seconds) as usize).map(|i| (loud * (TAU * hz * i as f64 / sr).sin()) as f32).collect()
}
fn through(p: &mut Ninety, speed: f32, x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    p.run(&[speed], &mut l, &mut right);
    l
}
/// The circuit with its gates held.
fn standing(above: f64, rate: f64) -> Path {
    Path::of(held::steps(BETA, above, rate), &[])
}
//TABLES
const CURVES: [(f64, [f64; 6]); 3] = [
    (0.02, [-2.57, -1.05, -8.4, 2.14, 2.95, 3.04]),
    (0.1, [-2.35, 1.53, -5.4, -0.54, 2.66, 3.0]),
    (0.3, [-2.29, 2.21, 1.41, -40.68, 1.08, 2.78]),
];
const TONES: [(f64, f64, f64, [f64; 5]); 15] = [
    (0.02, 200.0, 0.3, [0.1263, -26.9, -25.4, -41.3, -53.3]),
    (0.02, 1000.0, 0.1, [0.1256, -52.1, -47.9, -80.3, -83.1]),
    (0.02, 1000.0, 0.5, [0.5138, -40.7, -34.5, -67.2, -61.2]),
    (0.02, 1000.0, 1.0, [0.7276, -34.6, -33.4, -65.4, -43.9]),
    (0.02, 3000.0, 1.0, [1.3016, -53.8, -35.2, -75.4, -59.3]),
    (0.1, 200.0, 0.3, [0.2773, -46.9, -57.6, -92.0, -102.4]),
    (0.1, 1000.0, 0.1, [0.0940, -49.0, -100.0, -131.3, -131.5]),
    (0.1, 1000.0, 0.5, [0.4022, -37.7, -40.3, -70.7, -63.9]),
    (0.1, 1000.0, 1.0, [0.5338, -32.0, -43.9, -62.6, -42.4]),
    (0.1, 3000.0, 1.0, [1.2561, -52.3, -36.0, -75.2, -63.1]),
    (0.3, 200.0, 0.3, [0.3861, -83.7, -87.0, -128.9, -129.5]),
    (0.3, 1000.0, 0.1, [0.0009, -19.3, -75.2, -121.5, -126.9]),
    (0.3, 1000.0, 0.5, [0.0036, -3.2, -45.0, -87.9, -125.3]),
    (0.3, 1000.0, 1.0, [0.0428, -13.8, -17.2, -33.6, -29.4]),
    (0.3, 3000.0, 1.0, [1.0819, -49.0, -41.9, -79.7, -77.6]),
];
const SPEEDS: [(f64, f64, [f64; 4]); 5] = [
    (0.0, 7.7781, [3.159, 5.840, -2.0423, -1.8767]),
    (5000.0, 4.9657, [3.210, 5.789, -2.0757, -1.8431]),
    (20000.0, 2.4085, [3.262, 5.736, -2.1364, -1.7821]),
    (100000.0, 0.6506, [3.309, 5.690, -2.1927, -1.7257]),
    (500000.0, 0.1385, [3.329, 5.671, -2.2052, -1.7131]),
];
/// `scripts/phase45_circuit.py tested` prints these.
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    for (above, theirs) in CURVES {
        for (hz, theirs) in [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0].into_iter().zip(theirs) {
            let mut path = standing(above, 8.0 * RATE);
            let [first] = bench::harmonics(8.0 * RATE, hz, 1e-4, 1.0, |x| path.process([x; 2])[0]);
            let ours = db(first * 1e4);
            println!("{above} V, {hz} Hz: {ours:.2} dB, ngspice {theirs}");
            assert!((ours - theirs).abs() < if theirs < -9.0 { 0.5 } else { 0.05 });
        }
    }
    // the gates' volts above what shuts, hertz and volts in; volts of the first harmonic, and the second to the fifth below it
    for (above, hz, volts, theirs) in TONES {
        let mut path = standing(above, 4.0 * RATE);
        let y: [f64; 5] = bench::harmonics(4.0 * RATE, hz, volts, 1.0, |x| path.process([x; 2])[0]);
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        println!("{above} V, {hz} Hz, {volts} V: {:.4} {ours:.1?}, ngspice {theirs:?}, {:?}", y[0], path.troubles());
        // in a notch little comes out, so the least that is allowed goes by what went in
        assert!((y[0] - theirs[0]).abs() < 0.005 * theirs[0].max(0.2 * volts) && path.troubles()[1] == 0);
        for (ours, theirs) in ours.iter().zip(&theirs[1..]) { if *theirs > -60.0 { assert!((ours - theirs).abs() < 0.5) } }
    }
}

/// At 3 V the input's chip stops: ngspice has one there that is as fast as a TL072 and stops at once, 1 V from either end. With 1.5 V the first harmonic is 10 and 23 % smaller.
#[test]
fn the_input_stops_where_a_tl072_does() {
    for (hz, theirs) in [(200.0, [3.4224, -24.4, -27.3]), (1000.0, [0.9555, -19.2, -12.0])] {
        let mut path = standing(0.3, 4.0 * RATE);
        let y: [f64; 3] = bench::harmonics(4.0 * RATE, hz, 3.0, 1.0, |x| path.process([x; 2])[0]);
        let ours = [y[0], db(y[1] / y[0]), db(y[2] / y[0])];
        println!("{hz} Hz, 3 V: {ours:.4?}, ngspice {theirs:?}");
        assert!((ours[0] / theirs[0] - 1.0).abs() < 0.03 && (1..3).all(|k| (ours[k] - theirs[k]).abs() < 1.0) && path.troubles()[1] == 0);
    }
}

/// One turn at so many ohms, once it is settled: turns a second, the least and most volts of the capacitor and of the gates.
fn turn(rate: f64, ohms: f64) -> (f64, [f64; 4]) {
    let mut o = oscillator(rate, 1.0);
    let guess = 0.15 + 1.4e-5 * (7.5e3 + ohms);
    for _ in 0..(3.0 * guess * rate) as usize { o.step_at(ohms); }
    let x: Vec<[f64; 2]> = (0..(3.5 * guess * rate) as usize).map(|_| o.step_at(ohms)).collect();
    let ends = |k: usize| x.iter().fold([f64::MAX, f64::MIN], |[a, b], x| [a.min(x[k]), b.max(x[k])]);
    let ([a, b], [c, d]) = (ends(0), ends(1));
    let middle = 0.5 * (a + b);
    let ups: Vec<f64> = (1..x.len()).filter(|i| x[i - 1][0] < middle && x[*i][0] >= middle).map(|i| i as f64 - (x[i][0] - middle) / (x[i][0] - x[i - 1][0])).collect();
    (rate * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]), [a, b, c, d])
}
#[test]
#[ignore = "prints the table for `TURNS` of the circuit"]
fn how_fast_it_turns() {
    for ohms in [0.0, 1e3, 2e3, 4e3, 7e3, 12e3, 20e3, 35e3, 60e3, 100e3, 180e3, 300e3, 500e3] { println!("({ohms:?}, {:.4}),", turn(3000.0, ohms).0) }
}
#[test]
fn the_oscillator_is_the_one_that_ngspice_has() {
    // how often it is worked out: 2940 to 3041 a second at the usual sample rates
    for rate in [2900.0, 3200.0] {
        for (ohms, hz, ends) in SPEEDS {
            let (got, ours) = turn(rate, ohms);
            println!("{ohms} ohms: {got:.4} Hz and {ours:.4?}; ngspice {hz} and {ends:?}");
            assert!((got / hz - 1.0).abs() < 0.005 && ours.iter().zip(ends).all(|(a, b)| (a - b).abs() < 0.005));
        }
    }
}
#[test]
fn the_knob_gives_the_speed_it_says() {
    for hz in [SPEED[0], 0.2, 0.35, 0.6, 1.0, 1.7, 3.0, 4.0, SPEED[1]] {
        let mut o = oscillator(3000.0, hz);
        for _ in 0..(1.0 / hz * 3000.0) as usize { o.step(hz, 1.0); }
        let x: Vec<f64> = (0..(3.5 / hz * 3000.0) as usize).map(|_| o.step(hz, 1.0)[0]).collect();
        let middle = 0.5 * (x.iter().fold(f64::MAX, |a, b| a.min(*b)) + x.iter().fold(f64::MIN, |a, b| a.max(*b)));
        let ups: Vec<f64> = (1..x.len()).filter(|i| x[i - 1] < middle && x[*i] >= middle).map(|i| i as f64 - (x[i] - middle) / (x[i] - x[i - 1])).collect();
        let got = 3000.0 * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]);
        println!("{hz} Hz: {got:.3}");
        assert!((got / hz as f64 - 1.0).abs() < 0.01);
    }
}

/// The code and the lists say the same to the last bit, and opening a junction at once changes no more than the rounds leave open.
#[test]
fn code_lists_and_short_cuts_agree() {
    let play = |loud: f64, change: fn(&mut Steps<2>)| {
        let mut path = standing(0.1, RATE);
        change(&mut path.steps);
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..48_000).map(|i| {
            path.process([loud * (TAU * 147.0 * i as f64 / RATE).sin(), 0.3 * loud * noise.next() as f64])
        }).collect();
        (y, path.troubles()[1])
    };
    let far = |a: &[[f64; 2]], b: &[[f64; 2]]| a.iter().flatten().zip(b.iter().flatten()).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    let (code, missed) = play(3.0, |_| ());
    assert!(missed == 0 && code == play(3.0, |s| s.by_lists()).0);
    let other = far(&code, &play(3.0, |s| s.opens_at(1e-6)).0);
    println!("opened elsewhere {other:.1e} V");
    assert!(other < 1e-4);
}
#[test]
fn a_microvolt_is_not_heard() {
    let play = |nudge: f64| {
        let mut path = standing(0.1, RATE);
        (0..96_000).map(|i| path.process([1.5 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
    };
    let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    println!("{most:.1e} V");
    assert!(most < 1e-4);
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs jumping, and the loudest samples that are let in: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let (mut p, mut peak) = (new(48e3), 0.0f32);
    let mut noise = crate::Noise::new(3);
    for i in 0..300 {
        let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (x[7], y[9]) = (crate::door::MOST, -crate::door::MOST) }
        p.run(&[if noise.next() > 0.0 { SPEED[1] } else { SPEED[0] }], &mut x, &mut y);
        peak = peak.max(most(&x)).max(most(&y));
    }
    // the amplifier stops 3.5 V from the middle, and each stage behind it can give three times what it gets when that turns round
    println!("at most {peak:.2} V");
    assert!(peak < 0.5 * 3.5 * (1.0 + 9.0));
    println!("strayed and missed: {:?}", p.path.troubles());
    assert_eq!(p.path.troubles()[1], 0);
    p.clear();
    let rest = most(&through(&mut p, 1.0, &[0.0; 4800]));
    println!("at rest {rest:.1e}");
    assert!(rest < 2e-5);
}
/// The notch passes a pitch twice in every turn, on its way up and down.
#[test]
fn the_notch_goes_by_at_the_speed_that_the_knob_says() {
    for (speed, seconds) in [(SPEED[0], 22.0), (SPEED[1], 3.0)] {
        let y = through(&mut new(48e3), speed, &sine(48e3, 700.0, 0.1, seconds));
        // of 5 ms each, from where the filters have settled
        let level: Vec<f64> = y[4800..].chunks_exact(240).map(rms).collect();
        let loudest = level.iter().fold(-200.0f64, |m, x| m.max(*x));
        let passes = level.windows(2).filter(|w| w[0] > loudest - 12.0 && w[1] <= loudest - 12.0).count() as f64;
        let due = 2.0 * speed as f64 * (seconds - 0.1);
        println!("{speed} Hz: {passes} passes in {seconds} s, {due:.1} due");
        assert!((passes - due).abs() <= 1.0);
    }
}

/// The gates move the sound's turning and not its middle, so silence stays silent at any speed: what comes through is below hearing, and is shut off after the tail so that the effect can rest.
#[test]
fn the_sweep_is_silent() {
    for speed in [SPEED[0], 1.0, SPEED[1]] {
        let y = through(&mut new(48e3), speed, &[0.0; 120_000]);
        println!("{speed} Hz: {:.1e}", most(&y));
        assert!(most(&y) < 1e-4 && most(&y[98_000..]) == 0.0);
    }
}
/// At the usual rates it is as loud as at 48 kHz.
#[test]
fn other_rates_agree() {
    for (hz, loud, v) in [(110.0, 0.1, 0.6), (1000.0, 1.0, 0.6), (5000.0, 0.3, 3.0), (3000.0, 0.01, 3.0)] {
        let play = |sr: f64| { let y = through(&mut new(sr as f32), v, &sine(sr, hz, loud, 4.0)); rms(&y[y.len() / 2..]) };
        let at_48 = play(48e3);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let level = play(sr);
            println!("{hz} Hz, {v:?} at {sr}: {level:.2} dB, {at_48:.2} at 48 kHz");
            assert!((level - at_48).abs() < 0.1);
        }
    }
}
/// The gates held, so that all else is at multiples of the tone or folded.
#[test]
fn bending_folds_little_back() {
    let sr = 48e3;
    for (hz, limit) in [(1102.0, -70.0), (3110.0, -60.0), (5002.0, -50.0), (9001.0, -40.0)] {
        for loud in [0.1, 0.3, 1.0] {
            let (mut path, mut rate) = (standing(0.05, 2.0 * sr), Doubled::default());
            let y: Vec<f32> = sine(sr, hz, loud, 1.5).into_iter().map(|x| { let [a, b] = rate.up(x).map(|x| path.process([x as f64; 2])[0] as f32); rate.down([a, b]) }).collect();
            let y = &y[24_000..72_000];
            let level = |f: f64| {
                let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let w = 0.5 - 0.5 * (TAU * i as f64 / 48e3).cos(); let (s, c) = (TAU * f * i as f64 / sr).sin_cos(); (a + *x as f64 * w * s, b + *x as f64 * w * c) });
                db(a.hypot(b).max(1e-9))
            };
            let folded = (1..(200e3 / hz) as usize).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 20.0 && *x < 20e3 && (x % hz).min(hz - x % hz) > 20.0);
            let (first, folded) = (level(hz), folded.map(|f| (level(f), f)).fold((f64::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a }));
            println!("{hz} Hz at {loud}, folded {:.1} dB at {:.0} Hz", folded.0 - first, folded.1);
            assert!(folded.0 - first < limit);
        }
    }
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for loud in [1.0, 5.0] {
        let mut p = new(48e3);
        through(&mut p, 0.6, &sine(48e3, 110.0, loud, 1.0));
        let y = through(&mut p, 0.6, &vec![0.0; (TAIL_S * 48e3) as usize]);
        let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
        println!("{loud}: {}", (1..=(4.0 * TAIL_S) as usize).map(|s| format!("{:.1e} ", left(0.25 * s as f32))).collect::<String>());
        assert!(left(TAIL_S) < 1e-5 * loud as f32);
    }
}
/// What a host's meters show, and what full scale does to a tone.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..480_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    let y = through(&mut new(48e3), 1.0, &x);
    println!("pink noise at {:.1} dB: {:+.1} dB, peaks {:.2} and {:.2}", rms(&x), rms(&y) - rms(&x), most(&x), most(&y));
    assert!((rms(&y) - rms(&x)).abs() < 5.0);
    for loud in [0.1, 0.25, 0.5, 1.0] {
        let [a, b, c, d]: [f64; 4] = { let mut path = standing(0.05, RATE); bench::harmonics(RATE, 200.0, loud, 1.0, |x| path.process([x; 2])[0]) };
        println!("  200 Hz at {loud}: {a:.3}, harmonics {:.1} {:.1} {:.1} dB", db(b / a), db(c / a), db(d / a));
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let chord = |i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / 48000.0).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    for (name, loud) in [("chord", 0.0), ("chord", 0.1), ("chord", 0.4), ("chord", 1.0), ("noise", 0.1), ("noise", 1.0)] {
        let mut p = new(48e3);
        let x: Vec<f32> = (0..96_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
        // the Mac does other work too, so each block's own time, sorted
        let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); std::hint::black_box(through(&mut p, 1.0, x)); t.elapsed().as_secs_f64() * 48e3 / 256.0 }).collect();
        times.sort_by(f64::total_cmp);
        println!("{name} {loud}: {:.1} % of a core at a quarter of the blocks, {:.1} at half; steps {:?}, strayed {:?}", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2], p.path.count(), p.path.troubles());
    }
    let start = std::time::Instant::now();
    new(48e3);
    println!("made in {:?}", start.elapsed());
}
