use super::*;
use std::f32::consts::{SQRT_2, TAU};

const SR: f32 = 48000.0;
const EVEN: Motion = Motion { speed: 1.0, quick_rise: false, freeze: false };

fn sine(hz: f32, secs: f32, sr: f32) -> impl Iterator<Item = f32> {
    (0..(secs * sr) as usize).map(move |i| (TAU * (hz as f64 * i as f64 / sr as f64).fract() as f32).sin())
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn db(x: f32) -> f32 {
    20.0 * x.max(1e-12).log10()
}
/// What one band's filter does to a sine, in dB.
fn band(b: usize, hz: f32, sr: f32) -> f32 {
    let mut bank = Bank::new(&off(0, false), sr);
    let y: Vec<f32> = sine(hz, 0.3, sr).map(|x| bank.pass([x; BANDS])[b]).collect();
    db(rms(&y[y.len() / 2..]) * SQRT_2)
}

#[test]
fn the_bands_have_the_figures_of_the_brochure() {
    for sr in [44100.0, SR, 96000.0] {
        println!("at {sr}: band, centre Hz: peak at, dB there; dB at the neighbours' centres; slope in dB an octave below and above");
        for b in 1..BANDS - 1 {
            let hz = centre_hz(b);
            // the loudest place, to a third of a percent
            let peak = (-10..=10).map(|i| hz * (1.0 + i as f32 * 0.003)).map(|f| (f, band(b, f, sr))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
            assert!((peak.0 / hz - 1.0).abs() < 0.03 && peak.1.abs() < 0.1, "band {b}: {peak:?}");
            let next = [CENTRES.get(b.wrapping_sub(2)), CENTRES.get(b)].map(|f| f.map(|f| band(b, *f, sr)));
            for n in next.iter().flatten() { assert!((n + 16.0).abs() < 1.5, "band {b}, neighbour: {n}") }
            // far from the centre: three to four octaves away
            let below = band(b, hz / 8.0, sr) - band(b, hz / 16.0, sr);
            assert!((below - 24.0).abs() < 1.5, "band {b}: {below} dB an octave below");
            let above = (hz * 16.0 < 0.12 * sr).then(|| band(b, hz * 8.0, sr) - band(b, hz * 16.0, sr));
            if let Some(a) = above { assert!((a - 24.0).abs() < 3.0, "band {b}: {a} dB an octave above") }
            if sr == SR { println!("{b:2} {hz:5.0}: {:5.0}, {:5.2}; {next:.1?}; {below:.1} {above:.1?}", peak.0, peak.1) }
        }
    }
}

fn sum(sr: f32, loose: bool, at: &[f32]) -> Vec<f32> {
    let mut l = Listener::new(sr);
    l.loosen(loose);
    at.iter().map(|f| {
        l.clear();
        let y: Vec<f32> = sine(*f, 0.3, sr).map(|x| { l.next(x, &EVEN); l.equalised(&[1.0; BANDS]) }).collect();
        db(rms(&y[y.len() / 2..]) * SQRT_2)
    }).collect()
}
#[test]
fn all_bands_open_are_nearly_flat() {
    let at: Vec<f32> = (0..160).map(|i| 60.0 * (i as f32 / 20.0).exp2()).filter(|f| *f < 14000.0).collect();
    for sr in [44100.0, SR, 96000.0] {
        let got = sum(sr, false, &at);
        let within = |lo: f32, hi: f32| {
            let r = at.iter().zip(&got).filter(|(f, _)| (lo..hi).contains(*f)).fold((f32::MAX, f32::MIN), |(a, b), (_, g)| (a.min(*g), b.max(*g)));
            (r, r.1 - r.0)
        };
        let (inner, whole) = (within(260.0, 6200.0), within(60.0, 14000.0));
        println!("at {sr}: 260 to 6200 Hz {inner:.2?} dB, 60 to 14000 {whole:.2?}");
        assert!(inner.1 < 2.0 && whole.1 < 4.5 && inner.0.0.abs() < 2.0, "{sr}: {inner:?} {whole:?}");
    }
    // within the 3 % of the brochure it is as lumpy as the unit that Studio Sound measured
    let loose = sum(SR, true, &at);
    let mid: Vec<f32> = at.iter().zip(&loose).filter(|(f, _)| (260.0..7500.0).contains(*f)).map(|x| *x.1).collect();
    let ripple = mid.iter().fold(f32::MIN, |a, b| a.max(*b)) - mid.iter().fold(f32::MAX, |a, b| a.min(*b));
    println!("loose: {ripple:.1} dB");
    assert!((5.0..15.0).contains(&ripple), "{ripple}");
}

#[test]
fn followers_have_54_db_and_freeze_does_not_droop() {
    let level = |loud: f32| {
        let mut l = Listener::new(SR);
        for x in sine(958.0, 0.3, SR) { l.next(loud * x, &EVEN) }
        l
    };
    let (loud, quiet) = (level(0.5), level(0.5 * 10f32.powf(-54.0 / 20.0)));
    let range = db(loud.levels()[9] / quiet.levels()[9]);
    assert!((range - 54.0).abs() < 0.5, "{range}");
    // each follower in proportion to its band, for a tone quiet enough that the slewing stage doesn't run out of current
    let settle = |b: usize| {
        let mut l = Listener::new(SR);
        let rise: Vec<f32> = sine(centre_hz(b), 0.5, SR).map(|x| { l.next(0.004 * x, &EVEN); l.levels()[b] }).collect();
        rise.iter().position(|r| *r > 0.5 * rise[rise.len() - 1]).unwrap() as f32 / SR
    };
    let (slow, fast) = (settle(1), settle(20));
    println!("half way up in {:.1} ms at 205 Hz, {:.2} ms at 7888", 1e3 * slow, 1e3 * fast);
    assert!((slow - 0.050).abs() < 0.005 && (fast - 0.0020).abs() < 0.0003);
    let mut l = loud;
    let held = *l.levels();
    for _ in 0..SR as usize { l.next(0.3, &Motion { freeze: true, ..EVEN }) }
    assert_eq!(held, *l.levels());
}

#[test]
fn a_band_that_is_shut_lets_nothing_through() {
    let mut s = Speaker::new(SR);
    let mut n = crate::Noise::new(4);
    for _ in 0..48000 { assert_eq!(s.next(n.next(), &[0.0; BANDS]), 0.0) }
}

#[test]
fn rates_and_rubbish_do_no_harm() {
    for sr in [1000.0, 22050.0, 44100.0, 192000.0] {
        let (mut l, mut s) = (Listener::new(sr), Speaker::new(sr));
        let mut n = crate::Noise::new(3);
        for i in 0..40000 {
            let x = if i < 20000 { 20.0 * n.next() } else { 0.0 };
            if i % 5000 == 0 { l.loosen(i % 10000 == 0); s.loosen(i % 10000 == 0) }
            l.next(x, &Motion { speed: (i % 7) as f32 / 6.0, quick_rise: false, freeze: i % 5 == 0 });
            let y = s.next(x, l.levels()) + l.equalised(&[1.0; BANDS]);
            assert!(y.is_finite() && y.abs() < 5000.0, "{sr}: {y}");
        }
    }
}
