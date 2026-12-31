use super::*;
use crate::{bench, steps::Steps};
use std::f64::consts::TAU;

/// `wah_written.rs` is the circuit's list of sums as code. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp wah::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/wah_written.rs"), "wah_circuit.rs", |rate| Path::new(rate).steps);
}
/// `scripts/wah_circuit.py wiring` asks for it, and compares it with its own.
#[test]
fn netlist() {
    bench::hand_over(&Path::netlist(0.57));
}

const RATE: f64 = 96_000.0;
/// Volts of the first three harmonics that a sine comes out with.
fn tone(wiper: f64, volts: f64, hz: f64) -> [f64; 3] {
    let mut path = Path::new(RATE);
    path.wiper(wiper);
    let y = bench::harmonics(RATE, hz, volts, 0.5, |x| path.process([x; 2])[0]);
    assert_eq!(path.troubles()[1], 0);
    y
}
fn db(x: f64) -> f64 {
    20.0 * x.log10()
}
/// The numbers are those that `scripts/wah_circuit.py levels harmonics` prints.
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    for (wiper, theirs) in [
        (0.008, [-21.27, -11.35, 1.74, -10.63, -21.87, -28.87]), (0.57, [-21.05, -11.42, -1.9, -2.16, -15.3, -22.41]), (0.999, [-21.03, -11.62, -4.28, 5.13, 12.74, 1.01]),
    ] {
        for (hz, theirs) in [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0].into_iter().zip(theirs) {
            let ours = db(tone(wiper, 1e-3, hz)[0] * 1e3);
            println!("{wiper}, {hz} Hz: {ours:.2} dB, ngspice {theirs}");
            // the steps of double the rate make 8 kHz up to 0.15 dB softer, which goes with finer ones
            assert!((ours - theirs).abs() < 0.16);
        }
    }
    // the pot, hertz and volts in; volts of the first harmonic, and the second and third below it
    for (wiper, hz, volts, theirs) in [
        (0.008, 414.0, 0.05, [0.4077, -51.3, -85.1]), (0.008, 414.0, 0.2, [1.5466, -38.2, -59.7]), (0.008, 414.0, 0.5, [2.4790, -29.2, -44.8]), (0.008, 414.0, 1.0, [2.6258, -22.5, -35.3]),
        (0.008, 414.0, 3.0, [2.3430, -11.6, -22.8]), (0.77, 720.0, 0.2, [1.2029, -41.4, -70.9]), (0.77, 720.0, 0.5, [2.3027, -31.8, -53.9]), (0.77, 720.0, 1.0, [2.7060, -23.2, -41.0]),
        (0.77, 720.0, 3.0, [2.7526, -11.6, -28.8]), (0.999, 2200.0, 0.2, [1.7011, -25.9, -44.0]), (0.999, 2200.0, 0.5, [3.5303, -14.3, -27.8]), (0.999, 2200.0, 1.0, [3.8183, -9.4, -22.4]),
        (0.999, 2200.0, 3.0, [3.6071, -5.1, -19.6]), (0.77, 200.0, 1.0, [0.4867, -34.4, -63.9]), (0.77, 200.0, 3.0, [1.4262, -23.5, -32.6]),
    ] {
        let [first, second, third] = tone(wiper, volts, hz);
        let ours = [first, db(second / first), db(third / first)];
        println!("{wiper}, {hz} Hz, {volts} V: {ours:.3?}, ngspice {theirs:?}");
        assert!((ours[0] / theirs[0] - 1.0).abs() < 0.01);
        // the softest harmonics are below what ngspice's own steps leave
        for i in 1..3 { if theirs[i] > -70.0 { assert!((ours[i] - theirs[i]).abs() < 1.0) } }
    }
}
/// `scripts/wah_circuit.py sweep`: from heel to toe in a tenth of a second, under a tone, with a pot that moves in ngspice too.
#[test]
fn a_quick_foot_does_what_it_does_to_the_circuit() {
    let theirs = [
        (1.0, 1.4331), (1.013, 0.9716), (1.021, -0.4958), (1.032, -0.3711), (1.043, -0.1793), (1.054, 0.1012), (1.065, 0.2560), (1.076, 0.1842), (1.087, -0.0476), (1.098, -0.2317), (1.103, 0.0130),
        (1.111, -0.0539), (1.15, -0.2310),
    ];
    let mut path = Path::new(RATE);
    let y: Vec<f64> = (0..(1.2 * RATE) as usize).map(|i| {
        let t = i as f64 / RATE;
        path.wiper(share((10.0 * (t - 1.0)).clamp(0.0, 1.0) as f32));
        path.process([0.3 * (TAU * 440.0 * t).sin(); 2])[0]
    }).collect();
    for (t, theirs) in theirs {
        let ours = y[(t * RATE).round() as usize];
        println!("{t} s: {ours:.4} V, ngspice {theirs}");
        assert!((ours - theirs).abs() < 0.005);
    }
}
/// The measured pedal's own curves: `scripts/measured`, from the paper. Only the coil's wire was fitted, and that to the heel and the middle.
#[test]
fn it_is_as_loud_as_the_measured_pedal() {
    for (wiper, file, most) in [
        (0.008, include_str!("../../../../scripts/measured/wah-heel.txt"), 0.5), (0.57, include_str!("../../../../scripts/measured/wah-middle.txt"), 0.5),
        (0.999, include_str!("../../../../scripts/measured/wah-toe.txt"), 0.4),
    ] {
        let mut path = Path::new(RATE);
        path.wiper(wiper);
        let answer: Vec<f64> = (0..RATE as usize).map(|i| path.process([if i == 0 { 1e-3 } else { 0.0 }; 2])[0] * 1e3).collect();
        let off: Vec<f64> = file.lines().filter(|l| !l.starts_with('#')).map(|l| {
            let (hz, theirs) = l.split_once(' ').unwrap();
            let (hz, theirs): (f64, f64) = (hz.parse().unwrap(), theirs.parse().unwrap());
            let (a, b) = answer.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (TAU * hz * i as f64 / RATE).sin_cos(); (a + y * s, b + y * c) });
            db(a.hypot(b)) - theirs
        }).collect();
        let rms = (off.iter().map(|x| x * x).sum::<f64>() / off.len() as f64).sqrt();
        println!("{wiper}: {rms:.2} dB rms off over {} frequencies, at most {:.2}", off.len(), off.iter().fold(0.0f64, |m, x| m.max(x.abs())));
        assert!(off.len() > 100 && rms < most);
    }
}
/// The code and the lists say the same to the last bit, and opening transistors at once changes no more than the rounds leave open.
#[test]
fn code_lists_and_short_cuts_agree() {
    let play = |loud: f64, change: fn(&mut Steps<2>)| {
        let mut path = Path::new(RATE);
        change(&mut path.steps);
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..48_000).map(|i| {
            path.wiper(share((i % 9600) as f32 / 9600.0));
            path.process([loud * (TAU * 147.0 * i as f64 / RATE).sin(), 0.3 * loud * noise.next() as f64])
        }).collect();
        (y, path.troubles()[1])
    };
    let far = |a: &[[f64; 2]], b: &[[f64; 2]]| a.iter().flatten().zip(b.iter().flatten()).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    let (code, missed) = play(2.5, |_| ());
    assert!(missed == 0 && code == play(2.5, |s| s.by_lists()).0);
    let other = far(&code, &play(2.5, |s| s.opens_at(1e-6)).0);
    let none = far(&play(0.5, |_| ()).0, &play(0.5, |s| s.opens_at(f64::INFINITY)).0);
    println!("opened elsewhere {other:.1e} V, not at once {none:.1e} V");
    assert!(other < 1e-4 && none < 1e-4);
}
#[test]
fn a_microvolt_is_not_heard() {
    for wiper in ENDS {
        let play = |nudge: f64| {
            let mut path = Path::new(RATE);
            path.wiper(wiper);
            (0..96_000).map(|i| path.process([1.5 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
        };
        let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("{wiper}: {most:.1e} V");
        assert!(most < 1e-4);
    }
}
/// Noise far too loud, the pedal jumping, and what is no number: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut w = Wah::new(48_000.0);
    let mut noise = crate::Noise::new(3);
    for i in 0..400 {
        let mut l: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut r: Vec<f32> = l.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (l[7], r[9]) = (f32::NAN, f32::INFINITY) }
        w.foot = None;
        w.run(&[0.5 + 0.5 * noise.next(), 0.0], &mut l, &mut r);
        assert!(l.iter().chain(&r).all(|x| x.abs() < 10.0));
    }
    println!("strayed and missed: {:?}", w.path.troubles());
    assert_eq!(w.path.troubles()[1], 0);
    w.clear();
    let (mut l, mut r) = (vec![0.0; 4800], vec![0.0; 4800]);
    w.run(&[0.0, 0.0], &mut l, &mut r);
    let rest = l.iter().chain(&r).fold(0.0f32, |m, x| m.max(x.abs()));
    println!("at rest {rest:.1e}");
    assert!(rest < 1e-6);
}
/// The pedal by itself makes no sound, however it is kicked, and under a low note a host's coarse steps can't be told from a smooth foot.
#[test]
fn the_pedal_neither_clicks_nor_zips() {
    let sr = 48_000.0;
    let kick = |x: &[f32], block: usize| {
        let mut w = Wah::new(sr);
        let (mut l, mut r) = (x.to_vec(), x.to_vec());
        for (i, (l, r)) in l.chunks_mut(block).zip(r.chunks_mut(block)).enumerate() {
            // up and down twice a second, each block at the value that it starts with
            let t = (i * block) as f32 / sr;
            w.run(&[0.5 - 0.5 * (TAU as f32 * 2.0 * t).cos(), 0.0], l, r);
        }
        l
    };
    assert!(kick(&vec![0.0; 96_000], 480).iter().all(|x| x.abs() < 1e-7));
    let low: Vec<f32> = (0..96_000).map(|i| 0.1 * (TAU * 100.0 * i as f64 / 48e3).sin() as f32).collect();
    // what is over 1 kHz: the note's own harmonics are far below
    let hiss = |y: &[f32]| {
        let (mut a, mut sum) = ([0.0f32; 4], 0.0);
        let k = pole(1000.0, sr);
        for (i, y) in y.iter().enumerate() {
            let mut x = *y;
            for a in &mut a { *a += (x - *a) * k; x -= *a }
            if i > 9600 { sum += (x * x) as f64 }
        }
        10.0 * (sum / 86_400.0).log10() as f32
    };
    let smooth = hiss(&kick(&low, 1));
    for block in [64, 256, 512, 1024] {
        let stepped = hiss(&kick(&low, block));
        println!("in blocks of {block}: {stepped:.1} dB over 1 kHz, {smooth:.1} by a smooth foot");
        assert!(stepped < -90.0);
    }
}
#[test]
fn clipping_folds_little_back() {
    let sr = 48_000.0;
    for (hz, most) in [(2100.0f64, -70.0), (3100.0, -60.0), (5100.0, -55.0), (9100.0, -40.0)] {
        for loud in [0.3, 1.0] {
            let mut w = Wah::new(sr as f32);
            let mut l: Vec<f32> = (0..96_000).map(|i| loud * (TAU * hz * i as f64 / sr).sin() as f32).collect();
            let mut r = l.clone();
            w.run(&[1.0, 0.0], &mut l, &mut r);
            let level = |hz: f64| {
                let (a, b) = l[48_000..].iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let (s, c) = (TAU * hz * i as f64 / sr).sin_cos(); (a + *x as f64 * s, b + *x as f64 * c) });
                db(a.hypot(b).max(1e-9))
            };
            let folded = (2..32).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 1.0 && x % hz > 1.0);
            let folded = folded.map(level).fold(f64::MIN, f64::max) - level(hz);
            println!("{hz} Hz at {loud}, toe down: folded {folded:.1} dB");
            assert!(folded < most);
        }
    }
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for (loud, most) in [(1.0, 1e-5), (3.0, 1e-4)] {
        for pedal in [0.0, 1.0] {
            let mut w = Wah::new(48_000.0);
            let mut l: Vec<f32> = (0..96_000).map(|i| loud * (TAU * 110.0 * i as f64 / 48e3).sin() as f32).collect();
            let mut r = l.clone();
            w.run(&[pedal, 0.0], &mut l, &mut r);
            let (mut l, mut r) = (vec![0.0; (TAIL_S * 48e3) as usize], vec![0.0; (TAIL_S * 48e3) as usize]);
            w.run(&[pedal, 0.0], &mut l, &mut r);
            let left = |s: f32| l[(s * 48e3) as usize - 480..(s * 48e3) as usize].iter().fold(0.0f32, |m, x| m.max(x.abs()));
            println!("{loud}, pedal {pedal}: {:.1e} after 1 s, {:.1e} after 2, {:.1e} at the end", left(1.0), left(2.0), left(TAIL_S));
            assert!(left(TAIL_S) < most);
        }
    }
}
/// What a host's meters show: a few notes and noise, with the pedal at five places.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..240_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    let power = |x: &[f32]| 10.0 * (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).log10();
    for pedal in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let (mut l, mut r) = (x.clone(), x.clone());
        Wah::new(48_000.0).run(&[pedal, 0.0], &mut l, &mut r);
        let (rise, peak) = (power(&l) - power(&x), l.iter().fold(0.0f32, |m, x| m.max(x.abs())) / x.iter().fold(0.0f32, |m, x| m.max(x.abs())));
        println!("pink noise, pedal at {pedal}: {rise:+.1} dB, peaks {:+.1}", db(peak as f64));
        assert!(rise.abs() < 8.0);
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let chord = |i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / 48000.0).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    for (name, loud) in [("chord", 0.1), ("chord", 0.4), ("chord", 1.0), ("chord", 3.0), ("noise", 0.1), ("noise", 1.0), ("noise", 3.0)] {
        for moving in [false, true] {
            let mut w = Wah::new(48_000.0);
            let mut l: Vec<f32> = (0..96_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
            let mut r: Vec<f32> = l.iter().map(|x| 0.9 * x).collect();
            let start = std::time::Instant::now();
            for (i, (l, r)) in l.chunks_mut(256).zip(r.chunks_mut(256)).enumerate() { w.run(&[if moving { 0.5 + 0.5 * (i as f32 * 0.05).sin() } else { 0.5 }, 0.0], l, r) }
            println!("{name} {loud}, pedal moving {moving}: {:.2} % of a core, strayed {:.4}", 50.0 * start.elapsed().as_secs_f32(), w.path.troubles()[0] as f32 / 384e3);
        }
    }
    let start = std::time::Instant::now();
    Wah::new(48_000.0);
    println!("made in {:?}", start.elapsed());
}
