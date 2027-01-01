use super::*;
use crate::bench;

const SR: f32 = 48_000.0;
const RATE: f64 = 2.0 * SR as f64;
fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
const NEAR: Mics = Mics { metres: 1.0, apart: 0.25 };

/// A loud chord, at three places of the trimmer: played from its tangent it is as solved whole.
#[test]
fn it_is_as_the_solver() {
    for (volts, at) in [(0.1, 1.0), (3.0, 0.7), (10.0, 1.0), (30.0, 1.0)] {
        let (mut a, (mut b, volume)) = (Amplifier::new(RATE), circuit::whole(RATE));
        a.volume(at);
        b.size(volume, 0, trimmed(at));
        let (mut off, mut all) = (0.0, 0.0);
        for i in 0..96_000 {
            let t = i as f64 / RATE;
            let x = volts * 0.3 * [82.4, 164.8, 247.1, 1415.3].iter().map(|f| (std::f64::consts::TAU * f * t).sin()).sum::<f64>();
            b.input(0, 0, 0.5 * x);
            b.input(1, 0, -0.5 * x);
            b.process();
            let (y, z) = (a.process(x), b.output(0)[0] / circuit::TURNS);
            (off, all) = (off + (y - z).powi(2), all + z * z);
        }
        let far = db((off / all).sqrt());
        println!("{volts} V at {at}: {far:.1} dB below the sound; missed {} and {}", a.missed(), b.missed);
        assert!(far < -80.0 && a.missed() == 0);
    }
}
#[test]
fn netlist() { bench::hand_over(&circuit::netlist()) }

