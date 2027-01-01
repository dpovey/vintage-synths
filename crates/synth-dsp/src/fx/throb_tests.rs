use super::*;
use crate::{bench, steps::Steps};
use std::f64::consts::TAU;

/// The ends of the sensors' ranges and their means, as the paper measured them: its table 1.
const DARK: [f32; 4] = [2.79e6, 2.59e6, 3.32e6, 4.16e6];
const MEAN: [f32; 4] = [0.405e6, 0.233e6, 0.29e6, 0.240e6];
const BRIGHT: [f32; 4] = [12.7e3, 6.86e3, 7.69e3, 6.22e3];

/// Speed, intensity, volume, vibrato and cancel, with the volume at even.
fn knobs(speed: f32, intensity: f32, vibrato: bool) -> [f32; 5] {
    [speed, intensity, EVEN, vibrato as u8 as f32, 0.0]
}
/// The sensors at these resistances, and the light stays as it is.
fn held(t: &mut Throb, ohms: [f32; 4]) {
    (t.siemens, t.left) = (Throb::conducted(ohms), usize::MAX);
}
/// What it answers to a small click with its sensors held still.
fn answer(sr: f32, ohms: [f32; 4], vibrato: bool) -> Vec<f32> {
    let mut t = Throb::new(sr);
    held(&mut t, ohms);
    let mut l = vec![0.0; sr as usize];
    l[0] = 1e-3;
    let mut r = l.clone();
    t.run(&knobs(1.0, 0.0, vibrato), &mut l, &mut r);
    assert_eq!(l, r);
    l.iter().map(|x| x * 1e3).collect()
}
fn level(x: &[f32], sr: f32, hz: f32) -> f32 {
    let (a, b) = x.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| {
        let (s, c) = (TAU * hz as f64 * i as f64 / sr as f64).sin_cos();
        (a + *x as f64 * s, b + *x as f64 * c)
    });
    20.0 * (a.hypot(b).max(1e-9) as f32).log10()
}
/// Where it cuts and how deep, from 100 Hz up.
fn notches(sr: f32, ohms: [f32; 4]) -> Vec<(f32, f32)> {
    notches_from(100.0, sr, ohms)
}
fn notches_from(lowest: f32, sr: f32, ohms: [f32; 4]) -> Vec<(f32, f32)> {
    let x = answer(sr, ohms, false);
    // low ones need longer to show
    let x = &x[..if lowest < 100.0 { x.len() } else { x.len() / 4 }];
    let at = |i: i32| lowest * 1.012f32.powi(i);
    let y: Vec<f32> = (0..).map(at).take_while(|hz| *hz < 0.45 * sr).map(|hz| level(x, sr, hz)).collect();
    // deeper than 6 dB, and the lowest for a tenth of an octave either way
    (6..y.len() - 6).filter(|i| y[*i] < -6.0 && y[i - 6..i + 7].iter().all(|x| *x >= y[*i])).map(|i| (at(i as i32), y[i])).collect()
}

