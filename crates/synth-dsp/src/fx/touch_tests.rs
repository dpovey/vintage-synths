use super::{*, circuit::peak_hz};
use crate::bench;
use std::f64::consts::TAU;

/// `touch_written.rs` is the circuit's list of sums as code. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp touch::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/touch_written.rs"), "touch_circuit.rs", |rate| Path::new(rate).steps)
}
/// `scripts/touch_circuit.py wiring` asks for it, and compares it with its own.
#[test]
fn netlist() { bench::hand_over(&Path::netlist()) }

/// `scripts/fxmatch.py` plays it by this, with the light standing still.
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = Path::new(job.rate);
        path.pots([0.0, job.knob("peak")]);
        path.light(1.0 / job.knob("cell"), false);
        move |volts| path.process([volts; 2])[2][0]
    });
}

const RATE: f64 = 48_000.0 * (1 << DOUBLINGS) as f64;
/// Gain, peak, mode, range, drive, sweep, level.
const PLAYING: [f32; 7] = [0.6, 0.5, 1.0, 0.0, 1.0, 0.33, 0.0];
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
fn through(r: &mut Touch, v: [f32; 7], x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    r.run(&v, &mut l, &mut right);
    l
}
fn with(mut v: [f32; 7], change: &[(usize, f32)]) -> [f32; 7] {
    for (i, x) in change { v[*i] = *x }
    v
}
/// The sound path standing still: ohms of GAIN and PEAK, ohms of a sensor, and RANGE.
fn still(gain: f64, peak: f64, cell: f64, low: bool) -> Path {
    let mut path = Path::new(RATE);
    path.pots([gain, peak]);
    path.range(low as u8 as f64);
    path.light(1.0 / cell, low);
    path
}
/// The numbers are those that `scripts/touch_circuit.py tested` prints.
#[test]
fn the_sound_path_is_the_one_that_ngspice_has() {
    let mut far = 0;
    for (out, gain, peak, cell, low, theirs) in SMALL {
        for (hz, theirs) in [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0].into_iter().zip(theirs) {
            let mut path = still(gain, peak, cell, low);
            let [y] = bench::harmonics(RATE, hz, 1e-5, 0.5, |x| path.process([x; 2])[out][0]);
            let ours = db(y * 1e5);
            println!("out {out}, {gain} {peak} {cell} {low}, {hz} Hz: {ours:.2} dB, ngspice {theirs}");
            // with the peak at 19 kHz, which only SWEEP turned far up reaches, putting it right at so coarse a step leaves HP lower
            far += ((ours - theirs).abs() > match cell { 4800.0 => 2.5, _ if hz < 5e3 => 0.2, _ => 0.5 }) as usize;
        }
    }
    for (out, hz, volts, gain, peak, cell, theirs) in LOUD {
        let mut path = still(gain, peak, cell, false);
        let y: [f64; 5] = bench::harmonics(RATE, hz, volts, 0.5, |x| path.process([x; 2])[out][0]);
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        let off = ours.iter().zip(&theirs[1..]).filter(|x| *x.1 > -50.0).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("out {out}, {hz} Hz, {volts} V, {gain} {peak} {cell}: {:.4} {ours:.1?}, ngspice {theirs:?}; off {:.2} dB and {off:.2}, {:?}", y[0], db(y[0] / theirs[0]), path.troubles());
        far += (db(y[0] / theirs[0]).abs() > 0.4 || off > 0.1 || path.troubles()[1] > 0) as usize;
    }
    assert_eq!(far, 0);
}
/// High, band or low; ohms of GAIN, PEAK and a sensor; RANGE at LOW; dB at the six frequencies.
const SMALL: [(usize, f64, f64, f64, bool, [f64; 6]); 6] = [
    (2, 0.0, 0.0, 10000000.0, false, [33.92, 34.76, 38.49, 20.18, -0.06, -17.31]),
    (2, 1000000.0, 15000.0, 45000.0, false, [-13.82, -13.8, -13.68, -12.21, -10.88, -34.24]),
    (1, 0.0, 15000.0, 13000.0, false, [-12.23, -1.34, 8.26, 18.87, 29.8, 44.67]),
    (1, 0.0, 150000.0, 13000.0, true, [-4.16, 6.74, 16.39, 27.64, 52.81, 30.57]),
    (0, 100000.0, 150000.0, 45000.0, true, [-54.92, -33.94, -14.21, 23.81, 8.24, 7.21]),
    (0, 0.0, 0.0, 4800.0, false, [-77.91, -56.56, -37.44, -16.5, 2.74, 20.9]),
];
/// High, band or low; hertz and volts in; ohms of GAIN, PEAK and a sensor; volts of the first harmonic, and dB of the second to the fifth below it.
const LOUD: [(usize, f64, f64, f64, f64, f64, [f64; 5]); 7] = [
    (2, 110.0, 0.1, 0.0, 0.0, 13000.0, [5.2031, -142.2, -145.7, -148.2, -150.1]),
    (2, 110.0, 0.3, 0.0, 0.0, 13000.0, [9.7242, -80.2, -13.1, -86.8, -27.9]),
    (0, 110.0, 0.3, 0.0, 0.0, 13000.0, [0.0931, -83.9, -4.9, -63.9, 0.9]),
    (1, 440.0, 0.3, 0.0, 15000.0, 45000.0, [10.0278, -82.3, -10.5, -83.4, -16.3]),
    (1, 1000.0, 0.3, 33000.0, 150000.0, 45000.0, [0.9921, -155.7, -148.0, -155.7, -155.7]),
    (2, 1000.0, 1.0, 0.0, 15000.0, 13000.0, [10.1528, -63.8, -9.8, -64.2, -14.7]),
    (0, 1000.0, 1.0, 100000.0, 0.0, 13000.0, [0.0329, -115.8, -115.6, -115.8, -115.8]),
];

