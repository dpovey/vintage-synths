//! Prints how each filter at high resonance rings after a click: level each quarter second, and its pitch from zero
//! crossings.
use synth_dsp::{cascade::IntegratorCascade, filter::OtaLadder, ladder::TransistorLadder};

const SR: f32 = 96000.0;

fn ring(name: &str, res: f32, mut f: impl FnMut(f32, f32) -> f32, hz: f32) {
    let half = (SR / hz / 2.0) as usize;
    let x: Vec<f32> = (0..192000).map(|i| f(if i < half { 0.3 } else { 0.0 }, hz)).collect();
    let pk: Vec<String> = x.chunks(24000).map(|c| format!("{:.4}", c.iter().fold(0f32, |a, v| a.max(v.abs())))).collect();
    let y = &x[96000..];
    let up: Vec<f32> = (1..y.len()).filter(|&i| y[i - 1] < 0.0 && y[i] >= 0.0).map(|i| i as f32 - y[i] / (y[i] - y[i - 1])).collect();
    let cents = if up.len() > 2 { 1200.0 * ((up.len() - 1) as f32 * SR / (up[up.len() - 1] - up[0]) / hz).log2() } else { f32::NAN };
    println!("{name} {res:<5} {hz:>6} Hz  {cents:>6.1} cents  peaks {}", pk.join(" "));
}

fn main() {
    const HZ: [f32; 6] = [55.0, 110.0, 440.0, 1760.0, 5000.0, 12000.0];
    for res in [0.88f32, 0.95, 1.0] {
        for hz in HZ {
            let mut f = OtaLadder::default();
            ring("ota        resonance", res, |x, hz| f.process(x, hz, res, SR), hz);
        }
    }
    for k in [3.9f32, 4.2, 4.6, 5.0] {
        for hz in HZ {
            let mut f = TransistorLadder::new(12.0);
            ring("transistor feedback ", k, |x, hz| f.process(x, hz, k, SR), hz);
        }
    }
    for k in [3.9f32, 4.2, 5.0, 8.0] {
        for hz in HZ {
            let mut f = IntegratorCascade::default();
            ring("integrators feedback", k, |x, hz| f.process(x, hz, k, SR), hz);
        }
    }
}
