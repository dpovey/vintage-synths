use super::*;
use std::f64::consts::TAU;

/// The ends of the sensors' ranges and their means, as the paper measured them: its table 1.
const DARK: [f32; 4] = [2.79e6, 2.59e6, 3.32e6, 4.16e6];
const MEAN: [f32; 4] = [0.405e6, 0.233e6, 0.29e6, 0.240e6];
const BRIGHT: [f32; 4] = [12.7e3, 6.86e3, 7.69e3, 6.22e3];

/// Speed, intensity, volume, vibrato and cancel, with the volume at even.
fn knobs(speed: f32, intensity: f32, vibrato: bool) -> [f32; 5] {
    [speed, intensity, EVEN, vibrato as u8 as f32, 0.0]
}
/// What it answers to a small click with its sensors held still.
fn answer(sr: f32, ohms: [f32; 4], vibrato: bool) -> Vec<f32> {
    let mut t = Throb::new(sr);
    t.corner = std::array::from_fn(|i| STAGES[i].corner(ohms[i]) / (4.0 * sr));
    t.left = usize::MAX;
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
    let x = answer(sr, ohms, false);
    let x = &x[..x.len() / 4];
    let at = |i: i32| 100.0 * 1.012f32.powi(i);
    let y: Vec<f32> = (0..).map(at).take_while(|hz| *hz < 0.45 * sr).map(|hz| level(x, sr, hz)).collect();
    // deeper than 6 dB, and the lowest for a tenth of an octave either way
    (6..y.len() - 6).filter(|i| y[*i] < -6.0 && y[i - 6..i + 7].iter().all(|x| *x >= y[*i])).map(|i| (at(i as i32), y[i])).collect()
}

/// What `scripts/vibe_notches.py` calculates from the circuit.
#[test]
fn the_notches_are_where_the_circuit_has_them() {
    for sr in [44100.0, 48000.0, 96000.0] {
        let (mean, bright) = (notches(sr, MEAN), notches(sr, BRIGHT));
        println!("{sr}: mean {mean:.1?}, bright {bright:.1?}");
        assert!(mean.len() == 1 && (mean[0].0 / 412.0 - 1.0).abs() < 0.05);
        assert!(bright.len() == 2 && (bright[0].0 / 167.0 - 1.0).abs() < 0.05 && (bright[1].0 / 9500.0 - 1.0).abs() < 0.05);
        assert!((bright[1].1 + 17.0).abs() < 1.5);
        assert!(notches(sr, DARK).is_empty());
        // the bass that the capacitor beside the sensor keeps back, and the treble that the uneven sides add
        let wet = answer(sr, BRIGHT, true);
        let [bass, treble] = [50.0, 10_000.0].map(|hz| level(&wet, sr, hz) - 20.0 * VIBRATO[1].log10());
        println!("  the wet sound alone: {bass:.1} dB at 50 Hz, {treble:.1} at 10 kHz");
        assert!((bass + 3.0).abs() < 0.7 && (1.5..4.0).contains(&treble));
    }
}

const STEP: f32 = 1.0 / 3000.0;
/// One turn of the lamp once it has settled: the sensors at 64 moments, turned so that the first one's resistance is at its most at the last but one.
fn turn(speed: f32, knob: f32) -> Vec<[f32; 4]> {
    let mut light = Light::new();
    let steps = 1.0 / (speed * STEP);
    for _ in 0..(steps * (3.0 * speed).max(4.0).round()) as usize { light.step(speed, knob, false, STEP) }
    let all: Vec<[f32; 4]> = (0..steps as usize).map(|_| { light.step(speed, knob, false, STEP); light.ohms() }).collect();
    let most = (0..all.len()).max_by(|a, b| all[*a][0].total_cmp(&all[*b][0])).unwrap();
    (0..64).map(|i| all[(most + ((i as f32 - 61.5) / 64.0 * all.len() as f32).round().rem_euclid(all.len() as f32) as usize) % all.len()]).collect()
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
        assert!((fall - drawn_fall).abs() < 2.5 && (rise - drawn_rise).abs() < 2.5);
    }
    for (i, drawn) in [0.342, 0.525, 0.669, 0.782, 0.903, 1.009, 1.075, 1.158, 1.198].into_iter().enumerate() {
        let most = turn(4.0, printed(i as f32 + 2.0)).iter().map(|r| r[0] / 1e6).fold(0.0, f32::max);
        println!("at intensity {}: up to {most:.3} Mohm, drawn {drawn}", i + 2);
        assert!((most / drawn - 1.0).abs() < 0.2);
    }
    let ends = [SPEED[0], 1.3, 2.0, 3.0, 4.5, SPEED[1]].iter().flat_map(|hz| turn(*hz, 1.0)).fold([[f32::MAX, 0.0]; 4], |mut e, r| {
        for (e, r) in e.iter_mut().zip(r) { *e = [e[0].min(r), e[1].max(r)] }
        e
    });
    for (i, [low, high]) in ends.into_iter().enumerate() {
        println!("sensor {}: {:.2} k to {:.2} M; measured {:.2} k to {:.2} M", i + 1, low / 1e3, high / 1e6, BRIGHT[i] / 1e3, DARK[i] / 1e6);
        assert!((0.8..1.45).contains(&(low / BRIGHT[i])) && (high / DARK[i] - 1.0).abs() < 0.2);
    }
}

/// Figure 9: noise through the real one at 2 Hz and intensity 7. How high the upper notch goes was in the fit; when it is where was not.
#[test]
fn the_notch_takes_the_path_of_the_real_ones() {
    let path: Vec<f32> = turn(2.0, printed(7.0)).iter().map(|r| notches(48000.0, *r).last().map_or(0.0, |n| n.0)).collect();
    let top = (0..64).max_by(|a, b| path[*a].total_cmp(&path[*b])).unwrap();
    println!("highest {:.0} Hz; drawn 6860", path[top]);
    assert!((path[top] / 6860.0 - 1.0).abs() < 0.2);
    let from_top = |step: i32| (0..40).map(move |i| (top as i32 + step * i).rem_euclid(64) as usize);
    for (hz, before, after) in [(627.0, 16.0, 20.0), (1186.0, 14.0, 16.0), (2725.0, 11.0, 11.0), (3792.0, 9.0, 9.0)] {
        let [up, down] = [-1, 1].map(|step| falls(from_top(step).map(|i| path[i]), hz));
        println!("over {hz} Hz from {up:.1} before to {down:.1} after; drawn {before} and {after}, in 64ths of a turn");
        assert!((up - before).abs() < 4.0 && (down - after).abs() < 2.0);
    }
}

/// The lamp off leaves the sensors to go dark: the notches sink below hearing.
#[test]
fn cancel_puts_the_notches_out_of_hearing() {
    let mut light = Light::new();
    for _ in 0..(3.0 / STEP) as usize { light.step(4.0, 1.0, true, STEP) }
    println!("{:?}", light.ohms());
    assert!(light.ohms().iter().zip(DARK).all(|(r, dark)| *r > 0.6 * dark) && notches(48000.0, light.ohms()).is_empty());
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
    for (hz, most) in [(3100.0, -95.0), (5000.0, -70.0), (9000.0, -60.0), (11_000.0, -45.0)] {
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
            assert!(corner < 0.003 && after < 1e-4);
        }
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
