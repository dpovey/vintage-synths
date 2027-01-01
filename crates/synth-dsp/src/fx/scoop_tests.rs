use super::*;
use crate::{bench, steps::Steps};
use std::f64::consts::TAU;

/// `scoop_written.rs` is the circuit's list of sums as code. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp scoop::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/scoop_written.rs"), "scoop_circuit.rs", |rate| Path::new(rate).steps);
}
/// `scripts/scoop_circuit.py wiring` asks for it, and compares it with its own.
#[test]
fn netlist() { bench::hand_over(&Path::netlist()) }
/// `scripts/fxmatch.py` plays it by this.
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = Path::new(job.rate);
        path.turn(job.knob("fuzz"), job.knob("scoop"), job.knob("guitar"), job.knob("pickup"));
        move |volts| path.process([volts; 2])[0]
    });
}
/// General Guitar Gadgets' copy has 6.6 and 2.0 V at the collectors, from 8.8 V and with transistors of less gain. These are ngspice's with ours.
#[test]
fn it_rests_where_ngspice_has_it() {
    let v = Path::at_rest();
    println!("collector and base of each: {v:.3?}");
    for (ours, theirs) in v.iter().zip([3.404, 0.619, 0.908, 0.580]) { assert!((ours - theirs).abs() < 0.005) }
}

/// What the effect runs the circuit at, from a host at 48 kHz.
const RATE: f64 = 48_000.0 * (1 << DOUBLINGS) as f64;
fn db(x: f64) -> f64 {
    20.0 * x.log10()
}
fn rms(x: &[f32]) -> f64 {
    db((x.iter().map(|x| (x * x) as f64).sum::<f64>() / x.len() as f64).sqrt().max(1e-12))
}
fn most(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, x| m.max(x.abs()))
}
fn sine(sr: f64, hz: f64, loud: f64, seconds: f64) -> Vec<f32> {
    (0..(sr * seconds) as usize).map(|i| (loud * (TAU * hz * i as f64 / sr).sin()) as f32).collect()
}
/// The same sound at both sides, with the knobs at `v`; what comes out at the left.
fn through(r: &mut Scoop, v: [f32; 5], x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    r.run(&v, &mut l, &mut right);
    l
}

