//! What folds back from above half the rate the circuits run at, twice the host's.

use super::*;
use std::f64::consts::TAU;

/// How strong one frequency is, through a window whose sides are 92 dB down from four cycles of its length on.
fn line(x: &[f32], hz: f64, sr: f64) -> f64 {
    let n = x.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    // two hands that turn, one with the window and one with the tone
    let ((ws, wc), (ts, tc)) = ((TAU / n).sin_cos(), (TAU * hz / sr).sin_cos());
    let ((mut a, mut b), (mut c, mut s)) = ((1.0, 0.0), (1.0, 0.0));
    for x in x {
        let (two, three) = (2.0 * a * a - 1.0, a * (4.0 * a * a - 3.0));
        let w = (0.35875 - 0.48829 * a + 0.14128 * two - 0.01168 * three) * *x as f64;
        (re, im) = (re + w * c, im + w * s);
        (a, b) = (a * wc - b * ws, a * ws + b * wc);
        (c, s) = (c * tc - s * ts, c * ts + s * tc);
    }
    (re * re + im * im).sqrt() / n
}
fn db(a: f64, b: f64) -> f64 { 20.0 * (a / b).log10() }

/// A second of one channel's sound, 30 ms after it was struck.
fn ring(c: Channel, sr: f32) -> Vec<f32> {
    let mut kit = Kit::new(sr);
    let (up, half) = (Knob::new(1.0), Knob::new(0.5));
    let sound = Sound { level: [up; CHANNELS], cymbal_tone: half, cymbal_decay: up, open_decay: up, ..Default::default() };
    let awake = std::array::from_fn(|i| i == c as usize);
    kit.hit(c, 4.4, &sound);
    (0..(1.03 * sr) as usize).map(|_| kit.next(&sound, &awake)[c as usize]).skip((0.03 * sr) as usize).collect()
}

/// The six oscillators through the two filters all the metal sounds begin with: every harmonic that comes back below 16 kHz.
#[test]
fn the_oscillators_fold_back_little() {
    let sr = 96000.0;
    let mut m = Metal::new(sr as f32);
    let x: Vec<_> = (0..96000).map(|_| m.next(sr as f32)).collect();
    for (name, x) in [("high", x.iter().map(|m| m.high).collect::<Vec<_>>()), ("low", x.iter().map(|m| m.low).collect())] {
        let lines: Vec<f64> = PITCHES.iter().flat_map(|f| (1..).map(move |n| *f as f64 * n as f64).take_while(|f| *f < 16500.0)).collect();
        let loudest = lines.iter().map(|f| line(&x, *f, sr)).fold(0.0, f64::max);
        let (mut worst, mut all) = ((0.0, 0.0), 0.0);
        for f in PITCHES {
            for n in 1..(sr * 1.2 / f as f64) as usize {
                let hz = (sr - n as f64 * f as f64).abs();
                if hz > 16000.0 || lines.iter().any(|l| (l - hz).abs() < 6.0) { continue }
                let y = line(&x, hz, sr);
                all += y * y;
                if y > worst.0 { worst = (y, hz) }
            }
        }
        println!("{name}: worst {:.1} dB at {:.0} Hz, all of it {:.1} dB, against the strongest line", db(worst.0, loudest), worst.1, db(all.sqrt(), loudest));
        assert!(db(worst.0, loudest) < -55.0);
    }
}

/// The cowbell's two are multiples of 20 Hz, and so is all that the chopping makes of them; at this rate what folds falls halfway between.
/// The lines are wide, as the sound dies away, so there is something there at any rate; what counts is what there is at this one that is more than 2 dB over that.
#[test]
fn the_cowbell_folds_back_little() {
    let scan = |sr: f64, from: usize| -> Vec<f64> {
        let x = ring(Ch::Bell, sr as f32);
        (0..790).map(|n| line(&x[x.len() * 3 / 20..x.len() * 13 / 20], (from + 20 * n) as f64, sr)).collect()
    };
    let loudest = scan(96010.0, 200).into_iter().fold(0.0, f64::max);
    let more: Vec<_> = scan(96010.0, 210).iter().zip(scan(384040.0, 210)).map(|(a, b)| a - 1.26 * b).collect();
    let (at, worst) = more.iter().enumerate().fold((0, 0.0), |a, (i, x)| if *x > a.1 { (i, *x) } else { a });
    println!("cowbell: {:.1} dB at {} Hz", db(worst, loudest), 210 + 20 * at);
    assert!(db(worst, loudest) < -50.0);
}

