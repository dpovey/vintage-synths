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
                assert!(off.abs() < 1.0, "{c:?}");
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
/// Nothing in them swings from sample to sample: a microvolt more on the pulse changes no stroke by more than a millivolt.
#[test]
fn a_microvolt_is_not_heard() {
    let half = Knob::new(0.5);
    let sound = Sound { level: [Knob::new(1.0); CHANNELS], bass_tone: half, bass_decay: half, cymbal_tone: half, cymbal_decay: half, open_decay: half, ..Default::default() };
    let rest = Kit::new(96e3);
    for c in [Ch::Bass, Ch::Bell, Ch::Cymbal, Ch::OpenHat, Ch::ClosedHat] {
        for volts in [2.0, 4.4, 9.0, 14.4] {
            let mut kits = [rest.clone(), rest.clone()];
            let awake = std::array::from_fn(|i| i == c as usize);
            for (kit, more) in kits.iter_mut().zip([0.0, 1e-6]) { kit.hit(c, volts + more, &sound); }
            let mut off = 0.0f32;
            for _ in 0..9600 { let [a, b] = kits.each_mut().map(|k| k.next(&sound, &awake)[c as usize]); off = off.max((a - b).abs()); }
            assert!(off < 1e-3, "{c:?} at {volts} V: {off} V");
        }
    }
}

/// What each costs, and why: sums in a sample, in every round and at the end, bending parts, and how many rounds it takes.
#[test]
#[ignore = "a tool"]
fn sums() {
    let sr = 96e3f32;
    let half = Knob::new(0.5);
    let sound = Sound { level: [Knob::new(1.0); CHANNELS], bass_tone: half, bass_decay: half, cymbal_tone: half, cymbal_decay: half, open_decay: half, ..Default::default() };
    let rest = Kit::new(sr);
    macro_rules! tell { ($c:expr, $field:ident) => {
        let awake = std::array::from_fn(|i| i == $c as usize);
        let mut kit = rest.clone();
        kit.hit($c, 14.4, &sound);
        let (mut rounds, mut most) = ([0usize; 4], 0);
        let n = (0.4 * sr) as usize;
        for i in 0..n { kit.next(&sound, &awake); let r = kit.$field.all.steps.rounds; rounds[(i * 4 / n).min(3)] += r; most = most.max(r); }
        let mut kit = rest.clone();
        kit.hit($c, 14.4, &sound);
        let start = std::time::Instant::now();
        for _ in 0..n { kit.next(&sound, &awake); }
        let cost = start.elapsed().as_secs_f64() / 0.4 * 100.0;
        println!("{:?}: sums {:?}, {} parts; rounds {:.2?}, at most {most}, {} strayed; {cost:.1} %", $c, rest.$field.all.steps.count(), rest.$field.all.steps.bending(), rounds.map(|r| r as f64 / n as f64 * 4.0), kit.$field.all.steps.strayed);
    } }
    let start = std::time::Instant::now();
    let mut kit = rest.clone();
    for _ in 0..38400 { kit.next(&sound, &[false; CHANNELS]); }
    println!("nothing awake: {:.1} %", start.elapsed().as_secs_f64() / 0.4 * 100.0);
    tell!(Ch::Bass, bass);
    tell!(Ch::Bell, bell);
    tell!(Ch::Cymbal, cymbal);
    tell!(Ch::OpenHat, open);
    tell!(Ch::ClosedHat, closed);
}
/// One voice for 24 s of sound, `VOICE` by its number: to count cycles with `/usr/bin/time -l`, which other work on the computer changes less than the time.
#[test]
#[ignore = "a tool"]
fn long() {
    let half = Knob::new(0.5);
    let voice: usize = std::env::var("VOICE").map_or(99, |v| v.parse().unwrap());
    let sound = Sound { level: [Knob::new(1.0); CHANNELS], bass_tone: half, bass_decay: half, cymbal_tone: half, cymbal_decay: half, open_decay: half, ..Default::default() };
    let mut kit = Kit::new(96e3);
    let awake = std::array::from_fn(|i| i == voice);
    for _ in 0..60 {
        if let Some(c) = Ch::ALL.get(voice) { kit.hit(*c, 14.4, &sound); }
        for _ in 0..38400 { std::hint::black_box(kit.next(&sound, &awake)); }
    }
}
