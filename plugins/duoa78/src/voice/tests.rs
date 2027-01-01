use super::*;
use std::f64::consts::TAU;

const SR: f32 = 48000.0;

fn env(a: f32, d: f32, s: f32, r: f32) -> Adsr {
    Adsr { attack_s: a, decay_s: d, sustain: s, release_s: r }
}
fn quiet() -> Osc {
    Osc { tune: 0.0, fm1: 0.0, fm1_other: false, fm2: 0.0, fm2_env: false, width: 0.0, pwm: 0.0, pwm_env: false, level: 0.0, square: false }
}
/// Oscillator 1's saw through an open filter and an organ-like envelope, everything else off.
fn plain() -> Patch {
    Patch {
        pink: false, glide: Secs(0.0), transpose: 0.0, osc: [Osc { level: 0.5, ..quiet() }, quiet()], low: false, sync: false, lfo: Hz(5.0),
        sh1: 0.0, sh1_square: false, sh2: 0.0, sh2_square: false, sh_by_key: false, lag: Secs(0.0), noise: 0.0, ring: false,
        cutoff: Hz(16000.0), feedback: 0.0, hpf: Hz(5.0), key_cv: 0.0, key_cv_mixer: false, sh_cv: 0.0, sh_cv_lfo: false,
        env_cv: 0.0, env_cv_ar: false, gain: 0.0, vca_env: 1.0, vca_adsr: true, ar_attack: Secs(0.01), ar_release: Secs(0.05),
        adsr: env(0.005, 0.3, 1.0, 0.05), adsr_repeat: false, auto_repeat: false, ar_repeat: false, volume: 0.6, bend: 5.0,
    }
}
/// The same with oscillator 2.
fn second() -> Patch {
    Patch { osc: [quiet(), Osc { level: 0.5, ..quiet() }], ..plain() }
}
fn render(v: &mut Voice, p: &Patch, secs: f32) -> Vec<f32> {
    let mut out = vec![0.0; (v.sr * secs) as usize];
    out.chunks_mut(32).for_each(|c| v.render(p, c, &mut [0.0; 32][..c.len()]));
    out
}
fn play(p: &Patch, notes: &[u8], secs: f32) -> Vec<f32> {
    let mut v = Voice::new(SR);
    for n in notes { v.note_on(*n, 1.0, p) }
    render(&mut v, p, secs)
}
/// Level of one frequency by a Hann-windowed single-bin transform. 1.0 for a full-scale sine.
fn level(x: &[f32], hz: f64) -> f64 {
    let n = x.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, &v) in x.iter().enumerate() {
        let w = 1.0 - (TAU * i as f64 / n).cos();
        let a = TAU * hz * i as f64 / SR as f64;
        re += v as f64 * w * a.cos();
        im -= v as f64 * w * a.sin();
    }
    2.0 * (re * re + im * im).sqrt() / n
}
/// The strongest frequency within `reach` cents of one.
fn peak_hz(x: &[f32], around: f64, reach: i32) -> f64 {
    let f = |c: i32| around * 2f64.powf(c as f64 / 1200.0);
    (-reach..=reach).map(f).max_by(|a, b| level(x, *a).total_cmp(&level(x, *b))).unwrap()
}
fn cents(got: f64, want: f64) -> f64 {
    1200.0 * (got / want).log2()
}
fn hz(note: f64) -> f64 {
    440.0 * 2f64.powf((note - 69.0) / 12.0)
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn assert_pitch(x: &[f32], want: f64, what: &str) {
    let c = cents(peak_hz(x, want, 30), want);
    assert!(c.abs() <= 2.0, "{what}: {c} cents from {want} Hz");
}

#[test]
fn both_oscillators_play_in_tune_across_the_keyboard_and_the_sliders() {
    for (i, p) in [plain(), second()].into_iter().enumerate() {
        for (note, tune, transpose) in [(36, 0.0, 0.0), (69, 0.0, 0.0), (96, 0.0, 0.0), (48, 47.0, 0.0), (60, -31.5, 0.0), (60, 0.0, 2.0), (72, 0.0, -2.0)] {
            let mut p = Patch { transpose, ..p };
            p.osc[i].tune = tune;
            let want = hz(note as f64 + tune as f64 + 12.0 * transpose as f64);
            assert_pitch(&play(&p, &[note], 1.2)[9600..], want, &format!("oscillator {}, key {note}", i + 1));
        }
    }
}

#[test]
fn oscillator_1_goes_a_hundred_times_slower_and_leaves_the_keyboard() {
    let mut p = Patch { low: true, ..plain() };
    p.osc[0].tune = 47.2; // the top of its slider: 2 kHz, now 20 Hz
    for key in [40, 80] {
        let got = peak_hz(&play(&p, &[key], 3.0)[9600..], 20.0, 60);
        assert!(cents(got, 20.0).abs() < 5.0, "{got}");
    }
}

#[test]
fn two_keys_give_two_notes_and_one_key_gives_unison() {
    let mut p = second();
    p.osc[0].level = 0.5;
    for keys in [&[60u8, 67][..], &[67, 60], &[60, 63, 67]] {
        let x = &play(&p, keys, 1.2)[9600..];
        assert_pitch(x, hz(60.0), "the lowest");
        assert_pitch(x, hz(67.0), "the highest");
        if keys.len() == 3 { assert!(level(x, hz(63.0)) < 0.02 * level(x, hz(60.0)), "the middle key is silent") }
    }
    // the upper key let go
    let mut v = Voice::new(SR);
    for n in [60, 67] { v.note_on(n, 1.0, &p) }
    render(&mut v, &p, 0.1);
    assert_eq!(v.sounding(), 1 << 60 | 1 << 67);
    v.note_off(67, &p);
    assert_eq!(v.sounding(), 1 << 60);
    let x = render(&mut v, &p, 1.2);
    assert!(level(&x[9600..], hz(67.0)) < 1e-3);
}

#[test]
fn portamento_glides_the_low_note_only_while_a_key_is_down() {
    let p = Patch { glide: Secs(0.2), ..plain() };
    let mut v = Voice::new(SR);
    v.note_on(48, 1.0, &p);
    render(&mut v, &p, 0.01);
    assert_eq!(v.note, 48.0, "nothing to glide from");
    v.note_on(55, 1.0, &p);
    assert_eq!((v.keys.low(), v.keys.interval()), (48, 7), "the interval is there at once");
    v.note_off(55, &p);
    v.note_off(48, &p);
    v.note_on(60, 1.0, &p);
    render(&mut v, &p, 0.2);
    let at = v.note;
    assert!((at - (60.0 - 12.0 / std::f64::consts::E)).abs() < 0.1, "{at}");
    v.note_off(60, &p);
    render(&mut v, &p, 0.5);
    assert_eq!(v.note, at, "it stops where it was");
}

/// Everything below 16 kHz that is not a harmonic of `f0`, relative to the strongest harmonic.
fn worst_alias(x: &[f32], f0: f64) -> f64 {
    let top = (1..8).map(|h| level(x, h as f64 * f0)).fold(0.0, f64::max);
    let sr = SR as f64;
    let mut worst = 0.0f64;
    for h in 8..90 {
        let mut f = (h as f64 * f0) % sr;
        if f > sr / 2.0 { f = sr - f }
        let off = (f / f0 - (f / f0).round()).abs() * f0;
        if f < 16000.0 && off > 60.0 { worst = worst.max(level(x, f)) }
    }
    20.0 * (worst / top).log10()
}

#[test]
fn aliases_stay_far_below_the_note() {
    // C7; synced, oscillator 2 runs at an uneven multiple of it and still repeats at oscillator 1's rate
    let f0 = hz(96.0);
    let mut cases = Vec::new();
    for (name, square, width) in [("saw", false, 0.0), ("square", true, 0.0), ("pulse", true, 0.8)] {
        let mut p = plain();
        (p.osc[0].square, p.osc[0].width) = (square, width);
        cases.push((name, p, -60.0));
        let mut p = Patch { sync: true, ..second() };
        (p.osc[1].square, p.osc[1].width, p.osc[1].tune) = (square, width, 7.3);
        cases.push((name, p, -50.0));
    }
    // the ring modulator of an octave repeats at the lower rate too
    let mut p = Patch { ring: true, noise: 0.5, osc: [quiet(), quiet()], ..plain() };
    (p.osc[0].width, p.osc[1].tune) = (0.3, 12.0);
    p.sync = true;
    cases.push(("ring", p, -45.0));
    for (name, p, limit) in cases {
        let db = worst_alias(&play(&p, &[96], 1.0)[9600..], f0);
        println!("{name}, sync {}: worst alias {db:.1} dB", p.sync);
        assert!(db < limit, "{name} {db}");
    }
}

#[test]
fn sync_locks_oscillator_2_to_oscillator_1() {
    let mut p = Patch { sync: true, ..second() };
    p.osc[1].tune = 8.6;
    let x = &play(&p, &[57], 1.2)[9600..];
    assert!(level(x, 220.0) > 0.05 && level(x, 440.0) > 0.05);
    assert!(level(x, hz(65.6)) < 1e-3, "its own pitch is gone");
}

#[test]
fn ring_modulator_gives_sums_and_differences_and_not_its_inputs() {
    let mut p = Patch { ring: true, noise: 0.5, osc: [quiet(), quiet()], cutoff: Hz(11000.0), ..plain() };
    p.osc[1].tune = 5.3;
    let x = &play(&p, &[69], 1.2)[9600..];
    let (a, b) = (440.0, hz(74.3));
    for f in [b - a, a + b] {
        assert!(level(x, f) > 0.03, "{f}: {}", level(x, f));
    }
    for f in [a, b] { assert!(level(x, f) < 1e-3, "{f}: {}", level(x, f)) }
    // the exclusive-or of two equal squares hardly moves: only where drift sets their edges a moment apart
    let loud = rms(x);
    p.osc[1].tune = 0.0;
    p.sync = true;
    let still = rms(&play(&p, &[69], 1.0)[24000..]);
    assert!(still < 0.1 * loud, "{still} {loud}");
}

#[test]
fn sample_and_hold_steps_at_the_lfo_or_the_key_and_its_size_is_right() {
    // noise sampled at 5 Hz moves oscillator 1: its pitch holds still between samples
    let mut p = Patch { sh2: 1.0, lfo: Hz(5.0), ..plain() };
    p.osc[0].fm2 = 1.0;
    let mut v = Voice::new(SR);
    v.note_on(60, 1.0, &p);
    let mut steps = Vec::new();
    let mut last = f32::NAN;
    for i in 0..(10.0 * SR) as usize {
        v.render(&p, &mut [0.0], &mut [0.0]);
        let now = v.sh.next(0.0, false, 0.0, SR);
        if now != last { steps.push((i, now)) }
        last = now;
    }
    assert!((50..=52).contains(&steps.len()), "{} steps in 10 s", steps.len());
    let even = steps[2..].windows(2).all(|w| ((w[1].0 - w[0].0) as i32 - 9600).abs() <= 1);
    assert!(even && steps.iter().any(|s| s.1 > 0.5) && steps.iter().any(|s| s.1 < -0.5));

    // oscillator 1's slow square, sampled by the key: 2.3 V up or nothing; two octaves a volt at the filter
    let mut p = Patch { sh1: 1.0, sh1_square: true, sh_by_key: true, low: true, sh_cv: 1.0, ..plain() };
    p.osc[0].tune = -12.0;
    let mut v = Voice::new(SR);
    let mut seen = Vec::new();
    for i in 0..12 {
        v.note_on(60, 1.0, &p);
        render(&mut v, &p, 0.1 + 0.01 * i as f32);
        v.note_off(60, &p);
        seen.push(v.sh.next(0.0, false, 0.0, SR));
        render(&mut v, &p, 0.1);
        assert_eq!(v.sh.next(0.0, false, 0.0, SR), *seen.last().unwrap(), "it holds with the key up");
    }
    assert!(seen.iter().all(|s| s.abs() < 0.01 || (s - 2.3).abs() < 0.01), "{seen:?}");
    assert!(seen.iter().any(|s| *s > 1.0) && seen.iter().any(|s| *s < 1.0), "{seen:?}");
}

/// The pitch at which the filter oscillates by itself, and its level.
fn whistle(p: &Patch, note: u8, around: f64) -> (f64, f64) {
    let q = Patch { osc: p.osc.map(|o| Osc { level: 0.0, ..o }), feedback: 5.0, ..*p };
    let mut v = Voice::new(SR);
    v.note_on(note, 1.0, &q);
    render(&mut v, &Patch { noise: 0.3, ..q }, 0.1);
    let x = render(&mut v, &q, 1.5);
    let hz = peak_hz(&x[24000..], around, 60);
    (hz, level(&x[24000..], hz))
}

#[test]
fn filter_covers_its_range_in_tune_and_stops_at_its_ceiling() {
    for (ask, want) in [(25.0f32, 25.0), (110.0, 110.0), (1000.0, 1000.0), (5000.0, 5000.0), (16384.0, 11900.0)] {
        let (got, level) = whistle(&Patch { cutoff: Hz(ask), ..plain() }, 60, want);
        println!("asked for {ask} Hz: {got:.0} Hz, {level:.3}");
        assert!(level > 0.01 && cents(got, want).abs() < if ask > 10000.0 { 40.0 } else { 3.0 }, "{got} for {want}");
    }
    // the keyboard at full plays the filter in tune, from the low C
    for (key, want) in [(48, 500.0), (60, 1000.0), (72, 2000.0)] {
        let (got, _) = whistle(&Patch { cutoff: Hz(500.0), key_cv: 1.0, ..plain() }, key, want);
        assert!(cents(got, want).abs() < 3.0, "key {key}: {got}");
    }
    // envelopes: ten octaves at full, here three
    for ar in [false, true] {
        let p = Patch { cutoff: Hz(200.0), env_cv: 0.3, env_cv_ar: ar, ..plain() };
        let (got, _) = whistle(&p, 60, 1600.0);
        assert!(cents(got, 1600.0).abs() < 5.0, "{got}");
    }
}

#[test]
fn high_pass_thins_the_sound() {
    let at = |corner: f32| level(&play(&Patch { hpf: Hz(corner), ..plain() }, &[45], 1.0)[9600..], 110.0);
    let db = 20.0 * (at(1100.0) / at(5.0)).log10();
    assert!((db + 20.0).abs() < 0.5, "a decade below its corner: {db}");
}

#[test]
fn modulation_reaches_as_far_as_specified() {
    // the ADSR, held at the top: nine octaves at full, here two
    for i in 0..2 {
        let mut p = if i == 0 { plain() } else { second() };
        (p.osc[i].fm2, p.osc[i].fm2_env) = (2.0 / 9.0, true);
        assert_pitch(&play(&p, &[57], 1.2)[9600..], 880.0, "two octaves of envelope");
    }
    // the LFO's square only goes up, by an octave and a half
    let mut p = Patch { lfo: Hz(0.5), ..plain() };
    (p.osc[0].fm1, p.osc[0].fm1_other) = (1.0, true);
    let x = play(&p, &[57], 2.4);
    let best = |f: f64| (0..11).map(|i| level(&x[i * 9600..(i + 1) * 9600], f)).fold(0.0, f64::max);
    assert!(best(220.0) > 0.05 && best(hz(75.0)) > 0.05, "{} {}", best(220.0), best(hz(75.0)));
    // oscillator 1 through the mixer, unheld, moves oscillator 2 at audio rate: new partials around it
    let mut p = Patch { sh1: 1.0, ..second() };
    p.osc[0].tune = -13.4;
    let side = |fm1: f32| {
        let mut p = p;
        (p.osc[1].fm1, p.osc[1].fm1_other) = (fm1, true);
        let x = play(&p, &[69], 1.0);
        rms(&x[9600..]) as f64 - (1..20).map(|h| level(&x[9600..], 440.0 * h as f64).powi(2) / 2.0).sum::<f64>().sqrt()
    };
    assert!(side(0.3) > 5.0 * side(0.0).abs(), "{} {}", side(0.3), side(0.0));
    // the envelope narrows a pulse until its second harmonic is as strong as the first
    let mut p = plain();
    (p.osc[0].square, p.osc[0].pwm, p.osc[0].pwm_env) = (true, 1.0, true);
    let x = &play(&p, &[57], 1.0)[9600..];
    assert!((level(x, 440.0) / level(x, 220.0) - (0.05 * std::f64::consts::PI).cos()).abs() < 0.02);
}

#[test]
fn pitch_pads_bend_and_shake_both_oscillators() {
    for p in [plain(), second()] {
        let mut v = Voice::new(SR);
        v.bend(1.0);
        v.note_on(57, 1.0, &p);
        assert_pitch(&render(&mut v, &p, 1.2)[9600..], hz(62.0), "sharp");
        v.bend(0.0);
        v.wheel(1.0);
        let x = render(&mut v, &p, 1.2);
        let up = (9600..x.len() - 4800).step_by(1200).map(|i| level(&x[i..i + 4800], hz(57.9))).fold(0.0, f64::max);
        assert!(up > 0.7 * level(&play(&p, &[57], 0.5)[9600..14400], 220.0), "{up}");
    }
}

/// Seconds until the peaks of a high square rise above or fall below a share of its top.
fn crossing(x: &[f32], share: f32, rising: bool) -> f32 {
    let top = x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
    let pk: Vec<f32> = x.chunks(48).map(|c| c.iter().fold(0.0, |a: f32, v| a.max(v.abs())) / top).collect();
    pk.iter().position(|v| if rising { *v >= share } else { *v < share }).unwrap() as f32 * 0.001
}

#[test]
fn envelopes_keep_their_times_with_the_amplifier_shutting_early() {
    let mut base = plain();
    base.osc[0].square = true;
    // what the envelope is when the amplifier is at a share of its top
    let at = |share: f32| VCA_DEAD + share * (1.0 - VCA_DEAD);
    // ADSR: an attack on its way to 1.3
    let x = play(&Patch { adsr: env(0.4, 1.0, 1.0, 0.05), ..base }, &[84], 0.6);
    let want = 0.4 * (1.3 / (1.3 - at(0.5))).ln() / (1.3f32 / 0.3).ln();
    assert!((crossing(&x, 0.5, true) - want).abs() < 0.01, "attack");
    let x = play(&Patch { adsr: env(0.005, 1.0, 0.0, 0.05), ..base }, &[84], 1.2);
    let want = 0.005 - at(0.1).ln() / 4.6;
    assert!((crossing(&x[480..], 0.1, false) + 0.01 - want).abs() < 0.02, "decay");
    // AR: straight to its top, and down again
    let ar = Patch { vca_adsr: false, ar_attack: Secs(0.5), ar_release: Secs(1.0), ..base };
    let mut v = Voice::new(SR);
    v.note_on(84, 1.0, &ar);
    let x = render(&mut v, &ar, 1.5);
    let want = -0.5 * (1.0 - at(0.5)).ln() / 4.6;
    assert!((crossing(&x, 0.5, true) - want).abs() < 0.01, "AR attack");
    v.note_off(84, &ar);
    let x = render(&mut v, &ar, 1.2);
    assert!((crossing(&x, 0.1, false) + at(0.1).ln() / 4.6).abs() < 0.02, "AR release");
    assert!(rms(&x[48000..]) < 1e-4, "shut before the envelope gets to nothing");
}

#[test]
fn every_new_key_restarts_the_adsr_and_only_a_first_one_the_ar() {
    let adsr = Patch { adsr: env(0.005, 0.05, 0.0, 0.05), ..plain() };
    let ar = Patch { vca_adsr: false, ..plain() };
    let mut v = Voice::new(SR);
    v.note_on(60, 1.0, &adsr);
    render(&mut v, &adsr, 0.3);
    assert!(rms(&render(&mut v, &adsr, 0.05)) < 1e-3);
    v.note_on(64, 1.0, &adsr);
    assert!(rms(&render(&mut v, &adsr, 0.05)) > 0.02, "a second key is a new trigger");
    render(&mut v, &adsr, 0.3);
    v.note_off(64, &adsr);
    assert!(rms(&render(&mut v, &adsr, 0.05)) < 1e-3, "letting go is not");
    let mut v = Voice::new(SR);
    v.note_on(60, 1.0, &ar);
    render(&mut v, &ar, 0.3);
    let before = v.gain;
    v.note_on(72, 1.0, &ar);
    render(&mut v, &ar, 0.001);
    assert!((v.gain - before).abs() < 0.01);
    v.all_off();
    render(&mut v, &ar, 0.5);
    assert!(v.silent());
}

/// How often the amplifier opens in five seconds.
fn starts(p: &Patch, key: bool) -> usize {
    let mut v = Voice::new(SR);
    render(&mut v, p, 0.01);
    if key { v.note_on(60, 1.0, p) }
    let mut open = false;
    (0..7500).filter(|_| {
        v.render(p, &mut [0.0; 32], &mut [0.0; 32]);
        let was = std::mem::replace(&mut open, v.gain > 0.3);
        open && !was
    }).count()
}

#[test]
fn repeats_follow_the_lfo() {
    let adsr = Patch { lfo: Hz(4.0), adsr: env(0.005, 0.05, 0.0, 0.02), ..plain() };
    let ar = Patch { lfo: Hz(4.0), vca_adsr: false, ..plain() };
    assert_eq!((starts(&adsr, true), starts(&adsr, false)), (1, 0));
    for (name, p) in [("ADSR", Patch { adsr_repeat: true, ..adsr }), ("AR", Patch { ar_repeat: true, ..ar })] {
        assert!((19..=21).contains(&starts(&p, true)), "{name}: {}", starts(&p, true));
        assert_eq!(starts(&p, false), 0, "{name} needs a key");
        let auto = Patch { auto_repeat: true, ..p };
        assert!((19..=21).contains(&starts(&auto, false)), "{name} by itself: {}", starts(&auto, false));
    }
    // the gain slider holds the amplifier open with no key at all
    let drone = Patch { gain: 0.5, ..plain() };
    let mut v = Voice::new(SR);
    assert!(rms(&render(&mut v, &drone, 0.5)) > 0.02 && !v.silent());
}

#[test]
fn extremes_stay_finite() {
    for seed in 0..32u32 {
        let mut n = Noise::new(seed * 91 + 7);
        let mut r = || 0.5 + 0.5 * n.next();
        let mut osc = || Osc {
            tune: r() * 91.0 - 38.0, fm1: r(), fm1_other: r() > 0.5, fm2: r(), fm2_env: r() > 0.5, width: r(), pwm: r(), pwm_env: r() > 0.5,
            level: 1.0, square: r() > 0.5,
        };
        let osc = [osc(), osc()];
        let p = Patch {
            pink: r() > 0.5, glide: Secs(r() * 0.1), transpose: (r() * 2.99).floor() * 2.0 - 2.0, osc, low: r() > 0.5, sync: r() > 0.5, lfo: Hz(25.0 * r() + 0.1),
            sh1: r(), sh1_square: r() > 0.5, sh2: r(), sh2_square: r() > 0.5, sh_by_key: r() > 0.5, lag: Secs(0.0), noise: 1.0, ring: r() > 0.5,
            cutoff: Hz(16.0 * (10.0 * r()).exp2()), feedback: 5.5 * r().sqrt(), hpf: Hz(16.0 + 4000.0 * r() * r()), key_cv: r(), key_cv_mixer: r() > 0.5,
            sh_cv: r(), sh_cv_lfo: r() > 0.5, env_cv: r(), env_cv_ar: r() > 0.5, gain: r(), vca_env: 1.0, vca_adsr: r() > 0.5,
            ar_attack: Secs(0.01), ar_release: Secs(0.02), adsr: env(0.005, 0.1, r(), 0.02), adsr_repeat: r() > 0.5, auto_repeat: r() > 0.5, ar_repeat: r() > 0.5,
            volume: 1.0, bend: 12.0,
        };
        let mut v = Voice::new(44100.0);
        v.wheel(1.0);
        v.bend(1.0);
        for keys in [[127, 0], [60, 61]] {
            for k in keys { v.note_on(k, 1.0, &p) }
            let x = render(&mut v, &p, 0.4);
            let pk = x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()) && pk < 6.0, "{seed}: {pk}");
            v.all_off();
        }
    }
}

