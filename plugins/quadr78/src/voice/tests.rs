use super::*;
use std::f64::consts::TAU;

const SR: f32 = 48000.0;

fn env(a: f32, d: f32, s: f32, r: f32) -> Adsr {
    Adsr { attack_s: a, decay_s: d, sustain: s, release_s: r }
}
/// The saw through an open filter, everything else off.
fn plain() -> Patch {
    Patch {
        volume: 1.0, ext_step: 0.25, trig_rate: 0.5, arp_ext: false, sh_ext: false, sh_depth: 0.0, lfo_delay: 0.0, lfo_bend: 0.0,
        lfo_wide: false, lfo_shape: LfoShape::Sine, lfo_rate: 0.61, range: 0.0, sub: false, vco_lfo: 0.0, pw_mod: false, pw: 1,
        wave: Wave::Saw, noise: false, hpf: 0.0, cutoff: 1.0, resonance: 0.0, follow: 0.1, vcf_lfo: 0.0, env_amt: 0.0, invert: false,
        vcf: env(0.001, 0.3, 1.0, 0.05), vca: env(0.001, 0.3, 1.0, 0.05), level: 0.5, bend_sens: 1.0, lfo_mod: 1.0,
        bend_vco: Lever::Bend, bend_vcf: Lever::Off, bend_vca: Lever::Off, porta: 1.0, porta_on: false, down: false, tune: Cents(0.0),
        ensemble: false, mode: Mode::Keys(Assign::Rotate), hold: false,
    }
}
/// Nothing but the filter ringing at its cutoff.
fn ringing() -> Patch {
    Patch { wave: Wave::Off, resonance: 1.0, follow: 0.0, cutoff: 0.5, ..plain() }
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
fn voices(s: &Poly) -> Vec<u8> {
    s.voices.iter().filter(|v| v.gate).map(|v| v.key).collect()
}

/// The amplifier may end a note while the filter's envelope is still on its way down. The next one must not start from there.
#[test]
fn a_note_starts_with_its_filter_shut() {
    let p = Patch { mode: Mode::Keys(Assign::First), cutoff: 0.1, env_amt: 1.0, vcf: env(1.0, 1.0, 1.0, 5.0), vca: env(0.001, 0.3, 1.0, 0.01), ..plain() };
    let mut s = Poly::new(SR);
    // the knobs glide to where they are set
    render(&mut s, &p, 0.3);
    let mut start = || {
        s.note_on(60, 1.0, &p);
        let first = rms(&render(&mut s, &p, 0.1)[0][2400..]);
        let open = rms(&render(&mut s, &p, 1.5)[0][60_000..]);
        s.note_off(60, &p);
        render(&mut s, &p, 0.3);
        (first, open)
    };
    let [(first, open), (again, _)] = [start(), start()];
    assert!(open > 10.0 * first, "{first} {open}");
    assert!(again < 1.5 * first, "{first} {again}");
}

#[test]
fn it_plays_in_tune_in_every_range_with_the_voices_a_little_apart() {
    for (note, range, want) in [(69, 0.0, 440.0), (69, 1.0, 880.0), (48, -1.0, 65.406), (96, 1.0, 4186.0)] {
        let f = peak_hz(&play(&Patch { range, ..plain() }, note, 1.2)[9600..], want, 40);
        assert!((cents(f, want) - SPREAD[0] as f64).abs() < 1.6, "{note}: {f}");
    }
    let f = peak_hz(&play(&Patch { down: true, tune: Cents(50.0), ..plain() }, 69, 1.2)[9600..], 220.0, 80);
    assert!((cents(f, 220.0) - 50.0 - SPREAD[0] as f64).abs() < 1.6, "{f}");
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
    for wave in [Wave::Saw, Wave::Square, Wave::Pulse] {
        for note in [84, 91, 96] {
            let p = Patch { wave, pw: 4, ..plain() };
            let f0 = note_hz(note as f32 + 0.01 * SPREAD[0]) as f64;
            let a = worst_alias(&play(&p, note, 0.6)[4800..24000], f0);
            println!("{wave:?} {note}: {a:.1} dB");
            assert!(a < -60.0, "{wave:?} {note}: {a}");
        }
    }
}

/// The share of a cycle the pulse is high.
fn width(p: &Patch) -> f32 {
    let x = play(p, 48, 0.5);
    let x = &x[4800..];
    let (lo, hi) = x.iter().fold((0f32, 0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    x.iter().filter(|v| **v > 0.5 * (lo + hi)).count() as f32 / x.len() as f32
}

#[test]
fn pulse_widths_are_the_four_on_the_switch_and_the_square_has_its_own() {
    let p = Patch { wave: Wave::Pulse, hpf: -1.0, ..plain() };
    for (pw, want) in [(1, 0.5), (2, 0.4), (3, 0.2), (4, 0.1)] {
        let got = width(&Patch { pw, ..p });
        assert!((got - want).abs() < 0.015, "{pw}: {got}");
    }
    assert!((width(&Patch { wave: Wave::Square, pw: 4, ..p }) - 0.5).abs() < 0.01);
}

#[test]
fn the_filter_is_tuned_as_the_service_notes_adjust_it() {
    let ring = |p: &Patch, note: u8, around: f64| peak_hz(&play(p, note, 1.0)[24000..], around, 200);
    let p = ringing();
    // 880 Hz with the slider in the middle and no follow, whatever the key
    for note in [48, 72] { let f = ring(&p, note, 880.0); assert!(cents(f, 880.0).abs() < 10.0, "{f}") }
    // at follow 3 it plays in tune
    let q = Patch { follow: 1.0, ..p };
    let (a, b) = (ring(&q, 48, 880.0), ring(&q, 72, 3520.0));
    assert!((cents(b, a) - 2400.0).abs() < 25.0, "{a} {b}");
    // cutoff 0, envelope 5, sustain 10: 500 Hz
    let q = Patch { cutoff: 0.0, env_amt: 0.5, ..p };
    let f = ring(&q, 60, 500.0);
    assert!(cents(f, 500.0).abs() < 60.0, "{f}");
    let f = ring(&Patch { cutoff: 0.8, env_amt: 0.2, invert: true, ..p }, 60, cutoff_hz(0.8) as f64 * 2f64.powf(-1.8));
    assert!(cents(f, cutoff_hz(0.8) as f64 * 2f64.powf(-1.8)).abs() < 40.0, "{f}");
}

#[test]
fn it_rings_on_its_own_only_from_three_quarters_up() {
    let loud = |r: f32| rms(&play(&Patch { resonance: r, ..ringing() }, 60, 1.0)[24000..]);
    assert!(loud(0.70) < 0.002 && loud(0.80) > 0.02, "{} {}", loud(0.70), loud(0.80));
}

#[test]
fn the_filters_fall_at_24_and_6_db_an_octave() {
    let p = Patch { cutoff: 0.35, follow: 0.0, ..plain() };
    // harmonics of A 55 well above 290 Hz; the saw itself falls 6 dB an octave
    let x = play(&Patch { range: -1.0, ..p }, 57, 1.5);
    let f0 = note_hz(45.0 + 0.01 * SPREAD[0]) as f64;
    let fall = db(level(&x[9600..], 32.0 * f0) / level(&x[9600..], 64.0 * f0)) - 6.0;
    assert!((fall - 24.0).abs() < 2.0, "{fall}");
    let high = |v: f32| level(&play(&Patch { hpf: v, ..plain() }, 60, 0.6)[4800..], note_hz(60.0) as f64);
    // 40 Hz to 5 kHz: middle C is untouched at one end, and 25.6 dB down at the other
    assert!(db(high(0.0) / high(-3.0)).abs() < 0.3);
    let down = db(high(1.0) / high(0.0));
    assert!((down + 25.6).abs() < 0.5, "{down}");
}

#[test]
fn slider_laws_reach_the_published_ends() {
    let near = |a: f32, b: f32| assert!((a / b - 1.0).abs() < 0.02, "{a} for {b}");
    for (got, want) in [
        (trigger_hz(0.0), 1.0), (trigger_hz(1.0), 25.0), (lfo_hz(3.047 / 5.0), 5.0), (lfo_hz(1.0), 80.0), (delay_s(1.0), 10.0),
        (hpf_hz(0.0), 40.0), (hpf_hz(1.0), 5000.0), (cutoff_hz(0.5), 880.0), (attack_s(0.0), 0.0006), (attack_s(1.0), 3.0),
        (fall_s(0.0), 0.014), (glide_s(1.0), 1.0),
        // at 10 a decay is a tenth of the way from its end after 4 s
        (fall_s(1.0) / 2.0, 4.0),
    ] { near(got, want) }
    assert!(vco_lfo(0.0) == 0.0 && vcf_lfo(0.0) == 0.0);
    println!("LFO at 10: {} st, {} octaves", vco_lfo(1.0), vcf_lfo(1.0) / 12.0);
}

/// Pitch every 10 ms from the filter's ringing or a clean wave, by counting upward crossings between their exact places.
fn pitch(x: &[f32]) -> Vec<f32> {
    x.chunks_exact(960).map(|c| {
        let at: Vec<f32> = c.windows(2).enumerate().filter(|(_, w)| w[0] < 0.0 && w[1] >= 0.0).map(|(i, w)| i as f32 - w[0] / (w[1] - w[0])).collect();
        (at.len() - 1) as f32 * SR / (at[at.len() - 1] - at[0])
    }).collect()
}
fn spread(f: &[f32]) -> f32 {
    let (lo, hi) = f.iter().fold((f32::MAX, 0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    12.0 * (hi / lo).log2()
}
/// A pitched patch that is near a sine, to count.
fn round() -> Patch {
    Patch { wave: Wave::Square, cutoff: 0.5, ..plain() }
}

#[test]
fn the_lfo_shakes_the_pitch_after_its_delay_and_the_wheel_does_without() {
    let p = Patch { vco_lfo: 0.5, lfo_delay: 0.4, ..round() };
    let mut s = Poly::new(SR);
    s.note_on(72, 1.0, &p);
    let [x, _] = render(&mut s, &p, 5.0);
    let f = pitch(&x[2400..]);
    let (early, late) = (spread(&f[..20]), spread(&f[200..]));
    let want = 2.0 * vco_lfo(0.5);
    assert!(early < 0.05 && (late / want - 1.0).abs() < 0.1, "{early} then {late}, not {want}");
    // held keys: a new one does not start the delay again; after all are up it does
    s.note_on(76, 1.0, &p);
    assert!(s.phrase_s > 4.0);
    (s.note_off(72, &p), s.note_off(76, &p));
    s.note_on(72, 1.0, &p);
    assert_eq!(s.phrase_s, 0.0);
    // the wheel, with no block on the LFO; then the lever, with only the filter on it
    let q = Patch { lfo_mod: 0.5, bend_vco: Lever::Off, ..round() };
    let mut s = Poly::new(SR);
    s.wheel(1.0);
    s.note_on(72, 1.0, &q);
    let [x, _] = render(&mut s, &q, 1.5);
    assert!((spread(&pitch(&x[2400..])) / want - 1.0).abs() < 0.1);
    let q = Patch { bend_vcf: Lever::Lfo, lfo_mod: 1.0, ..q };
    let mut s = Poly::new(SR);
    s.bend(-1.0);
    s.note_on(72, 1.0, &q);
    let [x, _] = render(&mut s, &q, 1.5);
    // the moving filter shifts a wave's crossings a little; the oscillator itself stays
    let f = pitch(&x[2400..]);
    assert!(cents((f.iter().sum::<f32>() / f.len() as f32) as f64, note_hz(72.0) as f64).abs() < 6.0 && spread(&f) < 1.0, "{}", spread(&f));
    let loud: Vec<f32> = x[4800..].chunks(1200).map(rms).collect();
    assert!(loud.iter().fold(0f32, |a, b| a.max(*b)) > 1.1 * loud.iter().fold(1f32, |a, b| a.min(*b)), "the filter moves");
}

#[test]
fn the_bender_reaches_what_the_manual_says() {
    let run = |p: &Patch, bend: f32| {
        let mut s = Poly::new(SR);
        s.bend(bend);
        s.note_on(60, 1.0, p);
        render(&mut s, p, 0.6)[0][9600..].to_vec()
    };
    let c = note_hz(60.0 + 0.01 * SPREAD[0]) as f64;
    for (b, sens, want) in [(1.0, 1.0, 12.0), (-1.0, 1.0, -12.0), (1.0, 2.0 / 12.0, 2.0)] {
        let f = peak_hz(&run(&Patch { bend_sens: sens, ..plain() }, b), c * 2f64.powf(want / 12.0), 60);
        assert!((cents(f, c) - 100.0 * want).abs() < 4.0, "{b}: {f}");
    }
    let p = Patch { bend_vco: Lever::Off, bend_vcf: Lever::Bend, ..ringing() };
    let f = peak_hz(&run(&p, 1.0), 3520.0, 200);
    assert!(cents(f, 3520.0).abs() < 30.0, "{f}");
    let p = Patch { bend_vco: Lever::Off, bend_vca: Lever::Bend, level: 0.1, ..plain() };
    let up = db((rms(&run(&p, 1.0)) / rms(&run(&p, 0.0))) as f64);
    assert!((up - 12.0).abs() < 0.3, "{up}");
}

#[test]
fn portamento_takes_a_second_an_octave_at_a_steady_rate() {
    let p = Patch { porta_on: true, mode: Mode::Keys(Assign::Lowest), ..plain() };
    let mut s = Poly::new(SR);
    s.voices.iter_mut().for_each(|v| v.note = 72.0);
    s.note_on(60, 1.0, &p);
    let mut at = Vec::new();
    for _ in 0..4 {
        render(&mut s, &p, 0.25);
        at.push(s.voices.iter().map(|v| v.note).collect::<Vec<_>>());
    }
    for (got, want) in at.iter().zip([69.0, 66.0, 63.0, 60.0]) { assert!(got.iter().all(|n| (n - want).abs() < 0.005), "{got:?}") }
}

/// Which keys the arpeggiator plays, and when each starts, in samples.
fn steps(s: &mut Poly, p: &Patch, secs: f32, from: Option<f64>) -> Vec<(u8, usize)> {
    let mut out: Vec<(u8, usize)> = Vec::new();
    let mut last = None;
    for i in 0..(secs * SR) as usize / 8 {
        s.transport(&Transport { tempo: 120.0, beat: from.map(|b| b + (i * 8) as f64 / 24000.0) });
        s.render(p, &mut [0.0; 8], &mut [0.0; 8]);
        let now = (s.voices.iter().position(|v| v.gate), voices(s));
        if now.1.len() == 1 && Some(&now) != last.as_ref() { out.push((now.1[0], i * 8)) }
        last = Some(now);
    }
    out
}

#[test]
fn the_arpeggiator_runs_on_its_own_rate_or_the_songs_and_goes_round_the_voices() {
    let arp = Patch { mode: Mode::Arp(Climb::Up), trig_rate: 0.5, ..plain() }; // 5 a second
    let mut s = Poly::new(SR);
    for k in [60, 67] { s.note_on(k, 1.0, &arp) }
    let got = steps(&mut s, &arp, 1.9, None);
    assert_eq!(got.iter().map(|x| x.0).collect::<Vec<_>>(), [60, 67, 72, 79, 84, 91, 96, 60, 67, 72]);
    for (k, x) in got.iter().enumerate() { assert!(x.1.abs_diff(k * 9600) <= 24, "{got:?}") }
    // sixteenths of a song at 120 that is already playing: on its grid
    let ext = Patch { arp_ext: true, ..arp };
    let mut s = Poly::new(SR);
    s.transport(&Transport { tempo: 120.0, beat: Some(4.1) });
    s.note_on(48, 1.0, &ext);
    let got = steps(&mut s, &ext, 1.0, Some(4.1));
    for (k, x) in got.iter().enumerate().skip(1) { assert!(x.1.abs_diff(k * 6000 - 2400) <= 8, "{got:?}") }
    assert_eq!(got.iter().map(|x| x.0).collect::<Vec<_>>()[..5], [48, 60, 72, 84, 48]);
    // each step is on another voice, so the one before rings on
    let mut s = Poly::new(SR);
    s.note_on(96, 1.0, &arp);
    let mut seen = Vec::new();
    for _ in 0..5 {
        seen.push(s.voices.iter().position(|v| v.gate).unwrap());
        render(&mut s, &arp, 0.2);
    }
    assert_eq!(seen, [0, 1, 2, 3, 0]);
}

#[test]
fn hold_and_mode_changes_carry_the_notes_over() {
    let keys = plain();
    let arp = Patch { mode: Mode::Arp(Climb::Up), ..plain() };
    let mut s = Poly::new(SR);
    // the arpeggio stops with the last key, unless it is held
    s.note_on(60, 1.0, &arp);
    s.note_off(60, &arp);
    assert!(voices(&s).is_empty());
    let held = Patch { hold: true, ..arp };
    for k in [60, 64] { s.note_on(k, 1.0, &held) }
    for k in [60, 64] { s.note_off(k, &held) }
    render(&mut s, &held, 0.3);
    assert_eq!(voices(&s).len(), 1);
    // to the keys, still held: the chord; and it ends with the hold
    let still = Patch { hold: true, ..keys };
    render(&mut s, &still, 0.1);
    let mut v = voices(&s);
    v.sort();
    assert_eq!(v, [60, 64]);
    render(&mut s, &keys, 0.1);
    assert!(voices(&s).is_empty());
    // back and forth with keys down
    s.pedal(true, &keys);
    for k in [50, 55, 59] { s.note_on(k, 1.0, &keys) }
    s.note_off(55, &keys);
    for p in [arp, Patch { mode: Mode::Keys(Assign::Lowest), ..plain() }] { render(&mut s, &p, 0.05); }
    assert_eq!(voices(&s), [50; 4]);
    s.pedal(false, &keys);
    render(&mut s, &keys, 0.05);
    let mut v = voices(&s);
    v.sort();
    assert_eq!(v, [50, 59], "55 was held only by the pedal");
    (s.note_off(50, &keys), s.note_off(59, &keys));
    assert!(voices(&s).is_empty());
    render(&mut s, &keys, 1.0);
    assert!(s.silent());
}

#[test]
fn unison_is_louder_and_beats_and_single_notes_are_not() {
    let one = play(&plain(), 48, 2.0);
    let all = play(&Patch { mode: Mode::Keys(Assign::Lowest), level: 0.25, ..plain() }, 48, 2.0);
    let wobble = |x: &[f32]| { let r: Vec<f32> = x[9600..].chunks(9600).map(rms).collect(); r.iter().fold(0f32, |a, b| a.max(*b)) / r.iter().fold(9f32, |a, b| a.min(*b)) };
    assert!(wobble(&one) < 1.02 && wobble(&all) > 1.1, "{} {}", wobble(&one), wobble(&all));
}

#[test]
fn sample_and_hold_steps_the_filter_on_its_clock() {
    let p = Patch { sh_depth: 1.0, trig_rate: 0.5, ..ringing() };
    let x = play(&p, 60, 4.0);
    // the ringing's pitch, in the middle of each step of 200 ms, in octaves from 880 Hz
    let at: Vec<f32> = x.chunks_exact(9600).skip(1).map(|c| (pitch(&c[4000..4960])[0] / 880.0).log2()).collect();
    let (lo, hi) = at.iter().fold((0f32, 0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    assert!(lo < -0.4 && hi > 0.4 && lo > -2.05 && hi < 2.05, "{at:?}");
    assert!(at.windows(2).filter(|w| (w[0] - w[1]).abs() > 0.05).count() > 14, "{at:?}");
}

#[test]
fn the_level_overloads_and_the_ensemble_widens() {
    // four voices of a saw with the level up: flat topped, and no louder than its limit
    let p = Patch { level: 1.0, mode: Mode::Keys(Assign::Lowest), ..plain() };
    let top = play(&p, 48, 1.0).iter().fold(0f32, |a, b| a.max(b.abs()));
    assert!(top < 1.25 * OUTPUT && top > 0.8 * OUTPUT, "{top}");
    let p = Patch { ensemble: true, ..plain() };
    let mut s = Poly::new(SR);
    s.note_on(60, 1.0, &p);
    let [l, r] = render(&mut s, &p, 3.0);
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
    let alike = dot(&l, &r) / (dot(&l, &l) * dot(&r, &r)).sqrt();
    assert!(alike < 0.6, "{alike}");
    let mut s = Poly::new(SR);
    s.note_on(60, 1.0, &plain());
    let [l, r] = render(&mut s, &plain(), 0.5);
    assert_eq!(l, r);
}

#[test]
fn extremes_stay_finite() {
    let mut s = Poly::new(44100.0);
    for (i, mode) in [Mode::Arp(Climb::Random), Mode::Keys(Assign::Spread), Mode::Keys(Assign::First)].into_iter().enumerate() {
        let p = Patch {
            wave: Wave::Pulse, sub: true, noise: true, resonance: 1.0, cutoff: 1.0, env_amt: 1.0, vcf_lfo: 1.0, vco_lfo: 1.0, sh_depth: 1.0,
            lfo_rate: 1.0, lfo_bend: 1.0, lfo_wide: true, trig_rate: 1.0, level: 1.0, follow: 1.0, range: 1.0, ensemble: true, mode,
            bend_vco: Lever::Lfo, bend_vcf: Lever::Lfo, bend_vca: Lever::Lfo, pw: 4, pw_mod: true, ..plain()
        };
        s.wheel(1.0);
        s.bend(if i == 1 { -1.0 } else { 1.0 });
        for n in [0, 12, 64, 96, 127, 36] { s.note_on(n, 1.0, &p) }
        let [l, r] = render(&mut s, &p, 1.0);
        assert!(l.iter().chain(&r).all(|x| x.is_finite() && x.abs() < 2.0 * OUTPUT), "{mode:?}");
        for n in [0, 12, 64, 96, 127, 36] { s.note_off(n, &p) }
    }
    s.all_off();
    render(&mut s, &plain(), 1.0);
    assert!(s.silent() && s.sounding() == 0);
}

/// What it played before some of its formulas moved to `synth-dsp`: every 5555th sample of each of these patches.
#[test]
fn it_sounds_as_it_did() {
    const WAS: &[[f32; 12]] = &[
        [0.02163, 0.03479, -0.05946, 0.08450, -0.25768, 0.09742, 0.10372, 0.08532, -0.11094, 0.05260, 0.00848, 0.05016],
        [0.33091, 0.11557, 0.31947, 0.09670, 0.27389, 0.06658, 0.21423, 0.16059, 0.28963, -0.05937, -0.84128, -0.39784],
        [0.26478, 0.09246, 0.25598, 0.06052, 0.24593, 0.02647, 0.23209, 0.00019, 0.22311, -0.10376, 0.24746, -0.37422],
    ];
    let now: Vec<[f32; 12]> = [(0.0, 0.3), (0.25, 1.0), (0.35, 0.8)].map(|(lfo_delay, level)| {
        let p = Patch { lfo_delay, level, vco_lfo: 0.6, vcf_lfo: 0.6, sub: true, cutoff: 0.7, resonance: 0.4, ..plain() };
        let x = play(&p, 50, 1.5);
        std::array::from_fn(|k| x[5555 * (k + 1)])
    }).to_vec();
    for (i, now) in now.iter().enumerate() {
        for (a, b) in now.iter().zip(&WAS[i]) { assert!((a - b).abs() < 1e-4, "patch {i}: {now:?}") }
    }
}

/// With every source off, on a synth that has made no sound yet. What starts it is too faint to hear by itself.
#[test]
fn the_filter_starts_to_ring_from_silence() {
    let last = |cutoff: f32, resonance: f32| {
        let p = Patch { cutoff, resonance, ..ringing() };
        let x = play(&p, 60, 2.5);
        let end = &x[72000..];
        let rms = (end.iter().map(|v| v * v).sum::<f32>() / end.len() as f32).sqrt();
        (rms, x.iter().position(|v| v.abs() > 0.7 * rms).unwrap() as f32 / 48.0)
    };
    for cutoff in [0.3, 0.5, 0.7] {
        let ((rings, ms), (hiss, _)) = (last(cutoff, 1.0), last(cutoff, 0.0));
        println!("{cutoff}: {:.1} dB, half of it after {ms:.0} ms, without resonance {:.1}", 20.0 * rings.log10(), 20.0 * hiss.log10());
        assert!(rings > 0.05 && hiss < 1e-4 && ms < 1000.0, "{cutoff}: {rings} {hiss} {ms}");
    }
}

/// Struck together and at one pitch, they would add up to 4 times one of them if they rang in step.
#[test]
fn the_voices_filters_do_not_ring_in_step() {
    let p = Patch { level: 0.02, ..ringing() };
    let ring = |n: u8| {
        let mut s = Poly::new(SR);
        for k in 0..n { s.note_on(60 + k, 1.0, &p) }
        rms(&render(&mut s, &p, 1.0)[0][24000..])
    };
    let times = ring(4) / ring(1);
    println!("{times:.2} times one voice");
    assert!(times < 3e+00, "{times}");
}
