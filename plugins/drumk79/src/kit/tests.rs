//! The drums against the calculation of the drawn circuits (scripts/drumk79_circuits.py), by the measures of notes/drumk79.md. The spectrum over time takes
//! the script drumk79_compare.py; here are level, times and pitch, and what one stroke by itself doesn't show.

use super::*;
use std::f64::consts::TAU;

/// What the mixer sends out, after its capacitor. `strokes`: when, in seconds, and which.
fn play(sr: f32, secs: f32, sound: &Sound, strokes: &[(f32, Drum)]) -> [Vec<f32>; DRUMS] {
    let mut kit = Kit::new(sr);
    let mut awake = [false; DRUMS];
    for (_, d) in strokes { awake[*d as usize] = true }
    let k = 1.0 / (0.5 + mixer_seconds(&sound.balance) * sr);
    let (mut z, mut out) = ([0.0; DRUMS], std::array::from_fn(|_| Vec::new()));
    for i in 0..(secs * sr) as usize {
        for (at, d) in strokes { if (at * sr) as usize == i { kit.hit(*d, 0.06, sound) } }
        let y = kit.next(sound, &awake);
        for d in 0..DRUMS {
            z[d] += (y[d] - z[d]) * k;
            // the mixer's amplifier turns it over
            out[d].push(z[d] - y[d]);
        }
    }
    out
}
/// `n` strokes of one drum, 0.7 s apart.
fn strokes(d: Drum, sound: &Sound, sr: f32, n: usize) -> Vec<Vec<f32>> {
    let all: Vec<_> = (0..n).map(|i| (0.7 * i as f32, d)).collect();
    play(sr, 0.7 * n as f32, sound, &all)[d as usize].chunks((0.7 * sr) as usize).take(n).map(|x| x.to_vec()).collect()
}
/// Without what is below 90 Hz.
fn high(x: &[f32], sr: f32) -> Vec<f32> { above(x, 90.0, sr) }
/// Without what is below a frequency, 24 dB an octave.
fn above(x: &[f32], hz: f64, sr: f32) -> Vec<f32> {
    let mut y = x.to_vec();
    for q in [0.5412, 1.3066f64] {
        let w = TAU * hz / sr as f64;
        let (a, c) = (w.sin() / (2.0 * q), w.cos());
        let (b, a1, a2) = ((1.0 + c) / 2.0 / (1.0 + a), -2.0 * c / (1.0 + a), (1.0 - a) / (1.0 + a));
        let (mut s, mut t) = (0.0, 0.0);
        for y in &mut y {
            let x = *y as f64;
            let o = b * x + s;
            s = -2.0 * b * x - a1 * o + t;
            t = b * x - a2 * o;
            *y = o as f32;
        }
    }
    y
}
/// The mean power in 5 ms from every half millisecond on, over all the strokes.
fn power(rows: &[Vec<f32>], sr: f32) -> Vec<f64> {
    let (n, step) = ((0.005 * sr) as usize, (0.0005 * sr) as usize);
    let of = |i: usize| rows.iter().map(|x| x[i * step..i * step + n].iter().map(|x| (x * x) as f64).sum::<f64>()).sum::<f64>() / (n * rows.len()) as f64;
    (0..rows[0].len() / step - 10).map(of).collect()
}
fn loudest(rows: &[Vec<f32>], sr: f32) -> f32 {
    power(rows, sr).into_iter().fold(0.0, f64::max).sqrt() as f32
}
/// Milliseconds until that was last 10, 20, 30 and 40 dB below its highest.
fn falls(rows: &[Vec<f32>], sr: f32) -> [f32; 4] {
    let e = power(rows, sr);
    let top = e.iter().fold(0.0f64, |a, b| a.max(*b));
    [1e-1, 1e-2, 1e-3, 1e-4].map(|d| e.iter().rposition(|e| *e > d * top).unwrap() as f32 * 0.5 + 2.5)
}
fn peak(rows: &[Vec<f32>]) -> f32 { rows.iter().map(|x| x.iter().fold(0.0f32, |a, x| a.max(x.abs()))).sum::<f32>() / rows.len() as f32 }
/// Pitch around a moment, from the times it crosses nought.
fn pitch(x: &[f32], at: f32, cycles: usize, sr: f32) -> f32 {
    let from = (at * sr) as usize;
    let cross: Vec<f32> = (0..from).rev().chain(from..x.len() - 1).filter(|i| x[*i] < 0.0 && x[i + 1] >= 0.0).map(|i| i as f32 + x[i] / (x[i] - x[i + 1])).collect();
    let mut near = cross;
    near.sort_by(|a, b| (a - from as f32).abs().total_cmp(&(b - from as f32).abs()));
    near.truncate(cycles + 1);
    near.sort_by(f32::total_cmp);
    cycles as f32 * sr / (near[cycles] - near[0])
}
fn db(a: f32, b: f32) -> f32 { 20.0 * (a / b).log10() }

