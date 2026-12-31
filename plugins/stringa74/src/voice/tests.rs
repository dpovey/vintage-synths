use super::*;
use std::time::Instant;
use synth_dsp::unit::Cents;

const SR: f32 = 48000.0;

/// The viola alone, straight from the filters.
fn plain() -> Patch {
    Patch {
        contrabass: false, cello: false, viola: true, violin: false, trumpet: false, horn: false, bass: 1.0, crescendo: 0.0, sustain: 0.0,
        volume: 1.0, modulation: false, output: false, tune: Cents(0.0),
    }
}
fn all() -> Patch {
    Patch { contrabass: true, cello: true, violin: true, trumpet: true, horn: true, modulation: true, ..plain() }
}
fn render(s: &mut Strings, p: &Patch, secs: f32) -> [Vec<f32>; 2] {
    let n = (s.sr * secs) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    l.chunks_mut(BLOCK).zip(r.chunks_mut(BLOCK)).for_each(|(l, r)| s.render(p, l, r));
    [l, r]
}
fn play(p: &Patch, keys: &[u8], secs: f32) -> Vec<f32> {
    let mut s = Strings::new(SR);
    for k in keys { s.note_on(*k, 1.0, p) }
    render(&mut s, p, secs)[0].clone()
}
/// Level of one frequency by a Hann-windowed single-bin transform. 1.0 for a full-scale sine.
fn level(x: &[f32], hz: f64) -> f64 {
    let n = x.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, &v) in x.iter().enumerate() {
        let w = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        let (s, c) = (std::f64::consts::TAU * hz * i as f64 / SR as f64).sin_cos();
        re += v as f64 * w * c;
        im -= v as f64 * w * s;
    }
    2.0 * (re * re + im * im).sqrt() / n
}
fn hz(note: u8) -> f64 {
    440.0 * 2f64.powf((note as f64 - 69.0) / 12.0)
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn db(ratio: f64) -> f64 {
    20.0 * ratio.log10()
}
fn harmonics(p: &Patch, note: u8, f0: f64, n: usize) -> Vec<f64> {
    let x = play(p, &[note], 1.5);
    let of: Vec<f64> = (1..=n).map(|h| db(level(&x[24000..], f0 * h as f64))).collect();
    of.iter().map(|x| x - of[0]).collect()
}
fn brass(horn: bool) -> Patch {
    Patch { viola: false, trumpet: true, horn, ..plain() }
}

#[test]
fn every_key_sounds_at_once_and_in_tune() {
    let keys: Vec<u8> = (LOWEST..LOWEST + 49).collect();
    let x = play(&plain(), &keys, 4.5);
    let x = &x[24000..];
    for k in LOWEST..LOWEST + 49 {
        // alone, and in the crowd
        let alone = level(&play(&plain(), &[k], 1.5)[24000..], hz(k));
        let here = level(x, hz(k));
        assert!(alone > 1e-4 && here > 0.25 * alone, "key {k}: {alone} alone, {here} among all");
    }
    // the bass has the lowest key, not one more voice for each
    let bass = Patch { viola: false, cello: true, ..plain() };
    let two = play(&bass, &[43, 40], 2.0);
    assert!(level(&two[48000..], hz(40)) > 50.0 * level(&two[48000..], hz(43)));
    assert!(rms(&play(&bass, &[BASS_END], 1.0)) == 0.0, "no bass above its keys");
}

#[test]
fn registers_have_the_spectra_of_the_circuit() {
    // from a separate calculation of the same circuit, which fits the recordings (notes/findings.md); harmonics 2 to 8 of an F
    let near = |name: &str, got: Vec<f64>, want: &[f64]| {
        for (h, (g, w)) in got[1..].iter().zip(want).enumerate() { assert!((g - w).abs() < 0.4, "{name} harmonic {}: {g:.1}, not {w}", h + 2) }
    };
    near("trumpet", harmonics(&brass(false), 65, hz(65), 8), &[-0.2, -1.2, -2.4, -3.5, -4.5, -5.2, -5.6]);
    near("horn", harmonics(&brass(true), 65, hz(65), 8), &[1.3, 3.5, 7.3, -0.5, -8.4, -14.3, -19.1]);
    near("viola", harmonics(&plain(), 65, hz(65), 8), &[0.1, -1.9, -4.2, -6.3, -8.3, -10.2, -11.9]);
    let violin = Patch { viola: false, violin: true, ..plain() };
    near("violin", harmonics(&violin, 65, hz(77), 8), &[-3.5, -7.9, -11.8, -15.1, -17.9, -20.4, -22.4]);
}

#[test]
fn registers_balance() {
    let of = |p: Patch| db(rms(&play(&Patch { modulation: true, ..p }, &[48, 55, 64], 4.0)[24000..]) as f64);
    let viola = of(plain());
    let none = Patch { viola: false, ..plain() };
    for (name, p) in [("violin", Patch { violin: true, ..none }), ("trumpet", brass(false)), ("horn", brass(true)),
        ("cello", Patch { cello: true, ..none }), ("contrabass", Patch { contrabass: true, ..none })] {
        let d = of(p) - viola;
        println!("{name} {d:.1} dB beside the viola");
        assert!(d.abs() < 12.0, "{name}: {d}");
    }
    let x = play(&all(), &[41, 48, 53, 60, 65, 69, 72, 77], 4.0);
    println!("viola triad {viola:.1} dB, everything {:.1} dB, peak {:.2}", db(rms(&x) as f64), x.iter().fold(0.0f32, |m, v| m.max(v.abs())));
}

#[test]
fn sustain_length_reaches_what_the_recordings_have() {
    let tail = |sustain: f32| {
        let p = Patch { sustain, ..plain() };
        let mut s = Strings::new(SR);
        s.note_on(65, 1.0, &p);
        let on = rms(&render(&mut s, &p, 0.5)[0][12000..]);
        s.note_off(65, &p);
        // to 38 dB below, where the recording's noise begins
        render(&mut s, &p, 5.0)[0].chunks(480).position(|c| rms(c) < 0.0126 * on).unwrap() as f32 * 0.01
    };
    let (short, middle, long) = (tail(0.0), tail(0.5), tail(1.0));
    assert!((0.14..0.24).contains(&short), "{short}");
    assert!((0.4..1.0).contains(&middle), "{middle}");
    assert!((2.3..3.2).contains(&long), "{long}");
    assert!((tail_s(1.0) / long - 1.0).abs() < 0.5, "{} shown, {long}", tail_s(1.0));
}

#[test]
fn a_new_key_cuts_the_tails_but_not_what_is_held() {
    let p = Patch { sustain: 1.0, ..plain() };
    let mut s = Strings::new(SR);
    s.note_on(60, 1.0, &p);
    s.note_on(65, 1.0, &p);
    render(&mut s, &p, 0.5);
    s.note_off(65, &p);
    let before = &render(&mut s, &p, 0.3)[0][4800..];
    let (tail, kept) = (level(before, hz(65)), level(before, hz(60)));
    s.note_on(72, 1.0, &p);
    render(&mut s, &p, 0.1);
    let after = &render(&mut s, &p, 0.2)[0];
    // the recording's fall by 10 to 12 dB, besides what the tail loses anyway
    let cut = db(level(after, hz(65)) / tail);
    assert!((-19.0..-9.0).contains(&cut), "{cut}");
    assert!(db(level(after, hz(60)) / kept).abs() < 0.5);
}

#[test]
fn crescendo_fades_the_strings_in_but_not_the_brass_or_a_second_key() {
    let start = |p: &Patch| {
        let x = play(p, &[60], 3.0);
        db((rms(&x[2400..4800]) / rms(&x[96000..])) as f64)
    };
    assert!(start(&plain()) > -1.0);
    let half = start(&Patch { crescendo: 0.5, ..plain() });
    assert!((-6.5..-3.0).contains(&half), "{half}");
    assert!(start(&Patch { crescendo: 1.0, ..plain() }) < -12.0);
    assert!(start(&Patch { crescendo: 1.0, ..brass(false) }) > -1.0);
    let p = Patch { crescendo: 1.0, ..plain() };
    let mut s = Strings::new(SR);
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 3.0);
    let before = rms(&render(&mut s, &p, 0.2)[0]);
    s.note_on(67, 1.0, &p);
    assert!(rms(&render(&mut s, &p, 0.2)[0]) > 0.95 * before);
}

