use super::*;
use crate::{bench, steps::Steps};
use circuit::{BETA, SHUT};
use std::f64::consts::TAU;

/// `ninety_written.rs` is the circuit's list of sums as code. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp ninety::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/ninety_written.rs"), "ninety_circuit.rs", |rate| Path::held(SHUT, BETA, 0.1, rate).steps);
}
/// `scripts/phase_circuit.py wiring` asks for these, and compares them with its own.
#[test]
fn netlist_of_the_older_version() {
    bench::hand_over(&Path::netlist(0.1, false));
}
#[test]
fn netlist_of_the_later_version() {
    bench::hand_over(&Path::netlist(0.1, true));
}
#[test]
fn netlist_of_the_oscillator() {
    bench::hand_over(&oscillator::netlist());
}
/// `scripts/fxmatch.py` plays it by this.
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = Path::held(job.knob("shut"), job.knob("beta"), job.knob("above"), job.rate);
        path.version(job.knob("block"));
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
fn through(p: &mut Ninety, v: [f32; 2], x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    p.run(&v, &mut l, &mut right);
    l
}
/// The circuit with its gates held.
fn held(above: f64, block: bool, rate: f64) -> Path {
    let mut path = Path::held(SHUT, BETA, above, rate);
    path.version(block as u8 as f64);
    path
}
/// `scripts/phase_circuit.py tested` prints these.
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    let curves = [
        (false, 0.02, [-1.22, -5.06, 4.77, -4.62, 4.11, 4.81]),
        (false, 0.15, [-0.63, 3.85, 1.18, 3.0, -11.3, 2.68]),
        (true, 0.02, [-2.43, -4.15, 8.67, 0.4, 4.49, 4.86]),
        (true, 0.15, [-1.99, 2.58, 0.9, 5.15, -8.51, 3.67]),
    ];
    for (block, above, theirs) in curves {
        for (hz, theirs) in [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0].into_iter().zip(theirs) {
            let mut path = held(above, block, 8.0 * RATE);
            let [first] = bench::harmonics(8.0 * RATE, hz, 1e-4, 1.0, |x| path.process([x; 2])[0]);
            let ours = db(first * 1e4);
            println!("later {block}, {above} V, {hz} Hz: {ours:.2} dB, ngspice {theirs}");
            assert!((ours - theirs).abs() < if theirs < -9.0 { 0.5 } else { 0.05 });
        }
    }
    // the gates' volts above what shuts, hertz and volts in; volts of the first harmonic, and the second to the fifth below it
    let tones = [
        (false, 0.02, 200.0, 0.3, [0.4004, -17.9, -33.2, -36.9, -41.4]),
        (false, 0.02, 1000.0, 0.1, [0.0764, -13.5, -29.9, -40.9, -60.8]),
        (false, 0.02, 1000.0, 0.5, [0.2290, -6.5, -20.8, -26.1, -33.0]),
        (false, 0.02, 1000.0, 1.0, [0.3047, -2.4, -16.2, -20.3, -26.0]),
        (false, 0.02, 1000.0, 2.0, [0.4078, 1.3, -12.1, -15.5, -20.3]),
        (false, 0.02, 3000.0, 1.0, [1.3741, -21.5, -20.7, -39.6, -36.6]),
        (false, 0.15, 200.0, 0.3, [0.4302, -45.3, -47.2, -76.9, -76.9]),
        (false, 0.15, 1000.0, 0.1, [0.1470, -29.0, -52.1, -91.3, -95.1]),
        (false, 0.15, 1000.0, 0.5, [0.6769, -19.7, -34.1, -41.0, -36.4]),
        (false, 0.15, 1000.0, 1.0, [0.8484, -25.4, -29.4, -36.3, -45.0]),
        (false, 0.15, 1000.0, 2.0, [1.0014, -10.2, -17.9, -24.5, -31.2]),
        (false, 0.15, 3000.0, 1.0, [1.1349, -15.0, -21.2, -30.0, -44.1]),
        (true, 0.02, 200.0, 0.3, [0.4983, -12.6, -23.7, -32.4, -40.6]),
        (true, 0.02, 1000.0, 0.1, [0.1159, -15.9, -28.6, -39.2, -50.6]),
        (true, 0.02, 1000.0, 0.5, [0.4456, -10.2, -19.8, -26.6, -33.8]),
        (true, 0.02, 1000.0, 1.0, [0.7155, -7.4, -15.8, -21.3, -28.1]),
        (true, 0.02, 1000.0, 2.0, [0.8581, -5.3, -7.8, -12.1, -21.2]),
        (true, 0.02, 3000.0, 1.0, [1.3856, -18.9, -19.4, -39.7, -37.9]),
        (true, 0.15, 200.0, 0.3, [0.3883, -43.4, -48.7, -76.4, -75.3]),
        (true, 0.15, 1000.0, 0.1, [0.2163, -22.1, -35.6, -50.0, -65.4]),
        (true, 0.15, 1000.0, 0.5, [0.5500, -12.8, -21.5, -30.1, -38.9]),
        (true, 0.15, 1000.0, 1.0, [0.3400, 0.3, -6.9, -14.4, -20.5]),
        (true, 0.15, 1000.0, 2.0, [0.0713, 20.4, 12.3, 8.4, 1.8]),
        (true, 0.15, 3000.0, 1.0, [1.2487, -17.8, -17.8, -32.9, -35.6]),
    ];
    for (block, above, hz, volts, theirs) in tones {
        let mut path = held(above, block, 4.0 * RATE);
        let y: [f64; 5] = bench::harmonics(4.0 * RATE, hz, volts, 1.0, |x| path.process([x; 2])[0]);
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        println!("later {block}, {above} V, {hz} Hz, {volts} V: {:.4} {ours:.1?}, ngspice {theirs:?}, {:?}", y[0], path.troubles());
        assert!((y[0] / theirs[0] - 1.0).abs() < 0.005 && path.troubles()[1] == 0);
        for (ours, theirs) in ours.iter().zip(&theirs[1..]) { if *theirs > -60.0 { assert!((ours - theirs).abs() < 0.5) } }
    }
}

