use super::*;

/// A sine at `hz`, shifted by `by`: the levels in dB of what is asked for, relative to the sine's.
fn levels(sr: f32, hz: f64, by: f32, pick: fn(Shifted) -> f32, at: &[f64]) -> Vec<f64> {
    let mut s = FreqShift::new(sr);
    let n = sr as usize;
    let wave = |i: usize| (std::f64::consts::TAU * (hz * i as f64 / sr as f64).fract()).sin() as f32;
    // two seconds to settle; then one second under a window with very low sides
    let y: Vec<f64> = (0..n * 3).map(|i| pick(s.next(wave(i), by)) as f64).skip(2 * n).collect();
    let window = |i: usize| { let t = std::f64::consts::TAU * i as f64 / n as f64; 0.35875 - 0.48829 * t.cos() + 0.14128 * (2.0 * t).cos() - 0.01168 * (3.0 * t).cos() };
    at.iter().map(|f| {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, y) in y.iter().enumerate() {
            let a = std::f64::consts::TAU * (f * i as f64 / sr as f64).fract();
            re += y * window(i) * a.cos();
            im += y * window(i) * a.sin();
        }
        20.0 * (re.hypot(im) * 2.0 / (0.35875 * n as f64)).max(1e-9).log10()
    }).collect()
}

#[test]
fn only_the_wanted_side_comes_out() {
    let mut worst = [(-200.0f64, 0.0, 0.0, 0.0f32); 3];
    for sr in [44100.0, 48000.0, 96000.0f32] {
        for hz in [20.0, 31.0, 50.0, 100.0, 250.0, 1000.0, 3000.0, 8000.0, 14000.0, 20000.0] {
            for by in [7.0, 100.0, 1000.0f32] {
                let (up, down) = (hz + by as f64, (hz - by as f64).abs());
                if up > 0.49 * sr as f64 { continue }
                for (pick, want, other) in [((|s| s.up) as fn(Shifted) -> f32, up, down), (|s| s.down, down, up)] {
                    // with the two sides, the sound itself and the carrier within 6 Hz of each other, the window can't tell them apart
                    let clear = |f: f64| (f - want).abs() > 5.0 && f > 5.0;
                    let got = levels(sr, hz, by, pick, &[want, other, hz, by as f64]);
                    if want > 5.0 { assert!(got[0].abs() < 0.05, "{hz} by {by} at {sr}: {got:?}") }
                    for (w, (l, f)) in worst.iter_mut().zip(got[1..].iter().zip([other, hz, by as f64])) {
                        if clear(f) && *l > w.0 { *w = (*l, hz, by as f64, sr) }
                    }
                }
            }
        }
    }
    println!("other side {:?}\nthe sound itself {:?}\ncarrier {:?}", worst[0], worst[1], worst[2]);
    assert!(worst.iter().all(|w| w.0 < -90.0), "{worst:?}");
}

#[test]
fn silence_has_no_carrier() {
    let mut s = FreqShift::new(48000.0);
    for _ in 0..48000 { assert!(s.next(0.0, 440.0).up.abs() < 1e-15) }
}

#[test]
fn a_slow_shift_beats_with_the_sound() {
    // a twentieth of a hertz: a cycle takes 20 s; halfway through, the shifted sound is upside down against `level`
    let sr = 48000.0;
    let mut s = FreqShift::new(sr);
    let mix = |s: &mut FreqShift, secs: usize| {
        let mut e = (0.0, 0.0);
        for i in 0..secs * sr as usize {
            let y = s.next((std::f32::consts::TAU * (440.0 * i as f32 / sr).fract()).sin(), 0.05);
            if i >= (secs * 2 - 1) * sr as usize / 2 { e = (e.0 + (y.up + y.level).powi(2), e.1 + y.level * y.level) }
        }
        (e.0 / e.1).sqrt()
    };
    assert!((mix(&mut s, 1) - 2.0).abs() < 0.05);
    let m = mix(&mut s, 9);
    assert!(m < 0.3, "{m}");
}

#[test]
fn it_turns_without_a_click_and_stays_finite() {
    for sr in [1000.0, 22050.0, 48000.0, 192000.0f32] {
        let mut s = FreqShift::new(sr);
        let mut before = 0.0;
        for i in 0..40000 {
            let x = if i < 20000 { 0.5 * (0.05 * i as f32).sin() } else { 0.0 };
            let y = s.next(x, if i / 1000 % 2 == 0 { -1000.0 } else { 1000.0 } * 0.02 * (sr / 48000.0).min(1.0));
            assert!(y.up.is_finite() && y.up.abs() < 2.0);
            if i > 2000 && i < 20000 { assert!((y.up - before).abs() < 0.04, "{i} at {sr}: {}", y.up - before) }
            before = y.up;
        }
        for _ in 0..(sr * 0.5) as usize { before = s.next(0.0, 20.0).up }
        assert!(before.abs() < 1e-5, "{before} at {sr}");
        s.clear();
    }
}