#[test]
fn nothing_clicks_when_a_control_moves() {
    // the largest step between samples, against that of the steady sound
    let step = |x: &[f32]| x.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    let p = Patch { modulation: true, violin: true, ..plain() };
    for (name, q) in [("viola", Patch { viola: false, ..p }), ("modulation", Patch { modulation: false, ..p }), ("volume", Patch { volume: 0.3, ..p }),
        ("trumpet", Patch { trumpet: true, ..p }), ("output", Patch { output: true, ..p }), ("crescendo", Patch { crescendo: 1.0, ..p }), ("horn", Patch { horn: true, ..p })] {
        let mut s = Strings::new(SR);
        s.note_on(52, 1.0, &p);
        let steady = step(&render(&mut s, &p, 1.0)[0][24000..]).max(step(&play(&q, &[52], 1.0)[24000..]));
        let moved = step(&render(&mut s, &q, 0.1)[0]);
        assert!(moved < 1.5 * steady, "{name}: {moved} against {steady}");
    }
}

#[test]
fn aliases_stay_far_below_the_note() {
    for (key, from) in [(84u8, 0.0), (76, 0.0), (90, 0.0)] {
        let p = Patch { violin: true, viola: false, ..plain() };
        let x = play(&p, &[key], 1.5);
        let x = &x[24000..];
        let f0 = hz(key + 12);
        let top = level(x, f0);
        // everything up to 16 kHz that is not a harmonic
        let mut worst = 0.0f64;
        let mut f = 60.0 + from;
        while f < 16000.0 {
            let off = (f / f0 - (f / f0).round()).abs() * f0;
            if off > 12.0 { worst = worst.max(level(x, f)) }
            f += 7.0;
        }
        let d = db(worst / top);
        println!("key {key}: worst alias {d:.0} dB");
        assert!(d < -60.0, "{key}: {d}");
    }
}

