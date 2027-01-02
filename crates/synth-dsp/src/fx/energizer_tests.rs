use super::*;
use crate::{bench, steps::Steps};
use std::f64::consts::TAU;

/// `energizer_written.rs` is the circuit's list of sums as code. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp energizer::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/energizer_written.rs"), "energizer_circuit.rs", |rate| Path::new(rate).steps);
}
/// `scripts/energizer_circuit.py wiring` asks for it, and compares it with its own.
#[test]
fn netlist() { bench::hand_over(&Path::netlist([0.15, 0.5, 0.15])) }

/// What the effect runs the circuit at, from a host at 48 kHz.
const RATE: f64 = 48_000.0 * (1 << DOUBLINGS) as f64;
const ALL_UP: Hands = [1.0; 4];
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
fn through(r: &mut Energizer, v: Hands, x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    r.run(&v, &mut l, &mut right);
    l
}
/// The clean electric guitar of the demos, one side, at 48 kHz.
fn guitar() -> Vec<f32> {
    let file = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../demo/guitar-lead.wav")).unwrap();
    let from = file.windows(4).position(|w| w == b"data").unwrap() + 8;
    file[from..].chunks_exact(2).map(|x| i16::from_le_bytes([x[0], x[1]]) as f32 / 32768.0).collect()
}

