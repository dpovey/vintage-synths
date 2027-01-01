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

/// What a formula has as a rounded number, worked out again from the lists: none is further off than it says here, as a share.
#[test]
fn the_rounded_numbers_are_those_of_the_parts() {
    let beside = |r: &[f64]| 1.0 / r.iter().map(|r| 1.0 / r).sum::<f64>();
    let mut all: Vec<(&str, f64, f64, f64)> = vec![];
    let mut held = |name, typed: f32, parts: f64, off: f64| all.push((name, typed as f64, parts, off));

    for which in [LOW, MID, HIGH] {
        let list = tom_parts(which);
        let r = |n: &str| list.part(n).number();
        let fed = beside(&[r("R216"), r("R217")]) + r("R220");
        held("ROOM_FED", ROOM_FED, r("R218"), 1e-6);
        held("ROOM_LOAD", ROOM_LOAD, r("R221"), 1e-6);
        held("ROOM_BASE", ROOM_BASE, fed, 0.01);
        held("ROOM_SHARE", ROOM_SHARE, r("R217") / (r("R216") + r("R217")), 0.01);
        held("ROOM_HIGH", ROOM_HIGH, r("R221") + beside(&[r("R222"), r("R223")]), 0.01);
        held("ROOM_LOW", ROOM_LOW, beside(&[r("R222") + beside(&[r("R221"), r("R223")]), r("R232")]), 0.03);
        held("ROOM_KEPT, by R223", ROOM_KEPT, r("R223") / (r("R221") + r("R223")), 0.01);
        held("ROOM_KEPT, by R232", ROOM_KEPT, r("R232") / (r("R222") + r("R232")), 0.01);
        held("AFTER_S", Hiss::AFTER_S, r("C71") * fed, 0.02);
        // what `Level` counts in
        held("R232", 100e3, r("R232"), 1e-6);
        held("R233", 100e3, r("R233"), 1e-6);
    }

    let rim = rim_parts();
    let r = |n: &str| rim.part(n).number();
    held("MIX_OHMS", MIX_OHMS as f32, beside(&[r("R317"), r("R318"), r("R320")]), 0.03);
    held("EDGE_OHMS, C111", EDGE_OHMS[0], beside(&[r("R307"), r("R301") + r("R302")]), 0.01);
    held("EDGE_OHMS, C114", EDGE_OHMS[1], beside(&[r("R306"), r("R310") + r("R311")]), 0.01);
    held("GATE_S", GATE_S, r("C113") * beside(&[r("R305"), r("R327")]), 0.01);

    let clap = clap_parts();
    let r = |n: &str| clap.part(n).number();
    // its envelope's end is at -15 V, and the comparator's -5 are a third of them
    held("WINDOW", Saw::WINDOW, r("R350") * r("C140") * 3f64.ln(), 0.01);
    held("TOP", Saw::TOP, -15.0 * r("R354") / (r("R354") + r("R355")), 0.02);
    // the trimmer where it gives the notes' 6 V
    held("TRIMMER, volts", TRIMMER.0 as f32, -15.0 * 0.65, 1e-6);
    held("TRIMMER, ohms", TRIMMER.1 as f32, 0.35 * 0.65 * r("TM3"), 0.04);

    let maracas = maracas_parts();
    let r = |n: &str| maracas.part(n).number();
    held("HOLDS_S", HOLDS_S, r("C135") * beside(&[r("R345"), r("R344")]), 0.01);
    held("SWELLS_S", SWELLS_S, r("C134") * r("R341"), 0.01);
    held("STOPS_S", STOPS_S, r("C134") * r("R343"), 0.01);

    let metal = metal_parts();
    let r = |n: &str| metal.part(n).number();
    for ([ic, c, by, trimmer], hz) in [
        ["IC1f", "C1", "R40", ""], ["IC1d", "C3", "R42", ""], ["IC1e", "C2", "R41", ""], ["IC1c", "C4", "R43", ""], ["IC1b", "C5", "R45", "TM2"], ["IC1a", "C6", "R44", "TM1"],
    ].into_iter().zip(PITCHES) {
        let [high, up, down] = ["high", "up", "down"].map(|n| metal.part(ic).of_type(n));
        let (rise, fall) = (((high - down) / (high - up)).ln(), (up / down).ln());
        let ohms = r(by) + if trimmer.is_empty() { 0.0 } else { r(trimmer) * metal.part(trimmer).at.unwrap() };
        held("PITCHES", hz, 1.0 / (r(c) * ohms * (rise + fall)), 0.001);
        held("DUTY", DUTY, rise / (rise + fall), 0.001);
        let into = ["R50", "R48", "R46", "R39", "R37", "R35"].map(r);
        held("SUM", SUM, high / into[0] * beside(&[beside(&into), r("R53")]), 0.001);
        assert!(into.iter().all(|r| *r == into[0]));
    }
    for (name, typed, parts, _) in &all { println!("{name}: {typed} for {parts:.6}, {:+.2} %", 100.0 * (typed / parts - 1.0)) }
    for (name, typed, parts, off) in all { assert!((typed / parts - 1.0).abs() < off, "{name}: {typed} for {parts}") }
}

