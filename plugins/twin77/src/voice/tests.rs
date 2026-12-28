use super::*;
use std::f64::consts::TAU;

const SR: f32 = 48000.0;

/// A saw through open filters, at full level at once, with no touch.
fn open() -> Tone {
    let mut t = Tone([0.0; Tone::LEN]);
    for (i, v) in [(at::SAW, 1.0), (at::LPF, 10.0), (at::VCF, 10.0), (at::S, 10.0), (at::LEVEL, 10.0)] { t.0[i] = v }
    t
}
fn with(sliders: &[(usize, f32)]) -> Tone {
    let mut t = open();
    for (i, v) in sliders { t.0[*i] = *v }
    t
}
/// Layer I alone and nothing else on.
fn plain(tone: Tone) -> Patch {
    Patch {
        tones: [tone, open()], tune_cents: 0.0, detune_cents: 0.0, feet: [1.0; 2], ring_a: 0.0, ring_d: 0.5, ring_depth: 0.0, ring_speed: 0.5, ring_mod: 0.0,
        sub: Some(LfoShape::Sine), sub_speed: 0.5, sub_vco: 0.0, sub_vcf: 0.0, sub_vca: 0.0, mix: 0.0, brilliance: 0.0, resonance: 0.0,
        pitchbend: 0.0, after_speed: 0.0, after_vco: 0.0, after_vcf: 0.0, key_bril: [0.0; 2], key_level: [0.0; 2], volume: 1.0, wah: false,
        sustain: 0.0, glide: 0.0, foot_sustain: false, foot_glide: false, one_tail: false, glissando: false, trem_on: false, trem_fast: false,
        trem_speed: 0.5, trem_depth: 0.0, spread: 0.0, bend_range: 2.0,
    }
}
/// The sine alone, which no filter touches.
fn sine() -> Patch { plain(with(&[(at::SAW, 0.0), (at::SINE, 10.0)])) }

