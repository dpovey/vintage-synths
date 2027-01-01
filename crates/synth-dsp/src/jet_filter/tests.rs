use super::*;
use std::{f64::consts::TAU, time::Instant};

const SR: f64 = 96_000.0;

/// Decibels after two stages and four, for a sine of `volts`.
fn gain(at: f64, volts: f64, high: f64, hz: f64, back: f64) -> [f64; 2] {
    let mut f = JetFilter::new(SR);
    let n = SR as usize;
    let at = at.round();
    let mut sums = [[0.0; 2]; 2];
    for i in 0..2 * n {
        let w = (TAU * at * i as f64 / SR).sin_cos();
        f.set(0, volts * w.0, high, hz, back);
        let y = f.process();
        if i >= n { for k in 0..2 { sums[k][0] += y[k][0] * w.0; sums[k][1] += y[k][0] * w.1 } }
    }
    sums.map(|s| 20.0 * (2.0 * s[0].hypot(s[1]) / n as f64 / volts).log10())
}

#[test]
fn four_equal_stages_and_the_tap_after_two() {
    // 68 k over 150 k at the bottom; then 3.01 dB a stage at the corner, and 12 dB an octave for two stages
    let [low, _] = gain(50.0, 0.01, 1.0, 1000.0, 0.0);
    let ideal = |at: f64, stages: f64| -10.0 * stages * (1.0 + (at / 1000.0).powi(2)).log10();
    for at in [500.0, 1000.0, 2000.0, 4000.0] {
        let [two, four] = gain(at, 0.01, 1.0, 1000.0, 0.0);
        println!("{at} Hz: {two:.2} and {four:.2} dB");
        assert!((two - low - ideal(at, 2.0)).abs() < 0.2 && (four - low - ideal(at, 4.0)).abs() < 0.2, "{at} Hz");
    }
    assert!((low + 6.87).abs() < 0.1, "{low}");
}

#[test]
fn the_high_pass_is_one_stage() {
    let [open, _] = gain(8000.0, 0.01, 1.0, 40_000.0, 0.0);
    let [cut, _] = gain(1000.0, 0.01, 1000.0, 40_000.0, 0.0);
    println!("{open:.2} dB open, {cut:.2} at the corner");
    assert!((cut - open + 3.01).abs() < 0.4, "{open} {cut}");
}

#[test]
fn an_oscillator_at_full_level_hardly_bends_it() {
    let (soft, loud) = (gain(100.0, 0.01, 1.0, 1000.0, 0.0), gain(100.0, VOLTS, 1.0, 1000.0, 0.0));
    assert!((soft[1] - loud[1]).abs() < 0.05, "{soft:?} {loud:?}");
}

/// Level in volts, and pitch, a while after a knock.
fn ring(hz: f64, back: f64) -> (f64, f64) {
    let mut f = JetFilter::new(SR);
    let y: Vec<f64> = (0..3 * SR as usize / 2).map(|i| { f.set(0, if i < 40 { 1.0 } else { 0.0 }, 1.0, hz, back); f.process()[1][0] }).collect();
    let late = &y[SR as usize..];
    let ups: Vec<f64> = late.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, w)| i as f64 - w[0] / (w[1] - w[0])).collect();
    let pitch = if ups.len() > 2 { SR * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]) } else { 0.0 };
    (late.iter().fold(0.0f64, |m, x| m.max(x.abs())), pitch)
}

#[test]
fn it_rings_by_itself_from_four_times_round() {
    assert!(ring(1000.0, 3.8).0 < 1e-3);
    for hz in [100.0, 1000.0, 5000.0, 10_000.0] {
        let (volts, pitch) = ring(hz, 4.1);
        println!("{hz} Hz: {volts:.2} V at {pitch:.0} Hz");
        // it grows by so much a turn, so at 100 Hz it is still small
        assert!((hz < 1000.0 || volts > 0.3) && (pitch / hz - 1.0).abs() < 0.05, "{hz} Hz: {volts} V at {pitch}");
    }
}

#[test]
#[ignore = "prints"]
fn cost() {
    println!("steps: {:?}", JetFilter::new(SR).circuit.count());
    let n = 2 * SR as usize;
    for (hz, back, moving) in [(500.0, 0.0, false), (500.0, 3.5, false), (2500.0, 3.9, false), (8000.0, 3.9, false), (2500.0, 3.9, true), (2500.0, 5.0, true)] {
        let mut best = f64::MAX;
        let (mut rounds, mut most, mut missed) = (0, 0, 0);
        for _ in 0..3 {
            let mut f = JetFilter::new(SR);
            (rounds, most) = (0, 0);
            let (mut sum, t) = (0.0, Instant::now());
            for i in 0..n {
                let lfo = if moving { 1.0 + 0.8 * (TAU * 6.0 * i as f64 / SR).sin() } else { 1.0 };
                for l in 0..VOICES {
                    let saw = |cents: f64| 2.0 * (110.0 * (1.0 + 0.19 * l as f64) * cents * i as f64 / SR).fract() - 1.0;
                    f.set(l, VOLTS * (saw(1.0) + saw(1.004)), 20.0, hz * lfo, back);
                }
                sum += f.process()[1][0];
                rounds += f.circuit.rounds;
                most = most.max(f.circuit.rounds);
            }
            std::hint::black_box(sum);
            best = best.min(t.elapsed().as_secs_f64() * 50.0);
            missed = f.circuit.missed;
        }
        let mut old = vec![crate::filter::OtaLadder::default(); VOICES];
        let t = Instant::now();
        let mut sum = 0.0;
        for i in 0..n { for (l, f) in old.iter_mut().enumerate() { sum += f.process(2.0 * (110.0 * (1.0 + 0.19 * l as f32) * i as f32 / 96e3).fract() - 1.0, hz as f32, 0.5, 96e3) } }
        std::hint::black_box(sum);
        println!("{hz} Hz, back {back}, moving {moving}: four voices {best:.2} % of a core, {:.2} rounds, at most {most}, {missed} missed; formula {:.2} %", rounds as f64 / n as f64, t.elapsed().as_secs_f64() * 50.0);
    }
}

#[test]
fn the_code_is_that_of_the_circuit() {
    crate::bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/jet_filter/code.rs"), "jet_filter.rs", |rate| JetFilter::new(rate).circuit);
}