/// One turn at so many ohms, once it is settled: turns a second, the least and most volts of the capacitor and of the gates.
fn turn(rate: f64, ohms: f64) -> (f64, [f64; 4]) {
    let mut o = oscillator::Oscillator::new(rate, 1.0);
    let guess = 0.15 + 3.0e-5 * 0.5 * (4.7e3 + ohms);
    for _ in 0..(3.0 * guess * rate) as usize { o.step_at(ohms); }
    let x: Vec<[f64; 2]> = (0..(3.5 * guess * rate) as usize).map(|_| o.step_at(ohms)).collect();
    let ends = |k: usize| x.iter().fold([f64::MAX, f64::MIN], |[a, b], x| [a.min(x[k]), b.max(x[k])]);
    let ([a, b], [c, d]) = (ends(0), ends(1));
    let middle = 0.5 * (a + b);
    let ups: Vec<f64> = (1..x.len()).filter(|i| x[i - 1][0] < middle && x[*i][0] >= middle).map(|i| i as f64 - (x[i][0] - middle) / (x[i][0] - x[i - 1][0])).collect();
    (rate * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]), [a, b, c, d])
}
#[test]
#[ignore = "prints the table for `oscillator::TURNS`"]
fn how_fast_it_turns() {
    for ohms in [0.0, 1e3, 2e3, 4e3, 7e3, 12e3, 20e3, 35e3, 60e3, 100e3, 180e3, 300e3, 500e3] { println!("({ohms:?}, {:.4}),", turn(3000.0, ohms).0) }
}
#[test]
fn the_oscillator_is_the_one_that_ngspice_has() {
    let speeds = [
        (0.0, 10.0713, [3.334, 5.418, -2.0611, -1.9118]), (5000.0, 5.5667, [3.415, 5.327, -2.0940, -1.8799]), (5300.0, 5.4247, [3.418, 5.324, -2.0955, -1.8784]), (20000.0, 2.4446, [3.480, 5.255, -2.1342, -1.8392]),
        (100000.0, 0.6282, [3.529, 5.199, -2.1553, -1.8169]), (500000.0, 0.1341, [3.549, 5.178, -2.1582, -1.8137]),
    ];
    // how often it is worked out: 2940 to 3041 a second at the usual sample rates
    for rate in [2900.0, 3200.0] {
        for (ohms, hz, ends) in speeds {
            let (got, ours) = turn(rate, ohms);
            println!("{ohms} ohms: {got:.4} Hz and {ours:.4?}; ngspice {hz} and {ends:?}");
            assert!((got / hz - 1.0).abs() < 0.005 && ours.iter().zip(ends).all(|(a, b)| (a - b).abs() < 0.01));
        }
    }
}
#[test]
fn the_knob_gives_the_speed_it_says() {
    for hz in [SPEED[0], 0.2, 0.35, 0.6, 1.0, 1.7, 3.0, 4.0, SPEED[1]] {
        let mut o = oscillator::Oscillator::new(3000.0, hz);
        for _ in 0..(1.0 / hz * 3000.0) as usize { o.step(hz, 1.0); }
        let x: Vec<f64> = (0..(3.5 / hz * 3000.0) as usize).map(|_| o.step(hz, 1.0)[0]).collect();
        let middle = 0.5 * (x.iter().fold(f64::MAX, |a, b| a.min(*b)) + x.iter().fold(f64::MIN, |a, b| a.max(*b)));
        let ups: Vec<f64> = (1..x.len()).filter(|i| x[i - 1] < middle && x[*i] >= middle).map(|i| i as f64 - (x[i] - middle) / (x[i] - x[i - 1])).collect();
        let got = 3000.0 * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]);
        println!("{hz} Hz: {got:.3}");
        assert!((got / hz as f64 - 1.0).abs() < 0.01);
    }
}

