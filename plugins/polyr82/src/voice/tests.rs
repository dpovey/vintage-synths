use super::*;
use std::f64::consts::TAU;
use synth_dsp::{note_hz, unit::{Cents, Secs}};

const SR: f32 = 48000.0;

fn with_env(p: Patch, a: f32, d: f32, s: f32, r: f32) -> Patch {
    Patch { attack: Secs(a), decay: Secs(d), sustain: s, release: Secs(r), ..p }
}
/// The saw through an open filter, everything else off.
fn plain() -> Patch {
    Patch {
        hold: false, tune: Cents(0.0), vel_vcf: 0.0, vel_vca: 0.0, lfo_rate: Hz(5.0), lfo_delay: 0.0, lfo_mode: Trig::Auto, lfo_trig: false,
        dco_lfo: 0.0, pwm: 0.0, pwm_mode: Pwm::Manual, pulse: false, saw: true, sub: false, sub_level: 0.0, noise: 0.0,
        hpf: 0, cutoff: 1.0, resonance: 0.0, env_dir: Swing::Normal, env_amt: 0.0, vcf_lfo: 0.0, track: 0.0, vca_mode: Amp::Env, level: 0.0,
        attack: Secs(0.001), decay: Secs(0.3), sustain: 1.0, release: Secs(0.05), chorus: 0, bend_dco: 0.0, bend_vcf: 0.0, octave: 1, volume: 1.0,
    }
}
fn silent() -> Patch {
    Patch { saw: false, ..plain() }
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
fn cents(f: f64, of: f64) -> f64 {
    1200.0 * (f / of).log2()
}
fn peak_hz(x: &[f32], around: f64, cents: i32) -> f64 {
    let f = |c: i32| around * 2f64.powf(c as f64 / 1200.0);
    (-cents..=cents).map(f).max_by(|a, b| level(x, *a).total_cmp(&level(x, *b))).unwrap()
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn db(ratio: f64) -> f64 {
    20.0 * ratio.log10()
}

/// On GATE a voice ends while its envelope is still on its way down. On ENV it must not go on from there.
#[test]
fn a_note_that_ended_on_gate_stays_silent_on_env() {
    let gate = Patch { vca_mode: Amp::Gate, ..with_env(plain(), 0.01, 0.1, 1.0, 5.0) };
    let mut s = Poly::new(SR);
    s.note_on(60, 1.0, &gate);
    assert!(rms(&render(&mut s, &gate, 0.2)[0]) > 0.01);
    s.note_off(60, &gate);
    render(&mut s, &gate, 0.5);
    let [l, _] = render(&mut s, &Patch { vca_mode: Amp::Env, ..gate }, 0.5);
    assert!(rms(&l) < 1e-5, "{}", rms(&l));
}

#[test]
fn it_plays_in_tune_as_nearly_as_whole_divisors_allow() {
    for note in [24, 45, 69, 93, 108] {
        let want = note_hz(note as f32) as f64;
        let f = peak_hz(&play(&plain(), note, 1.2)[9600..], want, 12);
        let off = cents(divided_hz(note as f32) as f64, want);
        println!("{note}: {:.2} cents, the divider gives {off:.2}", cents(f, want));
        assert!((cents(f, want) - off).abs() <= 1.0 && off.abs() < 2.0, "{note}: {f}");
    }
    assert_eq!(divided_hz(69.0), 440.0);
    assert!(cents(divided_hz(100.0) as f64, note_hz(100.0) as f64).abs() > 0.05, "high notes are a little off");
    let up = Patch { octave: 2, tune: Cents(50.0), ..plain() };
    let f = peak_hz(&play(&up, 57, 1.2)[9600..], 440.0, 80);
    assert!((cents(f, 440.0) - 50.0).abs() <= 2.0, "{f}");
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
    let saw = plain();
    let pulse = Patch { saw: false, pulse: true, pwm: 0.6, ..plain() };
    let all = Patch { sub: true, sub_level: 1.0, pulse: true, ..plain() };
    for (name, p) in [("saw", saw), ("pulse", pulse), ("all three", all)] {
        // the sub is an octave down, so its harmonics count too
        let f0 = divided_hz(96.0) as f64 * if p.sub { 0.5 } else { 1.0 };
        let worst = worst_alias(&play(&p, 96, 1.0)[9600..], f0);
        println!("{name}: worst alias {worst:.1} dB");
        assert!(worst < -60.0, "{name} {worst}");
    }
}

#[test]
fn the_sources_have_the_levels_measured_on_a_real_one() {
    let top = |p: Patch| play(&p, 57, 0.5)[12000..].iter().fold(0.0f32, |a, x| a.max(x.abs()));
    let pulse = top(Patch { pulse: true, ..silent() });
    let saw = top(plain()) / pulse;
    let sub = |v| top(Patch { sub: true, sub_level: v, ..silent() }) / pulse;
    // the peak includes some ringing of the band limit
    assert!((saw - 1.06).abs() < 0.08 && (sub(1.0) - 0.94).abs() < 0.08 && (sub(0.5) - 0.47).abs() < 0.05, "{saw} {}", sub(1.0));
    let pulse = rms(&play(&Patch { pulse: true, ..silent() }, 57, 0.5)[12000..]);
    let noise = rms(&play(&Patch { noise: 1.0, ..silent() }, 57, 2.0)[12000..]) / pulse;
    assert!((noise - 0.4).abs() < 0.04, "{noise}");
}

/// Share of the time a pulse wave is high, from its mean-free levels.
fn width(x: &[f32]) -> f32 {
    x.iter().filter(|v| **v > 0.0).count() as f32 / x.len() as f32
}

#[test]
fn pulse_width_goes_from_a_square_to_5_percent() {
    let p = |pwm, pwm_mode| Patch { pulse: true, pwm, pwm_mode, lfo_rate: Hz(0.5), ..silent() };
    for (v, want) in [(0.0, 0.5), (0.5, 0.275), (1.0, 0.05)] {
        let w = width(&play(&p(v, Pwm::Manual), 45, 1.0)[24000..]);
        assert!((w - want).abs() < 0.02, "{v}: {w}");
    }
    // the LFO goes from the square to the slider's width and back, and does not wait for its delay
    let x = play(&Patch { lfo_delay: 1.0, ..p(0.8, Pwm::Lfo) }, 45, 2.2);
    let w: Vec<f32> = x[4800..].chunks_exact(873).map(width).collect();
    let (lo, hi) = w.iter().fold((1.0f32, 0.0f32), |(a, b), x| (a.min(*x), b.max(*x)));
    assert!((lo - 0.14).abs() < 0.03 && (hi - 0.5).abs() < 0.03, "{lo} {hi}");
    // the envelope: at a sustain of 5, half way
    let x = play(&with_env(p(1.0, Pwm::Env), 0.001, 0.05, 0.5, 0.1), 45, 1.0);
    assert!((width(&x[24000..]) - 0.275).abs() < 0.02);
}

/// How fast the filter rings on its own.
fn ring_hz(p: Patch, note: u8, around: f64) -> f64 {
    let p = Patch { resonance: 1.0, noise: 0.02, ..p };
    peak_hz(&play(&p, note, 1.5)[24000..], around, 100)
}

#[test]
fn filter_is_tuned_as_the_service_notes_adjust_it() {
    let at = |cutoff, track| Patch { cutoff, track, ..silent() };
    for (p, note, hz) in [(at(0.3, 0.0), 36, 248.0), (at(0.3, 1.0), 60, 248.0), (at(0.3, 1.0), 84, 992.0), (at(0.5, 0.0), 60, 1727.0)] {
        let off = cents(ring_hz(p, note, hz), hz);
        println!("{hz} Hz: {off:.0} cents");
        assert!(off.abs() < 40.0, "{hz}: {off}");
    }
}

#[test]
fn envelope_lfo_and_bender_move_the_filter_as_far_as_they_should() {
    let base = Patch { cutoff: 0.3, ..silent() };
    // an eleventh of the envelope's range up is an octave; inverted, down
    for (env_dir, hz) in [(Swing::Normal, 496.0), (Swing::Inverted, 124.0)] {
        let off = cents(ring_hz(Patch { env_amt: 1.0 / VCF_ENV.0, env_dir, ..base }, 60, hz), hz);
        assert!(off.abs() < 40.0, "{hz}: {off}");
    }
    let mut s = Poly::new(SR);
    let p = Patch { resonance: 1.0, noise: 0.02, bend_vcf: 0.5, ..base };
    s.note_on(60, 1.0, &p);
    s.bend(1.0);
    let x = &render(&mut s, &p, 1.5)[0][24000..];
    assert!(cents(peak_hz(x, 992.0, 100), 992.0).abs() < 40.0);
    // the LFO held still at its top by a rate of nothing: 3.3 octaves
    let mut s = Poly::new(SR);
    let p = Patch { resonance: 1.0, noise: 0.02, vcf_lfo: 1.0, lfo_rate: Hz(1.0), ..base };
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 0.75);
    let p = Patch { lfo_rate: Hz(0.0), ..p };
    let hz = 248.0 * 2f64.powf(3.3);
    let off = cents(peak_hz(&render(&mut s, &p, 1.0)[0][24000..], hz, 100), hz);
    assert!(off.abs() < 50.0, "{off}");
}

#[test]
fn filter_falls_at_24_db_per_octave_and_rings_on_its_own_only_near_the_top() {
    // 440 Hz and its harmonics through a filter at 110 Hz: from the 2nd to the 4th harmonic it drops 24 dB more than open
    let shut = Patch { cutoff: (3.0 - 1.173 / 1.4) / 10.0, ..plain() };
    let (x, y) = (play(&shut, 69, 1.0), play(&plain(), 69, 1.0));
    let drop = |x: &[f32]| db(level(&x[12000..], 1760.0) / level(&x[12000..], 880.0));
    let slope = drop(&x) - drop(&y);
    assert!((slope + 24.0).abs() < 1.0, "{slope}");
    let ring = |res: f32| {
        let p = Patch { cutoff: 0.5, resonance: res, ..silent() };
        let mut s = Poly::new(SR);
        s.note_on(60, 1.0, &p);
        render(&mut s, &Patch { noise: 1.0, ..p }, 0.1);
        rms(&render(&mut s, &p, 3.0)[0][120000..])
    };
    assert!(ring(0.8) < 1e-4 && ring(1.0) > 1e-2, "{} {}", ring(0.8), ring(1.0));
}

#[test]
fn high_pass_has_its_four_positions() {
    let x = play(&plain(), 45, 1.0);
    for (pos, hz) in [(1, 235.0), (2, 516.0), (3, 1098.0)] {
        let y = play(&Patch { hpf: pos, ..plain() }, 45, 1.0);
        for h in [1.0, 2.0, 5.0, 10.0, 40.0] {
            let f = 110.0 * h;
            let got = db(level(&y[12000..], f) / level(&x[12000..], f));
            let want = -10.0 * (1.0f64 + (hz / f) * (hz / f)).log10();
            assert!((got - want).abs() < 0.6, "position {pos}, {f} Hz: {got:.1} dB, not {want:.1}");
        }
    }
}

#[test]
fn envelope_times_are_what_the_panel_says() {
    // the noise-free way to see the envelope: a very high saw's level in 1 ms steps
    let steps = |x: &[f32]| x.chunks_exact(48).map(rms).collect::<Vec<_>>();
    let p = with_env(plain(), 0.24, 0.98, 0.0, 0.5);
    let mut s = Poly::new(SR);
    s.note_on(108, 1.0, &p);
    let x = steps(&render(&mut s, &p, 1.5)[0]);
    let top = x.iter().cloned().fold(0.0, f32::max);
    let peak = x.iter().position(|v| *v > 0.995 * top).unwrap() as f32 / 1000.0;
    assert!((peak - 0.24).abs() < 0.015, "attack {peak}");
    // two thirds of the height come in the first half: 1 - e^-0.5 over 1 - e^-1
    assert!((x[120] / top - 0.62).abs() < 0.03, "{}", x[120] / top);
    let gone = x.iter().skip(240).position(|v| *v < 0.01 * top).unwrap() as f32 / 1000.0;
    assert!((gone - 0.98).abs() < 0.04, "decay {gone}");
    let hold = with_env(plain(), 0.001, 0.1, 1.0, 0.5);
    let mut s = Poly::new(SR);
    s.note_on(108, 1.0, &hold);
    render(&mut s, &hold, 0.2);
    s.note_off(108, &hold);
    let x = steps(&render(&mut s, &hold, 1.0)[0]);
    let gone = x.iter().position(|v| *v < 0.01 * x[0]).unwrap() as f32 / 1000.0;
    assert!((gone - 0.5).abs() < 0.03, "release {gone}");
}

#[test]
fn gate_mode_ignores_the_envelope_and_level_is_2_db_a_mark() {
    let p = Patch { vca_mode: Amp::Gate, ..with_env(plain(), 1.0, 1.0, 0.0, 5.0) };
    let mut s = Poly::new(SR);
    s.note_on(69, 1.0, &p);
    let on = rms(&render(&mut s, &p, 0.5)[0][2400..]);
    s.note_off(69, &p);
    render(&mut s, &p, 0.15);
    assert!(s.silent() && on > 0.05);
    let louder = rms(&play(&Patch { level: 3.0, ..p }, 69, 0.5)[2400..]);
    assert!((db((louder / on) as f64) - 6.0).abs() < 0.1);
}

/// The pitch, in cents from `f0`, every 10 ms: from the time between upward zero crossings of a sub-filtered saw.
fn pitch(x: &[f32], f0: f32) -> Vec<f32> {
    let ups: Vec<f32> = x.windows(2).enumerate().filter(|(_, w)| w[0] < 0.0 && w[1] >= 0.0).map(|(i, w)| i as f32 - w[0] / (w[1] - w[0])).collect();
    ups.windows(2).map(|w| 1200.0 * (SR / (w[1] - w[0]) / f0).log2()).collect()
}

#[test]
fn vibrato_has_the_published_depth_and_rate_and_waits_for_its_delay() {
    // a filter low enough to leave one crossing per cycle
    let p = Patch { cutoff: 0.4, lfo_rate: Hz(4.0), dco_lfo: 1.0, ..plain() };
    let deep = |x: &[f32]| pitch(x, 440.0).into_iter().fold(0.0f32, |a, c| a.max(c.abs()));
    let x = play(&p, 69, 2.0);
    assert!((deep(&x[4800..]) - 300.0).abs() < 12.0, "{}", deep(&x[4800..]));
    let half = deep(&play(&Patch { dco_lfo: 0.5, ..p }, 69, 1.0)[4800..]);
    assert!((half - 99.0).abs() < 6.0, "{half}");
    let c = pitch(&x[4800..], 440.0);
    let turns = c.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
    assert!((7..=8).contains(&turns), "{turns} in 1.9 s at 4 Hz");
    // at 5 it waits 0.85 s and fades in over 0.19 s
    let late = play(&Patch { lfo_delay: 0.5, ..p }, 69, 2.0);
    assert!(deep(&late[4800..40000]) < 3.0 && deep(&late[52000..]) > 280.0, "{} {}", deep(&late[4800..40000]), deep(&late[52000..]));
}

#[test]
fn the_lfo_delay_starts_again_only_after_all_keys_are_up() {
    let p = Patch { lfo_delay: 0.5, ..plain() };
    let mut s = Poly::new(SR);
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 0.5);
    s.note_on(64, 1.0, &p);
    assert!(s.phrase_s > 0.4);
    s.note_off(60, &p);
    s.note_off(64, &p);
    s.note_on(60, 1.0, &p);
    assert_eq!(s.phrase_s, 0.0);
}