/// Volts over the loudest 5 ms and the four times, as calculated: from the drawing, but for the congas, the hi-hats and the cymbal with the values that are
/// set to the recording. A time may be a tenth or 5 ms off. What the note says it misses is let through here, and the congas'
/// second time, which this filter puts later than the note's: 199 ms for 188.
#[test]
fn level_and_times_are_the_drawn_circuits() {
    let cases: [(&str, Drum, bool, usize, f32, [f32; 4], [f32; 4]); 12] = [
        ("bass drum", Drum::Bass, false, 1, 2.330, [60.0, 112.0, 164.0, 216.0], [0.0; 4]),
        ("snare drum", Drum::Snare, false, 16, 1.558, [38.0, 78.0, 102.0, 120.0], [0.0; 4]),
        ("low tom", Drum::Low, false, 1, 1.811, [74.0, 148.0, 224.0, 303.0], [0.0; 4]),
        ("high tom", Drum::High, false, 1, 1.080, [54.0, 110.0, 168.0, 226.0], [0.0; 4]),
        ("low conga", Drum::Low, true, 16, 1.875, [76.0, 176.0, 313.0, 400.0], [12.0, 25.0, 0.0, 0.0]),
        ("high conga", Drum::High, true, 16, 1.151, [92.0, 240.0, 350.0, 424.0], [15.0, 30.0, 0.0, 0.0]),
        ("rim shot", Drum::Rim, false, 1, 0.957, [8.0, 13.0, 16.0, 20.0], [0.0; 4]),
        ("claves", Drum::Claves, false, 1, 2.582, [9.0, 11.0, 13.0, 20.0], [0.0; 4]),
        ("cow bell", Drum::Bell, false, 16, 0.325, [50.0, 96.0, 126.0, 142.0], [0.0, 0.0, 0.0, 18.0]),
        ("closed hi-hat", Drum::Closed, false, 16, 1.070, [30.0, 64.0, 84.0, 95.0], [0.0, 0.0, 0.0, 15.0]),
        ("open hi-hat", Drum::Open, false, 16, 0.956, [185.0, 234.0, 260.0, 275.0], [0.0; 4]),
        ("cymbal", Drum::Cymbal, false, 16, 1.396, [60.0, 180.0, 283.0, 499.0], [30.0, 25.0, 0.0, 70.0]),
    ];
    let mut wrong = 0;
    for (name, d, conga, n, volts, drawn, known) in cases {
        let rows = strokes(d, &Sound { conga: [conga; 2], ..Default::default() }, 96000.0, n);
        let rows: Vec<_> = if d == Drum::Bass { rows } else { rows.iter().map(|x| high(x, 96000.0)).collect() };
        let level = db(loudest(&rows, 96000.0), volts);
        let ours = falls(&rows, 96000.0);
        let off = (0..4).any(|i| (ours[i] - drawn[i]).abs() > known[i].max(5.0).max(0.1 * drawn[i]));
        println!("{name}: {level:+.1} dB, {ours:.0?} for {drawn:.0?}{}", if off { "  <--" } else { "" });
        wrong += (off || level.abs() > 2.0) as usize;
    }
    assert_eq!(wrong, 0);
}