/// What the mover does with a tone for 0.3 s and then silence.
fn moved(sr: f64, volts: f64, hz: f64, down: bool) -> Vec<[f32; 3]> {
    let mut m = Mover::new(sr as f32);
    m.clear(down, 3.9e3);
    (0..(1.25 * sr) as usize).map(|i| {
        let t = i as f64 / sr;
        m.next(if t < 0.3 { (volts * (TAU * hz * t).sin()) as f32 } else { 0.0 }, down, 3.9e3);
        m.shows()
    }).collect()
}
/// `scripts/touch_circuit.py moves` prints them: volts of the envelope, milliamperes in the lamp, kiloohms of a sensor.
#[test]
fn the_light_is_the_one_that_ngspice_has() {
    const AT: [f64; 9] = [0.003, 0.01, 0.03, 0.1, 0.29, 0.33, 0.4, 0.6, 1.2];
    let mut far = 0;
    for (volts, hz, down, envelope, lamp, ohms) in MOVES {
        for sr in [48e3, 192e3] {
            let y = moved(sr, volts, hz, down);
            let ours = AT.map(|t| y[(t * sr) as usize]);
            println!("{volts} V, {hz} Hz, {down} at {sr}: {:.3?} V {:.3?} mA {:.1?} k\n   ngspice {envelope:.3?} {lamp:.3?} {ohms:.1?}", ours.map(|x| x[0]), ours.map(|x| x[1]), ours.map(|x| x[2]));
            let cents: Vec<i32> = ours.iter().zip(ohms).map(|(o, r)| (1200.0 * ((1.0 / o[2] as f64 + 1.0 / 220.0) / (1.0 / r + 1.0 / 220.0)).log2()).round() as i32).collect();
            println!("   cents off: {cents:?}");
            // by how far the peak is off, as a pitch; while the lamp is just coming on, a sample more or less is much
            for (i, (o, r)) in ours.iter().zip(ohms).enumerate() {
                let hz = |k: f64| 1.0 / k + 1.0 / 220.0;
                far += ((hz(o[2] as f64) / hz(r)).log2().abs() > if i < 2 { 0.1 } else { 0.05 }) as usize;
            }
        }
    }
    assert_eq!(far, 0);
}
/// Volts and hertz from the first chip, and whether DRIVE is at DOWN.
const MOVES: [(f64, f64, bool, [f64; 9], [f64; 9], [f64; 9]); 8] = [
    (0.2, 110.0, false, [-0.1824, 5.831, 6.6939, 6.9534, 7.0216, 4.8905, 1.0825, -0.0651, -0.0652], [0.0, 1.4951, 1.6123, 1.6112, 1.611, 1.254, 0.2776, 0.0, 0.0], [9998.77, 141.97, 22.57, 13.49, 13.41, 16.16, 48.79, 313.43, 1003.49]),
    (1.0, 110.0, false, [-0.1827, 6.7144, 7.0851, 7.3139, 7.3063, 7.3458, 5.9528, 0.0178, -0.0652], [0.0, 1.6122, 1.6107, 1.6097, 1.6098, 1.6096, 1.5264, 0.0046, 0.0], [9998.77, 113.67, 21.33, 13.5, 13.42, 13.43, 13.71, 194.91, 906.91]),
    (1.0, 1000.0, false, [4.2079, 6.7575, 7.1941, 7.2261, 7.2465, 7.3459, 6.069, 0.0207, -0.0652], [1.0789, 1.612, 1.6102, 1.6101, 1.61, 1.6096, 1.5561, 0.0053, 0.0], [951.97, 70.39, 19.96, 13.49, 13.42, 13.43, 13.56, 192.68, 905.11]),
    (5.0, 440.0, false, [3.6311, 6.7276, 7.2174, 7.2736, 7.2684, 7.3457, 7.3457, 7.3458, 0.2915], [0.931, 1.6122, 1.6101, 1.6099, 1.6099, 1.6096, 1.6096, 1.6096, 0.0747], [1042.62, 71.01, 19.99, 13.49, 13.42, 13.43, 13.43, 13.43, 101.35]),
    (8.0, 110.0, false, [-0.1829, 6.8206, 7.1208, 7.3234, 7.3242, 7.3454, 7.3455, 7.3456, 7.3459], [0.0, 1.6118, 1.6105, 1.6097, 1.6097, 1.6096, 1.6096, 1.6096, 1.6096], [9998.77, 110.8, 21.27, 13.5, 13.42, 13.43, 13.43, 13.43, 13.43]),
    (0.2, 110.0, true, [-0.166, 6.6578, 7.0336, 7.2832, 7.274, 5.1078, 1.3062, -0.0566, -0.0566], [1.6407, 0.1135, 0.014, 0.0, 0.0, 0.5239, 1.5303, 1.6402, 1.6402], [13.18, 19.92, 49.28, 146.89, 388.81, 234.88, 18.43, 13.18, 13.18]),
    (1.0, 440.0, true, [3.652, 6.7398, 7.2208, 7.276, 7.2573, 7.3345, 7.3345, 0.5406, -0.0566], [0.9093, 0.0918, 0.0, 0.0, 0.0, 0.0, 0.0, 1.6377, 1.6402], [14.49, 24.17, 53.51, 151.13, 396.99, 446.26, 530.78, 14.75, 13.18]),
    (5.0, 440.0, true, [3.6996, 6.7781, 7.2343, 7.2891, 7.2875, 7.3341, 7.3341, 7.3342, 7.3345], [0.8967, 0.0817, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [14.51, 24.25, 53.58, 151.21, 397.06, 446.33, 530.85, 761.66, 1378.64]),
];
/// Where `clear` puts it is where it stays.
#[test]
fn it_starts_at_rest() {
    for down in [false, true] {
        let mut m = Mover::new(48e3);
        m.clear(down, 3.9e3);
        let before = m.shows();
        for _ in 0..240_000 { m.next(0.0, down, 3.9e3); }
        println!("{before:?} to {:?}", m.shows());
        assert!(before.iter().zip(m.shows()).all(|(a, b)| (a - b).abs() < 1e-3 * a.abs().max(1.0)));
    }
}
/// The code and the lists say the same to the last bit, while the filter is swept and both sides hear something else.
#[test]
fn code_and_lists_agree() {
    let play = |change: fn(&mut crate::steps::Steps<2>)| {
        let mut path = still(1e4, 3e4, 1e5, false);
        change(&mut path.steps);
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..48_000).map(|i| {
            path.light(1e-6 * 200f64.powf(0.5 - 0.5 * (TAU * 5.0 * i as f64 / RATE).cos()), false);
            path.process([(TAU * 147.0 * i as f64 / RATE).sin(), 0.3 * noise.next() as f64])[1]
        }).collect();
        (y, path.troubles()[1])
    };
    let code = play(|_| ());
    assert!(code.1 == 0 && code == play(|s| s.by_lists()));
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let chord = |i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / 48000.0).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..48_000).map(|_| noise.next()).collect();
    for (name, loud) in [("chord", 0.0), ("chord", 0.1), ("chord", 1.0), ("noise", 0.1), ("noise", 1.0)] {
        for v in [PLAYING, with(PLAYING, &[(0, 1.0), (1, 1.0), (2, 2.0)])] {
            let mut r = Touch::finer(48e3, finer);
            let x: Vec<f32> = (0..48_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); std::hint::black_box(through(&mut r, v, x)); t.elapsed().as_secs_f64() * 48e3 / x.len() as f64 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{name} {loud}, GAIN {}: {:.1} % of a core at a quarter of the blocks, {:.1} at half; {:?}", v[0], 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2], r.path.troubles());
        }
    }
    for loud in [0.1, 1.0] {
        let (mut r, x) = (Touch::new(48e3), noise.iter().map(|x| loud * x).collect::<Vec<_>>());
        let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); for x in x.chunks(RUN) { r.pass(&PLAYING, x, x) } t.elapsed().as_secs_f64() * 48e3 / x.len() as f64 }).collect();
        times.sort_by(f64::total_cmp);
        println!("off, noise {loud}: {:.2} % of a core at half of the blocks; {:?}", 100.0 * times[times.len() / 2], r.mover.shows());
    }
    println!("sums {:?}", Path::new(RATE).steps.count());
}
#[test]
fn a_microvolt_is_not_heard() {
    for (gain, cell) in [(1e4, 1e6), (1e4, 45e3), (0.0, 13e3)] {
        let play = |nudge: f64| {
            let mut path = still(gain, 15e3, cell, false);
            (0..96_000).map(|i| path.process([0.3 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[1][0]).collect::<Vec<f64>>()
        };
        let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("{gain} ohms, {cell:.0e}: {most:.1e} V");
        assert!(most < 5e-4);
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, all knobs jumping, and the loudest samples that are let in: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut r = Touch::new(48_000.0);
    let mut noise = crate::Noise::new(3);
    for i in 0..300 {
        let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
        let mut v: [f32; 7] = std::array::from_fn(|_| 0.5 + 0.5 * noise.next());
        (v[2], v[6]) = ((i % 3) as f32, 0.0);
        r.run(&v, &mut x, &mut y);
        assert!(x.iter().chain(&y).all(|x| x.abs() < 25.0), "{} in block {i}", most(&x).max(most(&y)));
        assert!((0.0..1e-3).contains(&r.siemens), "{} S in block {i}", r.siemens);
    }
    println!("strayed and missed: {:?}", r.path.troubles());
    assert_eq!(r.path.troubles()[1], 0);
    r.clear();
    for drive in [0.0, 1.0] {
        let rest = most(&through(&mut r, with(PLAYING, &[(4, drive)]), &[0.0; 48_000]));
        println!("at rest {rest:.1e}");
        assert!(rest < 1e-6);
    }
}
/// Moving a knob makes no sound of its own, and a host's coarse steps add no corners to what a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    let turn = |x: &[f32], which: usize, block: usize| {
        let mut r = Touch::new(48e3);
        let mut out = vec![];
        for (i, x) in x.chunks(block).enumerate() {
            let at = 0.5 - 0.5 * (TAU as f32 * 2.0 * (i * block) as f32 / 48e3).cos();
            let to = match which { 2 => (2.0 * at).round(), 3 | 4 => at.round(), 6 => -20.0 + 20.0 * at, _ => at };
            out.extend(through(&mut r, with(PLAYING, &[(which, to)]), x));
        }
        out
    };
    let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
    let tone = sine(48e3, 440.0, 0.03, 1.0);
    for which in 0..7 {
        let silent = most(&turn(&[0.0; 48_000], which, 480));
        let (stepped, smooth) = (turn(&tone, which, 512), turn(&tone, which, 1));
        println!("knob {which}: silence {silent:.1e}; bends {:.4} against {:.4}", quick(&stepped[4800..]), quick(&smooth[4800..]));
        assert!(silent < 1e-5 && quick(&stepped[4800..]) < 1.2 * quick(&smooth[4800..]));
    }
}
/// At the usual rates the filter does the same, by the envelope of what it lets through.
#[test]
fn other_rates_agree() {
    let play = |sr: f64, v: [f32; 7]| {
        let x: Vec<f32> = (0..(1.5 * sr) as usize).map(|i| {
            let t = i as f64 / sr;
            // 20 harmonics, so that all rates have the same ones; each note dies away
            ((1..=20).map(|n| (TAU * 110.0 * n as f64 * t).sin() / n as f64).sum::<f64>() * 0.1 * (-(t % 0.5) * 5.0).exp()) as f32
        }).collect();
        let y = through(&mut Touch::new(sr as f32), v, &x);
        y.chunks((sr / 20.0) as usize).take(29).map(rms).collect::<Vec<f64>>()
    };
    for v in [PLAYING, with(PLAYING, &[(2, 0.0), (4, 0.0)]), with(PLAYING, &[(2, 2.0), (3, 1.0)]), with(PLAYING, &[(0, 0.3), (1, 1.0), (2, 0.0), (3, 1.0), (5, 1.0)])] {
        let at_48 = play(48e3, v);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let off = play(sr, v).iter().zip(&at_48).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
            println!("{v:?} at {sr}: at most {off:.2} dB off 48 kHz's in a twentieth of a second");
            assert!(off < 0.6);
        }
    }
}
/// The lamp and the sensor are worked out once a sample, and the filter glides to them: four times as often changes next to nothing.
#[test]
fn once_a_sample_is_enough_for_what_moves_it() {
    for (hz, volts, limit) in [(110.0, 0.05, 10.0), (440.0, 0.2, 20.0), (3000.0, 0.2, 40.0), (3000.0, 5.0, 60.0)] {
        for down in [false, true] {
            let pitch = |x: &[f32; 3]| 1.0 / x[2] + 1.0 / 220.0;
            let (one, four) = (moved(48e3, volts, hz, down), moved(192e3, volts, hz, down));
            let cents = one.iter().zip(four.iter().step_by(4)).skip(480).fold(0.0f32, |m, (a, b)| m.max(1200.0 * (pitch(a) / pitch(b)).log2().abs()));
            println!("{hz} Hz, {volts} V, DOWN {down}: at most {cents:.0} cents apart after 10 ms");
            assert!(cents < limit);
        }
    }
}
/// One lamp for both sides: what is loud on one side moves the filter of the other too.
#[test]
fn both_sides_move_together() {
    let play = |other: f32| {
        let mut r = Touch::new(48e3);
        let mut l = sine(48e3, 1000.0, 0.001, 0.5);
        let mut right: Vec<f32> = sine(48e3, 220.0, 1.0, 0.5).iter().map(|x| x * other).collect();
        r.run(&PLAYING, &mut l, &mut right);
        (rms(&l[12_000..]), peak_hz(r.siemens as f64, true))
    };
    let (alone, with) = (play(0.0), play(0.1));
    println!("{alone:?}, {with:?}");
    assert!(with.1 > 3.0 * alone.1 && (with.0 - alone.0).abs() > 3.0);
}
/// What it bends folds back: chips that run out of supply clip hard, and HIGH and BAND keep what is up there.
#[test]
fn bending_folds_little_back() {
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    let sr = 48e3;
    let mut far = false;
    for mode in [0.0, 1.0, 2.0] {
        for hz in [441.7, 1102.0, 3110.0] {
            for (loud, gain) in [(0.1, 0.6), (0.3, 0.9), (1.0, 1.0)] {
                // the last asks 36 V of a chip that has 8: nearly a square wave
                let limit = match (gain == 1.0, hz == 3110.0) { (true, true) => -20.0, (true, _) => -50.0, _ => -55.0 };
                let y = through(&mut Touch::finer(sr as f32, finer), with(PLAYING, &[(0, gain), (2, mode)]), &sine(sr, hz, loud, 1.5));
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
                // against the loudest harmonic: HIGH has little of the first
                let whole = (1..=(20e3 / hz) as usize).map(|n| level(hz * n as f64)).fold(f64::MIN, f64::max);
                let folded = folded.map(|f| (level(f), f)).fold((f64::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a });
                println!("mode {mode}, {hz} Hz at {loud}, GAIN {gain}: folded {:.1} dB at {:.0} Hz", folded.0 - whole, folded.1);
                far |= folded.0 - whole > limit;
            }
        }
    }
    assert!(!far);
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for v in [PLAYING, with(PLAYING, &[(1, 1.0)]), with(PLAYING, &[(4, 0.0)])] {
        for loud in [0.3, 3.0] {
            let mut r = Touch::new(48e3);
            through(&mut r, v, &sine(48e3, 110.0, loud, 1.0));
            let y = through(&mut r, v, &vec![0.0; (TAIL_S * 48e3) as usize]);
            let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
            println!("{loud}: {:.1e} after 0.5 s, {:.1e} after 1, {:.1e} after {TAIL_S}", left(0.5), left(1.0), left(TAIL_S));
            assert!(left(TAIL_S) < 1e-4);
        }
    }
}
/// What a host's meters show, and where the peak gets to.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..240_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    let mut off = 0.0f64;
    for mode in [0.0, 1.0, 2.0] {
        for (gain, peak) in [(0.3, 0.5), (INFO.knobs[0].default, INFO.knobs[1].default), (1.0, 1.0)] {
            let v = with(PLAYING, &[(0, gain), (1, peak), (2, mode), (6, INFO.knobs[6].default)]);
            let y = through(&mut Touch::new(48e3), v, &x);
            println!("mode {mode}, GAIN {gain}, PEAK {peak}: pink noise at {:.1} dB, {:+.1} dB, peak {:.2}", rms(&x), rms(&y) - rms(&x), most(&y));
            // LEVEL starts where music at an ordinary level stays about as loud
            if mode == 1.0 && gain == INFO.knobs[0].default { off = (rms(&y) - rms(&x)).abs() }
        }
    }
    // a plucked string, soft and hard: where the peak is after so many ms
    for gain in [0.2, 0.4, 0.6, 0.8] {
        for loud in [0.03, 0.1, 0.3] {
            let mut r = Touch::new(48e3);
            let x: Vec<f32> = (0..48_000).map(|i| { let t = i as f64 / 48e3; (loud * (-t * 4.0).exp() * (1..8).map(|n| (TAU * 110.0 * n as f64 * t).sin() / n as f64).sum::<f64>()) as f32 }).collect();
            let at: Vec<u32> = x.chunks(480).map(|x| { through(&mut r, with(PLAYING, &[(0, gain)]), x); peak_hz(r.siemens as f64, true) as u32 }).collect();
            println!("GAIN {gain}, string at {loud}: peak at {:?} Hz after 10, 20, 50, 100, 200, 400, 600, 900 ms", [0, 1, 4, 9, 19, 39, 59, 89].map(|i| at[i]));
        }
    }
    assert!(off < 3.0);
}
/// After a loud note and silence, a soft note meets the filter where it would be: silence to the last bit is no other than one with a trace of hiss.
#[test]
fn it_goes_on_moving_in_silence() {
    for drive in [1.0, 0.0] {
        for gap in [0.2, 1.0, 4.0] {
            let soft = |hiss: f32| {
                let mut s = Slot::new(&INFO, 48e3);
                let v = with(PLAYING, &[(4, drive)]);
                let mut play = |x: Vec<f32>| { let (mut l, mut r) = (x.clone(), x); for (l, r) in l.chunks_mut(256).zip(r.chunks_mut(256)) { s.process(true, &v, l, r) } l };
                play(sine(48e3, 220.0, 0.3, 0.5));
                play((0..(gap * 48e3) as usize).map(|i| if i % 2 == 0 { hiss } else { -hiss }).collect());
                rms(&play(sine(48e3, 300.0, 0.0003, 0.3))[240..1200])
            };
            let (silence, hiss) = (soft(0.0), soft(3e-6));
            println!("DRIVE {drive}, {gap} s: a soft note starts at {silence:.1} dB, after hiss at {hiss:.1}");
            assert!((silence - hiss).abs() < 0.5);
        }
    }
    // and then, resting, it costs nothing more
    for drive in [1.0, 0.0] {
        let v = with(PLAYING, &[(4, drive)]);
        let mut r = Touch::new(48e3);
        through(&mut r, v, &sine(48e3, 220.0, 0.3, 0.5));
        let rests = (0..40).position(|_| { r.rest(&v, 12_000); r.mover.rests(v[4] < 0.5, under_lamp(v[5])) });
        println!("DRIVE {drive}: rests after {rests:?} quarter seconds");
        assert!(rests.is_some());
    }
}
/// A soft click dies away at every rate with PEAK full, wherever the lamp puts the peak. What comes after something loud is in `nothing_howls_at`.
#[test]
fn it_never_howls() {
    for sr in [44.1e3, 48e3, 88.2e3, 96e3, 192e3] {
        for sweep in [0.33, 0.8, 0.9, 1.0] {
            let rate = Touch::new(sr as f32).rate.hertz();
            // the lamp as bright as it gets
            let mut mover = Mover::new(48e3);
            let lit = (0..48_000).map(|i| mover.next(if i % 100 < 50 { -5.0 } else { 5.0 }, false, under_lamp(sweep))).fold(0.0, f32::max) as f64;
            let mut path = Path::new(rate);
            path.pots([1e6, POTS[1] as f64]);
            path.light(lit, false);
            let y: Vec<f64> = (0..(0.2 * rate) as usize).map(|i| path.process([if i < 4 { 1e-3 } else { 0.0 }; 2])[1][0]).collect();
            let [first, last] = [&y[..y.len() / 20], &y[y.len() * 9 / 10..]].map(|part| part.iter().fold(0.0f64, |m, y| m.max(y.abs())));
            println!("{sr} Hz, SWEEP {sweep}: peak at {:.0} Hz, a click rings at {first:.1e} V, after 180 ms at {last:.1e}", peak_hz(lit, false));
            assert!(last < 1e-3 * first);
        }
    }
}