#[test]
fn in_manual_only_the_button_or_the_wheel_brings_the_lfo_in() {
    let p = Patch { cutoff: 0.4, lfo_mode: Trig::Manual, dco_lfo: 1.0, ..plain() };
    let swing = |p: &Patch, wheel: f32| {
        let mut s = Poly::new(SR);
        s.wheel(wheel);
        s.note_on(69, 1.0, p);
        pitch(&render(&mut s, p, 1.0)[0][4800..], 440.0).into_iter().fold(0.0f32, |a, c| a.max(c.abs()))
    };
    assert!(swing(&p, 0.0) < 3.0);
    assert!((swing(&p, 0.5) - 150.0).abs() < 10.0);
    assert!((swing(&Patch { lfo_trig: true, ..p }, 0.0) - 300.0).abs() < 12.0);
}

#[test]
fn bender_reaches_a_fifth() {
    let bent = |v: f32| {
        let p = Patch { bend_dco: v, ..plain() };
        let mut s = Poly::new(SR);
        s.bend(1.0);
        s.note_on(57, 1.0, &p);
        let want = 220.0 * 2f64.powf(7.0 * (v as f64).powf(2.4) / 12.0);
        cents(peak_hz(&render(&mut s, &p, 1.2)[0][9600..], want, 30), 220.0)
    };
    assert!((bent(1.0) - 700.0).abs() < 2.0 && (bent(0.5) - 133.0).abs() < 3.0, "{} {}", bent(1.0), bent(0.5));
}

