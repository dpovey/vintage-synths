use super::*;
use super::circuit::{REACH, SAG, STEPS, TRIMMER};
use crate::bench;
use std::f64::consts::TAU;

/// `leveler_chain.rs` is the side chain's list of sums as code. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp leveler::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuits() {
    let file = |name: &str| format!("{}/src/fx/leveler_{name}.rs", env!("CARGO_MANIFEST_DIR"));
    bench::code_is_current(&file("chain"), "leveler_circuit.rs", |rate| Path::chain(rate).steps);
}
/// `scripts/leveler_circuit.py wiring` asks for them, and compares them with its own.
/// `leveler_curve.rs` is what the amplifier's circuit makes of a quick ramp up and one down, from rest: too quick for the bass to sag, but for what is put back here. `WRITE=1` writes it anew.
#[test]
fn the_curve_is_the_circuit() {
    const SECONDS: f64 = 1e-3;
    const FINE: usize = 16;
    let mut table = vec![0.0; 2 * STEPS + 1];
    for sign in [-1.0, 1.0] {
        let mut path = Path::trimmed(TRIMMER, (STEPS * FINE) as f64 / SECONDS);
        let mut before = 0.0;
        for i in 1..=STEPS * FINE {
            let along = i as f64 / (STEPS * FINE) as f64;
            let y = path.process([sign * REACH * along; 2])[0];
            // the treble's lift puts a ramp half a microsecond ahead: one step
            if i % FINE == 0 { table[(STEPS as f64 + sign * (i / FINE) as f64) as usize] = before / (1.0 - 0.5 * SAG * SECONDS * along) }
            before = y;
        }
        assert_eq!(path.troubles()[1], 0);
    }
    // both ramps start with a little jerk, which leaves a step in the middle: so there it is the smooth curve through what lies on both sides, without the step
    let at = |i: usize| (i as f64 / STEPS as f64 - 1.0) * REACH;
    let terms = |x: f64| [x, x * x, x.powi(3), x.powi(4), x.powi(5), x.signum()];
    let near: Vec<([f64; 6], f64)> = (0..table.len()).filter(|i| (0.03..0.16).contains(&at(*i).abs())).map(|i| (terms(at(i) / 0.16), table[i])).collect();
    let mut m = [[0.0; 7]; 6];
    for (t, y) in &near { for a in 0..6 { for b in 0..6 { m[a][b] += t[a] * t[b] } m[a][6] += t[a] * y } }
    for a in 0..6 {
        let row = m[a].map(|x| x / m[a][a]);
        m[a] = row;
        for b in (0..6).filter(|b| *b != a) { let by = m[b][a]; for (x, y) in m[b].iter_mut().zip(row) { *x -= by * y } }
    }
    let step = m[5][6];
    for i in 0..table.len() {
        let x = at(i);
        table[i] = if x.abs() < 0.08 { terms(x / 0.16).iter().zip(&m).take(5).map(|(t, m)| t * m[6]).sum() } else { table[i] - step * x.signum() };
    }
    println!("a step of {step:.4} V taken out");
    let rows: Vec<String> = table.chunks(8).map(|row| row.iter().map(|y| format!("{y:.5}, ")).collect::<String>().trim_end().to_string()).collect();
    let text = format!("//! Made from `leveler_circuit.rs` by `the_curve_is_the_circuit`, with WRITE=1: change that instead.\n\n/// Volts at the transformer for volts at the first grid.\n#[rustfmt::skip]\npub const CURVE: [f64; {}] = [\n    {}\n];\n", table.len(), rows.join("\n    "));
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/leveler_curve.rs");
    if std::env::var_os("WRITE").is_some() { return std::fs::write(file, text).unwrap() }
    // another computer's last digit may differ
    for (new, old) in table.iter().zip(super::circuit::CURVE) { assert!((new - old).abs() < 2e-4, "run this test with WRITE=1") }
}
/// The amplifier as it is played against its circuit: tones alone, and what is left when one is taken from the other with a sound of many tones and noise.
#[test]
fn the_quick_amplifier_is_the_circuit() {
    for (hz, volts) in [(100.0, 0.075), (1000.0, 0.02), (1000.0, 0.075), (1000.0, 0.15), (1000.0, 0.3), (1000.0, 0.4), (6000.0, 0.15)] {
        let (mut quick, mut whole) = (Amplifier::new(RATE), Path::trimmed(TRIMMER, 4.0 * RATE));
        let a: [f64; 4] = bench::harmonics(RATE, hz, volts, 3.0, |x| quick.process([x; 2])[0]);
        let b: [f64; 4] = bench::harmonics(4.0 * RATE, hz, volts, 3.0, |x| whole.process([x; 2])[0]);
        let [p, q] = [a, b].map(|y| [1, 2, 3].map(|n| db(y[n] / y[0])));
        println!("{hz} Hz, {volts} V at the grid, {:.1} V out: {:.3} dB apart, harmonics {p:.1?}, the circuit {q:.1?}", b[0], db(a[0] / b[0]));
        // full scale is 69 V. Near it the grids' bias moves with the sound, and a table can't follow
        if b[0] < 50.0 {
            assert!(db(a[0] / b[0]).abs() < 0.02);
            for (p, q) in p.iter().zip(q) { assert!(q < -75.0 || (p - q).abs() < 2.0) }
        }
    }
    for volts in [0.03, 0.1, 0.2, 0.3, 0.6] {
        let (mut quick, mut whole, mut noise) = (Amplifier::new(4.0 * RATE), Path::trimmed(TRIMMER, 4.0 * RATE), crate::Noise::new(9));
        let (mut left, mut all, mut most, mut before, mut soft) = (0.0, 0.0, 0.0f64, 0.0, [0.0; 3]);
        for i in 0..(2.0 * 4.0 * RATE) as usize {
            let t = i as f64 / (4.0 * RATE);
            // without what nobody hears
            let mut hiss = noise.next() as f64;
            for soft in &mut soft { *soft += 0.08 * (hiss - *soft); hiss = *soft }
            let x = volts * ([82.0, 165.0, 247.0, 415.0].iter().map(|f| 0.2 * (TAU * f * t).sin()).sum::<f64>() + hiss) * (0.6 + 0.4 * (TAU * 2.0 * t).sin());
            // the quick one is a sample late
            let (a, b) = (quick.process([x; 2])[0], whole.process([x; 2])[0]);
            left += (a - before) * (a - before);
            all += b * b;
            most = most.max(b.abs());
            before = b;
        }
        println!("up to {volts} V: out at most {most:.0} V, what is left {:.1} dB", 0.5 * db(left / all));
        if most < 50.0 { assert!(0.5 * db(left / all) < -45.0) }
    }
}
#[test]
fn netlist_of_the_amplifier() {
    bench::hand_over(&Path::netlist("amplifier", 1.0));
}
#[test]
fn netlist_of_the_chain() {
    bench::hand_over(&Path::netlist("chain", 1.0));
}
/// `scripts/fxmatch.py` and `scripts/leveler_match.py` play them by these.
#[test]
fn plays_the_amplifier() {
    bench::play(|job| {
        let mut path = Path::trimmed(job.knob("c4"), job.rate);
        path.ohms(job.knob("ohms"));
        move |volts| path.process([volts; 2])[0]
    });
}
#[test]
fn plays_the_chain() {
    bench::play(|job| {
        let mut path = Path::chain(job.rate);
        path.ohms(job.knob("response"));
        move |volts| path.process([volts; 2])[0]
    });
}
/// The whole unit, from digital sound to digital sound: `scripts/leveler_match.py`.
#[test]
fn plays_the_unit() {
    bench::play(|job| {
        let mut unit = Leveler::with(job.rate as f32, job.knob("full"));
        unit.tap = job.knob("r7");
        let knobs = [job.knob("reduction"), job.knob("gain"), job.knob("limit"), job.knob("emphasis"), 1.0, 1.0].map(|x| x as f32);
        move |x| { let (mut l, mut r) = ([x as f32], [x as f32]); unit.run(&knobs, &mut l, &mut r); l[0] as f64 }
    });
}

