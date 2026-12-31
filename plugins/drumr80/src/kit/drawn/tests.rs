use super::*;
use super::super::{Ch, CHANNELS, Kit, Sound};
use synth_dsp::bench::code_is_current;

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/drawn/");
#[test]
fn the_code_is_that_of_the_circuits() {
    let file = |n: &str| format!("{FOLDER}{n}_code.rs");
    code_is_current(&file("bass"), "drawn.rs", |sr| bass(sr as f32).steps);
    code_is_current(&file("bell"), "drawn.rs", |sr| bell(sr as f32).steps);
    code_is_current(&file("cymbal"), "drawn.rs", |sr| cymbal(sr as f32).steps);
    code_is_current(&file("open"), "drawn.rs", |sr| open(sr as f32).steps);
    code_is_current(&file("closed"), "drawn.rs", |sr| closed(sr as f32).steps);
}

/// Against the same circuits as `learn/drumr80` calculates them with a solver that shares no code with ours, and that ngspice agrees with: volts from top to bottom for a plain and an
/// accented step. The metal is never twice the same, so that is the mean of six strokes, 13.7 ms of the oscillators apart.
#[test]
fn they_are_as_loud_as_the_drawings() {
    let swing = |x: &[f32]| x.iter().fold(f32::MIN, |a, x| a.max(*x)) - x.iter().fold(f32::MAX, |a, x| a.min(*x));
    let half = Knob::new(0.5);
    let sound = Sound { level: [Knob::new(1.0); CHANNELS], bass_tone: Knob::reversed(0.5), bass_decay: half, cymbal_tone: half, cymbal_decay: half, open_decay: half, ..Default::default() };
    for sr in [96e3f32, 384e3] {
        let rest = Kit::new(sr);
        for (c, is) in [(Ch::Bass, [3.84, 11.9]), (Ch::Bell, [3.21, 7.5]), (Ch::Cymbal, [4.36, 9.21]), (Ch::OpenHat, [4.39, 8.50]), (Ch::ClosedHat, [2.71, 4.98])] {
            for (volts, is) in [4.4, 14.4].into_iter().zip(is) {
                let strokes = if c == Ch::Bass { 1 } else { 6 };
                let v = (0..strokes).map(|k| {
                    let mut kit = rest.clone();
                    let awake = std::array::from_fn(|i| i == c as usize);
                    for _ in 0..(0.0137 * k as f32 * sr) as usize { kit.next(&sound, &awake); }
                    kit.hit(c, volts, &sound);
                    let y: Vec<f32> = (0..(0.04 * sr) as usize).map(|_| kit.next(&sound, &awake)[c as usize]).collect();
                    assert_eq!(kit.missed(), 0);
                    swing(&y)
                }).sum::<f32>() / strokes as f32;
                let off = 20.0 * (v / is).log10();
                println!("{sr} Hz, {c:?} at {volts} V: {v:.2} V for {is}, {off:+.1} dB");
                assert!(off.abs() < 1.6, "{c:?}");
            }
        }
    }
}
/// The cow bell's oscillators charge what they come through, and never stop, so a stroke is as loud after a reset as before.
#[test]
fn a_reset_leaves_the_choppers_charged() {
    let mut kit = Kit::new(96e3);
    let sound = Sound { level: [Knob::new(1.0); CHANNELS], cymbal_tone: Knob::new(0.5), cymbal_decay: Knob::new(0.5), open_decay: Knob::new(0.5), ..Default::default() };
    for c in [Ch::Bell, Ch::Cymbal, Ch::OpenHat, Ch::ClosedHat] {
        let awake = std::array::from_fn(|i| i == c as usize);
        let mut power = |kit: &mut Kit| { kit.hit(c, 14.4, &sound); (0..9600).map(|_| kit.next(&sound, &awake)[c as usize].powi(2)).sum::<f32>() };
        let first = power(&mut kit);
        kit.settle(&Kit::new(96e3));
        let again = power(&mut kit);
        assert!((10.0 * (again / first).log10()).abs() < 1.0, "{c:?}: {again} after {first}");
    }
}