fn tested(ohms: [f32; 4], vibrato: usize) -> Path {
    let mut path = Path::new(96_000.0);
    path.sensors(Throb::conducted(ohms));
    path.switch(vibrato as f64);
    path
}
/// The circuit at double 48 kHz with a tone in it: volts of its first three harmonics, its sensors at these resistances.
fn tone(ohms: [f32; 4], vibrato: usize, volts: f64, hz: f64) -> [f32; 3] {
    let mut path = tested(ohms, vibrato);
    let harmonics = bench::harmonics(96_000.0, hz, volts, 4.0, |x| path.process([x; 2])[vibrato][0]);
    assert_eq!(path.troubles()[1], 0);
    harmonics.map(|x| x as f32)
}
/// `scripts/vibe_circuit.py` has the same circuit in ngspice, which shares no code with ours: `scripts/fxmatch.py curve` and `drive` print these numbers.
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    for (ohms, vibrato, theirs) in [
        (MEAN, 0, [-4.1, 4.79, -4.57, 0.99, 5.57, 6.22]), (MEAN, 1, [2.48, 4.76, 5.65, 6.23, 6.59, 6.67]),
        (BRIGHT, 0, [1.72, -5.71, -3.79, 4.66, 3.0, -9.4]), (BRIGHT, 1, [0.09, 2.44, 3.53, 4.11, 4.97, 5.72]),
    ] {
        let (mut path, tones) = (tested(ohms, vibrato), [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0]);
        let all = bench::answers(96_000.0, tones, 1e-3, 4.0, |x| path.process([x; 2])[vibrato][0]);
        assert_eq!(path.troubles()[1], 0);
        for ((hz, first), theirs) in tones.into_iter().zip(all).zip(theirs) {
            let ours = 20.0 * (first * 1e3).log10();
            println!("{hz} Hz: {ours:.2} dB, ngspice {theirs}");
            // beside a notch a little more is as near
            assert!((ours - theirs).abs() < if theirs < -9.0 { 0.8 } else { 0.12 });
        }
    }
    // volts in, and at CHORUS and VIBRATO: volts of the first harmonic, and the second and third below it
    for (volts, theirs) in [
        (0.5, [[0.5575, -49.7, -62.2], [1.0193, -50.0, -62.0]]), (1.0, [[1.0523, -30.1, -29.9], [1.8920, -27.8, -28.5]]),
        (1.5, [[1.2148, -24.7, -14.8], [2.1277, -25.3, -17.0]]), (2.0, [[1.1737, -13.3, -10.5], [2.0380, -31.8, -13.6]]),
        (4.0, [[0.9897, -3.0, -22.5], [1.5970, -10.6, -14.5]]),
    ] {
        for (vibrato, theirs) in theirs.into_iter().enumerate() {
            let [first, second, third] = tone(MEAN, vibrato, volts, 1000.0);
            let ours = [first, 20.0 * (second / first).log10(), 20.0 * (third / first).log10()];
            println!("{volts} V: {ours:.3?}, ngspice {theirs:?}");
            assert!((ours[0] / theirs[0] - 1.0).abs() < 0.01);
            for i in 1..3 { assert!((ours[i] - theirs[i]).abs() < 1.0) }
        }
    }
}
/// `throb_written.rs` is the circuit's list of sums as code. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/throb_written.rs"), "throb_circuit.rs", |rate| Path::new(rate).steps);
}
/// `scripts/vibe_circuit.py wiring` asks for these, and compares them with its own.
#[test]
fn netlist_of_the_sound_path() {
    bench::hand_over(&Path::netlist(MEAN));
}
#[test]
fn netlist_of_the_oscillator() {
    bench::hand_over(&oscillator::netlist());
}
/// `scripts/fxmatch.py` plays it by this.
#[test]
fn plays() {
    bench::play(|job| {
        let (mut path, vibrato) = (Path::new(job.rate), job.knob("vibrato"));
        path.sensors(Throb::conducted(job.knobs("ohms").map(|x| x as f32)));
        path.switch(vibrato);
        move |volts| path.process([volts; 2])[vibrato as usize][0]
    });
}
/// The code and the lists say the same to the last bit, also when overdriven. Opening transistors at once changes no more than the rounds leave open; in
/// noise it is what finds every sample.
#[test]
fn code_lists_and_short_cuts_agree() {
    let play = |noisy: f64, change: fn(&mut Steps<2>)| {
        let mut path = Path::new(96_000.0);
        path.sensors(Throb::conducted(BRIGHT));
        change(&mut path.steps);
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..48_000).map(|i| path.process([2.5 * (TAU * 147.0 * i as f64 / 96_000.0).sin(), noisy * noise.next() as f64])).collect();
        (y, path.troubles()[1])
    };
    let far = |a: &[[[f64; 2]; 2]], b: &[[[f64; 2]; 2]]| a.iter().flatten().flatten().zip(b.iter().flatten().flatten()).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    let (code, missed) = play(0.5, |_| ());
    assert!(missed == 0 && code == play(0.5, |s| s.by_lists()).0);
    let other = far(&code, &play(0.5, |s| s.opens_at(1e-5)).0);
    let none = far(&play(0.0, |_| ()).0, &play(0.0, |s| s.opens_at(f64::INFINITY)).0);
    println!("opened elsewhere {other:.1e} V, not at once {none:.1e} V");
    assert!(other < 1e-4 && none < 1e-4);
}
/// A nudge that nobody could hear changes nothing that anybody could.
#[test]
fn a_microvolt_is_not_heard() {
    let play = |nudge: f64| {
        let mut path = Path::new(96_000.0);
        path.sensors(Throb::conducted(MEAN));
        path.switch(1.0);
        (0..96_000).map(|i| path.process([1.5 * (TAU * 110.0 * i as f64 / 96_000.0).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[1][0]).collect::<Vec<f64>>()
    };
    let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    println!("{most:.1e} V");
    assert!(most < 1e-4);
}
/// Noise far too loud, the sensors jumping, left and right apart, and what is no number: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut t = Throb::new(48000.0);
    let mut noise = crate::Noise::new(3);
    for i in 0..400 {
        let mut l: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut r: Vec<f32> = l.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (l[7], r[9]) = (crate::door::MOST, -crate::door::MOST) }
        let light: [f32; 4] = std::array::from_fn(|_| 10f32.powf(5.0 + 1.5 * noise.next()));
        t.siemens = Throb::conducted(light);
        t.run(&knobs(SPEED[1], 1.0, i % 2 == 0), &mut l, &mut r);
        assert!(l.iter().chain(&r).all(|x| x.abs() < 10.0));
    }
    println!("strayed and missed: {:?}", t.path.troubles());
    assert_eq!(t.path.troubles()[1], 0);
    t.clear();
    let (mut l, mut r) = (vec![0.0; 4800], vec![0.0; 4800]);
    t.run(&knobs(1.0, 1.0, false), &mut l, &mut r);
    let rest = l.iter().chain(&r).fold(0.0f32, |m, x| m.max(x.abs()));
    println!("at rest {rest:.1e}");
    assert!(rest < 1e-6);
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    // a chord of saws, as a loud synth plays it, and white noise, which is far harder than any music
    let chord = |i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / 48000.0).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    for (name, loud) in [("chord", 0.1), ("chord", 0.4), ("chord", 1.0), ("chord", 3.0), ("noise", 0.1), ("noise", 1.0), ("noise", 3.0)] {
        let mut t = Throb::new(48000.0);
        let mut l: Vec<f32> = (0..96_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
        let mut r: Vec<f32> = l.iter().map(|x| 0.9 * x).collect();
        let start = std::time::Instant::now();
        t.run(&knobs(2.0, 1.0, false), &mut l, &mut r);
        println!("{name} {loud}: {:.2} % of a core; steps {:?}, strayed {:.4}", 50.0 * start.elapsed().as_secs_f32(), t.path.count(), t.path.troubles()[0] as f32 / 384e3);
    }
    let start = std::time::Instant::now();
    Throb::new(48000.0);
    println!("made in {:?}", start.elapsed());
}