#[test]
fn a_slow_glide_arrives() {
    let p = Patch { glide: Secs(0.47), ..plain() };
    let mut v = Voice::new(96000.0);
    v.note_on(60, 1.0, &p);
    render(&mut v, &p, 0.1);
    v.note_on(72, 1.0, &p);
    v.note_off(60, &p);
    render(&mut v, &p, 6.0);
    assert!((v.note - 72.0).abs() < 0.001, "{}", v.note);
}

#[test]
fn all_off_stops_auto_repeat_until_the_next_key() {
    let p = Patch { auto_repeat: true, adsr_repeat: true, ..plain() };
    let mut v = Voice::new(SR);
    let loud = |x: Vec<f32>| x.iter().any(|v| v.abs() > 0.05);
    assert!(loud(render(&mut v, &p, 1.0)));
    v.all_off();
    render(&mut v, &p, 1.0);
    assert!(!loud(render(&mut v, &p, 1.0)) && v.silent());
    v.note_on(60, 1.0, &p);
    assert!(loud(render(&mut v, &p, 1.0)));
}
#[test]
fn a_reset_stops_auto_repeat_at_once() {
    let p = Patch { auto_repeat: true, adsr_repeat: true, ..plain() };
    let mut v = Voice::new(SR);
    let loud = |x: Vec<f32>| x.iter().any(|v| v.abs() > 0.05);
    assert!(loud(render(&mut v, &p, 1.0)));
    v.reset();
    assert!(!loud(render(&mut v, &p, 1.0)) && v.silent());
    v.note_on(60, 1.0, &p);
    assert!(loud(render(&mut v, &p, 1.0)));
}