/// The older version stops at half the speed; and the switch, also at the fastest, leaves the sweep where it is: its volts go on without a step.
#[test]
fn the_older_version_is_slower_at_its_fastest() {
    let mut o = oscillator::Oscillator::new(3000.0, SPEED[1]);
    let mut play = |block: f32| (0..6000).map(|_| o.step(SPEED[1], block)[0]).collect::<Vec<f64>>();
    let [older, later, again] = [play(0.0), play(1.0), play(0.0)];
    let turns = |x: &[f64]| x.windows(2).filter(|x| x[0] < 4.4 && x[1] >= 4.4).count() as f64 / 2.0;
    let far = |x: &[f64]| x.windows(2).fold(0.0f64, |m, x| m.max((x[1] - x[0]).abs()));
    let (all, usual) = ([older.clone(), later.clone(), again].concat(), far(&later));
    println!("{} and {} a second; from one step to the next at most {usual:.4} V, with the switch {:.4}", turns(&older), turns(&later), far(&all));
    assert!((turns(&older) - OLDER_FASTEST as f64).abs() < 0.6 && (turns(&later) - SPEED[1] as f64).abs() < 0.6 && far(&all) <= usual * 1.001);
    let (hz, _) = turn(3000.0, oscillator::OLDER_MORE);
    println!("{hz:.3} Hz");
    assert!((hz / OLDER_FASTEST as f64 - 1.0).abs() < 0.005);
}