/// Where `scripts/fxmatch.py curve vibe dark mean bright` has them.
#[test]
fn the_notches_are_where_the_circuit_has_them() {
    for sr in [44100.0, 48000.0, 96000.0] {
        let (mean, bright) = (notches(sr, MEAN), notches(sr, BRIGHT));
        println!("{sr}: mean {mean:.1?}, bright {bright:.1?}");
        assert!(mean.len() == 1 && (mean[0].0 / 437.0 - 1.0).abs() < 0.05);
        assert!(bright.len() == 2 && (bright[0].0 / 167.0 - 1.0).abs() < 0.05 && (bright[1].0 / 9500.0 - 1.0).abs() < 0.05);
        assert!((bright[1].1 + 16.5).abs() < 1.5);
        assert!(notches(sr, DARK).is_empty());
        let dark = notches_from(12.0, sr, DARK);
        println!("  dark {dark:.1?}");
        assert!(dark.len() == 2 && (dark[0].0 / 21.6 - 1.0).abs() < 0.05 && (dark[1].0 / 95.0 - 1.0).abs() < 0.05);
        // the bass that the capacitor beside the sensor keeps back, and the treble that the uneven sides add
        let wet = answer(sr, BRIGHT, true);
        let [bass, treble] = [50.0, 10_000.0].map(|hz| level(&wet, sr, hz) - 20.0 * 0.891f32.log10());
        println!("  the wet sound alone: {bass:.1} dB at 50 Hz, {treble:.1} at 10 kHz");
        assert!((bass + 3.0).abs() < 0.7 && (1.5..4.0).contains(&treble));
    }
}

