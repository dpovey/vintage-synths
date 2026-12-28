use super::*;
use crate::resample::Resample;

const SR: f32 = 96000.0;

/// Amplitude of a frequency, seen through a window that leaves nothing of others 100 Hz away.
fn at(x: &[f32], hz: f32, sr: f32) -> f32 {
    let n = x.len() as f64;
    let (mut re, mut im, mut all) = (0.0, 0.0, 0.0);
    for (i, v) in x.iter().enumerate() {
        let w = std::f64::consts::TAU * i as f64;
        let window = 0.42 - 0.5 * (w / n).cos() + 0.08 * (2.0 * w / n).cos();
        let a = w * hz as f64 / sr as f64;
        re += window * *v as f64 * a.cos();
        im += window * *v as f64 * a.sin();
        all += window;
    }
    (2.0 * (re * re + im * im).sqrt() / all) as f32
}
fn stepped(hz: f32, table: usize, place: usize, n: usize) -> Vec<f32> {
    let (mut o, mut r) = (Stepped::default(), Resample::new(CHIP, SR as f64));
    let (step, wave) = (Stepped::step(hz), waves().stored(table, place));
    (0..n).map(|_| {
        for _ in 0..r.wants() { r.push(o.next(step, wave)) }
        r.read()
    }).collect()
}
fn clean(hz: f32, table: usize, place: f32, n: usize) -> Vec<f32> {
    let mut o = Clean::default();
    (0..n).map(|_| o.next(waves(), hz / SR, table, place)).collect()
}

#[test]
fn every_table_is_whole_and_ends_on_the_plain_waves() {
    let w = waves();
    assert_eq!((w.stored.len(), w.smooth.len()), (TABLES * POSITIONS, TABLES * POSITIONS));
    assert_eq!(offset(LEVELS - 1) + (FINEST >> (LEVELS - 1)), SMOOTH);
    assert!(w.smooth.iter().flatten().all(|x| x.is_finite() && x.abs() < 1.6));
    for t in 0..TABLES {
        for (i, want) in [(60, [2, 126, 253, 6]), (61, [255, 128, 128, 128]), (62, [255; 4]), (63, [254, 192, 126, 65])] {
            let got = [0, 31, 63, 62].map(|n| w.stored(t, i)[n]);
            if i == 62 { assert_eq!(got, want) }
            assert_eq!(w.stored(t, i), w.stored(0, i), "{t}");
        }
    }
    // the saw falls all the way through the cycle, and the triangle starts at rest
    let saw: Vec<f32> = (0..CYCLE).map(|n| Waves::sample(w.stored(3, 63), n)).collect();
    assert!(saw.windows(2).all(|p| p[1] < p[0]) && saw[0] > 0.98 && saw[127] < -0.98);
    assert!(Waves::sample(w.stored(0, 60), 0).abs() < 0.03 && Waves::sample(w.stored(0, 60), 31) > 0.95);
    let mut names = NAMES.to_vec();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), TABLES);
}

#[test]
fn the_second_half_mirrors_the_first_and_a_sweep_runs_on_into_the_upper_table() {
    let w = waves();
    for n in 0..HALF { assert_eq!(Waves::sample(w.stored(7, 20), n), -Waves::sample(w.stored(7, 20), CYCLE - 1 - n)) }
    for at in [64, 90, 127, 500] { assert_eq!(w.stored(7, at), w.stored(UPPER, (at - 64).min(63))) }
}

#[test]
fn a_position_that_is_not_stored_is_a_blend_of_its_neighbours() {
    let w = waves();
    assert_eq!(tables::between(0, 1), Some((0, 4, 0.25)));
    assert_eq!([tables::between(0, 4), tables::between(0, 60), tables::between(9, 5)], [None; 3]);
    for n in 0..HALF {
        let [a, b, mid] = [4, 8, 6].map(|at| w.stored(0, at)[n] as f32);
        assert!((mid - 0.5 * (a + b)).abs() <= 0.51);
    }
}

#[test]
fn both_play_the_note_and_the_wave() {
    for (hz, place) in [(110.0, 63), (1000.0, 63), (440.0, 60)] {
        let (a, b) = (stepped(hz, 0, place, 48000), clean(hz, 0, place as f32, 48000));
        for k in [1.0, 3.0] {
            let [x, y] = [&a, &b].map(|x| at(x, k * hz, SR));
            let want = if place == 63 { 2.0 / std::f32::consts::PI / k } else { 8.0 / std::f32::consts::PI.powi(2) / k / k };
            assert!((x / want - 1.0).abs() < 0.03 && (y / want - 1.0).abs() < 0.03, "{hz} x{k}: {x} {y} {want}");
        }
    }
}

#[test]
fn a_high_note_rings_where_it_should_not_only_when_stepped() {
    // the third image of the cycle, 128 times the note either side, folds down from the hardware's clock
    let hz = 1500.0 * 1.0137;
    let [a, b] = [stepped(hz, 0, 63, 48000), clean(hz, 0, 63.0, 48000)].map(|x| {
        // the strongest thing between the harmonics below 20 kHz
        let mut worst = 0.0f32;
        for i in 0..190 {
            let f = 200.0 + 100.0 * i as f32;
            let off = (f / hz - (f / hz).round()).abs() * hz;
            if off > 150.0 { worst = worst.max(at(&x, f, SR)) }
        }
        20.0 * worst.log10()
    });
    assert!(b < -75.0 && a > b + 15.0, "stepped {a:.0} dB, clean {b:.0} dB");
}

#[test]
fn pitches_come_in_steps_only_from_the_hardware() {
    let hz = |step: u32| step as f64 * CHIP / TURN as f64;
    assert!((hz(1) - 0.1753).abs() < 1e-4 && (hz(65535) - 11489.0).abs() < 2.0);
    assert_eq!(Stepped::step(55.0), Stepped::step(55.05));
    // two cents apart at the bottom of the keyboard is all it can do
    let cents = 1200.0 * (hz(Stepped::step(65.406)) / 65.406).log2();
    assert!(cents.abs() < 2.4);
}

#[test]
fn moving_through_a_table_jumps_or_glides() {
    let run = |move_by: f32| {
        let mut o = Clean::default();
        let x: Vec<f32> = (0..4800).map(|i| o.next(waves(), 200.0 / SR, 0, i as f32 * move_by)).collect();
        x.windows(2).map(|p| (p[1] - p[0]).abs()).fold(0.0, f32::max)
    };
    assert!(run(0.008) < 1.3 * run(0.0) + 0.2, "{} {}", run(0.008), run(0.0));
}