#[test]
fn chorus_widens_the_sound_and_off_is_mono() {
    let alike = |chorus| {
        let p = Patch { chorus, ..plain() };
        let mut s = Poly::new(SR);
        s.note_on(45, 1.0, &p);
        let [l, r] = render(&mut s, &p, 4.0);
        let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
        dot(&l, &r) / (dot(&l, &l) * dot(&r, &r)).sqrt()
    };
    assert!(alike(0) > 0.9999);
    assert!(alike(1) < 0.5 && alike(2) < 0.5);
    let both = alike(3);
    println!("I+II: {both}");
    assert!((0.93..0.995).contains(&both), "{both}");
}

#[test]
fn six_keys_sound_and_a_seventh_takes_the_oldest() {
    let p = plain();
    let mut s = Poly::new(SR);
    for n in [48, 52, 55, 59, 62, 65] { s.note_on(n, 1.0, &p) }
    assert_eq!(s.sounding().count_ones(), 6);
    s.note_on(69, 1.0, &p);
    assert_eq!((s.sounding().count_ones(), s.sounding() >> 48 & 1, s.sounding() >> 69 & 1), (6, 0, 1));
}

#[test]
fn pedal_and_hold_keep_notes_until_both_are_up() {
    let p = plain();
    let held = Patch { hold: true, ..p };
    let mut s = Poly::new(SR);
    s.note_on(60, 1.0, &held);
    s.pedal(true, &held);
    s.note_off(60, &held);
    render(&mut s, &p, 0.1);
    assert_eq!(s.sounding(), 1 << 60, "the pedal still holds it");
    s.pedal(false, &p);
    render(&mut s, &p, 0.05);
    assert_eq!(s.sounding(), 0);
    // the chorus is let ring out
    assert!(!s.silent());
    render(&mut s, &p, 0.3);
    assert!(s.silent());
}