/// What it played before some of its formulas moved to `synth-dsp`: every 1111th sample of each of these patches.
#[test]
fn it_sounds_as_it_did() {
    const WAS: &[[f32; 12]] = &[
        [0.00155, 0.04720, -0.02657, 0.02574, -0.02659, 0.00110, 0.04677, -0.02353, 0.02509, -0.01640, 0.00066, 0.04626],
        [0.00236, 0.04760, -0.02575, 0.02623, -0.06057, 0.00158, 0.04718, -0.02662, 0.02555, -0.05495, 0.00083, 0.04667],
        [0.00236, 0.04760, -0.02575, 0.02623, -0.06037, 0.00158, 0.04718, -0.02662, 0.02555, -0.05518, 0.00083, 0.04667],
    ];
    let now: Vec<[f32; 12]> = [2000.0, 11000.0, 16000.0].map(|cutoff_hz| {
        let p = Patch { cutoff: Hz(cutoff_hz), feedback: 3.0, env_cv: 0.1, ..plain() };
        let x = play(&p, &[50, 57], 0.3);
        std::array::from_fn(|k| x[1111 * (k + 1)])
    }).to_vec();
    for (i, now) in now.iter().enumerate() {
        for (a, b) in now.iter().zip(&WAS[i]) { assert!((a - b).abs() < 1e-4, "patch {i}: {now:?}") }
    }
}

/// With every source off, on a synth that has made no sound yet. What starts it is too faint to hear by itself.
#[test]
fn the_filter_starts_to_ring_from_silence() {
    let last = |cutoff: f32, resonance: f32| {
        let p = Patch { osc: [quiet(), quiet()], cutoff: Hz(cutoff), feedback: 5.0 * resonance, ..plain() };
        let x = play(&p, &[60], 2.5);
        let end = &x[72000..];
        let rms = (end.iter().map(|v| v * v).sum::<f32>() / end.len() as f32).sqrt();
        (rms, x.iter().position(|v| v.abs() > 0.7 * rms).unwrap() as f32 / 48.0)
    };
    for cutoff in [200.0, 1000.0, 5000.0] {
        let ((rings, ms), (hiss, _)) = (last(cutoff, 1.0), last(cutoff, 0.0));
        println!("{cutoff}: {:.1} dB, half of it after {ms:.0} ms, without resonance {:.1}", 20.0 * rings.log10(), 20.0 * hiss.log10());
        assert!(rings > 0.05 && hiss < 1e-4 && ms < 1000.0, "{cutoff}: {rings} {hiss} {ms}");
    }
}