/// The code and the lists say the same to the last bit, and opening a junction at once changes no more than the rounds leave open.
#[test]
fn code_lists_and_short_cuts_agree() {
    let play = |loud: f64, change: fn(&mut Steps<2>)| {
        let mut path = held(0.1, true, RATE);
        change(&mut path.steps);
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..48_000).map(|i| {
            if i % 4800 == 0 { path.version((i / 4800) as f64 / 10.0) }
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
    for block in [false, true] {
        let play = |nudge: f64| {
            let mut path = held(0.1, block, RATE);
            (0..96_000).map(|i| path.process([1.5 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
        };
        let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("later {block}: {most:.1e} V");
        assert!(most < 1e-4);
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs jumping, and the loudest samples that are let in: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut p = Ninety::new(48e3);
    let mut noise = crate::Noise::new(3);
    for i in 0..300 {
        let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
        p.run(&[if noise.next() > 0.0 { SPEED[1] } else { SPEED[0] }, (i / 3 % 2) as f32], &mut x, &mut y);
        assert!(x.iter().chain(&y).all(|x| x.abs() < 10.0));
    }
    println!("strayed and missed: {:?}", p.path.troubles());
    assert_eq!(p.path.troubles()[1], 0);
    p.clear();
    let rest = most(&through(&mut p, [1.0, 1.0], &[0.0; 4800]));
    println!("at rest {rest:.1e}");
    assert!(rest < 2e-5);
}
/// The gates move the sound's turning and not its middle, so silence stays silent at any speed: what comes through is below hearing, and is shut off after the tail so that the effect can rest. Nor does the switch click.
#[test]
fn the_sweep_and_the_switch_are_silent() {
    for speed in [SPEED[0], 1.0, SPEED[1]] {
        for block in [0.0, 1.0] {
            let y = through(&mut Ninety::new(48e3), [speed, block], &[0.0; 120_000]);
            println!("{speed} Hz, version {block}: {:.1e}", most(&y));
            assert!(most(&y) < 1e-4 && most(&y[98_000..]) == 0.0);
        }
    }
    let mut p = Ninety::new(48e3);
    let y: Vec<f32> = (0..20).flat_map(|i| through(&mut p, [SPEED[1], (i % 2) as f32], &[0.0; 4800])).collect();
    println!("the switch: {:.1e}", most(&y));
    assert!(most(&y) < 1e-4);
}
/// At the usual rates it is as loud as at 48 kHz.
#[test]
fn other_rates_agree() {
    for (hz, loud, v) in [(110.0, 0.1, [0.6, 0.0]), (1000.0, 1.0, [0.6, 1.0]), (5000.0, 0.3, [3.0, 0.0]), (3000.0, 0.01, [3.0, 1.0])] {
        let play = |sr: f64| { let y = through(&mut Ninety::new(sr as f32), v, &sine(sr, hz, loud, 4.0)); rms(&y[y.len() / 2..]) };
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
        for block in [false, true] {
            for loud in [0.1, 0.3, 1.0] {
                let (mut path, mut rate) = (held(0.05, block, 2.0 * sr), Doubled::default());
                let y: Vec<f32> = sine(sr, hz, loud, 1.5).into_iter().map(|x| { let [a, b] = rate.up(x).map(|x| path.process([x as f64; 2])[0] as f32); rate.down([a, b]) }).collect();
                let y = &y[24_000..72_000];
                let level = |f: f64| {
                    let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let w = 0.5 - 0.5 * (TAU * i as f64 / 48e3).cos(); let (s, c) = (TAU * f * i as f64 / sr).sin_cos(); (a + *x as f64 * w * s, b + *x as f64 * w * c) });
                    db(a.hypot(b).max(1e-9))
                };
                let folded = (1..(200e3 / hz) as usize).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 20.0 && *x < 20e3 && (x % hz).min(hz - x % hz) > 20.0);
                let (first, folded) = (level(hz), folded.map(|f| (level(f), f)).fold((f64::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a }));
                println!("{hz} Hz at {loud}, later {block}: folded {:.1} dB at {:.0} Hz", folded.0 - first, folded.1);
                assert!(folded.0 - first < limit);
            }
        }
    }
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for (loud, block) in [(1.0, 0.0), (1.0, 1.0), (5.0, 1.0)] {
        let mut p = Ninety::new(48e3);
        through(&mut p, [0.6, block], &sine(48e3, 110.0, loud, 1.0));
        let y = through(&mut p, [0.6, block], &vec![0.0; (TAIL_S * 48e3) as usize]);
        let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
        println!("{loud}, version {block}: {}", (1..=(4.0 * TAIL_S) as usize).map(|s| format!("{:.1e} ", left(0.25 * s as f32))).collect::<String>());
        assert!(left(TAIL_S) < 1e-5 * loud as f32);
    }
}
/// What a host's meters show, and what full scale does to a tone.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..480_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    for block in [0.0, 1.0] {
        let y = through(&mut Ninety::new(48e3), [1.0, block], &x);
        println!("pink noise at {:.1} dB, version {block}: {:+.1} dB, peaks {:.2} and {:.2}", rms(&x), rms(&y) - rms(&x), most(&x), most(&y));
        assert!((rms(&y) - rms(&x)).abs() < 5.0);
        for loud in [0.1, 0.25, 0.5, 1.0] {
            let [a, b, c, d]: [f64; 4] = { let mut path = held(0.05, block > 0.5, RATE); bench::harmonics(RATE, 200.0, loud, 1.0, |x| path.process([x; 2])[0]) };
            println!("  200 Hz at {loud}: {a:.3}, harmonics {:.1} {:.1} {:.1} dB", db(b / a), db(c / a), db(d / a));
        }
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let chord = |i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / 48000.0).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    for (name, loud) in [("chord", 0.0), ("chord", 0.1), ("chord", 0.4), ("chord", 1.0), ("noise", 0.1), ("noise", 1.0)] {
        for block in [0.0, 1.0] {
            let mut p = Ninety::new(48e3);
            let x: Vec<f32> = (0..96_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); std::hint::black_box(through(&mut p, [1.0, block], x)); t.elapsed().as_secs_f64() * 48e3 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{name} {loud}, version {block}: {:.1} % of a core at a quarter of the blocks, {:.1} at half; steps {:?}, strayed {:?}", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2], p.path.count(), p.path.troubles());
        }
    }
    let start = std::time::Instant::now();
    Ninety::new(48e3);
    println!("made in {:?}", start.elapsed());
}
