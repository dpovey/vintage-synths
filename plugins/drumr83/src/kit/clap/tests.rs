use super::*;
use synth_dsp::bench::code_is_current;

#[test]
fn the_code_is_that_of_the_circuit() {
    code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/clap/sound_code.rs"), "clap.rs", |sr| sound(sr).steps);
}
#[test]
#[ignore = "a tool"]
fn nodes() {
    let sr = 192e3;
    let mut v = Clap::new(sr);
    let (mut sum, mut rms) = (0.0, Vec::new());
    for i in 0..(0.06 * sr) as usize {
        let y = v.next(if i < 384 { 5.0 } else { 0.0 }, 14.0, 7.5 + 7.5 * (std::f64::consts::TAU * 1100.0 * i as f64 / sr).sin());
        sum += y * y;
        if i % 384 == 383 { rms.push((sum / 384.0f64).sqrt()); sum = 0.0 }
        if [96, 192, 384, 576, 960, 1536, 1920, 2304, 2496, 2688, 3456, 4608, 4992, 5376, 6144, 6528, 7680].contains(&i) {
            println!("CLAP {:4.1} window {:.3} saw {:.3} room {:.3} passes {:.2} uA input {:.4}", i as f64 / 192.0, v.at.window, v.at.saw, v.at.room, v.at.passes * 1e6, v.at.input)
        }
    }
    println!("CLAP {rms:.3?}");
}