/// Lines of the open hi-hat from 20 to 120 ms, in dB against that at 10.3 kHz, as ngspice has them. Steps that are too long for its amplifier take the treble off, and neither
/// level nor times show it.
#[test]
fn the_hi_hats_treble_is_the_circuits() {
    for sr in [88200.0, 96000.0, 192000.0] {
        let rows = strokes(Drum::Open, &Sound::default(), sr, 16);
        let loud = |hz: f64| 10.0 * rows.iter().map(|x| line(&x[(0.021 * sr) as usize..(0.121 * sr) as usize], hz, sr as f64).powi(2)).sum::<f64>().log10();
        for (hz, drawn) in [(12960.0, 3.0), (15835.0, -1.6), (18715.0, -13.9)] {
            let ours = loud(hz) - loud(10270.0);
            println!("{hz} Hz at {sr}: {ours:+.1} dB for {drawn:+.1}");
            assert!((ours - drawn).abs() < 1.5);
        }
    }
}

#[test]
fn pitches_are_the_drawn_circuits() {
    let cases: [(Drum, usize, &[(f32, f32)]); 4] = [
        (Drum::Bass, 1, &[(0.05, 57.9), (0.1, 57.9)]),
        (Drum::Low, 2, &[(0.05, 145.5), (0.1, 142.7), (0.2, 135.4)]),
        (Drum::High, 2, &[(0.05, 195.3), (0.1, 191.6), (0.2, 188.0)]),
        (Drum::Claves, 2, &[(0.005, 2275.0)]),
    ];
    for (d, cycles, at) in cases {
        let x = &strokes(d, &Sound::default(), 96000.0, 1)[0];
        for (t, hz) in at {
            let ours = pitch(x, *t, cycles, 96000.0);
            println!("{d:?} at {t} s: {ours:.1} for {hz}");
            assert!((ours / hz - 1.0).abs() < 0.01);
        }
    }
}

/// Struck again 130 ms later, while it still rings: the highest and the lowest point of the second stroke, as calculated.
#[test]
fn a_second_stroke_adds_to_what_still_rings() {
    for (d, lowest, highest) in [(Drum::Bass, -2.906, 3.185), (Drum::Low, -3.471, 2.536)] {
        let x = &play(96000.0, 0.2, &Sound::default(), &[(0.0, d), (0.13, d)])[d as usize][12480..14400];
        let (lo, hi) = x.iter().fold((0.0f32, 0.0f32), |a, x| (a.0.min(*x), a.1.max(*x)));
        println!("{d:?}: {lo:.3} to {hi:.3} V for {lowest} to {highest}");
        assert!(db(lo, lowest).abs() < 1.0 && db(hi, highest).abs() < 1.0);
    }
}

/// Keys can come sooner than the original's steps do, while the line of the last stroke is still down.
#[test]
fn a_roll_strikes_every_time() {
    for d in Drum::ALL {
        for gap in [0.02, 0.03, 0.0536, 0.06, 0.09] {
            let sound = Sound { conga: [true; 2], ..Default::default() };
            let all: Vec<_> = (0..20).map(|i| (gap * i as f32, d)).collect();
            let x = &play(96000.0, gap * 20.0, &sound, &all)[d as usize];
            // a stroke meets what still rings, with it or against it
            let each: Vec<f32> = x.chunks((gap * 96000.0) as usize).take(20).map(|x| x.iter().fold(0.0f32, |a, x| a.max(x.abs()))).collect();
            let least = each[1..].iter().fold(f32::MAX, |a, x| a.min(*x)) / each[0];
            println!("{d:?} every {gap} s: at least {least:.2} of the first");
            assert!(least > 0.4, "{d:?} {gap}: {each:.2?}");
        }
    }
}

