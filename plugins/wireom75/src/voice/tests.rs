use super::*;
use synth_plugin::BLOCK;

const SR: f32 = 48000.0;

/// The sine through the plain speaker, played by hand with a key held.
fn plain() -> Patch {
    Patch {
        mix: Mix { onde: 1.0, ..Default::default() }, breath: 0.0, mute: 0.0, octave: false, shift: 0.0, glides: false, hand: Secs(0.22), lowest: false, hold: false, sideways: 1.0,
        by_hand: true, intensity: 1.0, feel: 0.5, touch: Touch::Height, press_shakes: false, attack: Secs(0.07), fall: Secs(0.12), vibrato: 0.0, vibrato_rate: Hz(5.2),
        speakers: [true, false, false, false], balance: 0.5, power: 0.5, apart: 0.6, valves: 0.0, players: 1, loose: 0.5, volume: 1.0, ring: 60.0,
    }
}
fn easy() -> Patch { Patch { by_hand: false, intensity: 0.0, ..plain() } }
fn render(s: &mut Ondes, p: &Patch, secs: f32) -> Vec<f32> {
    let n = (s.sr * secs) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    l.chunks_mut(BLOCK).zip(r.chunks_mut(BLOCK)).for_each(|(l, r)| s.render(p, l, r));
    l
}
fn rms(x: &[f32]) -> f32 { (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt() }
fn most(x: &[f32]) -> f32 { x.iter().fold(0.0, |m, v| v.abs().max(m)) }
fn db(x: f32) -> f32 { 20.0 * x.max(1e-9).log10() }
/// The pitch, from the first and last time it goes up through nothing.
fn pitch(x: &[f32]) -> f32 {
    let ups: Vec<f64> = x.windows(2).enumerate().filter(|(_, w)| w[0] < 0.0 && w[1] >= 0.0).map(|(i, w)| i as f64 + (w[0] / (w[0] - w[1])) as f64).collect();
    let hz = (ups.len() - 1) as f64 * SR as f64 / (ups[ups.len() - 1] - ups[0]);
    (69.0 + 12.0 * (hz / 440.0).log2()) as f32
}
/// The size of the frequencies in a Blackman-Harris window, by an FFT of the whole.
fn spectrum(x: &[f32]) -> Vec<f64> {
    let n = x.len();
    assert!(n.is_power_of_two());
    let mut a: Vec<(f64, f64)> = x.iter().enumerate().map(|(i, v)| {
        let t = std::f64::consts::TAU * i as f64 / n as f64;
        (*v as f64 * (0.35875 - 0.48829 * t.cos() + 0.14128 * (2.0 * t).cos() - 0.01168 * (3.0 * t).cos()), 0.0)
    }).collect();
    let bits = n.trailing_zeros();
    for i in 0..n { let j = i.reverse_bits() >> (usize::BITS - bits); if i < j { a.swap(i, j) } }
    let mut half = 1;
    while half < n {
        for k in 0..half {
            let (s, c) = (-std::f64::consts::PI * k as f64 / half as f64).sin_cos();
            for i in (k..n).step_by(2 * half) {
                let (b, d) = (a[i + half], a[i]);
                let t = (b.0 * c - b.1 * s, b.0 * s + b.1 * c);
                a[i] = (d.0 + t.0, d.1 + t.1);
                a[i + half] = (d.0 - t.0, d.1 - t.1);
            }
        }
        half *= 2;
    }
    a[..n / 2].iter().map(|c| (c.0 * c.0 + c.1 * c.1).sqrt()).collect()
}
/// One of the tones by itself.
fn tone(i: usize) -> Mix {
    let mut m = Mix::default();
    *[&mut m.onde, &mut m.creux, &mut m.petit, &mut m.gambe, &mut m.nasillard, &mut m.octaviant][i] = 1.0;
    m
}
const TONES: [&str; 6] = ["onde", "creux", "petit gambe", "gambe", "nasillard", "octaviant"];

#[test]
fn every_note_of_the_range_is_in_tune() {
    let mut worst = 0.0f32;
    for (octave, valves) in [(false, 0.0), (true, 0.0), (false, 1.0)] {
        for note in (24..=95).step_by(if valves > 0.0 { 7 } else { 1 }) {
            let p = Patch { octave, valves, ..plain() };
            let mut s = Ondes::new(SR);
            s.note_on(note, 1.0, &p);
            render(&mut s, &p, 0.3);
            let off = pitch(&render(&mut s, &p, 1.0)) - note as f32 - if octave { 12.0 } else { 0.0 };
            worst = worst.max(off.abs());
            assert!(off.abs() < 0.01, "{note}: {off} semitones, octave {octave}, valves {valves}");
        }
    }
    println!("at worst {:.2} cents", worst * 100.0);
}

#[test]
fn the_ring_reaches_both_ends_and_plays_where_it_is() {
    let p = Patch { intensity: 0.0, ..plain() };
    let mut s = Ondes::new(SR);
    for (x, want) in [(0.0, 24.0), (0.5, 59.5), (1.0, 95.0)] {
        s.ribbon_press(1.0);
        s.ribbon(Some(x));
        render(&mut s, &p, 0.4);
        let got = pitch(&render(&mut s, &p, 0.6));
        assert!((got - want).abs() < 0.01, "{got}, not {want}");
    }
    s.ribbon(None);
    render(&mut s, &p, 1.0);
    assert!(most(&render(&mut s, &p, 0.1)) < 1e-4, "the finger is gone");
}

/// How far a sample is from the line its neighbours make. A sine has as much as its pitch and size give it; a step or a click has more.
fn bend(x: &[f32]) -> f32 { x.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).fold(0.0, f32::max) }