const STEP: f32 = 1.0 / 3000.0;
/// Settled, and then as many steps as asked for: the sensors.
fn sweep(speed: f32, knob: f32, steps: usize) -> Vec<[f32; 4]> {
    let mut light = Light::new(STEP);
    for _ in 0..(5.0 / STEP) as usize { light.step(speed, knob, false) }
    (0..steps).map(|_| { light.step(speed, knob, false); light.ohms() }).collect()
}
/// How many steps a turn takes, from where the first sensor's resistance rises through its middle.
fn period(of: &[[f32; 4]]) -> f32 {
    let x: Vec<f32> = of.iter().map(|r| r[0].ln()).collect();
    let (low, high) = x.iter().fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
    let middle = 0.5 * (low + high);
    let ups: Vec<f32> = (1..x.len()).filter(|i| x[i - 1] < middle && x[*i] >= middle).map(|i| i as f32 - (x[i] - middle) / (x[i] - x[i - 1])).collect();
    (ups[ups.len() - 1] - ups[0]) / (ups.len() - 1) as f32
}
/// One turn of the lamp once it has settled: the sensors at 64 moments, turned so that the first one's resistance is at its most at the last but one.
fn turn(speed: f32, knob: f32) -> Vec<[f32; 4]> {
    let all = sweep(speed, knob, (4.5 / (speed * STEP)) as usize);
    let steps = period(&all);
    let all = &all[..steps.round() as usize];
    let most = (0..all.len()).max_by(|a, b| all[*a][0].total_cmp(&all[*b][0])).unwrap();
    (0..64).map(|i| all[(most + ((i as f32 - 61.5) / 64.0 * all.len() as f32).round().rem_euclid(all.len() as f32) as usize) % all.len()]).collect()
}
/// INTENSITY loads the oscillator, so it moves the speed a little, as on the original.
#[test]
fn the_pedal_gives_the_speed_it_says() {
    for hz in [0.87, 1.0, 1.2, 1.5, 1.9, 2.5, 3.0, 4.0, 5.0, 6.0, 7.0, 7.6] {
        let [low, full] = [0.4, 1.0].map(|knob| 1.0 / (STEP * period(&sweep(hz, knob, (6.5 / (hz * STEP)) as usize))));
        println!("{hz} Hz: {low:.3} at INTENSITY 4 and {full:.3} at 10");
        assert!((full / hz - 1.0).abs() < 0.01 && (0.92..1.01).contains(&(low / full)));
        assert!(hz < 7.6 || low / full < 0.96);
    }
}
/// `scripts/vibe_circuit.py lamp`: ngspice with the lamp held at 400 ohms. Pedal, INTENSITY, turns a second, and the lamp's least and most milliamperes.
const NGSPICE_LAMP: [(f64, f32, f32, [f32; 2]); 10] = [
    (0.0, 0.3, 7.117, [10.52, 24.80]), (0.0, 1.0, 7.607, [0.21, 37.92]), (1e3, 0.7, 5.405, [1.76, 33.53]), (1e3, 1.0, 5.609, [0.21, 37.92]),
    (4e3, 0.3, 3.306, [10.73, 24.47]), (4e3, 1.0, 3.412, [0.21, 37.92]), (16e3, 0.7, 1.761, [7.19, 28.00]), (16e3, 1.0, 1.761, [0.32, 35.09]),
    (100e3, 0.3, 0.844, [15.88, 19.42]), (100e3, 1.0, 0.842, [12.39, 22.89]),
];
#[test]
fn the_oscillator_is_the_one_that_ngspice_has() {
    // how often the light is worked out: 2940 to 3041 a second at the usual sample rates
    for rate in [2900.0, 3200.0] {
        for (ohms, knob, hz, ma) in NGSPICE_LAMP {
            let mut o = Oscillator::new(rate as f64);
            for _ in 0..((4.0 + 6.0 / hz) * rate) as usize { o.step_at(ohms, knob, false, 400.0); }
            let x: Vec<f32> = (0..(6.5 / hz * rate) as usize).map(|_| 1e3 * o.step_at(ohms, knob, false, 400.0)).collect();
            let got = rate / period(&x.iter().map(|x| [*x; 4]).collect::<Vec<_>>());
            let ends = [x.iter().copied().fold(f32::MAX, f32::min), x.iter().copied().fold(0.0, f32::max)];
            println!("{ohms} ohms, INTENSITY {knob}: {got:.3} Hz and {ends:.2?} mA; ngspice {hz} and {ma:?}");
            assert!((got / hz - 1.0).abs() < 0.005 && ends.iter().zip(ma).all(|(a, b)| (a - b).abs() < 0.1));
        }
    }
}
/// The paper's intensities are the marks on the knob: 1 to 9, and 10 for its end. The minimum it used only to measure the noise.
fn printed(intensity: f32) -> f32 {
    intensity / 10.0
}
/// How many steps it takes from the start until the value has fallen to `to`, with the part of a step.
fn falls(values: impl Iterator<Item = f32>, to: f32) -> f32 {
    let v: Vec<f32> = values.collect();
    let i = (1..v.len()).find(|i| v[*i] < to).unwrap();
    i as f32 - 1.0 + (v[i - 1] - to) / (v[i - 1] - v[i])
}

