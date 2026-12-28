//! What each effect costs: its share of one core at 48 kHz, playing and at rest.
use std::time::Instant;
use synth_dsp::fx::{Slot, every};

fn main() {
    let secs = 60;
    for info in every() {
        let mut s = Slot::new(info, 48000.0);
        let v: Vec<f32> = info.knobs.iter().map(|k| k.default).collect();
        let mut share = |level: f32| {
            let start = Instant::now();
            for i in 0..secs * 48000 / 32 {
                let mut l: [f32; 32] = std::array::from_fn(|k| level * (((i * 32 + k) % 109) as f32 / 54.5 - 1.0));
                let mut r = l;
                s.process(true, &v, &mut l, &mut r);
                std::hint::black_box((l, r));
            }
            100.0 * start.elapsed().as_secs_f32() / secs as f32
        };
        println!("{:14} playing {:.3} %   ", info.name, share(0.3));
        share(0.0); // the tail
        println!("{:14} resting {:.4} %", "", share(0.0));
    }
}