/// What the effect runs the circuits at, from a host at 48 kHz.
const RATE: f64 = 96_000.0;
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
fn through(u: &mut Leveler, v: [f32; 6], x: &[f32]) -> Vec<f32> {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    u.run(&v, &mut l, &mut r);
    l
}
fn of(which: &str, rate: f64) -> Path {
    if which == "chain" { Path::chain(rate) } else { Path::trimmed(TRIMMER, rate) }
}
/// The numbers are those that `scripts/leveler_circuit.py tested` prints, from a netlist typed from the drawing.
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    for &(which, theirs) in GAINS {
        for (hz, theirs) in [20.0, 100.0, 1000.0, 5000.0, 15000.0].into_iter().zip(theirs) {
            let mut path = of(which, 4.0 * RATE);
            let [first] = bench::harmonics(4.0 * RATE, hz, 1e-5, 1.0, |x| path.process([x; 2])[0]);
            let ours = db(first * 1e5);
            println!("{which}, {hz} Hz: {ours:.3} dB, ngspice {theirs}");
            assert!((ours - theirs).abs() < 0.03);
        }
    }
    for &(which, hz, volts, theirs) in TONES {
        let mut path = of(which, 4.0 * RATE);
        let y: [f64; 5] = bench::harmonics(4.0 * RATE, hz, volts, 6.0, |x| path.process([x; 2])[0]);
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        println!("{which}, {hz} Hz, {volts} V: {:.4} {ours:.1?}, ngspice {theirs:?}, {:?}", y[0], path.troubles());
        assert!((y[0] / theirs[0] - 1.0).abs() < 0.003 && path.troubles()[1] == 0);
        for (ours, theirs) in ours.iter().zip(&theirs[1..]) { if *theirs > -80.0 { assert!((ours - theirs).abs() < 0.5) } }
    }
}
const GAINS: &[(&str, [f64; 5])] = &[
    ("amplifier", [46.553, 46.421, 46.417, 46.439, 46.62]),
    ("chain", [63.378, 64.646, 60.341, 60.561, 58.691]),
];
const TONES: &[(&str, f64, f64, [f64; 5])] = &[
    ("amplifier", 1000.0, 0.02, [4.1865, -74.1, -98.2, -98.7, -98.7]),
    ("amplifier", 1000.0, 0.075, [15.6971, -63.0, -84.8, -98.6, -98.7]),
    ("amplifier", 1000.0, 0.3, [62.0799, -57.1, -44.3, -63.6, -52.0]),
    ("amplifier", 1000.0, 0.6, [82.7365, -15.7, -16.0, -26.7, -36.9]),
    ("amplifier", 100.0, 0.075, [15.7050, -63.1, -85.1, -107.9, -108.0]),
    ("chain", 1000.0, 0.01, [10.3979, -46.5, -87.8, -100.3, -99.9]),
    ("chain", 1000.0, 0.05, [51.4858, -33.3, -49.5, -55.8, -58.6]),
    ("chain", 1000.0, 0.2, [127.3326, -16.0, -20.0, -25.8, -36.7]),
    ("chain", 1000.0, 1.0, [112.4189, -4.2, -14.3, -20.6, -14.9]),
    ("chain", 100.0, 0.05, [78.7199, -37.4, -29.9, -34.5, -39.1]),
    ("chain", 5000.0, 0.1, [91.8309, -27.7, -30.9, -36.1, -40.5]),
];