/// The fit: figure 8 has the first sensor at 4 Hz, read off its drawing; table 1 has the ends of each one's range at any setting.
#[test]
fn the_sensors_move_as_the_measured_ones() {
    let megohms: Vec<f32> = turn(4.0, 1.0).iter().map(|r| r[0] / 1e6).collect();
    // when it falls through each of these, and when it rises through them again, in 64ths of a turn. It falls too soon: the real lamp or sensor is slower to start
    for (level, drawn_fall, drawn_rise) in [(1.063, 3.0, 56.8), (0.655, 5.0, 46.6), (0.416, 6.0, 41.8), (0.218, 7.0, 37.5)] {
        let fall = 1.0 + falls(megohms.iter().copied(), level);
        let rise = 64.0 - falls(megohms.iter().rev().copied(), level);
        println!("at 4 Hz through {level} Mohm: {fall:.1} and {rise:.1}, drawn {drawn_fall} and {drawn_rise}");
        assert!((fall - drawn_fall).abs() < 2.5 && (rise - drawn_rise).abs() < 2.0);
    }
    for (i, drawn) in [0.342, 0.525, 0.669, 0.782, 0.903, 1.009, 1.075, 1.158, 1.198].into_iter().enumerate() {
        let most = turn(4.0, printed(i as f32 + 2.0)).iter().map(|r| r[0] / 1e6).fold(0.0, f32::max);
        println!("at intensity {}: up to {most:.3} Mohm, drawn {drawn}", i + 2);
        assert!((most / drawn - 1.0).abs() < 0.1);
    }
    let ends = [SPEED[0], 1.3, 2.0, 3.0, 4.5, SPEED[1]].iter().flat_map(|hz| turn(*hz, 1.0)).fold([[f32::MAX, 0.0]; 4], |mut e, r| {
        for (e, r) in e.iter_mut().zip(r) { *e = [e[0].min(r), e[1].max(r)] }
        e
    });
    for (i, [low, high]) in ends.into_iter().enumerate() {
        println!("sensor {}: {:.2} k to {:.2} M; measured {:.2} k to {:.2} M", i + 1, low / 1e3, high / 1e6, BRIGHT[i] / 1e3, DARK[i] / 1e6);
        assert!((low / BRIGHT[i] - 1.0).abs() < 0.05 && (high / DARK[i] - 1.0).abs() < 0.15);
    }
}

/// Figure 9: noise through the real one at 2 Hz and intensity 7. How high the upper notch goes was in the fit; when it is where was not.
#[test]
fn the_notch_takes_the_path_of_the_real_ones() {
    let path: Vec<f32> = turn(2.0, printed(7.0)).iter().map(|r| notches(48000.0, *r).last().map_or(0.0, |n| n.0)).collect();
    let top = (0..64).max_by(|a, b| path[*a].total_cmp(&path[*b])).unwrap();
    println!("highest {:.0} Hz; drawn 6860", path[top]);
    assert!((path[top] / 6860.0 - 1.0).abs() < 0.15);
    let from_top = |step: i32| (0..40).map(move |i| (top as i32 + step * i).rem_euclid(64) as usize);
    for (hz, before, after) in [(627.0, 16.0, 20.0), (1186.0, 14.0, 16.0), (2725.0, 11.0, 11.0), (3792.0, 9.0, 9.0)] {
        let [up, down] = [-1, 1].map(|step| falls(from_top(step).map(|i| path[i]), hz));
        println!("over {hz} Hz from {up:.1} before to {down:.1} after; drawn {before} and {after}, in 64ths of a turn");
        assert!((up - before).abs() < 2.0 && (down - after).abs() < 2.0);
    }
}

/// The lamp off leaves the sensors to go dark: the notches sink to where only a bass has something for them.
#[test]
fn cancel_leaves_one_notch_in_the_bass() {
    let mut light = Light::new(STEP);
    for _ in 0..(3.0 / STEP) as usize { light.step(4.0, 1.0, true) }
    println!("{:?}", light.ohms());
    assert!(light.ohms().iter().zip(DARK).all(|(r, dark)| *r > 0.6 * dark) && notches(48000.0, light.ohms()).is_empty());
    let left = notches_from(12.0, 48000.0, light.ohms());
    println!("{left:.1?}");
    assert!((60.0..100.0).contains(&left.last().unwrap().0));
}