#[test]
fn glides_and_handovers_have_no_steps_or_clicks() {
    // the highest note played sets how much a sine can bend at its loudest
    let p = Patch { glides: true, ..plain() };
    let mut s = Ondes::new(SR);
    s.note_on(72, 1.0, &p);
    render(&mut s, &p, 0.5);
    let steady = bend(&render(&mut s, &p, 0.2));
    let mut all = Vec::new();
    s.note_on(48, 1.0, &p);
    all.extend(render(&mut s, &p, 0.1));
    s.note_on(60, 1.0, &p);   // turned round on its way
    all.extend(render(&mut s, &p, 0.5));
    s.ribbon_press(1.0);
    s.ribbon(Some((64.0 - RANGE.0) / (RANGE.1 - RANGE.0)));   // a finger takes it from the key
    let taken = render(&mut s, &p, 0.4);
    assert!((pitch(&taken[9600..]) - 64.0).abs() < 0.02);
    all.extend(taken);
    // a mouse, 60 times a second
    for i in 0..60 {
        s.ribbon(Some((64.0 + 7.0 * (i as f32 / 60.0) - RANGE.0) / (RANGE.1 - RANGE.0)));
        all.extend(render(&mut s, &p, 1.0 / 60.0));
    }
    s.ribbon(None);   // and the key, still down, takes it back
    all.extend(render(&mut s, &p, 0.5));
    let back = render(&mut s, &p, 0.5);
    assert!((pitch(&back) - 60.0).abs() < 0.02, "{}", pitch(&back));
    let got = bend(&all);
    println!("bends {got:.5}, a steady C5 {steady:.5}");
    assert!(got < 1.15 * steady, "{got} against {steady}");
}

#[test]
fn a_mouse_makes_a_line_and_not_stairs() {
    let p = plain();
    let mut s = Ondes::new(SR);
    s.ribbon_press(1.0);
    let mut speeds = Vec::new();
    for i in 0..120 {
        s.ribbon(Some(0.4 + 0.002 * i as f32));
        for _ in 0..2 {
            let from = s.hand.at;
            render(&mut s, &p, 1.0 / 120.0);
            speeds.push((s.hand.at - from) * 120.0);
        }
    }
    let (lo, hi) = speeds[60..].iter().fold((f64::MAX, 0.0f64), |(a, b), x| (a.min(*x), b.max(*x)));
    println!("{lo:.2} to {hi:.2} semitones a second");
    assert!(lo > 0.4 * hi, "it stops between two places of the mouse");
}

