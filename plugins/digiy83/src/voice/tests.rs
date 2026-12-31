use super::*;
use synth_dsp::fm::STEPS;

const RATE: f32 = 48000.0;

fn operator(level: u8) -> Operator {
    Operator {
        on: true, rates: [99; 4], levels: [99, 99, 99, 0], breakpoint: 39, depths: [0; 2], curves: [0; 2], rate_scaling: 0, amp_sens: 0,
        vel_sens: 0, level, fixed: false, coarse: 1, fine: 0, detune: 0,
    }
}
/// One sine, from operator 1.
fn sine() -> Patch {
    let mut ops = [operator(0); OPERATORS];
    ops[0].level = 99;
    Patch {
        ops, pitch_rates: [99; 4], pitch_levels: [50; 4], algorithm: 0, feedback: 0, sync: true, lfo_speed: 35, lfo_delay: 0, lfo_pitch: 0,
        lfo_amp: 0, lfo_sync: true, lfo_wave: 0, pitch_sens: 3, transpose: 0, mono: false, bend_range: 2, bend_step: 0, porta_full: false,
        glissando: false, porta_time: 0, sources: Default::default(), tune: Cents(0.0), volume: 0.8, clean: false,
    }
}
fn run(s: &mut Fm, p: &Patch, seconds: f32) -> Vec<f32> {
    let mut out = Vec::new();
    let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
    for _ in 0..(seconds * RATE / 32.0) as usize {
        s.render(p, &mut l, &mut r);
        out.extend(l);
    }
    out
}
fn note(p: &Patch, key: u8, velocity: f32, seconds: f32) -> Vec<f32> {
    let mut s = Fm::new(RATE);
    s.note_on(key, velocity, p);
    run(&mut s, p, seconds)
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}
/// By counting rising zero crossings, from the first to the last.
fn hertz(x: &[f32]) -> f32 {
    let at: Vec<f32> = x.windows(2).enumerate().filter(|(_, w)| w[0] < 0.0 && w[1] >= 0.0).map(|(i, w)| i as f32 - w[0] / (w[1] - w[0])).collect();
    (at.len() - 1) as f32 * RATE / (at[at.len() - 1] - at[0])
}
fn cents(x: &[f32], hz: f32) -> f32 {
    1200.0 * (hertz(x) / hz).log2()
}
fn both(mut f: impl FnMut(Patch)) {
    f(sine());
    f(Patch { clean: true, ..sine() });
}

#[test]
fn keys_are_in_tune_in_both_modes() {
    both(|p| for key in [33u8, 45, 60, 69, 81, 96] {
        let x = note(&p, key, 0.8, 0.6);
        let off = cents(&x[4800..], synth_dsp::note_hz(key as f32));
        // the original's semitones are not all alike
        assert!(off.abs() < 1.8, "key {key}: {off} cents");
    });
}

#[test]
fn both_modes_are_equally_loud() {
    let mut p = sine();
    p.ops[1].level = 80;
    let (a, b) = (note(&p, 60, 0.8, 0.5), note(&Patch { clean: true, ..p }, 60, 0.8, 0.5));
    assert!((db(rms(&a)) - db(rms(&b))).abs() < 0.3, "{} {}", db(rms(&a)), db(rms(&b)));
}

#[test]
fn ratios_fine_tuning_detune_and_fixed_frequencies() {
    both(|mut p| {
        let hz = |p: &Patch| hertz(&note(p, 69, 0.8, 0.6)[4800..]);
        for (coarse, want) in [(0, 220.0), (1, 440.0), (3, 1320.0), (14, 6160.0)] {
            p.ops[0].coarse = coarse;
            assert!((hz(&p) / want - 1.0).abs() < 2e-3, "{coarse}: {}", hz(&p));
        }
        (p.ops[0].coarse, p.ops[0].fine) = (1, 50);
        assert!((hz(&p) / 660.0 - 1.0).abs() < 2e-3);
        (p.ops[0].fine, p.ops[0].detune) = (0, 7);
        let up = 1200.0 * (hz(&p) / 440.0).log2();
        assert!((6.0..11.0).contains(&up), "{up} cents");
        p.ops[0] = Operator { fixed: true, coarse: 2, fine: 50, detune: 0, ..p.ops[0] };
        for key in [40, 90] {
            let x = note(&p, key, 0.8, 0.6);
            assert!((hertz(&x[4800..]) / 316.2 - 1.0).abs() < 5e-3, "{}", hertz(&x[4800..]));
        }
    });
}

#[test]
fn an_operators_level_is_three_quarters_of_a_decibel_a_step() {
    let mut p = sine();
    let level = |p: &Patch| db(rms(&note(p, 69, 1.0, 0.4)[9600..]));
    let full = level(&p);
    p.ops[0].level = 79;
    assert!((full - level(&p) - 15.05).abs() < 0.3, "{}", full - level(&p));
    p.ops[0].on = false;
    assert!(full - level(&p) > 80.0, "off is silent");
}

