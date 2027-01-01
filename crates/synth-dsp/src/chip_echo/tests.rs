use super::*;
use crate::bench;
use std::f64::consts::TAU;

/// Nothing is doubled on the way to this one, so its samples are the machine's own.
const RATE: f64 = 96_000.0;
fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
fn level(x: &[f32]) -> f64 { (x.iter().map(|x| (x * x) as f64).sum::<f64>() / x.len().max(1) as f64).sqrt() }
fn most(x: &[f32]) -> f32 { x.iter().fold(0.0f32, |m, x| m.max(x.abs())) }
fn sine(sr: f64, hz: f64, loud: f64, seconds: f64) -> Vec<f32> {
    (0..(sr * seconds) as usize).map(|i| (loud * (TAU * (hz * i as f64 / sr).fract()).sin()) as f32).collect()
}
/// The same sound at both sides, and both sides of what comes out.
fn through(it: &mut ChipEcho, s: &Settings, x: &[f32]) -> [Vec<f32>; 2] {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    for (l, r) in l.chunks_mut(512).zip(r.chunks_mut(512)) { it.process(s, l, r) }
    [l, r]
}
/// Volts into the jack; volts after each stage, as the script's columns.
fn inside(s: Settings) -> impl FnMut(f64) -> [f64; 7] {
    let mut it = ChipEcho::new(RATE as f32);
    it.settings = s;
    it.begin();
    let goal = it.goal();
    move |volts| { it.step(volts as f32, &goal, 0.1, 0.1); it.seen.map(|x| x as f64) }
}