/// The code and the lists say the same to the last bit.
#[test]
fn code_and_lists_agree() {
    for which in ["amplifier", "chain"] {
        let play = |lists: bool| {
            let mut path = of(which, RATE);
            if lists { path.steps.by_lists() }
            let mut noise = crate::Noise::new(5);
            let y: Vec<_> = (0..48_000).map(|i| {
                if i % 4800 == 0 { path.ohms(500.0 * (i / 480) as f64) }
                path.process([0.3 * (TAU * 147.0 * i as f64 / RATE).sin(), 0.1 * noise.next() as f64])
            }).collect();
            (y, path.troubles()[1])
        };
        let (code, missed) = play(false);
        assert!(missed == 0 && code == play(true).0, "{which}");
    }
}
/// The amplifier makes 200 times of it, the side chain 1700 times.
#[test]
fn a_microvolt_is_not_heard() {
    for (which, limit) in [("amplifier", 5e-4), ("chain", 5e-3)] {
        let play = |nudge: f64| {
            let mut path = of(which, RATE);
            (0..96_000).map(|i| path.process([0.05 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
        };
        let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("{which}: {most:.1e} V");
        assert!(most < limit);
    }
}
/// Noise far too loud with the loudest samples that are let in, and the knobs jumping: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut u = Leveler::new(48_000.0);
    let mut noise = crate::Noise::new(3);
    for i in 0..150 {
        let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (x[7], y[9]) = (crate::door::MOST, -crate::door::MOST) }
        u.hands = None;
        u.run(&std::array::from_fn::<_, 6, _>(|_| 0.5 + 0.5 * noise.next()), &mut x, &mut y);
        assert!(x.iter().chain(&y).all(|x| x.abs() < 10.0), "{}", most(&x));
        assert!(u.needle().is_finite() && u.cells.iter().all(|c| c.siemens().is_finite()));
    }
    println!("strayed and missed: {:?}", u.chain.troubles());
    assert_eq!(u.chain.troubles()[1], 0);
    u.clear();
    let rest = most(&through(&mut u, [1.0, 1.0, 1.0, 0.0, 1.0, 1.0], &[0.0; 4800]));
    println!("at rest {rest:.1e}");
    assert!(rest < 1e-6);
}
/// A knob by itself makes next to no sound: GAIN moves the first grid, through which a nanoampere flows, by some microvolts. And a host's coarse steps add little to what a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    let turn = |x: &[f32], which: usize, block: usize| {
        let mut u = Leveler::new(48e3);
        let mut out = vec![];
        for (i, x) in x.chunks(block).enumerate() {
            let mut v = [0.5, 0.5, 0.0, 0.0, 1.0, 1.0];
            v[which] = 0.5 - 0.5 * (TAU as f32 * 2.0 * (i * block) as f32 / 48e3).cos();
            if which == 2 || which == 4 { v[which] = v[which].round() }
            out.extend(through(&mut u, v, x));
        }
        out
    };
    let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
    for which in 0..5 {
        let silent = most(&turn(&[0.0; 48_000], which, 480));
        let tone = sine(48e3, 440.0, 0.1, 1.0);
        let (stepped, smooth) = (turn(&tone, which, 512), turn(&tone, which, 1));
        println!("knob {which}: silence {silent:.1e}; bends {:.4} against {:.4}", quick(&stepped[4800..]), quick(&smooth[4800..]));
        assert!(silent < 1e-4 && quick(&stepped[4800..]) < 1.2 * quick(&smooth[4800..]));
    }
}