/// What differs between the three toms, from page 9 of the service notes: the article draws the low one only, so nothing else holds the other two.
#[test]
fn the_three_toms_have_the_service_notes_parts() {
    for (name, each) in [
        ("C73", [6.8e-9, 2.7e-9, 2.7e-9]), ("R225", [4.7e3, 6.8e3, 5.6e3]), ("R224", [1.5e3, 2.2e3, 1.5e3]), ("C76", [56e-9, 27e-9, 27e-9]), ("C78", [12e-9, 12e-9, 5.6e-9]), ("C77", [47e-9, 27e-9, 22e-9]),
        ("C72", [39e-9, 33e-9, 33e-9]), ("C74", [47e-9, 33e-9, 27e-9]), ("C75", [18e-9, 15e-9, 10e-9]), ("C81", [47e-9, 39e-9, 33e-9]),
    ] {
        assert_eq!([LOW, MID, HIGH].map(|which| tom_parts(which).part(name).number()), each, "{name}");
    }
    // only the middle one has a second capacitor here, and its contact
    assert_eq!([LOW, MID, HIGH].map(|which| ["C89", "TOM2"].map(|n| tom_parts(which).part(n).value)), [["none", "none"], ["8.2n", "LOW=tom"], ["none", "none"]]);
    // all else is the same in the three
    let differ = |l: &&str| l.split_whitespace().nth(2).is_some_and(|v| v.contains('/'));
    assert_eq!(include_str!("../../../../circuits/drumr80/tom.txt").lines().filter(|l| !l.starts_with('#')).filter(differ).count(), 12);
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

/// The hand clap and the rim shot against the same circuits as `learn/drumr80` calculates them, every transistor and op-amp a part: volts from
/// top to bottom, and milliseconds until 20 or 4 of them swing less than a tenth of the most (`learn/drumr80/claims.json` has 10 and one stroke for the clap). The clap is noise, so both are means over twelve strokes.
#[test]
fn clap_and_rim_shot_are_as_their_circuits_calculate() {
    let sr = 192e3;
    let swing = |x: &[f32]| x.iter().fold(f32::MIN, |a, x| a.max(*x)) - x.iter().fold(f32::MAX, |a, x| a.min(*x));
    let tenth = |x: &[f32], ms: f32| {
        let n = (ms * 1e-3 * sr) as usize;
        let s: Vec<f32> = x.windows(n).step_by(n / 4).map(swing).collect();
        let top = s.iter().fold(0.0f32, |a, x| a.max(*x));
        (s.iter().rposition(|x| *x > 0.1 * top).unwrap() * (n / 4) + n / 2) as f32 / sr * 1e3
    };
    let sound = Sound { level: [Knob::new(1.0); CHANNELS], ..Default::default() };
    let mut kit = Kit::new(sr);
    // plain steps are 4.4 V high and the hardest accents 14.4. The rim shot's 2.28 V is of C117 to C119 as printed; with ours the article's circuit gives 2.21
    for (c, volts, strokes, over, is, long) in [
        (Ch::Clap, 4.4, 12, 20.0, 6.1, 103.0), (Ch::Clap, 14.4, 12, 20.0, 9.2, 121.0), (Ch::Rim, 4.4, 1, 4.0, 2.28, 12.0), (Ch::Rim, 14.4, 1, 4.0, 9.2, 15.0),
    ] {
        let (mut v, mut ms) = (0.0, 0.0);
        for _ in 0..strokes {
            kit.hit(c, volts, &sound);
            let awake = std::array::from_fn(|i| i == c as usize);
            let y: Vec<f32> = (0..(0.3 * sr) as usize).map(|_| kit.next(&sound, &awake)[c as usize]).collect();
            v += swing(&y) / strokes as f32;
            ms += tenth(&y, over) / strokes as f32;
        }
        println!("{c:?} at {volts} V: {v:.2} V for {is}, {ms:.0} ms for {long}");
        assert!(db((v / is) as f64, 1.0).abs() < 1.3 && (ms / long - 1.0).abs() < 0.1, "{c:?} at {volts} V: {v} V for {is}, {ms} ms for {long}");
    }
    assert_eq!(kit.missed(), 0);
}

/// Against one recorded unit (notes/recordings.md): 2422 Hz, 0.87 dB less every millisecond, and shut by a transistor after some 30. With R313 as printed they wouldn't fade at all.
#[test]
fn the_claves_fade_as_in_a_recorded_unit() {
    let sr = 192e3;
    let sound = Sound { level: [Knob::new(1.0); CHANNELS], claves: true, ..Default::default() };
    for volts in [4.4, 14.4] {
        let mut kit = Kit::new(sr);
        kit.hit(Ch::Rim, volts, &sound);
        let awake = std::array::from_fn(|i| i == Ch::Rim as usize);
        let y: Vec<f32> = (0..(0.05 * sr) as usize).map(|_| kit.next(&sound, &awake)[Ch::Rim as usize]).collect();
        let at = |ms: f32| { let i = (ms * 1e-3 * sr) as usize; line(&y[i..i + (2e-3 * sr) as usize], 2422.0, sr as f64) };
        let fades = db(at(4.0), at(18.0)) / 14.0;
        println!("{volts} V: {fades:.3} dB/ms");
        assert!((fades - 0.87).abs() < 0.05, "{fades} dB/ms");
        assert!(db(at(4.0), at(40.0)) > 50.0);
        // upward crossings from 5 to 20 ms
        let part = &y[(5e-3 * sr) as usize..(20e-3 * sr) as usize];
        let up: Vec<f32> = (1..part.len()).filter(|&i| part[i - 1] < 0.0 && part[i] >= 0.0).map(|i| i as f32 - part[i] / (part[i] - part[i - 1])).collect();
        let hertz = (up.len() - 1) as f32 * sr / (up[up.len() - 1] - up[0]);
        println!("{volts} V: {hertz:.0} Hz");
        assert!((hertz / 2422.0 - 1.0).abs() < 0.005, "{hertz} Hz");
    }
}

/// Against one recorded unit with DECAY at 75 and 100 % (notes/recordings.md): 3.0 and 1.64 dB less every tenth of a second. That is what is left of a loss of 57, so it shows the least fault.
#[test]
fn the_bass_drum_rings_on_as_in_a_recorded_unit() {
    let sr = 96e3f32;
    for (decay, is) in [(0.75, 3.0), (1.0, 1.64)] {
        let sound = Sound { level: [Knob::new(1.0); CHANNELS], bass_tone: Knob::reversed(0.5), bass_decay: Knob::new(decay), ..Default::default() };
        let mut kit = Kit::new(sr);
        kit.hit(Ch::Bass, 14.4, &sound);
        let y: Vec<f32> = (0..(1.6 * sr) as usize).map(|_| kit.next(&sound, &std::array::from_fn(|i| i == 0))[0]).collect();
        // two cycles
        let at = |ms: f32| { let i = (ms * 1e-3 * sr) as usize; y[i..i + (0.0404 * sr) as usize].iter().map(|x| (*x as f64).powi(2)).sum::<f64>().sqrt() };
        let falls = db(at(100.0), at(900.0)) / 8.0;
        println!("DECAY {decay}: {falls:.2} dB in 100 ms for {is}");
        assert!((falls / is - 1.0).abs() < 0.12, "DECAY {decay}: {falls} dB in 100 ms for {is}");
    }
}

/// The clap's tail is filled through a diode in a few samples, and to the same height at every rate; and a stroke starts at once though the maracas
/// have had the channel since the last.
#[test]
fn a_clap_is_the_same_at_every_rate_and_after_the_maracas() {
    let awake = std::array::from_fn(|i| i == Ch::Clap as usize);
    for sr in [44.1e3, 88.2e3, 96e3, 192e3, 768e3f32] {
        let mut sound = Sound { level: [Knob::new(1.0); CHANNELS], ..Default::default() };
        for volts in [4.4, 14.4] {
            let mut kit = Kit::new(sr);
            kit.hit(Ch::Clap, volts, &sound);
            for _ in 0..(1.2e-3 * sr) as usize { kit.next(&sound, &awake); }
            let want = volts as f64 - 0.95;
            println!("{sr} Hz, {volts} V: C139 at {:.2} V", kit.clap.tail);
            assert!((kit.clap.tail / want - 1.0).abs() < 0.03, "{sr} Hz: C139 at {} V for {want}", kit.clap.tail);
        }
        for between in [5e-3, 35e-3, 62.5e-3, 83e-3] {
            let mut kit = Kit::new(sr);
            for (maracas, wait) in [(false, between), (true, 0.3), (false, 1.5e-3)] {
                sound.maracas = maracas;
                kit.hit(Ch::Clap, 4.4, &sound);
                for _ in 0..(wait * sr) as usize { kit.next(&sound, &awake); }
            }
            assert!(kit.clap.saw.volts < -13.5, "{sr} Hz: C144 at {} V, 1.5 ms after a stroke that follows the maracas", kit.clap.saw.volts);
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
    for (name, c, other) in [("bass", Ch::Bass, false), ("snare", Ch::Snare, false), ("rim", Ch::Rim, false), ("claves", Ch::Rim, true), ("clap", Ch::Clap, false), ("maracas", Ch::Clap, true),
        ("bell", Ch::Bell, false), ("cymbal", Ch::Cymbal, false), ("open", Ch::OpenHat, false), ("closed", Ch::ClosedHat, false), ("conga", Ch::MidTom, true)] {
        for (how, volts) in [("plain", 4.4), ("accent", 14.4)] {
            let mut kit = Kit::new(sr);
            let sound = Sound { level: [Knob::new(1.0); CHANNELS], bass_tone: Knob::reversed(0.5), bass_decay: half, snare_tone: half, snappy: half, cymbal_tone: half, cymbal_decay: half, open_decay: half, claves: other, maracas: other, conga: [other; 3], tuning: [half; 3], ..Default::default() };
            kit.hit(c, volts, &sound);
            let awake = std::array::from_fn(|i| i == c as usize);
            let start = std::time::Instant::now();
            let y: Vec<u8> = (0..(0.8 * sr) as usize).flat_map(|_| kit.next(&sound, &awake)[c as usize].to_le_bytes()).collect();
            println!("{name} {how}: {:.2} % of a core", start.elapsed().as_secs_f64() / 0.8 * 100.0);
            std::fs::write(format!("{folder}/{name}_{how}.f32"), y).unwrap();
        }
    }
}