/// Something loud, and then silence or a trace of hiss, through the whole effect with GAIN full: whatever SWEEP and PEAK are, nothing goes on sounding. A howl is 8 V.
/// `FINER=1` tries more places of both.
fn nothing_howls_at(sr: f64) {
    let (sweeps, peaks): (&[f32], &[f32]) = if std::env::var("FINER").is_ok() {
        (&[0.33, 0.5, 0.55, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0], &[0.0, 0.5, 0.6, 0.7, 0.85, 1.0])
    } else { (&[0.6, 0.7, 0.8, 0.9, 1.0], &[0.5, 0.7, 1.0]) };
    let mut worst = (0.0f32, String::new());
    let mut far = 0;
    for down in [true, false] {
        for (kind, name) in ["a full-scale click", "a burst of 5 V", "noise at 3 times full scale"].into_iter().enumerate() {
            // a click is too short for the lamp: in UP the filter stays shut
            if kind == 0 && !down { continue }
            // after something loud DOWN takes a while to open again
            let after = if down && kind > 0 { 1.6 } else { 0.25 };
            for &sweep in sweeps {
                for &peak in peaks {
                    for hiss in [0.0, 3e-5] {
                        let mut noise = crate::Noise::new(9);
                        let (loud, end) = ((0.12 * sr) as usize, ((0.12 + after) * sr) as usize);
                        let x: Vec<f32> = (0..end).map(|i| {
                            let t = i as f64 / sr;
                            hiss * noise.next() + if i >= loud { 0.0 } else {
                                match kind { 0 => (i == loud - 1) as u8 as f32, 1 => if t % 250e-6 < 100e-6 { 5.0 } else { 0.0 }, _ => 3.0 * noise.next() }
                            }
                        }).collect();
                        let mut r = Touch::new(sr as f32);
                        let y = through(&mut r, [1.0, peak, 1.0, 1.0, !down as u8 as f32, sweep, 0.0], &x);
                        let left = most(&y[end - (0.04 * sr) as usize..]);
                        let case = format!("DOWN {down}, {name}, SWEEP {sweep}, PEAK {peak}, hiss {hiss:.0e}: {left:.1e} V, peak at {:.0} Hz", peak_hz(r.siemens as f64, false));
                        if left > worst.0 { worst = (left, case.clone()) }
                        if left > 1.0 { far += 1; println!("{sr} Hz, {case}") }
                    }
                }
            }
        }
    }
    println!("{sr} Hz: {far} howl; the loudest left is {}", worst.1);
    assert_eq!(far, 0);
}
#[test]
fn nothing_loud_starts_a_howl_at_44100() { nothing_howls_at(44.1e3) }
#[test]
fn nothing_loud_starts_a_howl_at_48000() { nothing_howls_at(48e3) }
#[test]
fn nothing_loud_starts_a_howl_at_88200() { nothing_howls_at(88.2e3) }
#[test]
fn nothing_loud_starts_a_howl_at_96000() { nothing_howls_at(96e3) }
#[test]
fn nothing_loud_starts_a_howl_at_192000() { nothing_howls_at(192e3) }
/// A voltage that stood at the input is still in GAIN's capacitor when the effect goes to rest: that it is gone then is no loud note. A soft note meets the filter where it is after a
/// trace of hiss, with which the effect never rests.
#[test]
fn a_voltage_that_stood_is_no_note() {
    let mut far = false;
    for volts in [0.5, 1.0, -1.0] {
        for gain in [0.0, 0.1, 0.3, 0.6, 1.0] {
            for (mode, drive) in [(0.0, 1.0), (1.0, 1.0), (0.0, 0.0)] {
                for gap in [1.0, 2.15, 3.0] {
                    let soft = |hiss: f32| {
                        let mut s = Slot::new(&INFO, 48e3);
                        let v = with(PLAYING, &[(0, gain), (2, mode), (4, drive)]);
                        let mut play = |x: Vec<f32>| { let (mut l, mut r) = (x.clone(), x); for (l, r) in l.chunks_mut(256).zip(r.chunks_mut(256)) { s.process(true, &v, l, r) } l };
                        play(vec![volts; 96_000]);
                        play((0..(gap * 48e3) as usize).map(|i| if i % 2 == 0 { hiss } else { -hiss }).collect());
                        let y = play(sine(48e3, 300.0, 0.01, 0.1));
                        // without what stands
                        [&y[160..960], &y[1920..4800]].map(|y| { let m = y.iter().sum::<f32>() / y.len() as f32; rms(&y.iter().map(|x| x - m).collect::<Vec<_>>()) })
                    };
                    let (silence, hiss) = (soft(0.0), soft(3e-6));
                    let off = silence.iter().zip(hiss).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
                    if off > 0.5 { println!("{volts} V, GAIN {gain}, mode {mode}, DRIVE {drive}, {gap} s: {off:.1} dB off") }
                    far |= off > 1.5;
                }
            }
        }
    }
    assert!(!far);
}