#[test]
fn velocity_does_nothing_at_0_and_most_at_7() {
    let mut p = sine();
    let level = |p: &Patch, v| db(rms(&note(p, 69, v, 0.4)[9600..]));
    assert!((level(&p, 1.0) - level(&p, 0.1)).abs() < 0.01);
    let mut last = 0.0;
    for sens in [1, 4, 7] {
        p.ops[0].vel_sens = sens;
        let range = level(&p, 1.0) - level(&p, 0.1);
        assert!(range > last + 2.0, "{sens}: {range}");
        last = range;
    }
    assert!(last > 25.0);
}

#[test]
fn keyboard_scaling_has_four_curves_about_its_breakpoint() {
    let at = |curve, depth, key| {
        let o = Operator { depths: [depth; 2], curves: [curve; 2], level: 70, ..operator(70) };
        level_scaling(&o, key)
    };
    for curve in 0..4 {
        assert_eq!(at(curve, 0, 100), 0);
        let (near, far) = (at(curve, 99, 66), at(curve, 99, 108));
        assert!(far.abs() > near.abs(), "{curve}: {near} {far}");
        assert_eq!(far > 0, curve < 2, "the minus curves take away: {curve} {far}");
        assert!(at(curve, 99, 24).signum() == far.signum());
    }
    // a line grows evenly; the other curve starts slowly
    assert!((at(0, 50, 84) - 2 * at(0, 50, 72)).abs() <= 6);
    assert!(at(1, 99, 72) * 4 < at(1, 99, 96));
    assert_eq!(at(0, 99, 60), at(0, 99, 58), "three keys share a step");
}

#[test]
fn rate_scaling_makes_high_notes_shorter() {
    let time = |sens, key| {
        let mut p = sine();
        p.ops[0] = Operator { rates: [99, 45, 99, 99], levels: [99, 0, 0, 0], rate_scaling: sens, ..p.ops[0] };
        let x = note(&p, key, 1.0, 3.0);
        x.chunks(480).position(|c| db(rms(c)) < -60.0).unwrap_or(300)
    };
    // within the ringing of the output's coupling
    assert!(time(0, 36).abs_diff(time(0, 96)) <= 5, "{} {}", time(0, 36), time(0, 96));
    assert!(time(7, 96) * 2 < time(7, 36));
}

#[test]
fn a_released_note_ends_and_its_voice_is_free() {
    both(|mut p| {
        p.ops[0].rates[3] = 60;
        let mut s = Fm::new(RATE);
        s.note_on(60, 0.8, &p);
        run(&mut s, &p, 0.2);
        assert_eq!(s.sounding(), 1 << 60);
        s.note_off(60, &p);
        run(&mut s, &p, 0.02);
        assert!(!s.silent(), "it rings on");
        assert_eq!(s.sounding(), 0);
        run(&mut s, &p, 3.0);
        assert!(s.silent());
        assert_eq!(rms(&run(&mut s, &p, 0.05)[2000..]), 0.0);
    });
}

#[test]
fn all_32_algorithms_make_a_sound_and_none_goes_wild() {
    both(|mut p| {
        p.ops = [operator(85); OPERATORS];
        p.feedback = 7;
        for algorithm in 0..32 {
            let x = note(&Patch { algorithm, ..p }, 48, 1.0, 0.3);
            let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(rms(&x) > 0.005 && peak < 0.6, "{}: {} {peak}", algorithm + 1, rms(&x));
        }
    });
}

#[test]
fn the_lfo_has_its_speeds_and_shapes() {
    let mut p = Patch { lfo_wave: 3, pitch_sens: 7, lfo_pitch: 99, ..sine() };
    let turns = |p: &Patch, seconds: f64| {
        let mut c = Control::default();
        c.set(p);
        c.on(0, 60, p);
        let x: Vec<i32> = (0..(TICKS * seconds) as usize).map(|_| { c.tick(p); c.pitch_mod }).collect();
        (x.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count() as f64 / seconds, x)
    };
    // the fastest is near 50 Hz and the slowest takes a quarter of a minute
    p.lfo_speed = 99;
    assert!((47.0..52.0).contains(&turns(&p, 4.0).0), "{}", turns(&p, 4.0).0);
    p.lfo_speed = 0;
    assert!(turns(&p, 40.0).0 * 40.0 <= 3.0);
    p.lfo_speed = 35;
    for wave in 0..6 {
        p.lfo_wave = wave;
        let (_, x) = turns(&p, 8.0);
        let (low, high) = (*x.iter().min().unwrap(), *x.iter().max().unwrap());
        assert!((-16384..-12000).contains(&low) && (12000..=16384).contains(&high), "{wave}: {low} {high}");
    }
    p.pitch_sens = 0;
    assert!(turns(&p, 1.0).1.iter().all(|v| *v == 0));
}

