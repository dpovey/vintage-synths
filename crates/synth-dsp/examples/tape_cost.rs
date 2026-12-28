//! What the tape machine costs: its share of one core at 48 kHz, and its slowest 256-sample block.
use std::time::Instant;
use synth_dsp::tape::{Key, Machine, Settings, Song};

fn main() {
    let still = Song { playing: false, beat: 0.0, tempo: 120.0, beats_in_bar: 4.0 };
    let base = Settings { key: Key::Record, speed: 1.0, reverse: false, motor_s: 0.3, looped: true, wow: 0.0, drive: 0.0, input: 1.0, tape: 1.0, record_bar: 1, bars: 4, play_bar: 5 };
    let start = Instant::now();
    let mut m = Machine::new(48000.0);
    println!("made in {:.1} ms", start.elapsed().as_secs_f64() * 1e3);
    let mut go = |name: &str, s: Settings, secs: usize| {
        let (mut worst, mut all) = (0.0f64, 0.0);
        for i in 0..secs * 48000 / 256 {
            let mut l: [f32; 256] = std::array::from_fn(|k| ((i * 256 + k) % 109) as f32 / 109.0 - 0.5);
            let mut r = l;
            let t = Instant::now();
            m.process(&s, &still, &mut l, &mut r);
            let t = t.elapsed().as_secs_f64();
            (worst, all) = (worst.max(t), all + t);
            std::hint::black_box((l, r));
        }
        println!("{name:34} {:.3} %, slowest block {:.0} us of 5333", 100.0 * all / secs as f64, worst * 1e6);
    };
    go("recording", base.clone(), 50);
    go("playing", Settings { key: Key::Play, ..base.clone() }, 60);
    go("playing, drive and wow", Settings { key: Key::Play, drive: 0.5, wow: 0.5, ..base.clone() }, 60);
    go("four times the speed, backwards", Settings { key: Key::Play, drive: 0.5, wow: 0.5, speed: 4.0, reverse: true, ..base.clone() }, 60);
    go("slowing down", Settings { key: Key::Stop, ..base.clone() }, 5);
    go("stopped", Settings { key: Key::Stop, ..base }, 60);
}
