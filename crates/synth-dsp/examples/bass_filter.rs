//! Writes what the bass synth's filter gives for some saws, to compare with scripts/bass_filter_circuit.py: in volts at its output.
use std::{f64::consts::{PI, TAU}, fs, path::PathBuf};
use synth_dsp::{bass_filter::{Linked, Parts}, diode::DiodeLadder};

const SR: f64 = 96000.0;
/// The time in it is a tenth of a second for what the capacitors hold to settle, and as much to compare.
const SECS: f64 = 0.24;

fn saw(t: f64, hz: f64, x: f64) -> f64 {
    x * (1..41).map(|k| -2.0 / PI / k as f64 * (TAU * k as f64 * hz * t).sin()).sum::<f64>()
}

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("a folder"));
    fs::create_dir_all(&out).unwrap();
    let save = |name: String, y: Vec<f64>| fs::write(out.join(name), y.iter().flat_map(|y| y.to_le_bytes()).collect::<Vec<_>>()).unwrap();
    let mut cases = String::new();
    let list = [(500.0, 0.0, 0.63), (1000.0, 0.5, 0.63), (1000.0, 0.9, 0.63), (1000.0, 1.0, 0.63), (2500.0, 1.0, 0.63), (1000.0, 0.9, 0.05), (6000.0, 0.7, 0.63)];
    for (i, (cutoff, knob, x)) in list.into_iter().enumerate() {
        let hz = 110.0;
        let volts = Parts::STOCK.volts();
        let ours = |times: usize| {
            let sr = SR * times as f64;
            let mut f = Linked::new(Parts::STOCK, sr);
            (0..(SECS * sr) as usize).map(|i| volts * f.process(saw(i as f64 / sr, hz, x), cutoff, knob)).step_by(times).collect()
        };
        save(format!("{i}.f64"), ours(1));
        save(format!("{i}.fine.f64"), ours(4));
        let mut f = DiodeLadder::default();
        save(format!("{i}.formula.f64"), (0..(SECS * SR) as usize)
            .map(|i| volts * f.process(saw(i as f64 / SR, hz, x) as f32, cutoff as f32, 16.6 * knob as f32, SR as f32) as f64).collect());
        cases += &format!("{cutoff} {} {knob} {x} {hz} {SECS}\n", Parts::STOCK.amperes(cutoff));
    }
    fs::write(out.join("cases.txt"), cases).unwrap();
}