#[test]
fn intensity_goes_from_silence_to_full_from_every_source() {
    let full = {
        let mut s = Ondes::new(SR);
        s.note_on(60, 1.0, &plain());
        render(&mut s, &plain(), 0.4);
        rms(&render(&mut s, &plain(), 0.2))
    };
    let p = Patch { intensity: 0.0, ..plain() };
    type Source = fn(&mut Ondes, f32);
    let sources: [(&str, Source); 5] = [
        ("wheel", |s, v| s.wheel(v)), ("breath", |s, v| s.express(Expression::Breath, v)), ("pressure", |s, v| s.express(Expression::Pressure, v)),
        ("the key's own pressure", |s, v| s.press(60, v)), ("expression pedal", |s, v| s.express(Expression::Pedal, v)),
    ];
    for (name, set) in sources {
        let mut s = Ondes::new(SR);
        s.note_on(60, 1.0, &p);
        assert_eq!(most(&render(&mut s, &p, 0.3)), 0.0, "{name}: a key alone is silent");
        let mut was = -1.0;
        for i in 0..=127 {
            set(&mut s, i as f32 / 127.0);
            render(&mut s, &p, 0.1);
            let now = rms(&render(&mut s, &p, 0.05));
            assert!(now >= was * 0.98, "{name} at {i}: {now} after {was}");
            assert!(i == 0 || was <= 0.0 || db(now / was) < 6.0 || now < 0.01 * full, "{name} jumps by {} dB at {i}", db(now / was));
            was = now;
        }
        assert!((was / full - 1.0).abs() < 0.02, "{name}: {was} of {full}");
        set(&mut s, 0.0);
        render(&mut s, &p, 0.3);
        assert!(most(&render(&mut s, &p, 0.1)) < 1e-4, "{name} back to nothing");
    }
}

#[test]
fn all_controllers_reset_forget_the_pedal() {
    let p = Patch { intensity: 0.0, ..plain() };
    let mut s = Ondes::new(SR);
    s.note_on(60, 1.0, &p);
    s.express(Expression::Pedal, 0.4);
    render(&mut s, &p, 0.3);
    assert!(rms(&render(&mut s, &p, 0.1)) > 0.001);
    for e in [Expression::Breath, Expression::Foot, Expression::Pressure] { s.express(e, 0.0) }
    s.express(Expression::Pedal, 1.0);
    render(&mut s, &p, 0.3);
    assert!(most(&render(&mut s, &p, 0.1)) < 1e-4, "a pedal at rest is not a key held down");
}

#[test]
fn a_breath_controller_at_rest_does_not_hide_a_reset() {
    let p = Patch { intensity: 0.0, ..plain() };
    let mut s = Ondes::new(SR);
    s.note_on(60, 1.0, &p);
    s.express(Expression::Pedal, 0.4);
    s.express(Expression::Breath, 0.0);
    for e in [Expression::Breath, Expression::Foot, Expression::Pressure] { s.express(e, 0.0) }
    s.express(Expression::Pedal, 1.0);
    render(&mut s, &p, 0.3);
    assert!(most(&render(&mut s, &p, 0.1)) < 1e-4);
}

#[test]
fn a_finger_that_rests_keeps_the_pitch_from_automation() {
    let p = |ring: f32| Patch { ring, ..plain() };
    let mut s = Ondes::new(SR);
    render(&mut s, &p(50.0), 0.5);
    s.ribbon_press(1.0);
    s.ribbon(Some(0.5));
    for i in 0..50 { render(&mut s, &p(50.0 + 0.2 * i as f32), 0.01); }
    assert!((pitch(&render(&mut s, &p(60.0), 0.3)) - 59.5).abs() < 0.01);
}

