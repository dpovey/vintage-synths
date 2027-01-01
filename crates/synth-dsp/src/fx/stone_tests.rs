use super::*;
use crate::{bench, steps::Steps};
use std::f64::consts::TAU;

/// `stone_written.rs` is the circuit's list of sums as code. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp stone::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/stone_written.rs"), "stone_circuit.rs", |rate| Path::new(200e-6, 0.0, rate).steps);
}
/// `scripts/stone_circuit.py wiring` asks for these, and compares them with its own.
#[test]
fn netlist_with_color_off() {
    bench::hand_over(&Path::netlist(200e-6, 0.0));
}
#[test]
fn netlist_with_color_on() {
    bench::hand_over(&Path::netlist(200e-6, 1.0));
}
/// `scripts/fxmatch.py` plays it by this.
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = Path::new(job.knob("ua") * 1e-6, job.knob("color"), job.rate);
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
fn through(p: &mut Stone, v: [f32; 2], x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    p.run(&v, &mut l, &mut right);
    l
}
/// `scripts/stone_circuit.py tested` prints these: first with each chip from its 13 transistors, then with the chip that the solver has.
/// COLOR, amperes for the four chips, and dB at 30, 100, 300, 1000, 3000 and 8000 Hz.
type At = (f64, f64, [f64; 6]);
/// COLOR, amperes, hertz and volts in; volts of the first harmonic, and the second to the fifth below it.
type Tone = (f64, f64, f64, f64, [f64; 5]);
const CURVES: [At; 4] = [
    (0.0, 6.35e-05, [-4.71, -14.23, 1.01, -5.3, 0.67, 1.2]),
    (0.0, 3.0e-04, [-3.93, -0.07, -3.17, -0.07, -23.04, -0.78]),
    (1.0, 6.35e-05, [-2.29, -12.43, 4.89, -17.16, -5.85, 1.32]),
    (1.0, 6.0e-04, [-1.86, 2.12, 5.97, -31.19, -2.46, -22.64]),
];
const TONES: [Tone; 16] = [
    (0.0, 6.35e-05, 200.0, 0.3, [0.2749, -68.6, -72.0, -115.9, -101.6]),
    (0.0, 6.35e-05, 1000.0, 0.1, [0.0549, -63.7, -74.6, -125.4, -124.7]),
    (0.0, 6.35e-05, 1000.0, 1.0, [0.8604, -45.8, -34.0, -66.9, -66.7]),
    (0.0, 6.35e-05, 3000.0, 1.0, [1.1217, -45.5, -39.8, -70.0, -60.3]),
    (0.0, 3.0e-04, 200.0, 0.3, [0.2728, -94.2, -73.2, -122.1, -119.4]),
    (0.0, 3.0e-04, 1000.0, 0.1, [0.0995, -82.2, -88.2, -124.1, -124.9]),
    (0.0, 3.0e-04, 1000.0, 1.0, [1.1396, -59.1, -36.0, -67.4, -64.3]),
    (0.0, 3.0e-04, 3000.0, 1.0, [0.4736, -39.0, -49.6, -64.6, -57.1]),
    (1.0, 6.35e-05, 200.0, 0.3, [0.1863, -65.2, -76.4, -121.6, -114.4]),
    (1.0, 6.35e-05, 1000.0, 0.1, [0.0139, -70.7, -91.0, -129.1, -128.3]),
    (1.0, 6.35e-05, 1000.0, 1.0, [0.1509, -50.5, -49.3, -87.6, -80.8]),
    (1.0, 6.35e-05, 3000.0, 1.0, [0.5866, -37.3, -29.7, -52.5, -55.8]),
    (1.0, 6.0e-04, 200.0, 0.3, [0.5348, -75.3, -84.3, -113.8, -129.0]),
    (1.0, 6.0e-04, 1000.0, 0.1, [0.0028, -69.2, -68.0, -129.3, -129.2]),
    (1.0, 6.0e-04, 1000.0, 1.0, [0.0259, -48.3, -27.9, -90.5, -78.4]),
    (1.0, 6.0e-04, 3000.0, 1.0, [0.4848, -72.5, -47.4, -75.5, -66.5]),
];
const OUR_CURVES: [At; 4] = [
    (0.0, 6.35e-05, [-4.74, -14.27, 1.02, -5.25, 0.73, 1.26]),
    (0.0, 3.0e-04, [-3.92, -0.07, -3.16, -0.06, -22.47, -0.72]),
    (1.0, 6.35e-05, [-2.33, -12.48, 4.92, -17.15, -5.82, 1.48]),
    (1.0, 6.0e-04, [-1.85, 2.13, 6.01, -30.97, -2.24, -22.76]),
];
const OUR_TONES: [Tone; 16] = [
    (0.0, 6.35e-05, 200.0, 0.3, [0.2746, -64.2, -72.3, -111.7, -101.3]),
    (0.0, 6.35e-05, 1000.0, 0.1, [0.0553, -64.6, -74.4, -132.5, -124.4]),
    (0.0, 6.35e-05, 1000.0, 1.0, [0.8684, -46.9, -33.9, -67.9, -66.2]),
    (0.0, 6.35e-05, 3000.0, 1.0, [1.1305, -46.3, -39.7, -70.0, -60.1]),
    (0.0, 3.0e-04, 200.0, 0.3, [0.2729, -95.5, -73.0, -122.0, -119.4]),
    (0.0, 3.0e-04, 1000.0, 0.1, [0.0996, -78.9, -88.3, -124.7, -124.9]),
    (0.0, 3.0e-04, 1000.0, 1.0, [1.1433, -56.5, -35.8, -68.2, -64.4]),
    (0.0, 3.0e-04, 3000.0, 1.0, [0.4820, -40.5, -50.1, -67.4, -56.6]),
    (1.0, 6.35e-05, 200.0, 0.3, [0.1864, -60.8, -76.6, -115.5, -114.2]),
    (1.0, 6.35e-05, 1000.0, 0.1, [0.0139, -71.5, -90.9, -129.6, -128.4]),
    (1.0, 6.35e-05, 1000.0, 1.0, [0.1510, -51.3, -49.2, -86.8, -80.5]),
    (1.0, 6.35e-05, 3000.0, 1.0, [0.5906, -37.9, -29.3, -52.4, -55.1]),
    (1.0, 6.0e-04, 200.0, 0.3, [0.5356, -73.5, -83.0, -114.8, -128.9]),
    (1.0, 6.0e-04, 1000.0, 0.1, [0.0028, -69.1, -67.9, -129.2, -129.2]),
    (1.0, 6.0e-04, 1000.0, 1.0, [0.0266, -48.2, -27.8, -90.3, -78.1]),
    (1.0, 6.0e-04, 3000.0, 1.0, [0.4901, -82.0, -47.1, -76.5, -66.2]),
];
/// How far apart in dB where it is loud and where it is not; the first harmonic by a share of itself, and the others in dB where they are above -60.
fn agrees(curves: &[At], tones: &[Tone], [loud, soft, first, others]: [f64; 4]) {
    for (color, amperes, theirs) in curves {
        for (hz, theirs) in [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0].into_iter().zip(theirs) {
            let mut path = Path::new(*amperes, *color, 4.0 * RATE);
            let [first] = bench::harmonics(4.0 * RATE, hz, 1e-4, 1.0, |x| path.process([x; 2])[0]);
            let ours = db(first * 1e4);
            println!("color {color}, {amperes:.2e} A, {hz} Hz: {ours:.2} dB, ngspice {theirs}");
            assert!((ours - theirs).abs() < if *theirs < -9.0 { soft } else { loud });
        }
    }
    for (color, amperes, hz, volts, theirs) in tones {
        let mut path = Path::new(*amperes, *color, 4.0 * RATE);
        let y: [f64; 5] = bench::harmonics(4.0 * RATE, *hz, *volts, 1.0, |x| path.process([x; 2])[0]);
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        println!("color {color}, {amperes:.2e} A, {hz} Hz, {volts} V: {:.4} {ours:.1?}, ngspice {theirs:?}, {:?}", y[0], path.troubles());
        // theirs have four digits
        assert!((y[0] - theirs[0]).abs() < first * theirs[0] + 6e-5 && path.troubles()[1] == 0);
        for (ours, theirs) in ours.iter().zip(&theirs[1..]) { if *theirs > -60.0 { assert!((ours - theirs).abs() < others) } }
    }
}
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    agrees(&OUR_CURVES, &OUR_TONES, [0.05, 0.3, 0.005, 0.5]);
}
#[test]
fn one_transistor_does_for_the_two_of_the_follower() {
    agrees(&CURVES, &TONES, [0.25, 0.8, 0.03, 3.0]);
}