#[test]
fn the_closed_hi_hat_stops_the_open_one() {
    let after = |strokes: &[(f32, Drum)]| {
        let x = &play(96000.0, 0.2, &Sound::default(), strokes)[Drum::Open as usize];
        (x[7200..9600].iter().map(|x| x * x).sum::<f32>() / 2400.0).sqrt()
    };
    let (rings, stopped) = (after(&[(0.0, Drum::Open)]), after(&[(0.0, Drum::Open), (0.06, Drum::Closed)]));
    println!("{rings} V, stopped {stopped} V");
    assert!(stopped < rings / 100.0);
}

/// All drums meet at one node before the mixer's capacitor, so a knob that is turned down ties it to ground for the others' bass.
#[test]
fn a_balance_knob_changes_the_others() {
    let low = |balance: [f32; GROUPS]| peak(&strokes(Drum::Bass, &Sound { balance, ..Default::default() }, 96000.0, 1));
    let (full, alone, off) = (low([1.0; 6]), low([1.0, 0.0, 0.0, 0.0, 0.0, 0.0]), low([0.0, 1.0, 1.0, 1.0, 1.0, 1.0]));
    println!("{full} V, with the others down {alone} V, by itself down {off} V");
    assert!(db(alone, full).abs() > 0.05 && db(alone, full).abs() < 3.0 && off < full / 500.0);
}

#[test]
fn it_sounds_the_same_at_every_rate() {
    for d in Drum::ALL {
        let n = if [Drum::Bass, Drum::Low, Drum::High, Drum::Rim, Drum::Claves].contains(&d) { 1 } else { 12 };
        let of = |sr: f32| {
            let rows: Vec<_> = strokes(d, &Sound::default(), sr, n);
            let rms = (rows.iter().flatten().map(|x| (x * x) as f64).sum::<f64>() / (n as f64 * sr as f64)).sqrt() as f32;
            (rms, falls(&rows, sr))
        };
        // twice the host's
        let (a, b, c) = (of(88200.0), of(96000.0), of(192000.0));
        println!("{d:?}: {:+.2} dB and {:+.2} dB; {:.0?} {:.0?} {:.0?}", db(a.0, b.0), db(c.0, b.0), a.1, b.1, c.1);
        // the snare's and the hi-hats' share above 20 kHz is another one at each
        assert!(db(a.0, b.0).abs() < 0.8 && db(c.0, b.0).abs() < 0.8, "{d:?}");
    }
}

#[test]
fn tune_and_decay_do_what_they_say() {
    let with = |d: Drum, tune: f32, decay: f32| {
        let mut s = Sound::default();
        (s.tune[d as usize], s.decay[d as usize]) = (tune, decay);
        strokes(d, &s, 96000.0, 1).remove(0)
    };
    for d in [Drum::Bass, Drum::Low, Drum::High] {
        let cycles = |x: &[f32]| pitch(x, 0.06, 2, 96000.0);
        let (down, here, up) = (cycles(&with(d, 0.25, 0.5)), cycles(&with(d, 0.5, 0.5)), cycles(&with(d, 0.75, 0.5)));
        println!("{d:?}: {down:.1} {here:.1} {up:.1} Hz");
        assert!((down / here - 0.707).abs() < 0.03 && (up / here - 1.414).abs() < 0.05);
    }
    for d in Drum::ALL {
        let mut s = Sound::default();
        // 20 dB down; the last of these is past the next stroke for the open hi-hat
        let ms = [0.0, 0.25, 0.5, 0.75, 1.0].map(|decay| {
            s.decay[d as usize] = decay;
            falls(&[play(96000.0, 2.0, &s, &[(0.0, d)])[d as usize].clone()], 96000.0)[1]
        });
        println!("{d:?}: {ms:.0?} ms");
        assert!(ms.is_sorted_by(|a, b| a < b), "{d:?}");
    }
}