#[test]
fn clipping_folds_little_back_and_leaves_soft_sounds_alone() {
    let sr = 48000.0;
    let play = |hz: f32, loud: f32| {
        let mut t = Throb::new(sr);
        let mut l: Vec<f32> = (0..96000).map(|i| loud * (TAU * hz as f64 * i as f64 / 48000.0).sin() as f32).collect();
        let mut r = l.clone();
        // the light holds still, so that all else is at multiples of the tone or folded
        t.run(&knobs(1.0, 0.0, true), &mut l, &mut r);
        l[48000..].to_vec()
    };
    // the higher a tone, the lower the harmonic that is past what double the rate can hold
    for (hz, most) in [(3100.0, -65.0), (5000.0, -55.0), (9000.0, -40.0), (11_000.0, -35.0)] {
        let y = play(hz, 1.0);
        let folded = (2..32).map(|n| hz * n as f32).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 1.0 && x % hz > 1.0);
        let folded = folded.map(|x| level(&y, sr, x)).fold(f32::MIN, f32::max) - level(&y, sr, hz);
        println!("{hz} Hz at full scale: folded {folded:.1} dB");
        assert!(folded < most);
    }
    let y = play(3100.0, 1.0);
    let [second, third] = [6200.0, 9300.0].map(|hz| level(&y, sr, hz) - level(&y, sr, 3100.0));
    let soft = play(3100.0, 0.03);
    let bent = level(&soft, sr, 9300.0).max(level(&soft, sr, 6200.0)) - level(&soft, sr, 3100.0);
    println!("at full scale: second {second:.1}, third {third:.1} dB; 30 dB softer: {bent:.1}");
    assert!((-40.0..-15.0).contains(&second) && (-40.0..-15.0).contains(&third) && bent < -45.0);
}

/// The original clicks as its lamp dims, because its clipping makes an offset. Here silence stays silent, and a low note stays smooth.
#[test]
fn it_does_not_click_at_any_speed() {
    for speed in [SPEED[0], 2.0, 4.0, SPEED[1]] {
        for vibrato in [false, true] {
            let mut t = Throb::new(48000.0);
            let mut l: Vec<f32> = (0..96000).map(|i| (TAU * 60.0 * i as f64 / 48000.0).sin() as f32).collect();
            let mut r = l.clone();
            t.run(&knobs(speed, 1.0, vibrato), &mut l, &mut r);
            let corner = l[2000..].windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0, f32::max);
            let (mut l, mut r) = (vec![0.0; 144_000], vec![0.0; 144_000]);
            t.run(&knobs(speed, 1.0, vibrato), &mut l, &mut r);
            let after = l[96_000..].iter().fold(0.0f32, |m, x| m.max(x.abs()));
            println!("{speed} Hz, vibrato {vibrato}: corner {corner:.5}, silence after 2 s {after:.1e}");
            assert!(corner < 0.003 && after < 3e-4);
        }
    }
}

/// The host is told when it has nothing more to say: after that nothing is left that would click if it stopped there.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for (loud, most) in [(1.0, 1e-5), (3.0, 3e-3)] {
        let mut t = Throb::new(48000.0);
        let mut l: Vec<f32> = (0..96_000).map(|i| loud * (TAU * 110.0 * i as f64 / 48000.0).sin() as f32).collect();
        let mut r = l.clone();
        t.run(&knobs(1.3, 1.0, false), &mut l, &mut r);
        let (mut l, mut r) = (vec![0.0; (TAIL_S * 48000.0) as usize], vec![0.0; (TAIL_S * 48000.0) as usize]);
        t.run(&knobs(1.3, 1.0, false), &mut l, &mut r);
        let left = l[l.len() - 480..].iter().fold(0.0f32, |m, x| m.max(x.abs()));
        println!("{loud}: {left:.1e}");
        assert!(left < most);
    }
}
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..480_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    let power = |x: &[f32]| 10.0 * (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).log10();
    for vibrato in [false, true] {
        let (mut l, mut r) = (x.clone(), x.clone());
        Throb::new(48000.0).run(&knobs(1.9, 0.7, vibrato), &mut l, &mut r);
        let rise = power(&l) - power(&x);
        println!("pink noise, vibrato {vibrato}: {rise:+.1} dB");
        assert!(rise.abs() < 3.0);
    }
}
