use super::*;
use std::f64::consts::TAU;

const SR: f32 = 48000.0;

fn env(a: f32, d: f32, s: f32, r: f32) -> Adsr {
    Adsr { attack_s: a, decay_s: d, sustain: s, release_s: r }
}
/// Oscillator 1's saw through an open two-pole filter, every voice the same and in the middle.
fn plain() -> Patch {
    Patch {
        volume: 1.0, spread: 0.0, auto: true, hold: false, chord: false, tune: Cents(0.0), variation: 0.0, porta: 0.0, unison: false,
        detune: Cents(0.0), lfo_rate: 0.7, lfo_shape: Shape::Sine, fm_depth: 0.0, fm_osc: [false; 2], fm_filter: false, pwm_depth: 0.0,
        pwm_osc: [false; 2], freq: [0.0, 0.0], wave: [Wave::Saw; 2], width: 0.0, sync: false, f_env: false, cutoff: 1.0, resonance: 0.0,
        env_amt: 0.0, osc_1: true, osc_2: 0.0, noise: false, four_pole: false, track: true, vcf: env(0.001, 0.3, 1.0, 0.05),
        vca: env(0.001, 0.3, 1.0, 0.05), steps: false, offset: false, vel_filter: false, vel_amp: false, lever_rate: 0.7,
        lever_shape: LeverShape::Sine, lever_depth: 0.0, lever_osc: [true; 2], bend_osc_2: false, narrow: false, transpose: 0.0,
    }
}
/// One patch on all eight voices, or two as they are.
impl From<&Patch> for Both {
    fn from(p: &Patch) -> Self {
        Both { halves: [*p; 2], play: Play::One(LOWER), balance: 0.0, shift: [0.0; 2], levers: [true; 2] }
    }
}
impl From<&Both> for Both {
    fn from(p: &Both) -> Self { *p }
}
fn both(p: impl Into<Both>) -> Both {
    p.into()
}
fn render(s: &mut Poly, p: impl Into<Both>, secs: f32) -> [Vec<f32>; 2] {
    let p = &p.into();
    let n = (s.sr * secs) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    l.chunks_mut(32).zip(r.chunks_mut(32)).for_each(|(l, r)| s.render(p, l, r));
    [l, r]
}
fn play<P>(p: &P, note: u8, secs: f32) -> Vec<f32>
where
    for<'a> &'a P: Into<Both>,
{
    let mut s = Poly::new(SR);
    s.note_on(note, 1.0, &both(p));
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
fn playing<P>(p: &P, notes: &[u8]) -> Poly
where
    for<'a> &'a P: Into<Both>,
{
    let mut s = Poly::new(SR);
    notes.iter().for_each(|n| s.note_on(*n, 1.0, &both(p)));
    s
}
/// Rising zero crossings a second, over the middle of a held note: its pitch, if the wave is simple.
fn crossings(x: &[f32]) -> f64 {
    let up: Vec<f64> = (1..x.len()).filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0).map(|i| i as f64 - (x[i] / (x[i] - x[i - 1])) as f64).collect();
    (up.len() - 1) as f64 * SR as f64 / (up[up.len() - 1] - up[0])
}

/// The amplifier may end a note while the filter's envelope is still on its way down. The next one must not start from there.
/// The filter lets the key's pitch through when it is shut, so this listens to what is far above.
#[test]
fn a_note_starts_with_its_filter_shut() {
    let p = Patch { unison: true, four_pole: true, cutoff: 0.0, env_amt: 1.0, vcf: env(1.0, 1.0, 1.0, 5.0), vca: env(0.001, 0.3, 1.0, 0.01), ..plain() };
    let high = |x: &[f32]| rms(&x.windows(3).map(|w| w[2] - 2.0 * w[1] + w[0]).collect::<Vec<_>>());
    let mut s = Poly::new(SR);
    // the knobs glide to where they are set
    render(&mut s, &p, 0.3);
    let mut start = || {
        s.note_on(60, 1.0, &both(&p));
        let first = high(&render(&mut s, &p, 0.1)[0][2400..]);
        let open = high(&render(&mut s, &p, 1.5)[0][60_000..]);
        s.note_off(60, &both(&p));
        render(&mut s, &p, 0.3);
        (first, open)
    };
    let [(first, open), (again, _)] = [start(), start()];
    assert!(open > 10.0 * first, "{first} {open}");
    assert!(again < 1.5 * first, "{first} {again}");
}

