//! How the three four-pole filters differ: the bass that resonance costs, what drive does to a sine well below the
//! cutoff, and how much of the sound is left when each oscillates. Prints decibels and percent.
use std::f64::consts::TAU;
use synth_dsp::{cascade::IntegratorCascade, filter::{MAX_FEEDBACK, OtaLadder}, ladder::TransistorLadder};

const SR: f32 = 96000.0;
const NAMES: [&str; 3] = ["OTA", "transistor ladder", "integrators"];

fn filters() -> [Box<dyn FnMut(f32, f32) -> f32>; 3] {
    let (mut ota, mut ladder, mut cascade) = (OtaLadder::default(), TransistorLadder::new(12.0), IntegratorCascade::default());
    // each takes a loop gain
    [
        Box::new(move |x, k| ota.process(x, 1000.0, k / MAX_FEEDBACK, SR)),
        Box::new(move |x, k| ladder.process(x, 1000.0, k, SR)),
        Box::new(move |x, k| cascade.process(x, 1000.0, k, SR)),
    ]
}

/// Levels of `hz` and its next eight harmonics in the second half of `y`.
fn harmonics(y: &[f32], hz: f64) -> [f64; 9] {
    std::array::from_fn(|h| {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in y[48000..].iter().enumerate() {
            let a = TAU * hz * (h + 1) as f64 * i as f64 / SR as f64;
            (re, im) = (re + *v as f64 * a.cos(), im + *v as f64 * a.sin());
        }
        2.0 * (re * re + im * im).sqrt() / 48000.0
    })
}

fn main() {
    let sine = |i: usize| (TAU * 100.0 * i as f64 / SR as f64).sin() as f32;
    println!("100 Hz sine, cutoff 1 kHz: gain and distortion. Resonance as a share of the feedback at which each oscillates.");
    println!("{:>9} {:>6}  {:>22}  {:>22}  {:>22}", "resonance", "level", NAMES[0], NAMES[1], NAMES[2]);
    for res in [0.0f32, 0.5, 0.9] {
        for level in [0.05f32, 0.3, 0.5, 1.0, 2.0] {
            let cell = |mut f: Box<dyn FnMut(f32, f32) -> f32>| {
                let y: Vec<f32> = (0..96000).map(|i| f(level * sine(i), res * 4.0)).collect();
                let h = harmonics(&y, 100.0);
                let thd = h[1..].iter().map(|v| v * v).sum::<f64>().sqrt() / h[0];
                format!("{:>9.1} dB {:>8.2} %", 20.0 * (h[0] / level as f64).log10(), 100.0 * thd)
            };
            let row = filters().map(cell);
            println!("{res:>9} {level:>6}  {:>22}  {:>22}  {:>22}", row[0], row[1], row[2]);
        }
    }
    println!("\nOscillating (loop gain 4.4) with a 100 Hz sine of 0.3 passing: the sine's level against the whistle's, and");
    println!("the strongest product of the two, 200 Hz either side of the whistle");
    for (name, mut f) in NAMES.iter().zip(filters()) {
        let y: Vec<f32> = (0..96000).map(|i| f(0.3 * sine(i), 4.4)).collect();
        let at = |hz| harmonics(&y, hz)[0];
        let whistle = (980..=1020).map(|hz| (at(hz as f64), hz)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        let db = |v: f64| 20.0 * (v / whistle.0).log10();
        let side = at(whistle.1 as f64 - 200.0).max(at(whistle.1 as f64 + 200.0));
        println!("{name:>18}: whistle {} Hz, sine {:>6.1} dB, product {:>6.1} dB", whistle.1, db(at(100.0)), db(side));
    }
}