#[test]
fn it_bends_and_tunes_all_keys_together() {
    let p = Patch { tune: Cents(50.0), ..plain() };
    let x = play(&p, &[69], 1.5);
    assert!(level(&x[24000..], 452.893) > 20.0 * level(&x[24000..], 440.0));
    let mut s = Strings::new(SR);
    s.bend(1.0);
    s.note_on(69, 1.0, &plain());
    let x = render(&mut s, &plain(), 1.5)[0].clone();
    assert!(level(&x[24000..], 493.883) > 20.0 * level(&x[24000..], 440.0));
}

#[test]
fn it_comes_to_rest_and_the_pedal_holds() {
    let p = all();
    let mut s = Strings::new(SR);
    assert!(s.silent());
    s.pedal(true, &p);
    s.note_on(45, 1.0, &p);
    render(&mut s, &p, 0.5);
    s.note_off(45, &p);
    assert_eq!(s.sounding(), 1 << 45);
    assert!(rms(&render(&mut s, &p, 1.0)[0]) > 0.01);
    s.pedal(false, &p);
    assert_eq!(s.sounding(), 0);
    render(&mut s, &p, 1.5);
    assert!(s.silent());
    assert_eq!(rms(&render(&mut s, &p, 0.1)[0]), 0.0);
    // panic ends even the longest tail
    let p = Patch { sustain: 1.0, ..all() };
    s.note_on(45, 1.0, &p);
    render(&mut s, &p, 0.5);
    s.all_off();
    render(&mut s, &p, 0.6);
    assert!(s.silent());
}