#[test]
fn the_lfo_waits_for_its_delay_and_then_fades_in() {
    let first = |lfo_delay| {
        let p = Patch { lfo_wave: 3, pitch_sens: 7, lfo_pitch: 99, lfo_speed: 90, lfo_delay, ..sine() };
        let mut c = Control::default();
        c.set(&p);
        for _ in 0..1000 { c.tick(&p) }
        c.on(0, 60, &p);
        (0..4000).position(|_| { c.tick(&p); c.pitch_mod.abs() > 8000 }).unwrap() as f64 / TICKS
    };
    assert!(first(0) < 0.02);
    assert!(first(50) > 0.1 && first(99) > 2.0 && first(99) > first(70));
}

#[test]
fn the_pitch_envelope_reaches_four_octaves_and_fixed_operators_ignore_it() {
    let mut p = Patch { pitch_levels: [99, 99, 99, 50], ..sine() };
    let x = note(&p, 45, 0.8, 1.2);
    let up = cents(&x[48000..], 110.0) / 1200.0;
    assert!((3.95..4.01).contains(&up), "{up}");
    p.ops[0] = Operator { fixed: true, coarse: 2, ..p.ops[0] };
    assert!(cents(&note(&p, 45, 0.8, 1.2)[48000..], 100.0).abs() < 5.0);
}

#[allow(clippy::field_reassign_with_default)]
#[test]
fn bend_moves_by_its_range_or_in_steps() {
    let at = |range, step, bend: f32| {
        let mut c = Control::default();
        c.bend = bend;
        c.set(&Patch { bend_range: range, bend_step: step, ..sine() });
        c.pitch_mod as f32 * 12.0 / 16384.0
    };
    assert!((at(2, 0, 1.0) - 2.0).abs() < 0.01 && (at(7, 0, -0.5) + 3.5).abs() < 0.01);
    for (bend, want) in [(0.2, 0.0), (0.3, 3.0), (0.99, 9.0), (1.0, 12.0), (-0.6, -6.0)] {
        assert!((at(2, 3, bend) - want).abs() < 0.01, "{bend}: {}", at(2, 3, bend));
    }
}

#[test]
fn a_wheel_brings_vibrato_tremolo_or_brightness() {
    let with = |source: Source, input: f32, lfo: u8| {
        let mut p = Patch { sources: [Default::default(), Default::default(), Default::default(), source], lfo_wave: lfo, pitch_sens: 7, ..sine() };
        p.ops[0].amp_sens = 3;
        let mut s = Fm::new(RATE);
        s.express(Expression::Pressure, input);
        s.note_on(69, 1.0, &p);
        run(&mut s, &p, 1.0)
    };
    let source = Source { range: 99, pitch: false, amp: false, bias: false };
    let wobble = |x: &[f32]| {
        let l: Vec<f32> = x[4800..].chunks(480).map(|c| db(rms(c))).collect();
        l.iter().copied().fold(f32::MIN, f32::max) - l.iter().copied().fold(f32::MAX, f32::min)
    };
    let amp = Source { amp: true, ..source };
    assert!(wobble(&with(amp, 0.0, 0)) < 0.5);
    assert!(wobble(&with(amp, 1.0, 0)) > 20.0);
    let bias = Source { bias: true, ..source };
    assert!(db(rms(&with(bias, 1.0, 0)[4800..])) - db(rms(&with(bias, 0.0, 0)[4800..])) > 30.0);
    let pitch = Source { pitch: true, ..source };
    let spread = |x: &[f32]| x[4800..].chunks(2400).map(hertz).fold(0.0, f32::max) / 440.0;
    assert!(spread(&with(pitch, 0.0, 0)) < 1.01 && spread(&with(pitch, 1.0, 0)) > 1.5);
}

#[test]
fn portamento_glides_from_the_last_key_unless_its_pedal_is_up() {
    let p = Patch { porta_time: 60, ..sine() };
    let second = |pedal: bool, glissando| {
        let p = Patch { glissando, ..p };
        let mut s = Fm::new(RATE);
        if !pedal { s.express(Expression::Portamento, 0.0) }
        s.note_on(57, 0.8, &p);
        run(&mut s, &p, 0.1);
        s.note_off(57, &p);
        run(&mut s, &p, 0.1);
        s.note_on(81, 0.8, &p);
        run(&mut s, &p, 6.0)
    };
    let x = second(true, false);
    assert!(hertz(&x[1000..4000]) < 500.0, "it starts below: {}", hertz(&x[1000..4000]));
    assert!((hertz(&x[250000..]) / 880.0 - 1.0).abs() < 2e-3, "and arrives");
    assert!((hertz(&second(false, false)[1000..4000]) / 880.0 - 1.0).abs() < 5e-3);
    let x = second(true, true);
    for c in x[..200000].chunks(4000).filter(|c| c.len() == 4000) {
        // whole keys, but for the chunks that hold a step
        let k = 12.0 * (hertz(c) / 440.0).log2();
        assert!((-12.5..12.5).contains(&k));
    }
}