/// The cymbal and the hi-hats have a line every few Hz, so they are held against themselves at eight times the rate, a third of an octave at a time.
#[test]
fn cymbal_and_hats_are_as_they_are_at_a_far_higher_rate() {
    for c in [Ch::Cymbal, Ch::OpenHat, Ch::ClosedHat] {
        let bands = |sr: f32| {
            let mut x = ring(c, sr);
            // the closed one is over soon
            x.truncate(((if c == Ch::ClosedHat { 0.05 } else { 0.4 }) * sr) as usize);
            (0..16).map(|b| {
                let mid = 500.0 * 2f64.powf(b as f64 / 3.0);
                // enough lines to stand for the band
                (0..60).map(|i| line(&x, mid * 2f64.powf((i as f64 / 60.0 - 0.5) / 3.0), sr as f64).powi(2)).sum::<f64>().sqrt()
            }).collect::<Vec<_>>()
        };
        let (here, there) = (bands(96000.0), bands(768000.0));
        let top = there.iter().fold(0.0f64, |a, b| a.max(*b));
        let off: Vec<_> = here.iter().zip(&there).map(|(a, b)| (db(*b, top), db(*a, *b))).collect();
        println!("{c:?}: {}", off.iter().map(|(l, d)| format!("{l:.0}{d:+.1}")).collect::<Vec<_>>().join(" "));
        assert!(off.iter().all(|(l, d)| *l < -30.0 || d.abs() < 3.0), "{c:?}");
    }
}

/// The toms' diodes and TUNING are solved with the rest of the circuit: against themselves at eight times the rate, also while the knob turns.
#[test]
fn a_tom_is_as_it_is_at_a_far_higher_rate() {
    let run = |sr: f32, parts: TomParts, volts: f32, turned: bool| -> Vec<f32> {
        let mut tom = Tom::new(parts, sr);
        tom.pulse.hit(volts, sr);
        (0..(0.4 * sr) as usize).map(|i| {
            let at = if turned { 0.5 + 0.5 * (std::f32::consts::TAU * 3.0 * i as f32 / sr).sin() } else { 0.5 };
            tom.next(0.0, false, Knob::new(at), Knob::new(1.0), sr)
        }).collect()
    };
    let rms = |x: &[f32]| (x.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt();
    for (name, parts) in [("low", LOW), ("mid", MID), ("high", HIGH)] {
        for (volts, turned) in [(4.4, false), (14.4, false), (14.4, true)] {
            let truth: Vec<f32> = run(768e3, parts, volts, turned).into_iter().step_by(8).collect();
            let y = run(96e3, parts, volts, turned);
            let d: Vec<f32> = y.iter().zip(&truth).map(|(a, b)| a - b).collect();
            let (level, rest) = (db(rms(&y), rms(&truth)), db(rms(&truth), rms(&d)));
            println!("{name}, {volts} V, turned {turned}: {level:+.3} dB, rest {rest:.0} dB under");
            assert!(level.abs() < 0.02 && rest > 35.0);
        }
    }
}

/// Writes every sound to a file, to compare one version with another: `KIT=folder`, and `RATE` if not 96000. Prints what each costs.
#[test]
#[ignore = "a tool"]
fn render() {
    let folder = std::env::var("KIT").expect("KIT is the folder to write to");
    let sr: f32 = std::env::var("RATE").map_or(96000.0, |r| r.parse().unwrap());
    let half = Knob::new(0.5);
    for (name, c, other) in [("snare", Ch::Snare, false), ("rim", Ch::Rim, false), ("claves", Ch::Rim, true), ("clap", Ch::Clap, false), ("maracas", Ch::Clap, true),
        ("bell", Ch::Bell, false), ("cymbal", Ch::Cymbal, false), ("open", Ch::OpenHat, false), ("closed", Ch::ClosedHat, false), ("conga", Ch::MidTom, true)] {
        for (how, volts) in [("plain", 4.4), ("accent", 14.4)] {
            let mut kit = Kit::new(sr);
            let sound = Sound { level: [Knob::new(1.0); CHANNELS], snare_tone: half, snappy: half, cymbal_tone: half, cymbal_decay: half, open_decay: half, claves: other, maracas: other, conga: [other; 3], tuning: [half; 3], ..Default::default() };
            kit.hit(c, volts, &sound);
            let awake = std::array::from_fn(|i| i == c as usize);
            let start = std::time::Instant::now();
            let y: Vec<u8> = (0..(0.8 * sr) as usize).flat_map(|_| kit.next(&sound, &awake)[c as usize].to_le_bytes()).collect();
            println!("{name} {how}: {:.2} % of a core", start.elapsed().as_secs_f64() / 0.8 * 100.0);
            std::fs::write(format!("{folder}/{name}_{how}.f32"), y).unwrap();
        }
    }
}
