use super::*;
use crate::Noise;
use std::f32::consts::TAU;

const SR: f32 = 48000.0;

fn sine(hz: f32, secs: f32) -> impl Iterator<Item = f32> {
    (0..(secs * SR) as usize).map(move |i| (TAU * (hz * i as f32 / SR).fract()).sin())
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn db(x: f32) -> f32 {
    20.0 * x.log10()
}
const EVEN: Motion = Motion { speed: 1.0, quick_rise: false, freeze: false };

#[test]
fn bands_have_the_response_of_the_circuit() {
    for usage in [Use::Listen, Use::Speak] {
        for b in 0..BANDS {
            // at the middle, on both shoulders and a way down the sides
            for k in [0.5, 0.8, 1.0, 1.25, 2.0] {
                let hz = centre_hz(b) * k;
                if hz > 9000.0 { continue }
                let mut bank = Bank::new(usage, SR);
                let out: Vec<f32> = sine(hz, 0.6).map(|x| bank.split(x)[b]).collect();
                let got = db(rms(&out[14400..]) * std::f32::consts::SQRT_2);
                let want = db(bands::gain(b, usage, hz));
                // the digital filter bends a little towards the top
                let near = if hz > 6000.0 { 3.5 } else if centre_hz(b).max(hz) > 2500.0 { 2.0 } else { 0.5 };
                assert!((got - want).abs() < near, "band {} at {hz}: {got:.2} dB, not {want:.2}", b + 1);
            }
        }
    }
    // each middle band is a third of an octave wide, and well down an octave away
    for b in 1..BANDS - 1 {
        let hz = centre_hz(b);
        let edges = [hz / 1.1225, hz * 1.1225].map(|f| db(bands::gain(b, Use::Speak, f)));
        println!("band {}: {hz:.0} Hz, edges {:.1} {:.1} dB, octaves {:.1} {:.1} dB", b + 1, edges[0], edges[1], db(bands::gain(b, Use::Speak, hz / 2.0)), db(bands::gain(b, Use::Speak, hz * 2.0)));
        assert!(edges.iter().all(|e| (-6.0..0.0).contains(e)));
        assert!([0.5, 2.0].iter().all(|k| db(bands::gain(b, Use::Speak, hz * k)) < -30.0));
    }
}

#[test]
fn all_bands_open_leave_no_holes() {
    let mut worst = (0.0f32, 0.0f32);
    let mut mean = 0.0;
    let at: Vec<f32> = (0..48).map(|i| 170.0 * (i as f32 / 8.0).exp2()).filter(|f| *f < 9000.0).collect();
    let got: Vec<f32> = at.iter().map(|f| {
        let mut b = Bank::new(Use::Speak, SR);
        let y: Vec<f32> = sine(*f, 0.4).map(|x| b.shape(x, &[1.0; BANDS])).collect();
        db(rms(&y[9600..]))
    }).collect();
    for g in &got { mean += g / got.len() as f32 }
    for (f, g) in at.iter().zip(&got) { if (g - mean).abs() > worst.1.abs() { worst = (*f, g - mean) } }
    println!("{:?}", at.iter().zip(&got).map(|(f, g)| (f.round(), (g * 10.0).round() / 10.0)).collect::<Vec<_>>());
    println!("mean {mean:.1} dB, worst {:.1} dB at {:.0} Hz", worst.1, worst.0);
    assert!(worst.1.abs() < 6.0, "{worst:?}");
    // between the outer bands, much flatter
    let inner = at.iter().zip(&got).filter(|(f, _)| (250.0..3300.0).contains(*f)).map(|x| *x.1);
    let (lo, hi) = inner.fold((f32::MAX, f32::MIN), |(lo, hi), g| (lo.min(g), hi.max(g)));
    assert!(hi - lo < 1.6, "{lo} to {hi}");
}

#[test]
fn levels_follow_and_freeze() {
    let mut l = Listener::new(SR);
    for x in sine(1000.0, 0.3) { l.next(0.3 * x, &EVEN) }
    let top = (0..BANDS).max_by(|a, b| l.levels()[*a].total_cmp(&l.levels()[*b])).unwrap();
    assert!((centre_hz(top) / 1000.0).log2().abs() < 0.17, "band {top}");
    let held = *l.levels();
    for _ in 0..48000 { l.next(0.0, &Motion { freeze: true, ..EVEN }) }
    assert_eq!(held, *l.levels(), "frozen");
    for _ in 0..9600 { l.next(0.0, &EVEN) }
    assert!(l.levels()[top] < 0.02 * held[top], "let go");
    // slow either way; or quick up and slow down
    let after = |quick_rise, on: f32, off: f32| {
        let m = Motion { speed: 0.5, quick_rise, freeze: false };
        let mut l = Listener::new(SR);
        for x in sine(1000.0, on) { l.next(0.3 * x, &m) }
        for _ in 0..(off * SR) as usize { l.next(0.0, &m) }
        l.levels()[top]
    };
    assert!(after(false, 0.03, 0.0) < 0.5 * after(true, 0.03, 0.0));
    let (at, later) = (after(true, 0.2, 0.0), after(true, 0.2, 0.05));
    assert!(later > 0.4 * at && later < at, "{at} {later}");
}

#[test]
fn an_s_is_unvoiced_and_a_vowel_is_not() {
    let mut l = Listener::new(SR);
    let mut n = Noise::new(5);
    let mut was = 0.0;
    let mut hiss = move || { let x = n.next(); let y = x - was; was = x; 0.05 * y };
    // a buzz through a gentle low-pass
    let mut low = 0.0;
    let mut buzz = (0..).map(move |i: usize| { low += (if i % 400 == 0 { 8.0 } else { 0.0 } - low) * 0.1; low * 0.3 });
    for round in 0..3 {
        for _ in 0..4800 { l.next(hiss(), &EVEN) }
        assert!(!l.voiced(), "round {round}");
        for _ in 0..4800 { l.next(0.0, &EVEN) }
        assert!(!l.voiced(), "remembered");
        for _ in 0..4800 { l.next(buzz.next().unwrap(), &EVEN) }
        assert!(l.voiced(), "round {round}");
    }
}

#[test]
fn a_stuffer_opens_in_the_pauses() {
    let mut s = Stuffer::new(SR);
    for x in sine(300.0, 0.2) { s.next(0.3 * x, 0.1); }
    let shut = s.next(0.0, 0.1);
    for _ in 0..24000 { s.next(0.0, 0.1); }
    let open = s.next(0.0, 0.1);
    assert!(shut < 0.05 && open > 0.98, "{shut} {open}");
}

#[test]
fn rates_and_rubbish_do_no_harm() {
    for sr in [1000.0, 22050.0, 44100.0, 96000.0, 192000.0] {
        let (mut l, mut s, mut h) = (Listener::new(sr), Speaker::new(sr), Hiss::new(sr));
        let mut n = Noise::new(3);
        for i in 0..40000 {
            let x = if i < 20000 { 20.0 * n.next() } else { 0.0 };
            l.next(x, &Motion { speed: (i % 7) as f32 / 6.0, quick_rise: i % 2 == 0, freeze: i % 5 == 0 });
            let y = s.next(x + h.next(x), l.levels());
            assert!(y.is_finite() && y.abs() < 2000.0, "{sr}: {y}");
        }
    }
}
