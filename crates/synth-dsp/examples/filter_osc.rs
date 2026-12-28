//! Prints how a filter at high resonance rings after a click: level each quarter second, and its pitch from zero crossings.
use synth_dsp::filter::OtaLadder;
fn main() {
    let sr = 96000.0f32;
    for res in [0.88f32, 0.95, 1.0] {
        for hz in [55.0f32, 110.0, 440.0, 1760.0, 5000.0, 12000.0] {
            let mut f = OtaLadder::default();
            let half = (sr / hz / 2.0) as usize;
            let x: Vec<f32> = (0..192000).map(|i| f.process(if i < half { 0.3 } else { 0.0 }, hz, res, sr)).collect();
            let pk: Vec<String> = x.chunks(24000).map(|c| format!("{:.4}", c.iter().fold(0f32, |a, v| a.max(v.abs())))).collect();
            let y = &x[96000..];
            let up: Vec<f32> = (1..y.len()).filter(|&i| y[i - 1] < 0.0 && y[i] >= 0.0).map(|i| i as f32 - y[i] / (y[i] - y[i - 1])).collect();
            let cents = if up.len() > 2 { 1200.0 * ((up.len() - 1) as f32 * sr / (up[up.len() - 1] - up[0]) / hz).log2() } else { f32::NAN };
            println!("res {res} {hz:>6} Hz  {cents:>6.1} cents  peaks {}", pk.join(" "));
        }
    }
}