#[test]
fn mono_plays_one_note_and_the_first_two_keys_choose_which() {
    let p = Patch { mono: true, ..sine() };
    let mut s = Fm::new(RATE);
    let mut c = Control::default();
    c.set(&p);
    assert!(c.mono_on(60, &p));
    assert!(!c.mono_on(64, &p), "legato");
    c.mono_on(62, &p);
    assert_eq!(c.current(), 64, "going up, the highest counts");
    assert!(!c.mono_off(64, &p));
    assert_eq!(c.current(), 62);
    c.clear();
    c.mono_on(60, &p);
    c.mono_on(55, &p);
    c.mono_on(58, &p);
    assert_eq!(c.current(), 55, "going down, the lowest");
    c.mono_pedal(true);
    for k in [55, 58] { assert!(!c.mono_off(k, &p)) }
    assert!(!c.mono_off(60, &p), "the pedal holds it");
    assert!(c.mono_pedal(false));

    for k in [60, 64, 67] { s.note_on(k, 0.8, &p) }
    let x = run(&mut s, &p, 0.4);
    assert_eq!(s.sounding(), 1 << 67);
    assert!(cents(&x[4800..], synth_dsp::note_hz(67.0)).abs() < 2.0);
    let p = Patch { mono: false, ..p };
    run(&mut s, &p, 0.5);
    assert!(s.silent(), "changing over lets go");
}

#[test]
fn sixteen_notes_and_then_the_oldest_makes_way() {
    let p = sine();
    let mut s = Fm::new(RATE);
    for k in 40..56 { s.note_on(k, 0.8, &p) }
    assert_eq!(s.sounding().count_ones(), 16);
    s.note_on(70, 0.8, &p);
    assert_eq!((s.sounding().count_ones(), s.sounding() >> 40 & 1, s.sounding() >> 70 & 1), (16, 0, 1));
}

#[test]
fn the_original_mode_is_grainy_and_the_clean_one_is_not() {
    // a quiet sine: what is left after it is taken away
    let left = |clean| {
        let mut p = Patch { clean, ..sine() };
        p.ops[0].level = 40;
        let x = &note(&p, 69, 1.0, 1.2)[9600..9600 + 48000];
        let (mut re, mut im) = (0.0f64, 0.0f64);
        let hz = hertz(x) as f64;
        let w = std::f64::consts::TAU * hz / RATE as f64;
        for (i, v) in x.iter().enumerate() {
            re += *v as f64 * (w * i as f64).cos();
            im += *v as f64 * (w * i as f64).sin();
        }
        let tone = 2.0 * (re * re + im * im) / (x.len() as f64).powi(2);
        let all = x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len() as f64;
        10.0 * ((all - tone).max(1e-16) / all).log10()
    };
    let (original, clean) = (left(false), left(true));
    assert!(original > clean + 10.0, "{original} {clean}");
}

#[test]
fn levels_stay_within_the_envelopes_range() {
    let mut o = operator(99);
    for (level, scale) in [(99, 3), (0, 0), (50, 2)] {
        (o.level, o.curves, o.depths) = (level, [scale; 2], [99; 2]);
        for key in [-24, 0, 60, 151] {
            for v in [1, 64, 127] {
                let s = shape(&o, key, v);
                assert!(s.levels.iter().all(|l| (Envelope::FLOOR..=Envelope::TOP).contains(l)) && s.rates.iter().all(|r| *r < 64));
            }
        }
    }
    assert_eq!(STEPS, 256);
}

#[test]
fn both_modes_come_as_late_as_the_host_is_told() {
    for sr in [44100.0, 96000.0, 192000.0] {
        let start = |clean| {
            let mut s = Fm::new(sr);
            let p = Patch { clean, ..sine() };
            s.note_on(100, 1.0, &p);
            let (mut l, mut r) = ([0.0; 512], [0.0; 512]);
            s.render(&p, &mut l, &mut r);
            let top = l.iter().fold(0.0f32, |a, x| a.max(x.abs()));
            (l.iter().position(|x| x.abs() > top * 0.3).unwrap() as f32, s.latency(&p))
        };
        let (original, clean) = (start(false), start(true));
        assert!((original.0 - clean.0).abs() <= 3.0 * sr / 48000.0, "{sr}: {original:?} {clean:?}");
        // the note's own attack takes half a millisecond
        assert!((0.0..0.0006 * sr).contains(&(original.0 - original.1)), "{sr}: {original:?}");
    }
}
