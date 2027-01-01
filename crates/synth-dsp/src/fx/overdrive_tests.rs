use super::*;
use crate::{bench, steps::Steps};
use std::f64::consts::TAU;

const NAMES: [&str; 3] = ["1979", "1982", "uneven"];

/// The four files are the circuit's lists of sums as code, the same for all versions. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp overdrive::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    for i in 0..3 {
        for (name, of) in [("input", (|p| p.input) as fn(Path) -> Steps<2>), ("clip", |p| p.clip), ("tone", |p| p.tone), ("output", |p| p.output)] {
            bench::code_is_current(&format!("{}/src/fx/overdrive_code/{name}.rs", env!("CARGO_MANIFEST_DIR")), "overdrive_circuit.rs", |rate| of(Path::new(i, rate)));
        }
    }
}
/// `scripts/overdrive_circuit.py wiring` asks for them, and compares them with its own.
#[test]
fn netlist_0() { bench::hand_over(&circuit::netlist(0, [0.5, 0.5, 1.0])) }
#[test]
fn netlist_1() { bench::hand_over(&circuit::netlist(1, [0.5, 0.5, 1.0])) }
#[test]
fn netlist_2() { bench::hand_over(&circuit::netlist(2, [0.5, 0.5, 1.0])) }
/// `scripts/fxmatch.py` plays it by this.
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = Path::new(job.knob("version") as usize, job.rate);
        path.turn([job.knob("drive"), job.knob("tone"), 1.0]);
        move |volts| path.process([volts; 2])[0]
    });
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
fn through(r: &mut Overdrive, v: [f32; 4], x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    r.run(&v, &mut l, &mut right);
    l
}
/// The numbers are those that `scripts/overdrive_circuit.py tested` prints.
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    let mut far = 0;
    let (mut soft, mut loudest, mut harmonic) = ([0.0f64; 2], 0.0f64, 0.0f64);
    // version, DRIVE, TONE and LEVEL; dB
    for (i, drive, tone, level, theirs) in [
        (0, 0.0, 1.0, 1.0, [-3.37, 3.92, 12.29, 19.67, 19.65, 14.04]),
        (0, 0.5, 0.5, 0.5, [-7.7, 3.05, 11.61, 15.06, 9.13, 0.46]),
        (0, 1.0, 0.0, 1.0, [9.0, 21.34, 28.95, 28.96, 21.62, 11.42]),
        (1, 0.0, 1.0, 1.0, [-3.22, 4.03, 12.4, 19.78, 19.75, 14.15]),
        (1, 0.5, 0.5, 0.5, [-7.5, 3.22, 11.77, 15.22, 9.28, 0.62]),
        (1, 1.0, 0.0, 1.0, [9.15, 21.45, 29.05, 29.06, 21.73, 11.52]),
        (2, 0.0, 1.0, 1.0, [-14.48, -3.13, 6.83, 15.37, 13.15, 4.84]),
        (2, 0.5, 0.5, 0.5, [-7.64, 10.55, 21.06, 25.81, 20.63, 11.17]),
        (2, 1.0, 0.0, 1.0, [3.4, 21.32, 30.39, 30.45, 22.99, 13.85]),
    ] {
        for (hz, theirs) in [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0].into_iter().zip(theirs) {
            let mut path = Path::new(i, RATE);
            path.turn([drive, tone, level]);
            let [first] = bench::harmonics(RATE, hz, 1e-5, 1.0, |x| path.process([x; 2])[0]);
            let ours = db(first * 1e5);
            println!("{}, {drive} {tone} {level}, {hz} Hz: {ours:.2} dB, ngspice {theirs}", NAMES[i]);
            let high = (hz > 5e3) as usize;
            soft[high] = soft[high].max((ours - theirs).abs());
            // the steps bend the highest treble a little
            far += ((ours - theirs).abs() > [0.05, 0.2][high]) as usize;
        }
    }
    // version, DRIVE, TONE, hertz and volts in, LEVEL up; volts of the first harmonic, and the second to the fifth below it
    for (i, drive, tone, hz, volts, theirs) in [
        (0, 0.0, 1.0, 440.0, 0.30, [0.6617, -54.3, -14.4, -61.4, -21.9]),
        (0, 0.5, 0.5, 110.0, 0.30, [0.4684, -53.2, -15.8, -57.7, -24.3]),
        (0, 0.5, 1.0, 1000.0, 0.10, [0.5674, -54.1, -14.9, -60.2, -23.7]),
        (0, 1.0, 1.0, 440.0, 0.03, [0.3729, -43.4, -12.1, -45.9, -19.4]),
        (0, 1.0, 1.0, 1000.0, 1.00, [1.5560, -41.7, -20.0, -57.8, -27.5]),
        (0, 1.0, 0.5, 3000.0, 0.30, [0.2081, -61.7, -23.8, -74.8, -33.5]),
        (0, 1.0, 1.0, 5000.0, 1.00, [1.0259, -47.5, -27.0, -65.3, -36.4]),
        (1, 0.0, 1.0, 440.0, 0.30, [0.6703, -59.6, -14.4, -64.4, -21.9]),
        (1, 0.5, 0.5, 110.0, 0.30, [0.4746, -56.1, -15.8, -59.0, -24.3]),
        (1, 0.5, 1.0, 1000.0, 0.10, [0.5747, -57.1, -14.9, -62.2, -23.7]),
        (1, 1.0, 1.0, 440.0, 0.03, [0.3776, -43.7, -12.1, -46.1, -19.4]),
        (1, 1.0, 1.0, 1000.0, 1.00, [1.5836, -49.6, -20.1, -62.6, -27.6]),
        (1, 1.0, 0.5, 3000.0, 0.30, [0.2107, -65.3, -23.8, -76.1, -33.5]),
        (1, 1.0, 1.0, 5000.0, 1.00, [1.0402, -53.3, -27.0, -70.8, -36.4]),
        (2, 0.0, 1.0, 440.0, 0.30, [0.6719, -18.5, -18.1, -30.3, -33.4]),
        (2, 0.5, 0.5, 110.0, 0.30, [0.4494, -24.4, -13.4, -29.4, -20.3]),
        (2, 0.5, 1.0, 1000.0, 0.10, [0.7504, -28.5, -16.1, -37.3, -25.5]),
        (2, 1.0, 1.0, 440.0, 0.03, [0.4683, -21.2, -11.6, -26.8, -19.7]),
        (2, 1.0, 1.0, 1000.0, 1.00, [1.6843, -37.9, -20.3, -48.4, -29.2]),
        (2, 1.0, 0.5, 3000.0, 0.30, [0.2354, -39.0, -23.5, -50.6, -33.2]),
        (2, 1.0, 1.0, 5000.0, 1.00, [0.7282, -44.1, -28.8, -58.8, -40.6]),
    ] {
        let mut path = Path::new(i, RATE);
        path.turn([drive, tone, 1.0]);
        let y: [f64; 5] = bench::harmonics(RATE, hz, volts, 1.0, |x| path.process([x; 2])[0]);
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        // as a share of the first, which is what is heard of them
        let share = |x: f64| 10f64.powf(x / 20.0);
        let off = ours.iter().zip(&theirs[1..]).fold(0.0f64, |m, (a, b)| m.max(100.0 * (share(*a) - share(*b)).abs()));
        println!("{}, {drive} {tone}, {hz} Hz, {volts} V: {:.4} {ours:.1?}, ngspice {theirs:?}, off {:.2} %, the others by {off:.3} % of it, {:?}", NAMES[i], y[0], 100.0 * (y[0] / theirs[0] - 1.0), path.troubles());
        assert_eq!(path.troubles()[1], 0);
        (loudest, harmonic) = (loudest.max((y[0] / theirs[0] - 1.0).abs()), harmonic.max(off));
        far += ((y[0] / theirs[0] - 1.0).abs() > 0.005 || off > 0.3) as usize;
    }
    println!("at most: small sounds {:.3} dB up to 3 kHz and {:.3} at 8; first harmonics {:.2} %, the others by {harmonic:.3} % of it", soft[0], soft[1], 100.0 * loudest);
    assert_eq!(far, 0);
}
/// Solved in four pieces it is what it is in one: loud, soft, and noisy, and a second after something far too loud. The clipper's steady volts are only taken out where nobody hears them.
#[test]
fn four_pieces_are_the_whole() {
    for i in 0..3 {
        for turned in [[0.0, 1.0, 1.0], [0.6, 0.4, 0.5], [1.0, 0.0, 1.0]] {
            let (mut path, mut one) = (Path::new(i, RATE), circuit::in_one(i, turned, RATE));
            path.turn(turned);
            path.settle();
            let mut noise = crate::Noise::new(5);
            let off = (0..RATE as usize).fold(0.0f64, |m, k| {
                let x = 0.6 * (TAU * 196.0 * k as f64 / RATE).sin() + 0.3 * noise.next() as f64;
                one.input(0, 0, x);
                one.process();
                m.max((path.process([x; 2])[0] - one.output(0)[0]).abs())
            });
            let ends = (0..2 * RATE as usize).fold([0.0; 2], |_, k| {
                let x = if k < RATE as usize { 3.0 * (TAU * 110.0 * k as f64 / RATE).sin() } else { 0.0 };
                one.input(0, 0, x);
                one.process();
                [path.process([x; 2])[0], one.output(0)[0]]
            });
            println!("{}, {turned:?}: {off:.1e} V apart; after 3 V {:.2e} and {:.2e}", NAMES[i], ends[0], ends[1]);
            assert!(off < 3e-4 && (ends[0] - ends[1]).abs() < 2e-4 && one.missed == 0);
        }
    }
}
/// What keeps DRIVE from thumping: the clipper's output rests elsewhere at each place of the knob, and that never gets out.
#[test]
fn drive_does_not_thump() {
    for i in 0..3 {
        let mut path = Path::new(i, RATE);
        path.turn([0.0, 0.5, 1.0]);
        for _ in 0..9600 { path.process([0.0; 2]); }
        let before = path.clip.output(0)[0];
        path.turn([1.0, 0.5, 1.0]);
        let ours = (0..19_200).fold(0.0f64, |m, _| m.max(path.process([0.0; 2])[0].abs()));
        let moved = path.clip.output(0)[0] - before;
        println!("{}: turned all the way at once, {ours:.1e} V at the jack; the clipper's output moves by {:.1} mV", NAMES[i], 1e3 * moved);
        assert!(ours < 1e-3 && moved.abs() > 5e-3);
    }
}
/// The code and the lists say the same to the last bit, and opening a diode at once changes no more than the rounds leave open.
#[test]
fn code_lists_and_short_cuts_agree() {
    let play = |version: usize, change: fn(&mut Steps<2>)| {
        let mut path = Path::new(version, RATE);
        for s in [&mut path.input, &mut path.clip, &mut path.tone, &mut path.output] { change(s) }
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..48_000).map(|i| {
            if i % 4800 == 0 { path.turn([i as f64 / 48e3, 1.0 - i as f64 / 48e3, 0.8]) }
            path.process([(TAU * 147.0 * i as f64 / RATE).sin(), 0.3 * noise.next() as f64])
        }).collect();
        (y, path.troubles()[1])
    };
    let far = |a: &[[f64; 2]], b: &[[f64; 2]]| a.iter().flatten().zip(b.iter().flatten()).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    for i in 0..3 {
        let (code, missed) = play(i, |_| ());
        assert!(missed == 0 && code == play(i, |s| s.by_lists()).0);
        let other = far(&code, &play(i, |s| s.opens_at(1e-6)).0);
        println!("{}: opened elsewhere {other:.1e} V", NAMES[i]);
        assert!(other < 1e-3);
    }
}
#[test]
fn a_microvolt_is_not_heard() {
    for i in 0..3 {
        for drive in [0.0, 0.5, 1.0] {
            let play = |nudge: f64| {
                let mut path = Path::new(i, RATE);
                path.turn([drive, 1.0, 1.0]);
                (0..96_000).map(|i| path.process([0.3 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
            };
            let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
            println!("{}, drive {drive}: {most:.1e} V", NAMES[i]);
            assert!(most < 1e-4);
        }
    }
}
/// Noise far too loud, of which the effect lets four times full scale in, the knobs and the version jumping, and the loudest samples that are let in: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut r = Overdrive::new(48_000.0);
    let mut noise = crate::Noise::new(3);
    for i in 0..200 {
        let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
        // half of the time the version changes as it would by hand, and half of the time all jumps
        if i % 40 < 20 { r.hands = None }
        let [a, b, c] = std::array::from_fn(|_| 0.5 + 0.5 * noise.next());
        r.run(&[a, b, c, ((i / 3) % 3) as f32], &mut x, &mut y);
        assert!(x.iter().chain(&y).all(|x| x.abs() < 10.0));
    }
    let troubles: Vec<_> = r.paths.iter().map(|p| p.troubles()).collect();
    println!("strayed and missed: {troubles:?}");
    assert!(troubles.iter().all(|t| t[1] == 0));
    r.clear();
    for i in 0..3 {
        let rest = most(&through(&mut r, [1.0, 0.5, 1.0, i as f32], &[0.0; 9600]));
        println!("at rest {rest:.1e}");
        assert!(rest < 1e-6);
    }
}
/// A knob by itself makes no sound, and a host's coarse steps add little to what a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    let turn = |x: &[f32], which: usize, block: usize| {
        let mut r = Overdrive::new(48e3);
        let mut out = vec![];
        for (i, x) in x.chunks(block).enumerate() {
            let mut v = [0.5, 0.5, 0.5, 0.0];
            v[which] = 0.5 - 0.5 * (TAU as f32 * 2.0 * (i * block) as f32 / 48e3).cos();
            out.extend(through(&mut r, v, x));
        }
        out
    };
    for which in 0..3 {
        let silent = most(&turn(&[0.0; 48_000], which, 480));
        let tone = sine(48e3, 440.0, 0.1, 1.0);
        let (stepped, smooth) = (turn(&tone, which, 512), turn(&tone, which, 1));
        let off: Vec<f32> = stepped[4800..].iter().zip(&smooth[4800..]).map(|(a, b)| a - b).collect();
        // the steps come later than the hand by up to a block; what clicks would be are the quickest changes
        let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
        println!("knob {which}: silence {silent:.1e}; a tone {:.1} dB off a smooth hand's, bends {:.3} against {:.3}", rms(&off) - rms(&smooth[4800..]), quick(&stepped[4800..]), quick(&smooth[4800..]));
        assert!(silent < 1e-5 && quick(&stepped[4800..]) < 1.1 * quick(&smooth[4800..]));
    }
}
/// From any version to any other, in silence and in the middle of a tone that clips: no corner sharper than the two sounds have by themselves, and afterwards it is
/// the version that was asked for.
#[test]
fn another_version_comes_without_a_click() {
    let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
    let tone = sine(48e3, 220.0, 0.1, 1.5);
    let v = |i: usize| [0.7, 0.8, 1.0, i as f32];
    let alone: Vec<Vec<f32>> = (0..3).map(|i| through(&mut Overdrive::new(48e3), v(i), &tone)).collect();
    for from in 0..3 {
        for to in 0..3 {
            if from == to { continue }
            let mut r = Overdrive::new(48e3);
            // in the middle of a block of the host's, which a host's change isn't, and at any place of the wave
            let at = 24_000 + 37 * from + 11 * to;
            let mut y = through(&mut r, v(from), &tone[..at]);
            y.extend(through(&mut r, v(to), &tone[at..]));
            let corners = [quick(&alone[from][4800..]), quick(&alone[to][4800..])];
            let ends: Vec<f32> = y[60_000..].iter().zip(&alone[to][60_000..]).map(|(a, b)| a - b).collect();
            let mut silent = Overdrive::new(48e3);
            let mut z = through(&mut silent, v(from), &[0.0; 4800]);
            z.extend(through(&mut silent, v(to), &[0.0; 9600]));
            println!("{} to {}: corner {:.4}, by themselves {corners:.4?}; at the end {:.1} dB from it; in silence {:.1e}", NAMES[from], NAMES[to], quick(&y[4800..]), rms(&ends) - rms(&alone[to][60_000..]), most(&z));
            assert!(quick(&y[4800..]) < 1.05 * corners[0].max(corners[1]) && most(&z) < 2e-6 && r.now == to);
            assert!(rms(&ends) - rms(&alone[to][60_000..]) < -30.0);
        }
    }
    // asked for another one while it is still crossing over: it finishes, and then goes there
    let mut r = Overdrive::new(48e3);
    let mut y = vec![];
    for (i, x) in tone.chunks(480).enumerate() { y.extend(through(&mut r, v(if i < 20 { 0 } else { (i / 2) % 3 }), x)) }
    let least = alone.iter().map(|x| quick(&x[4800..])).fold(0.0, f32::max);
    println!("turned round and round: corner {:.4}, the sharpest by itself {least:.4}", quick(&y[4800..]));
    assert!(quick(&y[4800..]) < 1.05 * least);
}
/// A knob that moves while nothing plays is there when the next note comes, and so is another version.
#[test]
fn it_moves_in_silence() {
    let first = |before: [f32; 4]| {
        let mut slot = Slot::new(&INFO, 48e3);
        let mut play = |v: [f32; 4], mut x: Vec<f32>| { let mut r = x.clone(); slot.process(true, &v, &mut x, &mut r); x };
        play(before, sine(48e3, 440.0, 0.1, 0.5));
        play(before, vec![0.0; 240_000]);
        play([0.5, 0.9, 0.2, 2.0], vec![0.0; 24_000]);
        rms(&play([0.5, 0.9, 0.2, 2.0], sine(48e3, 440.0, 0.1, 0.02)))
    };
    let there = first([0.5, 0.9, 0.2, 2.0]);
    for before in [[1.0, 0.0, 1.0, 2.0], [1.0, 0.0, 1.0, 0.0]] {
        let moved = first(before);
        println!("moved in silence {moved:.3} dB, there all the time {there:.3}");
        // the diodes' capacitors keep some of their charge for seconds
        assert!((moved - there).abs() < 0.2);
    }
}
/// At the usual rates a tone comes out as loud as at 48 kHz. By itself, as more of its harmonics fit under a higher rate.
#[test]
fn other_rates_agree() {
    for (hz, loud, v) in [(110.0, 0.3, [1.0, 0.5, 1.0, 0.0]), (1000.0, 0.1, [0.5, 1.0, 1.0, 1.0]), (5000.0, 0.3, [1.0, 1.0, 1.0, 2.0]), (3000.0, 0.01, [1.0, 1.0, 1.0, 0.0])] {
        let play = |sr: f64| { let y = through(&mut Overdrive::new(sr as f32), v, &sine(sr, hz, loud, 1.0));
            let half = y.len() / 2;
            let (a, b) = y[half..].iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let (s, c) = (TAU * hz * i as f64 / sr).sin_cos(); (a + *x as f64 * s, b + *x as f64 * c) });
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
/// The worst that it can be asked for: DRIVE up, and TONE all the way to the treble. `DOUBLINGS=1` or `3` has it at 2 or 8 steps a sample.
#[test]
fn clipping_folds_little_back() {
    let sr = 48e3;
    let mut far = false;
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    for version in [0, 2] {
        for (hz, limit) in [(441.7, -85.0), (1102.0, -65.0), (3110.0, -46.0), (5002.0, -38.0)] {
            for loud in [0.1, 1.0] {
                let y = through(&mut Overdrive::finer(sr as f32, finer), [1.0, 1.0, 1.0, version as f32], &sine(sr, hz, loud, 1.5));
                let y = &y[24_000..72_000];
                let level = |f: f64| {
                    let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let w = 0.5 - 0.5 * (TAU * i as f64 / 48e3).cos(); let (s, c) = (TAU * f * i as f64 / sr).sin_cos(); (a + *x as f64 * w * s, b + *x as f64 * w * c) });
                    db(a.hypot(b).max(1e-9))
                };
                // where the harmonics up to the second image of the circuit's own rate would land
                let folded = (1..(800e3 / hz) as usize).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 20.0 && *x < 20e3 && (x % hz).min(hz - x % hz) > 20.0);
                let (first, folded) = (level(hz), folded.map(|f| (level(f), f)).fold((f64::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a }));
                println!("{}, {hz} Hz at {loud}: folded {:.1} dB at {:.0} Hz", NAMES[version], folded.0 - first, folded.1);
                far |= folded.0 - first > limit;
            }
        }
    }
    assert!(!far);
}
/// The same for bright notes of a synth, saws with DRIVE full: the loudest tone that isn't in the sound, against all that is.
#[test]
#[ignore = "prints what bright notes fold back"]
fn bright_notes_fold_back() {
    let strength = |y: &[f32], hz: usize| {
        let turn = 2.0 * (TAU * hz as f64 / 48e3).cos();
        let (a, b) = y.iter().fold((0.0f64, 0.0f64), |(a, b), y| (*y as f64 + turn * a - b, a));
        a * a + b * b - turn * a * b
    };
    for i in [0, 2] {
        for hz in [1175, 3137] {
            for finer in 1..=3 {
                let mut x = vec![0.0f32; 72_000];
                for k in 1..=20_000 / hz { for (x, s) in x.iter_mut().zip(sine(48e3, (hz * k) as f64, 1.0 / k as f64, 1.5)) { *x += s } }
                let loudest = most(&x);
                for x in &mut x { *x *= 0.7 / loudest }
                let y = through(&mut Overdrive::finer(48e3, finer), [1.0, 0.7, 1.0, i as f32], &x);
                let (own, other): (Vec<usize>, Vec<usize>) = (40..12_000).partition(|f| f % hz == 0);
                let all: f64 = own.iter().map(|f| strength(&y[24_000..], *f)).sum();
                let worst = other.iter().map(|f| strength(&y[24_000..], *f)).fold(0.0, f64::max);
                println!("{}, a saw at {hz} Hz, {} steps: folded {:.0} dB", NAMES[i], 1 << finer, 10.0 * (worst / all).log10());
            }
        }
    }
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for i in 0..3 {
        for (loud, drive) in [(1.0, 0.0), (3.0, 1.0)] {
            let mut r = Overdrive::new(48e3);
            let v = [drive, 0.5, 1.0, i as f32];
            through(&mut r, v, &sine(48e3, 110.0, loud, 1.0));
            let y = through(&mut r, v, &vec![0.0; (TAIL_S * 48e3) as usize]);
            let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
            println!("{}, {loud}, drive {drive}: {}", NAMES[i], (1..=TAIL_S as usize).map(|s| format!("{:.1e} ", left(s as f32))).collect::<String>());
            assert!(left(TAIL_S) < 1e-4);
        }
    }
}
/// What a host's meters show, at a few settings.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..48_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    for i in 0..3 {
        for drive in [0.0, 0.5, 1.0] {
            for loud in [0.1, 1.0] {
                let x: Vec<f32> = x.iter().map(|x| loud * x).collect();
                let y = through(&mut Overdrive::new(48e3), [drive, 0.5, INFO.knobs[2].default, i as f32], &x);
                println!("{}: pink noise at {:.1} dB, drive {drive}: {:+.1} dB, peak {:.2}", NAMES[i], rms(&x), rms(&y) - rms(&x), most(&y));
                // VOLUME starts where music at an ordinary level stays about as loud
                if (i, drive, loud) == (0, 0.5, 1.0) { assert!((rms(&y) - rms(&x)).abs() < 1.5) }
            }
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
        for (version, drive, moving) in [(0, 0.5, false), (0, 1.0, false), (2, 1.0, false), (0, 0.5, true)] {
            let mut r = Overdrive::finer(48e3, finer);
            let mut turn = 0.0f32;
            let x: Vec<f32> = (0..48_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); turn += if moving { 0.05 } else { 0.0 }; std::hint::black_box(through(&mut r, [drive + 0.4 * turn.sin(), 0.5, 0.7, version as f32], x)); t.elapsed().as_secs_f64() * 48e3 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{name} {loud}, {}, drive {drive}, moving {moving}: {:.1} % of a core at a quarter of the blocks, {:.1} at half", NAMES[version], 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2]);
        }
    }
    let start = std::time::Instant::now();
    let r = Overdrive::new(48e3);
    println!("made in {:?}; sums {:?}", start.elapsed(), [&r.paths[0].input, &r.paths[0].clip, &r.paths[0].tone, &r.paths[0].output].map(|s| s.count()));
}