#[test]
fn breath_is_as_loud_at_any_sample_rate() {
    let of = |sr: f32| {
        let p = Patch { breath: 1.0, ..plain() };
        let mut s = Ondes::new(sr);
        s.note_on(60, 1.0, &p);
        render(&mut s, &p, 0.5);
        rms(&render(&mut s, &p, 4.0))
    };
    let levels = [44100.0, 48000.0, 96000.0, 192000.0].map(of);
    println!("breath {levels:.4?}");
    assert!(levels.iter().all(|l| db(l / levels[1]).abs() < 0.7));
}

#[test]
fn easy_mode_follows_how_hard_a_key_is_struck() {
    let of = |v: f32| {
        let mut s = Ondes::new(SR);
        s.note_on(60, v, &easy());
        let start = rms(&render(&mut s, &easy(), 0.01));
        render(&mut s, &easy(), 0.6);
        (start, rms(&render(&mut s, &easy(), 0.2)))
    };
    let all: Vec<f32> = [0.05, 0.3, 0.6, 1.0].map(|v| of(v).1).to_vec();
    assert!(all.windows(2).all(|w| db(w[1] / w[0]) > 5.0), "{all:?}");
    assert!(of(1.0).0 < 0.2 * all[3], "a hand has no instant attack");
    // pressure swells a soft one up to a hard one
    let mut s = Ondes::new(SR);
    s.note_on(60, 0.05, &easy());
    s.press(60, 1.0);
    render(&mut s, &easy(), 0.6);
    assert!((rms(&render(&mut s, &easy(), 0.2)) / all[3] - 1.0).abs() < 0.03);
    // and the wheel is a vibrato, not a volume
    s.wheel(1.0);
    let x = render(&mut s, &easy(), 1.0);
    let parts: Vec<f32> = x[24000..].chunks_exact(1200).map(pitch).collect();
    let (lo, hi) = parts.iter().fold((99.0f32, 0.0f32), |(a, b), x| (a.min(*x), b.max(*x)));
    assert!((0.5..1.1).contains(&(hi - lo)), "{lo} to {hi}");
}

#[test]
fn keys_step_or_glide_and_the_right_one_wins() {
    let after = |p: Patch, first: u8, second: u8| {
        let mut s = Ondes::new(SR);
        s.note_on(first, 1.0, &p);
        render(&mut s, &p, 0.3);
        s.note_on(second, 1.0, &p);
        let soon = s.hand.at;
        render(&mut s, &p, 0.8);
        let end = s.hand.at;
        s.note_off(second, &p);
        render(&mut s, &p, 0.8);
        (soon, end, s.hand.at)
    };
    assert_eq!(after(plain(), 60, 67), (67.0, 67.0, 60.0));
    let (soon, end, back) = after(Patch { glides: true, ..plain() }, 60, 67);
    assert!((soon - 60.0).abs() < 0.1 && end == 67.0 && back == 60.0);
    let low = Patch { lowest: true, ..plain() };
    assert_eq!(after(low, 60, 67), (60.0, 60.0, 60.0));
    assert_eq!(after(low, 60, 55), (55.0, 55.0, 60.0));
}

#[test]
fn a_pitch_can_outlast_its_key_only_if_asked() {
    for hold in [false, true] {
        let p = Patch { hold, ..plain() };
        let mut s = Ondes::new(SR);
        assert_eq!(most(&render(&mut s, &p, 0.3)), 0.0, "nothing sounds before something is touched");
        s.note_on(64, 1.0, &p);
        render(&mut s, &p, 0.3);
        s.note_off(64, &p);
        render(&mut s, &p, 1.0);
        let x = render(&mut s, &p, 0.3);
        assert_eq!(most(&x) > 0.01, hold);
        if hold { assert!((pitch(&x) - 64.0).abs() < 0.01) }
        s.reset();
        assert_eq!(most(&render(&mut s, &p, 0.3)), 0.0);
        assert!(s.silent());
    }
}