/// How strong one frequency is, through a window whose sides are 92 dB down from four cycles of its length on.
fn line(x: &[f32], hz: f64, sr: f64) -> f64 {
    let n = x.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, x) in x.iter().enumerate() {
        let (a, t) = (TAU * i as f64 / n, TAU * hz * i as f64 / sr);
        let w = (0.35875 - 0.48829 * a.cos() + 0.14128 * (2.0 * a).cos() - 0.01168 * (3.0 * a).cos()) * *x as f64;
        (re, im) = (re + w * t.cos(), im + w * t.sin());
    }
    (re * re + im * im).sqrt() / n
}
/// What was not good enough by ear with the drawn values, and is set to the recorded unit: the slap of its low conga is nearly as strong one way as the
/// other (skew -0.19 and -0.18 in the two stretches), and its strongest lines in the open hi-hat are these. Level and times alone don't show either.
#[test]
fn the_congas_slap_is_the_recorded_ones() {
    let turned = |mut x: Vec<f32>| { x.reverse(); x };
    // 300 Hz to 2 kHz, once each way, so that no part of it comes later than another
    let slap = |x: &[f32]| (0..2).fold(x.to_vec(), |x, _| {
        let mut x = above(&x, 300.0, 96000.0);
        for _ in 0..2 { let mut z = 0.0; for x in &mut x { z += (*x - z) * 0.12; *x = z } }
        turned(x)
    });
    let rows: Vec<_> = strokes(Drum::Low, &Sound { conga: [true; 2], ..Default::default() }, 96000.0, 32).iter().map(|x| slap(x)).collect();
    let mean = |ms: std::ops::Range<usize>, n: i32| {
        let all = rows.iter().flat_map(|x| &x[ms.start * 96..ms.end * 96]);
        all.map(|x| (*x as f64).powi(n)).sum::<f64>() / (rows.len() * ms.len() * 96) as f64
    };
    for ms in [10..60, 60..130] {
        let skew = mean(ms.clone(), 3) / mean(ms.clone(), 2).powf(1.5);
        println!("{ms:?} ms: skew {skew:.2}");
        assert!((-0.3..-0.05).contains(&skew));
    }
    let fade = 10.0 * (mean(60..130, 2) / mean(10..60, 2)).log10();
    println!("fades by {fade:.2} dB");
    assert!((fade + 2.6).abs() < 0.2);
}
#[test]
fn the_ring_has_the_recorded_pitches() {
    let x = &strokes(Drum::Open, &Sound::default(), 96000.0, 1)[0][960..15360];
    let all: Vec<_> = (0..4000).map(|i| 8000.0 + 2.0 * i as f64).map(|hz| (hz, line(x, hz, 96000.0))).collect();
    let mut tops: Vec<_> = all.windows(3).filter(|w| w[1].1 > w[0].1 && w[1].1 > w[2].1).map(|w| w[1]).collect();
    tops.sort_by(|a, b| b.1.total_cmp(&a.1));
    for hz in [8716.0, 8949.0, 9279.0, 10272.0, 12958.0, 15834.0] {
        let near = tops[..8].iter().map(|t| t.0).min_by(|a, b| (a - hz).abs().total_cmp(&(b - hz).abs())).unwrap();
        println!("{near} Hz for {hz}");
        assert!((near / hz - 1.0).abs() < 2e-3);
    }
}
#[test]
fn nothing_lasts_longer_than_a_silent_drum_is_given() {
    use crate::voice::{LONGEST_S, QUIET};
    for d in Drum::ALL {
        let sound = Sound { decay: [1.0; DRUMS], conga: [true; 2], ..Default::default() };
        let x = &play(96000.0, LONGEST_S + 1.0, &sound, &[(0.0, d)])[d as usize];
        let ends = x.iter().rposition(|x| x.abs() > QUIET).unwrap() as f32 / 96000.0;
        println!("{d:?} {ends:.2} s");
        assert!(ends < LONGEST_S, "{d:?}");
    }
}

