use super::*;
use synth_dsp::bench::code_is_current;

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/snare/");
#[test]
fn the_code_is_that_of_the_circuits() {
    code_is_current(&format!("{FOLDER}control_code.rs"), "snare.rs", |sr| control(sr).steps);
    assert!(control(12e3).steps.is_written());
    code_is_current(&format!("{FOLDER}body_code.rs"), "snare.rs", |sr| body(sr).steps);
    code_is_current(&format!("{FOLDER}snares_code.rs"), "snare.rs", |sr| snares(sr).steps);
}
#[test]
#[ignore = "a tool"]
fn nodes() {
    let sr = 192e3;
    let mut v = Snare::new(sr);
    let k = Knobs { tune: 0.5, tone: 0.5, snappy: 0.5 };
    let mut was = [0.0; 2];
    for i in 0..(0.09 * sr) as usize {
        v.next(if i < 384 { 5.0 } else { 0.0 }, 14.0, 0.0, k);
        let ms = i as f64 / sr * 1e3;
        for (n, w) in v.waves.iter().enumerate() { if was[n] < 0.0 && w.volts >= 0.0 { println!("CROSS {n} {ms:.3}") } was[n] = w.volts }
        if [96, 480, 768, 1728, 3648, 7488, 15168].contains(&i) { println!("{ms:.2} pulse {:.3} cv {:.3} tri {:.3} {:.3}", v.control.quick.steps.output(0)[0], v.control.quick.steps.output(1)[0], v.waves[0].volts, v.waves[1].volts) }
    }
}