#[test]
fn velocity_matters_only_when_asked() {
    let soft = |p: Patch| {
        let mut s = Poly::new(SR);
        s.note_on(57, 0.3, &p);
        rms(&render(&mut s, &p, 0.5)[0][4800..]) / rms(&play(&p, 57, 0.5)[4800..])
    };
    assert!((soft(plain()) - 1.0).abs() < 1e-3);
    assert!((soft(Patch { vel_vca: 1.0, ..plain() }) - 0.09).abs() < 0.01);
    assert!(soft(Patch { vel_vcf: 1.0, env_amt: 0.4, cutoff: 0.2, ..plain() }) < 0.8);
}

#[test]
fn extremes_stay_finite() {
    for seed in 0..24u32 {
        let mut n = Noise::new(seed * 77 + 5);
        let mut r = || 0.5 + 0.5 * n.next();
        let mut p = with_env(plain(), 0.001 + r() * 0.05, 0.002 + r() * 0.2, r(), 0.01 + r());
        (p.pwm, p.sub_level, p.noise, p.cutoff, p.resonance) = (r(), r(), r(), r(), r().sqrt());
        (p.env_amt, p.vcf_lfo, p.track, p.dco_lfo, p.bend_dco, p.bend_vcf) = (r(), r(), r(), r(), 1.0, r());
        (p.pulse, p.sub, p.lfo_trig) = (r() > 0.4, r() > 0.4, r() > 0.5);
        p.env_dir = if r() > 0.5 { Swing::Inverted } else { Swing::Normal };
        p.vca_mode = if r() > 0.6 { Amp::Gate } else { Amp::Env };
        (p.lfo_rate, p.level, p.octave, p.hpf) = (Hz(r() * 22.0), 5.0, (r() * 2.9) as usize, (r() * 3.9) as usize);
        p.pwm_mode = [Pwm::Lfo, Pwm::Manual, Pwm::Env][seed as usize % 3];
        p.chorus = seed as usize % 4;
        let mut s = Poly::new(44100.0);
        for k in [0, 36, 60, 84, 96, 127] { s.note_on(k, 1.0, &p) }
        s.bend(-1.0);
        for x in render(&mut s, &p, 0.5) {
            let pk = x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()) && pk < 16.0, "{seed}: {pk}");
        }
    }
}

