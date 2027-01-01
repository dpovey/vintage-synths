use super::{*, circuit::peak_hz};
use crate::{bench, steps::Steps};
use std::f64::consts::TAU;

/// `hold_written.rs` is the circuit's list of sums as code. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp hold::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/hold_written.rs"), "hold_circuit.rs", |rate| Path::new(rate).steps)
}
/// `scripts/hold_circuit.py wiring` asks for it, and compares it with its own.
#[test]
fn netlist() { bench::hand_over(&Path::netlist(3e-5, 0.4)) }

/// `scripts/fxmatch.py` plays it by this, with the filter standing still.
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = Path::new(job.rate);
        path.range(0.4);
        path.tune(job.knob("ua") * 1e-6);
        move |volts| path.process([volts; 2], [0.0; 2])[0][0]
    });
}

const RATE: f64 = 48_000.0 * (1 << DOUBLINGS) as f64;
/// Range, speed, mode, the two trimmers, level; no beat from outside.
const PLAYING: [f32; 8] = [0.4, 0.9, 0.0, 0.5, 0.4, 0.0, 0.0, 0.0];
const CHANCE: [f32; 8] = [0.4, 0.9, 1.0, 0.5, 0.4, 0.0, 0.0, 0.0];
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
fn through(r: &mut Hold, v: [f32; 8], x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    r.run(&v, &mut l, &mut right);
    l
}
/// The sound path with the filter standing still, and RANGE where it starts.
fn still(amperes: f64) -> Path {
    let mut path = Path::new(RATE);
    path.range(0.4);
    path.tune(amperes);
    path
}
/// Hertz and dB of the loudest tone, in steps of a 200th of an octave.
fn peak(amperes: f64) -> (f64, f64) {
    let at = peak_hz(amperes);
    (-40..=40).map(|i| at * 2f64.powf(i as f64 / 200.0)).map(|hz| {
        let hz = (hz / 2.0).round() * 2.0;
        let mut path = still(amperes);
        let [y] = bench::harmonics(RATE, hz, 1e-5, 0.2, |x| path.process([x; 2], [0.0; 2])[0][0]);
        (hz, db(y * 1e5))
    }).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap()
}
/// The numbers are those that `scripts/hold_circuit.py tested` prints.
#[test]
fn the_sound_path_is_the_one_that_ngspice_has() {
    let mut far = 0;
    for (amperes, at, top, theirs) in SMALL {
        let ours = peak(amperes);
        println!("{amperes:.0e} A: peak {:.0} Hz {:.2} dB, ngspice {at} {top}", ours.0, ours.1);
        far += ((ours.0 / at - 1.0).abs() > 0.015 || (ours.1 - top).abs() > 0.15) as usize;
        for (hz, theirs) in [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0].into_iter().zip(theirs) {
            let mut path = still(amperes);
            let [y] = bench::harmonics(RATE, hz, 1e-5, 0.5, |x| path.process([x; 2], [0.0; 2])[0][0]);
            let ours = db(y * 1e5);
            println!("  {hz} Hz: {ours:.2} dB, ngspice {theirs}");
            // what puts the peak right at such a coarse step makes both flanks a little lower, the more the higher the peak is
            far += ((ours - theirs).abs() > if amperes < 5e-5 { 0.3 } else if amperes < 1.2e-4 { 0.7 } else { 1.15 }) as usize;
        }
    }
    for (hz, volts, amperes, theirs) in LOUD {
        let mut path = still(amperes);
        let y: [f64; 5] = bench::harmonics(RATE, hz, volts, 0.5, |x| path.process([x; 2], [0.0; 2])[0][0]);
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        let off = ours.iter().zip(&theirs[1..]).filter(|x| *x.1 > -60.0).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("{hz} Hz, {volts} V, {amperes:.0e} A: {:.4} {ours:.1?}, ngspice {theirs:?}; off {:.2} dB and {off:.2}, {:?}", y[0], db(y[0] / theirs[0]), path.troubles());
        far += (db(y[0] / theirs[0]).abs() > 0.3 || off > 1.0 || path.troubles()[1] > 0) as usize;
    }
    assert_eq!(far, 0);
}
/// Amperes in each chip; hertz and dB of the peak; dB at the six frequencies.
const SMALL: [(f64, f64, f64, [f64; 6]); 5] = [
    (3e-06, 306.0, 19.15, [-27.86, -10.89, 18.29, -10.76, -21.05, -29.65]),
    (1e-05, 1014.0, 19.17, [-38.37, -22.21, -11.25, 18.55, -9.64, -19.08]),
    (3e-05, 3027.0, 19.21, [-47.83, -31.74, -21.4, -9.95, 18.94, -8.38]),
    (0.0001, 9909.0, 19.17, [-57.99, -41.91, -31.64, -21.02, -10.72, 6.08]),
    (0.000155, 14998.0, 19.22, [-61.57, -45.49, -35.23, -24.65, -14.79, -3.73]),
];
/// Hertz and volts in, amperes in each chip; volts of the first harmonic out, and dB of the second to the fifth below it.
const LOUD: [(f64, f64, f64, [f64; 5]); 7] = [
    (1000.0, 0.01, 1e-05, [0.0854, -76.2, -82.1, -140.0, -140.3]),
    (1000.0, 0.1, 1e-05, [0.7066, -58.3, -44.2, -94.5, -82.4]),
    (1000.0, 0.3, 1e-05, [1.0415, -55.3, -36.2, -83.8, -65.9]),
    (1000.0, 1.0, 1e-05, [1.4362, -52.9, -28.4, -74.0, -49.7]),
    (220.0, 1.0, 5e-06, [0.4569, -50.8, -41.9, -94.9, -91.6]),
    (440.0, 1.0, 5e-05, [0.0759, -64.7, -71.7, -103.8, -128.5]),
    (2500.0, 0.3, 3e-05, [1.5929, -51.6, -31.1, -75.0, -55.6]),
];