/// One turn, once it is settled: how many a second, what part of it rises, and microamperes at eight moments from the lowest.
fn turn(rate: f64, hz: f64, color: bool) -> (f64, f64, [f64; 8]) {
    let mut s = Sweep::new();
    for _ in 0..(3.0 / hz * rate) as usize { s.step(hz, color, 1.0 / rate); }
    let x: Vec<f64> = (0..(12.0 / hz * rate) as usize).map(|_| 1e6 * s.step(hz, color, 1.0 / rate)).collect();
    let ends = |least: bool| (1..x.len() - 1).filter(|i| if least { x[*i] < x[i - 1] && x[*i] <= x[i + 1] } else { x[*i] > x[i - 1] && x[*i] >= x[i + 1] }).collect::<Vec<usize>>();
    let (low, high) = (ends(true), ends(false));
    let (turns, whole) = (low.len() - 1, (low[low.len() - 1] - low[0]) as f64);
    let top = high.iter().find(|i| **i > low[0]).unwrap();
    let one = whole / turns as f64;
    // a turn begins between two steps, so where by all of them
    let start = low.iter().enumerate().map(|(i, x)| *x as f64 - one * i as f64).sum::<f64>() / low.len() as f64;
    (rate / one, (top - low[0]) as f64 / one, std::array::from_fn(|i| { let at = start + one * (i as f64 + 0.5) / 8.0; x[at as usize] + at.fract() * (x[at as usize + 1] - x[at as usize]) }))
}
/// `scripts/stone_circuit.py swept` prints these, of the whole pedal. The first number is the pot's ohms; the speed with COLOR off is what the knob shows.
#[test]
fn the_sweep_is_the_one_that_ngspice_has() {
    let sweeps = [
        (1.0, 0.0, 19.0328, 0.500, [81.8, 163.6, 298.4, 486.8, 481.4, 294.8, 161.8, 81.2]),
        (20000.0, 0.0, 4.6669, 0.501, [87.1, 168.5, 298.7, 478.1, 475.8, 296.6, 167.2, 86.6]),
        (1000000.0, 0.0, 0.1323, 0.532, [89.5, 164.5, 280.6, 437.9, 521.7, 324.4, 181.3, 92.3]),
        (1.0, 1.0, 13.2648, 0.499, [59.2, 162.6, 372.6, 685.5, 676.4, 366.8, 160.1, 58.7]),
        (20000.0, 1.0, 3.1971, 0.500, [64.5, 171.3, 380.6, 686.9, 682.7, 377.2, 169.5, 64.0]),
        (1000000.0, 1.0, 0.0900, 0.533, [66.7, 165.8, 352.2, 621.5, 769.3, 426.6, 190.6, 69.9]),
    ];
    for (i, (ohms, color, hz, rising, theirs)) in sweeps.into_iter().enumerate() {
        for rate in [2900.0, 3200.0] {
            let shown = sweeps[i % 3].2;
            let (got, up, ours) = turn(rate, shown, color > 0.5);
            let apart = ours.iter().zip(theirs).fold(0.0f64, |m, (a, b)| m.max((a / b - 1.0).abs()));
            println!("{apart:.3} {ohms} ohms, color {color}: {got:.4} Hz, rises {up:.3}, {ours:.1?} uA; ngspice {hz}, {rising}, {theirs:?}");
            assert!((got / hz - 1.0).abs() < 0.015 && (up - rising).abs() < 0.015);
            assert!(apart < 0.05);
        }
    }
}
/// However far apart the steps are, as in a rest.
#[test]
fn the_knob_gives_the_speed_it_says() {
    for hz in [super::RATE[0], 0.5, 2.0, 7.0, super::RATE[1]] {
        let (got, ..) = turn(3000.0, hz as f64, false);
        println!("{hz} Hz: {got:.3}");
        assert!((got / hz as f64 - 1.0).abs() < 0.01);
    }
}