/// The numbers are those that `scripts/energizer_circuit.py tested` prints.
#[test]
fn a_small_sound_is_as_loud_as_ngspice_has_it() {
    let mut far = 0;
    for (frequency, bandwidth, gain, theirs) in GAINS {
        for (hz, theirs) in HERTZ.into_iter().zip(theirs) {
            let mut path = Path::new(RATE);
            path.turn([frequency, bandwidth, gain]);
            let [first] = bench::harmonics(RATE, hz, 1e-6, 0.6, |x| path.process([x; 2])[0]);
            let ours = db(first * 1e6);
            println!("{frequency} {bandwidth} {gain}, {hz} Hz: {ours:.2} dB, ngspice {theirs}");
            // ngspice's chips amplify a steady sound 10,000 times, as their sheet has it, and ours without end, which makes the peak 0.08 dB higher
            far += ((ours - theirs).abs() > 0.12) as usize;
        }
    }
    assert_eq!(far, 0);
}
/// The first six harmonics of eight waves after 0.6 s of a tone, which is when ngspice's are taken.
fn from_silence(path: &mut Path, rate: f64, hz: f64, volts: f64) -> [f64; 6] {
    let (from, count) = ((0.6 * rate) as usize, (8.0 / hz * rate).round() as usize);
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
    for (frequency, bandwidth, gain, hz, volts, loudest, theirs) in TONES {
        // what folds back at the effect's own rate is too much of so high a tone to compare by
        let rate = if hz > 4e3 { 4.0 * RATE } else { RATE };
        let mut path = Path::new(rate);
        path.turn([frequency, bandwidth, gain]);
        let y = from_silence(&mut path, rate, hz, volts);
        let most = y.iter().fold(0.0f64, |m, x| m.max(*x));
        let ours: Vec<f64> = y.iter().map(|x| db(x / most)).collect();
        // one that all but cancels is far off in dB and still next to nothing: so by what share of the strongest it is off
        let share = ours.iter().zip(&theirs).fold(0.0f64, |m, (a, b)| m.max((10f64.powf(a / 20.0) - 10f64.powf(b / 20.0)).abs()));
        println!("{frequency} {bandwidth} {gain}, {hz} Hz, {volts} V: {most:.5} {ours:.1?}, ngspice {loudest} {theirs:?}, off {:.2} %, {:.2} % of the strongest, {:?}", 100.0 * (most / loudest - 1.0), 100.0 * share, path.troubles());
        far += (path.troubles()[1] > 0 || (most / loudest - 1.0).abs() > 0.01 || share > 0.01) as usize;
    }
    assert_eq!(far, 0);
}
/// What sets it apart: FREQUENCY moves the peak from 110 Hz to 1.1 kHz, and BANDWIDTH turned up makes it narrower and louder.
#[test]
fn the_knobs_move_and_narrow_a_peak() {
    // hertz and dB of the peak, and how many hertz lie between the points 3 dB below it, from the answer to one small click
    let peak = |frequency: f64, bandwidth: f64| {
        let mut path = Path::new(RATE);
        path.turn([frequency, bandwidth, 0.0]);
        let y: Vec<f64> = (0..(0.5 * RATE) as usize).map(|i| path.process([if i == 0 { 1e-3 } else { 0.0 }; 2])[0] * 1e3).collect();
        let level = |hz: f64| { let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let (s, c) = (TAU * hz * i as f64 / RATE).sin_cos(); (a + x * s, b + x * c) }); db(a.hypot(b)) };
        let all: Vec<(f64, f64)> = (0..280).map(|i| 40.0 * 2f64.powf(i as f64 / 40.0)).map(|hz| (hz, level(hz))).collect();
        let top = all.iter().fold((0.0, f64::MIN), |m, x| if x.1 > m.1 { *x } else { m });
        let near: Vec<f64> = all.iter().filter(|x| x.1 > top.1 - 3.01).map(|x| x.0).collect();
        (top.0, top.1, near[near.len() - 1] - near[0])
    };
    for (frequency, hz) in [(0.0, 110.0), (0.1, 379.0), (1.0, 1145.0)] {
        let [wide, narrow] = [0.0, 1.0].map(|w| peak(frequency, w));
        println!("FREQUENCY {frequency} of its ohms: {narrow:.1?}, and with BANDWIDTH at 0 {wide:.1?}");
        // all the way down, the wide one has no peak left to measure
        assert!((narrow.0 / hz - 1.0).abs() < 0.03 && narrow.1 > wide.1 + 10.0 && (frequency == 0.0 || narrow.2 < 0.3 * wide.2));
    }
}
/// VOLUME is an audio pot after the circuit, which comes out as loud as it is with VOLUME all the way up.
#[test]
fn volume_is_an_audio_pot() {
    let level = |v| { let y = through(&mut Energizer::new(48e3), [0.5, 0.5, 0.0, v], &sine(48e3, 440.0, 0.1, 1.0)); rms(&y[24_000..]) };
    let half = level(0.5) - level(1.0);
    println!("VOLUME at half {half:.2} dB");
    assert!((half - db(audio_taper(0.5) as f64)).abs() < 0.02);
    assert_eq!(level(0.0), -240.0);
}
/// The code and the lists say the same to the last bit.
#[test]
fn code_and_lists_agree() {
    let play = |change: fn(&mut Steps<2>)| {
        let mut path = Path::new(RATE);
        change(&mut path.steps);
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..48_000).map(|i| {
            let t = i as f64 / 48e3;
            if i % 4800 == 0 { path.turn([t, 1.0 - t, 1.0 - 0.9 * t]) }
            path.process([(TAU * 147.0 * i as f64 / RATE).sin(), 0.3 * noise.next() as f64])
        }).collect();
        (y, path.troubles()[1])
    };
    let (code, missed) = play(|_| ());
    assert!(missed == 0 && code == play(|s| s.by_lists()).0);
}
#[test]
fn copies_are_fresh() {
    let play = |p: &mut Path| { p.turn([0.2, 1.0, 1.0]); (0..9600).map(|i| p.process([0.3 * (i as f64 * 0.02).sin(); 2])[0] as f32).collect() };
    bench::copies_are_fresh(&[RATE as f32, 4.0 * 44.1e3], |rate| Path::new(rate as f64), |rate| Path::at(rate as f64), play);
}
#[test]
fn a_microvolt_is_not_heard() {
    for at in [[1.0, 1.0, 1.0], [0.03, 1.0, 1.0]] {
        let play = |nudge: f64| {
            let mut path = Path::new(RATE);
            path.turn(at);
            (0..96_000).map(|i| path.process([0.3 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
        };
        let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("{at:?}: {most:.1e} V");
        assert!(most < 2e-4);
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs jumping, and the loudest samples that are let in: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut r = Energizer::new(48_000.0);
    let mut noise = crate::Noise::new(3);
    for i in 0..200 {
        let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
        // half of the time the knobs turn as they would by hand, and half of the time all jump
        if i % 40 < 20 { r.hands = None }
        let v: Hands = std::array::from_fn(|_| 0.5 + 0.5 * noise.next());
        r.run(&v, &mut x, &mut y);
        let loudest = most(&x).max(most(&y));
        assert!(loudest < 12.0, "{loudest}");
    }
    println!("strayed and missed: {:?}", r.path.troubles());
    assert_eq!(r.path.troubles()[1], 0);
    r.clear();
    let rest = most(&through(&mut r, ALL_UP, &[0.0; 9600]));
    println!("at rest {rest:.1e}");
    assert!(rest < 1e-6);
}
/// A knob by itself makes no sound, and a host's coarse steps add little to what a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    let turn = |x: &[f32], which: usize, block: usize| {
        let mut r = Energizer::new(48e3);
        let mut out = vec![];
        for (i, x) in x.chunks(block).enumerate() {
            let mut v = [0.5, 0.7, 0.5, 0.7];
            v[which] = 0.5 - 0.5 * (TAU as f32 * 2.0 * (i * block) as f32 / 48e3).cos();
            out.extend(through(&mut r, v, x));
        }
        out
    };
    for which in 0..4 {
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
    let there = [0.7, 0.9, 0.3, 0.8];
    let first = |before: Hands| {
        let mut slot = Slot::new(&INFO, 48e3);
        let mut play = |v: Hands, mut x: Vec<f32>| { let mut r = x.clone(); slot.process(true, &v, &mut x, &mut r); x };
        play(before, sine(48e3, 440.0, 0.1, 0.5));
        play(before, vec![0.0; 240_000]);
        play(there, vec![0.0; 24_000]);
        rms(&play(there, sine(48e3, 440.0, 0.1, 0.02)))
    };
    let (moved, there) = (first([0.1, 0.0, 1.0, 1.0]), first(there));
    println!("moved in silence {moved:.3} dB, there all the time {there:.3}");
    assert!((moved - there).abs() < 0.2);
}
/// A note after a rest is as from a pedal that ran all the time.
#[test]
fn a_rest_is_as_long_as_it_is() {
    let note = sine(48e3, 330.0, 0.05, 0.2);
    for rest in [0.1, 0.4, 1.0, 5.0] {
        let (mut slot, mut path) = (Slot::new(&INFO, 48e3), Energizer::new(48e3));
        let whole = [sine(48e3, 110.0, 1.0, 1.0), vec![0.0; (rest * 48e3) as usize], note.clone()];
        let [mut a, mut b] = [vec![], vec![]];
        for x in &whole {
            let (mut l, mut r) = (x.clone(), x.clone());
            slot.process(true, &ALL_UP, &mut l, &mut r);
            (a, b) = (l, through(&mut path, ALL_UP, x));
        }
        let off: Vec<f32> = a.iter().zip(&b).map(|(a, b)| a - b).collect();
        println!("{rest} s of silence: {:.1} dB off", rms(&off) - rms(&b));
        assert!(rms(&off) - rms(&b) < -100.0);
    }
}
/// At the usual rates a tone comes out as loud as at 48 kHz, soft and overdriven.
#[test]
fn other_rates_agree() {
    for (hz, loud, v) in [(1100.0, 0.003, ALL_UP), (1100.0, 0.3, ALL_UP), (110.0, 0.3, [0.2, 1.0, 1.0, 1.0]), (3000.0, 0.03, [1.0, 0.0, 0.5, 1.0])] {
        let play = |sr: f64| { let y = through(&mut Energizer::new(sr as f32), v, &sine(sr, hz, loud, 1.0)); rms(&y[y.len() / 2..]) };
        let at_48 = play(48e3);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let level = play(sr);
            println!("{hz} Hz at {loud}, {v:?} at {sr}: {level:.2} dB, {at_48:.2} at 48 kHz");
            assert!((level - at_48).abs() < 0.1);
        }
    }
}
/// The slowest and the fastest that hosts offer: loud noise and then a tone, and every sample is solved.
#[test]
fn it_runs_at_the_rates_that_hosts_have() {
    for sr in [8e3, 11.025e3, 48e3, 384e3] {
        let (mut r, mut noise) = (Energizer::new(sr as f32), crate::Noise::new(5));
        let x: Vec<f32> = (0..(0.3 * sr) as usize).map(|_| noise.next()).collect();
        for v in [ALL_UP, [0.0, 0.0, 1.0, 1.0], [0.5, 1.0, 0.0, 1.0]] { assert!(through(&mut r, v, &x).iter().all(|y| y.abs() < 10.0)) }
        let y = through(&mut r, [0.5, 1.0, 0.5, 1.0], &sine(sr, 440.0, 0.01, 2.0));
        let level = rms(&y[y.len() / 2..]);
        println!("at {sr}: {level:.2} dB, {:?}", r.path.troubles());
        assert!(r.path.troubles()[1] == 0 && (-40.0..6.0).contains(&level));
    }
}
/// The worst that it can be asked for: GAIN all the way up, and a tone high above the peak, whose harmonics nothing after the last chip takes off.
#[test]
fn clipping_folds_little_back() {
    let sr = 48e3;
    let mut far = false;
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    for (hz, limit) in [(441.7, LIMITS[0]), (1102.0, LIMITS[1]), (1501.0, LIMITS[2]), (2003.0, LIMITS[3])] {
        for loud in [0.1, 1.0] {
            let y = through(&mut Energizer::finer(sr as f32, finer), ALL_UP, &sine(sr, hz, loud, 1.5));
            // where the harmonics up to the second image of the circuit's own rate would land
            let folded: Vec<f64> = (1..(800e3 / hz) as usize).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 20.0 && *x < 20e3 && (x % hz).min(hz - x % hz) > 20.0).collect();
            let level = bench::heard(&y[24_000..72_000], sr, &[&[hz], &folded[..]].concat());
            let (worst, at) = level[1..].iter().zip(&folded).fold((0.0, 0.0), |a, b| if *b.0 > a.0 { (*b.0, *b.1) } else { a });
            println!("{hz} Hz at {loud}: folded {:.1} dB at {at:.0} Hz", db(worst / level[0]));
            far |= db(worst / level[0]) > limit;
        }
    }
    assert!(!far);
}
const LIMITS: [f64; 4] = [-90.0, -54.0, -60.0, -66.0];
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for (loud, frequency) in [(1.0, 1.0), (3.0, 0.0), (10.0, 0.0)] {
        let mut r = Energizer::new(48e3);
        let v = [frequency, 1.0, 1.0, 1.0];
        through(&mut r, v, &sine(48e3, 110.0, loud, 1.0));
        let y = through(&mut r, v, &vec![0.0; (TAIL_S * 48e3) as usize]);
        let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
        println!("{loud}, FREQUENCY {frequency}: {}", [0.25, 0.5, 1.0, 2.0, TAIL_S].map(|s| format!("{:.1e} ", left(s))).into_iter().collect::<String>());
        assert!(left(TAIL_S) < 1e-4);
    }
}
/// What a host's meters show with a guitar, at a few settings: where the knobs start it stays under full scale.
#[test]
fn how_loud_it_is() {
    let lead = guitar();
    println!("the guitar: {:.1} dB, peak {:.2}", rms(&lead), most(&lead));
    let start: Hands = std::array::from_fn(|i| INFO.knobs[i].default);
    for v in [start, [0.5, 0.0, 0.5, start[3]], [0.5, 1.0, 0.5, start[3]], [0.3, 1.0, 1.0, start[3]], [0.5, 1.0, 1.0, start[3]], [0.5, 0.5, 0.0, start[3]], [1.0, 1.0, 1.0, start[3]], [0.5, 0.5, 0.5, 1.0], ALL_UP] {
        let y = through(&mut Energizer::new(48e3), v, &lead);
        println!("{v:?}: {:+.1} dB, peak {:.2}", rms(&y) - rms(&lead), most(&y));
        assert!(v != start || (rms(&y) - rms(&lead)).abs() < 3.0 && most(&y) < 0.9);
    }
    // what the manual says of all knobs up, for a tone at the peak: a soft one's gain, and the peak that a full one comes to
    let up = |loud: f64| db(most(&through(&mut Energizer::new(48e3), ALL_UP, &sine(48e3, 1145.0, loud, 1.0))[24_000..]) as f64);
    let (gain, peak) = (up(0.03) - db(0.03), up(1.0));
    println!("all up, 1145 Hz: 0.03 comes out {gain:+.1} dB, and full scale at {peak:+.1} dB of it");
    assert!((gain - 35.7).abs() < 0.3 && (peak - 11.7).abs() < 0.3);
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let lead = guitar();
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    for times in [1, 2, 4] {
        let sr = 48e3 * times as f32;
        let mut noise = crate::Noise::new(3);
        let between = |i: usize| { let (n, part) = (i / times, (i % times) as f32 / times as f32); lead[n] + (lead[n + 1] - lead[n]) * part };
        let sounds: [(&str, Vec<f32>); 2] = [("guitar", (0..2 * sr as usize).map(between).collect()), ("noise", (0..2 * sr as usize).map(|_| noise.next()).collect())];
        for (name, x) in &sounds {
            for (gain, moving) in [(0.5, false), (1.0, false), (1.0, true)] {
                // a busy Mac breaks into some blocks: so the same five times over, and of each block the fastest
                let mut taken = vec![f64::MAX; x.len().div_ceil(256)];
                for _ in 0..5 {
                    let mut r = Energizer::finer(sr, finer);
                    for (i, (x, best)) in x.chunks(256).zip(&mut taken).enumerate() {
                        let t = std::time::Instant::now();
                        std::hint::black_box(through(&mut r, [0.5 + if moving { 0.3 * (0.05 * i as f32).sin() } else { 0.0 }, 0.8, gain, 0.7], x));
                        *best = best.min(100.0 * t.elapsed().as_secs_f64() * sr as f64 / x.len() as f64);
                    }
                }
                let mean = taken.iter().sum::<f64>() / taken.len() as f64;
                taken.sort_by(f64::total_cmp);
                println!("{sr} Hz, {name}, GAIN {gain}, moving {moving}: mean {mean:.1} % of a core, half of the blocks under {:.1}, 99 of 100 under {:.1}", taken[taken.len() / 2], taken[taken.len() * 99 / 100]);
            }
        }
    }
    println!("sums {:?}", Path::new(RATE).steps.count());
}
const HERTZ: [f64; 10] = [30.0, 100.0, 200.0, 400.0, 630.0, 1000.0, 1150.0, 2000.0, 5000.0, 10_000.0];
/// The shares of FREQUENCY, BANDWIDTH and GAIN that are turned up; dB at each of `HERTZ`
const GAINS: [(f64, f64, f64, [f64; 10]); 7] = [
    (1.0, 1.0, 1.0, [-17.62, -5.91, 0.41, 7.31, 13.23, 26.12, 35.63, 13.73, 2.0, -6.42]),
    (0.15, 0.5, 0.15, [-17.17, -5.21, 1.68, 8.87, 7.18, 2.07, 0.6, -4.76, -12.98, -19.09]),
    (0.03, 1.0, 1.0, [9.43, 23.43, 34.46, 27.23, 21.56, 16.87, 15.54, 10.41, 1.55, -6.53]),
    (0.3, 0.0, 0.0, [-40.36, -29.59, -23.44, -17.44, -15.42, -17.43, -18.54, -23.41, -31.5, -37.5]),
    (0.0, 0.9, 0.3, [6.44, 25.11, 20.09, 14.3, 10.42, 6.44, 5.22, 0.42, -7.62, -13.92]),
    (1.0, 0.0, 1.0, [-17.61, -5.91, 0.37, 7.03, 12.2, 18.08, 18.72, 12.53, 1.9, -6.44]),
    (0.15, 1.0, 0.0, [-34.74, -23.6, -16.21, -2.26, -7.71, -15.63, -17.36, -23.14, -31.47, -37.51]),
];
/// The same three; hertz and volts in; volts of the strongest harmonic, and the first to the sixth below it in dB
const TONES: [(f64, f64, f64, f64, f64, f64, [f64; 6]); 14] = [
    (1.0, 1.0, 1.0, 1145.0, 0.003, 0.18253, [0.0, -109.7, -140.7, -149.6, -149.7, -146.5]),
    (1.0, 1.0, 1.0, 1145.0, 0.03, 1.82525, [0.0, -89.8, -101.5, -112.5, -112.5, -112.4]),
    (1.0, 1.0, 1.0, 1145.0, 0.3, 3.47273, [0.0, -82.9, -9.9, -77.7, -15.2, -75.1]),
    (1.0, 1.0, 1.0, 330.0, 0.1, 0.18324, [0.0, -46.4, -68.2, -99.5, -137.0, -156.9]),
    (0.03, 1.0, 1.0, 110.0, 0.1, 1.70772, [0.0, -44.2, -82.8, -118.3, -138.7, -140.6]),
    (0.03, 1.0, 1.0, 225.0, 0.03, 1.82208, [0.0, -75.7, -123.6, -168.5, -181.0, -181.7]),
    (0.03, 1.0, 1.0, 225.0, 1.0, 3.49096, [0.0, -67.8, -9.6, -67.8, -14.1, -67.8]),
    (0.15, 0.5, 0.15, 440.0, 0.1, 0.28939, [0.0, -60.9, -98.5, -132.7, -163.4, -178.2]),
    (0.15, 0.5, 0.15, 440.0, 1.0, 2.80992, [0.0, -38.3, -39.2, -56.3, -40.8, -56.1]),
    (0.3, 0.0, 1.0, 630.0, 0.3, 2.56219, [0.0, -49.4, -76.5, -101.2, -121.6, -116.8]),
    (1.0, 1.0, 1.0, 5000.0, 0.3, 0.37735, [0.0, -53.8, -81.8, -112.8, -117.6, -118.1]),
    (1.0, 1.0, 0.0, 1145.0, 1.0, 1.18989, [0.0, -55.9, -71.8, -83.8, -94.4, -102.7]),
    // here the filter's own integrator runs out of supply
    (0.0, 1.0, 0.0, 110.0, 0.5, 0.94171, [0.0, -50.7, -44.4, -76.9, -52.8, -84.5]),
    (0.0, 1.0, 0.0, 110.0, 1.0, 1.27308, [0.0, -39.6, -28.5, -67.4, -45.7, -84.4]),
];