/// The numbers are those that `scripts/scoop_circuit.py tested` prints.
#[test]
fn a_small_sound_is_as_loud_as_ngspice_has_it() {
    let mut far = 0;
    for (fuzz, scoop, guitar, pickup, theirs) in GAINS {
        for (hz, theirs) in [30.0, 100.0, 300.0, 1000.0, 2000.0, 3000.0, 4000.0, 5000.0, 8000.0].into_iter().zip(theirs) {
            let mut path = Path::new(RATE);
            path.turn(fuzz, scoop, guitar, pickup);
            let [first] = bench::harmonics(RATE, hz, 1e-6, 0.6, |x| path.process([x; 2])[0]);
            let ours = db(first * 1e6);
            println!("{fuzz} {scoop} {guitar} {pickup}, {hz} Hz: {ours:.2} dB, ngspice {theirs}");
            // a step's straight line puts the treble a little lower, which shows where the pickup's resonance makes the curve steep
            far += ((ours - theirs).abs() > if hz > 4.5e3 { 0.15 } else { 0.05 }) as usize;
        }
    }
    assert_eq!(far, 0);
}
/// The first six harmonics of eight waves after 0.4 s of a tone, which is when ngspice's are taken: a loud sound goes on moving the capacitors for many seconds.
fn from_silence(path: &mut Path, rate: f64, hz: f64, volts: f64) -> [f64; 6] {
    let (from, count) = ((0.4 * rate) as usize, (8.0 / hz * rate).round() as usize);
    let mut sums = [[0.0f64; 2]; 6];
    for i in 0..from + count {
        let turn = TAU * (hz * i as f64 / rate).fract();
        let y = path.process([volts * turn.sin(); 2])[0];
        if i < from { continue }
        for (n, sum) in sums.iter_mut().enumerate() {
            let (s, c) = ((n + 1) as f64 * turn).sin_cos();
            *sum = [sum[0] + y * s, sum[1] + y * c];
        }
    }
    sums.map(|[a, b]| 2.0 * a.hypot(b) / count as f64)
}
#[test]
fn it_bends_a_tone_as_ngspice_does() {
    let mut far = 0;
    for (fuzz, scoop, guitar, pickup, hz, volts, loudest, theirs) in TONES {
        // what folds back at the effect's own rate is too much of so high a tone to compare by
        let rate = if hz > 4e3 { 4.0 * RATE } else { RATE };
        let mut path = Path::new(rate);
        path.turn(fuzz, scoop, guitar, pickup);
        let y = from_silence(&mut path, rate, hz, volts);
        let most = y.iter().fold(0.0f64, |m, x| m.max(*x));
        let ours: Vec<f64> = y.iter().map(|x| db(x / most)).collect();
        // one that all but cancels is far off in dB and still next to nothing: so by what share of the strongest it is off, too
        let off = ours.iter().zip(&theirs).filter(|x| *x.1 > -50.0).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        let share = ours.iter().zip(&theirs).fold(0.0f64, |m, (a, b)| m.max((10f64.powf(a / 20.0) - 10f64.powf(b / 20.0)).abs()));
        println!("{fuzz} {scoop} {guitar} {pickup}, {hz} Hz, {volts} V: {most:.5} {ours:.1?}, ngspice {loudest} {theirs:?}, off {:.2} %, {off:.2} dB, {:.2} % of the strongest, {:?}", 100.0 * (most / loudest - 1.0), 100.0 * share, path.troubles());
        far += (path.troubles()[1] > 0 || (most / loudest - 1.0).abs() > 0.01 || (off > 0.5 && share > 0.01)) as usize;
    }
    assert_eq!(far, 0);
}
/// What sets it apart: at its usual setting a small sound of 1.3 kHz comes out far below one of 300 Hz, and SCOOP at 0 brings most of that back. Without the pickup, which
/// takes off treble of its own.
#[test]
fn the_middle_is_scooped() {
    let level = |scoop, hz| { let mut path = Path::new(RATE); path.turn(1.0, scoop, 1.0, 0.0); let [y] = bench::harmonics(RATE, hz, 1e-5, 0.5, |x| path.process([x; 2])[0]); db(y * 1e5) };
    let dip = |scoop| level(scoop, 1300.0) - 0.5 * (level(scoop, 300.0) + level(scoop, 5000.0));
    println!("1.3 kHz against 300 Hz and 5 kHz: {:.1} dB, {:.1} with SCOOP at half, {:.1} with it at 0", dip(1.0), dip(0.5), dip(0.0));
    assert!(dip(1.0) < -8.0 && dip(0.0) > dip(1.0) + 6.0);
}
/// The guitar's sound is what its jack gives with nothing in it, so nothing may happen to it there with its pot all the way up.
#[test]
fn an_open_jack_gives_back_what_came_in() {
    for hz in [30.0, 300.0, 1000.0, 3000.0, 4000.0, 5000.0, 8000.0, 12_000.0] {
        let [first] = bench::harmonics(RATE, hz, 1.0, 0.1, guitar::open_jack(1.0, None, RATE));
        println!("{hz} Hz: {:+.4} dB", db(first));
        assert!(db(first).abs() < 0.01);
    }
}
/// VOLUME is a linear pot, as in the pedal.
#[test]
fn half_way_up_volume_is_half() {
    let level = |v| { let y = through(&mut Scoop::new(48e3), v, &sine(48e3, 200.0, 0.1, 1.0)); rms(&y[24_000..]) };
    let volume = level([0.5, 1.0, 1.0, 1.0, 1.0]) - level([1.0; 5]);
    println!("VOLUME at half {volume:.2} dB");
    assert!((volume + 6.02).abs() < 0.02);
}
/// The code and the lists say the same to the last bit, and opening a junction at once changes no more than the rounds leave open.
#[test]
fn code_lists_and_short_cuts_agree() {
    let play = |change: fn(&mut Steps<2>)| {
        let mut path = Path::new(RATE);
        change(&mut path.steps);
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..48_000).map(|i| {
            let t = i as f64 / 48e3;
            if i % 4800 == 0 { path.turn(t, 1.0 - 0.9 * t, 1.0 - 0.5 * t, (i / 4800 % 2) as f64) }
            path.process([(TAU * 147.0 * i as f64 / RATE).sin(), 0.3 * noise.next() as f64])
        }).collect();
        (y, path.troubles()[1])
    };
    let (code, missed) = play(|_| ());
    assert!(missed == 0 && code == play(|s| s.by_lists()).0);
    let other = code.iter().flatten().zip(play(|s| s.opens_at(1e-9)).0.iter().flatten()).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    println!("opened elsewhere {other:.1e} V");
    assert!(other < 1e-3);
}
#[test]
fn a_microvolt_is_not_heard() {
    for pickup in [0.0, 1.0] {
        let play = |nudge: f64| {
            let mut path = Path::new(RATE);
            path.turn(1.0, 1.0, 1.0, pickup);
            (0..96_000).map(|i| path.process([0.3 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
        };
        let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("pickup {pickup}: {most:.1e} V");
        assert!(most < 5e-3);
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs jumping, and the loudest samples that are let in: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut r = Scoop::new(48_000.0);
    let mut noise = crate::Noise::new(3);
    for i in 0..200 {
        let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
        // half of the time the knobs turn as they would by hand, and half of the time all jump
        if i % 40 < 20 { r.hands = None }
        let [a, b, c, d, e] = std::array::from_fn(|_| 0.5 + 0.5 * noise.next());
        r.run(&[a, b, c, d, e.round()], &mut x, &mut y);
        let loudest = most(&x).max(most(&y));
        assert!(loudest < 12.0, "{loudest}");
    }
    println!("strayed and missed: {:?}", r.path.troubles());
    assert_eq!(r.path.troubles()[1], 0);
    r.clear();
    let rest = most(&through(&mut r, [1.0; 5], &[0.0; 9600]));
    println!("at rest {rest:.1e}");
    assert!(rest < 1e-6);
}
/// A knob by itself makes no sound, and a host's coarse steps add little to what a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    let turn = |x: &[f32], which: usize, block: usize| {
        let mut r = Scoop::new(48e3);
        let mut out = vec![];
        for (i, x) in x.chunks(block).enumerate() {
            let mut v = [0.7, 0.5, 0.5, 1.0, 1.0];
            v[which] = 0.5 - 0.5 * (TAU as f32 * 2.0 * (i * block) as f32 / 48e3).cos();
            out.extend(through(&mut r, v, x));
        }
        out
    };
    for which in 0..5 {
        let silent = most(&turn(&[0.0; 48_000], which, 480));
        let tone = sine(48e3, 440.0, 0.03, 1.0);
        let (stepped, smooth) = (turn(&tone, which, 512), turn(&tone, which, 1));
        let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
        println!("knob {which}: silence {silent:.1e}; a tone bends {:.4} against {:.4}", quick(&stepped[4800..]), quick(&smooth[4800..]));
        assert!(silent < 1e-5 && quick(&stepped[4800..]) < 1.15 * quick(&smooth[4800..]));
    }
}
/// A knob that moves while nothing plays is there when the next note comes.
#[test]
fn it_moves_in_silence() {
    let there = [0.5, 0.9, 0.8, 0.8, 1.0];
    let first = |before: [f32; 5]| {
        let mut slot = Slot::new(&INFO, 48e3);
        let mut play = |v: [f32; 5], mut x: Vec<f32>| { let mut r = x.clone(); slot.process(true, &v, &mut x, &mut r); x };
        play(before, sine(48e3, 440.0, 0.1, 0.5));
        play(before, vec![0.0; 240_000]);
        play(there, vec![0.0; 24_000]);
        rms(&play(there, sine(48e3, 440.0, 0.1, 0.02)))
    };
    let (moved, there) = (first([1.0, 0.0, 0.1, 1.0, 0.0]), first(there));
    println!("moved in silence {moved:.3} dB, there all the time {there:.3}");
    assert!((moved - there).abs() < 0.2);
}
/// Rests don't stop what a loud sound did to the two bases: a note after one is as from a pedal that ran all the time, on the circuit itself.
#[test]
fn a_rest_is_as_long_as_it_is() {
    let note = sine(48e3, 330.0, 0.05, 0.2);
    for rest in [0.1, 0.4, 1.0, 5.0] {
        let (mut slot, mut path) = (Slot::new(&INFO, 48e3), Scoop::new(48e3));
        let v = [1.0; 5];
        let whole = [sine(48e3, 110.0, 1.0, 1.0), vec![0.0; (rest * 48e3) as usize], note.clone()];
        let [mut a, mut b] = [vec![], vec![]];
        for x in &whole {
            let (mut l, mut r) = (x.clone(), x.clone());
            slot.process(true, &v, &mut l, &mut r);
            (a, b) = (l, through(&mut path, v, x));
        }
        let off: Vec<f32> = a.iter().zip(&b).map(|(a, b)| a - b).collect();
        println!("{rest} s of silence: {:.1} dB off", rms(&off) - rms(&b));
        assert!(rms(&off) - rms(&b) < -20.0);
    }
}
/// At the usual rates the strongest harmonic comes out as loud as at 48 kHz. By itself, as more of them fit under a higher rate.
#[test]
fn other_rates_agree() {
    for (hz, loud, v, n) in [(110.0, 0.1, [1.0; 5], 2.0), (1000.0, 0.1, [1.0; 5], 4.0), (3000.0, 0.03, [1.0, 1.0, 1.0, 1.0, 0.0], 1.0), (1000.0, 0.03, [1.0, 0.0, 0.0, 1.0, 1.0], 1.0)] {
        let play = |sr: f64| { let y = through(&mut Scoop::new(sr as f32), v, &sine(sr, hz, loud, 1.0));
            let half = y.len() / 2;
            let (a, b) = y[half..].iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let (s, c) = (TAU * n * hz * i as f64 / sr).sin_cos(); (a + *x as f64 * s, b + *x as f64 * c) });
            db(a.hypot(b) / half as f64 * 2.0)
        };
        let at_48 = play(48e3);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let level = play(sr);
            println!("{hz} Hz, {v:?} at {sr}: {level:.2} dB, {at_48:.2} at 48 kHz");
            assert!((level - at_48).abs() < 0.1);
        }
    }
}
/// The worst that it can be asked for: a line straight in, whose treble no pickup takes off.
#[test]
fn clipping_folds_little_back() {
    let sr = 48e3;
    let mut far = false;
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    for (hz, limit) in [(441.7, LIMITS[0]), (1102.0, LIMITS[1]), (3110.0, LIMITS[2]), (5002.0, LIMITS[3])] {
        for loud in [0.1, 1.0] {
            let y = through(&mut Scoop::finer(sr as f32, finer), [1.0, 1.0, 1.0, 1.0, 0.0], &sine(sr, hz, loud, 1.5));
            let y = &y[24_000..72_000];
            let level = |f: f64| {
                let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let w = 0.5 - 0.5 * (TAU * i as f64 / 48e3).cos(); let (s, c) = (TAU * f * i as f64 / sr).sin_cos(); (a + *x as f64 * w * s, b + *x as f64 * w * c) });
                db(a.hypot(b).max(1e-9))
            };
            // where the harmonics up to the second image of the circuit's own rate would land
            let folded = (1..(800e3 / hz) as usize).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 20.0 && *x < 20e3 && (x % hz).min(hz - x % hz) > 20.0);
            let (loudest, folded) = (level(hz).max(level(2.0 * hz)), folded.map(|f| (level(f), f)).fold((f64::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a }));
            println!("{hz} Hz at {loud}: folded {:.1} dB at {:.0} Hz", folded.0 - loudest, folded.1);
            far |= folded.0 - loudest > limit;
        }
    }
    assert!(!far);
}
const LIMITS: [f64; 4] = [-66.0, -50.0, -44.0, -35.0];
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for (loud, pickup) in [(1.0, 0.0), (3.0, 1.0)] {
        let mut r = Scoop::new(48e3);
        let v = [1.0, 1.0, 1.0, 1.0, pickup];
        through(&mut r, v, &sine(48e3, 110.0, loud, 1.0));
        let y = through(&mut r, v, &vec![0.0; (TAIL_S * 48e3) as usize]);
        let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
        println!("{loud}, pickup {pickup}: {}", [0.25, 0.5, TAIL_S].map(|s| format!("{:.1e} ", left(s))).into_iter().collect::<String>());
        assert!(left(TAIL_S) < 1e-4);
    }
}
/// PICKUP comes out 10 dB over its circuit, and LINE 6 dB less than that.
#[test]
fn line_is_taken_down_by_half() {
    for (pickup, share) in [(1.0f32, 1.0), (0.0, 0.5)] {
        let mut path = Path::new(RATE);
        path.turn(1.0, 1.0, 1.0, pickup as f64);
        let [circuit] = bench::harmonics(RATE, 330.0, 0.1, 0.3, |x| path.process([x; 2])[0]);
        let mut r = Scoop::new(48e3);
        let [heard] = bench::harmonics(48e3, 330.0, 0.1, 0.3, |x| through(&mut r, [1.0, 1.0, 1.0, 1.0, pickup], &[x as f32])[0] as f64);
        println!("pickup {pickup}: {:.3} dB over the circuit", db(heard / circuit));
        assert!((heard / circuit / (3.2 * share) - 1.0).abs() < 0.01);
    }
}
/// What a host's meters show, at a few settings: with a track as loud as they come it stays under full scale where the knobs start.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..48_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    for (scoop, pickup) in [(1.0, 1.0), (1.0, 0.0), (0.0, 1.0), (0.0, 0.0)] {
        for (volume, loud) in [(INFO.knobs[0].default, 0.1), (INFO.knobs[0].default, 1.0), (1.0, 1.0), (1.0, 10.0)] {
            let x: Vec<f32> = x.iter().map(|x| loud * x).collect();
            let y = through(&mut Scoop::new(48e3), [volume, 1.0, scoop, 1.0, pickup], &x);
            println!("pink noise at {:.1} dB, scoop {scoop}, pickup {pickup}, volume {volume}: {:+.1} dB, peak {:.2}", rms(&x), rms(&y) - rms(&x), most(&y));
            assert!(volume == 1.0 || [scoop, pickup] != [1.0; 2] || most(&y) < 0.9);
        }
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let chord = |i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / 48000.0).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..48_000).map(|_| noise.next()).collect();
    for (name, loud) in [("chord", 0.0), ("chord", 0.1), ("chord", 1.0), ("noise", 0.1), ("noise", 1.0)] {
        for (pickup, moving) in [(0.0, false), (1.0, false), (1.0, true)] {
            let mut r = Scoop::finer(48e3, finer);
            let mut turn = 0.0f32;
            let x: Vec<f32> = (0..48_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); turn += if moving { 0.05 } else { 0.0 }; std::hint::black_box(through(&mut r, [0.7, 1.0 - 0.4 * turn.sin().abs(), 1.0, 1.0, pickup], x)); t.elapsed().as_secs_f64() * 48e3 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{name} {loud}, pickup {pickup}, moving {moving}: {:.1} % of a core at a quarter of the blocks, {:.1} at half, {:.1} at 99 of 100, {:.1} the slowest", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2], 100.0 * times[times.len() * 99 / 100], 100.0 * times[times.len() - 1]);
        }
    }
    let start = std::time::Instant::now();
    let r = Scoop::new(48e3);
    println!("made in {:?}; sums {:?}", start.elapsed(), r.path.steps.count());
}
/// FUZZ, SCOOP, what the guitar's pot lets through, and the pickup; dB at 30, 100, 300, 1000, 2000, 3000, 4000, 5000 and 8000 Hz
const GAINS: [(f64, f64, f64, f64, [f64; 9]); 7] = [
    (1.0, 1.0, 1.0, 1.0, [7.37, 26.55, 34.24, 12.15, 1.88, -3.17, -9.5, -6.2, 0.11]),
    (0.0, 1.0, 1.0, 1.0, [7.37, 26.64, 35.87, 6.46, -2.85, -8.26, -15.21, -12.55, -8.0]),
    (0.5, 1.0, 1.0, 0.0, [7.38, 26.6, 34.72, 18.36, 16.27, 18.74, 19.18, 19.1, 18.02]),
    (1.0, 1.0, 1.0, 0.0, [7.37, 26.54, 33.67, 21.95, 23.47, 27.01, 28.0, 28.32, 28.17]),
    (1.0, 0.0, 1.0, 1.0, [7.04, 26.4, 36.77, 28.15, 14.76, 4.76, -3.55, -1.31, 3.49]),
    (0.5, 0.5, 0.125, 1.0, [-11.22, 5.74, 9.08, -3.79, -10.41, -15.66, -20.47, -15.41, -4.97]),
    (1.0, 1.0, 0.008, 0.0, [-34.57, -15.49, -8.63, -21.77, -21.71, -18.81, -18.25, -18.3, -19.51]),
];
/// The same four; hertz and volts in; volts of the strongest harmonic, and the first to the sixth below it in dB
const TONES: [(f64, f64, f64, f64, f64, f64, f64, [f64; 6]); 13] = [
    (1.0, 1.0, 1.0, 1.0, 110.0, 0.1, 0.04001, [-6.7, 0.0, -5.7, -13.9, -18.1, -16.4]),
    (1.0, 1.0, 1.0, 1.0, 330.0, 0.01, 0.04435, [0.0, -7.3, -21.2, -35.8, -24.8, -20.9]),
    (1.0, 1.0, 1.0, 1.0, 330.0, 0.1, 0.02208, [-1.3, 0.0, -9.8, -22.3, -19.4, -14.7]),
    (1.0, 1.0, 1.0, 1.0, 330.0, 1.0, 0.02761, [-0.4, 0.0, -9.1, -29.3, -13.4, -10.9]),
    (1.0, 1.0, 1.0, 1.0, 1000.0, 0.1, 0.02530, [-9.9, -4.9, -0.5, 0.0, -1.4, -4.5]),
    (1.0, 1.0, 1.0, 1.0, 5000.0, 0.3, 0.06376, [0.0, -4.8, -19.1, -23.5, -22.4, -26.4]),
    (0.0, 1.0, 1.0, 1.0, 330.0, 0.1, 0.01888, [-9.8, 0.0, -11.6, -28.1, -28.0, -16.1]),
    (0.0, 1.0, 1.0, 1.0, 1000.0, 0.1, 0.01608, [-10.1, -3.6, 0.0, -0.3, -2.4, -5.7]),
    (0.5, 1.0, 1.0, 0.0, 110.0, 0.03, 0.05533, [0.0, -4.0, -13.1, -17.9, -16.5, -20.2]),
    (0.5, 1.0, 1.0, 0.0, 1000.0, 0.3, 0.02280, [0.0, -2.7, -3.7, -6.5, -4.6, -8.9]),
    (1.0, 0.0, 1.0, 1.0, 330.0, 0.1, 0.06096, [-7.4, 0.0, -2.4, -6.5, -12.7, -10.9]),
    (0.5, 0.5, 1.0, 0.0, 1000.0, 0.1, 0.05467, [0.0, -4.2, -5.7, -10.4, -15.8, -20.4]),
    (1.0, 1.0, 0.125, 1.0, 330.0, 0.3, 0.04104, [0.0, -6.1, -18.2, -34.8, -26.4, -19.8]),
];