fn render(s: &mut Poly, p: &Patch, secs: f32) -> [Vec<f32>; 2] {
    let n = (s.sr * secs) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    l.chunks_mut(32).zip(r.chunks_mut(32)).for_each(|(l, r)| s.render(p, l, r));
    [l, r]
}
fn left(s: &mut Poly, p: &Patch, secs: f32) -> Vec<f32> {
    let [l, _] = render(s, p, secs);
    l
}
fn play(p: &Patch, note: u8, velocity: f32, secs: f32) -> Vec<f32> {
    let mut s = Poly::new(SR);
    s.note_on(note, velocity, p);
    left(&mut s, p, secs)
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
fn cents(f: f64, of: f64) -> f64 { 1200.0 * (f / of).log2() }
fn peak_hz(x: &[f32], around: f64, cents: i32) -> f64 {
    let f = |c: i32| around * 2f64.powf(c as f64 / 1200.0);
    let best = |c: &mut dyn Iterator<Item = i32>| c.max_by(|a, b| level(x, f(*a)).total_cmp(&level(x, f(*b)))).unwrap();
    let near = best(&mut (-cents..=cents).step_by(8));
    f(best(&mut (near - 8..=near + 8)))
}
fn rms(x: &[f32]) -> f32 { (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt() }
fn db(ratio: f32) -> f32 { 20.0 * ratio.log10() }
/// The 20th harmonic against the first.
fn bright(x: &[f32], hz: f64) -> f32 { db((level(x, 20.0 * hz) / level(x, hz)) as f32) }

#[test]
fn both_layers_play_in_tune_in_every_footage() {
    for (note, feet, want) in [(69, 1.0, 440.0), (69, 0.5, 220.0), (60, 1.5, 392.44), (36, 1.0, 65.406), (84, 4.0, 4186.0)] {
        for mix in [0.0, 1.0] {
            let p = Patch { feet: [feet; 2], mix, ..plain(open()) };
            let f = peak_hz(&play(&p, note, 1.0, 1.2)[9600..], want, 40);
            assert!(cents(f, want).abs() < 1.5, "{note} at {feet}: {f}");
        }
    }
    let p = Patch { mix: 1.0, detune_cents: 100.0, tune_cents: -500.0, ..plain(open()) };
    let f = peak_hz(&play(&p, 69, 1.0, 1.2)[9600..], 349.23, 40);
    assert!(cents(f, 349.23).abs() < 1.5, "{f}");
}

#[test]
fn the_voices_drift_apart_as_far_as_the_spread_says() {
    let apart = |spread: f32| {
        let mut s = Poly::new(SR);
        let p = Patch { spread, ..sine() };
        let f: Vec<f64> = (0..8).map(|_| {
            s.note_on(69, 1.0, &p);
            // the same key would go back to its own voice
            s.alloc.clear();
            let v = s.voices.iter().position(|v| v.gate).unwrap();
            let x = left(&mut s, &p, 0.6);
            s.voices[v].release();
            left(&mut s, &p, 0.05);
            s.alloc.on(1);
            cents(peak_hz(&x[9600..], 440.0, 24), 440.0)
        }).collect();
        f.iter().fold(f64::MIN, |a, b| a.max(*b)) - f.iter().fold(f64::MAX, |a, b| a.min(*b))
    };
    assert!(apart(0.0) < 1.1);
    assert!((3.0..24.0).contains(&apart(1.0)), "{}", apart(1.0));
}

#[test]
fn velocity_makes_a_note_louder_and_brighter_only_as_far_as_its_sliders_say() {
    let none = plain(with(&[(at::LPF, 4.0)]));
    assert_eq!(play(&none, 60, 0.1, 0.2), play(&none, 60, 1.0, 0.2));
    let run = |slider| [0.1, 1.0].map(|v| play(&plain(with(&[(at::LPF, 4.0), (slider, 10.0)])), 60, v, 0.3));
    let [soft, hard] = run(at::INIT_LEVEL);
    let (a, b) = (level(&soft[4800..], 261.63), level(&hard[4800..], 261.63));
    // 1 + 1.33 of the level against 1 + 0.133, a little less as the held velocity leaks away
    assert!((db((b / a) as f32) - 6.0).abs() < 0.8, "{} dB", db((b / a) as f32));
    let [soft, hard] = run(at::INIT_BRIL);
    // the 20th harmonic comes back by 11 dB, and the high-pass's peak lifts the first by 4
    let more = bright(&hard[4800..], 261.63) - bright(&soft[4800..], 261.63);
    assert!((more - 6.9).abs() < 0.5, "{more} dB");
}

#[test]
fn pressure_reaches_only_its_own_key_and_the_channel_or_the_wheel_every_one() {
    let p = plain(with(&[(at::LEVEL, 2.0), (at::AFTER_LEVEL, 10.0)]));
    let gains = |how: &dyn Fn(&mut Poly)| {
        let mut s = Poly::new(SR);
        for n in [60, 67] { s.note_on(n, 0.8, &p) }
        let before = left(&mut s, &p, 0.5);
        how(&mut s);
        let after = left(&mut s, &p, 1.0);
        [261.626, 391.995].map(|hz| db((level(&after[24000..], hz) / level(&before[4800..], hz)) as f32))
    };
    let full = db((0.2 + TOUCH_LEVEL) / 0.2);
    let [one, other] = gains(&|s| s.press(67, 1.0));
    assert!(one.abs() < 0.3 && (other - full).abs() < 0.3, "{one} {other}");
    for how in [&(|s: &mut Poly| s.express(Expression::Pressure, 1.0)) as &dyn Fn(&mut Poly), &|s| s.wheel(1.0)] {
        for g in gains(how) { assert!((g - full).abs() < 0.3, "{g}") }
    }
}

#[test]
fn pressure_comes_in_softly_and_ends_with_the_key() {
    let p = Patch { sustain: 0.8, ..plain(with(&[(at::LEVEL, 0.0), (at::AFTER_LEVEL, 10.0)])) };
    let mut s = Poly::new(SR);
    s.note_on(60, 1.0, &p);
    s.press(60, 1.0);
    let x = left(&mut s, &p, 0.6);
    let part = rms(&x[4320..5280]) / rms(&x[27000..]);
    assert!((part - 0.63).abs() < 0.04, "after 100 ms: {part}");
    s.note_off(60, &p);
    let x = left(&mut s, &p, 1.0);
    assert!(rms(&x[43200..]) < 0.01 * rms(&x[..480]));
    // a new note on the same key starts without it
    s.note_on(60, 1.0, &p);
    assert_eq!(s.keys[60], 0.0);
}

#[test]
fn pressure_brings_in_vibrato_and_speeds_it_up() {
    let p = Patch { after_vco: 1.0, after_speed: 1.0, sub_speed: 0.0, ..sine() };
    // turns of the pitch, from the length of each cycle
    let run = |pressure: f32| {
        let mut s = Poly::new(SR);
        s.note_on(69, 1.0, &p);
        s.press(69, pressure);
        let x = left(&mut s, &p, 2.0);
        let rises: Vec<f32> = (24000..x.len()).filter(|i| x[i - 1] < 0.0 && x[*i] >= 0.0).map(|i| i as f32 - x[i] / (x[i] - x[i - 1])).collect();
        let hz: Vec<f32> = rises.windows(2).map(|w| SR / (w[1] - w[0])).collect();
        let (lo, hi) = (hz.iter().fold(f32::MAX, |a, b| a.min(*b)), hz.iter().fold(0.0f32, |a, b| a.max(*b)));
        let turns = hz.windows(2).filter(|w| w[0] < 440.0 && w[1] >= 440.0).count() as f32 / 1.5;
        ((hi - lo) / 880.0, turns)
    };
    assert!(run(0.0).0 < 0.001);
    let ((d1, t1), (d2, t2)) = (run(0.5), run(1.0));
    assert!((d1 - AFTER_VCO / 2.0).abs() < 0.004 && (d2 - AFTER_VCO).abs() < 0.006, "{d1} {d2}");
    assert!((t1 - 0.8 * (AFTER_SPEED / 2.0).exp2()).abs() < 0.8 && (t2 - 0.8 * AFTER_SPEED.exp2()).abs() < 1.0, "{t1} {t2} Hz");
}

#[test]
fn a_voice_that_has_ended_leaves_nothing_to_the_next_note() {
    // a pressed key let go no longer speeds up the sub oscillator, although its voice stopped before the pressure had died away
    let p = Patch { after_speed: 1.0, one_tail: true, sustain: 0.01, ..plain(with(&[(at::R, 0.0)])) };
    let mut s = Poly::new(SR);
    s.note_on(60, 1.0, &p);
    s.press(60, 1.0);
    s.ribbon(Some(0.2));
    s.ribbon(Some(0.5));
    render(&mut s, &p, 0.5);
    s.note_off(60, &p);
    render(&mut s, &p, 1.0);
    assert!(!s.voices[0].active() && s.voices[0].pressed < 0.01, "{}", s.voices[0].pressed);
    // nor does the ribbon's last place come back when the voice does
    s.ribbon(None);
    for n in 61..69 {
        s.note_on(n, 1.0, &p);
        assert!(s.voices.iter().filter(|v| v.gate).all(|v| v.ribbon == 1.0));
    }
}

#[test]
fn a_struck_key_bends_up_to_its_pitch() {
    let p = Patch { pitchbend: 1.0, ..sine() };
    let x = play(&p, 81, 1.0, 1.0);
    let early = peak_hz(&x[200..1400], 800.0, 400);
    assert!((620.0..760.0).contains(&early), "{early}");
    assert!(cents(peak_hz(&x[24000..], 880.0, 24), 880.0).abs() < 1.5);
}

#[test]
fn the_sine_goes_round_the_filters() {
    let shut = [(at::LPF, 0.0), (at::HPF, 10.0)];
    let x = play(&plain(with(&shut)), 60, 1.0, 0.5);
    let y = play(&plain(with(&[shut[0], shut[1], (at::SINE, 10.0)])), 60, 1.0, 0.5);
    assert!(db(rms(&x) / rms(&y)) < -40.0, "{}", db(rms(&x) / rms(&y)));
    // as in the recordings: some 2nd and 3rd harmonic, and little else
    let part = |k: f64| db((level(&y[9600..], k * 261.626) / level(&y[9600..], 261.626)) as f32);
    assert!((part(2.0) + 33.0).abs() < 0.5 && (part(3.0) + 27.0).abs() < 0.5 && part(4.0) < -60.0, "{} {} {}", part(2.0), part(3.0), part(4.0));
}

#[test]
fn the_filters_follow_the_keys_and_stand_where_the_sliders_say() {
    // the response at the cutoff is the filter's peak, 1.58 with the slider at 0 and the lever at rest
    for (note, f0) in [(36u8, 65.406f64), (60, 261.63)] {
        let hz = lpf_hz(5.0) as f64 * f0 / 65.406;
        let k = (hz / f0).round();
        let gain = |t: Tone| level(&play(&plain(t), note, 1.0, 0.6)[4800..], k * f0);
        let g = db((gain(with(&[(at::LPF, 5.0)])) / gain(open())) as f32);
        assert!((g - 4.0).abs() < 1.2, "low-pass at {note}: {g} dB");
        let hz = hpf_hz(6.0) as f64 * f0 / 65.406;
        let k = (hz / f0).round();
        let gain = |t: Tone| level(&play(&plain(t), note, 1.0, 0.6)[4800..], k * f0);
        let g = db((gain(with(&[(at::HPF, 6.0)])) / gain(open())) as f32);
        assert!((g - 4.0).abs() < 1.2, "high-pass at {note}: {g} dB");
    }
}

#[test]
fn the_lever_and_the_slider_share_the_resonance() {
    for (slider, lever, want) in [(1.0, 0.0, 5.0), (0.0, 0.0, 1.58), (0.0, 1.0, 2.81), (1.0, -1.0, 2.81), (0.0, -1.0, 0.89), (1.0, 1.0, 5.0)] {
        assert!((q(slider, lever) - want).abs() < 0.01, "{slider} {lever}: {}", q(slider, lever));
    }
}

#[test]
fn full_modulation_takes_the_pulse_from_a_tenth_to_nine_tenths() {
    let p = plain(with(&[(at::SAW, 0.0), (at::SQUARE, 1.0), (at::PWM, 10.0), (at::SPEED, 3.0)]));
    let x = play(&p, 60, 1.0, 1.5);
    // a pulse of width w is high for that share of each cycle
    let widths: Vec<f32> = x[9600..].chunks(1835).filter(|c| c.len() == 1835).map(|c| {
        let mid = 0.5 * (c.iter().fold(f32::MIN, |a, b| a.max(*b)) + c.iter().fold(f32::MAX, |a, b| a.min(*b)));
        c.iter().filter(|v| **v > mid).count() as f32 / 1835.0
    }).collect();
    let (lo, hi) = (widths.iter().fold(1.0f32, |a, b| a.min(*b)), widths.iter().fold(0.0f32, |a, b| a.max(*b)));
    assert!((lo - 0.1).abs() < 0.05 && (hi - 0.9).abs() < 0.05, "{lo} to {hi}");
}

#[test]
fn the_noise_is_darker_than_white() {
    let x = play(&plain(with(&[(at::SAW, 0.0), (at::NOISE, 10.0)])), 36, 1.0, 8.0);
    // power in half an octave, over its width
    let band = |hz: f64| {
        let n = 200;
        let sum: f64 = (0..n).map(|i| level(&x[9600..], hz * 2f64.powf(0.5 * i as f64 / n as f64 - 0.25)).powi(2)).sum();
        db((sum / n as f64).sqrt() as f32)
    };
    let one = band(1000.0);
    for (hz, want) in [(200.0, 7.6), (400.0, 4.1), (3200.0, -3.6)] {
        assert!((band(hz) - one - want).abs() < 1.7, "{hz} Hz: {}", band(hz) - one);
    }
}

#[test]
fn the_amplifiers_decay_ends_after_its_time_and_a_new_note_starts_from_nothing() {
    let p = plain(with(&[(at::SAW, 0.0), (at::SINE, 10.0), (at::D, 6.0), (at::S, 0.0)]));
    let mut s = Poly::new(SR);
    s.note_on(69, 1.0, &p);
    let x = left(&mut s, &p, 1.0);
    let t = fall_s(6.0);
    let at = |part: f32| rms(&x[(part * t * SR) as usize..][..480]) / rms(&x[96..576]);
    // 1.155 exp(-2 t) - 0.155
    assert!((at(0.25) - 0.56).abs() < 0.03 && (at(0.5) - 0.27).abs() < 0.02 && at(1.03) < 1e-4, "{} {} {}", at(0.25), at(0.5), at(1.03));
    s.note_on(69, 1.0, &p);
    assert!(s.voices.iter().flat_map(|v| &v.layers).all(|l| l.env.stage().0 >= 0.0));
}

#[test]
fn a_sustain_is_what_its_slider_says_but_low_ones_sink() {
    for (slider, want) in [(8.0, 0.8), (2.0, 0.2), (1.0, 0.045), (0.5, 0.0)] {
        let tone = with(&[(at::SAW, 0.0), (at::SINE, 10.0), (at::D, 3.0), (at::S, slider)]);
        let x = play(&plain(tone), 69, 1.0, 0.6);
        let full = play(&sine(), 69, 1.0, 0.6);
        let got = rms(&x[24000..]) / rms(&full[24000..]);
        assert!((got - want).abs() < 0.003, "{slider}: {got}");
    }
}

#[test]
fn the_voices_differ_in_level_by_the_spread() {
    let run = |spread: f32| {
        let p = Patch { spread, ..sine() };
        let mut s = Poly::new(SR);
        let l: Vec<f32> = (60..68).map(|n| {
            s.note_on(n, 1.0, &p);
            let x = left(&mut s, &p, 0.3);
            s.voices.iter_mut().for_each(Voice::release);
            left(&mut s, &p, 0.1);
            db(rms(&x[4800..]))
        }).collect();
        l.iter().fold(f32::MIN, |a, b| a.max(*b)) - l.iter().fold(f32::MAX, |a, b| a.min(*b))
    };
    assert!(run(0.0) < 0.05 && (1.5..=2.0 * SPREAD_DB).contains(&run(1.0)), "{} {}", run(0.0), run(1.0));
}

#[test]
fn the_filter_envelope_starts_low_goes_over_the_top_and_settles() {
    let p = plain(with(&[(at::LPF, 4.0), (at::F_INITIAL, 10.0), (at::F_PEAK, 10.0), (at::F_A, 8.0), (at::F_D, 8.0)]));
    let x = play(&p, 48, 1.0, 5.0);
    let b = |s: f32| bright(&x[(s * SR) as usize..][..4800], 130.81);
    let (first, top, last) = (b(0.0), b(0.24), b(4.5));
    assert!(first < last - 6.0 && top > last + 15.0, "{first} {top} {last}");
}

#[test]
fn eight_notes_sound_and_a_ninth_takes_the_oldest() {
    let (mut s, p) = (Poly::new(SR), plain(open()));
    for n in 60..68 { s.note_on(n, 1.0, &p) }
    left(&mut s, &p, 0.05);
    assert_eq!(s.sounding(), 0xff << 60);
    s.note_on(72, 1.0, &p);
    assert_eq!(s.sounding(), 0xfe << 60 | 1 << 72);
    s.all_off();
    left(&mut s, &p, 0.3);
    assert!(s.silent());
}

#[test]
fn the_ribbon_counts_from_where_it_is_touched_and_moves_only_held_notes() {
    let p = Patch { sustain: 1.0, ..sine() };
    for (one_tail, tail) in [(false, 440.0), (true, 440.0 * 1.28)] {
        let p = Patch { one_tail, ..p };
        let mut s = Poly::new(SR);
        s.note_on(69, 1.0, &p);
        s.ribbon(Some(0.4));
        assert!(cents(peak_hz(&left(&mut s, &p, 0.5)[4800..], 440.0, 24), 440.0).abs() < 1.5);
        s.ribbon(Some(0.5));
        assert!(cents(peak_hz(&left(&mut s, &p, 0.5)[4800..], 563.2, 24), 440.0 * 1.28).abs() < 1.5);
        s.note_off(69, &p);
        assert!(cents(peak_hz(&left(&mut s, &p, 0.5)[4800..], tail, 24), tail).abs() < 1.5);
        s.ribbon(None);
        assert!(cents(peak_hz(&left(&mut s, &p, 0.5)[4800..], 440.0, 24), 440.0).abs() < 1.5);
    }
    // all the way down it stops
    let mut s = Poly::new(SR);
    s.note_on(69, 1.0, &p);
    s.ribbon(Some(0.9));
    s.ribbon(Some(0.2));
    let x = left(&mut s, &p, 1.0);
    assert!(x[24000..].windows(2).all(|w| (w[1] - w[0]).abs() < 1e-3));
}

#[test]
fn the_ring_modulator_leaves_sum_and_difference() {
    let p = Patch { ring_mod: 1.0, ring_speed: 0.7, ..sine() };
    let x = play(&p, 81, 1.0, 1.0);
    let c = ring_hz(0.7) as f64;
    let x = &x[9600..];
    for hz in [880.0 - c, 880.0 + c] { assert!(level(x, hz) > 20.0 * level(x, 880.0)) }
}

#[test]
fn the_ring_modulators_envelope_waits_until_every_key_is_up() {
    let p = Patch { ring_depth: 1.0, ..sine() };
    let mut s = Poly::new(SR);
    let swept = |s: &mut Poly, secs| { left(s, &p, secs); s.ring_env.next(&Adsr { attack_s: 1.0, decay_s: 100.0, sustain: 0.0, release_s: 1.0 }, SR) };
    s.note_on(60, 1.0, &p);
    assert!(swept(&mut s, 0.02) > 0.5);
    assert!(swept(&mut s, 1.0) < 0.01);
    s.note_on(64, 1.0, &p);
    assert!(swept(&mut s, 0.02) < 0.01, "another key adds no sweep");
    s.note_off(60, &p);
    s.note_off(64, &p);
    s.note_on(60, 1.0, &p);
    assert!(swept(&mut s, 0.02) > 0.5);
}

#[test]
fn a_new_note_ends_the_tails_in_the_second_sustain_mode_only() {
    for (one_tail, rings) in [(false, true), (true, false)] {
        let p = Patch { sustain: 0.9, one_tail, ..sine() };
        let mut s = Poly::new(SR);
        s.note_on(60, 1.0, &p);
        left(&mut s, &p, 0.1);
        s.note_off(60, &p);
        left(&mut s, &p, 0.1);
        s.note_on(69, 1.0, &p);
        let x = left(&mut s, &p, 0.5);
        assert_eq!(level(&x[4800..], 261.63) > 0.1 * level(&x[4800..], 440.0), rings);
    }
}

#[test]
fn the_foot_switch_works_what_it_is_given_and_otherwise_holds_notes() {
    let p = Patch { sustain: 0.8, ..sine() };
    let tail = |p: &Patch, down: bool| {
        let mut s = Poly::new(SR);
        s.pedal(down, p);
        s.note_on(60, 1.0, p);
        left(&mut s, p, 0.1);
        s.note_off(60, p);
        let held = s.sounding() != 0;
        (held, rms(&left(&mut s, p, 0.3)[4800..]) > 0.01)
    };
    assert_eq!([tail(&p, false), tail(&p, true)], [(false, true), (true, true)]);
    let p = Patch { foot_sustain: true, ..p };
    assert_eq!([tail(&p, false), tail(&p, true)], [(false, false), (false, true)]);
}

#[test]
fn a_glide_takes_its_time_for_every_semitone_and_a_glissando_stops_at_each() {
    for glissando in [false, true] {
        let p = Patch { glide: 1.0, glissando, ..sine() };
        let mut s = Poly::new(SR);
        s.note_on(60, 1.0, &p);
        left(&mut s, &p, 0.1);
        s.note_off(60, &p);
        left(&mut s, &p, 0.1);
        s.note_on(72, 1.0, &p);
        // from half a semitone before to half after, at 170 ms a semitone
        left(&mut s, &p, 0.17 * 1.5);
        let v = s.voices.iter().find(|v| v.gate).unwrap();
        assert!((v.note - 61.5).abs() < 0.01, "{}", v.note);
        let hz = note_hz(62.0) as f64;
        let x = left(&mut s, &p, 0.17);
        let [first, second] = [&x[..4000], &x[4000..8000]].map(|x| cents(peak_hz(x, hz, 60), hz));
        assert_eq!(second - first > 30.0, !glissando, "{first} {second}");
        let x = left(&mut s, &p, 2.5);
        assert!(cents(peak_hz(&x[96000..], 523.25, 24), 523.25).abs() < 1.5);
    }
}

#[test]
fn the_ends_of_the_keyboard_are_set_apart() {
    let p = Patch { key_level: [1.0, -1.0], ..sine() };
    let l = |n| rms(&play(&p, n, 1.0, 0.3)[4800..]) / rms(&play(&sine(), n, 1.0, 0.3)[4800..]);
    assert!((l(40) - 1.0 - KEY_LEVEL).abs() < 0.02 && (l(66) - 1.0).abs() < 0.01 && (l(90) - 1.0 + KEY_LEVEL).abs() < 0.02, "{} {} {}", l(40), l(66), l(90));
}

#[test]
fn the_expression_pedal_at_rest_changes_nothing_and_wah_darkens() {
    let p = plain(with(&[(at::LPF, 4.0)]));
    let run = |p: &Patch, v: f32| {
        let mut s = Poly::new(SR);
        s.express(Expression::Pedal, v);
        s.note_on(48, 1.0, p);
        left(&mut s, p, 0.4)
    };
    let wah = Patch { wah: true, ..p };
    assert_eq!(run(&p, 1.0), run(&wah, 1.0));
    let (a, b) = (run(&p, 0.5), run(&wah, 0.5));
    assert!((db(rms(&a) / rms(&run(&p, 1.0))) + 12.0).abs() < 0.3);
    assert!(bright(&b[4800..], 130.81) < bright(&a[4800..], 130.81) - 10.0);
}

#[test]
fn nothing_blows_up_whatever_is_played() {
    let mut n = Noise::new(77);
    let mut r = || 0.5 + 0.5 * n.next();
    let mut s = Poly::new(SR);
    for round in 0..60 {
        let mut tone = || { let mut t = Tone(std::array::from_fn(|_| 10.0 * r())); for i in [at::SQUARE, at::SAW] { t.0[i] = 1.0 } t };
        let tones = [tone(), tone()];
        let p = Patch {
            tones, mix: r(), brilliance: 2.0 * r() - 1.0, resonance: 2.0 * r() - 1.0, sub_vco: r(), sub_vcf: r(), sub_vca: r(), after_vcf: r(), after_vco: r(),
            ring_mod: r(), ring_depth: r(), ring_speed: r(), trem_on: true, trem_depth: r(), spread: r(), pitchbend: r(), sustain: r(), glide: r(), ..plain(open())
        };
        for _ in 0..4 {
            let k = (128.0 * r()) as u8;
            s.note_on(k, r(), &p);
            s.press(k, r());
        }
        s.ribbon((round % 3 > 0).then_some(r()));
        s.bend(2.0 * r() - 1.0);
        let [a, b] = render(&mut s, &p, 0.1);
        assert!(a.iter().chain(&b).all(|v| v.abs() <= 2.5));
        if round % 5 == 4 { s.all_off() }
    }
}

/// Everything that is not a harmonic of `f0`, relative to the strongest harmonic, below 16 kHz, in decibels.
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
    for (saw, square) in [(1.0, 0.0), (0.0, 1.0)] {
        for note in [84u8, 91, 96] {
            let p = plain(with(&[(at::SAW, saw), (at::SQUARE, square), (at::PW, 5.0)]));
            let f0 = 440.0 * 2f64.powf((note as f64 - 69.0) / 12.0);
            let a = worst_alias(&play(&p, note, 0.8, 0.6)[4800..24000], f0);
            println!("saw {saw}, square {square}, {note}: {a:.1} dB");
            assert!(a < -55.0, "{saw} {square} {note}: {a}");
        }
    }
}
