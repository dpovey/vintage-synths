use super::*;
use std::f64::consts::TAU;

const SR: f32 = 48000.0;

fn env(a: f32, d: f32, s: f32, r: f32) -> Adsr {
    Adsr { attack_s: a, decay_s: d, sustain: s, release_s: r }
}
/// Oscillator 1's saw through an open two-pole filter, every voice the same and in the middle.
fn plain() -> Patch {
    Patch {
        volume: 1.0, spread: 0.0, auto: true, hold: false, chord: false, tune_cents: 0.0, variation: 0.0, porta: 0.0, unison: false,
        detune_cents: 0.0, lfo_rate: 0.7, lfo_shape: Shape::Sine, fm_depth: 0.0, fm_osc: [false; 2], fm_filter: false, pwm_depth: 0.0,
        pwm_osc: [false; 2], freq: [0.0, 0.0], wave: [Wave::Saw; 2], width: 0.0, sync: false, f_env: false, cutoff: 1.0, resonance: 0.0,
        env_amt: 0.0, osc_1: true, osc_2: 0.0, noise: false, four_pole: false, track: true, vcf: env(0.001, 0.3, 1.0, 0.05),
        vca: env(0.001, 0.3, 1.0, 0.05), steps: false, offset: false, vel_filter: false, vel_amp: false, lever_rate: 0.7,
        lever_shape: LeverShape::Sine, lever_depth: 0.0, lever_osc: [true; 2], bend_osc_2: false, narrow: false, transpose: 0.0,
    }
}
fn render(s: &mut Poly, p: &Patch, secs: f32) -> [Vec<f32>; 2] {
    let n = (s.sr * secs) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    l.chunks_mut(32).zip(r.chunks_mut(32)).for_each(|(l, r)| s.render(p, l, r));
    [l, r]
}
fn play(p: &Patch, note: u8, secs: f32) -> Vec<f32> {
    let mut s = Poly::new(SR);
    s.note_on(note, 1.0, p);
    let [l, _] = render(&mut s, p, secs);
    l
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
fn cents(f: f64, of: f64) -> f64 {
    1200.0 * (f / of).log2()
}
fn peak_hz(x: &[f32], around: f64, cents: i32) -> f64 {
    let f = |c: i32| around * 2f64.powf(c as f64 / 1200.0);
    let best = |c: &mut dyn Iterator<Item = i32>| c.max_by(|a, b| level(x, f(*a)).total_cmp(&level(x, f(*b)))).unwrap();
    let near = best(&mut (-cents..=cents).step_by(8));
    f(best(&mut (near - 8..=near + 8)))
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn db(ratio: f64) -> f64 {
    20.0 * ratio.log10()
}
fn keys(s: &Poly) -> Vec<u8> {
    let mut k: Vec<u8> = s.voices.iter().filter(|v| v.gate).map(|v| v.key).collect();
    k.sort();
    k
}
fn playing(p: &Patch, notes: &[u8]) -> Poly {
    let mut s = Poly::new(SR);
    notes.iter().for_each(|n| s.note_on(*n, 1.0, p));
    s
}
/// Rising zero crossings a second, over the middle of a held note: its pitch, if the wave is simple.
fn crossings(x: &[f32]) -> f64 {
    let up: Vec<f64> = (1..x.len()).filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0).map(|i| i as f64 - (x[i] / (x[i] - x[i - 1])) as f64).collect();
    (up.len() - 1) as f64 * SR as f64 / (up[up.len() - 1] - up[0])
}

#[test]
fn it_plays_in_tune_on_both_oscillators() {
    let second = Patch { osc_1: false, osc_2: 1.0, ..plain() };
    for (p, note, want) in [
        (plain(), 69, 440.0), (Patch { freq: [24.0, 0.0], ..plain() }, 45, 440.0), (Patch { transpose: -1.0, ..plain() }, 69, 220.0),
        (Patch { freq: [0.0, 7.0], ..second }, 62, 440.0), (Patch { transpose: 1.0, tune_cents: 50.0, ..second }, 57, 452.893),
        (Patch { detune_cents: -30.0, ..second }, 69, 432.442),
    ] {
        let f = peak_hz(&play(&p, note, 1.2)[9600..], want, 40);
        assert!(cents(f, want).abs() < 1.6, "{note}: {f}, {want} wanted");
    }
}

#[test]
fn auto_tunes_the_voices_and_without_it_they_drift_apart() {
    let spread = |auto: bool| {
        let p = Patch { auto, variation: 0.5, ..plain() };
        let mut s = Poly::new(SR);
        let mut off = Vec::new();
        for _ in 0..VOICES {
            s.note_on(69, 1.0, &p);
            let [x, _] = render(&mut s, &p, 0.8);
            off.push(cents(peak_hz(&x[9600..], 440.0, 40), 440.0));
            s.note_off(69, &p);
            render(&mut s, &p, 0.3);
        }
        off.iter().fold(0.0f64, |a, c| a.max(c.abs()))
    };
    let (tuned, free) = (spread(true), spread(false));
    println!("worst voice: {tuned:.1} cents tuned, {free:.1} not");
    assert!(tuned < 4.0 && free > 6.0 && free < 16.0);
}

/// Everything that is not a harmonic of `f0`, relative to the strongest harmonic, below 16 kHz.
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
    db(worst / top)
}