#[test]
fn the_brass_fades_out_before_it_rests() {
    for p in [brass(false), brass(true)] {
        let mut s = Strings::new(SR);
        for k in 0..10 { s.note_on(40 + 3 * k, 1.0, &p) }
        let most = render(&mut s, &p, 1.0)[0].iter().fold(0.0f32, |m, x| m.max(x.abs()));
        for k in 0..10 { s.note_off(40 + 3 * k, &p) }
        let tail = &render(&mut s, &p, 1.5)[0];
        let end = tail.iter().rposition(|x| *x != 0.0).unwrap();
        assert!(s.silent() && tail[end].abs() < 1e-5 * most, "ends on {} after {most}", tail[end]);
        // and starts again as new
        let mut new = Strings::new(SR);
        s.note_on(60, 1.0, &p);
        new.note_on(60, 1.0, &p);
        let [a, b] = [&mut s, &mut new].map(|s| rms(&render(s, &p, 0.5)[0]));
        assert!((a / b - 1.0).abs() < 0.02, "{a}, new {b}");
    }
}

#[test]
fn after_a_panic_a_new_key_does_not_bring_the_old_ones_back() {
    let p = Patch { cello: true, sustain: 1.0, ..plain() };
    let mut s = Strings::new(SR);
    s.note_on(60, 1.0, &p);
    s.note_on(40, 1.0, &p);
    render(&mut s, &p, 1.0);
    s.all_off();
    render(&mut s, &p, 0.01);
    s.note_on(65, 1.0, &p);
    render(&mut s, &p, 0.5);
    let x = &render(&mut s, &p, 0.5)[0];
    let (old, new) = (level(x, hz(60)), level(x, hz(65)));
    assert!(db(old / new) < -60.0, "{:.1} dB", db(old / new));
}

#[test]
fn the_contrabass_is_an_octave_below_or_silent() {
    let contrabass = Patch { contrabass: true, viola: false, ..plain() };
    assert_eq!(rms(&play(&contrabass, &[7], 0.5)), 0.0);
    assert!(rms(&play(&contrabass, &[12], 0.5)) > 0.0);
}

#[test]
fn extremes_stay_finite() {
    let mut s = Strings::new(192000.0);
    let p = Patch { sustain: 1.0, crescendo: 1.0, ..all() };
    for k in 0..128 { s.note_on(k, 1.0, &p) }
    s.bend(1.0);
    s.wheel(1.0);
    let x = render(&mut s, &p, 0.3);
    assert!(x.iter().flatten().all(|v| v.is_finite() && v.abs() < 20.0));
    let mut s = Strings::new(44100.0);
    s.note_on(127, 1.0, &p);
    s.bend(-1.0);
    assert!(render(&mut s, &p, 0.3).iter().flatten().all(|v| v.is_finite()));
}

/// Prints what share of one core the sound takes: `cargo test --release -p stringa74 -- --ignored --nocapture cost`.
#[test]
#[ignore]
fn cost() {
    for (name, keys, p) in [("one key, viola", 1, Patch { modulation: true, ..plain() }), ("8 keys, everything on", 8, all()), ("all 49 keys, everything on", 49, all()),
        ("all 128 notes, everything on", 128, all()), ("49 tails, everything on", 49, Patch { sustain: 1.0, ..all() })] {
        let mut s = Strings::new(SR);
        let first = if keys == 128 { 0 } else { LOWEST };
        for k in 0..keys { s.note_on(first + k, 1.0, &p) }
        render(&mut s, &p, 0.5);
        if name.contains("tails") { for k in 0..keys { s.note_off(first + k, &p) } }
        let from = Instant::now();
        render(&mut s, &p, 2.0);
        println!("{name}: {:.2} % of a core", 50.0 * from.elapsed().as_secs_f32());
    }
}
