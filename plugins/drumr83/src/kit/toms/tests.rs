use super::*;
use synth_dsp::bench::code_is_current;

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/toms/");
#[test]
fn the_code_is_that_of_the_circuits() {
    code_is_current(&format!("{FOLDER}control_code.rs"), "toms.rs", |sr| control(sr, &TOMS[0]).steps);
    code_is_current(&format!("{FOLDER}body_code.rs"), "toms.rs", |sr| body(sr).steps);
    code_is_current(&format!("{FOLDER}hiss_code.rs"), "toms.rs", |sr| Hiss::new(sr).circuit.steps);
    // one code for all three
    for p in &TOMS { for sr in [12e3, 192e3] { assert!(control(sr, p).steps.is_written()); } }
}
#[test]
#[ignore = "a tool"]
fn hiss_nodes() {
    let sr = 192e3;
    let (mut v, mut h, mut bits) = (Tom::new(sr, 0), Hiss::new(sr), crate::kit::drawn::Bits::new(sr));
    let k = Knobs { tune: 0.5, decay: 0.5 };
    let (mut n, mut a, mut g) = (0.0, 0.0, 0.0);
    for i in 0..(0.039 * sr) as usize {
        let t = if i < 384 { 5.0 } else { 0.0 };
        let y = h.next(bits.next(), v.gate, t);
        v.next(t, 14.0, y, k);
        (n, a, g) = (n + 1.0, a + y * y, g + v.gate);
        if [30, 340, 440, 1344, 3648, 7480].contains(&i) { println!("{:.1} ms hiss {:.4} gate {:.3}", i as f64 / 192.0, (a / n).sqrt(), g / n); (n, a, g) = (0.0, 0.0, 0.0) }
    }
}
#[test]
#[ignore = "a tool"]
fn wave_nodes() {
    let sr = 192e3;
    let mut v = Tom::new(sr, 2);
    for i in 0..(0.021 * sr) as usize {
        v.next(if i < 384 { 5.0 } else { 0.0 }, 14.0, 0.0, Knobs { tune: 1.0, decay: 0.0 });
        if [96, 383, 576, 768, 960, 1152, 1536, 1920, 2880, 3840].contains(&i) { println!("TOM {:.2} tri {:.3} {:.3} {:.3} slow {:.3} fast {:.3} pulse {:.3}", i as f64 / 192.0, v.waves[0].volts, v.waves[1].volts, v.waves[2].volts, v.control.quick.steps.output(1)[0], v.control.quick.steps.output(2)[0], v.control.quick.steps.output(0)[0]) }
    }
}