#[test]
fn automation_moves_the_ring() {
    let p = |ring: f32| Patch { hold: true, ring, ..plain() };
    let mut s = Ondes::new(SR);
    assert_eq!(most(&render(&mut s, &p(70.0), 0.3)), 0.0, "where a project left it is not a move");
    render(&mut s, &p(72.0), 0.5);
    assert!((pitch(&render(&mut s, &p(72.0), 0.5)) - 72.0).abs() < 0.01);
}

#[test]
fn bend_and_buttons_move_the_pitch() {
    let of = |p: Patch, bend: f32| {
        let mut s = Ondes::new(SR);
        s.note_on(60, 1.0, &p);
        s.bend(bend);
        render(&mut s, &p, 0.3);
        pitch(&render(&mut s, &p, 0.5)) - 60.0
    };
    assert!((of(plain(), 1.0) - 1.0).abs() < 0.01 && (of(plain(), -1.0) + 1.0).abs() < 0.01);
    assert!((of(Patch { shift: 6.5, ..plain() }, 0.0) - 6.5).abs() < 0.01);
}

#[test]
fn the_tones_have_the_spectra_of_their_waves() {
    let of = |i: usize| {
        let (mut w, r, m) = (Waves::default(), Rates::new(96000.0), tone(i));
        // 512 cycles exactly, after it has settled
        let hz = 96000.0 * 256.0 / 65536.0;
        for _ in 0..96000 { w.next(hz, &m, 0.0, &r); }
        let x: Vec<f32> = (0..65536).map(|_| w.next(hz, &m, 0.0, &r)).collect();
        let s = spectrum(&x);
        let h: Vec<f64> = (1..=8).map(|k| 20.0 * (s[256 * k] / s[256]).log10()).collect();
        println!("{}: {h:.1?}", TONES[i]);
        h
    };
    let near = |i: usize, want: &[(usize, f64)]| { let h = of(i); for (k, w) in want { assert!((h[k - 1] - w).abs() < 0.6, "{} harmonic {k}: {}", TONES[i], h[k - 1]) } };
    let none = |i: usize, which: &[usize]| { let h = of(i); for k in which { assert!(h[k - 1] < -70.0, "{} harmonic {k}: {}", TONES[i], h[k - 1]) } };
    // a sine; odd ones as in a square, 1/n, and those behind its low-pass at 750 Hz
    none(0, &[2, 4, 5, 6, 7, 8]);
    near(3, &[(3, -9.5), (5, -14.0), (7, -16.9)]);
    none(3, &[2, 4, 6, 8]);
    near(2, &[(3, -14.0), (5, -21.5)]);
    // a triangle cut at 0.74: sin(n a)/n^2 with a = 0.74 of a quarter turn
    let cut = |n: f64| 20.0 * ((n * CUT_ANGLE).sin() / (n * n) / CUT_ANGLE.sin()).abs().log10();
    near(1, &[(3, cut(3.0)), (5, cut(5.0))]);
    none(1, &[2, 4, 6]);
    // the pulse is 0.21 ms wide: sin(pi n w)/n
    let w = 0.21e-3 * 375.0 * std::f64::consts::PI;
    near(4, &[(2, 20.0 * ((2.0 * w).sin() / 2.0 / w.sin()).log10()), (6, 20.0 * ((6.0 * w).sin() / 6.0 / w.sin()).log10())]);
    // a folded sine has only the even ones: 1/(n^2 - 1)
    let (mut o, r) = (Waves::default(), Rates::new(96000.0));
    for _ in 0..96000 { o.next(375.0, &tone(5), 0.0, &r); }
    let s = spectrum(&(0..65536).map(|_| o.next(375.0, &tone(5), 0.0, &r)).collect::<Vec<f32>>());
    assert!(s[256] < 1e-4 * s[512] && (20.0 * (s[1024] / s[512]).log10() + 14.0).abs() < 0.3);
}
const CUT_ANGLE: f64 = 0.74 * std::f64::consts::FRAC_PI_2;