fn knobs(by: By) -> Knobs {
    Knobs { by, speed: 1.0, noise: 0.5, offset: 0.5 }
}
/// `scripts/hold_circuit.py moves` prints them, from its netlist of the whole pedal, and here the whole effect plays: a tone for 0.3 s and then silence; volts of the envelope and microamperes of a chip.
#[test]
fn the_envelope_is_the_one_that_ngspice_has() {
    const AT: [f64; 7] = [0.01, 0.03, 0.1, 0.29, 0.4, 0.8, 1.5];
    let mut far = 0;
    for (range, hz, volts, envelope, amperes) in [
        (1.0, 41.0, 0.3, [0.8764, 1.6067, 2.7426, 2.9996, 1.3505, 0.458, 0.4437], [6.637, 28.229, 53.921, 59.714, 22.487, 3.385, 3.133]),
        (1.0, 82.0, 0.1, [0.9233, 1.2154, 1.77, 1.9135, 0.9094, 0.4517, 0.4437], [10.693, 18.824, 31.844, 34.024, 12.723, 3.273, 3.133]),
        (1.0, 110.0, 0.02, [0.4704, 0.5054, 0.5607, 0.5722, 0.4899, 0.4446, 0.4437], [3.54, 4.237, 5.293, 5.505, 3.967, 3.149, 3.133]),
        (1.0, 110.0, 0.3, [1.7802, 3.2475, 4.8224, 4.9889, 1.846, 0.4645, 0.4437], [29.351, 64.821, 99.664, 102.43, 33.617, 3.501, 3.134]),
        (0.4, 82.0, 0.3, [0.8036, 0.958, 1.3435, 1.4416, 0.7514, 0.4492, 0.4437], [7.844, 13.765, 22.265, 23.346, 9.309, 3.23, 3.133]),
        (1.0, 1000.0, 0.3, [1.9718, 3.6338, 4.9332, 5.0288, 1.8731, 0.4649, 0.4437], [30.011, 70.113, 101.351, 103.672, 34.229, 3.507, 3.134]),
        (0.3, 440.0, 0.3, [0.68, 0.9703, 1.2445, 1.2657, 0.7208, 0.4487, 0.4437], [7.03, 13.441, 19.629, 20.385, 8.657, 3.221, 3.133]),
        (0.1, 440.0, 1.0, [0.8591, 1.3628, 1.8203, 1.8504, 0.9066, 0.4517, 0.4437], [10.316, 21.706, 32.182, 33.358, 12.664, 3.272, 3.133]),
        (1.0, 3000.0, 1.0, [2.2503, 4.1478, 5.4082, 5.4747, 2.0426, 0.467, 0.4437], [35.716, 81.786, 112.282, 113.886, 38.058, 3.545, 3.134]),
    ] {
        for sr in [48e3, 192e3] {
            let mut h = Hold::new(sr as f32);
            let v = [range, 0.9, 0.0, 0.5, 0.4, 0.0, 0.0, 0.0];
            let y: Vec<[f64; 2]> = (0..(1.55 * sr) as usize).map(|i| {
                let t = i as f64 / sr;
                through(&mut h, v, &[if t < 0.3 { (volts * (TAU * hz * t).sin()) as f32 } else { 0.0 }]);
                [h.mover.volts()[0] as f64, h.amperes as f64 * 1e6]
            }).collect();
            let ours = AT.map(|t| y[(t * sr) as usize]);
            println!("range {range}, {hz} Hz, {volts} V at {sr}: {:.3?} V, {:.2?} uA\n   ngspice {envelope:.3?}, {amperes:.2?}", ours.map(|x| x[0]), ours.map(|x| x[1]));
            // by how far the peak is off, as a pitch
            // the start of a loud high tone takes finer steps than 48 kHz has
            // and at a hundredth of a second it climbs so fast that a sample counts
            for (i, (o, a)) in ours.iter().zip(amperes).enumerate() { far += ((o[1] / a).log2().abs() > if hz > 2e3 { 0.1 } else if i == 0 { 0.05 } else { 0.035 }) as usize }
        }
    }
    assert_eq!(far, 0);
}
/// Where `clear` puts it is where it stays.
#[test]
fn it_starts_at_rest() {
    let mut m = Mover::new(48e3);
    let before = m.volts()[0];
    let amperes: Vec<f32> = (0..240_000).map(|_| m.next(&knobs(By::Playing), 0.0, 0.0, None)).collect();
    println!("{before} V to {}, {:.4e} A to {:.4e}", m.volts()[0], amperes[0], amperes[239_999]);
    assert!((m.volts()[0] - before).abs() < 5e-4 && amperes.iter().all(|a| (a / circuit::REST - 1.0).abs() < 2e-3));
}
/// `scripts/hold_circuit.py clocks`: with a sine of 2 V and 7 Hz in the noise's place.
#[test]
fn it_holds_as_ngspice_does() {
    for (speed, period, up) in [(1.0, 81.49e-3, 0.944e-3), (0.0, 568.98e-3, 0.947e-3)] {
        let sr = 48e3;
        let mut m = Mover::new(sr);
        let k = Knobs { speed, ..knobs(By::Chance) };
        let mut held = vec![];
        let (mut starts, mut high, mut last) = (vec![], 0.0f64, 0.0);
        for i in 0..(3.0 * sr) as usize {
            let t = i as f64 / sr as f64;
            let noise = (2.0 * (TAU * 7.0 * t).sin()) as f32;
            m.next(&k, 0.0, noise, None);
            let v = m.volts()[1];
            if v != last { high += 1.0 / sr as f64; if held.last().is_none_or(|(at, _): &(f64, f32)| t - at > 0.01) { starts.push(t) } held.push((t, v)) }
            last = v;
        }
        let every = (starts[starts.len() - 1] - starts[0]) / (starts.len() - 1) as f64;
        println!("every {:.2} ms for {:.3} ms; ngspice {:.2} and {:.3}", every * 1e3, high / starts.len() as f64 * 1e3, period * 1e3, up * 1e3);
        assert!((every / period - 1.0).abs() < 0.03 && (high / starts.len() as f64 / up - 1.0).abs() < 0.05);
    }
    // what is held, what the follower gives on, and microamperes of a chip
    for (held, given, amperes) in [(0.055, 2.192, 38.207), (-0.447, 1.722, 27.849), (0.812, 2.902, 53.954), (-0.961, 1.242, 17.390)] {
        let mut m = Mover::new(48e3);
        let mut a = 0.0;
        for i in 0..4800 { a = m.next(&knobs(By::Chance), 0.0, 2.0 * held, Some(i < 400)) }
        let v = m.volts();
        println!("held {:.3} for {held}: {:.3} V given on, {:.2} uA; ngspice {given}, {amperes}", v[1], v[2], a * 1e6);
        assert!((v[2] - given).abs() < 0.005 && (a as f64 * 1e6 / amperes).log2().abs() < 0.02);
    }
}
/// The code and the lists say the same to the last bit, while the filter is swept and both sides hear something else.
#[test]
fn code_and_lists_agree() {
    let play = |change: fn(&mut Steps<2>)| {
        let mut path = Path::new(RATE);
        change(&mut path.steps);
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..48_000).map(|i| {
            path.tune(3e-6 * 40f64.powf(0.5 - 0.5 * (TAU * 5.0 * i as f64 / RATE).cos()));
            path.process([(TAU * 147.0 * i as f64 / RATE).sin(), 0.3 * noise.next() as f64], [0.0; 2])[0]
        }).collect();
        (y, path.troubles()[1])
    };
    let code = play(|_| ());
    assert!(code.1 == 0 && code == play(|s| s.by_lists()));
}
#[test]
fn a_microvolt_is_not_heard() {
    for (amperes, limit) in [(3e-6, 5e-5), (3e-5, 5e-5), (1e-4, 5e-5)] {
        let play = |nudge: f64| {
            let mut path = still(amperes);
            (0..96_000).map(|i| path.process([0.3 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2], [0.0; 2])[0][0]).collect::<Vec<f64>>()
        };
        let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("{amperes:.0e} A: {most:.1e} V");
        assert!(most < limit);
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, all knobs jumping, and the loudest samples that are let in: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut r = Hold::new(48_000.0);
    let mut noise = crate::Noise::new(3);
    for i in 0..300 {
        let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
        let mut v: [f32; 8] = std::array::from_fn(|_| 0.5 + 0.5 * noise.next());
        (v[5], v[6]) = (0.0, if i % 3 == 0 { 0.01 + v[6] } else { 0.0 });
        r.run(&v, &mut x, &mut y);
        assert!(x.iter().chain(&y).all(|x| x.abs() < 20.0), "{} in block {i}", most(&x).max(most(&y)));
        assert!((0.0..1e-3).contains(&r.amperes), "{} A in block {i}", r.amperes);
    }
    println!("strayed and missed: {:?}", r.path.troubles());
    assert_eq!(r.path.troubles()[1], 0);
    r.clear();
    for v in [PLAYING, CHANCE] {
        let rest = most(&through(&mut r, v, &[0.0; 48_000]));
        println!("at rest {rest:.1e}");
        assert!(rest < 1e-6);
    }
}
/// Moving a knob makes no sound of its own, and a host's coarse steps add no corners to what a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    let turn = |x: &[f32], base: [f32; 8], which: usize, block: usize| {
        let mut r = Hold::new(48e3);
        let mut out = vec![];
        for (i, x) in x.chunks(block).enumerate() {
            let mut v = base;
            let at = 0.5 - 0.5 * (TAU as f32 * 2.0 * (i * block) as f32 / 48e3).cos();
            v[which] = if which == 5 { -20.0 + 20.0 * at } else { at };
            out.extend(through(&mut r, v, x));
        }
        out
    };
    let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
    let tone = sine(48e3, 440.0, 0.1, 1.0);
    for (base, which) in [(PLAYING, 0), (PLAYING, 2), (PLAYING, 5), (CHANCE, 1), (CHANCE, 3), (CHANCE, 4)] {
        let silent = most(&turn(&[0.0; 48_000], base, which, 480));
        let (stepped, smooth) = (turn(&tone, base, which, 512), turn(&tone, base, which, 1));
        println!("knob {which}: silence {silent:.1e}; bends {:.4} against {:.4}", quick(&stepped[4800..]), quick(&smooth[4800..]));
        assert!(silent < 1e-5 && quick(&stepped[4800..]) < 1.15 * quick(&smooth[4800..]));
    }
}
/// At the usual rates the filter does the same, by the envelope of what it lets through.
#[test]
fn other_rates_agree() {
    let play = |sr: f64, v: [f32; 8]| {
        let x: Vec<f32> = (0..(1.5 * sr) as usize).map(|i| {
            let t = i as f64 / sr;
            // 20 harmonics, so that all rates have the same ones; each note dies away
            ((1..=20).map(|n| (TAU * 110.0 * n as f64 * t).sin() / n as f64).sum::<f64>() * 0.3 * (-(t % 0.5) * 5.0).exp()) as f32
        }).collect();
        let y = through(&mut Hold::new(sr as f32), v, &x);
        y.chunks((sr / 20.0) as usize).take(29).map(rms).collect::<Vec<f64>>()
    };
    // with a clock from outside, and no noise, so chance is out of it
    for v in [PLAYING, [0.4, 0.9, 1.0, 0.0, 0.7, 0.0, 0.25, 0.0]] {
        let at_48 = play(48e3, v);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let off = play(sr, v).iter().zip(&at_48).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
            println!("{v:?} at {sr}: at most {off:.2} dB off 48 kHz's in a twentieth of a second");
            assert!(off < 0.5);
        }
    }
}
/// The envelope is worked out once a sample, and the filter glides to it: four times as often changes next to nothing.
#[test]
fn once_a_sample_is_enough_for_what_moves_it() {
    for (hz, loud, range, limit) in [(110.0, 0.3, 1.0, 5.0), (440.0, 0.3, 0.4, 5.0), (3000.0, 0.1, 1.0, 40.0), (3000.0, 1.0, 1.0, 110.0)] {
        let range: f64 = range;
        let play = |finer: usize| {
            let sr = 48e3 * finer as f64;
            let mut m = Mover::new(sr as f32);
            (0..(0.5 * sr) as usize).map(|i| m.next(&knobs(By::Playing), (range * loud * (TAU * hz * i as f64 / sr).sin()) as f32, 0.0, None)).step_by(finer).collect::<Vec<f32>>()
        };
        let cents = play(1).iter().zip(play(4)).skip(480).fold(0.0f32, |m, (a, b)| m.max(1200.0 * (a / b).log2().abs()));
        println!("{hz} Hz, {loud} V, range {range}: at most {cents:.0} cents apart after 10 ms");
        assert!(cents < limit);
    }
}
/// From a clock outside: it steps at each beat and nowhere else, also when the first sample is one, and when a host's blocks cut the beat anywhere.
#[test]
fn it_steps_with_the_beat() {
    let (beat, sr) = (0.25f64, 48e3f64);
    for block in [64, 1000, 4096] {
        let mut r = Hold::new(48e3);
        let (mut steps, mut last) = (vec![], 0.0f32);
        let mut done = 0usize;
        while done < 96_000 {
            // looked at in short pieces, with the place each has by the song
            for i in (done..done + block).step_by(32) {
                let mut v = CHANCE;
                (v[6], v[7]) = (beat as f32, (i as f64 / sr / beat).rem_euclid(1.0) as f32);
                through(&mut r, v, &vec![0.0; 32.min(done + block - i)]);
                let held = r.mover.volts()[1];
                if (held - last).abs() > 1e-4 && steps.last().is_none_or(|at| i - at > 200) { steps.push(i) }
                last = held;
            }
            done += block;
        }
        println!("{block}: {steps:?}");
        assert!(steps.len() >= 7 && steps.iter().all(|i| { let off = *i as f64 / sr / beat; (off - off.round()).abs() * beat * sr < 40.0 }));
    }
}
/// One envelope for both sides: what is loud on one side moves the filter of the other too.
#[test]
fn both_sides_move_together() {
    let play = |other: f32| {
        let mut r = Hold::new(48e3);
        let mut l = sine(48e3, 1000.0, 0.01, 0.5);
        let mut right: Vec<f32> = sine(48e3, 220.0, 1.0, 0.5).iter().map(|x| x * other).collect();
        r.run(&PLAYING, &mut l, &mut right);
        (rms(&l[12_000..]), r.amperes)
    };
    let (alone, with) = (play(0.0), play(0.5));
    println!("{alone:?}, {with:?}");
    assert!(with.1 > 3.0 * alone.1 && (with.0 - alone.0).abs() > 3.0);
}
/// What it bends folds back, and a filter that lets one band through takes most of that away; at its worst with a loud tone that the peak stands on.
#[test]
fn bending_folds_little_back() {
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    let sr = 48e3;
    let mut far = false;
    for (hz, limit) in [(441.7, -70.0), (1102.0, -70.0), (3110.0, -60.0), (5002.0, -50.0)] {
        for loud in [0.1, 0.3, 1.0] {
            let y = through(&mut Hold::finer(sr as f32, finer), [1.0, 0.9, 0.0, 0.5, 0.4, 0.0, 0.0, 0.0], &sine(sr, hz, loud, 1.5));
            let y = &y[24_000..72_000];
            let level = |f: f64| {
                let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| {
                    let w = 0.5 - 0.5 * (TAU * i as f64 / 48e3).cos();
                    let (s, c) = (TAU * f * i as f64 / sr).sin_cos();
                    (a + *x as f64 * w * s, b + *x as f64 * w * c)
                });
                db(a.hypot(b).max(1e-9))
            };
            let folded = (1..(400e3 / hz) as usize).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs())
                .filter(|x| *x > 20.0 && *x < 20e3 && (x % hz).min(hz - x % hz) > 20.0);
            let (first, folded) = (level(hz), folded.map(|f| (level(f), f)).fold((f64::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a }));
            println!("{hz} Hz at {loud}: folded {:.1} dB at {:.0} Hz", folded.0 - first, folded.1);
            // with RANGE full up the envelope's load pushes the sound to one side, and a tone like this one then drives the first chip out of its supply. Four steps a sample instead of two bring it to -59 to -73
            far |= folded.0 - first > if hz > 5e3 && loud == 1.0 { -34.0 } else { limit };
        }
    }
    assert!(!far);
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for v in [PLAYING, CHANCE] {
        for loud in [1.0, 3.0] {
            let mut r = Hold::new(48e3);
            through(&mut r, v, &sine(48e3, 110.0, loud, 1.0));
            let y = through(&mut r, v, &vec![0.0; (TAIL_S * 48e3) as usize]);
            let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
            println!("{loud}: {:.1e} after 0.5 s, {:.1e} after 1, {:.1e} after {TAIL_S}", left(0.5), left(1.0), left(TAIL_S));
            assert!(left(TAIL_S) < 1e-4);
        }
    }
}
/// What a host's meters show, and where chance puts the peak.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..240_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    let mut off = 0.0f64;
    for by in [PLAYING, CHANCE] {
        for range in [0.1, 0.4, 1.0] {
            let mut v = by;
            (v[0], v[5]) = (range, INFO.knobs[5].default);
            let y = through(&mut Hold::new(48e3), v, &x);
            println!("mode {}, range {range}: pink noise at {:.1} dB, {:+.1} dB, peak {:.2}", v[2], rms(&x), rms(&y) - rms(&x), most(&y));
            // LEVEL starts where music at an ordinary level stays about as loud
            off = off.max(if range == 0.4 { (rms(&y) - rms(&x)).abs() } else { 0.0 });
        }
    }
    for (spread, middle) in [(INFO.knobs[3].default, INFO.knobs[4].default), (0.0, 0.0), (0.0, 0.2), (0.0, 0.5), (0.0, 1.0), (1.0, 0.2), (0.5, 0.2), (0.5, 0.5)] {
        let mut r = Hold::new(48e3);
        let mut v = CHANCE;
        (v[1], v[3], v[4]) = (1.0, spread, middle);
        let mut at: Vec<f64> = (0..400).map(|_| { through(&mut r, v, &[0.0; 4000]); peak_hz(r.amperes as f64) }).collect();
        at.sort_by(f64::total_cmp);
        println!("spread {spread}, middle {middle}: peak from {:.0} to {:.0} Hz, half of them {:.0} to {:.0}", at[8], at[391], at[100], at[300]);
    }
    assert!(off < 3.0);
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let chord = |i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / 48000.0).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..48_000).map(|_| noise.next()).collect();
    for (name, loud) in [("chord", 0.0), ("chord", 0.1), ("chord", 1.0), ("noise", 0.1), ("noise", 1.0)] {
        for v in [PLAYING, CHANCE] {
            let mut r = Hold::finer(48e3, finer);
            let x: Vec<f32> = (0..48_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); std::hint::black_box(through(&mut r, v, x)); t.elapsed().as_secs_f64() * 48e3 / x.len() as f64 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{name} {loud}, mode {}: {:.1} % of a core at a quarter of the blocks, {:.1} at half", v[2], 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2]);
        }
    }
    println!("sums {:?}", Path::new(RATE).steps.count());
}
/// After a loud note and silence, a soft note meets a filter that has closed again: silence to the last bit is no other than one with a trace of hiss.
#[test]
fn it_closes_in_silence() {
    for loud_range in [0.4, 1.0] {
        for gap in [0.2, 0.5, 1.0, 3.0] {
            let soft = |hiss: f32| {
                let mut s = Slot::new(&INFO, 48e3);
                let v = [loud_range, 0.9, 0.0, 0.4, 0.2, 0.0, 0.0, 0.0];
                let mut play = |x: Vec<f32>| { let (mut l, mut r) = (x.clone(), x); for (l, r) in l.chunks_mut(256).zip(r.chunks_mut(256)) { s.process(true, &v, l, r) } l };
                play(sine(48e3, 220.0, 0.5, 0.5));
                play((0..(gap * 48e3) as usize).map(|i| if i % 2 == 0 { hiss } else { -hiss }).collect());
                rms(&play(sine(48e3, 300.0, 0.003, 0.3))[240..1200])
            };
            let (silence, hiss) = (soft(0.0), soft(3e-6));
            println!("RANGE {loud_range}, {gap} s: a soft note starts at {silence:.1} dB, after hiss at {hiss:.1}");
            assert!((silence - hiss).abs() < 0.5);
        }
    }
    // and then it rests
    let mut s = Slot::new(&INFO, 48e3);
    let (mut l, mut r) = (sine(48e3, 220.0, 1.0, 0.5), sine(48e3, 220.0, 1.0, 0.5));
    s.process(true, &PLAYING, &mut l, &mut r);
    s.process(true, &PLAYING, &mut [0.0; 96_000], &mut [0.0; 96_000]);
    assert!(!s.sounding());
}
/// Told once for a whole block, as a host does it, it jumps on the beat wherever in the block that is, and once.
#[test]
fn a_beat_inside_a_block_is_on_time() {
    let play = |block: usize, beat: f64| {
        let mut s = Slot::new(&INFO, 48e3);
        let (mut l, mut r) = (sine(48e3, 700.0, 0.3, 1.0), sine(48e3, 700.0, 0.3, 1.0));
        for (i, (l, r)) in l.chunks_mut(block).zip(r.chunks_mut(block)).enumerate() {
            let place = ((i * block) as f64 / 48e3 / beat).rem_euclid(1.0) as f32;
            s.process(true, &[0.4, 0.9, 1.0, 0.4, 0.2, 0.0, beat as f32, place], l, r);
        }
        l
    };
    // beats 5, 10, 40, 700 and 1000 samples into a block of 1024
    for at in [12_293, 12_298, 12_328, 12_988, 13_288] {
        let beat = at as f64 / 48e3;
        let (fine, none) = (play(32, beat), play(32, 50.0));
        for block in [256, 1024, 4096] {
            let y = play(block, beat);
            let jump = (6000..48_000).find(|i| (y[*i] - none[*i]).abs() > 1e-4).unwrap();
            let off = y.iter().zip(&fine).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
            println!("beat at {at}, blocks of {block}: heard at {jump}, at most {off:.1e} from blocks of 32");
            assert!((0..60).contains(&(jump as i64 - at as i64)) && off < 1e-3);
        }
    }
}