/// The metal ones have a line every few Hz, so they are held against themselves at eight times the rate, a third of an octave at a time.
#[test]
fn metal_is_as_it_is_at_a_far_higher_rate() {
    for d in [Drum::Bell, Drum::Cymbal, Drum::Open, Drum::Closed] {
        let bands = |sr: f32| {
            let mut s = Sound::default();
            s.decay[d as usize] = 0.75;
            let x = &strokes(d, &s, sr, 1)[0][(0.01 * sr) as usize..(0.16 * sr) as usize];
            (0..16).map(|b| {
                let mid = 500.0 * 2f64.powf(b as f64 / 3.0);
                (0..40).map(|i| line(x, mid * 2f64.powf((i as f64 / 40.0 - 0.5) / 3.0), sr as f64).powi(2)).sum::<f64>().sqrt()
            }).collect::<Vec<_>>()
        };
        let (here, there) = (bands(96000.0), bands(768000.0));
        let top = there.iter().fold(0.0f64, |a, b| a.max(*b));
        let off: Vec<_> = here.iter().zip(&there).map(|(a, b)| (20.0 * (b / top).log10(), 20.0 * (a / b).log10())).collect();
        println!("{d:?}: {}", off.iter().map(|(l, d)| format!("{l:.0}{d:+.1}")).collect::<Vec<_>>().join(" "));
        assert!(off.iter().all(|(l, d)| *l < -30.0 || d.abs() < 3.0), "{d:?}");
    }
}

/// Between the cow bell's lines: what the highest pitches fold back to, as far as it is more than at eight times the rate. The others' lines are too
/// close together for this.
#[test]
fn the_cow_bell_folds_back_little() {
    let scan = |sr: f32| -> Vec<f64> {
        let mut s = Sound::default();
        s.decay[Drum::Bell as usize] = 0.9;
        let x = &strokes(Drum::Bell, &s, sr, 1)[0][(0.02 * sr) as usize..(0.32 * sr) as usize];
        (0..790).map(|n| line(x, 210.0 + 20.0 * n as f64, sr as f64)).collect()
    };
    let (here, there) = (scan(96000.0), scan(768000.0));
    let top = there.iter().fold(0.0f64, |a, b| a.max(*b));
    let (at, worst) = here.iter().zip(&there).map(|(a, b)| a - 1.26 * b).enumerate().fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    println!("{:.1} dB at {} Hz", 20.0 * (worst / top).log10(), 210 + 20 * at);
    assert!(worst < 3e-3 * top);
}

/// The snare drum and a conga are solved sample by sample. Struck at the original's pace, by fast keys and far faster than any, at the ends of their knobs,
/// no sample is left unsolved; and a microvolt more of noise, once, is forgotten, so that none hangs on chance.
#[test]
fn every_sample_is_solved_and_none_by_chance() {
    for sr in [88200.0f32, 96000.0, 192000.0] {
        for (tune, decay) in [(0.5, 0.5), (0.0, 1.0), (1.0, 0.0)] {
            for gap in [0.11f32, 0.02, 0.003] {
                let run = |nudge: f32| {
                    let (mut noise, mut snare, mut tom) = (Hiss::new(sr), Snare::new(sr), Tom::new(true, sr));
                    let x: Vec<_> = (0..(0.5 * sr) as usize).map(|i| {
                        if i % (gap * sr) as usize == 0 {
                            snare.wires.hit(0.06, sr);
                            tom.hit(true, 0.06, sr);
                        }
                        let (white, low) = noise.next();
                        let more = if i == (0.22 * sr) as usize { nudge } else { 0.0 };
                        [snare.next(white + more, tune, decay, sr), tom.next(low + more, tune, decay, sr)]
                    }).collect();
                    assert_eq!((snare.wires.net.missed, tom.slap.net.missed), (0, 0), "{sr} {tune} {decay} {gap}");
                    x
                };
                let (a, b) = (run(0.0), run(1e-6));
                let late = (0.3 * sr) as usize;
                let apart = a[late..].iter().flatten().zip(b[late..].iter().flatten()).fold(0.0f32, |z, (a, b)| z.max((a - b).abs()));
                assert!(apart < 1e-4, "{sr} {tune} {decay} {gap}: {apart} V");
            }
        }
    }
}