#[test]
fn aliases_stay_far_below_the_note() {
    for wave in [Wave::Saw, Wave::Pulse] {
        for note in [84, 91, 96] {
            let p = Patch { wave: [wave; 2], width: 0.6, four_pole: true, ..plain() };
            let a = worst_alias(&play(&p, note, 0.6)[4800..24000], note_hz(note as f32) as f64);
            println!("{wave:?} {note}: {a:.1} dB");
            assert!(a < -58.0, "{wave:?} {note}: {a}");
        }
    }
}

#[test]
fn the_pulse_goes_from_square_to_thin_and_the_lfo_moves_it() {
    let duty = |p: &Patch, from: usize, len: usize| {
        let x = &play(p, 48, 2.0)[from..from + len];
        let (lo, hi) = x.iter().fold((0f32, 0f32), |(a, b), v| (a.min(*v), b.max(*v)));
        x.iter().filter(|v| **v > 0.5 * (lo + hi)).count() as f32 / x.len() as f32
    };
    let p = Patch { wave: [Wave::Pulse; 2], ..plain() };
    for (width, want) in [(0.0, 0.5), (0.5, 0.685), (1.0, 0.87)] {
        let got = duty(&Patch { width, ..p }, 9600, 36700);
        assert!((got - want).abs() < 0.02, "{width}: {got}");
    }
    let swept = Patch { pwm_depth: 1.0, pwm_osc: [true, false], lfo_rate: 0.2, ..p };
    let all: Vec<f32> = (0..8).map(|i| duty(&swept, 4800 + 11000 * i, 1468)).collect();
    let (lo, hi) = all.iter().fold((1f32, 0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    assert!(lo < 0.25 && hi > 0.75, "{all:?}");
}

#[test]
fn the_mixer_only_switches() {
    let level = |p: &Patch| rms(&play(p, 48, 0.8)[9600..]);
    let saw = level(&plain());
    let second = |osc_2| Patch { osc_1: false, osc_2, ..plain() };
    assert!((level(&second(1.0)) / saw - 1.0).abs() < 0.02);
    assert!((level(&second(HALF)) / saw - 0.5).abs() < 0.02);
    assert!(level(&second(0.0)) < 1e-5);
    let noise = level(&Patch { osc_1: false, noise: true, ..plain() }) / saw;
    println!("noise {:.1} dB from a saw", db(noise as f64));
    assert!((0.2..1.2).contains(&noise));
}

/// How loud the partials of a low note come through, in decibels from the open filter.
fn through(p: &Patch, hz: f64) -> f64 {
    let open = Patch { cutoff: 1.0, resonance: 0.0, env_amt: 1.0, ..*p };
    let l = |p: &Patch| level(&play(p, 36, 1.2)[9600..], hz);
    db(l(p) / l(&open))
}

#[test]
fn one_button_changes_the_slope() {
    let f0 = note_hz(36.0) as f64;
    for (four_pole, want) in [(false, 12.0), (true, 24.0)] {
        // an octave far above the cutoff, which is at the note itself plus an octave
        let p = Patch { four_pole, cutoff: 0.2, ..plain() };
        let slope = through(&p, 16.0 * f0) - through(&p, 32.0 * f0);
        assert!((slope - want).abs() < 1.6, "{four_pole}: {slope}");
    }
}

#[test]
fn resonance_makes_the_two_pole_louder_and_the_four_pole_quieter() {
    let change = |four_pole| {
        let l = |resonance| rms(&play(&Patch { four_pole, cutoff: 0.5, resonance, ..plain() }, 36, 1.0)[9600..]);
        db((l(0.9) / l(0.0)) as f64)
    };
    let (two, four) = (change(false), change(true));
    println!("two-pole {two:.1} dB, four-pole {four:.1} dB");
    assert!(two > 0.5 && four < -3.0);
}

#[test]
fn neither_filter_sings_by_itself() {
    for four_pole in [false, true] {
        let p = Patch { osc_1: false, four_pole, resonance: 1.0, cutoff: 0.6, ..plain() };
        let mut s = playing(&Patch { osc_1: true, ..p }, &[60]);
        render(&mut s, &Patch { osc_1: true, ..p }, 0.5);
        render(&mut s, &p, 3.0);
        let [x, _] = render(&mut s, &p, 0.5);
        assert!(rms(&x) < 1e-3, "{four_pole}: {}", rms(&x));
    }
}

#[test]
fn changing_the_filter_under_a_note_does_not_click() {
    let mut s = playing(&plain(), &[48]);
    let jump = |x: &[f32]| x.windows(3).fold(0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let p = Patch { cutoff: 0.3, ..plain() };
    render(&mut s, &p, 0.5);
    let steady = jump(&render(&mut s, &p, 0.3)[0]);
    for four_pole in [true, false, true] {
        let x = render(&mut s, &Patch { four_pole, ..p }, 0.3);
        assert!(jump(&x[0]) < 1.6 * steady, "{} against {steady}", jump(&x[0]));
    }
}

#[test]
fn the_filter_envelope_bends_oscillator_2_by_an_octave() {
    let p = Patch { osc_1: false, osc_2: 1.0, f_env: true, env_amt: 1.0, ..plain() };
    let f = peak_hz(&play(&p, 57, 1.2)[9600..], 440.0, 40);
    assert!(cents(f, 440.0).abs() < 3.0, "{f}");
}

#[test]
fn sync_locks_oscillator_2_to_oscillator_1() {
    let p = Patch { osc_1: false, osc_2: 1.0, freq: [0.0, 7.0], sync: true, ..plain() };
    let x = play(&p, 45, 1.2);
    let x = &x[9600..];
    // the partials are oscillator 1's, though it isn't heard, and nothing is at oscillator 2's own pitch
    assert!(level(x, 110.0) > 0.05 && level(x, 220.0) > 0.02);
    assert!(level(x, 164.81) < 0.01 * level(x, 110.0));
}

#[test]
fn the_lfos_and_the_bender_go_where_the_buttons_send_them() {
    let swing = |p: &Patch, wheel: f32, bend: f32| {
        let mut s = playing(p, &[69]);
        s.wheel(wheel);
        s.bend(bend);
        let [x, _] = render(&mut s, p, 1.5);
        let f: Vec<f64> = x[14400..].chunks(960).map(crossings).collect();
        (cents(f.iter().copied().fold(1e9, f64::min), 440.0), cents(f.iter().copied().fold(0.0, f64::max), 440.0))
    };
    let slow = Patch { lfo_rate: 0.5, lever_rate: 0.5, ..plain() };
    let (lo, hi) = swing(&Patch { fm_depth: 0.5, fm_osc: [true, false], ..slow }, 0.0, 0.0);
    assert!((-320.0..-260.0).contains(&lo) && (260.0..320.0).contains(&hi), "{lo} {hi}");
    let (lo, hi) = swing(&Patch { fm_depth: 0.5, fm_osc: [true, false], lfo_shape: Shape::Square, ..slow }, 0.0, 0.0);
    assert!(lo > -20.0 && (260.0..320.0).contains(&hi), "{lo} {hi}");
    let (lo, hi) = swing(&Patch { fm_depth: 1.0, fm_osc: [false, true], ..slow }, 0.0, 0.0);
    assert!(lo > -3.0 && hi < 3.0, "{lo} {hi}");
    let (lo, hi) = swing(&slow, 0.5, 0.0);
    assert!((-220.0..-160.0).contains(&lo) && (160.0..220.0).contains(&hi), "{lo} {hi}");
    let (lo, hi) = swing(&Patch { lever_osc: [false, true], lever_depth: 1.0, ..slow }, 1.0, 0.0);
    assert!(lo > -3.0 && hi < 3.0, "{lo} {hi}");
    assert!((swing(&slow, 0.0, 1.0).0 - 1200.0).abs() < 4.0);
    assert!((swing(&Patch { narrow: true, ..slow }, 0.0, -1.0).1 + 200.0).abs() < 4.0);
    assert!(swing(&Patch { bend_osc_2: true, ..slow }, 0.0, 1.0).1.abs() < 3.0);
}

#[test]
fn portamento_is_polyphonic_and_can_go_in_steps() {
    // half way along the knob: a second an octave
    let p = Patch { porta: 0.5, unison: true, ..plain() };
    let pitch_after = |p: &Patch| {
        let mut s = playing(p, &[57]);
        // in step, so that the voices sound as one
        s.voices.iter_mut().for_each(|v| v.osc = [Vco::at_phase(0.0), Vco::at_phase(0.0)]);
        render(&mut s, p, 0.3);
        s.note_off(57, p);
        s.note_on(69, 1.0, p);
        render(&mut s, p, 0.45);
        let notes: Vec<f64> = s.voices.iter().map(|v| v.note).collect();
        (notes, crossings(&render(&mut s, p, 0.05)[0]))
    };
    let (notes, hz) = pitch_after(&p);
    assert!(notes.iter().all(|n| (n - 62.4).abs() < 0.2), "{notes:?}");
    assert!(cents(hz, note_hz(62.7) as f64).abs() < 40.0, "{hz}");
    let (_, hz) = pitch_after(&Patch { steps: true, ..p });
    assert!([62.0, 63.0].iter().any(|n| cents(hz, note_hz(*n) as f64).abs() < 60.0), "{hz}");
    let (notes, _) = pitch_after(&Patch { offset: true, ..p });
    let (lo, hi) = notes.iter().fold((1e9f64, 0f64), |(a, b), n| (a.min(*n), b.max(*n)));
    assert!(hi - lo > 0.4, "{notes:?}");
}

#[test]
fn voices_take_turns_and_stand_apart() {
    let p = plain();
    let mut s = playing(&p, &[60, 60, 64]);
    assert_eq!(keys(&s), [60, 60, 64]);
    s.note_off(60, &p);
    assert_eq!(keys(&s), [64]);
    let mut s = playing(&p, &[48, 50, 52, 53, 55, 57, 59, 60, 62]);
    assert_eq!(keys(&s), [50, 52, 53, 55, 57, 59, 60, 62]);
    s.all_off();
    render(&mut s, &p, 0.5);
    assert!(s.silent());
    // hard to one side a voice is 4.6 dB louder there than in the middle, and silent on the other
    let one = |spread| render(&mut playing(&Patch { spread, ..p }, &[60]), &Patch { spread, ..p }, 0.5).map(|x| rms(&x[4800..]) as f64);
    let ([m, _], [l, r]) = (one(0.0), one(1.0));
    assert!((db(l / m) - 4.6).abs() < 0.2 && r < 1e-6, "{l} {r} {m}");
}

#[test]
fn unison_puts_every_voice_on_the_lowest_key() {
    let p = Patch { unison: true, ..plain() };
    let mut s = playing(&p, &[64, 60, 67]);
    assert_eq!(keys(&s), [60; 8]);
    s.note_off(60, &p);
    assert_eq!(keys(&s), [64; 8]);
    // the button changes the keys that are down, without a new note
    render(&mut s, &plain(), 0.1);
    assert_eq!(keys(&s), [64, 67]);
}

#[test]
fn hold_and_chord() {
    let p = plain();
    let held = Patch { hold: true, ..p };
    let chord = Patch { chord: true, ..p };
    let mut s = playing(&held, &[60, 64]);
    s.note_off(60, &held);
    s.note_off(64, &held);
    assert_eq!(keys(&s), [60, 64]);
    render(&mut s, &p, 0.1);
    assert!(keys(&s).is_empty());
    // the chord that is down when the button goes in is then on every key, one key at a time
    let mut s = playing(&p, &[60, 64, 67, 71]);
    render(&mut s, &chord, 0.1);
    assert_eq!(keys(&s), [60, 64, 67, 71]);
    [60, 64, 67, 71].iter().for_each(|n| s.note_off(*n, &chord));
    assert!(keys(&s).is_empty());
    s.note_on(50, 1.0, &chord);
    assert_eq!(keys(&s), [50, 54, 57, 61]);
    s.note_on(48, 1.0, &chord);
    assert_eq!(keys(&s), [48, 52, 55, 59]);
    s.note_off(48, &chord);
    assert_eq!(keys(&s), [50, 54, 57, 61]);
    s.pedal(true, &chord);
    s.note_off(50, &chord);
    assert_eq!(keys(&s), [50, 54, 57, 61]);
    s.pedal(false, &chord);
    assert!(keys(&s).is_empty());
    // HOLD keeps a chord for the CHORD button too, and for UNISON and back, until it goes out
    let mut s = playing(&held, &[60, 64, 67]);
    [60, 64, 67].iter().for_each(|n| s.note_off(*n, &held));
    for (p, want) in [
        (Patch { chord: true, ..held }, &[60, 64, 67][..]), (held, &[60, 64, 67]), (Patch { unison: true, ..held }, &[60]), (held, &[60, 64, 67]), (p, &[]),
    ] {
        render(&mut s, &p, 0.1);
        let mut now = keys(&s);
        now.dedup();
        assert_eq!(now, want);
    }
    // out again it plays what is pressed; a patch that comes with the button in, before anything was played, too
    s.note_on(50, 1.0, &p);
    assert_eq!(keys(&s), [50]);
    assert_eq!(keys(&playing(&chord, &[50])), [50]);
    // near the top the notes that don't exist are left out
    let mut s = playing(&p, &[0, 100]);
    render(&mut s, &chord, 0.1);
    s.all_off();
    s.note_on(60, 1.0, &chord);
    assert_eq!(keys(&s), [60]);
}

#[test]
fn moving_spread_does_not_step() {
    let p = Patch { osc_1: false, osc_2: 1.0, cutoff: 0.0, spread: 0.0, ..plain() };
    let jump = |x: &[f32]| x.windows(2).fold(0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let mut s = playing(&p, &[36]);
    render(&mut s, &p, 0.5);
    let mut x = render(&mut s, &p, 0.2)[0].clone();
    let steady = jump(&x);
    for spread in [1.0, 0.0, 1.0] { x.extend(&render(&mut s, &Patch { spread, ..p }, 0.0503)[0]) }
    // the louder side is 1.7 times as steep by itself
    assert!(jump(&x) < 2.5 * steady, "{} against {steady}", jump(&x));
}

#[test]
fn velocity_only_does_what_its_buttons_say() {
    let soft = |p: &Patch| {
        let mut s = Poly::new(SR);
        s.note_on(48, 0.3, p);
        rms(&render(&mut s, p, 0.5)[0][4800..]) / rms(&play(p, 48, 0.5)[4800..])
    };
    assert!((soft(&plain()) - 1.0).abs() < 1e-3);
    assert!(soft(&Patch { vel_amp: true, ..plain() }) < 0.3);
    assert!(soft(&Patch { vel_filter: true, cutoff: 0.0, env_amt: 0.6, ..plain() }) < 0.9);
}

#[test]
fn eight_loud_voices_stay_finite_whatever_is_set() {
    for (i, (resonance, four_pole)) in [(1.0, false), (1.0, true), (0.0, false), (0.5, true)].into_iter().enumerate() {
        let p = Patch {
            resonance, four_pole, osc_2: 1.0, noise: true, sync: i % 2 == 0, f_env: true, env_amt: 1.0, fm_depth: 1.0, fm_osc: [true; 2], fm_filter: true,
            lfo_rate: 1.0, lfo_shape: Shape::Random, pwm_depth: 1.0, pwm_osc: [true; 2], freq: [48.0, 60.0], transpose: 1.0, wave: [Wave::Pulse; 2],
            variation: 1.0, auto: false, spread: 1.0, ..plain()
        };
        let mut s = playing(&p, &[0, 36, 48, 60, 72, 84, 96, 127]);
        s.bend(1.0);
        let x = render(&mut s, &p, 0.5);
        let top = x.iter().flatten().fold(0f32, |a, v| a.max(v.abs()));
        assert!(top.is_finite() && top < 30.0, "{top}");
    }
}
