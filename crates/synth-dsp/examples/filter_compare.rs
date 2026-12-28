//! How the two four-pole filters differ: the bass that resonance costs, and what drive does to a sine well below the
//! cutoff. Prints decibels and percent.
use std::f64::consts::TAU;
use synth_dsp::{filter::OtaLadder, ladder::TransistorLadder};

const SR: f32 = 96000.0;

/// Levels of the first nine harmonics of `hz` after filter `f`.
fn harmonics(mut f: impl FnMut(f32) -> f32, hz: f64, level: f32) -> [f64; 9] {
    let y: Vec<f32> = (0..96000).map(|i| f(level * (TAU * hz * i as f64 / SR as f64).sin() as f32)).collect();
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
    println!("100 Hz sine, cutoff 1 kHz. Resonance as a share of the feedback at which each filter oscillates.");
    println!("{:>9} {:>6}  {:>22}  {:>22}", "resonance", "level", "OTA: gain, distortion", "ladder: gain, distortion");
    for res in [0.0f32, 0.5, 0.9] {
        for level in [0.05f32, 0.5, 1.0, 2.0] {
            let mut ota = OtaLadder::default();
            let mut ladder = TransistorLadder::new(12.0);
            let show = |h: [f64; 9]| {
                let thd = h[1..].iter().map(|v| v * v).sum::<f64>().sqrt() / h[0];
                format!("{:>9.1} dB {:>8.2} %", 20.0 * (h[0] / level as f64).log10(), 100.0 * thd)
            };
            let a = show(harmonics(|x| ota.process(x, 1000.0, res * 4.0 / synth_dsp::filter::MAX_FEEDBACK, SR), 100.0, level));
            let b = show(harmonics(|x| ladder.process(x, 1000.0, res * 4.0, SR), 100.0, level));
            println!("{res:>9} {level:>6}  {a:>22}  {b:>22}");
        }
    }
}