/// The loudest thing below 16 kHz that is no harmonic, beside the loudest harmonic, in decibels.
fn alias(i: usize, note: f32) -> f64 {
    let (mut w, r, m) = (Waves::default(), Rates::new(2.0 * SR), tone(i));
    let mut d = Decimate2::default();
    let hz = note_hz(note);
    let mut one = || { let a = w.next(hz, &m, 0.0, &r); let b = w.next(hz, &m, 0.0, &r); d.process(a, b) };
    for _ in 0..24000 { one(); }
    let n = 65536;
    let s = spectrum(&(0..n).map(|_| one()).collect::<Vec<f32>>());
    let bin = hz as f64 * n as f64 / SR as f64;
    let top = s.iter().copied().fold(0.0, f64::max);
    let bad = s.iter().enumerate().skip(12).take((16000.0 * n as f64 / SR as f64) as usize).filter(|(k, _)| {
        let h = *k as f64 / bin;
        (h - h.round()).abs() * bin > 8.0
    }).map(|(_, v)| *v).fold(0.0, f64::max);
    20.0 * (bad / top).log10()
}
#[test]
fn aliasing_stays_under_its_targets() {
    for (i, name) in TONES.iter().enumerate() {
        let worst = |notes: std::ops::RangeInclusive<u8>| notes.map(|n| (alias(i, n as f32 + 0.13), n)).fold((-999.0, 0), |a, b| if b.0 > a.0 { b } else { a });
        let (low, high) = (worst(24..=95), worst(96..=107));
        println!("{name}: {:.1} dB at {}, above B6 {:.1} dB at {}", low.0, low.1, high.0, high.1);
        assert!(low.0 < -60.0 && high.0 < -50.0, "{name}");
    }
}

#[test]
fn speakers_ring_on_and_can_be_switched_without_a_click() {
    for i in 1..4 {
        let mut p = plain();
        p.speakers = std::array::from_fn(|k| k == i);
        let mut s = Ondes::new(SR);
        s.note_on(69, 1.0, &p);
        render(&mut s, &p, 1.5);
        let on = render(&mut s, &p, 0.3);
        s.note_off(69, &p);
        render(&mut s, &p, 0.4);
        let after = render(&mut s, &p, 0.2);
        println!("speaker {}: {:.1} dB, after {:.1} dB", i + 1, db(rms(&on)), db(rms(&after)));
        assert!(rms(&after) > 0.01 * rms(&on), "speaker {i} goes on");
        s.note_on(69, 1.0, &p);
        render(&mut s, &p, 1.0);
        let steady = bend(&render(&mut s, &p, 0.3));
        p.speakers[i] = false;
        assert!(bend(&render(&mut s, &p, 0.3)) < 1.3 * steady, "speaker {i}");
        render(&mut s, &p, 40.0);
        s.note_off(69, &p);
        render(&mut s, &p, 2.0);
        assert!(s.silent(), "it ends");
    }
}

#[test]
fn anything_at_all_stays_bounded() {
    let mut dice = Noise::new(77);
    let mut r = move || 0.5 + 0.5 * dice.next();
    let mut s = Ondes::new(SR);
    let mut top = 0.0f32;
    for round in 0..160 {
        let flip = |x: f32| x > 0.5;
        let p = Patch {
            mix: Mix { onde: 2.0 * r(), creux: 2.0 * r(), gambe: 2.0 * r(), petit: r(), nasillard: 2.0 * r(), octaviant: 1.6 * r() }, breath: r(), mute: r(), octave: flip(r()),
            shift: 17.0 * r(), glides: flip(r()), hand: Secs(0.02 + r()), lowest: flip(r()), hold: flip(r()), sideways: 2.0 * r(), by_hand: flip(r()), intensity: r(), feel: r(),
            touch: Touch::Height, press_shakes: flip(r()), attack: Secs(0.005 + r()), fall: Secs(0.005 + r()), vibrato: r(), vibrato_rate: Hz(2.0 + 7.0 * r()),
            speakers: [flip(r()), flip(r()), flip(r()), true], balance: r(), power: 1.0, apart: r(), valves: r(), players: 1 + (8.0 * r()) as usize, loose: r(), volume: 1.0, ring: 24.0 + 71.0 * r(),
        };
        s.note_on((128.0 * r()) as u8 & 127, r(), &p);
        if round % 3 == 0 { s.note_off((128.0 * r()) as u8 & 127, &p) }
        s.ribbon((round % 4 == 0).then_some(r()));
        s.ribbon_press(r());
        s.bend(2.0 * r() - 1.0);
        s.wheel(r());
        top = top.max(most(&render(&mut s, &p, 0.15)));
        assert!(top.is_finite());
    }
    println!("most {top:.2}");
    assert!(top < 8.0);
}