/// What it played before some of its formulas moved to `synth-dsp`: every 5555th sample of each of these patches.
#[test]
fn it_sounds_as_it_did() {
    const WAS: &[[f32; 12]] = &[
        [0.04865, 0.06297, 0.03037, -0.05825, -0.05951, -0.04402, 0.00669, -0.09200, 0.06086, 0.03085, -0.02149, 0.00502],
        [-0.04449, 0.07960, 0.02480, 0.00982, 0.01415, 0.03614, 0.07645, -0.01413, -0.02736, -0.18467, -0.03408, -0.00066],
        [-0.04449, 0.08003, 0.00710, 0.00956, -0.06812, 0.05871, -0.01473, -0.01232, -0.14065, 0.05493, -0.00639, 0.01972],
    ];
    let now: Vec<[f32; 12]> = [0.0, 0.3, 0.6].map(|lfo_delay| {
        let p = Patch { lfo_delay, dco_lfo: 0.6, vcf_lfo: 0.5, cutoff: 0.6, resonance: 0.4, sub: true, sub_level: 0.5, ..plain() };
        let x = play(&p, 57, 1.5);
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
        let p = Patch { cutoff, resonance, ..silent() };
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

/// Struck together and at one pitch, they would add up to 6 times one of them if they rang in step.
#[test]
fn the_voices_filters_do_not_ring_in_step() {
    let p = Patch { cutoff: 0.5, resonance: 1.0, ..silent() };
    let ring = |n: u8| {
        let mut s = Poly::new(SR);
        for k in 0..n { s.note_on(60 + k, 1.0, &p) }
        rms(&render(&mut s, &p, 1.0)[0][24000..])
    };
    let times = ring(6) / ring(1);
    println!("{times:.2} times one voice");
    assert!(times < 4e+00, "{times}");
}
