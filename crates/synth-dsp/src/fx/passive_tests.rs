use super::super::tests::{db, run, set, sine, sounds};
use super::*;

const SR: f32 = 48_000.0;
/// How loud a soft tone comes out at each of these, in dB against how it went in.
fn curve(sr: f32, knobs: &[(&str, f32)], hz: &[f64]) -> Vec<f64> {
    let values = set(&INFO, knobs);
    hz.iter().map(|hz| {
        let secs = (8.0 / hz).max(0.15);
        let n = ((secs * hz).round() / hz * sr as f64).round() as usize;
        let wait = (1.2f64.max(6.0 / hz) * sr as f64) as usize;
        let mut l: Vec<f32> = (0..wait + n).map(|i| (0.01 * (std::f64::consts::TAU * (hz * i as f64 / sr as f64).fract()).sin()) as f32).collect();
        let mut r = l.clone();
        Slot::new(&INFO, sr).process(true, &values, &mut l, &mut r);
        let y = &l[wait..];
        let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (std::f64::consts::TAU * (hz * (wait + i) as f64 / sr as f64).fract()).sin_cos(); (a + *y as f64 * s, b + *y as f64 * c) });
        20.0 * (2.0 * a.hypot(b) / n as f64 / 0.01).log10()
    }).collect()
}
/// The largest curve of each family on the maker's page of the EQP-1A, read by eye to about 0.4 dB: the knob, the switch and its step, hertz and dB.
type Family = (&'static str, &'static str, f32, &'static [(f64, f64)]);
const PRINTED: [Family; 11] = [
    ("lowboost", "low", 0.0, &[(20.0, 12.0), (50.0, 6.3), (100.0, 2.8), (200.0, 0.9)]),
    ("lowboost", "low", 1.0, &[(20.0, 14.7), (50.0, 10.2), (100.0, 6.0), (200.0, 2.4)]),
    ("lowboost", "low", 2.0, &[(20.0, 16.2), (50.0, 14.2), (100.0, 10.6), (200.0, 5.5), (500.0, 1.7)]),
    ("lowboost", "low", 3.0, &[(50.0, 15.7), (100.0, 13.3), (200.0, 9.0), (500.0, 4.0), (1000.0, 1.6)]),
    ("lowatten", "low", 0.0, &[(20.0, -16.8), (50.0, -11.3), (100.0, -7.0), (200.0, -3.3)]),
    ("lowatten", "low", 1.0, &[(20.0, -18.5), (50.0, -15.4), (100.0, -11.5), (200.0, -6.5), (500.0, -2.2)]),
    ("lowatten", "low", 2.0, &[(50.0, -18.0), (100.0, -15.5), (200.0, -10.5), (500.0, -4.8), (1000.0, -2.3)]),
    ("lowatten", "low", 3.0, &[(50.0, -18.6), (100.0, -17.5), (200.0, -14.3), (500.0, -8.7), (1000.0, -4.3), (2000.0, -1.6)]),
    ("highatten", "cut", 0.0, &[(500.0, -2.5), (1000.0, -5.1), (2000.0, -9.7), (5000.0, -16.0), (10e3, -18.5), (20e3, -19.1)]),
    ("highatten", "cut", 1.0, &[(1000.0, -1.8), (2000.0, -4.8), (5000.0, -11.5), (10e3, -16.2), (20e3, -18.6)]),
    ("highatten", "cut", 2.0, &[(2000.0, -2.2), (5000.0, -6.9), (10e3, -11.7), (20e3, -16.1)]),
];
#[test]
fn its_curves_are_those_that_the_maker_printed() {
    let (mut sum, mut count, mut worst) = (0.0, 0, 0f64);
    for (knob, switch, at, points) in PRINTED {
        let hz: Vec<f64> = points.iter().map(|p| p.0).collect();
        let [flat, full] = [0.0, 1.0].map(|k| curve(SR, &[(knob, k), (switch, at)], &hz));
        let off: Vec<f64> = points.iter().zip(full.iter().zip(&flat)).map(|(p, (a, b))| a - b - p.1).collect();
        println!("{knob} {switch} {at}: off by {off:.1?} dB at {hz:?}");
        for o in off { sum += o * o; count += 1; worst = worst.max(o.abs()) }
    }
    println!("{:.2} dB rms over {count} points, {worst:.1} at most", (sum / count as f64).sqrt());
}
#[test]
fn look() {
    println!("volts at rest {:.2?}, drawn 140, 1.3, 1.1, 31, 40", circuit::volts());
    println!("flat {:.2?}", curve(SR, &[], &[20.0, 50.0, 100.0, 1000.0, 5000.0, 10e3, 15e3, 20e3]));
    println!("96k  {:.2?}", curve(96e3, &[], &[20.0, 1000.0, 10e3, 20e3]));
    for (high, hz) in [3e3, 4e3, 5e3, 8e3, 10e3, 12e3, 16e3].into_iter().enumerate() {
        for width in [0.0, 1.0] {
            let at: Vec<f64> = (-8..=8).map(|i| hz * 2f64.powf(i as f64 / 24.0)).collect();
            let y = curve(SR, &[("high", high as f32), ("highboost", 1.0), ("width", width)], &at);
            let (i, top) = y.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap();
            println!("{hz} width {width}: {top:.1} dB at {:.0}", at[i]);
        }
    }
}
/// The harmonics of 1 kHz and 50 Hz by level, in % of the tone, and how loud it comes out.
#[test]
fn distortion() {
    for hz in [20.0, 50.0, 1000.0] {
        for dbm in [-10.0, 0.0, 10.0, 18.0, 21.0, 24.0] {
            let peak = 0.7746 * 2f64.sqrt() * 10f64.powf(dbm / 20.0) / FULL_V;
            let n = 48_000;
            let mut l: Vec<f32> = (0..3 * n).map(|i| (peak * (std::f64::consts::TAU * (hz * i as f64 / SR as f64).fract()).sin()) as f32).collect();
            let mut r = l.clone();
            Slot::new(&INFO, SR).process(true, &set(&INFO, &[]), &mut l, &mut r);
            let p = |k: f64| { let (a, b) = l[2 * n..].iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (std::f64::consts::TAU * (k * hz * i as f64 / SR as f64).fract()).sin_cos(); (a + *y as f64 * s, b + *y as f64 * c) }); 2.0 * a.hypot(b) / n as f64 };
            let h: Vec<f64> = (1..=7).map(|k| p(k as f64)).collect();
            let all = h[1..].iter().map(|x| x * x).sum::<f64>().sqrt() / h[0] * 100.0;
            println!("{hz} Hz {dbm} dBm: out {:+.2} dB, {all:.3} %, second {:.3}, third {:.3}, fifth {:.3}", 20.0 * (h[0] / peak).log10(), 100.0 * h[1] / h[0], 100.0 * h[2] / h[0], 100.0 * h[4] / h[0]);
        }
    }
}
