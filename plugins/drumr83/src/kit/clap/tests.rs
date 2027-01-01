use super::*;
use synth_dsp::bench::code_is_current;

#[test]
fn the_code_is_that_of_the_circuit() {
    code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/clap/sound_code.rs"), "clap.rs", |sr| sound(sr).steps);
}
/// The numbers that `next` has for itself were worked out from the parts, so a part that sets one can't be changed without it. Q40's base gets 7 % more here than its resistors give, and loses 12 % less.
#[test]
fn its_own_numbers_are_those_of_the_parts() {
    let list = list();
    let of = |name: &str| list.part(name).number();
    let (tm, at) = (of("TM"), list.part("TM").at.unwrap());
    let (up, down, load) = (1.0 / (tm * (1.0 - at) + 10.0), 1.0 / (tm * at + 10.0), of("R494") + of("R230"));
    let wiper = -15.0 * down / (up + down + 1.0 / load);
    for (name, is, parts, within) in [
        ("TRIM", TRIM, -wiper * of("R230") / load, 1e-3),
        ("TURNS", TURNS, -15.0 * of("R219") / (of("R219") + of("R217") + of("R214")), 1e-9),
        ("LETS_GO", LETS_GO, -pulled(of("R227") + of("R228")), 1e-3),
        ("SEES", SEES, 1.0 / (1.0 / of("R224") + 1.0 / of("R238")), 3e-3),
        ("GETS", GETS, -BASE / (of("R222") + of("R221")), 0.08),
        ("LOSES", LOSES, (BASE - pulled(of("R222"))) / of("R221"), 0.15),
    ] {
        println!("{name}: {is} for {parts}");
        assert!((is / parts - 1.0).abs() < within, "{name} is {is}, and the parts give {parts}");
    }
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
