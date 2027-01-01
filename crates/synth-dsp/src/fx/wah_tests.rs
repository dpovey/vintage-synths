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
/// `scripts/fxmatch.py` plays it by this.
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = Path::new(job.rate);
        path.wiper(job.knob("wiper"));
        move |volts| path.process([volts; 2])[0]
    });
}
/// The numbers are those that `scripts/wah_circuit.py levels harmonics` prints.
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    for (wiper, theirs) in [
        (0.008, [-21.27, -11.35, 1.75, -10.63, -21.87, -28.87]), (0.57, [-21.05, -11.42, -1.9, -2.16, -15.3, -22.41]), (0.999, [-21.03, -11.61, -4.28, 5.13, 12.74, 1.01]),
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
        (0.008, 414.0, 0.05, [0.4078, -51.3, -85.1]), (0.008, 414.0, 0.2, [1.5482, -38.2, -59.7]), (0.008, 414.0, 0.5, [2.4815, -29.1, -44.8]), (0.008, 414.0, 1.0, [2.6274, -22.5, -35.3]),
        (0.008, 414.0, 3.0, [2.3445, -11.6, -22.8]), (0.77, 720.0, 0.2, [1.2045, -41.4, -70.9]), (0.77, 720.0, 0.5, [2.3050, -31.8, -53.9]), (0.77, 720.0, 1.0, [2.7077, -23.2, -41.0]),
        (0.77, 720.0, 3.0, [2.7543, -11.6, -28.8]), (0.999, 2200.0, 0.2, [1.7017, -25.9, -44.0]), (0.999, 2200.0, 0.5, [3.5311, -14.3, -27.8]), (0.999, 2200.0, 1.0, [3.8188, -9.4, -22.3]),
        (0.999, 2200.0, 3.0, [3.6074, -5.1, -19.6]), (0.77, 200.0, 1.0, [0.4869, -34.4, -63.9]), (0.77, 200.0, 3.0, [1.4267, -23.5, -32.7]),
    ] {
        let [first, second, third] = tone(wiper, volts, hz);
        let ours = [first, db(second / first), db(third / first)];
        println!("{wiper}, {hz} Hz, {volts} V: {ours:.3?}, ngspice {theirs:?}");
        assert!((ours[0] / theirs[0] - 1.0).abs() < 0.003);
        // the softest harmonics are below what ngspice's own steps leave
        for i in 1..3 { if theirs[i] > -70.0 { assert!((ours[i] - theirs[i]).abs() < 1.0) } }
    }
}
/// `scripts/wah_circuit.py sweep`: from heel to toe in a tenth of a second, under a tone, with a pot that moves in ngspice too.
#[test]
fn a_quick_foot_does_what_it_does_to_the_circuit() {
    let theirs = [
        (1.0, 1.4331), (1.013, 2.0551), (1.021, 0.1124), (1.032, -0.4189), (1.043, -0.2114), (1.054, 0.1123), (1.065, 0.2814), (1.076, 0.1988), (1.087, -0.0478), (1.098, -0.2322), (1.103, 0.0132),
        (1.111, -0.0540), (1.15, -0.2314),
    ];
    let mut path = Path::new(RATE);
    let y: Vec<f64> = (0..(1.2 * RATE) as usize).map(|i| {
        let t = i as f64 / RATE;
        path.wiper(share((10.0 * (t - 1.0)).clamp(0.0, 1.0)));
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
            path.wiper(share((i % 9600) as f64 / 9600.0));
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
        if i % 10 == 0 { (l[7], r[9]) = (crate::door::MOST, -crate::door::MOST) }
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
/// The pedal by itself makes no sound, however it is kicked, and under a tone a host's coarse steps add next to nothing to what a smooth foot does.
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
    // 440 Hz is where the pedal changes the loudness most. Steps would put tones beside it, as far off as there are blocks in a second
    let tone: Vec<f32> = (0..96_000).map(|i| 0.1 * (TAU * 440.0 * i as f64 / 48e3).sin() as f32).collect();
    let part = |y: &[f32], hz: f64| {
        let (n, y) = (86_400, &y[9600..]);
        let (a, b) = (0..n).fold((0.0, 0.0), |(a, b), i| {
            let (s, c) = (TAU * hz * i as f64 / 48e3).sin_cos();
            let x = y[i] as f64 * (0.5 - 0.5 * (TAU * i as f64 / n as f64).cos());
            (a + x * s, b + x * c)
        });
        a.hypot(b)
    };
    for (i, block) in [64, 256, 512, 1024].into_iter().enumerate() {
        let beside = |y: &[f32]| { let by = 48e3 / block as f64; db((part(y, 440.0 + by) + part(y, (440.0 - by).abs())) / part(y, 440.0)) };
        let (stepped, smooth) = (beside(&kick(&tone, block)), beside(&kick(&tone, 1)));
        println!("in blocks of {block}: {stepped:.1} dB beside the tone, {smooth:.1} by a smooth foot");
        // a slow host's steps lie so near that the movement itself is there too
        assert!(stepped < [-110.0, -80.0, -54.0, -39.0][i]);
    }
}
/// A foot that moves while nothing plays is there when the next note comes.
#[test]
fn it_moves_in_silence() {
    let sr = 48_000.0;
    let first = |before: f32| {
        let mut slot = Slot::new(&INFO, sr);
        let mut play = |pedal: f32, x: &mut [f32]| { let mut r = x.to_vec(); slot.process(true, &[pedal, 0.0], x, &mut r) };
        play(before, &mut (0..48_000).map(|i| 0.1 * (TAU * 440.0 * i as f64 / 48e3).sin() as f32).collect::<Vec<_>>());
        play(before, &mut vec![0.0; 144_000]);
        play(1.0, &mut vec![0.0; 48_000]);
        let mut x: Vec<f32> = (0..960).map(|i| 0.1 * (TAU * 2200.0 * i as f64 / 48e3).sin() as f32).collect();
        play(1.0, &mut x);
        x.iter().map(|x| x * x).sum::<f32>()
    };
    let (moved, there) = (first(0.0), first(1.0));
    println!("moved in silence {moved:.4}, there all the time {there:.4}");
    assert!((moved / there - 1.0).abs() < 0.001);
}
/// At the usual rates it is as loud as at 48 kHz, and the foot is as quick and arrives.
#[test]
fn other_rates_agree() {
    let play = |sr: f64, hz: f64, from: f32, to: f32, wait: f64| {
        let mut w = Wah::new(sr as f32);
        let mut x: Vec<f32> = (0..(sr * 0.5) as usize).map(|i| 0.01 * (TAU * hz * i as f64 / sr).sin() as f32).collect();
        let mut r = x.clone();
        w.run(&[from, 0.0], &mut x, &mut r);
        let n = (sr * wait) as usize;
        let mut x: Vec<f32> = (0..n).map(|i| 0.01 * (TAU * hz * i as f64 / sr).sin() as f32).collect();
        let mut r = x.clone();
        w.run(&[to, 0.0], &mut x, &mut r);
        let last = &x[n - (sr * 0.02) as usize..];
        (db(last.iter().map(|x| (x * x) as f64).sum::<f64>().sqrt() / (last.len() as f64).sqrt()), w.foot.unwrap()[1])
    };
    for (hz, from, to, wait) in [(400.0, 0.0, 0.0, 0.5), (750.0, 0.5, 0.5, 0.5), (2200.0, 1.0, 1.0, 0.5), (750.0, 0.0, 0.8, 0.04), (750.0, 0.1, 0.8, 0.5)] {
        let (at_48, _) = play(48e3, hz, from, to, wait);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let (level, foot) = play(sr, hz, from, to, wait);
            println!("{hz} Hz, {from} to {to}, {wait} s at {sr}: {level:.2} dB, {at_48:.2} at 48 kHz");
            assert!((level - at_48).abs() < 0.15 && (wait < 0.5 || foot == to as f64));
        }
    }
}
#[test]
fn clipping_folds_little_back() {
    let sr = 48_000.0;
    for (hz, most) in [(2100.0f64, -85.0), (3100.0, -95.0), (5100.0, -120.0), (9100.0, -120.0)] {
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