/// What `scripts/chip_echo_circuit.py small` prints, for 0.25 V: the first amplifier, the NE570's pins 6 and 7, the first chip's input, pins 14 and 15, pin 10, and the last amplifier.
#[test]
fn it_passes_what_the_circuit_does() {
    let mut good = true;
    for (hz, theirs) in [
        (55.0, [0.24014, 0.25022, 0.59639, 0.80354, 0.59010, 0.43425, 0.32550]),
        (110.0, [0.24742, 0.25633, 0.60414, 0.81425, 0.59826, 0.44679, 0.33458]),
        (250.0, [0.24948, 0.25263, 0.59995, 0.80933, 0.59549, 0.44271, 0.33017]),
        (900.0, [0.24992, 0.28285, 0.63492, 0.86699, 0.64995, 0.52710, 0.37246]),
        (2500.0, [0.24970, 0.38502, 0.74086, 1.03109, 0.84924, 0.89966, 0.50617]),
        (3200.0, [0.24958, 0.41378, 0.76836, 0.96262, 0.75566, 0.71259, 0.36668]),
        (3800.0, [0.24940, 0.43132, 0.78431, 0.80475, 0.48143, 0.28953, 0.13945]),
        (5000.0, [0.24903, 0.45386, 0.80457, 0.46758, 0.10161, 0.01290, 0.00557]),
    ] {
        let ours: [f64; 7] = std::array::from_fn(|i| { let mut play = inside(Settings { feedback: 0.0, time: TIMES[0], ..Settings::default() }); bench::harmonics::<1>(RATE, hz, 0.25, 2.0, |x| play(x)[i])[0] });
        let off: [f64; 7] = std::array::from_fn(|i| 100.0 * (ours[i] / theirs[i] - 1.0));
        println!("{hz} Hz: {ours:.4?} V, off by {off:+.1?} %");
        good &= off.iter().all(|o| o.abs() < if hz <= 1000.0 { 0.7 } else if hz < 5000.0 { 6.0 } else { 15.0 });
    }
    assert!(good);
}
/// And `tones`: the echo's volts and its second and third harmonic below them in dB, then the dry sound's. Second harmonics far down hang on how the two chips' and the cells' lie to each other. Above 1 V the LEVEL knob is at 522 k of its 1022.
#[test]
fn it_bends_as_the_circuit_does() {
    let mut good = true;
    for (volts, hz, wet, dry) in [
        (0.01, 110.0, [0.01339, -64.0, -58.3], [0.00990, -104.2, -104.2]),
        (0.01, 410.0, [0.01341, -77.0, -69.3], [0.00999, -116.7, -116.7]),
        (0.01, 1000.0, [0.01530, -71.9, -61.6], [0.01000, -205.9, -206.5]),
        (0.1, 110.0, [0.13384, -69.8, -55.9], [0.09897, -118.5, -118.5]),
        (0.1, 410.0, [0.13407, -82.3, -67.9], [0.09992, -103.2, -103.2]),
        (0.1, 1000.0, [0.15298, -73.7, -59.4], [0.09997, -114.5, -114.5]),
        (0.5, 110.0, [0.66905, -67.8, -55.2], [0.49484, -125.9, -125.9]),
        (0.5, 410.0, [0.67021, -76.5, -68.0], [0.49959, -102.9, -102.9]),
        (0.5, 1000.0, [0.76453, -66.3, -59.2], [0.49985, -124.0, -124.0]),
        (1.5, 110.0, [3.86891, -39.1, -12.6], [7.39045, -109.8, -27.9]),
        (1.5, 410.0, [3.81127, -48.7, -13.4], [7.41634, -108.9, -27.2]),
    ] {
        for (name, i, theirs) in [("echo", 6, wet), ("dry", 0, dry)] {
            let mut play = inside(Settings { level: if volts > 1.0 { 5.22 } else { 1.0 }, feedback: 0.0, time: TIMES[0], ..Settings::default() });
            let h = bench::harmonics::<3>(RATE, hz, volts, 2.0, |x| play(x)[i]);
            let ours = [h[0], db(h[1] / h[0]), db(h[2] / h[0])];
            println!("{volts} V at {hz} Hz, {name}: {:.5} V, {:.1}, {:.1}; ngspice {theirs:?}, level off by {:+.1} %", ours[0], ours[1], ours[2], 100.0 * (ours[0] / theirs[0] - 1.0));
            good &= (ours[0] / theirs[0] - 1.0).abs() < 0.02 && (1..3).all(|i| theirs[i] < -55.0 || (ours[i] - theirs[i]).abs() < if theirs[i] > -45.0 { 0.5 } else { 4.0 });
        }
    }
    assert!(good);
}
/// And `repeats`: 20 ms of 410 Hz, 60 ms between echoes, FEEDBACK's wiper at four places; volts rms of the first eight.
#[test]
fn its_repeats_are_the_circuits() {
    let mut good = true;
    for (back, theirs) in [
        (0.2, [0.15835, 0.04062, 0.01029, 0.00797, 0.00778, 0.00538, 0.00334, 0.00206]),
        (0.45, [0.15912, 0.09431, 0.05472, 0.03806, 0.02630, 0.01718, 0.01096, 0.00719]),
        (0.65, [0.15909, 0.13767, 0.11824, 0.11227, 0.10470, 0.09427, 0.08266, 0.07128]),
        (1.0, [0.15775, 0.21379, 0.28935, 0.40819, 0.54893, 0.67542, 0.76420, 0.82229]),
    ] {
        // the knob's turn that gives this share of its resistance
        let turn = (1.0f64 + back * 31.1).ln() / 32.1f64.ln();
        let mut play = inside(Settings { feedback: turn as f32, time: 0.06, ..Settings::default() });
        let y: Vec<f32> = (0..(0.56 * RATE) as usize).map(|i| { let t = i as f64 / RATE; play(if t < 0.02 { 0.4 * (TAU * 410.0 * t).sin() } else { 0.0 })[6] as f32 }).collect();
        let ours: [f64; 8] = std::array::from_fn(|k| level(&y[((k + 1) as f64 * 0.06 * RATE) as usize..][..(0.06 * RATE) as usize]));
        let off: [f64; 8] = std::array::from_fn(|k| db(ours[k] / theirs[k]));
        println!("{back}: {ours:.4?} V, off by {off:+.1?} dB");
        good &= off.iter().all(|o: &f64| o.abs() < 1.0);
    }
    assert!(good);
}
fn blip() -> Vec<f32> {
    (0..4800).map(|i| (0.3 * (TAU * 440.0 * i as f64 / 48e3).sin() * (std::f64::consts::PI * i as f64 / 4800.0).sin()) as f32).collect()
}
/// From where on FEEDBACK the echo goes on by itself, judged from the 50th round to the 100th, as after ten a dying one may still grow; and how loud it gets then.
#[test]
fn it_runs_away_where_it_says() {
    for (time, hz) in [(0.045, 250.0), (0.045, 700.0), (0.045, 1100.0), (0.045, 1700.0), (0.045, 2500.0), (0.15, 700.0), (0.15, 1100.0), (0.15, 1700.0)] {
        let rounds = |share: f64, n: usize| {
            let s = Settings { feedback: ((1.0 + share * 31.1).ln() / 32.1f64.ln()) as f32, time, blend: 1.0, ..Settings::default() };
            let mut it = ChipEcho::new(48e3);
            let first = sine(48e3, hz, 0.1, 3.0 * time);
            let skip = first.len();
            let mut x = first;
            x.resize(skip + (n as f64 * time * 48e3) as usize, 0.0);
            let [y, _] = through(&mut it, &s, &x);
            let at = |k: usize| level(&y[skip + ((k - 1) as f64 * time * 48e3) as usize..skip + (k as f64 * time * 48e3) as usize]);
            (at(n / 2), at(n), it.tail_s())
        };
        let (mut dies, mut lives) = (0.4, 0.9);
        for _ in 0..6 {
            let share = 0.5 * (dies + lives);
            let (half, end, _) = rounds(share, 100);
            if end > 0.95 * half && end > 1e-4 { lives = share } else { dies = share }
        }
        let (_, loud, tail) = rounds(1.0, 100);
        println!("{time} s, {hz} Hz: from {dies:.3} to {lives:.3} of the resistance; all the way up it settles at {:.1} dBFS rms, tail {tail:?}", db(loud));
    }
}
