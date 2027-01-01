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
/// How loud a piece is, without what is slower than the sound: the cubic through it, as the script takes it away.
fn quick(y: &[f32]) -> f64 {
    let at = |i: usize| 2.0 * (i as f64 + 0.5) / y.len() as f64 - 1.0;
    let shapes: [fn(f64) -> f64; 4] = [|_| 1.0, |x| x, |x| 1.5 * x * x - 0.5, |x| 2.5 * x * x * x - 1.5 * x];
    let of: [f64; 4] = std::array::from_fn(|k| (2 * k + 1) as f64 * y.iter().enumerate().map(|(i, y)| *y as f64 * shapes[k](at(i))).sum::<f64>() / y.len() as f64);
    (y.iter().enumerate().map(|(i, y)| (*y as f64 - (0..4).map(|k| of[k] * shapes[k](at(i))).sum::<f64>()).powi(2)).sum::<f64>() / y.len() as f64).sqrt()
}
/// The knob's turn that gives this share of FEEDBACK's resistance.
fn turn(share: f64) -> f32 { ((1.0 + share * 31.1).ln() / 32.1f64.ln()) as f32 }
/// And `repeats`: 20 ms of 410 Hz, 60 ms between echoes, FEEDBACK's wiper at four places; volts rms of the first eight.
#[test]
fn its_repeats_are_the_circuits() {
    let mut good = true;
    for (back, theirs) in [
        (0.2, [0.15826, 0.04042, 0.00944, 0.00319, 0.00059, 0.00007, 0.00002, 0.00001]),
        (0.45, [0.15903, 0.09411, 0.05435, 0.03686, 0.02351, 0.01319, 0.00641, 0.00269]),
        (0.65, [0.15900, 0.13747, 0.11791, 0.11166, 0.10366, 0.09310, 0.08159, 0.07040]),
        (1.0, [0.15766, 0.21357, 0.28903, 0.40785, 0.54853, 0.67505, 0.76390, 0.82220]),
    ] {
        let mut play = inside(Settings { feedback: turn(back), time: 0.06, ..Settings::default() });
        let y: Vec<f32> = (0..(0.56 * RATE) as usize).map(|i| { let t = i as f64 / RATE; play(if t < 0.02 { 0.4 * (TAU * 410.0 * t).sin() } else { 0.0 })[6] as f32 }).collect();
        let ours: [f64; 8] = std::array::from_fn(|k| quick(&y[((k + 1) as f64 * 0.06 * RATE) as usize..][..(0.06 * RATE) as usize]));
        let off: [f64; 8] = std::array::from_fn(|k| db(ours[k] / theirs[k]));
        println!("{back}: {ours:.4?} V, off by {off:+.1?} dB");
        good &= off.iter().zip(theirs).all(|(o, v)| v < 3e-3 || o.abs() < 2.0);
    }
    assert!(good);
}
/// What the maker's calibration of 1978 measures, as volts from top to bottom. None of it is fitted but the longest period.
#[test]
fn it_is_calibrated_as_the_maker_says() {
    let at = |hz: f64, volts: f64, time: f64, i: usize| { let mut play = inside(Settings { feedback: 0.0, time, ..Settings::default() }); 2.0 * bench::harmonics::<1>(RATE, hz, volts, 1.0, |x| play(x)[i])[0] };
    let small = at(250.0, 0.25, 0.04, 2);
    println!("0.5 V at pin 6 make {small:.2} V at pin 7: 0.95 to 1.4 asked");
    assert!((0.95..1.4).contains(&small));
    let chip = [250.0, 900.0, 2500.0, 3800.0, 5000.0].map(|hz| at(hz, 0.21, 0.04, 3));
    println!("at the first chip {:.2?} V at 250, 900, 2500, 3800 and 5000 Hz: 1.5, 1.5, 2, 1.5 and far less asked", chip.map(|v| 1.5 * v / chip[0]));
    assert!(chip.iter().zip([1.5, 1.5, 2.0, 1.5]).all(|(v, w)| (1.5 * v / chip[0] - w).abs() < 0.15) && chip[4] < 0.7 * chip[0]);
    for (time, asked) in [(TIMES[1], [0.0, -3.0]), (TIMES[0], [3.0, f64::NAN])] {
        let low = at(250.0, 0.21, time, 4);
        let y = [2500.0, 3200.0].map(|hz| db(at(hz, 0.21, time, 4) / low));
        println!("after the chips, DELAY at {time} s: {y:+.1?} dB at 2.5 and 3.2 kHz; {asked:?} asked");
        assert!(y.iter().zip(asked).all(|(y, a)| a.is_nan() || (y - a).abs() < 2.0));
    }
    // as loud at pins 14 and 15 as at pin 7, and 0.6 to 0.8 V at pin 10 for 1.0 there
    let [after, big] = [4, 5].map(|i| at(250.0, 0.177, 0.04, i));
    println!("{after:.2} V at pins 14 and 15 against {:.2} at pin 7, and {big:.2} at pin 10", at(250.0, 0.177, 0.04, 2));
    assert!((after - 1.0).abs() < 0.03 && (0.6..0.8).contains(&big) && (after / at(250.0, 0.177, 0.04, 2) - 1.0).abs() < 0.05);
    let ends = [105.6e3, 5.6e3].map(|o| 1e6 * clock::period(o, clock::middle(0.0)));
    println!("the clock's periods: {ends:.1?} us; 120 to 140 and 8 to 10 asked");
    assert!((120.0..140.0).contains(&ends[0]) && (8.0..10.0).contains(&ends[1]));
}
/// The slow oscillator: rates and volts as `slow` prints them, and the swing of the period with everything up and DELAY in the middle, which the calibration has at about 10 %.
#[test]
fn the_clock_is_moved_as_in_ngspice() {
    for (vibrato, hertz, low, high) in [(false, 0.7256, 1.1920, 2.7801), (true, 4.3064, 1.3260, 2.6433)] {
        let mut slow = Slow::new(1.0);
        let step = KNOT as f64 / RATE;
        for _ in 0..30_000 { slow.next(1.0, vibrato, step); }
        let v: Vec<f64> = (0..60_000).map(|_| slow.next(1.0, vibrato, step)).collect();
        let ups: Vec<usize> = (1..v.len()).filter(|i| v[i - 1] < 2.0 && v[*i] >= 2.0).collect();
        let rate = (ups.len() - 1) as f64 / ((ups[ups.len() - 1] - ups[0]) as f64 * step);
        let ends = v.iter().fold([f64::MAX, f64::MIN], |e, v| [e[0].min(*v), e[1].max(*v)]);
        let [long, short] = ends.map(|v| clock::period(55.6e3, v));
        println!("vibrato {vibrato}: {rate:.3} Hz, {ends:.3?} V; ngspice {hertz}, {low} and {high}; the period goes from {:.1} to {:.1} us, {:.1} %", 1e6 * long, 1e6 * short, 200.0 * (long - short) / (long + short));
        assert!((rate / hertz - 1.0).abs() < 0.01 && (ends[0] - low).abs() < 0.06 && (ends[1] - high).abs() < 0.06);
        assert!((0.06..0.13).contains(&(2.0 * (long - short) / (long + short))));
    }
}
/// A sound comes back after the time that DELAY says, in the middle of the chorus's swing too. The rounds after it are `its_repeats_are_the_circuits`.
#[test]
fn it_repeats_on_time() {
    let (mut noise, mut good) = (crate::Noise::new(7), true);
    for (time, depth) in [(0.040, 0.0), (0.1, 0.0), (0.317, 0.0), (0.520, 0.0), (0.317, 0.3), (0.1, 1.0)] {
        let s = Settings { time, depth, blend: 1.0, feedback: 0.5, ..Settings::default() };
        // steady noise, as the compander makes the beginning of a sound much louder
        let x: Vec<f32> = (0..200_000).map(|_| 0.1 * noise.next()).collect();
        let [y, _] = through(&mut ChipEcho::new(48e3), &s, &x);
        let about = (time * 48e3) as usize;
        // at twelve places of the sweep, and their mean
        let late: Vec<f64> = (0..12).map(|part| {
            let from = 48_000 + part * 5512;
            let alike = |by: usize| (from..from + 9600).step_by(if depth > 0.0 { 3 } else { 1 }).map(|i| x[i] * y[i + by]).sum::<f32>().abs();
            (about * 85 / 100..about * 115 / 100 + 60).max_by(|a, b| alike(*a).total_cmp(&alike(*b))).unwrap() as f64 / 48e3
        }).collect();
        let mean = late.iter().sum::<f64>() / late.len() as f64;
        println!("{time} s, depth {depth}: {:.2} ms", 1e3 * mean);
        // the filters take some 0.4 ms
        good &= (-0.1e-3..0.6e-3 + 0.015 * depth as f64 * time).contains(&(mean - time));
    }
    assert!(good);
}
/// The dry sound the same way up as it came, and as loud with LEVEL at 0 dB; the foot switch leaves it alone; and apart, left has it alone.
#[test]
fn the_dry_sound_is_as_it_came() {
    let x = sine(48e3, 300.0, 0.25, 0.3);
    for s in [Settings { blend: 0.0, ..Settings::default() }, Settings { on: false, ..Settings::default() }, Settings { split: true, blend: 1.0, ..Settings::default() }] {
        let [l, r] = through(&mut ChipEcho::new(48e3), &s, &x);
        let along = l.iter().zip(&x).map(|(y, x)| y * x).sum::<f32>() / x.iter().map(|x| x * x).sum::<f32>();
        println!("{s:?}: {along:.3}, right {:.4}", level(&r[..14_000]));
        assert!((along - 1.0).abs() < 0.03 && (s.split || l == r));
    }
}
/// From where on FEEDBACK the echo goes on by itself, judged from the 50th round to the 100th, as after ten a dying one may still grow; and how loud it gets then.
#[test]
fn it_runs_away_where_it_says() {
    let (mut lowest, mut highest) = (1.0f64, 0.0f64);
    for (time, hz) in [(0.045, 250.0), (0.045, 1100.0), (0.045, 2500.0), (0.15, 700.0), (0.15, 1100.0), (0.52, 900.0)] {
        // three rounds full of a tone; then a hundred without
        let rounds = |share: f64| {
            let s = Settings { feedback: turn(share), time, blend: 1.0, ..Settings::default() };
            let round = (time * 48e3) as usize;
            let mut x = sine(48e3, hz, 0.1, 3.0 * time);
            x.resize(103 * round, 0.0);
            let [y, _] = through(&mut ChipEcho::new(48e3), &s, &x);
            let at = |k: usize| level(&y[(k + 2) * round..(k + 3) * round]);
            (at(50), at(100), most(&y))
        };
        let (mut dies, mut lives) = (0.6, 0.8);
        for _ in 0..4 {
            let share = 0.5 * (dies + lives);
            let (half, end, _) = rounds(share);
            if end > 0.95 * half && end > 1e-4 { lives = share } else { dies = share }
        }
        let (_, loud, top) = rounds(1.0);
        println!("{time} s, {hz} Hz: from {dies:.3} to {lives:.3} of the resistance, {:.0} % of the turn; all the way up it settles at {:.1} dBFS rms and {:.1} at its tops", 100.0 * turn(lives), db(loud), db(top as f64));
        assert!(loud > 0.3 && top < 4.0);
        (lowest, highest) = (lowest.min(lives), highest.max(dies));
    }
    println!("from {lowest:.3} to {highest:.3}; the host is told {ONSET}");
    assert!(lowest > ONSET as f64 && highest < ONSET as f64 + 0.08);
}
/// The host is told when nothing more comes, and then the machine rests.
#[test]
fn it_ends_when_it_says() {
    for (share, time, depth) in [(0.0, 0.3, 0.0), (0.2, 0.3, 0.0), (0.5, 0.15, 0.0), (0.5, 0.52, 0.0), (0.62, 0.15, 1.0), (0.66, 0.05, 0.0)] {
        let s = Settings { feedback: turn(share), time, depth, blend: 1.0, ..Settings::default() };
        let mut it = ChipEcho::new(48e3);
        through(&mut it, &s, &sine(48e3, 900.0, 0.3, 2.0));
        let tail = it.tail_s().unwrap();
        let [y, _] = through(&mut it, &s, &vec![0.0; ((tail + 1.0) * 48e3) as usize]);
        let loud = most(&y[..4800]);
        // when it is 60 dB down, as a share of the tail
        let gone = y.iter().rposition(|y| y.abs() > 1e-3 * loud).unwrap_or(0) as f32 / 48e3 / tail;
        println!("{share} at {time} s, depth {depth}: a tail of {tail:.1} s, 60 dB down after {gone:.2} of it; {:.0} dB left", db((most(&y[(tail * 48e3) as usize..]) / loud) as f64));
        assert!(most(&y[(tail * 48e3) as usize..]) < 3e-4 * loud && gone > 0.2);
    }
    assert!(ChipEcho { settings: Settings { feedback: 1.0, ..Settings::default() }, ..ChipEcho::new(48e3) }.tail_s().is_none());
}
/// After a clear it is as a new one to the bit, whatever was played; after a long silence too, but for the slow oscillator, which goes on; and the blocks' size doesn't matter.
#[test]
fn it_starts_again_as_a_new_one() {
    let (x, s) = (sine(48e3, 440.0, 0.4, 0.6), Settings { depth: 0.5, split: true, ..Settings::default() });
    let new = through(&mut ChipEcho::new(48e3), &s, &x);
    let mut it = ChipEcho::new(48e3);
    let loud = Settings { level: 10.0, feedback: 1.0, blend: 1.0, time: 0.05, depth: 1.0, vibrato: true, on: false, split: false };
    through(&mut it, &loud, &x);
    it.clear();
    assert!(through(&mut it, &s, &x) == new);

    let dry = Settings { depth: 0.0, ..s };
    let new = through(&mut ChipEcho::new(48e3), &dry, &x);
    it.clear();
    through(&mut it, &Settings { feedback: 0.3, ..loud }, &x);
    through(&mut it, &Settings { feedback: 0.3, ..loud }, &vec![0.0; 10 * 48_000]);
    assert!(it.resting);
    assert!(through(&mut it, &dry, &x) == new);

    let (mut l, mut r) = (x.clone(), x.clone());
    let mut it = ChipEcho::new(48e3);
    for (l, r) in l.chunks_mut(37).zip(r.chunks_mut(37)) { it.process(&dry, l, r) }
    assert!([l, r] == new);
}
/// While it rests the slow oscillator goes on: a note after it finds the sweep where it would be without.
#[test]
fn the_sweep_goes_on_in_silence() {
    let s = Settings { depth: 1.0, blend: 1.0, feedback: 0.0, time: 0.1, ..Settings::default() };
    let x = sine(48e3, 440.0, 0.3, 0.5);
    let play = |between: f64| {
        let mut it = ChipEcho::new(48e3);
        through(&mut it, &s, &x);
        through(&mut it, &s, &sine(48e3, 440.0, between, 5.0));
        (it.resting, through(&mut it, &s, &x)[0].clone())
    };
    let ((rested, a), (awake, b)) = (play(0.0), play(1e-5));
    let off = a[7000..].iter().zip(&b[7000..]).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    println!("{rested}, {awake}: {off:.4} apart of {:.2}", most(&b));
    assert!(rested && !awake && off < 0.1 * most(&b));
}
#[test]
fn a_microvolt_is_not_heard() {
    for feedback in [0.0, 0.6] {
        let play = |nudge: f32| {
            let x: Vec<f32> = sine(48e3, 110.0, 0.3, 2.0).iter().enumerate().map(|(i, x)| x + if i % 2 == 0 { nudge } else { 0.0 }).collect();
            through(&mut ChipEcho::new(48e3), &Settings { feedback, time: 0.1, depth: 0.5, ..Settings::default() }, &x)[0].clone()
        };
        let far = play(0.0).iter().zip(play(1e-6)).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("{feedback}: {far:.1e}");
        assert!(far < 3e-5);
    }
}
/// Noise far too loud, alike at both sides or not, every knob jumping, the loudest samples that are let in, at every rate: it stays within bounds, and `clear` puts it to rest.
#[test]
fn nothing_throws_it_off() {
    for (sr, loud) in [(22_050.0, 30.0), (48_000.0, 30.0), (48_000.0, 1e3), (192_000.0, 30.0)] {
        let mut it = ChipEcho::new(sr);
        let mut noise = crate::Noise::new(3);
        let mut top = 0.0f32;
        for i in 0..2000 {
            let mut x: Vec<f32> = (0..64).map(|_| loud * noise.next()).collect();
            let mut y: Vec<f32> = if i % 200 < 100 { x.clone() } else { (0..64).map(|_| loud * noise.next()).collect() };
            if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
            let mut any = || 0.5 + 0.5 * noise.next();
            let s = Settings { level: 10.22 * any(), blend: any(), feedback: any(), time: 0.6 * any() as f64, depth: any(), vibrato: any() > 0.5, on: any() > 0.2, split: any() > 0.5 };
            it.process(&s, &mut x, &mut y);
            assert!(x.iter().chain(&y).all(|x| x.is_finite()));
            top = top.max(most(&x)).max(most(&y));
        }
        println!("{sr} Hz, {loud:.0e}: at most {top:.1} times full scale");
        // the amplifiers stop at 3.4 times full scale; the filters on the way down make more of such a noise
        assert!(top < 12.0);
        it.clear();
        assert!(most(&through(&mut it, &Settings::default(), &vec![0.0; 48_000])[0]) < 2e-5);
    }
}
/// Knobs and switches are silent by themselves, and under a tone they bend its wave not much more sharply than it is bent anyway.
#[test]
fn the_knobs_do_not_click() {
    let sharp = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
    type Turn = fn(usize, &mut Settings);
    let turns: [(&str, Turn); 9] = [
        ("LEVEL", |i, s| s.level = [1.0, 2.0, 0.5][i % 3]), ("BLEND", |i, s| s.blend = [0.5, 1.0, 0.0][i % 3]), ("FEEDBACK", |i, s| s.feedback = [0.4, 0.7, 0.0][i % 3]),
        ("DELAY", |i, s| s.time = [0.1, 0.13, 0.08][i % 3]), ("DEPTH", |i, s| s.depth = [0.0, 1.0, 0.4][i % 3]), ("chorus / vibrato", |i, s| (s.depth, s.vibrato) = (0.7, i % 2 == 1)),
        ("foot switch", |i, s| s.on = i % 2 == 0), ("OUTPUTS", |i, s| s.split = i % 2 == 1), ("nothing", |_, _| ()),
    ];
    let mut good = true;
    for (hz, least) in [(110.0, 9.0), (440.0, 3.5), (2000.0, 3.0)] {
        for (name, turn) in turns {
            let play = |x: &[f32], turned: bool| {
                let mut it = ChipEcho::new(48e3);
                let mut out = [vec![], vec![]];
                for (i, x) in x.chunks(4800).enumerate() {
                    let mut s = Settings { time: 0.1, ..Settings::default() };
                    if turned { turn(i, &mut s) }
                    for (o, y) in out.iter_mut().zip(through(&mut it, &s, x)) { o.extend(y) }
                }
                out
            };
            let silent = play(&[0.0; 48_000], true).iter().map(|y| most(y)).fold(0.0f32, f32::max);
            let tone = sine(48e3, hz, 0.1, 2.0);
            // a knob that makes it louder bends it more: that is the yardstick
            let (still, moved) = (play(&tone, false), play(&tone, true));
            for side in 0..2 {
                let louder = (most(&moved[side][9600..]) / most(&still[side][9600..])).max(1.0);
                let times = sharp(&moved[side][9600..]) / sharp(&still[side][9600..]) / louder;
                if name != "nothing" && side == 0 || times > 1.5 { println!("{hz} Hz, side {side}, {name}: {times:.1} times, {louder:.1} times louder; silence {silent:.1e}") }
                good &= silent < 2e-5 && times < least;
            }
        }
    }
    assert!(good);
}
/// Overtones above half the rate come back somewhere else: a loud, high tone into LEVEL all the way up, the dry sound and the echo; the loudest of them that can be heard and is no harmonic.
#[test]
fn bending_folds_little_back() {
    let mut good = true;
    for (hz, gain, volts) in [(3010.0, 1.0, 0.25), (3010.0, 3.0, 0.5), (3010.0, 10.0, 0.5), (5010.0, 10.0, 0.5)] {
        let mut tone = 0.0;
        for (name, blend) in [("dry", 0.0), ("echo", 1.0)] {
            let s = Settings { level: gain, blend, feedback: 0.0, time: 0.04, ..Settings::default() };
            // against the dry sound, as the echo of so high a tone is soft by itself
            let y: Vec<f64> = through(&mut ChipEcho::new(48e3), &s, &sine(48e3, hz, volts, 1.5))[0][24_000..].iter().map(|y| *y as f64).collect();
            let at = |f: f64| { let s = y.iter().enumerate().fold([0.0; 2], |s, (i, y)| { let (a, b) = (TAU * (f * i as f64 / 48e3).fract()).sin_cos(); [s[0] + y * a, s[1] + y * b] }); 2.0 * s[0].hypot(s[1]) / 48e3 };
            // every tenth hertz: all harmonics and their mirrors lie on it
            if blend == 0.0 { tone = at(hz) }
            let worst = (10..2000).map(|k| 10.0 * k as f64).filter(|f| (f / hz).fract() > 1e-6).map(|f| (f, at(f))).fold((0.0, 0.0), |m, x| if x.1 > m.1 { x } else { m });
            println!("{hz} Hz, {volts} at LEVEL {gain}, {name}: the loudest is {:.0} Hz, {:.1} dB below the tone", worst.0, -db(worst.1 / tone));
            // the echo of a tone near half the chips' clock has images of its own, as in the original; here the clock is at 102 kHz
            good &= worst.1 / tone < if gain > 5.0 { 0.01 } else { 0.002 };
        }
    }
    assert!(good);
}
/// At the usual rates it is as loud as at 48 kHz.
#[test]
fn other_rates_agree() {
    for hz in [110.0, 1000.0, 3000.0] {
        let play = |sr: f64| { let y = through(&mut ChipEcho::new(sr as f32), &Settings { time: 0.1, blend: 0.7, feedback: 0.3, ..Settings::default() }, &sine(sr, hz, 0.1, 2.0)); db(level(&y[0][sr as usize..])) };
        let at_48 = play(48e3);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            println!("{hz} Hz at {sr}: {:+.2} dB from 48 kHz", play(sr) - at_48);
            assert!((play(sr) - at_48).abs() < 0.5);
        }
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    let chord: Vec<f32> = (0..96_000).map(|i| [110.0, 164.8, 220.0, 277.2].iter().map(|hz| (hz * i as f32 / 48e3).fract() * 0.5 - 0.25).sum::<f32>()).collect();
    for sr in [48e3, 96e3, 192e3] {
        for (name, x, loud, time) in [("silence", &noise, 0.0, 0.3), ("chord", &chord, 0.4, 0.3), ("chord, shortest", &chord, 0.4, 0.04), ("noise", &noise, 1.0, 0.3), ("far too loud", &noise, 30.0, 0.3)] {
            let (mut it, s) = (ChipEcho::new(sr), Settings { time, depth: 0.5, ..Settings::default() });
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let (mut l, mut r) = ([0.0; 256], [0.0; 256]); for (i, x) in x.iter().enumerate() { (l[i], r[i]) = (loud * x, loud * x) } let t = std::time::Instant::now(); it.process(&s, &mut l, &mut r); std::hint::black_box(l); t.elapsed().as_secs_f64() * sr as f64 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{sr} Hz, {name}: {:.1} % of a core at a quarter of the blocks, {:.1} at half", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2]);
        }
    }
}
