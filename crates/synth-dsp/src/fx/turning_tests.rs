use super::super::tests::{corner, db, run, set, sine, sounds};
use super::*;
use std::f32::consts::TAU;

const SR: f32 = 48_000.0;
fn slot() -> Slot { Slot::new(&INFO, SR) }
/// How loud a tone is in `y`, as an amplitude.
fn part(y: &[f32], hz: f32) -> f32 {
    let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| {
        let (s, c) = (std::f64::consts::TAU * (hz as f64 * i as f64 / SR as f64).fract()).sin_cos();
        (a + *y as f64 * s, b + *y as f64 * c)
    });
    (2.0 * a.hypot(b) / y.len() as f64) as f32
}

/// Pink noise and a chord 18 dB below full scale keep their loudness at any drive. Softer ones get louder with it, and louder ones softer.
#[test]
fn the_drive_keeps_the_loudness() {
    for (which, x) in sounds(6.0).iter().enumerate() {
        for (dbfs, speed, least, most) in [(-18.0, 2.0, -1.0, 1.2), (-18.0, 1.0, -1.3, 2.7), (-12.0, 2.0, -4.0, 0.3), (-24.0, 2.0, -1.0, 3.7)] {
            let to = 10f32.powf((dbfs - db(x)) / 20.0);
            let x: Vec<f32> = x.iter().map(|v| v * to).collect();
            let rises: Vec<f32> = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].into_iter().flat_map(|drive| {
                let y = run(&mut slot(), true, &set(&INFO, &[("drive", drive), ("speed", speed)]), &x);
                [0, 1].map(|i| db(&y[i][SR as usize..]) - db(&x[SR as usize..]))
            }).collect();
            let [low, high] = [f32::min as fn(f32, f32) -> f32, f32::max].map(|f| rises.iter().copied().reduce(f).unwrap());
            println!("sound {which} at {dbfs} dB, speed {speed}: {low:.1} to {high:.1} dB over the drive");
            assert!(low > least && high < most, "sound {which} at {dbfs}, speed {speed}: {low} to {high}");
        }
    }
}
/// What the manual says of sounds that are much softer or louder than that, by their peaks.
#[test]
fn a_soft_sound_gets_louder_and_a_loud_one_softer() {
    let tones = [110.0, 250.0, 440.0, 1000.0].map(|hz| sine(hz, 3.0));
    for (peak, speed) in [(0.01, 2.0), (0.01, 1.0), (0.5, 2.0), (0.5, 1.0)] {
        let changes: Vec<[f32; 2]> = sounds(3.0).iter().chain(&tones).map(|x| {
            let to = peak / x.iter().fold(0f32, |m, v| m.max(v.abs()));
            let x: Vec<f32> = x.iter().map(|v| v * to).collect();
            let at = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|drive| db(&run(&mut slot(), true, &set(&INFO, &[("drive", drive), ("speed", speed)]), &x)[0][SR as usize..]));
            [f32::min as fn(f32, f32) -> f32, f32::max].map(|f| at.iter().map(|v| v - at[0]).reduce(f).unwrap())
        }).collect();
        println!("peak {peak}, speed {speed}: noise, chord and four tones change by {changes:.1?} dB over the drive, against DRIVE 0");
        let [least, most] = if peak < 0.1 { [-0.1, 4.0] } else { [-6.1, 2.2] };
        assert!(changes.iter().all(|c| c[0] > least && c[1] < most), "peak {peak}, speed {speed}: {changes:?}");
    }
}
/// A tone as loud as a guitar's or a synth's, with what stands still: clean at the bottom of the drive, and growling at its top.
#[test]
fn it_goes_from_clean_to_a_growl() {
    let dirt = |drive: f32, peak: f32| {
        let x: Vec<f32> = sine(250.0, 2.0).iter().map(|x| peak * x).collect();
        let y = &run(&mut slot(), true, &set(&INFO, &[("drive", drive), ("speed", 1.0)]), &x)[0][SR as usize..];
        20.0 * (part(y, 750.0) / part(y, 250.0)).log10()
    };
    for peak in [0.1, 0.25, 0.5, 1.0] { println!("peak {peak}: third harmonic {:.0?} dB at drives of 0, 0.25, 0.5, 0.75 and 1", [0.0, 0.25, 0.5, 0.75, 1.0].map(|d| dirt(d, peak))) }
    assert!(dirt(0.0, 0.25) < -48.0 && dirt(0.0, 0.5) < -38.0 && dirt(0.4, 0.25) < -28.0);
    assert!(dirt(1.0, 0.25) > -13.0 && dirt(1.0, 0.5) > -9.0);
}
/// Nothing of what turns depends on whether anything sounds: 1.5 s after FAST it is as fast, and points to the same place, with a sound, in silence, and switched off.
#[test]
fn it_turns_without_a_sound_and_switched_off() {
    let (slow, fast) = (set(&INFO, &[]), set(&INFO, &[("speed", 2.0)]));
    let noise: Vec<f32> = sounds(1.5)[0].clone();
    let end = |sounding: bool, off: bool| {
        let mut c = Cabinet::new(SR);
        let mut first = vec![0.0; 32];
        c.run(&slow, &mut first.clone(), &mut first);
        c.switch(&fast);
        for x in noise.chunks(32) {
            let (mut l, mut r) = (x.to_vec(), x.to_vec());
            if off { c.pass(&fast, x, x) } else if sounding { c.run(&fast, &mut l, &mut r) } else { c.rest(&fast, x.len()) }
        }
        (c.rotors.speeds(), c.points())
    };
    let want = end(true, false);
    println!("{want:?}, in silence {:?}, off {:?}", end(false, false), end(false, true));
    assert!(want.0[0] > 5.5 && (1.0..1.6).contains(&want.0[1]), "the horn is nearly there, and the drum isn't: {want:?}");
    for other in [end(false, false), end(false, true)] {
        for i in 0..2 {
            assert!((other.0[i] - want.0[i]).abs() < 0.02, "{other:?}");
            let apart = (other.1[i] - want.1[i]).rem_euclid(1.0);
            assert!(apart.min(1.0 - apart) < 0.02, "{other:?}");
        }
    }
}
/// The same through the `Slot` that a plug-in and a pedalboard hold it in.
#[test]
fn a_slot_lets_it_turn() {
    for on in [true, false] {
        let mut s = slot();
        run(&mut s, true, &set(&INFO, &[("speed", 2.0)]), &sine(100.0, 0.5));
        run(&mut s, on, &set(&INFO, &[("speed", 2.0)]), &vec![0.0; 3 * SR as usize]);
        assert!(!s.sounding());
        let before = s.points();
        run(&mut s, on, &set(&INFO, &[("speed", 2.0)]), &[0.0; 1600]);
        let turned = [(s.points()[0] - before[0]).rem_euclid(1.0), (before[1] - s.points()[1]).rem_euclid(1.0)];
        println!("on {on}: {turned:?} of a turn in 33 ms");
        assert!((turned[0] - 0.222).abs() < 0.005 && (turned[1] - 0.219).abs() < 0.005);
    }
}
/// From a new start it turns at the speed that it is set to, and doesn't run up to it.
#[test]
fn a_bounce_begins_at_its_speed() {
    for (speed, want) in [(0.0, [0.8, 0.667]), (1.0, [0.0, 0.0]), (2.0, [6.667, 6.583])] {
        let mut c = Cabinet::new(SR);
        for _ in 0..2 {
            let mut x = [0.0; 32];
            c.run(&set(&INFO, &[("speed", speed)]), &mut x.clone(), &mut x);
            let is = c.rotors.speeds();
            assert!((0..2).all(|i| (is[i] - want[i]).abs() < 0.01), "{speed}: {is:?}");
            c.run(&set(&INFO, &[("speed", 2.0 - speed)]), &mut [0.0; 32], &mut [0.0; 32]);
            c.renew();
        }
    }
}
/// The balance takes one of the two away at either end, and leaves both as they are in its middle.
#[test]
fn the_balance_is_between_horn_and_drum() {
    let level = |hz: f32, balance: f32| db(&run(&mut slot(), true, &set(&INFO, &[("balance", balance), ("drive", 0.0), ("speed", 1.0)]), &sine(hz, 1.0).iter().map(|x| 0.1 * x).collect::<Vec<_>>())[0][24_000..]);
    for hz in [100.0, 3000.0] { println!("{hz} Hz: {:.1?} dB", [0.0, 0.25, 0.5, 0.75, 1.0].map(|b| level(hz, b))) }
    assert!(level(100.0, 1.0) < level(100.0, 0.5) - 30.0 && (level(100.0, 0.0) - level(100.0, 0.5)).abs() < 0.1);
    assert!(level(3000.0, 0.0) < level(3000.0, 0.5) - 20.0 && (level(3000.0, 1.0) - level(3000.0, 0.5)).abs() < 0.5);
    assert!((level(3000.0, 0.25) - level(3000.0, 0.5) + 6.0).abs() < 0.6);
}
/// One amplifier: a sound on one side is heard from both, half as loud, and what is turned over on the other side is gone.
#[test]
fn both_sides_go_in_as_one() {
    let v = set(&INFO, &[("drive", 0.0)]);
    let x: Vec<f32> = sounds(1.0)[0].clone();
    let play = |left: f32, right: f32| { let (mut l, mut r): (Vec<_>, Vec<_>) = x.iter().map(|x| (x * left, x * right)).unzip(); slot().process(true, &v, &mut l, &mut r); [l, r] };
    assert!(play(1.0, 0.0) == play(0.0, 1.0) && play(1.0, 1.0) != play(1.0, 0.0));
    assert!(play(1.0, -1.0).iter().flatten().all(|y| y.abs() < 1e-6));
}
#[test]
fn it_sounds_the_same_at_any_rate() {
    let level = |sr: f32, hz: f32| {
        let n = sr as usize;
        let mut l: Vec<f32> = (0..2 * n).map(|i| 0.1 * (TAU * (hz * i as f32 / sr).fract()).sin()).collect();
        let mut r = l.clone();
        Slot::new(&INFO, sr).process(true, &set(&INFO, &[("speed", 1.0)]), &mut l, &mut r);
        db(&l[n..])
    };
    for hz in [100.0, 500.0, 2000.0] {
        let want = level(SR, hz);
        for sr in [32_000.0, 44_100.0, 88_200.0, 96_000.0, 192_000.0, 384_000.0] {
            let is = level(sr, hz);
            println!("{hz} Hz at {sr}: {:.2} dB from 48 kHz", is - want);
            assert!((is - want).abs() < 0.3, "{hz} Hz at {sr}");
        }
    }
}
/// Loud noise with every knob jumping, at the lowest rate and at the usual one: every sample is solved, and it comes back to silence within the tail that the host is told.
#[test]
fn it_survives_anything_and_comes_to_rest() {
    for sr in [8_000.0, SR] {
        let (mut c, mut noise) = (Cabinet::new(sr), crate::Noise::new(5));
        let mut peak = 0.0f32;
        for k in 0..600 {
            let v: Vec<f32> = INFO.knobs.iter().map(|k| k.min + (k.max - k.min) * (0.5 + 0.5 * noise.next())).collect();
            let (mut l, mut r): (Vec<f32>, Vec<f32>) = (0..48).map(|_| (30.0 * noise.next(), 30.0 * noise.next())).unzip();
            c.run(&v, &mut l, &mut r);
            peak = l.iter().chain(&r).fold(peak, |m, y| m.max(y.abs()));
            assert!(peak.is_finite(), "{k}");
        }
        assert_eq!(c.amplifier.missed(), 0);
        let v = set(&INFO, &[("drive", 1.0)]);
        // the last that is louder than 100 dB below full scale
        let mut last = 0.0;
        for i in 0..4 * sr as usize / 32 {
            let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
            c.run(&v, &mut l, &mut r);
            if l.iter().chain(&r).any(|y| y.abs() > 1e-5) { last = 32.0 * i as f32 / sr }
        }
        println!("{sr}: peak {peak:.1}, silent after {last:.2} s");
        assert!(peak < 40.0 && last < TAIL_S, "{peak} {last}");
    }
}
#[test]
fn a_distance_is_read_as_it_is_shown() {
    for d in [0.0, 0.3, 1.0] { assert!((share(metres(d)).unwrap() - d).abs() < 1e-5) }
    assert!(share(-1.0).is_none() && share(f32::NAN).is_none() && share(99.0) == Some(1.0));
}
/// The microphones: in one place both hear the same, and from further away the horn swings less. And the level is in decibels.
#[test]
fn the_microphones_and_the_level() {
    let x: Vec<f32> = sine(3000.0, 2.0).iter().map(|x| 0.05 * x).collect();
    let play = |knobs: &[(&str, f32)]| run(&mut slot(), true, &set(&INFO, &[&[("speed", 2.0), ("drive", 0.0)], knobs].concat()), &x);
    let one = play(&[("width", 0.0)]);
    assert!(one[0] == one[1]);
    // the swing in dB from the softest 10 ms to the loudest
    let swing = |y: &[f32]| { let d: Vec<f32> = y[24_000..].chunks(480).map(db).collect(); d.iter().copied().fold(f32::MIN, f32::max) - d.iter().copied().fold(f32::MAX, f32::min) };
    let [near, far] = [0.0, 1.0].map(|d| swing(&play(&[("distance", d), ("width", 0.0)])[0]));
    println!("the horn swings by {near:.1} dB from 0.3 m and by {far:.1} from 3 m");
    assert!(near > far + 1.0);
    let wide = play(&[("width", 1.0)]);
    let apart: Vec<f32> = wide[0].iter().zip(&wide[1]).map(|(l, r)| l - r).collect();
    println!("both sides differ by {:.1} dB less than one is loud", db(&wide[0]) - db(&apart));
    assert!(db(&apart) > db(&wide[0]) - 6.0);
    let up = play(&[("width", 0.0), ("level", 6.0)]);
    assert!((db(&up[0]) - db(&one[0]) - 6.0).abs() < 0.01);
}
/// How far the worst of a tone's folded harmonics lies below the tone as the cabinet gives it back, in dB; the harmonic and where it is heard.
fn worst_fold(sr: f32, drive: f32, peak: f32, hz: f32) -> (f32, usize, f32) {
    let n = sr as usize;
    let mut l: Vec<f32> = (0..3 * n / 2).map(|i| peak * (std::f64::consts::TAU * (hz as f64 * i as f64 / sr as f64).fract()).sin() as f32).collect();
    let mut r = l.clone();
    Slot::new(&INFO, sr).process(true, &set(&INFO, &[("drive", drive), ("speed", 1.0)]), &mut l, &mut r);
    let y = &l[n / 2..];
    let loud = |hz: f32| {
        let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| {
            let (s, c) = (std::f64::consts::TAU * (hz as f64 * i as f64 / sr as f64).fract()).sin_cos();
            // what stands beside it doesn't count
            let w = (1.0 - (std::f64::consts::TAU * i as f64 / n as f64).cos()) * *y as f64;
            (a + w * s, b + w * c)
        });
        a.hypot(b) as f32
    };
    let tone = loud(hz);
    (2..40).filter_map(|k| {
        let made = k as f32 * hz;
        let at = made.rem_euclid(sr).min(sr - made.rem_euclid(sr));
        let apart = (1..8).all(|h| (at - h as f32 * hz).abs() > 30.0);
        (made > 0.5 * sr && at > 100.0 && apart).then(|| (20.0 * (tone / loud(at)).log10(), k, at))
    }).fold((f32::MAX, 0, 0.0), |m, x| if x.0 < m.0 { x } else { m })
}
/// What the amplifier makes above half of its own rate folds back. Against the tone as it comes out, which the horn has by then made much softer.
/// The worst is 16 kHz at 44.1 kHz, full scale and DRIVE 100 %: what folds is as loud as the tone.
#[test]
fn little_folds_back_from_the_amplifier() {
    let mut bad = vec![];
    for sr in [44_100.0, 48_000.0, 96_000.0] {
        for (drive, peak, least) in [(0.4, 0.5, 36.0), (1.0, 0.25, 45.0), (1.0, 1.0, 0.0)] {
            let worst = [3137.0, 5937.0, 7411.0, 9173.0, 11_027.0, 13_009.0, 15_013.0, 10_007.0, 14_009.0, 16_007.0].map(|hz| (worst_fold(sr, drive, peak, hz), hz)).into_iter().fold(((f32::MAX, 0, 0.0), 0.0), |m, x| if x.0.0 < m.0.0 { x } else { m });
            println!("{sr}, drive {drive}, peak {peak}: the worst of ten tones is {} Hz, whose harmonic {} is heard at {:.0} Hz, {:.1} dB below it", worst.1, worst.0.1, worst.0.2, worst.0.0);
            if worst.0.0 < least { bad.push((sr, drive, peak)) }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
/// A level that jumps gets there in small steps, sample by sample.
#[test]
fn the_level_glides() {
    let (x, mut s): (Vec<f32>, _) = (sine(100.0, 0.5).iter().map(|x| 0.1 * x).collect(), slot());
    let mut play = |level: f32| run(&mut s, true, &set(&INFO, &[("drive", 0.0), ("speed", 1.0), ("level", level)]), &x)[0].clone();
    let y = [play(-12.0), play(12.0), play(-12.0)].concat();
    println!("the sharpest corner is {:.5}, {:.5} without a jump", corner(&y[24_000..]), corner(&y[12_000..24_000]));
    assert!(corner(&y[20_000..]) < 5e-4);
}
/// However the host cuts its blocks, and also with one sample at a time, knobs that move go the same way at the same time.
#[test]
fn the_size_of_a_block_changes_nothing() {
    let x: Vec<f32> = sounds(0.8)[1].iter().map(|x| 0.3 * x).collect();
    let (low, high): (Vec<f32>, Vec<f32>) = INFO.knobs.iter().map(|k| (k.min, k.max)).unzip();
    let play = |n: usize| {
        let (mut s, mut l, mut r) = (slot(), x.clone(), x.clone());
        // one of these is no multiple of anything
        for (from, to, v) in [(0, 9600, &low), (9600, 20_011, &high), (20_011, x.len(), &low)] {
            for (l, r) in l[from..to].chunks_mut(n).zip(r[from..to].chunks_mut(n)) { s.process(true, v, l, r) }
        }
        [l, r].concat()
    };
    let want = play(480);
    for n in [1, 7, 33, 4800] {
        let off = play(n).iter().zip(&want).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("blocks of {n}: {off:e} from blocks of 480");
        assert!(off < 1e-5, "{n}: {off}");
    }
}
/// A drive that is turned up while a sound plays ends where one that always stood there is, and on its way a soft sound neither drops out nor jumps.
#[test]
fn a_drive_that_moves_gets_there() {
    let x: Vec<f32> = sine(200.0, 2.0).iter().map(|x| 0.3 * x).collect();
    let knobs = |drive: f32| set(&INFO, &[("drive", drive), ("speed", 1.0)]);
    let mut s = slot();
    let moved = [run(&mut s, true, &knobs(0.0), &x[..24_000])[0].clone(), run(&mut s, true, &knobs(1.0), &x[24_000..])[0].clone()].concat();
    let stood = &run(&mut slot(), true, &knobs(1.0), &x)[0];
    let off = moved[80_000..].iter().zip(&stood[80_000..]).map(|(a, b)| a - b).collect::<Vec<_>>();
    println!("{:.0} dB apart at the end", db(&off) - db(&stood[80_000..]));
    assert!(db(&off) < db(&stood[80_000..]) - 60.0);

    let soft: Vec<f32> = x.iter().map(|x| 0.05 * x).collect();
    let mut s = slot();
    let y = [run(&mut s, true, &knobs(0.0), &soft[..24_000])[0].clone(), run(&mut s, true, &knobs(1.0), &soft[24_000..])[0].clone()].concat();
    // whole turns, 5 ms each
    let way: Vec<f32> = y[12_000..].chunks_exact(240).map(db).collect();
    let (from, to) = (way[0], *way.last().unwrap());
    let (low, high) = way.iter().fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
    println!("a soft sound goes from {from:.1} to {to:.1} dB, and is between {low:.1} and {high:.1} on the way");
    assert!(to > from + 2.0 && low > from - 0.5 && high < to + 0.5);
}
/// After a pause the knobs are at once where they were put in it.
#[test]
fn a_sound_after_a_pause_has_todays_knobs() {
    let knobs = |level: f32| set(&INFO, &[("speed", 1.0), ("level", level)]);
    let x: Vec<f32> = sine(200.0, 0.1).iter().map(|x| 0.1 * x).collect();
    let mut s = slot();
    run(&mut s, true, &knobs(-24.0), &x);
    run(&mut s, true, &knobs(-24.0), &vec![0.0; 2 * SR as usize]);
    assert!(!s.sounding());
    run(&mut s, true, &knobs(6.0), &[0.0; 480]);
    let (late, fresh) = (run(&mut s, true, &knobs(6.0), &x), run(&mut slot(), true, &knobs(6.0), &x));
    let off = late[0].iter().zip(&fresh[0]).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    println!("{off:e} from a new one");
    assert!(off < 2e-3, "{off}");
}
/// Nothing of the last sound is left in the air after a host's reset, nor after it was switched off and on again; and without those all of its tail is heard, to the end.
#[test]
fn the_tail_is_whole_and_ends_with_a_reset_and_the_switch() {
    let v = set(&INFO, &[("distance", 1.0), ("speed", 1.0), ("drive", 1.0)]);
    let noise: Vec<f32> = sounds(0.5)[0].clone();
    let silence = vec![0.0; 2 * SR as usize];
    let (mut s, mut bare) = (slot(), Cabinet::new(SR));
    run(&mut s, true, &v, &noise);
    let (mut l, mut r) = (noise.clone(), noise.clone());
    bare.run(&v, &mut l, &mut r);
    let tail = run(&mut s, true, &v, &silence)[0].clone();
    let (mut l, mut r) = (silence.clone(), silence.clone());
    bare.run(&v, &mut l, &mut r);
    let off = tail.iter().zip(&l).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    let last = l.iter().rposition(|y| y.abs() > 1e-5).unwrap() as f32 / SR;
    println!("the tail is {off:e} off; the last above -100 dB comes after {last:.3} s");
    assert!(off < 1e-9 && last > 0.07, "{off}, {last}");

    run(&mut s, true, &v, &noise);
    s.clear();
    let left = run(&mut s, true, &v, &[0.0; 4800]).iter().flatten().fold(0.0f32, |m, y| m.max(y.abs()));
    println!("{left:e} after a reset");
    assert!(left < 1e-6);

    run(&mut s, true, &v, &noise);
    run(&mut s, false, &v, &silence);
    let left = run(&mut s, true, &v, &[0.0; 4800]).iter().flatten().fold(0.0f32, |m, y| m.max(y.abs()));
    println!("{left:e} after off and on again");
    assert!(left < 1e-6);
}
