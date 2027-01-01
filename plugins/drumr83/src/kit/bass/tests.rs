use super::*;
use synth_dsp::bench::code_is_current;

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/bass/");
#[test]
fn the_code_is_that_of_the_circuits() {
    code_is_current(&format!("{FOLDER}control_code.rs"), "bass.rs", |sr| control(sr).steps);
    assert!(control(12e3).steps.is_written());
    code_is_current(&format!("{FOLDER}sound_code.rs"), "bass.rs", |sr| sound(sr).steps);
}
#[test]
#[ignore = "a tool"]
fn nodes() {
    let sr = 192e3;
    let mut v = Bass::new(sr);
    let k = Knobs { tune: 0.15, attack: 0.5, decay: 0.15 };
    for i in 0..(0.05 * sr) as usize {
        let y = v.next(if i < 384 { 5.0 } else { 0.0 }, 14.0, 0.0, k);
        if i % 384 == 0 { println!("{:5.1} e3 {:.3} s {:.3} pulse {:.3} e1 {:.3} e2 {:.3} tri {:.3} y {y:.3}", i as f64 / sr * 1e3, v.control.quick.steps.output(0)[0], v.control.quick.steps.output(1)[0], v.control.quick.steps.output(2)[0], v.control.quick.steps.output(3)[0], v.control.quick.steps.output(4)[0], v.wave.volts) }
    }
}