/// A tom's stroke soon after a conga's, or the other way round, finds the line as far back up as one after its own kind does.
#[test]
fn a_conga_after_a_tom_finds_the_line_where_it_is() {
    let sr = 96000.0;
    let again = |first: bool, then: bool| {
        let mut tom = Tom::new(false, sr);
        tom.hit(first, 0.06, sr);
        for _ in 0..960 { tom.next(0.0, 0.5, 0.5, sr); }
        tom.hit(then, 0.06, sr);
        (0..20).map(|_| if then { tom.slap.next(0.0)[1] } else { tom.strike.next(0.0).1 }).fold(0.0f32, |a, x| a.min(x))
    };
    for then in [false, true] {
        let (same, other) = (again(then, then), again(!then, then));
        println!("{same} V, {other} V");
        assert!(db(other, same).abs() < 1.0);
    }
}

/// The line has 300 ohms, and a conga's slap hangs on it as well as its filter: together they pull it down more slowly than a tom does by itself.
#[test]
fn the_slap_softens_the_stroke() {
    let sr = 200000.0;
    let first = |conga: bool| {
        let mut tom = Tom::new(true, sr);
        tom.hit(conga, 0.06, sr);
        if conga { tom.slap.next(0.0)[0] } else { tom.strike.next(0.0).0 }
    };
    let (tom, conga) = (first(false), first(true));
    println!("{tom} V, {conga} V");
    // calculated: -2.4 V after 5 us
    assert!((conga + 2.4).abs() < 0.15 && tom < -4.0);
}

/// Behind a diode and a hundred ohms or so, a capacitor that fills within a step could take too much (F-746). These hold what they do in steps of a sixth of a
/// microsecond: the snare drum's, whose own volts are to be had, and the one of the congas' slap, by the noise that it lets through.
#[test]
fn a_strike_fills_its_capacitors_as_far_as_it_should() {
    let snare = |sr: f32| {
        let mut w = Wires::new(sr);
        w.hit(0.06, sr);
        (0..(0.02 * sr) as usize).map(|_| { w.net.input(0, 0, w.line.next() as f64); w.net.process(); w.net.output(2)[0] }).fold(0.0, f64::min)
    };
    let slap = |sr: f32| {
        let mut s = Tom::new(false, sr).slap;
        s.hit(0.06, sr);
        // the noise stands still, and what the transistor lets through is the amplifier's output while its capacitor still follows
        (0..(0.002 * sr) as usize).map(|_| s.next(0.05)[2]).last().unwrap() as f64
    };
    let exact = [snare(6.144e6), slap(6.144e6)];
    for sr in [88200.0, 96000.0, 192000.0] {
        let ours = [snare(sr), slap(sr)];
        println!("{sr}: {ours:.4?} V for {exact:.4?}");
        for (a, b) in ours.iter().zip(exact) { assert!((a / b - 1.0).abs() < 0.005) }
    }
}

/// The snare drum's circuit and the congas': the code of one conga is the other's, whose resistors are others.
#[test]
fn the_code_is_that_of_the_circuits() {
    use synth_dsp::bench::{code_is_current, code_is_current_for};
    code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/wires_code.rs"), "kit.rs", |rate| Wires::new(rate as f32).net);
    code_is_current_for(concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/slap_code.rs"), "kit.rs", [false, true].map(|high| move |rate| Tom::new(high, rate as f32).slap.net));
}
