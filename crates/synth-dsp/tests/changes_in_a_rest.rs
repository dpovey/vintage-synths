//! A knob or a switch that is moved in a silence holds from the next note on, though the effect went to rest: for those with an engine of their own. `fx/rest_tests.rs` has all others.
//! Each is held to one that a hiss at -105 dB keeps awake, in its level and sample by sample over the first 100 ms, which also shows a pitch that bends.
use synth_dsp::{chip_echo, pedal_chorus, pedal_echo, tape_echo};
const SR: f32 = 48e3;
fn rand(seed: u64) -> impl FnMut() -> f32 { let mut s = seed; move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 40) as f32 / 8_388_608.0 - 1.0 } }
fn sound(seconds: f32, seed: u64) -> Vec<f32> { let mut any = rand(seed); (0..(seconds * SR) as usize).map(|i| { let t = i as f32 / SR; 0.35 * (std::f32::consts::TAU * 220.0 * t).sin() + 0.2 * (std::f32::consts::TAU * 1310.0 * t).sin() + 0.1 * any() }).collect() }
fn level(x: &[[f32; 2]]) -> f32 { 10.0 * (x.iter().flatten().map(|x| x * x).sum::<f32>() / x.len() as f32).max(1e-9).log10() }
/// `play` has a block played, before the change or after it.
fn holds<E>(name: &str, make: impl Fn() -> E, play: impl Fn(&mut E, bool, &mut [f32], &mut [f32])) {
    let [rest, awake] = [0.0, 1e-5].map(|hiss| {
        let (mut it, mut any) = (make(), rand(9));
        let mut go = |second: bool, x: Vec<f32>| { let (mut l, mut r) = (x.clone(), x); for (l, r) in l.chunks_mut(64).zip(r.chunks_mut(64)) { play(&mut it, second, l, r) } l.iter().zip(&r).map(|(l, r)| [*l, *r]).collect::<Vec<_>>() };
        go(false, sound(2.0, 3));
        go(false, (0..12 * 48_000).map(|_| hiss * any()).collect());
        go(true, (0..2 * 48_000).map(|_| hiss * any()).collect());
        go(true, sound(1.5, 4))
    });
    let offs: Vec<f32> = rest.chunks(2400).zip(awake.chunks(2400)).map(|(a, b)| level(a) - level(b)).collect();
    let worst = offs.iter().copied().fold(0.0f32, |m, x| if x.abs() > m.abs() { x } else { m });
    let half = level(&rest[..24_000]) - level(&awake[..24_000]);
    let mut low = [[0.0f32; 2]; 2];
    let most = |x: &mut dyn Iterator<Item = f32>| x.fold(0.0f32, |m, x| m.max(x.abs()));
    let apart = 20.0 * (most(&mut rest[..4800].iter().zip(&awake).flat_map(|(a, b)| std::array::from_fn::<f32, 2, _>(|i| { let mut x = a[i] - b[i]; for low in &mut low[i] { *low += (x - *low) * 0.01; x -= *low } x }))) / most(&mut awake[..4800].iter().flatten().copied()).max(0.01)).max(1e-9).log10();
    println!("{name}: {apart:.0} dB apart, {worst:+.2} dB, the first half second {half:+.2}");
    // the hiss itself moves a compressor a little
    assert!(worst.abs() < 2.0 && half.abs() < 0.5 && apart < -20.0, "{name}");
}
#[test]
fn echo_eh78() {
    use chip_echo::*;
    let d = Settings { feedback: 0.3, ..Settings::default() };
    let all: Vec<(&str, Settings, Settings)> = vec![("LEVEL", Settings { level: 0.3, ..d }, Settings { level: 8.0, ..d }), ("BLEND", Settings { blend: 0.0, ..d }, Settings { blend: 1.0, ..d }), ("FEEDBACK", Settings { feedback: 0.0, ..d }, Settings { feedback: 0.55, ..d }),
        ("DELAY", Settings { time: 0.05, ..d }, Settings { time: 0.5, ..d }), ("DEPTH", Settings { depth: 0.0, ..d }, Settings { depth: 1.0, ..d }), ("VIBRATO", Settings { depth: 0.7, ..d }, Settings { depth: 0.7, vibrato: true, ..d }), ("ON", Settings { on: false, ..d }, d), ("SPLIT", d, Settings { split: true, ..d }), ("nothing", d, d)];
    for (n, a, b) in all { for (way, a, b) in [("up", a, b), ("down", b, a)] { holds(&format!("echoeh78 {n} {way}"), || ChipEcho::new(SR), |e, k, l, r| e.process(if k { &b } else { &a }, l, r)) } }
}
#[test]
fn echo_bo81() {
    use pedal_echo::*;
    let d = Settings { intensity: 0.3, ..Settings::default() };
    for (n, a, b) in [("TIME", Settings { time: 0.02, ..d }, Settings { time: 0.29, ..d }), ("INTENSITY", Settings { intensity: 0.0, ..d }, Settings { intensity: 0.5, ..d }), ("ECHO", Settings { echo: 0.0, ..d }, Settings { echo: 1.0, ..d }), ("ON", Settings { on: false, ..d }, d), ("nothing", d, d)] {
        for (way, a, b) in [("up", a, b), ("down", b, a)] { holds(&format!("echobo81 {n} {way}"), || PedalEcho::new(SR), |e, k, l, r| e.process(if k { &b } else { &a }, l, r)) }
    }
}
#[test]
fn chorus_bo79() {
    use pedal_chorus::*;
    let d = Settings::default();
    for (n, a, b) in [("RATE", Settings { rate: 0.0, ..d }, Settings { rate: 1.0, ..d }), ("DEPTH", Settings { depth: 0.0, ..d }, Settings { depth: 1.0, ..d }), ("ON", Settings { on: false, ..d }, d), ("nothing", d, d)] {
        for (way, a, b) in [("up", a, b), ("down", b, a)] { holds(&format!("chorusbo79 {n} {way}"), || PedalChorus::new(SR), |e, k, l, r| e.process(if k { &b } else { &a }, l, r)) }
    }
}
#[test]
fn echo_r77() {
    use tape_echo::*;
    let d = Settings { wear: 0.0, ..Settings::default() };
    for (n, a, b) in [("INPUT", Settings { input: 0.2, ..d }, Settings { input: 2.0, ..d }), ("TIME", Settings { time: 0.1, ..d }, Settings { time: 0.45, ..d }), ("INTENSITY", Settings { intensity: 0.0, ..d }, Settings { intensity: 0.5, ..d }), ("VOLUME", Settings { volume: 0.0, ..d }, Settings { volume: 1.0, ..d }), ("REVERB", Settings { reverb: 0.0, ..d }, Settings { reverb: 1.0, ..d }),
        ("CHORUS", d, Settings { chorus: true, ..d }), ("ECHO", Settings { echo: false, ..d }, d), ("DIRECT", Settings { direct: false, ..d }, d), ("TREBLE", Settings { treble: 0.0, ..d }, Settings { treble: 1.0, ..d }), ("SPLIT", d, Settings { split: true, ..d }), ("nothing", d, d)] {
        for (way, a, b) in [("up", a, b), ("down", b, a)] { holds(&format!("echor77 {n} {way}"), || TapeEcho::new(SR), |e, k, l, r| e.process(if k { &b } else { &a }, l, r)) }
    }
}