/// Cents between two places of the peak.
fn cents(a: f32, b: f32) -> f64 {
    1200.0 * (peak_hz(a as f64, true) / peak_hz(b as f64, true)).log2()
}
/// Off, the lamp follows what goes past as it does while the effect is on: through GAIN's amplifier, up to its rail and after the sound.
#[test]
fn the_lamp_follows_while_it_is_off() {
    let mut most = [0.0f64; 3];
    for sr in [44.1e3, 96e3] {
        for (gain, loud) in [(0.0, 1.0), (0.3, 0.1), (0.6, 0.03), (0.6, 0.5), (1.0, 0.01), (1.0, 1.0)] {
            for drive in [1.0, 0.0] {
                let v = with(PLAYING, &[(0, gain), (4, drive)]);
                let (mut on, mut off) = (Touch::new(sr as f32), Touch::new(sr as f32));
                let mut x = sine(sr, 110.0, loud, 0.4);
                x.extend(sine(sr, 1000.0, 0.3 * loud, 0.2));
                // ticks with silence to the bit between them
                x.extend((0..(0.2 * sr) as usize).map(|i| { let t = i as f64 / sr; if (t / 0.012).fract() < 0.17 { (loud * (TAU * 330.0 * t).sin()) as f32 } else { 0.0 } }));
                x.extend(vec![0.0; (0.8 * sr) as usize]);
                let at: Vec<[f32; 2]> = x.chunks(RUN).map(|x| {
                    through(&mut on, v, x);
                    off.pass(&v, x, x);
                    [on.mover.siemens(), off.mover.siemens()]
                }).collect();
                // by how far it is outside of where the other goes within a run of samples, a third to two thirds of a millisecond, either way: where the light comes or goes, a sample is much
                // tones; ticks; the silence after
                let mut far = [0.0f64; 3];
                for (i, w) in at.windows(3).enumerate() {
                    let (low, high) = w.iter().fold((f32::MAX, 0.0f32), |(a, b), x| (a.min(x[0]), b.max(x[0])));
                    let t = ((i + 1) * RUN) as f64 / sr;
                    let far = &mut far[(t >= 0.6) as usize + (t >= 0.8) as usize];
                    *far = far.max(cents(low, w[1][1])).max(cents(w[1][1], high));
                }
                println!("{sr} Hz, GAIN {gain}, {loud}, DRIVE {drive}: at most {far:.1?} cents apart");
                for (most, far) in most.iter_mut().zip(far) { *most = most.max(far) }
            }
        }
    }
    // a tick's edge is steeper by itself than after the finer steps and their filter, and in DOWN what is left of the light counts; in silence it stops where `rests` lets it, a semitone from the end at most
    assert!(most[0] < 5.0 && most[1] < 200.0 && most[2] < 100.0, "{most:?}");
}
/// Off, it hears both sides, and it doesn't matter in how many samples at a time.
#[test]
fn off_it_hears_both_sides_in_any_blocks() {
    let (x, none) = (sine(48e3, 1000.0, 0.3, 0.3), vec![0.0; 14_400]);
    let after = |left: &[f32], right: &[f32], n: usize| {
        let mut r = Touch::new(48e3);
        for (l, r2) in left.chunks(n).zip(right.chunks(n)) { r.pass(&PLAYING, l, r2) }
        r.mover.siemens()
    };
    let (left, right, rest) = (after(&x, &none, RUN), after(&none, &x, RUN), after(&none, &none, RUN));
    println!("from rest, left moves it by {:.0} cents and right by {:.0}", cents(left, rest), cents(right, rest));
    assert!(left == right && cents(left, rest) > 1200.0);
    for n in [1, 5, 32] { assert_eq!(after(&x, &x, n), after(&x, &x, RUN), "{n}") }
}
/// Switched on under a note that sounds, the filter is where it would be if it had been on all the time; and off, it lets the sound through to the bit.
#[test]
fn switched_on_under_a_note_it_is_where_the_note_has_it() {
    let light = |s: &Slot| unsafe { &*(&raw const *s.effect).cast::<Touch>() }.mover.siemens();
    for (hz, loud, gain) in [(220.0, 0.3, 0.6), (41.0, 0.3, 0.3), (220.0, 0.03, 0.6), (1000.0, 1.0, 1.0)] {
        let x = sine(48e3, hz, loud, 1.0);
        for drive in [1.0, 0.0] {
            let v = with(PLAYING, &[(0, gain), (4, drive)]);
            // what it sounds like, and the light after each run of samples
            let play = |on: fn(f64) -> bool, rested: bool| {
                let mut s = Slot::new(&INFO, 48e3);
                let (mut l, mut r, mut lights) = (x.clone(), x.clone(), vec![]);
                for (i, (l, r)) in l.chunks_mut(RUN).zip(r.chunks_mut(RUN)).enumerate() {
                    if rested && i * RUN == 24_000 { s.clear() }
                    s.process(on((i * RUN) as f64 / 48e3), &v, l, r);
                    lights.push(light(&s));
                }
                (l, lights)
            };
            // on from the start; switched on after 0.5 s; on for a while, off, and on again; switched on after 0.5 s from a lamp at rest
            let (always, late, again, rested) = (play(|_| true, false), play(|t| t >= 0.5, false), play(|t| !(0.2..0.5).contains(&t), false), play(|t| t >= 0.5, true));
            assert_eq!(late.0[..24_000], x[..24_000]);
            let far = |y: &[f32]| y.iter().zip(&always.1).skip(24_000 / RUN).map(|(a, b)| cents(*a, *b).abs()).fold(0.0, f64::max);
            let [late_by, again_by, rested_by] = [&late, &again, &rested].map(|y| far(&y.1));
            // after 50 ms it has faded in
            let beside = |y: &[f32]| rms(&y[26_400..31_200]) - rms(&always.0[26_400..31_200]);
            println!("{hz} Hz at {loud}, GAIN {gain}, DRIVE {drive}: {late_by:.1} cents from one that was on, on again {again_by:.1}, from a lamp at rest {rested_by:.0}; {:.2}, {:.2} and {:.2} dB", beside(&late.0), beside(&again.0), beside(&rested.0));
            assert!(late_by < 10.0 && again_by < 10.0 && rested_by > 500.0);
            assert!(beside(&late.0).abs() < 0.5 && beside(&again.0).abs() < 0.5);
        }
    }
}
/// Off and in silence it comes to rest, and a voltage that stands or a sample that is no number does it no harm.
#[test]
fn off_it_rests_and_nothing_throws_it() {
    for drive in [1.0, 0.0] {
        let v = with(PLAYING, &[(4, drive)]);
        let mut r = Touch::new(48e3);
        for x in sine(48e3, 220.0, 1.0, 0.5).chunks(RUN) { r.pass(&v, x, x) }
        r.pass(&v, &[f32::NAN, 1e30, f32::INFINITY], &[0.0, f32::NEG_INFINITY, -1e30]);
        for _ in 0..1500 { r.pass(&v, &[0.5; RUN], &[0.5; RUN]) }
        assert!(r.mover.siemens().is_finite() && r.sound.is_finite());
        let rests = (0..30_000).position(|_| { r.pass(&v, &[0.0; RUN], &[0.0; RUN]); r.mover.rests(v[4] < 0.5, under_lamp(v[5])) });
        println!("DRIVE {drive}: rests after {:?} s", rests.map(|n| n * RUN / 48_000));
        assert!(rests.is_some());
        // a reset is a new start all the same
        r.renew();
        assert!(r.fresh && r.sound == 0.0);
    }
}