#[test]
fn it_plays_in_tune_on_both_oscillators() {
    let second = Patch { osc_1: false, osc_2: 1.0, ..plain() };
    for (p, note, want) in [
        (plain(), 69, 440.0), (Patch { freq: [24.0, 0.0], ..plain() }, 45, 440.0), (Patch { transpose: -1.0, ..plain() }, 69, 220.0),
        (Patch { freq: [0.0, 7.0], ..second }, 62, 440.0), (Patch { transpose: 1.0, tune: Cents(50.0), ..second }, 57, 452.893),
        (Patch { detune: Cents(-30.0), ..second }, 69, 432.442),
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
            s.note_on(69, 1.0, &both(&p));
            let [x, _] = render(&mut s, &p, 0.8);
            off.push(cents(peak_hz(&x[9600..], 440.0, 40), 440.0));
            s.note_off(69, &both(&p));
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
            for mode in [SPLIT, Play::Double] {
                let b = worst_alias(&play(&Both { halves: [p; 2], play: mode, ..both(&p) }, note, 0.6)[4800..24000], note_hz(note as f32) as f64);
                println!("{wave:?} {note} {mode:?}: {b:.1} dB");
                assert!(b < -58.0, "{wave:?} {note} {mode:?}: {b}");
            }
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
        s.note_off(57, &both(p));
        s.note_on(69, 1.0, &both(p));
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
    s.note_off(60, &both(&p));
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
    s.note_off(60, &both(&p));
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
    s.note_off(60, &both(&held));
    s.note_off(64, &both(&held));
    assert_eq!(keys(&s), [60, 64]);
    render(&mut s, &p, 0.1);
    assert!(keys(&s).is_empty());
    // the chord that is down when the button goes in is then on every key, one key at a time
    let mut s = playing(&p, &[60, 64, 67, 71]);
    render(&mut s, &chord, 0.1);
    assert_eq!(keys(&s), [60, 64, 67, 71]);
    [60, 64, 67, 71].iter().for_each(|n| s.note_off(*n, &both(&chord)));
    assert!(keys(&s).is_empty());
    s.note_on(50, 1.0, &both(&chord));
    assert_eq!(keys(&s), [50, 54, 57, 61]);
    s.note_on(48, 1.0, &both(&chord));
    assert_eq!(keys(&s), [48, 52, 55, 59]);
    s.note_off(48, &both(&chord));
    assert_eq!(keys(&s), [50, 54, 57, 61]);
    s.pedal(true, &both(&chord));
    s.note_off(50, &both(&chord));
    assert_eq!(keys(&s), [50, 54, 57, 61]);
    s.pedal(false, &both(&chord));
    assert!(keys(&s).is_empty());
    // HOLD keeps a chord for the CHORD button too, and for UNISON and back, until it goes out
    let mut s = playing(&held, &[60, 64, 67]);
    [60, 64, 67].iter().for_each(|n| s.note_off(*n, &both(&held)));
    for (p, want) in [
        (Patch { chord: true, ..held }, &[60, 64, 67][..]), (held, &[60, 64, 67]), (Patch { unison: true, ..held }, &[60]), (held, &[60, 64, 67]), (p, &[]),
    ] {
        render(&mut s, &p, 0.1);
        let mut now = keys(&s);
        now.dedup();
        assert_eq!(now, want);
    }
    // out again it plays what is pressed; a patch that comes with the button in, before anything was played, too
    s.note_on(50, 1.0, &both(&p));
    assert_eq!(keys(&s), [50]);
    assert_eq!(keys(&playing(&chord, &[50])), [50]);
    // near the top the notes that don't exist are left out
    let mut s = playing(&p, &[0, 100]);
    render(&mut s, &chord, 0.1);
    s.all_off();
    s.note_on(60, 1.0, &both(&chord));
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
        s.note_on(48, 0.3, &both(p));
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

const SPLIT: Play = Play::Split(60);
/// Oscillator 1's saw below, oscillator 2's above.
fn two(play: Play) -> Both {
    Both { halves: [plain(), Patch { osc_1: false, osc_2: 1.0, ..plain() }], play, ..both(&plain()) }
}
/// The keys a half's voices are down on.
fn of(s: &Poly, half: usize) -> Vec<u8> {
    let mut k: Vec<u8> = s.voices.iter().filter(|v| v.gate && v.half == half).map(|v| v.key).collect();
    k.sort();
    k
}
fn halves(s: &Poly) -> [Vec<u8>; 2] {
    [of(s, 0), of(s, 1)]
}

#[test]
fn a_split_gives_each_half_four_voices_of_its_own() {
    let p = two(SPLIT);
    let mut s = playing(&p, &[40, 45, 59, 60, 64]);
    assert_eq!(halves(&s), [vec![40, 45, 59], vec![60, 64]]);
    // the first four voices are the lower half's
    assert!(s.voices.iter().enumerate().all(|(i, v)| !v.gate || v.half == i / 4));
    // a fifth key takes the oldest note of its own half and none of the other's
    [47, 50].iter().for_each(|n| s.note_on(*n, 1.0, &p));
    assert_eq!(halves(&s), [vec![45, 47, 50, 59], vec![60, 64]]);
    [67, 71, 72, 74].iter().for_each(|n| s.note_on(*n, 1.0, &p));
    assert_eq!(halves(&s), [vec![45, 47, 50, 59], vec![67, 71, 72, 74]]);
    s.note_off(59, &p);
    s.note_off(72, &p);
    assert_eq!(halves(&s), [vec![45, 47, 50], vec![67, 71, 74]]);
}

#[test]
fn double_plays_both_patches_on_four_keys() {
    let p = two(Play::Double);
    let mut s = playing(&p, &[40, 60, 64, 67]);
    assert_eq!(halves(&s), [vec![40, 60, 64, 67], vec![40, 60, 64, 67]]);
    s.note_on(72, 1.0, &p);
    assert_eq!(halves(&s), [vec![60, 64, 67, 72], vec![60, 64, 67, 72]]);
    s.note_off(60, &p);
    assert_eq!(halves(&s), [vec![64, 67, 72], vec![64, 67, 72]]);
}

#[test]
fn each_half_has_its_patch_its_side_and_its_transposition() {
    let hear = |p: &Both, note| render(&mut playing(p, &[note]), p, 1.2).map(|x| x[9600..].to_vec());
    let mut p = two(SPLIT);
    p.halves.iter_mut().for_each(|h| h.spread = 1.0);
    p.shift = [12.0, -12.0];
    // what is right of the split is on the right, and the other way round
    let [l, r] = hear(&p, 57);
    assert!(rms(&r) < 1e-6 && cents(peak_hz(&l, 440.0, 40), 440.0).abs() < 1.6);
    let [l, r] = hear(&p, 69);
    assert!(rms(&l) < 1e-6 && cents(peak_hz(&r, 220.0, 40), 220.0).abs() < 1.6);
    p.play = Play::Double;
    let [l, r] = hear(&p, 69);
    assert!(cents(peak_hz(&l, 880.0, 40), 880.0).abs() < 1.6 && cents(peak_hz(&r, 220.0, 40), 220.0).abs() < 1.6);
    // alone, a patch is neither moved nor on one side for good, whatever is set for two
    p.play = Play::One(1);
    let [l, _] = hear(&p, 69);
    assert!(cents(peak_hz(&l, 440.0, 40), 440.0).abs() < 1.6);
}

#[test]
fn balance_turns_one_half_up_and_the_other_down() {
    let at = |balance: f32, note| rms(&play(&Both { balance, ..two(SPLIT) }, note, 0.6)[9600..]) as f64;
    for (b, note, want) in [(1.0, 48, -8.4), (1.0, 72, 4.2), (-1.0, 48, 4.2), (-1.0, 72, -8.4)] {
        let got = db(at(b, note) / at(0.0, note));
        assert!((got - want).abs() < 0.3, "{b} {note}: {got}");
    }
    let alone = |balance| play(&Both { balance, ..two(Play::One(0)) }, 48, 0.3);
    assert_eq!(alone(1.0), alone(0.0));
}

#[test]
fn a_held_note_goes_over_when_the_split_point_passes_it() {
    let mut p = two(SPLIT);
    p.halves.iter_mut().for_each(|h| h.vca = env(0.005, 0.01, 0.3, 0.05));
    let at = |split| Both { play: Play::Split(split), ..p };
    let mut s = playing(&p, &[48, 55, 62, 70]);
    render(&mut s, &p, 0.1);
    render(&mut s, &at(65), 0.005);
    assert_eq!(halves(&s), [vec![48, 55, 62], vec![70]]);
    // it starts again there; the others go on
    for v in s.voices.iter().filter(|v| v.gate) { assert_eq!(v.vca.stage().0 > 0.5, v.key == 62, "{}", v.key) }
    s.note_off(62, &at(65));
    assert_eq!(halves(&s), [vec![48, 55], vec![70]]);
    // what the pedal holds goes over too, and is let go with it
    s.pedal(true, &at(65));
    s.note_off(55, &at(65));
    render(&mut s, &at(50), 0.05);
    assert_eq!(halves(&s), [vec![48], vec![55, 70]]);
    s.pedal(false, &at(50));
    assert_eq!(halves(&s), [vec![48], vec![70]]);
    s.note_off(48, &at(50));
    s.note_off(70, &at(50));
    assert!(keys(&s).is_empty());
}

#[test]
fn held_notes_play_on_when_the_mode_changes_and_none_is_left_behind() {
    let p = two(Play::One(0));
    let mode = |play| Both { play, ..p };
    let mut s = playing(&p, &[48, 52, 55, 60, 64, 67]);
    for (play, want) in [
        (SPLIT, [vec![48, 52, 55], vec![60, 64, 67]]),
        // six keys and four voices for each: the highest are the last to come
        (Play::Double, [vec![55, 60, 64, 67], vec![55, 60, 64, 67]]), (Play::One(1), [vec![], vec![48, 52, 55, 60, 64, 67]]),
        (SPLIT, [vec![48, 52, 55], vec![60, 64, 67]]), (Play::One(0), [vec![48, 52, 55, 60, 64, 67], vec![]]),
    ] {
        render(&mut s, &mode(play), 0.05);
        assert_eq!(halves(&s), want, "{play:?}");
    }
    render(&mut s, &mode(SPLIT), 0.05);
    [48, 52, 55, 60, 64, 67].iter().for_each(|n| s.note_off(*n, &mode(SPLIT)));
    render(&mut s, &mode(SPLIT), 0.5);
    assert!(s.silent());
}

#[test]
fn a_tail_keeps_its_patch_when_the_mode_changes() {
    let mut p = two(SPLIT);
    p.halves[1].vca.release_s = 1.0;
    let mut s = playing(&p, &[69]);
    render(&mut s, &p, 0.2);
    s.note_off(69, &p);
    let after = Both { play: Play::One(0), ..p };
    let x = render(&mut s, &after, 0.3);
    assert!(level(&x[0][2400..], 440.0) > 0.01 && s.voices.iter().any(|v| v.half == 1 && v.vca.active()));
}

#[test]
fn unison_and_portamento_are_each_halfs_own() {
    let mut p = two(SPLIT);
    p.halves[0].unison = true;
    let mut s = playing(&p, &[50, 45, 64, 67]);
    assert_eq!(halves(&s), [vec![45; 4], vec![64, 67]]);
    p.halves[0].unison = false;
    p.halves[1].unison = true;
    render(&mut s, &p, 0.05);
    assert_eq!(halves(&s), [vec![45, 50], vec![64; 4]]);
}

#[test]
fn chord_and_hold_over_two_halves() {
    let p = two(SPLIT);
    let with = |play, chord, hold| {
        let mut q = Both { play, ..p };
        q.halves.iter_mut().for_each(|h| (h.chord, h.hold) = (chord, hold));
        q
    };
    // each note stays in the half it came from, and the lowest key moves them all
    let chord = with(SPLIT, true, false);
    let mut s = playing(&p, &[48, 55, 64, 67]);
    render(&mut s, &chord, 0.05);
    [48, 55, 64, 67].iter().for_each(|n| s.note_off(*n, &chord));
    assert!(keys(&s).is_empty());
    s.note_on(50, 1.0, &chord);
    assert_eq!(halves(&s), [vec![50, 57], vec![66, 69]]);
    s.note_on(72, 1.0, &chord);
    assert_eq!(halves(&s), [vec![50, 57], vec![66, 69]]);
    s.note_off(50, &chord);
    assert_eq!(halves(&s), [vec![72, 79], vec![88, 91]]);
    // in double both play all of it
    render(&mut s, &with(Play::Double, true, false), 0.05);
    assert_eq!(halves(&s), [vec![72, 79, 88, 91], vec![72, 79, 88, 91]]);
    s.note_off(72, &with(Play::Double, true, false));
    assert!(keys(&s).is_empty());
    // HOLD sustains both halves; the pedal does too
    let hold = with(SPLIT, false, true);
    let mut s = playing(&hold, &[48, 64]);
    [48, 64].iter().for_each(|n| s.note_off(*n, &hold));
    assert_eq!(halves(&s), [vec![48], vec![64]]);
    render(&mut s, &p, 0.05);
    assert!(keys(&s).is_empty());
}

#[test]
fn the_levers_act_on_the_halves_that_are_lit() {
    let f = |levers, play, note| {
        let p = Both { levers, ..two(play) };
        let mut s = playing(&p, &[note]);
        s.bend(1.0);
        cents(crossings(&render(&mut s, &p, 0.6)[0][9600..]), note_hz(note as f32) as f64).abs()
    };
    assert!(f([true, false], SPLIT, 48) > 1190.0 && f([true, false], SPLIT, 72) < 3.0);
    assert!(f([false, true], SPLIT, 48) < 3.0 && f([false, true], SPLIT, 72) > 1190.0);
    assert!(f([false, false], Play::One(0), 48) > 1190.0, "one patch always bends");
}

#[test]
fn each_half_has_an_lfo_of_its_own() {
    let mut p = two(SPLIT);
    p.halves.iter_mut().zip([0.3, 0.8]).for_each(|(h, rate)| (h.lfo_rate, h.fm_depth, h.fm_osc) = (rate, 0.3, [true; 2]));
    let turns = |note| {
        let x = play(&p, note, 3.0);
        let f: Vec<f64> = x[4800..].chunks(960).map(|c| if c.len() == 960 { crossings(c) } else { 0.0 }).filter(|f| *f > 0.0).collect();
        let mid = note_hz(note as f32) as f64;
        f.windows(2).filter(|w| (w[0] < mid) != (w[1] < mid)).count()
    };
    let (slow, fast) = (turns(57), turns(81));
    assert!(fast > 2 * slow.max(1), "{slow} {fast}");
}

#[test]
fn a_tail_keeps_its_pitch_and_level_when_the_mode_changes() {
    let mut p = two(SPLIT);
    (p.shift, p.balance, p.levers) = ([-12.0, 0.0], -1.0, [false, true]);
    p.halves[0].vca.release_s = 4.0;
    let tail = |after: Play| {
        let mut s = playing(&p, &[69]);
        s.all_off();
        render(&mut s, &p, 1.0);
        s.note_on(57, 1.0, &p);
        s.bend(1.0);
        render(&mut s, &p, 0.2);
        s.note_off(57, &p);
        render(&mut s, &Both { play: after, ..p }, 0.3)[0].clone()
    };
    assert_eq!(tail(SPLIT), tail(Play::One(1)));
}

#[test]
fn moving_the_split_point_wakes_nothing_and_keeps_each_touch() {
    let hold = |split| {
        let mut p = two(Play::Split(split));
        p.halves.iter_mut().for_each(|h| (h.hold, h.vel_amp) = (true, true));
        p
    };
    // four notes that lost their voices to others stay lost
    let mut s = Poly::new(SR);
    for n in [55, 56, 57, 58, 40, 41, 42, 43] {
        s.note_on(n, 1.0, &hold(60));
        s.note_off(n, &hold(60));
    }
    render(&mut s, &hold(50), 0.05);
    assert_eq!(halves(&s), [vec![40, 41, 42, 43], vec![]]);
    // a soft note stays soft on the other side
    let mut s = Poly::new(SR);
    s.note_on(62, 0.1, &hold(60));
    s.note_on(40, 1.0, &hold(60));
    render(&mut s, &hold(65), 0.05);
    assert!(s.voices.iter().any(|v| v.gate && v.key == 62 && v.half == 0 && v.velocity == 0.1));
    // unison is on the lowest of what comes over
    let mut p = hold(65);
    p.halves[1].unison = true;
    let mut s = Poly::new(SR);
    for n in [62, 64] {
        s.note_on(n, 1.0, &p);
        s.note_off(n, &p);
    }
    p.play = Play::Split(60);
    render(&mut s, &p, 0.05);
    assert_eq!(of(&s, 1), [62; 4]);
    // and not on one that a later key had taken the place of
    p.play = Play::Split(50);
    let mut s = Poly::new(SR);
    for n in [55, 62] {
        s.note_on(n, 1.0, &p);
        s.note_off(n, &p);
    }
    p.play = Play::Split(60);
    render(&mut s, &p, 0.05);
    assert_eq!(halves(&s), [vec![], vec![62; 4]]);
}

#[test]
fn a_chord_goes_on_when_the_split_point_moves_past_none_of_it() {
    let mut p = two(SPLIT);
    p.halves.iter_mut().for_each(|h| h.vca = env(0.005, 0.01, 0.3, 0.05));
    let mut s = playing(&p, &[48, 55, 64, 67]);
    p.halves.iter_mut().for_each(|h| h.chord = true);
    render(&mut s, &p, 0.1);
    for (split, moved, want) in [(61, None, [vec![48, 55], vec![64, 67]]), (65, Some(64), [vec![48, 55, 64], vec![67]])] {
        p.play = Play::Split(split);
        render(&mut s, &p, 0.005);
        assert_eq!(halves(&s), want);
        for v in s.voices.iter().filter(|v| v.gate) { assert_eq!(v.vca.stage().0 > 0.5, moved == Some(v.key), "{}", v.key) }
    }
}
