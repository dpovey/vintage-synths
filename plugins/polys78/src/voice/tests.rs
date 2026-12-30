use super::*;
use std::f64::consts::TAU;
use synth_dsp::unit::{Cents, Secs};

const SR: f32 = 48000.0;

fn with_amp(p: Patch, a: f32, d: f32, s: f32, r: f32) -> Patch {
    Patch { attack: Secs(a), decay: Secs(d), sustain: s, release: Secs(r), ..p }
}
/// Oscillator A's saw through an open filter, everything else off.
fn plain() -> Patch {
    Patch {
        a_freq: Semis(0.0), a_saw: true, a_pulse: false, a_width: 0.5, sync: false, b_freq: Semis(0.0), b_fine: 0.0, b_saw: false,
        b_tri: false, b_pulse: false, b_width: 0.5, b_low: false, b_key: true, mix_a: 1.0, mix_b: 0.0, mix_noise: 0.0,
        cutoff: 1.0, resonance: 0.0, env_amt: 0.0, track: Track::Full, f_attack: Secs(0.002), f_decay: Secs(0.3), f_sustain: 1.0,
        f_release: Secs(0.05), attack: Secs(0.002), decay: Secs(0.3), sustain: 1.0, release: Secs(0.05), vel_filter: false, vel_amp: false, pm_env: 0.0, pm_b: 0.0, pm_freq: false,
        pm_width: false, pm_filter: false, lfo_rate: Hz(5.0), lfo_amt: 0.0, lfo_saw: false, lfo_tri: true, lfo_square: false,
        wheel_mix: 0.0, wheel_a: false, wheel_b: false, wheel_width_a: false, wheel_width_b: false, wheel_filter: false,
        glide: Secs(0.0), unison: false, detune: 0.0, release_on: true, voices: Count::Five, vintage: 0.0, spread: 0.0, tune: Cents(0.0),
        bend_range: Semis(2.0), volume: 0.8,
    }
}
fn render(s: &mut Poly, p: &Patch, secs: f32) -> [Vec<f32>; 2] {
    let n = (s.rate.hz() * secs) as usize;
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
fn peak_hz(x: &[f32], around: f64, cents: i32) -> f64 {
    let f = |c: i32| around * 2f64.powf(c as f64 / 1200.0);
    (-cents..=cents).map(f).max_by(|a, b| level(x, *a).total_cmp(&level(x, *b))).unwrap()
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

#[test]
fn both_oscillators_play_in_tune() {
    let a = plain();
    let b = Patch { mix_a: 0.0, mix_b: 1.0, b_tri: true, b_freq: Semis(12.0), ..plain() };
    for (p, hz) in [(a, 440.0), (b, 880.0)] {
        let f = peak_hz(&play(&p, 69, 1.2)[9600..], hz, 30);
        assert!((1200.0 * (f / hz).log2()).abs() <= 1.0, "{hz}: {f}");
    }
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
    20.0 * (worst / top).log10()
}

#[test]
fn aliases_stay_far_below_the_note() {
    // C7; and the same with hard sync, whose cycles all restart with B
    let f0 = 440.0 * 2f64.powf(27.0 / 12.0);
    let saw = plain();
    let pulse = Patch { a_saw: false, a_pulse: true, a_width: 0.3, ..plain() };
    let tri = Patch { mix_a: 0.0, mix_b: 1.0, b_tri: true, ..plain() };
    let sync = Patch { sync: true, a_freq: Semis(7.0), ..plain() };
    for (name, p, limit) in [("saw", saw, -60.0), ("pulse", pulse, -60.0), ("triangle", tri, -80.0), ("sync", sync, -50.0)] {
        let db = worst_alias(&play(&p, 96, 1.0)[9600..], f0);
        println!("{name}: worst alias {db:.1} dB");
        assert!(db < limit, "{name} {db}");
    }
}

#[test]
fn sync_locks_a_to_b() {
    // A alone would be a fifth up; synced, the note is B's
    let free = play(&Patch { a_freq: Semis(7.0), ..plain() }, 57, 1.0);
    let synced = play(&Patch { a_freq: Semis(7.0), sync: true, ..plain() }, 57, 1.0);
    assert!(level(&free[9600..], 220.0) < 1e-3);
    assert!(level(&synced[9600..], 220.0) > 0.05);
}

#[test]
fn filter_is_tuned_as_the_service_manual_trims_it() {
    // 2 V of cutoff and the key 3.75 octaves up the keyboard: 440 Hz; an octave up the keys: 880
    for (note, hz) in [(81, 440.0), (93, 880.0)] {
        let p = Patch { mix_a: 0.0, mix_noise: 0.02, cutoff: 0.2, resonance: 1.0, ..plain() };
        let f = peak_hz(&play(&p, note, 1.5)[24000..], hz, 60);
        let cents = 1200.0 * (f / hz).log2();
        println!("{hz} Hz: {cents:.0} cents");
        assert!(cents.abs() < 35.0, "{hz}: {cents}");
    }
}

#[test]
fn filter_oscillates_between_7_and_9_and_a_half_on_the_dial() {
    let ring = |res: f32| {
        let p = Patch { mix_a: 0.0, mix_noise: 0.0, cutoff: 0.5, resonance: res, ..plain() };
        let q = Patch { mix_noise: 1.0, ..p };
        let mut s = Poly::new(SR);
        s.note_on(60, 1.0, &p);
        render(&mut s, &q, 0.1);
        rms(&render(&mut s, &p, 3.0)[0][120000..])
    };
    assert!(ring(0.7) < 1e-4, "{}", ring(0.7));
    assert!(ring(0.95) > 1e-2, "{}", ring(0.95));
}

#[test]
fn poly_mod_reaches_its_targets() {
    // B as a bipolar triangle at audio rate puts sidebands around A
    let fm = Patch { b_tri: true, b_freq: Semis(5.0), pm_b: 0.5, pm_freq: true, ..plain() };
    // exponential FM raises the average pitch: the mean of 2^x over x = -1.25..1.25 octaves
    let (depth, ln2) = (1.25f64, std::f64::consts::LN_2);
    let carrier = 440.0 * (depth.exp2() - (-depth).exp2()) / (2.0 * depth * ln2);
    let b = 440.0 * 2f64.powf(5.0 / 12.0);
    let x = play(&fm, 69, 1.2);
    let side = peak_hz(&x[9600..], carrier + b, 10);
    assert!((1200.0 * (side / (carrier + b)).log2()).abs() <= 3.0 && level(&x[9600..], side) > 1e-2, "{side} for {}", carrier + b);
    // B's square only pushes upwards: slow, full width, it holds A a fixed interval up
    let up = Patch { b_pulse: true, b_width: 1.0, b_low: true, b_key: false, b_freq: Semis(-24.0), pm_b: 0.2f32.sqrt(), pm_freq: true, ..plain() };
    let f = peak_hz(&play(&up, 57, 1.0)[9600..], 440.0, 60);
    assert!((1200.0 * (f / 440.0).log2()).abs() < 40.0, "an octave up expected, {f}");
    // the filter envelope opens the filter through poly-mod with the filter's own amount at zero
    let shut = Patch { cutoff: 0.3, track: Track::Off, ..plain() };
    let open = Patch { pm_env: 1.0, pm_filter: true, ..shut };
    assert!(rms(&play(&open, 69, 0.5)[12000..]) > 4.0 * rms(&play(&shut, 69, 0.5)[12000..]));
}

#[test]
fn low_frequency_b_spans_the_manuals_range() {
    assert!((low_hz(Semis(24.0), Semis(0.0)).0 - 40.0).abs() < 1.0 && (low_hz(Semis(-24.0), Semis(0.0)).0 - 0.1).abs() < 0.01);
    // and through the synth: B's saw, heard through an open filter, repeats at that rate whatever the key
    let p = Patch { mix_a: 0.0, mix_b: 1.0, b_saw: true, b_low: true, b_key: false, b_freq: Semis(24.0), ..plain() };
    let hz = low_hz(Semis(24.0), Semis(0.0)).0 as f64;
    let f = peak_hz(&play(&p, 84, 3.0)[24000..], 4.0 * hz, 40) / 4.0;
    assert!((1200.0 * (f / hz).log2()).abs() < 5.0, "{f} for {hz}");
}

#[test]
fn spread_is_balanced_and_the_first_note_does_not_glide() {
    for n in [5, 10] {
        let (a, b) = (0..n).map(|i| places(i, n)).fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
        assert!(a.abs() < 1e-5 && b.abs() < 1e-5, "{n}: {a} {b}");
        assert!((0..VOICES).all(|i| places(i, n).0.abs() <= 1.0 && places(i, n).1.abs() <= 1.0));
    }
    let p = Patch { unison: true, spread: 1.0, glide: Secs(1.0), ..plain() };
    let mut s = Poly::new(SR);
    s.note_on(36, 1.0, &p);
    render(&mut s, &p, 0.01);
    assert!(s.voices[..5].iter().all(|v| v.pitch.now == Pitch(36.0)));
    s.note_on(48, 1.0, &p);
    render(&mut s, &p, 0.05);
    assert!(s.voices[0].pitch.now > Pitch(36.0) && s.voices[0].pitch.now < Pitch(47.0), "the second one does");
}

#[test]
fn five_keys_sound_and_a_sixth_takes_the_oldest() {
    let p = plain();
    let mut s = Poly::new(SR);
    for n in [48, 52, 55, 59, 62] { s.note_on(n, 1.0, &p) }
    assert_eq!(s.sounding().count_ones(), 5);
    s.note_on(65, 1.0, &p);
    assert_eq!((s.sounding().count_ones(), s.sounding() >> 48 & 1, s.sounding() >> 65 & 1), (5, 0, 1));
    let ten = Patch { voices: Count::Ten, ..p };
    let mut s = Poly::new(SR);
    for n in 48..60 { s.note_on(n, 1.0, &ten) }
    assert_eq!(s.sounding().count_ones(), 10);
}

#[test]
fn unison_stacks_voices_on_the_newest_key() {
    let p = Patch { unison: true, detune: 0.4, ..plain() };
    let mut s = Poly::new(SR);
    s.note_on(48, 1.0, &p);
    s.note_on(60, 1.0, &p);
    assert_eq!(s.sounding(), 1 << 60);
    assert_eq!(s.voices.iter().filter(|v| v.gate).count(), 5);
    s.note_off(60, &p);
    assert_eq!(s.sounding(), 1 << 48);
    s.note_off(48, &p);
    render(&mut s, &p, 0.3);
    assert!(s.silent());
    // leaving unison with a key down must not leave it hanging
    s.note_on(48, 1.0, &p);
    render(&mut s, &plain(), 0.3);
    assert!(s.silent());
}

#[test]
fn pedal_holds_a_chord_and_the_release_switch_shortens_it() {
    let p = with_amp(plain(), 0.002, 0.3, 1.0, 3.0);
    let mut s = Poly::new(SR);
    s.note_on(60, 1.0, &p);
    s.note_on(64, 1.0, &p);
    render(&mut s, &p, 0.1);
    s.pedal(true, &p);
    s.note_off(60, &p);
    s.note_off(64, &p);
    assert_eq!(s.sounding().count_ones(), 2);
    s.pedal(false, &p);
    assert_eq!(s.sounding(), 0);
    render(&mut s, &p, 0.5);
    assert!(!s.silent(), "a long release rings");
    render(&mut s, &Patch { release_on: false, ..p }, 0.1);
    assert!(s.silent(), "switched off, it is fast");
}

#[test]
fn vintage_spreads_the_voices_and_zero_does_not() {
    let notes = |vintage: f32| -> Vec<f64> {
        let p = with_amp(Patch { vintage, ..plain() }, 0.002, 0.3, 1.0, 0.002);
        let mut s = Poly::new(SR);
        (0..5).map(|i| {
            // different keys, so the voices take turns
            let note = 60 + i;
            s.note_on(note, 1.0, &p);
            let x = render(&mut s, &p, 0.8);
            s.note_off(note, &p);
            render(&mut s, &p, 0.05);
            let want = 440.0 * 2f64.powf((note as f64 - 69.0) / 12.0);
            1200.0 * (peak_hz(&x[0][9600..], want, 40) / want).log2()
        }).collect()
    };
    let range = |v: Vec<f64>| v.iter().fold(f64::MIN, |a, b| a.max(*b)) - v.iter().fold(f64::MAX, |a, b| a.min(*b));
    let (none, full) = (range(notes(0.0)), range(notes(1.0)));
    println!("spread {none:.0} and {full:.0} cents");
    assert!(none <= 1.0 && (5.0..60.0).contains(&full));
}

#[test]
fn extremes_stay_finite() {
    for seed in 0..24u32 {
        let mut n = Noise::new(seed * 77 + 5);
        let mut r = || 0.5 + 0.5 * n.next();
        let mut p = plain();
        (p.f_attack, p.f_decay, p.f_sustain, p.f_release) = (Secs(0.001 + r() * 0.05), Secs(0.002 + r() * 0.2), r(), Secs(0.01 + r()));
        (p.attack, p.decay, p.sustain, p.release) = (Secs(0.001 + r() * 0.05), Secs(0.002 + r() * 0.2), r(), Secs(0.01 + r()));
        let mut b = || r() > 0.4;
        (p.a_saw, p.a_pulse, p.sync, p.b_saw, p.b_tri, p.b_pulse, p.b_low, p.b_key) = (b(), b(), b(), b(), b(), b(), b(), b());
        (p.pm_freq, p.pm_width, p.pm_filter, p.wheel_a, p.wheel_b, p.wheel_width_a, p.wheel_filter) = (b(), b(), b(), b(), b(), b(), b());
        (p.lfo_saw, p.lfo_square, p.voices, p.unison, p.release_on) = (b(), b(), if b() { Count::Ten } else { Count::Five }, b(), b());
        (p.a_width, p.b_width, p.cutoff, p.resonance) = (r(), r(), r(), r().sqrt());
        (p.pm_env, p.pm_b, p.lfo_amt, p.wheel_mix, p.vintage, p.detune, p.spread) = (r(), r(), r(), r(), r(), r(), r());
        (p.a_freq, p.b_freq, p.lfo_rate) = (Semis(r() * 48.0 - 24.0), Semis(r() * 48.0 - 24.0), Hz(r() * 50.0));
        (p.mix_a, p.mix_b, p.mix_noise, p.env_amt, p.volume) = (1.0, 1.0, 1.0, r(), 1.0);
        let mut s = Poly::new(44100.0);
        for k in [0, 36, 60, 96, 127] { s.note_on(k, 1.0, &p) }
        s.wheel(1.0);
        s.bend(-1.0);
        for x in render(&mut s, &p, 0.5) {
            let pk = x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()) && pk < 8.0, "{seed}: {pk}");
        }
    }
}

/// With every source off, on a synth that has made no sound yet. What starts it is too faint to hear by itself.
#[test]
fn the_filter_starts_to_ring_from_silence() {
    let last = |cutoff: f32, resonance: f32| {
        let p = Patch { mix_a: 0.0, mix_noise: 0.0, cutoff, resonance, ..plain() };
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

/// Struck together and at one pitch, they would add up to 10 times one of them if they rang in step.
#[test]
fn the_voices_filters_do_not_ring_in_step() {
    let p = Patch { mix_a: 0.0, cutoff: 0.5, resonance: 1.0, track: Track::Off, voices: Count::Ten, ..plain() };
    let ring = |n: u8| {
        let mut s = Poly::new(SR);
        for k in 0..n { s.note_on(60 + k, 1.0, &p) }
        rms(&render(&mut s, &p, 1.0)[0][24000..])
    };
    let times = ring(10) / ring(1);
    println!("{times:.2} times one voice");
    assert!(times < 8e+00, "{times}");
}