/// The code and the lists say the same to the last bit, and opening a junction at once changes no more than the rounds leave open.
#[test]
fn code_lists_and_short_cuts_agree() {
    let play = |loud: f64, change: fn(&mut Steps<2>)| {
        let mut path = Path::new(200e-6, 1.0, RATE);
        change(&mut path.steps);
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..48_000).map(|i| {
            if i % 4800 == 0 { path.color((i / 4800) as f64 / 10.0) }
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
    for color in [0.0, 1.0] {
        let play = |nudge: f64| {
            let mut path = Path::new(200e-6, color, RATE);
            (0..96_000).map(|i| path.process([1.5 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
        };
        let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("color {color}: {most:.1e} V");
        assert!(most < 1e-4);
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs jumping, and the loudest samples that are let in: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut p = Stone::new(48e3);
    let mut noise = crate::Noise::new(3);
    for i in 0..300 {
        let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
        p.run(&[if noise.next() > 0.0 { super::RATE[1] } else { super::RATE[0] }, (i / 3 % 2) as f32], &mut x, &mut y);
        assert!(x.iter().chain(&y).all(|x| x.abs() < 10.0));
    }
    println!("strayed and missed: {:?}", p.path.troubles());
    assert_eq!(p.path.troubles()[1], 0);
    p.clear();
    let silence = [0.0; 4800];
    assert!(through(&mut p, [1.0, 1.0], &silence) == through(&mut Stone::new(48e3), [1.0, 1.0], &silence));
}
/// A chip that gives less current needs more volts at its input to hold up its follower, so the stages' outputs move by up to 6 mV with the sweep, here and in the circuit (`scripts/stone_circuit.py leaks`). That is a slow
/// wave below hearing, and is shut off after the tail so that the effect can rest. Nor does the switch click.
#[test]
fn the_sweep_and_the_switch_are_hardly_heard() {
    // above 100 Hz, by two poles
    let heard = |y: &[f32]| { let (mut a, mut b) = (0.0, 0.0); let c = 1.0 - (-TAU as f32 * 100.0 / 48e3).exp(); y.iter().map(|x| { a += c * (x - a); let z = x - a; b += c * (z - b); z - b }).collect::<Vec<f32>>() };
    for speed in [super::RATE[0], 1.0, super::RATE[1]] {
        for color in [0.0, 1.0] {
            let y = through(&mut Stone::new(48e3), [speed, color], &[0.0; 120_000]);
            println!("{speed} Hz, color {color}: {:.1e}, above 100 Hz {:.1e}", most(&y), most(&heard(&y)));
            assert!(most(&y) < 7e-3 && most(&heard(&y)) < if speed > 10.0 { 2e-3 } else { 2e-4 } && most(&y[96_000..]) == 0.0);
        }
    }
    let mut p = Stone::new(48e3);
    let y: Vec<f32> = (0..20).flat_map(|i| through(&mut p, [1.0, (i % 2) as f32], &[0.0; 4800])).collect();
    println!("the switch: {:.1e}, above 100 Hz {:.1e}", most(&y), most(&heard(&y)));
    assert!(most(&heard(&y)) < 2e-4);
}
/// `RESTED` is where the circuit rests. `cargo test -p synth-dsp stone::tests::the_table -- --nocapture` prints it, as `circuit::RESTED` has it.
#[test]
fn the_table_of_rests_is_the_circuits() {
    let (rows, [low, high]) = (17, circuit::PLACES);
    let at = |i: f64| low * (high / low).powf(i / (rows - 1) as f64);
    let rest = |amperes: f64| { let path = Path::new(amperes, 0.0, RATE); std::array::from_fn::<f64, 9, _>(|i| path.steps.charged(i, 0)) };
    let table: Vec<_> = (0..rows).map(|i| rest(at(i as f64))).collect();
    for row in &table { println!("    [{}],", row.map(|x| format!("{x:.6}")).join(", ")) }
    assert!(circuit::RESTED.len() == rows && circuit::RESTED.iter().flatten().zip(table.iter().flatten()).all(|(a, b)| (a - b).abs() < 2e-6));
    // and halfway between two rows, for what comes out
    for i in 0..rows - 1 {
        let amperes = at(i as f64 + 0.5);
        let mut path = Path::new(200e-6, 0.0, RATE);
        path.sweep(amperes);
        path.rested(amperes);
        let y = (0..9600).fold(0.0f64, |m, _| m.max(path.process([0.0; 2])[0].abs()));
        println!("{:.0} uA: {y:.1e} V", 1e6 * amperes);
        assert!(y < 1e-4);
    }
}
/// The sweep goes on in a rest, and moves what the circuit rests at by some millivolts. Nothing of that is heard when the sound comes back, neither after a rest nor while the output is shut before one.
#[test]
fn sound_comes_back_without_a_thump() {
    for (hz, limit) in [(super::RATE[0], 2e-4), (0.3, 2e-4), (1.0, 2e-4), (5.0, 5e-4)] {
        for color in [0.0, 1.0] {
            let (mut whole, mut heard) = (0.0f32, 0.0f32);
            for k in 0..16 {
                let mut slot = Slot::new(&INFO, 48e3);
                let mut play = |x: Vec<f32>| { let (mut l, mut r) = (x.clone(), x); slot.process(true, &[hz, color], &mut l, &mut r); l };
                play(sine(48e3, 440.0, 0.3, 0.5));
                // from before the output shuts to long after the rest began
                let silence = play(vec![0.0; if k < 8 { 90_500 + 1001 * k } else { 120_000 + 11_003 * (k - 8) }]);
                // just loud enough to wake it
                let y = play(sine(48e3, 440.0, 2e-6, 0.3));
                let (mut a, mut b, c) = (0.0, 0.0, 1.0 - (-TAU as f32 * 100.0 / 48e3).exp());
                for (i, x) in silence[silence.len() - 4800..].iter().chain(&y).enumerate() {
                    a += c * (x - a);
                    b += c * (x - a - b);
                    if i > 2400 { (whole, heard) = (whole.max(x.abs()), heard.max((x - a - b).abs())) }
                }
            }
            println!("{hz} Hz, color {color}: {whole:.1e}, above 100 Hz {heard:.1e}");
            assert!(heard < limit);
        }
    }
}
/// Each side has its own sound, as if it were alone.
#[test]
fn left_and_right_are_two_pedals() {
    let (a, b) = (sine(48e3, 440.0, 0.3, 0.5), sine(48e3, 1310.0, 0.5, 0.5));
    for sr in [48e3, 96e3] {
        for color in [0.0, 1.0] {
            let (mut l, mut r) = (a.clone(), b.clone());
            Stone::new(sr).run(&[2.0, color], &mut l, &mut r);
            let alone = [&a, &b].map(|x| through(&mut Stone::new(sr), [2.0, color], x));
            let far = l.iter().zip(&alone[0]).chain(r.iter().zip(&alone[1])).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
            println!("{sr}, color {color}: {far:.1e}");
            assert!(far < 1e-4);
        }
    }
}
/// At the usual rates it is as loud as at 48 kHz.
#[test]
fn other_rates_agree() {
    for (hz, loud, v) in [(110.0, 0.1, [0.6, 0.0]), (1000.0, 1.0, [0.6, 1.0]), (5000.0, 0.3, [3.0, 0.0]), (3000.0, 0.01, [3.0, 1.0])] {
        let play = |sr: f64| { let y = through(&mut Stone::new(sr as f32), v, &sine(sr, hz, loud, 4.0)); rms(&y[y.len() / 2..]) };
        let at_48 = play(48e3);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let level = play(sr);
            println!("{hz} Hz, {v:?} at {sr}: {level:.2} dB, {at_48:.2} at 48 kHz");
            assert!((level - at_48).abs() < 0.1);
        }
    }
}
/// The sweep held, so that all else is at multiples of the tone or folded.
#[test]
fn bending_folds_little_back() {
    for sr in [48e3, 96e3] { for (hz, limit) in [(1102.0, -70.0), (3110.0, -60.0), (5002.0, -50.0), (9001.0, -40.0)] {
        for color in [0.0, 1.0] {
            for loud in [0.1, 0.3, 1.0] {
                let (mut path, mut rate) = (Path::new(200e-6, color, 96e3), Doubled::default());
                let y: Vec<f32> = sine(sr, hz, loud, 1.5).into_iter().map(|x| { if sr > 80e3 { return path.process([x as f64; 2])[0] as f32 } let [a, b] = rate.up(x).map(|x| path.process([x as f64; 2])[0] as f32); rate.down([a, b]) }).collect();
                let y = &y[sr as usize / 2..3 * sr as usize / 2];
                let level = |f: f64| {
                    let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let w = 0.5 - 0.5 * (TAU * i as f64 / sr).cos(); let (s, c) = (TAU * f * i as f64 / sr).sin_cos(); (a + *x as f64 * w * s, b + *x as f64 * w * c) });
                    db(a.hypot(b).max(1e-9))
                };
                let folded = (1..(200e3 / hz) as usize).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 20.0 && *x < 20e3 && (x % hz).min(hz - x % hz) > 20.0);
                let (first, folded) = (level(hz), folded.map(|f| (level(f), f)).fold((f64::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a }));
                println!("{hz} Hz at {loud}, color {color}, host at {sr}: folded {:.1} dB at {:.0} Hz", folded.0 - first, folded.1);
                assert!(folded.0 - first < limit);
            }
        }
    } }
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for (loud, color) in [(1.0, 0.0), (1.0, 1.0), (5.0, 1.0)] {
        let mut p = Stone::new(48e3);
        through(&mut p, [0.6, color], &sine(48e3, 110.0, loud, 1.0));
        // all but what the sweep itself leaves
        let (mut other, silence) = (Stone::new(48e3), vec![0.0; (TAIL_S * 48e3) as usize]);
        through(&mut other, [0.6, color], &sine(48e3, 110.0, 1e-4, 1.0));
        let y: Vec<f32> = through(&mut p, [0.6, color], &silence).iter().zip(through(&mut other, [0.6, color], &silence)).map(|(a, b)| a - b).collect();
        let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
        println!("{loud}, color {color}: {}", (1..=(4.0 * TAIL_S) as usize).map(|s| format!("{:.1e} ", left(0.25 * s as f32))).collect::<String>());
        assert!(left(TAIL_S) < 1e-5 * loud as f32);
    }
}
/// What a host's meters show, and what full scale does to a tone.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..480_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    for color in [0.0, 1.0] {
        let y = through(&mut Stone::new(48e3), [1.0, color], &x);
        println!("pink noise at {:.1} dB, color {color}: {:+.1} dB, peaks {:.2} and {:.2}", rms(&x), rms(&y) - rms(&x), most(&x), most(&y));
        assert!((rms(&y) - rms(&x)).abs() < 5.0);
        for loud in [0.1, 0.25, 0.5, 1.0] {
            let [a, b, c, d]: [f64; 4] = { let mut path = Path::new(200e-6, color as f64, RATE); bench::harmonics(RATE, 200.0, loud, 1.0, |x| path.process([x; 2])[0]) };
            println!("  200 Hz at {loud}: {a:.3}, harmonics {:.1} {:.1} {:.1} dB", db(b / a), db(c / a), db(d / a));
        }
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let chord = |sr: f64, i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / sr).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    for sr in [48e3, 96e3, 192e3] { for (name, loud) in [("chord", 0.0), ("chord", 0.4), ("noise", 0.25), ("noise", 1.0)] {
        for color in [0.0, 1.0] {
            let mut p = Stone::new(sr as f32);
            let x: Vec<f32> = (0..96_000).map(|i| loud * if name == "chord" { chord(sr, i) } else { noise[i] }).collect();
            // the Mac does other work too, so each color's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); std::hint::black_box(through(&mut p, [1.0, color], x)); t.elapsed().as_secs_f64() * sr / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{sr}: {name} {loud}, color {color}: {:.1} % of a core at a quarter of the blocks, {:.1} at half; steps {:?}, strayed {:?}", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2], p.path.steps.count(), p.path.troubles());
        }
    } }
    let start = std::time::Instant::now();
    Stone::new(48e3);
    println!("made in {:?}", start.elapsed());
}
