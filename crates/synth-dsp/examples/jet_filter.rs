//! Writes what the Jupiter-8's filter gives for some saws, to compare with scripts/jet_filter_circuit.py: in volts after two stages and after four.
use std::{f64::consts::{PI, TAU}, fs, path::PathBuf};
use synth_dsp::jet_filter::JetFilter;

const SR: f64 = 96_000.0;
/// Half of it to settle, half to compare.
const SECS: f64 = 0.4;

/// Without aliasing: the same sum as in the script.
fn saw(t: f64, hz: f64, x: f64) -> f64 {
    x * (1..41).map(|k| -2.0 / PI / k as f64 * (TAU * k as f64 * hz * t).sin()).sum::<f64>()
}

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("a folder"));
    fs::create_dir_all(&out).unwrap();
    let mut cases = String::new();
    // high-pass, cutoff, how much goes round, volts either way, pitch
    let list = [
        (5.0, 1000.0, 0.0, 5.0, 110.0), (5.0, 1000.0, 2.0, 5.0, 110.0), (5.0, 1000.0, 3.75, 5.0, 110.0), (5.0, 1000.0, 3.75, 0.1, 110.0),
        (5.0, 300.0, 3.75, 10.0, 110.0), (5.0, 4000.0, 3.75, 5.0, 220.0), (600.0, 2500.0, 3.5, 5.0, 110.0), (5.0, 1000.0, 3.95, 5.0, 110.0), (5.0, 1000.0, 4.2, 5.0, 110.0),
    ];
    for (i, (high, hz, back, x, pitch)) in list.into_iter().enumerate() {
        let mut f = JetFilter::<1>::new(SR);
        let y: Vec<u8> = (0..(SECS * SR) as usize).flat_map(|i| {
            f.set(0, saw(i as f64 / SR, pitch, x), high, hz, back);
            f.process()
        }).flat_map(|y| y[0].to_le_bytes()).collect();
        fs::write(out.join(format!("{i}.f64")), y).unwrap();
        cases += &format!("{high} {hz} {back} {x} {pitch} {SECS}\n");
    }
    fs::write(out.join("cases.txt"), cases).unwrap();
}