/// A knob that was moved while nothing played is there from the first sample.
#[test]
fn moved_in_silence_it_is_there_at_once() {
    let (old, new) = ([0.2, 0.3, 0.0, 0.0, 1.0, 1.0], [0.6, 0.6, 1.0, 0.5, 0.0, 1.0]);
    let tone = sine(48e3, 440.0, 0.1, 0.1);
    let (mut moved, mut fresh) = (Leveler::new(48e3), Leveler::new(48e3));
    through(&mut moved, old, &[0.0; 480]);
    moved.wake();
    through(&mut fresh, new, &[0.0; 480]);
    let (a, b) = (through(&mut moved, new, &tone), through(&mut fresh, new, &tone));
    let far = most(&a.iter().zip(&b).map(|(a, b)| a - b).collect::<Vec<_>>());
    println!("{far:.1e} apart");
    assert!(far < 1e-3 * most(&b));
}
/// METER's three positions: the output with 0 VU at +10 dBm, by how much it turns down, and the output with 0 VU at +4, which is -18 dB here.
#[test]
fn the_meter_shows_what_its_switch_says() {
    let shown = |reduction: f32, meter: f32| {
        let mut u = Leveler::new(48e3);
        let y = through(&mut u, [reduction, 0.14, 0.0, 0.0, 1.0, meter], &sine(48e3, 1000.0, 10f64.powf(-18.0 / 20.0), 3.0));
        (db(u.needle() as f64), rms(&y[96_000..]) + 3.01, u.reduction() as f64)
    };
    let [ten, turned, four] = [0.0, 1.0, 2.0].map(|meter| shown(0.0, meter));
    println!("a tone out at {:.2} dB of full scale: at +10 {:.2} VU, at +4 {:.2}; turned down by nothing {:.2}", ten.1, ten.0, four.0, turned.0);
    assert!((four.0 - (four.1 + 18.0)).abs() < 0.1 && (ten.0 - (ten.1 + 12.0)).abs() < 0.1 && turned.0.abs() < 0.05);
    let (needle, _, down) = shown(0.5, 1.0);
    println!("turned down by {down:.2} dB: {needle:.2} VU");
    assert!(down > 3.0 && (needle + down).abs() < 0.1);
}
/// What stands still in a sound gets no further than the input transformer.
#[test]
fn an_offset_costs_nothing() {
    let level = |offset: f32| {
        let x: Vec<f32> = sine(48e3, 1000.0, 0.1, 3.0).iter().map(|x| x + offset).collect();
        let mut u = Leveler::new(48e3);
        let y = through(&mut u, [0.4, 0.3, 0.0, 0.0, 1.0, 1.0], &x);
        (rms(&y[96_000..]), u.reduction())
    };
    let (clean, offset) = (level(0.0), level(1.0));
    println!("{clean:.3?}, with an offset of 1 {offset:.3?}");
    assert!((clean.0 - offset.0).abs() < 0.1);
    let x = sine(48e3, 20.0, 0.01, 3.0);
    let lost = rms(&through(&mut Leveler::new(48e3), [0.0, 0.14, 0.0, 0.0, 1.0, 1.0], &x)[96_000..]) - rms(&through(&mut Leveler::new(48e3), [0.0, 0.14, 0.0, 0.0, 1.0, 1.0], &sine(48e3, 1000.0, 0.01, 3.0))[96_000..]);
    println!("20 Hz against 1 kHz: {lost:.2} dB");
    assert!(lost.abs() < 0.2);
}
/// A host at any rate gets the same leveling and the same tone.
#[test]
fn every_rate_sounds_the_same() {
    let at = |sr: f64| [100.0, 1000.0, 10_000.0].map(|hz| {
        let mut u = Leveler::new(sr as f32);
        let y = through(&mut u, [0.4, 0.4, 0.0, 0.0, 1.0, 1.0], &sine(sr, hz, 0.25, 2.0));
        (rms(&y[(1.9 * sr) as usize..]), u.reduction() as f64)
    });
    let shrill = [44.1e3, 48e3, 96e3, 192e3].map(|sr| {
        let mut u = Leveler::new(sr as f32);
        through(&mut u, [0.7, 0.2, 0.0, 0.0, 1.0, 1.0], &sine(sr, 12_000.0, 0.5, 2.0));
        u.reduction()
    });
    println!("12 kHz at -6 dB, with much to turn down, at 44.1, 48, 96 and 192 kHz: {shrill:.1?} dB down");
    assert!((shrill[0] - shrill[3]).abs() < 3.0);
    let first = at(48e3);
    for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
        let y = at(sr);
        println!("{sr}: {y:.2?}, at 48 kHz {first:.2?}");
        // the side chain hears a tone of 10 kHz a little more softly in a slow host's few steps
        for ((a, b), near) in y.iter().zip(first).zip([0.1, 0.1, 0.5]) { assert!((a.0 - b.0).abs() < near && (a.1 - b.1).abs() < near) }
    }
}
/// What folds back from above half the rate, with a tone at full scale: the loudest line that isn't a harmonic, nor within 20 Hz of one.
#[test]
fn little_folds_back() {
    for (reduction, gain) in [(0.0, 0.13), (0.0, 0.09), (0.4, 0.4), (0.8, 0.5)] {
        for hz in [3001.0, 9001.0, 15_001.0] {
            let y = through(&mut Leveler::new(48e3), [reduction, gain, 0.0, 0.0, 1.0, 1.0], &sine(48e3, hz, 1.0, 3.0));
            let y = &y[96_000..];
            let line = |hz: f64| {
                let (mut re, mut im) = (0.0, 0.0);
                for (i, y) in y.iter().enumerate() {
                    let window = 0.5 - 0.5 * (TAU * i as f64 / 48e3).cos();
                    let (s, c) = (TAU * hz * i as f64 / 48e3).sin_cos();
                    re += window * *y as f64 * c;
                    im += window * *y as f64 * s;
                }
                re.hypot(im)
            };
            let tone = line(hz);
            // where the harmonics that don't fit land
            let folds = (2..40).map(|n| { let f = (n as f64 * hz) % 48e3; (n, if f > 24e3 { 48e3 - f } else { f }, n as f64 * hz > 24e3) })
                .filter(|&(_, f, over)| over && f > 40.0 && (1..9).all(|k| (f - k as f64 * hz).abs() > 20.0));
            let worst = folds.map(|(n, f, _)| (db(line(f) / tone), n)).fold((-300.0, 0), |a, b| if b.0 > a.0 { b } else { a });
            println!("reduction {reduction}, {hz} Hz, out at {:.1} dB: harmonic {} folds to {:.0} dB", rms(y) + 3.0, worst.1, worst.0);
            // louder than that the amplifier clips, and a tone of 15 kHz folds back 35 to 50 dB below it
            if rms(y) + 3.0 < -3.0 { assert!(worst.0 < -50.0) }
        }
    }
}
/// How the gain falls when a loud tone starts, and how it comes back after a short and after a long one.
#[test]
fn it_answers_quickly_and_forgets_slowly() {
    let knobs = [0.45, 0.2, 0.0, 0.0, 1.0, 1.0];
    let back = [(0.3, 0.01), (0.3, 5.0), (0.1, 5.0)].map(|(level, seconds)| {
        let mut u = Leveler::new(48e3);
        let mut down = |level: f64, seconds: f64| -> Vec<f64> {
            sine(48e3, 1000.0, level, seconds).chunks(48).map(|x| { through(&mut u, knobs, x); u.reduction() as f64 }).collect()
        };
        let on = down(level, seconds);
        let full = *on.last().unwrap();
        let off = down(1e-3, 15.0);
        let attack = on.iter().position(|x| *x > 0.63 * full).unwrap() + 1;
        let left = |db: f64| off.iter().position(|x| *x < db).unwrap() + 1;
        let times = [left(0.5 * full), left(3.0), left(1.0), left(0.3)];
        println!("{seconds} s at {level}: {full:.1} dB down, two thirds of it in {attack} ms; ms until half of the dB are left, 3 dB, 1 dB, 0.3 dB: {times:?}");
        (attack, times)
    });
    for (attack, times) in back { assert!(attack < 20 && times[0] < 200 && times[2] > 4 * times[0] && times[3] > 500) }
}
/// How much it turns down: what `notes/comp-te62.md` and the manual say of the knobs.
#[test]
fn the_knobs_do_what_the_manual_says() {
    for level in [-30.0, -20.0, -15.0, -10.0, 0.0] {
        let x = sine(48e3, 1000.0, 10f64.powf(level / 20.0), 1.0);
        let row = [0.0, 0.2, 0.3, 0.4, 0.5, 0.6, 0.8, 1.0].map(|reduction| {
            let mut u = Leveler::new(48e3);
            let y = through(&mut u, [reduction, 0.2, 0.0, 0.0, 1.0, 1.0], &x);
            format!("{:.1} ({:.1})", u.reduction(), rms(&y[43_200..]) - rms(&x[43_200..]))
        });
        println!("peak at {level} dB: turned down by, and out over in, for reduction 0 .2 .3 .4 .5 .6 .8 1: {row:?}");
    }
}