/// Volts at the loudspeakers, harmonics below the first, for volts on the line.
fn tone(hz: f64, volts: f64) -> [f64; 5] {
    let mut a = Amplifier::new(RATE);
    let y = bench::harmonics(RATE, hz, volts, 1.0, |x| a.process(x));
    assert_eq!(a.missed(), 0);
    y
}
/// Against `scripts/tonewheel_circuit.py tested`, which was typed from the drawing.
#[test]
fn it_gives_its_watts_as_in_ngspice() {
    for (hz, want) in [(34.0, 13.78), (66.0, 14.68), (130.0, 15.54), (500.0, 16.32), (1000.0, 16.35), (3000.0, 16.01), (6000.0, 14.89)] {
        let y = db(tone(hz, 0.01)[0] / 0.01);
        println!("{hz} Hz: {y:.2} dB, ngspice {want}");
        assert!((y - want).abs() < 0.15);
    }
    let loud = [
        (1000.0, 0.1, [0.65687, -88.2, -88.1, -88.2, -88.2]), (1000.0, 1.0, [6.543, -89.8, -61.1, -89.8, -90.0]), (1000.0, 4.0, [24.621, -95.2, -37.6, -95.2, -68.2]),
        (1000.0, 8.0, [38.185, -83.1, -23.0, -83.1, -33.7]), (1000.0, 16.0, [41.147, -84.7, -18.2, -84.7, -29.1]), (1000.0, 30.0, [43.065, -79.4, -11.0, -79.4, -18.3]),
        (100.0, 4.0, [22.165, -88.1, -45.3, -88.1, -73.5]), (5000.0, 4.0, [21.794, -98.6, -34.9, -98.6, -93.3]),
    ];
    for (hz, volts, want) in loud {
        let y = tone(hz, volts);
        println!("{hz} Hz, {volts} V: {:.3} V, {:.1} W, ngspice {:.3}; harmonics {:.1?} dB, ngspice {:.1?}", y[0], y[0] * y[0] / 32.0, want[0], [1, 2, 3, 4].map(|i| db(y[i] / y[0])), &want[1..]);
        assert!(db(y[0] / want[0]).abs() < 0.1);
        for i in [2, 4] { if want[i] > -70.0 { assert!((db(y[i] / y[0]) - want[i]).abs() < 0.3, "harmonic {}", i + 1) } }
    }
}
/// The horn and the drum against the envelopes of a recorded cabinet: seconds after the switch, and turns a second.
#[test]
fn they_speed_up_and_slow_down_as_recorded() {
    let run = |mut t: Turner, from: f32, to: Turning, points: &[(f32, f32)]| {
        t.hz = from;
        let (mut s, mut worst) = (0.0f32, 0.0f32);
        for (at, want) in points {
            while s < *at { t.step(to, LOOK as f32 / SR); s += LOOK as f32 / SR }
            println!("{at} s: {:.2} turns a second, recorded {want}", t.hz);
            worst = worst.max((t.hz - want).abs());
        }
        worst
    };
    assert!(run(Turner::horn(), 0.51, Turning::Fast, &[(0.75, 3.8), (1.0, 5.0), (1.25, 5.65), (1.5, 6.05), (2.0, 6.45), (2.5, 6.6)]) < 0.6);
    assert!(run(Turner::horn(), 6.6, Turning::Slow, &[(0.4, 4.5), (0.65, 3.9), (0.9, 3.2), (1.15, 2.1), (1.4, 1.55), (1.65, 1.2)]) < 0.8);
    assert!(run(Turner::drum(), 0.67, Turning::Fast, &[(1.5, 1.2), (2.5, 1.76), (3.5, 2.6), (4.5, 3.54), (5.5, 4.3), (6.5, 4.98), (7.5, 5.43), (8.5, 5.8), (9.5, 6.09)]) < 0.15);
    assert!(run(Turner::drum(), 6.1, Turning::Slow, &[(1.65, 4.7), (2.65, 4.3), (3.65, 3.69), (4.65, 3.04), (5.65, 2.47), (6.65, 1.97), (7.65, 1.54), (8.65, 1.23), (10.65, 0.85)]) < 0.4);
}
/// How loud a tone of `hz` is at the left microphone, as its mean and how far it goes up and down, in dB.
fn swing(hz: f32, to: Turning) -> (f64, f64) {
    let mut r = Rotors::new(SR);
    r.settle(to);
    let y: Vec<f64> = (0..4 * SR as usize).map(|i| r.process((TAU * (hz * i as f32 / SR).fract()).sin(), to, NEAR)[0] as f64).collect();
    let piece = (SR * 8.0 / hz.max(400.0)) as usize;
    let loud: Vec<f64> = y[SR as usize..].chunks_exact(piece).map(|c| db((2.0 * c.iter().map(|y| y * y).sum::<f64>() / piece as f64).sqrt())).collect();
    (loud.iter().sum::<f64>() / loud.len() as f64, loud.iter().fold(f64::MIN, |m, x| m.max(*x)) - loud.iter().fold(f64::MAX, |m, x| m.min(*x)))
}
#[test]
fn the_treble_swings_and_the_bass_stays() {
    for hz in [60.0, 100.0, 200.0, 400.0, 800.0, 1600.0, 3200.0, 6000.0] {
        let (mean, swing) = swing(hz, Turning::Fast);
        println!("{hz} Hz: {mean:.1} dB, and {swing:.1} dB up and down");
    }
    assert!(swing(80.0, Turning::Fast).1 < 2.5 && swing(1600.0, Turning::Fast).1 > 8.0);
}
/// How loud five tones are on average and how far they swing, as the crossover, the horn's and the drum's depth and the walls make them: for any change to be meant.
#[test]
fn the_cabinet_is_as_it_was_set() {
    for (hz, mean, up_and_down) in [(200.0, 0.1, 4.1), (400.0, 0.5, 6.6), (800.0, 1.9, 17.3), (1600.0, 7.0, 29.4), (3200.0, 1.1, 22.7)] {
        let (a, b) = swing(hz, Turning::Fast);
        println!("{hz} Hz: {a:.2} dB, {b:.2} up and down");
        assert!((a - mean).abs() < 0.3 && (b - up_and_down).abs() < 1.0);
    }
}
/// The horn passes the left microphone first and the drum the right one, a quarter of a turn apart as the microphones are.
#[test]
fn they_turn_against_each_other() {
    let mut r = Rotors::new(SR);
    r.settle(Turning::Fast);
    let looks: Vec<[[f32; 2]; 2]> = (0..SR as usize / LOOK).map(|_| { for _ in 0..LOOK { r.process(0.0, Turning::Fast, NEAR); } r.ways.map(|side| [side[0].loud[1], side[WAYS].loud[1]]) }).collect();
    for (i, want) in [0.25, 0.75].into_iter().enumerate() {
        // where in its turn each side is loudest, by the first harmonic of how loud it gets
        let [left, right] = [0, 1].map(|side| {
            let turns = |k: usize| (k * LOOK) as f32 / SR * r.speeds()[i];
            let (a, b) = looks.iter().enumerate().take_while(|(k, _)| turns(*k) < 6.0).fold((0.0, 0.0), |(a, b), (k, x)| { let (s, c) = (TAU * turns(k)).sin_cos(); (a + x[side][i] * s, b + x[side][i] * c) });
            a.atan2(b) / TAU
        });
        let later = (right - left).rem_euclid(1.0);
        println!("the right microphone hears it {later:.3} turns after the left one");
        assert!((later - want).abs() < 0.02);
    }
}
/// A high tone's pitch goes up and down by as much as the mouth comes closer and goes away: 0.18 m round at 6.67 turns a second are 7.5 m/s, and so 38 cents.
#[test]
fn the_horn_bends_the_pitch() {
    let mut r = Rotors::new(SR);
    r.settle(Turning::Fast);
    let (mut least, mut most) = (f32::MAX, 0.0f32);
    for i in 0..SR as usize {
        r.process(0.0, Turning::Fast, NEAR);
        if i > 100 { let pitch = 1.0 - r.by[0][0].late; (least, most) = (least.min(pitch), most.max(pitch)) }
    }
    let cents = |x: f32| 1200.0 * x.log2();
    println!("{:.1} to {:.1} cents", cents(least), cents(most));
    assert!((cents(most) - 37.6).abs() < 1.5 && (cents(least) + 37.6).abs() < 1.5);
}
#[test]
fn it_stays_still_and_comes_to_rest() {
    let mut r = Rotors::new(SR);
    let mut a = Amplifier::new(RATE);
    for _ in 0..1000 { a.process(0.0); }
    let quiet = a.process(0.0).abs();
    println!("at rest {quiet:.1e} V, {:?}", r.process(0.0, Turning::Still, NEAR));
    assert!(quiet < 1e-3);
    let mut noise = crate::Noise::new(3);
    for i in 0..SR as usize { let y = a.process(300.0 * noise.next() as f64); assert!(y.abs() < 200.0, "{i}: {y}"); let y = r.process(y as f32, if i % 9000 < 4000 { Turning::Fast } else { Turning::Still }, NEAR); assert!(y.iter().all(|y| y.abs() < 2000.0)) }
    println!("missed {}", a.missed());
    assert_eq!(a.missed(), 0);
}
#[test]
fn next_to_nothing_comes_through() {
    let (usual, least) = (tone(500.0, 0.1)[0] / 0.1, tone(500.0, 1e-6)[0] / 1e-6);
    println!("{usual:.4} and {least:.4}");
    assert!(db(least / usual).abs() < 0.02);
}
/// What a loud high tone leaves below it, where nothing of its own can be.
#[test]
fn little_folds_back() {
    let (hz, sr) = (5937.0, SR as f64);
    let (mut a, mut down) = (Amplifier::new(RATE), crate::oversample::Doubled::default());
    let y: Vec<f64> = (0..SR as usize * 3 / 2).map(|i| down.down([0.0, 0.5].map(|h| a.process(8.0 * (std::f64::consts::TAU * (hz * (i as f64 + h) / sr).fract()).sin()) as f32)) as f64).collect();
    let y = &y[SR as usize / 2..];
    let part = |hz: f64| {
        let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (std::f64::consts::TAU * (hz * i as f64 / sr).fract()).sin_cos(); let w = 1.0 - (std::f64::consts::TAU * i as f64 / sr).cos(); (a + y * w * s, b + y * w * c) });
        2.0 * a.hypot(b) / sr
    };
    let tone = part(hz);
    let worst = (5..40).filter_map(|k| { let at = (k as f64 * hz).rem_euclid(sr); let at = at.min(sr - at); (at > 20.0 && (1..5).all(|h| (at - h as f64 * hz).abs() > 20.0)).then(|| (db(part(at) / tone), k, at)) }).fold((-999.0, 0, 0.0), |m, x| if x.0 > m.0 { x } else { m });
    println!("{tone:.1} V; the most that folds is harmonic {} at {:.0} Hz, {:.1} dB below", worst.1, worst.2, -worst.0);
    assert!(worst.0 < -50.0);
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let (mut a, mut r, mut sum) = (Amplifier::new(RATE), Rotors::new(SR), 0.0);
    for volts in [1.0, 6.0, 20.0] {
        let start = std::time::Instant::now();
        for i in 0..2 * RATE as usize { let t = i as f64 / RATE; sum += a.process(volts * 0.4 * [82.4, 164.8, 247.1, 415.3].iter().map(|f| (std::f64::consts::TAU * f * t).sin()).sum::<f64>()) }
        println!("amplifier at {volts} V: {:.2} % of a core", 50.0 * start.elapsed().as_secs_f64());
    }
    let start = std::time::Instant::now();
    for i in 0..2 * SR as usize { sum += r.process((i as f32 * 0.1).sin(), Turning::Fast, NEAR)[0] as f64 }
    println!("what turns: {:.2} % of a core ({sum:.1e})", 50.0 * start.elapsed().as_secs_f64());
}