#[test]
fn a_section_is_in_tune_on_the_whole_and_no_louder() {
    let of = |players: usize| {
        let p = Patch { players, ..plain() };
        let mut s = Ondes::new(SR);
        s.note_on(60, 1.0, &p);
        render(&mut s, &p, 1.0);
        render(&mut s, &p, 65536.5 / SR)
    };
    let (one, eight) = (of(1), of(8));
    let d = db(rms(&eight) / rms(&one));
    assert!(d.abs() < 3.0, "{d} dB");
    let s = spectrum(&eight[..65536]);
    let (mut sum, mut all) = (0.0, 0.0);
    for (k, v) in s.iter().enumerate().skip(330).take(60) { sum += k as f64 * v * v; all += v * v }
    let cents = 1200.0 * (sum / all * SR as f64 / 65536.0 / note_hz(60.0) as f64).log2();
    println!("a section of eight: {d:.1} dB, {cents:.1} cents");
    assert!(cents.abs() < 6.0);
}

#[test]
fn valves_add_partials_and_the_mute_takes_them() {
    let of = |valves: f32, mute: f32| {
        let p = Patch { valves, mute, ..plain() };
        let mut s = Ondes::new(SR);
        s.note_on(48, 1.0, &p);
        render(&mut s, &p, 0.5);
        let x = spectrum(&render(&mut s, &p, 65536.5 / SR)[..65536]);
        let bin = note_hz(48.0) * 65536.0 / SR;
        let at = |h: f32| x[(h * bin).round() as usize - 2..(h * bin).round() as usize + 3].iter().copied().fold(0.0, f64::max);
        20.0 * (at(2.0) / at(1.0)).log10()
    };
    let (none, some, all) = (of(0.0, 0.0), of(0.4, 0.0), of(1.0, 0.0));
    println!("second partial {none:.1}, {some:.1}, {all:.1} dB");
    assert!(none < -36.0 && some > none + 12.0 && all > some + 4.0);
    assert!(of(1.0, 1.0) < all - 1.0);
}

#[test]
#[ignore = "a measurement"]
fn cost() {
    let of = |name: &str, p: Patch| {
        let mut s = Ondes::new(SR);
        s.note_on(60, 1.0, &p);
        render(&mut s, &p, 1.0);
        // the least of several: what else the computer does only adds
        let least = (0..12).map(|_| {
            let t = std::time::Instant::now();
            render(&mut s, &p, 2.0);
            t.elapsed().as_secs_f32() / 2.0
        }).fold(f32::MAX, f32::min);
        println!("{name}: {:.2} %", 100.0 * least);
    };
    let every = Mix { onde: 2.0, creux: 2.0, gambe: 2.0, petit: 1.0, nasillard: 2.0, octaviant: 1.5 };
    of("one player, plain speaker", plain());
    of("one player, every tone", Patch { mix: every, ..plain() });
    for (i, n) in ["springs", "gong", "palme"].iter().enumerate() { of(&format!("with the {n}"), Patch { speakers: std::array::from_fn(|k| k == 0 || k == i + 1), ..plain() }) }
    of("eight players, plain speaker", Patch { players: 8, ..plain() });
    of("eight players, every tone, valves and speaker", Patch { players: 8, mix: every, valves: 0.5, speakers: [true; 4], ..plain() });
}
