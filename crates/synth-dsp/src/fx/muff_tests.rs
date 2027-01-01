use super::*;
use crate::{bench, steps::Steps};
use std::f64::consts::TAU;

const NAMES: [&str; 4] = ["triangle", "ram's head", "late 1970s", "green Russian"];

/// `muff_written.rs` is the circuit's list of sums as code, the same for all four versions. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp muff::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    for i in 0..4 { bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/muff_written.rs"), "muff_circuit.rs", |rate| Path::new(i, rate).steps) }
}
/// `scripts/muff_circuit.py wiring` asks for them, and compares them with its own.
#[test]
fn netlist_0() { bench::hand_over(&Path::netlist(0, [0.5, 0.5])) }
#[test]
fn netlist_1() { bench::hand_over(&Path::netlist(1, [0.5, 0.5])) }
#[test]
fn netlist_2() { bench::hand_over(&Path::netlist(2, [0.5, 0.5])) }
#[test]
fn netlist_3() { bench::hand_over(&Path::netlist(3, [0.5, 0.5])) }
/// `scripts/fxmatch.py` plays it by this.
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = Path::new(job.knob("version") as usize, job.rate);
        path.turn([job.knob("sustain"), job.knob("tone")]);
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
fn through(r: &mut Muff, v: [f32; 4], x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    r.run(&v, &mut l, &mut right);
    l
}
/// The numbers are those that `scripts/muff_circuit.py tested` prints.
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    let mut far = 0;
    // version, SUSTAIN and TONE; dB
    for (i, sustain, tone, theirs) in [
        (0, 0.0, 1.0, [-2.87, 19.41, 23.07, 24.85, 13.72, -7.01]),
        (0, 0.5, 0.5, [36.1, 54.87, 56.62, 46.72, 31.65, 9.44]),
        (0, 1.0, 0.0, [44.56, 67.88, 73.39, 64.75, 41.95, 12.36]),
        (1, 0.0, 1.0, [0.14, 15.45, 17.35, 19.63, 9.49, -10.69]),
        (1, 0.5, 0.5, [40.02, 52.32, 52.4, 39.88, 26.28, 5.24]),
        (1, 1.0, 0.0, [49.08, 65.57, 68.97, 59.83, 36.7, 7.14]),
        (2, 0.0, 1.0, [1.68, 17.21, 19.34, 22.5, 13.37, -6.28]),
        (2, 0.5, 0.5, [42.72, 54.1, 54.07, 42.69, 30.3, 9.72]),
        (2, 1.0, 0.0, [54.84, 69.65, 71.19, 62.48, 40.43, 11.5]),
        (3, 0.0, 1.0, [-6.75, 8.82, 10.81, 12.51, 6.52, -10.42]),
        (3, 0.5, 0.5, [33.28, 46.58, 47.17, 38.58, 24.67, 6.14]),
        (3, 1.0, 0.0, [43.11, 60.45, 63.05, 56.81, 38.04, 11.75]),
    ] {
        for (hz, theirs) in [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0].into_iter().zip(theirs) {
            let mut path = Path::new(i, RATE);
            path.turn([sustain, tone]);
            let [first] = bench::harmonics(RATE, hz, 1e-6, 1.0, |x| path.process([x; 2])[0]);
            let ours = db(first * 1e6);
            println!("{}, {sustain} {tone}, {hz} Hz: {ours:.2} dB, ngspice {theirs}", NAMES[i]);
            // four steps a sample bend the highest treble a little
            far += ((ours - theirs).abs() > if hz > 5e3 { 0.2 } else { 0.05 }) as usize;
        }
    }
    // version, SUSTAIN, hertz and volts in; volts of the first harmonic, and the second to the fifth below it
    for (i, sustain, hz, volts, theirs) in [
        (0, 0.0, 1000.0, 0.3, [0.3846, -49.4, -8.3, -50.4, -14.3]),
        (0, 0.5, 110.0, 0.3, [1.9885, -34.4, -18.7, -37.6, -28.3]),
        (0, 0.5, 1000.0, 0.01, [0.3741, -51.3, -8.6, -53.3, -14.9]),
        (0, 1.0, 110.0, 0.03, [1.2029, -78.8, -17.7, -67.6, -27.8]),
        (0, 1.0, 1000.0, 0.1, [0.4591, -42.0, -6.1, -40.8, -10.2]),
        (0, 1.0, 1000.0, 1.0, [0.4885, -22.0, -7.1, -25.6, -13.3]),
        (0, 1.0, 2500.0, 0.3, [0.6548, -42.0, -8.4, -42.4, -13.3]),
        (1, 0.0, 1000.0, 0.3, [0.2490, -29.8, -6.7, -29.6, -12.6]),
        (1, 0.5, 110.0, 0.3, [0.5423, -28.2, -12.7, -30.9, -21.0]),
        (1, 0.5, 1000.0, 0.01, [0.2385, -53.0, -7.3, -53.3, -13.8]),
        (1, 1.0, 110.0, 0.03, [0.5305, -47.0, -13.5, -50.5, -22.4]),
        (1, 1.0, 1000.0, 0.1, [0.2912, -34.4, -4.2, -31.6, -7.5]),
        (1, 1.0, 1000.0, 1.0, [0.2866, -9.0, -6.2, -6.9, -15.8]),
        (1, 1.0, 2500.0, 0.3, [0.5072, -33.0, -7.0, -32.7, -11.8]),
        (2, 0.0, 1000.0, 0.3, [0.2612, -27.3, -6.3, -26.8, -11.7]),
        (2, 0.5, 110.0, 0.3, [0.5391, -22.8, -12.6, -25.9, -20.9]),
        (2, 0.5, 1000.0, 0.01, [0.2525, -55.2, -6.8, -55.4, -12.5]),
        (2, 1.0, 110.0, 0.03, [0.5319, -50.7, -13.1, -53.7, -21.9]),
        (2, 1.0, 1000.0, 0.1, [0.2975, -28.7, -4.3, -25.9, -7.6]),
        (2, 1.0, 1000.0, 1.0, [0.2853, -7.4, -7.4, -5.6, -29.6]),
        (2, 1.0, 2500.0, 0.3, [0.5160, -25.8, -7.1, -25.4, -11.8]),
        (3, 0.0, 1000.0, 0.3, [0.3122, -52.5, -12.2, -53.4, -19.4]),
        (3, 0.5, 110.0, 0.3, [1.3654, -55.8, -15.8, -54.3, -23.1]),
        (3, 0.5, 1000.0, 0.01, [0.3037, -58.3, -12.7, -61.2, -20.6]),
        (3, 1.0, 110.0, 0.03, [0.9228, -55.4, -17.7, -66.8, -25.2]),
        (3, 1.0, 1000.0, 0.1, [0.3944, -56.5, -8.7, -58.1, -12.1]),
        (3, 1.0, 1000.0, 1.0, [0.4282, -31.2, -10.0, -34.2, -15.8]),
        (3, 1.0, 2500.0, 0.3, [0.4147, -54.4, -7.3, -54.6, -12.0]),
    ] {
        let mut path = Path::new(i, RATE);
        path.turn([sustain, 0.5]);
        let y: [f64; 5] = bench::harmonics(RATE, hz, volts, 1.0, |x| path.process([x; 2])[0]);
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        let off = ours.iter().zip(&theirs[1..]).filter(|x| *x.1 > -50.0).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        // a harmonic that all but cancels, as the late one's fifth at 1 V, is far off in dB and still next to nothing: so by what share of the first it is off, too
        let share = ours.iter().zip(&theirs[1..]).fold(0.0f64, |m, (a, b)| m.max((10f64.powf(a / 20.0) - 10f64.powf(b / 20.0)).abs()));
        println!("{}, {sustain}, {hz} Hz, {volts} V: {:.4} {ours:.1?}, ngspice {theirs:?}, off {:.2} % and {off:.2} dB, {:?}", NAMES[i], y[0], 100.0 * (y[0] / theirs[0] - 1.0), path.troubles());
        assert_eq!(path.troubles()[1], 0);
        far += ((y[0] / theirs[0] - 1.0).abs() > 0.01 || (off > 0.5 && share > 0.01)) as usize;
    }
    assert_eq!(far, 0);
}
/// What keeps TONE from thumping changes nothing else: with the knobs still, a tone that clips comes out as from the circuit as drawn. Turned, that one jumps by volts.
#[test]
fn the_tone_control_is_only_quieter() {
    let x = |i: usize| 0.1 * (TAU * 220.0 * i as f64 / RATE).sin();
    for i in 0..4 {
        for tone in [0.0, 0.3, 1.0] {
            let play = |mut path: Path| { path.turn([0.7, tone]); (0..RATE as usize).map(|i| path.process([x(i); 2])[0]).collect::<Vec<_>>() };
            let (ours, drawn) = (play(Path::new(i, RATE)), play(Path::drawn(i, RATE)));
            // the drawn one starts with the thump of being turned
            let late = RATE as usize * 9 / 10;
            let off = ours[late..].iter().zip(&drawn[late..]).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
            println!("{}, tone {tone}: {off:.1e} V apart", NAMES[i]);
            assert!(off < 1e-3);
        }
        let thump = |mut path: Path| { path.turn([0.5, 0.0]); for _ in 0..4800 { path.process([0.0; 2]); } path.turn([0.5, 1.0]); (0..9600).fold(0.0f64, |m, _| m.max(path.process([0.0; 2])[0].abs())) };
        let (ours, drawn) = (thump(Path::new(i, RATE)), thump(Path::drawn(i, RATE)));
        println!("{}: turned all the way at once, {ours:.1e} V, as drawn {drawn:.2}", NAMES[i]);
        assert!(ours < 1e-6 && drawn > 0.5);
    }
}
/// The code and the lists say the same to the last bit, and opening a diode at once changes no more than the rounds leave open.
#[test]
fn code_lists_and_short_cuts_agree() {
    let play = |version: usize, change: fn(&mut Steps<2>)| {
        let mut path = Path::new(version, RATE);
        change(&mut path.steps);
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..48_000).map(|i| {
            if i % 4800 == 0 { path.turn([i as f64 / 48e3, 1.0 - i as f64 / 48e3]) }
            path.process([(TAU * 147.0 * i as f64 / RATE).sin(), 0.3 * noise.next() as f64])
        }).collect();
        (y, path.troubles()[1])
    };
    let far = |a: &[[f64; 2]], b: &[[f64; 2]]| a.iter().flatten().zip(b.iter().flatten()).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    for i in 0..4 {
        let (code, missed) = play(i, |_| ());
        assert!(missed == 0 && code == play(i, |s| s.by_lists()).0);
        let other = far(&code, &play(i, |s| s.opens_at(1e-6)).0);
        println!("{}: opened elsewhere {other:.1e} V", NAMES[i]);
        assert!(other < 1e-3);
    }
}
/// It amplifies up to 2500 times, and a clipper gives none of that on.
#[test]
fn a_microvolt_is_not_heard() {
    for i in 0..4 {
        for sustain in [0.0, 0.5, 1.0] {
            let play = |nudge: f64| {
                let mut path = Path::new(i, RATE);
                path.turn([sustain, 0.5]);
                (0..96_000).map(|i| path.process([0.3 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
            };
            let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
            println!("{}, sustain {sustain}: {most:.1e} V", NAMES[i]);
            assert!(most < 1e-3);
        }
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs and the version jumping, and what is no number: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut r = Muff::new(48_000.0);
    let mut noise = crate::Noise::new(3);
    for i in 0..200 {
        let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (x[7], y[9]) = (f32::NAN, f32::INFINITY) }
        // half of the time the version changes as it would by hand, and half of the time all jumps
        if i % 40 < 20 { r.hands = None }
        let [a, b, c] = std::array::from_fn(|_| 0.5 + 0.5 * noise.next());
        r.run(&[a, b, c, ((i / 3) % 4) as f32], &mut x, &mut y);
        assert!(x.iter().chain(&y).all(|x| x.abs() < 10.0));
    }
    let troubles: Vec<_> = r.paths.iter().map(|p| p.troubles()).collect();
    println!("strayed and missed: {troubles:?}");
    assert!(troubles.iter().all(|t| t[1] == 0));
    r.clear();
    for i in 0..4 {
        let rest = most(&through(&mut r, [1.0, 0.5, 1.0, i as f32], &[0.0; 9600]));
        println!("at rest {rest:.1e}");
        assert!(rest < 1e-6);
    }
}
/// A knob by itself makes no sound, and a host's coarse steps add little to what a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    let turn = |x: &[f32], which: usize, block: usize| {
        let mut r = Muff::new(48e3);
        let mut out = vec![];
        for (i, x) in x.chunks(block).enumerate() {
            let mut v = [0.5, 0.5, 0.5, 1.0];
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
    let v = |i: usize| [1.0, 0.5, 0.5, i as f32];
    let alone: Vec<Vec<f32>> = (0..4).map(|i| through(&mut Muff::new(48e3), v(i), &tone)).collect();
    for from in 0..4 {
        for to in 0..4 {
            if from == to { continue }
            let mut r = Muff::new(48e3);
            // in the middle of a block of the host's, which a host's change isn't, and at any place of the wave
            let at = 24_000 + 37 * from + 11 * to;
            let mut y = through(&mut r, v(from), &tone[..at]);
            y.extend(through(&mut r, v(to), &tone[at..]));
            let corners = [quick(&alone[from][4800..]), quick(&alone[to][4800..])];
            let ends: Vec<f32> = y[60_000..].iter().zip(&alone[to][60_000..]).map(|(a, b)| a - b).collect();
            let mut silent = Muff::new(48e3);
            let mut z = through(&mut silent, v(from), &[0.0; 4800]);
            z.extend(through(&mut silent, v(to), &[0.0; 9600]));
            println!("{} to {}: corner {:.4}, by themselves {corners:.4?}; at the end {:.1} dB from it; in silence {:.1e}", NAMES[from], NAMES[to], quick(&y[4800..]), rms(&ends) - rms(&alone[to][60_000..]), most(&z));
            assert!(quick(&y[4800..]) < 1.05 * corners[0].max(corners[1]) && most(&z) < 1e-6 && r.now == to);
            assert!(rms(&ends) - rms(&alone[to][60_000..]) < -30.0);
        }
    }
    // asked for another one while it is still crossing over: it finishes, and then goes there
    let mut r = Muff::new(48e3);
    let mut y = vec![];
    for (i, x) in tone.chunks(480).enumerate() { y.extend(through(&mut r, v(if i < 20 { 0 } else { (i / 2) % 4 }), x)) }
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
    for (hz, loud, v) in [(110.0, 0.1, [1.0, 0.5, 1.0, 0.0]), (1000.0, 0.1, [1.0, 1.0, 0.5, 1.0]), (5000.0, 0.3, [1.0, 1.0, 1.0, 2.0]), (3000.0, 0.01, [1.0, 1.0, 0.0, 3.0])] {
        let play = |sr: f64| { let y = through(&mut Muff::new(sr as f32), v, &sine(sr, hz, loud, 1.0));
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
/// The worst that it can be asked for: SUSTAIN up, and TONE all the way to the treble.
#[test]
fn clipping_folds_little_back() {
    let sr = 48e3;
    let mut far = false;
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    for version in [0, 2, 3] {
        for (hz, limit) in [(441.7, -70.0), (1102.0, -58.0), (3110.0, -55.0), (5002.0, -50.0)] {
            for loud in [0.1, 1.0] {
                let y = through(&mut Muff::finer(sr as f32, finer), [1.0, 1.0, 1.0, version as f32], &sine(sr, hz, loud, 1.5));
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
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for i in 0..4 {
        for (loud, sustain) in [(1.0, 0.0), (3.0, 1.0)] {
            let mut r = Muff::new(48e3);
            let v = [1.0, 0.5, sustain, i as f32];
            through(&mut r, v, &sine(48e3, 110.0, loud, 1.0));
            let y = through(&mut r, v, &vec![0.0; (TAIL_S * 48e3) as usize]);
            let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
            println!("{}, {loud}, sustain {sustain}: {}", NAMES[i], (1..=TAIL_S as usize).map(|s| format!("{:.1e} ", left(s as f32))).collect::<String>());
            assert!(left(TAIL_S) < 1e-4);
        }
    }
}
/// What a host's meters show, at a few settings.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..48_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    for i in 0..4 {
        for sustain in [0.0, 0.5, 1.0] {
            for loud in [0.1, 1.0] {
                let x: Vec<f32> = x.iter().map(|x| loud * x).collect();
                let y = through(&mut Muff::new(48e3), [INFO.knobs[0].default, 0.5, sustain, i as f32], &x);
                println!("{}: pink noise at {:.1} dB, sustain {sustain}: {:+.1} dB, peak {:.2}", NAMES[i], rms(&x), rms(&y) - rms(&x), most(&y));
                // VOLUME starts where music at an ordinary level stays about as loud
                if (i, sustain, loud) == (1, 0.5, 1.0) { assert!((rms(&y) - rms(&x)).abs() < 1.5) }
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
        for (version, sustain, moving) in [(0, 0.5, false), (1, 0.5, false), (1, 1.0, false), (3, 1.0, false), (1, 0.5, true)] {
            let mut r = Muff::finer(48e3, finer);
            let mut turn = 0.0f32;
            let x: Vec<f32> = (0..48_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); turn += if moving { 0.05 } else { 0.0 }; std::hint::black_box(through(&mut r, [0.7, 0.5, sustain + 0.4 * turn.sin(), version as f32], x)); t.elapsed().as_secs_f64() * 48e3 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{name} {loud}, {}, sustain {sustain}, moving {moving}: {:.1} % of a core at a quarter of the blocks, {:.1} at half", NAMES[version], 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2]);
        }
    }
    let start = std::time::Instant::now();
    let r = Muff::new(48e3);
    println!("made in {:?}; sums {:?}", start.elapsed(), r.paths[0].steps.count());
}
