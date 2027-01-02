use super::super::tests::{corner, db, run, set, sine, sounds};
use super::*;

const SR: f32 = 48_000.0;
/// How loud a soft tone comes out at each of these, in dB against how it went in.
fn curve(sr: f32, knobs: &[(&str, f32)], hz: &[f64]) -> Vec<f64> {
    let values = set(&INFO, knobs);
    hz.iter().map(|hz| {
        let secs = (8.0 / hz).max(0.15);
        let n = ((secs * hz).round() / hz * sr as f64).round() as usize;
        let wait = (if *hz < 300.0 { 1.2f64 } else { 0.2 } * sr as f64) as usize;
        let mut l: Vec<f32> = (0..wait + n).map(|i| (0.01 * (std::f64::consts::TAU * (hz * i as f64 / sr as f64).fract()).sin()) as f32).collect();
        let mut r = l.clone();
        Slot::new(&INFO, sr).process(true, &values, &mut l, &mut r);
        let y = &l[wait..];
        let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (std::f64::consts::TAU * (hz * (wait + i) as f64 / sr as f64).fract()).sin_cos(); (a + *y as f64 * s, b + *y as f64 * c) });
        20.0 * (2.0 * a.hypot(b) / n as f64 / 0.01).log10()
    }).collect()
}
/// The largest curve of each family on the maker's page of the EQP-1A, read by eye to about 0.4 dB: the knob, the switch and its step, hertz and dB. All readings that were made.
type Family = (&'static str, &'static str, f32, &'static [(f64, f64)]);
const PRINTED: [Family; 11] = [
    ("lowboost", "low", 0.0, &[(10.0, 15.7), (20.0, 12.0), (50.0, 6.3), (100.0, 2.8), (200.0, 0.9)]),
    ("lowboost", "low", 1.0, &[(10.0, 16.5), (20.0, 14.7), (50.0, 10.2), (100.0, 6.0), (200.0, 2.4), (300.0, 1.2)]),
    ("lowboost", "low", 2.0, &[(10.0, 16.6), (20.0, 16.2), (50.0, 14.2), (100.0, 10.6), (200.0, 5.5), (300.0, 3.7), (500.0, 1.7)]),
    ("lowboost", "low", 3.0, &[(10.0, 16.5), (50.0, 15.7), (100.0, 13.3), (200.0, 9.0), (500.0, 4.0), (1000.0, 1.6)]),
    ("lowatten", "low", 0.0, &[(10.0, -19.3), (20.0, -16.8), (50.0, -11.3), (100.0, -7.0), (200.0, -3.3)]),
    ("lowatten", "low", 1.0, &[(10.0, -19.6), (20.0, -18.5), (50.0, -15.4), (100.0, -11.5), (200.0, -6.5), (300.0, -4.3), (500.0, -2.2), (1000.0, -0.9)]),
    ("lowatten", "low", 2.0, &[(10.0, -19.8), (50.0, -18.0), (100.0, -15.5), (200.0, -10.5), (300.0, -8.0), (500.0, -4.8), (1000.0, -2.3), (2000.0, -1.0)]),
    ("lowatten", "low", 3.0, &[(10.0, -19.7), (50.0, -18.6), (100.0, -17.5), (200.0, -14.3), (500.0, -8.7), (1000.0, -4.3), (2000.0, -1.6)]),
    ("highatten", "cut", 0.0, &[(500.0, -2.5), (1000.0, -5.1), (2000.0, -9.7), (5000.0, -16.0), (10e3, -18.5), (20e3, -19.1)]),
    ("highatten", "cut", 1.0, &[(500.0, -0.7), (1000.0, -1.8), (2000.0, -4.8), (5000.0, -11.5), (10e3, -16.2), (20e3, -18.6)]),
    ("highatten", "cut", 2.0, &[(2000.0, -2.2), (5000.0, -6.9), (10e3, -11.7), (20e3, -16.1)]),
];
/// The second transformer's henries are fitted to the bass's curves but for these two, and so to none of the treble's.
const HELD: [(&str, f32); 2] = [("lowboost", 0.0), ("lowatten", 1.0)];
#[test]
fn its_curves_are_those_that_the_maker_printed() {
    let (mut all, mut held) = (vec![], vec![]);
    for (knob, switch, at, points) in PRINTED {
        let hz: Vec<f64> = points.iter().map(|p| p.0).collect();
        let [flat, full] = [0.0, 1.0].map(|k| curve(SR, &[(knob, k), (switch, at)], &hz));
        let off: Vec<f64> = points.iter().zip(full.iter().zip(&flat)).map(|(p, (a, b))| a - b - p.1).collect();
        println!("{knob} {switch} {at}: off by {off:.1?} dB at {hz:?}");
        all.extend(&off);
        if HELD.contains(&(knob, at)) { held.extend(off) }
    }
    let [all, held] = [all, held].map(|o| {
        let (rms, worst) = ((o.iter().map(|o| o * o).sum::<f64>() / o.len() as f64).sqrt(), o.iter().fold(0.0f64, |m, o| m.max(o.abs())));
        println!("{rms:.2} dB rms over {} readings, {worst:.1} at most", o.len());
        (rms, worst)
    });
    assert!(all.0 < 0.6 && all.1 < 1.9 && held.0 < 0.7 && held.1 < 1.4);
}
/// Each at what its switch says, and as high as the maker's page promises for a sharp one, 18 dB, or a little more.
#[test]
fn the_treble_rises_where_the_switch_says() {
    for (high, hz) in [3e3, 4e3, 5e3, 8e3, 10e3, 12e3, 16e3].into_iter().enumerate() {
        for (width, least, most) in [(0.0, 17.5, 20.0), (1.0, 9.5, 12.0)] {
            let at: Vec<f64> = (-6..=6).map(|i| hz * 2f64.powf(i as f64 / 24.0)).collect();
            let y = curve(SR, &[("high", high as f32), ("highboost", 1.0), ("width", width)], &at);
            let (i, top) = y.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap();
            println!("{hz} Hz, width {width}: {top:.1} dB at {:.0} Hz", at[i]);
            assert!((if width > 0.0 { 2..=7 } else { 4..=8 }).contains(&i) && (least..most).contains(top), "{hz} {width}");
        }
    }
}
/// The maker: even within a decibel from 20 to 20,000 cycles. Ours loses a little more at the very top.
#[test]
fn with_its_knobs_at_0_it_takes_and_gives_nothing() {
    let hz = [20.0, 50.0, 100.0, 1000.0, 5000.0, 10e3, 15e3, 20e3];
    let y = curve(SR, &[], &hz);
    println!("{y:.4?} dB at {hz:?}");
    assert!(y[3].abs() < 0.005 && y[..6].iter().all(|y| (-1.0..0.3).contains(y)) && y[7] > -1.6);
}
#[test]
fn its_valves_stand_where_the_drawing_says() {
    let (is, drawn) = (circuit::volts(), [140.0, 1.3, 1.1, 31.0, 40.0]);
    println!("{is:.2?} V, drawn {drawn:?}");
    for (a, b) in is.iter().zip(drawn) { assert!((a / b - 1.0).abs() < 0.08, "{a} {b}") }
}

/// From `scripts/eq_circuit.py curves`, ngspice on a netlist that was typed apart from ours: dB from the input to the line at these hertz, with the iron left out. Ours are 0.2 dB below at 8 and 15 kHz
/// beside a sharp peak at 16: that is what the steps of 192 kHz cost.
const HERTZ: [f64; 7] = [20.0, 60.0, 200.0, 1000.0, 3000.0, 8000.0, 15_000.0];
const SPICE: [[f64; 7]; 5] = [
    [0.79, 0.78, 0.78, 0.76, 0.64, 0.12, -0.41],
    [13.03, 11.60, 4.32, -2.28, 0.46, 0.35, -0.23],
    [14.09, 7.10, 1.93, 1.04, 2.45, 7.76, 17.64],
    [-18.73, -17.91, -14.09, -9.26, -13.67, -18.93, -20.88],
    [0.79, 0.79, 0.84, 1.80, 2.71, -1.21, -3.52],
];
/// From `scripts/eq_circuit.py drive`: a tone's peak volts from grid to grid, and those of its first three harmonics on the line.
const DRIVEN: [(f64, [f64; 3]); 4] = [(0.1, [0.79810, 0.00001, 0.00001]), (1.0, [7.97776, 0.00104, 0.00054]), (1.8, [14.34479, 0.00368, 0.00381]), (3.0, [23.81501, 0.01340, 0.02395])];
/// The rate that the circuits run at.
const FAST: f64 = 192e3;
/// A tone's harmonics, from the first, in whole turns of it from `from` on.
fn harmonics(y: &[f64], from: usize, hz: f64, sr: f64, count: usize) -> Vec<f64> {
    (1..=count).map(|k| {
        let (a, b) = y[from..].iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (std::f64::consts::TAU * (k as f64 * hz * i as f64 / sr).fract()).sin_cos(); (a + y * s, b + y * c) });
        2.0 * a.hypot(b) / (y.len() - from) as f64
    }).collect()
}
#[test]
fn its_curves_are_those_of_a_netlist() {
    let values = Values::read();
    let at = |low: usize, high: usize, cut: usize| values.chosen(low, high, cut);
    let flat = Place { low_boost: 0.0, low_cut: 0.0, high_boost: 0.0, high_cut: 0.0, width: 0.5, chosen: at(2, 3, 1) };
    let places = [
        flat,
        Place { low_boost: 0.5, low_cut: 0.5, ..flat },
        Place { low_boost: 1.0, high_boost: 1.0, width: 0.0, chosen: at(0, 6, 1), ..flat },
        Place { high_cut: 1.0, low_cut: 1.0, chosen: at(3, 3, 0), ..flat },
        Place { high_boost: 0.5, width: 1.0, high_cut: 0.5, chosen: at(2, 0, 2), ..flat },
    ];
    let mut worst = 0.0f64;
    for (place, want) in places.iter().zip(SPICE) {
        let is = HERTZ.map(|hz| {
            let mut net = Network::new(values.clone(), FAST);
            let mut path = [Path::new(&values).without_iron()];
            net.set(place, &mut path);
            let mut amplifier = Amplifier::new(FAST, values.before_grids()).without_iron();
            let (wait, n) = ((FAST * 1.5) as usize, (FAST * (4.0 / hz).max(0.05)) as usize);
            let y: Vec<f64> = (0..wait + n).map(|i| amplifier.process(net.process(&mut path[0], 0.02 * (std::f64::consts::TAU * (hz * i as f64 / FAST).fract()).sin()))).collect();
            20.0 * (harmonics(&y, wait, hz, FAST, 1)[0] / 0.01).log10()
        });
        println!("{is:.2?}\n{want:.2?} ngspice");
        for (a, b) in is.iter().zip(want) { worst = worst.max((a - b).abs()) }
    }
    println!("{worst:.2} dB apart at most");
    assert!(worst < 0.25);
}
#[test]
fn its_harmonics_are_those_of_a_netlist() {
    for (volts, want) in DRIVEN {
        let mut amplifier = Amplifier::new(FAST, Values::read().before_grids()).without_iron();
        let wait = (1.5 * FAST) as usize;
        let y: Vec<f64> = (0..wait + 19_200).map(|i| amplifier.process(volts * (std::f64::consts::TAU * (1000.0 * i as f64 / FAST).fract()).sin())).collect();
        let is = harmonics(&y, wait, 1000.0, FAST, 3);
        println!("{volts} V: {is:.5?}, ngspice {want:?}");
        assert!((is[0] / want[0] - 1.0).abs() < 0.005);
        for k in [1, 2] { assert!((is[k] - want[k]).abs() < 0.15 * want[k] + 3e-5, "harmonic {} at {volts} V", k + 1) }
    }
}
/// Percent of all harmonics, and of the second and the third, for a tone at so many dBm into the line.
fn distortion(knobs: &[(&str, f32)], hz: f64, dbm: f64) -> [f64; 3] {
    let peak = 0.7746 * 2f64.sqrt() * 10f64.powf(dbm / 20.0) / FULL_V;
    let n = 48_000;
    let mut l: Vec<f32> = (0..2 * n).map(|i| (peak * (std::f64::consts::TAU * (hz * i as f64 / SR as f64).fract()).sin()) as f32).collect();
    let mut r = l.clone();
    Slot::new(&INFO, SR).process(true, &set(&INFO, knobs), &mut l, &mut r);
    let y: Vec<f64> = l.iter().map(|y| *y as f64).collect();
    let h = harmonics(&y, n, hz, SR as f64, 7);
    [h[1..].iter().map(|x| x * x).sum::<f64>().sqrt(), h[1], h[2]].map(|x| 100.0 * x / h[0])
}
/// The maker: 0.15 % at +10 dBm, and +21 dBm at most. What there is comes from the iron, so the bass has most of it, and it grows as the sound does.
#[test]
fn it_is_as_clean_as_the_maker_says_but_for_its_deepest_bass() {
    let of = |hz: f64, dbm: f64| { let d = distortion(&[], hz, dbm); println!("{hz} Hz at {dbm:+} dBm: {:.3} %, second {:.3}, third {:.3}", d[0], d[1], d[2]); d };
    let [deep, deeper, low, mid] = [of(20.0, 0.0), of(20.0, 18.0), of(50.0, 10.0), of(1000.0, 10.0)];
    let loud = [of(50.0, 21.0), of(1000.0, 21.0)];
    assert!(low[0] < 0.15 && mid[0] < 0.02 && loud[1][0] < 0.1);
    assert!((0.05..0.4).contains(&deep[0]) && (0.5..1.5).contains(&deeper[0]) && deeper[2] > 5.0 * deeper[1]);
}
/// What is assumed of the second valve's halves makes the second harmonic in the middle, and nothing else does.
#[test]
fn halves_that_differ_make_the_even_harmonics() {
    let of = |unlike: f64| {
        let mut a = Amplifier::with(FAST, Values::read().before_grids(), unlike);
        let y: Vec<f64> = (0..307_200).map(|i| a.process((std::f64::consts::TAU * (1000.0 * i as f64 / FAST).fract()).sin())).collect();
        let h = harmonics(&y, 288_000, 1000.0, FAST, 3);
        [h[1] / h[0], h[2] / h[0]].map(|x| 100.0 * x)
    };
    let [alike, apart] = [of(0.0), of(0.05)];
    println!("second and third harmonic at +17 dBm: {alike:.4?} % with halves alike, {apart:.4?} % with 5 % between them and the usual");
    assert!(alike[0] < 0.001 && apart[0] > 0.005 && (alike[1] / apart[1] - 1.0).abs() < 0.1);
}
/// Driven harder and turned down again by as much, a soft sound keeps its loudness, and a loud one gets dirty.
#[test]
fn the_drive_changes_the_dirt_and_not_the_loudness() {
    let x: Vec<f32> = sounds(1.0)[0].iter().map(|x| 0.1 * x).collect();
    let play = |drive: f32| db(&run(&mut Slot::new(&INFO, SR), true, &set(&INFO, &[("drive", drive)]), &x)[0][9600..]);
    println!("{:.2?} dB at a drive of -18, 0 and 18", [play(-18.0), play(0.0), play(18.0)]);
    for d in [-18.0, 18.0] { assert!((play(d) - play(0.0)).abs() < 0.3) }
    let dirt = [-18.0, 0.0, 18.0].map(|d| distortion(&[("drive", d)], 100.0, 4.0)[0]);
    println!("{dirt:.3?} % of 100 Hz at the line's +4 dBu");
    assert!(dirt[0] < dirt[1] && dirt[1] < dirt[2] && dirt[2] > 0.1);
}
/// The key takes the boosts and cuts out and leaves the valves and the iron in, as the maker says.
#[test]
fn with_its_key_out_it_is_as_with_its_knobs_at_0() {
    let x = &sounds(0.3)[1];
    let turned = [("lowboost", 0.7), ("lowatten", 0.3), ("highboost", 0.6), ("highatten", 0.4)];
    let play = |k: &[(&str, f32)]| run(&mut Slot::new(&INFO, SR), true, &set(&INFO, k), x);
    assert!(play(&[&turned[..], &[("in", 0.0)]].concat()) == play(&[]) && play(&turned) != play(&[]) && play(&[])[0] != *x);
}
#[test]
fn its_sides_are_two_amplifiers() {
    let x = sounds(0.2)[0].clone();
    let (mut l, mut r) = (x.clone(), vec![0.0; x.len()]);
    Slot::new(&INFO, SR).process(true, &set(&INFO, &[]), &mut l, &mut r);
    assert!(r.iter().all(|y| y.abs() < 1e-9) && db(&l) > -40.0);
    // one works for both as long as they are the same: to the bit as if each had worked from the start, also when they part later
    let (one, mut two) = (sounds(0.4)[1].clone(), sounds(0.4)[1].clone());
    for (y, n) in two[9_001..].iter_mut().zip(&sounds(0.4)[0]) { *y += 0.3 * n }
    let v = set(&INFO, &[("lowboost", 0.5), ("drive", 12.0)]);
    let play = |apart: bool| {
        let (mut e, mut l, mut r) = (Equalizer::new(SR), one.clone(), two.clone());
        e.alike = !apart;
        e.run(&v, &mut l[..9_000], &mut r[..9_000]);
        assert!(e.alike != apart && l[..9_000] == r[..9_000]);
        e.run(&v, &mut l[9_000..], &mut r[9_000..]);
        assert!(!e.alike && l[9_100..] != r[9_100..]);
        [l, r]
    };
    assert!(play(false) == play(true));
}
/// From a millionth of full scale to a hundredth, the gain is one: no valve or iron has a threshold.
#[test]
fn the_softest_sound_is_treated_as_a_soft_one() {
    for hz in [50.0, 1000.0] {
        let gain = |peak: f32| { let x: Vec<f32> = sine(hz, 1.0).iter().map(|x| x * peak).collect(); db(&run(&mut Slot::new(&INFO, SR), true, &set(&INFO, &[("lowboost", 0.5)]), &x)[0][24_000..].iter().map(|y| y / peak).collect::<Vec<_>>()) };
        let is = [1e-6, 1e-4, 1e-2].map(gain);
        println!("{hz} Hz: {is:.3?} dB");
        assert!((is[0] - is[2]).abs() < 0.02 && (is[1] - is[2]).abs() < 0.02);
    }
}
#[test]
fn it_sounds_the_same_at_any_rate() {
    let knobs = [("lowboost", 0.6), ("highboost", 0.5), ("highatten", 0.3)];
    let hz = [50.0, 500.0, 3000.0, 8000.0, 12_000.0];
    let want = curve(SR, &knobs, &hz);
    for sr in [8_000.0, 32_000.0, 44_100.0, 88_200.0, 96_000.0, 192_000.0, 384_000.0] {
        let fits: Vec<f64> = hz.into_iter().filter(|hz| *hz < 0.35 * sr as f64).collect();
        let off: Vec<f64> = curve(sr, &knobs, &fits).iter().zip(&want).map(|(a, b)| a - b).collect();
        println!("{sr}: {off:.2?} dB from 48 kHz");
        assert!(off.iter().all(|o| o.abs() < 0.05), "{sr}");
    }
}
/// Noise thirty times too loud with every knob jumping: every sample is solved, and it comes back to silence within the tail that the host is told.
#[test]
fn it_survives_anything_and_comes_to_rest() {
    for (sr, seeds) in [(8_000.0, 40), (SR, 10), (384_000.0, 2)] {
        let (mut peak, mut last, mut missed, mut hard) = (0.0f32, 0.0f32, 0, 0);
        for seed in 1..=seeds {
            let (mut c, mut noise) = (Equalizer::new(sr), crate::Noise::new(seed));
            for k in 0..600 {
                let v: Vec<f32> = INFO.knobs.iter().map(|k| k.min + (k.max - k.min) * (0.5 + 0.5 * noise.next())).collect();
                let (mut l, mut r): (Vec<f32>, Vec<f32>) = (0..48).map(|_| (30.0 * noise.next(), 30.0 * noise.next())).unzip();
                c.run(&v, &mut l, &mut r);
                peak = l.iter().chain(&r).fold(peak, |m, y| m.max(y.abs()));
                assert!(peak.is_finite(), "{seed} {k}");
            }
            missed += c.amplifiers.iter().map(Amplifier::missed).sum::<usize>();
            hard += c.amplifiers.iter().map(Amplifier::hard).sum::<usize>();
            let v = set(&INFO, &[("lowboost", 1.0)]);
            for i in 0..(2.5 * sr) as usize / 32 {
                let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
                c.run(&v, &mut l, &mut r);
                if l.iter().chain(&r).any(|y| y.abs() > 1e-5) { last = last.max(32.0 * i as f32 / sr) }
            }
        }
        println!("{sr}: peak {peak:.1}, {hard} looked for from elsewhere, missed {missed}, below -100 dB after {last:.2} s at most, of {seeds} noises");
        assert!(missed <= may_miss(hard) && peak < 200.0 && last < TAIL_S, "{peak} {last}");
    }
}
/// How far the worst of a tone's folded harmonics lies below the tone, in dB; the harmonic and where it is heard.
fn worst_fold(sr: f32, drive: f32, peak: f32, hz: f32) -> (f32, usize, f32) {
    let n = sr as usize / 2;
    let mut l: Vec<f32> = (0..2 * n).map(|i| peak * (std::f64::consts::TAU * (hz as f64 * i as f64 / sr as f64).fract()).sin() as f32).collect();
    let mut r = l.clone();
    Slot::new(&INFO, sr).process(true, &set(&INFO, &[("drive", drive)]), &mut l, &mut r);
    let y = &l[n..];
    let loud = |hz: f32| {
        let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| {
            let (s, c) = (std::f64::consts::TAU * (hz as f64 * i as f64 / sr as f64).fract()).sin_cos();
            let w = (1.0 - (std::f64::consts::TAU * i as f64 / n as f64).cos()) * *y as f64;
            (a + w * s, b + w * c)
        });
        a.hypot(b) as f32
    };
    let tone = loud(hz);
    (2..40).filter_map(|k| {
        let made = k as f32 * hz;
        let at = made.rem_euclid(sr).min(sr - made.rem_euclid(sr));
        (made > 0.5 * sr && at > 100.0 && (1..8).all(|h| (at - h as f32 * hz).abs() > 60.0)).then(|| (20.0 * (tone / loud(at)).log10(), k, at))
    }).fold((f32::MAX, 0, 0.0), |m, x| if x.0 < m.0 { x } else { m })
}
#[test]
fn little_folds_back() {
    let mut bad = vec![];
    for sr in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
        for (drive, peak, least) in [(0.0, 0.5, 80.0), (0.0, 1.0, 70.0), (18.0, 0.13, 70.0), (18.0, 1.0, 16.0)] {
            let worst = [3137.0, 5937.0, 7411.0, 10_007.0, 14_009.0, 16_001.0, 19_001.0].map(|hz| (worst_fold(sr, drive, peak, hz), hz)).into_iter().fold(((f32::MAX, 0, 0.0), 0.0), |m, x| if x.0.0 < m.0.0 { x } else { m });
            println!("{sr}, drive {drive}, peak {peak}: the worst of seven tones is {} Hz, whose harmonic {} is heard at {:.0} Hz, {:.1} dB below it", worst.1, worst.0.1, worst.0.2, worst.0.0);
            if worst.0.0 < least { bad.push((sr, drive, peak)) }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
/// However the host cuts its blocks, also with knobs that move: to the last bit.
#[test]
fn the_size_of_a_block_changes_nothing() {
    let x: Vec<f32> = sounds(0.5)[1].iter().map(|x| 0.3 * x).collect();
    let (low, high): (Vec<f32>, Vec<f32>) = INFO.knobs.iter().map(|k| (k.min, k.max)).unzip();
    let play = |n: usize| {
        let (mut s, mut l, mut r) = (Slot::new(&INFO, SR), x.clone(), x.clone());
        for (from, to, v) in [(0, 8000, &low), (8000, 16_011, &high), (16_011, x.len(), &low)] {
            for (l, r) in l[from..to].chunks_mut(n).zip(r[from..to].chunks_mut(n)) { s.process(true, v, l, r) }
        }
        [l, r].concat()
    };
    let want = play(480);
    for n in [1, 7, 33, 4800] {
        let off = play(n).iter().zip(&want).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        assert!(off == 0.0, "{n}: {off}");
    }
}
/// Each knob and switch from one end to the other under a low tone: no corner that the tone hasn't. And it ends where one that always stood there is.
#[test]
fn a_knob_or_a_switch_that_moves_makes_no_click() {
    let x: Vec<f32> = sine(100.0, 1.0).iter().map(|x| 0.1 * x).collect();
    // the switches do nothing while their knobs are at 0
    let base = [("lowboost", 0.5), ("lowatten", 0.3), ("highboost", 0.5), ("highatten", 0.5)];
    let mut bad = vec![];
    for (i, k) in INFO.knobs.iter().enumerate() {
        let (mut from, mut to) = (set(&INFO, &base), set(&INFO, &base));
        (from[i], to[i]) = (k.min, k.max);
        let mut s = Slot::new(&INFO, SR);
        let y = [run(&mut s, true, &from, &x[..19_200])[0].clone(), run(&mut s, true, &to, &x[19_200..])[0].clone()].concat();
        let stood = &run(&mut Slot::new(&INFO, SR), true, &to, &x)[0];
        let before = corner(&y[12_000..19_100]).max(corner(&stood[12_000..]));
        let off: Vec<f32> = y[43_200..].iter().zip(&stood[43_200..]).map(|(a, b)| a - b).collect();
        let (at, apart) = (corner(&y[19_100..]), db(&off) - db(&stood[43_200..]));
        println!("{}: the sharpest corner is {at:.6}, {before:.6} without the move; {apart:.0} dB apart at the end", k.name);
        if at > 2e-4 + before || apart > -50.0 { bad.push(k.name) }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
/// After a pause the knobs are at once where they were put in it; and after a reset, or after it was off, nothing is left of the last sound.
#[test]
fn a_pause_a_reset_and_the_switch() {
    let (was, is) = (set(&INFO, &[("level", -12.0), ("lowboost", 1.0)]), set(&INFO, &[("level", 6.0)]));
    let x: Vec<f32> = sine(200.0, 0.1).iter().map(|x| 0.1 * x).collect();
    let silence = vec![0.0; 3 * SR as usize];
    let mut s = Slot::new(&INFO, SR);
    run(&mut s, true, &was, &x);
    run(&mut s, true, &was, &silence);
    assert!(!s.sounding());
    run(&mut s, true, &is, &[0.0; 480]);
    let (late, fresh) = (run(&mut s, true, &is, &x), run(&mut Slot::new(&INFO, SR), true, &is, &x));
    let off = late[0].iter().zip(&fresh[0]).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    println!("{off:e} from a new one after a pause");
    assert!(off < 1e-3);
    let mut left = |end: &mut dyn FnMut(&mut Slot)| { run(&mut s, true, &was, &sounds(0.3)[0]); end(&mut s); run(&mut s, true, &was, &[0.0; 4800]).iter().flatten().fold(0.0f32, |m, y| m.max(y.abs())) };
    let [reset, off] = [left(&mut Slot::clear), left(&mut |s| { run(s, false, &was, &silence); })];
    println!("{reset:e} left after a reset, {off:e} after off and on again");
    assert!(reset < 1e-7 && off < 1e-7);
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    for sr in [SR, 192e3] {
        let mut noise = crate::Noise::new(3);
        let noise: Vec<f32> = (0..(2.0 * sr) as usize).map(|_| noise.next()).collect();
        let chord: Vec<f32> = (0..(2.0 * sr) as usize).map(|i| [110.0, 164.8, 220.0, 277.2, 329.6, 440.0].iter().map(|hz| 0.1 * (std::f32::consts::TAU * hz * i as f32 / sr).sin()).sum()).collect();
        for (name, x, knobs) in [("a chord", &chord, &[][..]), ("a chord, DRIVE 9", &chord, &[("drive", 9.0)]), ("noise at full scale", &noise, &[]), ("noise, treble up", &noise, &[("highboost", 1.0)]), ("noise, DRIVE 18", &noise, &[("drive", 18.0)])] {
            for apart in [false, true] {
                let (mut s, v) = (Slot::new(&INFO, sr), set(&INFO, knobs));
                let mut times: Vec<f64> = x.chunks(256).map(|x| { let (mut l, mut r) = (x.to_vec(), x.iter().map(|x| if apart { -x } else { *x }).collect::<Vec<_>>()); let t = std::time::Instant::now(); s.process(true, &v, &mut l, &mut r); 100.0 * t.elapsed().as_secs_f64() * sr as f64 / x.len() as f64 }).collect();
                times.sort_by(f64::total_cmp);
                println!("{sr} {name}, {}: {:.1} % of a core at half of the blocks, {:.1} at 99 of 100, {:.1} at most", if apart { "two sides" } else { "mono" }, times[times.len() / 2], times[times.len() * 99 / 100], times[times.len() - 1]);
            }
        }
    }
}
/// How many of the hard samples may keep the one before. Which are missed hangs on the last bits of the noise, and so on the processor.
fn may_miss(hard: usize) -> usize { 2 + hard / 1000 }
/// A kick and a snare, four to the second.
fn drums(sr: f32, secs: f32, seed: u32) -> Vec<f32> {
    let mut noise = crate::Noise::new(seed);
    (0..(secs * sr) as usize).map(|i| {
        let t = i as f64 / sr as f64;
        let (beat, hiss, at) = ((4.0 * t).fract() / 4.0, noise.next() as f64, |hz: f64| (std::f64::consts::TAU * hz).sin());
        let kick = at(50.0 * beat + 8.0 * (1.0 - (-30.0 * beat).exp())) * (-12.0 * beat).exp();
        let snare = if (4.0 * t) as usize % 2 == 1 { 0.9 * hiss * (-25.0 * beat).exp() + 0.5 * at(190.0 * beat) * (-30.0 * beat).exp() } else { 0.0 };
        (kick + snare).clamp(-1.0, 1.0) as f32
    }).collect()
}
#[test]
fn every_sample_is_solved() {
    let mut bad = vec![];
    for sr in [8_000.0, 44_100.0, SR, 88_200.0, 96_000.0, 192_000.0, 384_000.0] {
        for (name, gain, drives, jumps) in [("drums", 1.0, &[9.0, 18.0][..], false), ("noise", 1.0, &[0.0, 9.0, 18.0], false), ("noise thirty times too loud", 30.0, &[0.0], true)] {
            let (mut hard, mut missed) = (0, 0);
            for &drive in drives { for seed in 1..=3 {
                let secs = if sr > 96_000.0 { 0.5 } else { 1.0 };
                let mut noise = crate::Noise::new(seed);
                let x: Vec<f32> = if name == "drums" { drums(sr, secs, seed) } else { (0..(secs * sr) as usize).map(|_| gain * noise.next()).collect() };
                let (mut e, mut v) = (Equalizer::new(sr), set(&INFO, &[("drive", drive), ("lowboost", 0.5 * seed as f32 - 0.5)]));
                for c in x.chunks(48) {
                    if jumps { v = INFO.knobs.iter().map(|k| k.min + (k.max - k.min) * (0.5 + 0.5 * noise.next())).collect() }
                    e.run(&v, &mut c.to_vec(), &mut c.to_vec());
                }
                hard += e.amplifiers[0].hard();
                missed += e.amplifiers[0].missed();
            } }
            println!("{sr} {name}: {hard} samples looked for from elsewhere, {missed} missed");
            if missed > may_miss(hard) { bad.push((sr, name)) }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
/// After a low tone, cut off anywhere, which leaves its iron magnetised: nothing comes up by itself, and it is soon at rest.
#[test]
fn it_rests_after_the_lowest_notes() {
    let (mut longest, mut latest, mut rises) = (0.0f32, 0.0f32, 0.0f32);
    for (hz, peak, drive, low, boost) in [(20.0, 1.0, 0.0, 2.0, 1.0), (20.0, 0.5, 0.0, 2.0, 1.0), (20.0, 1.0, 0.0, 2.0, 0.0), (30.0, 1.0, 0.0, 2.0, 1.0), (40.0, 1.0, 0.0, 2.0, 1.0), (40.0, 0.5, 9.0, 2.0, 0.6), (40.0, 1.0, 18.0, 2.0, 1.0), (30.0, 0.5, 6.0, 1.0, 0.5), (25.0, 0.3, 0.0, 0.0, 1.0)] {
        for cut in [0.0, 0.25, 0.5, 0.75] {
            let v = set(&INFO, &[("drive", drive), ("lowboost", boost), ("low", low)]);
            let mut s = Slot::new(&INFO, SR);
            let x: Vec<f32> = (0..(SR as f64 * (1.0 + cut / hz)) as usize).map(|i| peak * (std::f64::consts::TAU * (hz * i as f64 / SR as f64).fract()).sin() as f32).collect();
            run(&mut s, true, &v, &x);
            let tops: Vec<f32> = (0..600).map_while(|_| s.sounding().then(|| run(&mut s, true, &v, &[0.0; 4800])[0].iter().fold(0.0f32, |m, y| m.max(y.abs())))).collect();
            let rests = 0.1 * tops.len() as f32;
            let last = 0.1 * tops.iter().rposition(|t| *t > 1e-5).map_or(0, |i| i + 1) as f32;
            // the loudest that comes after something softer, from a second on
            let (_, rise) = tops.iter().skip(10).fold((f32::MAX, 0.0f32), |(least, rise), t| (least.min(*t), if *t > 2.0 * least { rise.max(*t) } else { rise }));
            println!("{hz} Hz at {peak}, drive {drive}, step {low}, boost {boost}, cut off {cut} of a turn on: below -100 dB after {last:.1} s, at rest after {rests:.1}; comes up to {rise:e}");
            (longest, latest, rises) = (longest.max(rests), latest.max(last), rises.max(rise));
        }
    }
    println!("below -100 dB after {latest:.1} s, at rest after {longest:.1}; comes up to {rises:e}");
    // what the board is told is that, with some to spare
    assert!(Equalizer::new(SR).gap_s(&[]) == TAIL_S && latest > 0.5 * TAIL_S);
    assert!(latest <= TAIL_S && longest < 5.0 && rises < 1e-6);
}
/// The manual's table of boost and cut at once, and its settings to start from: dB against the knobs at 0.
#[test]
fn its_knobs_do_what_the_manual_says() {
    let hz = [30.0, 60.0, 100.0, 200.0, 300.0, 600.0, 1000.0, 3000.0, 12e3];
    let flat = curve(SR, &[], &hz);
    let mut furthest = 0.0f64;
    for (name, knobs, want) in KNOBS {
        let is: Vec<f64> = curve(SR, knobs, &hz).iter().zip(&flat).map(|(a, b)| a - b).collect();
        println!("    (\"{name}\", &{knobs:?}, {is:.1?}),");
        furthest = is.iter().zip(want).fold(furthest, |m, (a, b)| m.max((a - b).abs()));
    }
    assert!(furthest < 0.1, "{furthest}");
}
const KNOBS: [(&str, &[(&str, f32)], [f64; 9]); 9] = [
    ("BOOST 5", &[("lowboost", 0.5)], [7.8, 7.6, 7.2, 5.8, 4.4, 2.0, 0.9, 0.1, 0.0]),
    ("ATTEN 5", &[("lowatten", 0.5)], [-7.1, -7.0, -6.9, -6.5, -6.0, -4.2, -2.4, -0.2, 0.2]),
    ("BOOST 6, ATTEN 5", &[("lowboost", 0.6), ("lowatten", 0.5)], [8.2, 7.8, 6.8, 4.0, 1.4, -2.7, -2.7, -0.3, 0.2]),
    ("both 10", &[("lowboost", 1.0), ("lowatten", 1.0)], [15.0, 12.7, 9.5, 3.4, -1.2, -6.2, -3.0, -0.1, 0.2]),
    ("both 5 at 30 Hz", &[("low", 1.0), ("lowboost", 0.5), ("lowatten", 0.5)], [5.6, 4.7, 3.1, -0.6, -2.5, -2.1, -0.8, 0.3, 0.3]),
    ("BOOST 3, ATTEN 2 at 30 Hz", &[("low", 1.0), ("lowboost", 0.3), ("lowatten", 0.2)], [3.0, 2.9, 2.6, 1.6, 0.7, -0.6, -0.7, 0.2, 0.3]),
    ("3 kHz, BOOST 5", &[("high", 0.0), ("highboost", 0.5)], [0.0, 0.0, 0.0, 0.1, 0.1, 0.4, 1.1, 3.8, 0.7]),
    ("12 kHz, BROAD, BOOST 5", &[("high", 5.0), ("width", 1.0), ("highboost", 0.5)], [0.0, 0.0, 0.0, 0.0, 0.0, 0.1, 0.1, 1.0, 3.1]),
    ("ATTEN SEL 5, ATTEN 4", &[("cut", 0.0), ("highatten", 0.4)], [0.0, 0.0, 0.0, -0.1, -0.1, -0.5, -1.0, -2.5, -3.0]),
];
/// What each of the three irons does by itself at 20 Hz: percent of the third harmonic in its own part of the way, 17.4 V at its top going into the network and 1 V into the amplifier. And the second
/// harmonic, which the second valve's unlike halves make. What they leave standing in the output transformer is a tenth of it here (0.0423 without), and nothing that anyone hears.
#[test]
fn each_iron_has_its_own_part() {
    let values = Values::read();
    let place = Place { low_boost: 0.0, low_cut: 0.0, high_boost: 0.0, high_cut: 0.0, width: 0.5, chosen: values.chosen(2, 3, 1) };
    let tone = |volts: f64, i: usize| volts * (std::f64::consts::TAU * (20.0 * i as f64 / FAST).fract()).sin();
    let percent = |y: Vec<f64>| { let h = harmonics(&y, FAST as usize, 20.0, FAST, 3); [h[1], h[2]].map(|x| 100.0 * x / h[0]) };
    let long = (1.5 * FAST) as usize;
    let of = |which: Option<usize>| {
        let mut net = Network::new(values.clone(), FAST);
        let mut path = [Path::new(&values)];
        if let Some(i) = which { path[0] = path[0].clone().with_only(i) }
        net.set(&place, &mut path);
        percent((0..long).map(|i| net.process(&mut path[0], tone(17.4, i))).collect())
    };
    let mut a = Amplifier::new(FAST, values.before_grids());
    let amplifier = percent((0..long).map(|i| a.process(tone(1.0, i))).collect());
    let is = [of(Some(0)), of(Some(1)), amplifier];
    println!("second and third harmonic: input transformer {:.4?} %, the one between {:.4?}, output with its valves {:.4?}", is[0], is[1], is[2]);
    for (is, want) in [(is[0][1], IRONS[0]), (is[1][1], IRONS[1]), (is[2][1], IRONS[2]), (is[2][0], IRONS[3])] { assert!((is / want - 1.0).abs() < 0.03, "{is} {want}") }
}
const IRONS: [f64; 4] = [0.3356, 0.0108, 0.7468, 0.0389];
/// Turned down all at once while a low note sounds: the amplifier still holds what was loud, and what is behind it must not bring that out.
#[test]
fn the_drive_turned_down_makes_no_bump() {
    for (hz, most) in [(30.0, 1.0), (60.0, 1.0), (100.0, 1.0)] {
        for (from, to) in [(18.0, -18.0), (12.0, 0.0), (6.0, 0.0), (-18.0, 18.0)] {
            let x: Vec<f32> = sine(hz, 3.0).iter().map(|x| 0.05 * x).collect();
            let [a, b] = [from, to].map(|d| set(&INFO, &[("drive", d)]));
            let top = |y: &[f32]| y.iter().fold(0.0f32, |m, y| m.max(y.abs()));
            let stands = [&a, &b].map(|v| top(&run(&mut Slot::new(&INFO, SR), true, v, &x)[0][96_000..])).into_iter().fold(0.0, f32::max);
            let mut s = Slot::new(&INFO, SR);
            run(&mut s, true, &a, &x[..72_000]);
            let over = 20.0 * (top(&run(&mut s, true, &b, &x[72_000..])[0]) / stands).log10();
            println!("{hz} Hz, DRIVE from {from} to {to}: {over:.1} dB over the louder of the two that stand still");
            assert!(over < most, "{hz} {from} {to}: {over}");
        }
    }
}
/// One sample that differs doesn't cost the rest of a mono track: both sides soon share one amplifier again, in the sound and after a pause.
#[test]
fn a_mono_track_costs_one_amplifier_again() {
    let x: Vec<f32> = sounds(4.0)[1].iter().map(|x| 0.3 * x).collect();
    let v = set(&INFO, &[("lowboost", 0.5)]);
    let mut e = Equalizer::new(SR);
    let (mut l, mut r) = (x.clone(), x.clone());
    r[4800] += 0.1;
    let mut joined = None;
    for (i, (l, r)) in l.chunks_mut(480).zip(r.chunks_mut(480)).enumerate() {
        e.run(&v, l, r);
        if i > 10 && e.alike && joined.is_none() { joined = Some(0.01 * i as f32) }
    }
    println!("one amplifier again after {joined:?} s");
    assert!(joined.is_some_and(|s| s < 3.5));
    let corner = r.windows(2).zip(l.windows(2)).skip(9600).fold(0.0f32, |m, (r, l)| m.max(((r[1] - r[0]) - (l[1] - l[0])).abs()));
    assert!(corner < 1e-4, "{corner}");
    let mut e = Equalizer::new(SR);
    e.run(&v, &mut x[..480].to_vec(), &mut vec![0.0; 480]);
    assert!(!e.alike);
    e.wake();
    assert!(e.alike);
}
/// They join after a second of a loud difference too, whose trace stays in the iron, at any LEVEL. And nobody hears it: against two sides that never join.
#[test]
fn sides_that_were_far_apart_join_unheard() {
    let chord: Vec<f32> = (0..(12.0 * SR) as usize).map(|i| [110.0, 164.8, 220.0, 277.2, 329.6, 440.0].iter().map(|hz| 0.1 * (std::f64::consts::TAU * hz * i as f64 / SR as f64).sin() as f32).sum()).collect();
    for (name, x) in [("a chord", &chord), ("drums", &drums(SR, 12.0, 1))] { for level in [0.0, 18.0] {
        let v = set(&INFO, &[("lowboost", 0.5), ("level", level)]);
        let play = |joins: bool| {
            let mut e = Equalizer::new(SR);
            if !joins { e.enough = usize::MAX }
            let (mut l, mut r) = (x.clone(), x.clone());
            r[..SR as usize].iter_mut().for_each(|x| *x *= 0.5);
            let mut at = None;
            for (i, (l, r)) in l.chunks_mut(480).zip(r.chunks_mut(480)).enumerate() { e.run(&v, l, r); if i > 100 && e.alike && at.is_none() { at = Some(0.01 * i as f32) } }
            (r, at)
        };
        let ((r, at), (apart, never)) = (play(true), play(false));
        assert!(never.is_none() && at.is_some(), "{name} {level}");
        // the hundredth of a second after it. Later the two can part for reasons of their own: what the solver's last round leaves now and then moves the deepest bass of either by up to
        // -75 dBFS for a tenth of a second, in sides that share nothing too
        let from = (at.unwrap() * SR) as usize;
        let most = r[from..].iter().zip(&apart[from..]).take(480).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("JOIN {name}, LEVEL {level}: together after {at:?} s, {:.0} dBFS from sides that never join", 20.0 * most.log10());
        assert!(most < 1e-6 * 10f32.powf(level / 20.0), "{name} {level}: {most}");
    } }
}
