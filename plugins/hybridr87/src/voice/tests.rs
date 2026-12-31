use super::*;
use crate::values::{COUNT, about, partial, patch, start, tone};
use std::f64::consts::TAU;

const SR: f32 = 48000.0;

/// A new sound with these values changed: no effects, a slow bend, and the clean sound unless told otherwise.
fn with(change: &[(usize, f32)]) -> Patch {
    let base = [(patch(Pt::room_bal), 0.0), (patch(Pt::quality), 1.0), (partial(0, Pa::vel), 0.0), (partial(2, Pa::vel), 0.0), (partial(0, Pa::at5), 20.0)];
    Patch::from(|i| change.iter().chain(&base).find(|c| c.0 == i).map_or(start(i), |c| c.1))
}
fn render(s: &mut Hybrid, p: &Patch, secs: f32) -> [Vec<f32>; 2] {
    let n = (s.sample_rate * secs) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    l.chunks_mut(32).zip(r.chunks_mut(32)).for_each(|(l, r)| s.render(p, l, r));
    [l, r]
}
fn play(p: &Patch, note: u8, secs: f32) -> Vec<f32> {
    let mut s = Hybrid::new(SR);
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
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()
}
fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
fn at(x: &[f32], from: f32, to: f32) -> &[f32] {
    &x[(from * SR) as usize..(to * SR) as usize]
}
const C3: f64 = 261.6256;
fn hz(note: f64) -> f64 { 440.0 * ((note - 69.0) / 12.0).exp2() }
/// The strongest frequency near one.
fn pitch(x: &[f32], near: f64) -> f64 {
    (-300..=300).map(|c| near * (c as f64 / 1200.0 / 2.0).exp2()).max_by(|a, b| level(x, *a).total_cmp(&level(x, *b))).unwrap()
}

#[test]
fn a_new_sound_is_in_tune_in_both_settings() {
    for clean in [0.0, 1.0] {
        let p = with(&[(patch(Pt::quality), clean), (partial(0, Pa::cutoff), 55.0)]);
        for note in [36u8, 60, 84] {
            let x = play(&p, note, 1.0);
            let got = pitch(at(&x, 0.3, 1.0), hz(note as f64));
            assert!((1200.0 * (got / hz(note as f64)).log2()).abs() < 3.0, "{note}: {got}");
            assert!(x.iter().all(|x| x.abs() < 1.0));
        }
    }
}

#[test]
fn sampled_and_made_partials_are_in_tune_with_each_other() {
    // an organ loop
    let p = with(&[(tone(0, To::structure), 6.0), (partial(0, Pa::sound), 47.0)]);
    let x = play(&p, 60, 1.0);
    let got = pitch(at(&x, 0.3, 1.0), C3);
    assert!((1200.0 * (got / C3).log2()).abs() < 3.0, "{got}");
}

#[test]
fn both_settings_come_at_the_same_time_and_as_loud() {
    let heard = |clean| {
        let p = with(&[(patch(Pt::quality), clean)]);
        let mut s = Hybrid::new(SR);
        s.note_on(60, 1.0, &p);
        let [x, _] = render(&mut s, &p, 0.5);
        (x.iter().position(|x| x.abs() > 0.01).unwrap(), rms(&x[9600..]), s.latency(&p))
    };
    let ((a, la, da), (b, lb, dbb)) = (heard(0.0), heard(1.0));
    assert!(a.abs_diff(b) < 48, "{a} {b}");
    assert!((la / lb).log2().abs() < 0.1, "{la} {lb}");
    assert_eq!(da, dbb);
}

#[test]
fn the_level_envelope_goes_through_its_stages() {
    // up at once, down to 50 (18 dB), up to 80, and held at 60
    let p = with(&[
        (partial(0, Pa::cutoff), 50.0), (partial(0, Pa::at1), 0.0), (partial(0, Pa::al1), 100.0), (partial(0, Pa::at2), 40.0), (partial(0, Pa::al2), 50.0),
        (partial(0, Pa::at3), 40.0), (partial(0, Pa::al3), 80.0), (partial(0, Pa::at4), 40.0), (partial(0, Pa::asus), 60.0), (partial(0, Pa::at5), 40.0),
        (partial(0, Pa::wave), 0.0), (partial(0, Pa::width), 0.0),
    ]);
    // the times are 0.21 s each, and a rise from one level to another takes 0.6 of its own
    let t = law::seconds(40.0);
    let mut s = Hybrid::new(SR);
    s.note_on(60, 1.0, &p);
    let [mut x, _] = render(&mut s, &p, 1.0);
    s.note_off(60, &p);
    x.extend(&render(&mut s, &p, 0.5)[0]);
    let peak = |a: f32| at(&x, a, a + 0.005).iter().fold(0.0f32, |m, x| m.max(x.abs()));
    let full = peak(0.003);
    for (when, want) in [(t, 0.5f32), (1.6 * t, 0.8), (2.6 * t + 0.05, 0.6), (0.95, 0.6)] {
        let got = peak(when - 0.004) / full;
        assert!((got / want.powi(3)).log2().abs() < 0.25, "at {when} s: {got} not {}", want.powi(3));
    }
    assert!(peak(1.0 + t * 1.1) < 1e-3 && s.voices.iter().all(|v| !v.active));
}

#[test]
fn a_held_level_is_the_cube_of_its_setting() {
    for v in 0..=100 {
        let level = v as f32 / 100.0;
        let got = law::gain(law::height(level));
        assert!((got - level.powi(3)).abs() < 1e-5 * level + 1e-9, "{v}: {got}");
    }
}

/// Within 3 dB of the top after so many seconds, and dB a second after the key: as recorded with Spacious Sweep, Afterthought, Stereo Polysynth, JX Horns-Strings and Rich Brass.
#[test]
fn the_level_envelope_rises_and_falls_as_on_a_d_550() {
    let level = |x: &[f32]| -> Vec<f64> { x.chunks(480).map(|c| db(rms(c) as f64)).collect() };
    for (time, rise, fall) in [(50.0, 0.155, 0.0), (41.0, 0.075, 0.0), (52.0, 0.0, 94.0), (61.0, 0.0, 30.0), (54.0, 0.0, 72.0)] {
        let p = with(&[(partial(0, Pa::at1), if rise > 0.0 { time } else { 0.0 }), (partial(0, Pa::al1), 100.0), (partial(0, Pa::al2), 100.0), (partial(0, Pa::al3), 100.0), (partial(0, Pa::asus), 100.0), (partial(0, Pa::at5), time)]);
        let mut s = Hybrid::new(SR);
        s.note_on(60, 1.0, &p);
        let up = level(&render(&mut s, &p, 1.0)[0]);
        s.note_off(60, &p);
        let down = level(&render(&mut s, &p, 2.0)[0]);
        let (top, first) = (up[99], |x: &[f64], f: &dyn Fn(f64) -> bool| x.iter().position(|&y| f(y)).unwrap() as f64 * 0.01);
        if rise > 0.0 {
            let got = first(&up, &|y| y > top - 3.0);
            assert!((got / rise).log2().abs() < 0.35, "time {time}: up in {got:.3} s, not {rise}");
        } else {
            let at = |d: f64| first(&down, &|y| y < top - d);
            let [one, two] = [15.0 / (at(25.0) - at(10.0)), 15.0 / (at(40.0) - at(25.0))];
            assert!((one / two - 1.0).abs() < 0.2, "time {time}: {one:.0} and then {two:.0} dB/s");
            assert!((one / fall).log2().abs() < 0.4, "time {time}: {one:.0} dB/s, not {fall}");
        }
    }
}

#[test]
fn a_tone_that_ends_at_100_goes_on_after_the_key() {
    let p = with(&[(partial(0, Pa::aend), 1.0)]);
    let mut s = Hybrid::new(SR);
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 0.2);
    s.note_off(60, &p);
    let [x, _] = render(&mut s, &p, 2.0);
    assert!(rms(at(&x, 1.5, 2.0)) > 0.05);
    s.all_off();
    assert!(rms(&render(&mut s, &p, 0.1)[0][480..]) < 1e-3);
}

#[test]
fn the_pitch_envelope_moves_the_partials_that_let_it() {
    let env = [(tone(0, To::pl0), 50.0), (tone(0, To::pl1), 50.0), (tone(0, To::pl2), 50.0), (tone(0, To::psus), 50.0), (partial(0, Pa::cutoff), 55.0)];
    for (mode, want) in [(0.0, 60.0), (1.0, 72.0), (2.0, 48.0)] {
        let p = with(&[&env[..], &[(partial(0, Pa::env_mode), mode)]].concat());
        let x = play(&p, 60, 0.6);
        let got = pitch(at(&x, 0.2, 0.6), hz(want));
        assert!((1200.0 * (got / hz(want)).log2()).abs() < 5.0, "mode {mode}: {got}");
    }
}

#[test]
fn each_structure_hears_its_partials() {
    // a sine on the note and one an octave and a tritone up: only a ring modulator makes sums and differences
    let (low, high) = (C3, hz(78.0));
    let base = [
        (partial(0, Pa::cutoff), 50.0), (partial(1, Pa::on), 1.0), (partial(1, Pa::cutoff), 50.0), (partial(1, Pa::coarse), 54.0), (partial(0, Pa::wave), 0.0), (partial(1, Pa::wave), 0.0),
        (partial(1, Pa::cut_follow), 11.0), (partial(0, Pa::cut_follow), 11.0), (partial(0, Pa::width), 0.0), (partial(1, Pa::width), 0.0), (partial(1, Pa::cutoff), 62.0),
        // the plainest loop: mostly one sine
        (partial(0, Pa::sound), 50.0), (partial(1, Pa::sound), 50.0), (partial(0, Pa::level), 80.0), (partial(1, Pa::level), 80.0),
    ];
    for n in 1..=7 {
        let p = with(&[&base[..], &[(tone(0, To::structure), n as f32)]].concat());
        let x = play(&p, 60, 1.0);
        let x = at(&x, 0.3, 1.0);
        let (own, second, sum, difference) = (level(x, low), level(x, high), level(x, high + low), level(x, high - low));
        assert!(own > 0.0025, "structure {n}: {own}");
        if structure(n as f32).1 {
            assert!(sum > 0.00125 && difference > 0.00125 && second < 0.25 * sum, "structure {n}: {sum} {difference} {second}");
        } else {
            assert!(second > 0.0025 && sum < 0.02 * second, "structure {n}: {second} {difference}");
        }
    }
    // which of them play sounds
    let kinds: Vec<_> = (1..=7).map(|n| structure(n as f32).0).collect();
    assert_eq!(kinds, [[false; 2], [false; 2], [true, false], [true, false], [false, true], [true; 2], [true; 2]]);
}

#[test]
fn ring_modulation_needs_both_and_follows_the_first_partials_levels() {
    let ring = |on| with(&[(tone(0, To::structure), 2.0), (partial(1, Pa::on), on), (tone(0, To::part_bal), 100.0), (partial(1, Pa::coarse), 43.0)]);
    assert!(rms(&play(&ring(0.0), 60, 0.3)[4800..]) < 1e-5, "without a second partial nothing comes out");
    assert!(rms(&play(&ring(1.0), 60, 0.3)[4800..]) > 0.0025);
}

#[test]
fn the_filter_opens_with_its_envelope_velocity_and_keys() {
    let bright = |change: &[(usize, f32)], note: u8, velocity: f32| {
        let p = with(&[change, &[(partial(0, Pa::cutoff), 40.0), (partial(0, Pa::wave), 0.0), (partial(0, Pa::width), 0.0)]].concat());
        let mut s = Hybrid::new(SR);
        s.note_on(note, velocity, &p);
        let [x, _] = render(&mut s, &p, 0.5);
        let f = hz(note as f64);
        db(level(&x[9600..], 9.0 * f) / level(&x[9600..], f))
    };
    let shut = bright(&[], 60, 1.0);
    let env = [(partial(0, Pa::cut_env), 60.0)];
    assert!(shut < -45.0 && bright(&env, 60, 1.0) > -25.0, "{shut} {}", bright(&env, 60, 1.0));
    // less of it, so that the strongest key leaves the harmonic at the edge
    let env = [(partial(0, Pa::cut_env), 40.0)];
    let soft = [env[0], (partial(0, Pa::cut_vel), 100.0)];
    assert!(bright(&soft, 60, 0.2) < bright(&soft, 60, 1.0) - 10.0);
    // in the middle of its strength a key opens it as far whatever the setting
    assert!((bright(&soft, 60, 0.5) - bright(&env, 60, 1.0)).abs() < 0.5);
    // full keyfollow keeps a sound alike over the keys
    let along = [env[0], (partial(0, Pa::cut_follow), 11.0)];
    assert!((bright(&along, 72, 1.0) - bright(&along, 48, 1.0)).abs() < 3.0);
}

#[test]
fn two_tones_sound_together_apart_or_either_side_of_a_key() {
    // the lower tone is a fifth up, so that it can be told
    let p = |mode: f32| with(&[
        (patch(Pt::key_mode), mode), (partial(0, Pa::cutoff), 50.0), (partial(2, Pa::cutoff), 50.0), (partial(2, Pa::coarse), 43.0),
        (partial(0, Pa::width), 60.0), (partial(2, Pa::width), 60.0), (partial(0, Pa::cut_follow), 11.0), (partial(2, Pa::cut_follow), 11.0),
    ]);
    let hears = |mode, note: u8| {
        let x = play(&p(mode), note, 0.6);
        let x = at(&x, 0.2, 0.6);
        [level(x, hz(note as f64)) > 0.006, level(x, hz(note as f64 + 7.0)) > 0.006]
    };
    assert_eq!(hears(0.0, 60), [true, false]);
    assert_eq!(hears(1.0, 60), [true, true]);
    // split at C3, where the upper tone begins
    assert_eq!([hears(2.0, 60), hears(2.0, 59)], [[true, false], [false, true]]);
}

#[test]
fn whole_has_sixteen_voices_and_dual_eight_and_the_oldest_makes_room() {
    for (mode, most) in [(0.0, 16), (1.0, 8)] {
        let p = with(&[(patch(Pt::key_mode), mode)]);
        let mut s = Hybrid::new(SR);
        for n in 0..20 { s.note_on(40 + n, 0.8, &p); render(&mut s, &p, 0.01); }
        render(&mut s, &p, 0.05);
        assert_eq!(s.voices.iter().filter(|v| v.active && v.tone == 0).count(), most);
        assert_eq!(s.sounding().count_ones() as usize, most);
        assert_eq!(s.sounding() >> (60 - most) , (1u128 << most) - 1, "the newest are kept");
        for n in 0..20 { s.note_off(40 + n, &p) }
        render(&mut s, &p, 1.0);
        assert!(s.voices.iter().all(|v| !v.active) && s.silent());
    }
}

#[test]
fn a_stolen_voice_makes_no_click() {
    let p = with(&[(patch(Pt::key_mode), 3.0), (partial(0, Pa::cutoff), 50.0), (partial(0, Pa::wave), 0.0), (partial(0, Pa::width), 0.0)]);
    let mut s = Hybrid::new(SR);
    s.note_on(48, 1.0, &p);
    let [mut x, _] = render(&mut s, &p, 0.3107);
    let calm = x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    s.note_on(50, 1.0, &p);
    x = render(&mut s, &p, 0.1)[0].clone();
    let jump = x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    assert!(jump < 4.0 * calm, "{jump} after {calm}");
}

#[test]
fn a_solo_tone_goes_back_to_the_key_still_down() {
    let p = with(&[(patch(Pt::key_mode), 3.0)]);
    let mut s = Hybrid::new(SR);
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 0.1);
    s.note_on(67, 1.0, &p);
    render(&mut s, &p, 0.1);
    assert_eq!(s.sounding(), 1 << 67);
    s.note_off(67, &p);
    assert_eq!(s.sounding(), 1 << 60);
    render(&mut s, &p, 0.1);
    s.note_off(60, &p);
    assert_eq!(s.sounding(), 0);
    render(&mut s, &p, 0.5);
    assert!(s.voices.iter().all(|v| !v.active));
    // let go before its fade was over
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 0.1);
    s.note_on(62, 1.0, &p);
    s.note_off(62, &p);
    s.note_off(60, &p);
    render(&mut s, &p, 0.5);
    assert!(s.voices.iter().all(|v| !v.active));
}

#[test]
fn a_voice_whose_sound_has_run_out_can_be_taken_again() {
    // the sound is over long before the wave that it began
    let own = [(tone(0, To::structure), 3.0), (partial(0, Pa::sound), 0.0), (partial(1, Pa::on), 1.0)];
    for mode in [0.0, 3.0] {
        let p = with(&[&own[..], &[(patch(Pt::key_mode), mode)]].concat());
        let mut s = Hybrid::new(SR);
        // more keys than there are voices
        for n in 0..20 {
            s.note_on(48 + n, 1.0, &p);
            render(&mut s, &p, 0.02);
        }
        render(&mut s, &p, 3.0);
        for n in 0..20 {
            s.note_on(70 + n, 1.0, &p);
            let x = render(&mut s, &p, 0.1);
            let f = hz(70.0 + n as f64);
            assert!(level(at(&x[0], 0.03, 0.1), f) > 0.005, "mode {mode}, key {n}");
        }
    }
}

#[test]
fn the_pedal_holds_the_tones_its_mode_names() {
    for (hold, want) in [(0.0, [1, 0]), (1.0, [0, 1]), (2.0, [1, 1])] {
        let p = with(&[(patch(Pt::key_mode), 1.0), (patch(Pt::hold_mode), hold)]);
        let mut s = Hybrid::new(SR);
        s.pedal(true, &p);
        s.note_on(60, 1.0, &p);
        render(&mut s, &p, 0.1);
        s.note_off(60, &p);
        render(&mut s, &p, 0.5);
        let sounding = |t| s.voices.iter().filter(|v| v.active && v.tone == t).count();
        assert_eq!([sounding(0), sounding(1)], want, "{hold}");
        s.pedal(false, &p);
        render(&mut s, &p, 0.5);
        assert!(s.voices.iter().all(|v| !v.active));
    }
}

#[test]
fn portamento_glides_from_the_last_key() {
    let p = with(&[(patch(Pt::porta), 1.0), (patch(Pt::porta_time), 70.0), (partial(0, Pa::cutoff), 55.0)]);
    let mut s = Hybrid::new(SR);
    s.note_on(48, 1.0, &p);
    render(&mut s, &p, 0.2);
    s.note_off(48, &p);
    render(&mut s, &p, 0.3);
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 0.5 * law::glide(70.0));
    let key = s.voices.iter().find(|v| v.active && v.note == 60).unwrap().key;
    assert!((key - 54.0).abs() < 0.3, "half way: {key}");
}

#[test]
fn the_bender_and_pressure_reach_their_ranges() {
    let p = with(&[(patch(Pt::bend), 12.0), (patch(Pt::touch_bend), -12.0), (partial(0, Pa::cutoff), 55.0)]);
    for (bend, touch, want) in [(1.0, 0.0, 72.0), (-1.0, 0.0, 48.0), (0.0, 1.0, 48.0)] {
        let mut s = Hybrid::new(SR);
        s.bend(bend);
        s.express(Expression::Pressure, touch);
        s.note_on(60, 1.0, &p);
        let [x, _] = render(&mut s, &p, 0.5);
        let got = pitch(at(&x, 0.1, 0.5), hz(want));
        assert!((1200.0 * (got / hz(want)).log2()).abs() < 5.0, "{bend} {touch}: {got}");
    }
}

#[test]
fn lfos_wait_and_then_move_the_pitch_level_and_width() {
    let still = [(partial(0, Pa::cutoff), 50.0), (partial(0, Pa::wave), 0.0), (partial(0, Pa::width), 0.0), (tone(0, To::l1_rate), 80.0), (tone(0, To::l1_delay), 60.0), (tone(0, To::l1_sync), 2.0)];
    // delay 60 is 0.94 s, and half as long again until all of it is there
    let p = with(&[&still[..], &[(partial(0, Pa::amp_lfo), 100.0)]].concat());
    let x = play(&p, 60, 2.5);
    let spread = |a: f32, b: f32| {
        let l: Vec<f32> = at(&x, a, b).chunks(480).map(rms).collect();
        l.iter().fold(0.0f32, |m, x| m.max(*x)) / l.iter().fold(9.0f32, |m, x| m.min(*x)).max(1e-6)
    };
    let [early, late] = [spread(0.1, 0.9), spread(1.5, 2.5)].map(|x| db(x as f64));
    assert!(early < 0.5 && (late - 18.5).abs() < 1.5, "{early:.1} and then {late:.1} dB");
    let p = with(&[&still[..4], &[(tone(0, To::vib_lfo), 100.0)]].concat());
    let mut s = Hybrid::new(SR);
    s.note_on(60, 1.0, &p);
    let steps: Vec<f32> = (0..500).map(|_| { render(&mut s, &p, 0.001); s.voices[0].parts[0].step }).collect();
    let (lo, hi) = steps.iter().fold((9.0f32, 0.0f32), |(l, h), x| (l.min(*x), h.max(*x)));
    assert!(((hi / lo).log2() - 1.0).abs() < 0.1, "600 cents each way: {}", (hi / lo).log2());
}

/// Read off a D-550's Stereo Polysynth, Afterthought and other patches of the factory bank (F-463).
#[test]
fn lfos_run_as_measured_on_a_d_550() {
    for (rate, hz) in [(28.0, 0.166), (72.0, 3.505), (73.0, 3.757), (74.0, 4.025), (75.0, 4.315), (78.0, 5.29)] {
        assert!((law::lfo_hz(rate) / hz - 1.0).abs() < 0.02, "rate {rate}: {} Hz, not {hz}", law::lfo_hz(rate));
    }
    // half in after so many seconds
    for (delay, secs) in [(41.0, 0.40), (50.0, 0.70), (56.0, 1.0), (70.0, 2.2)] {
        let half = 1.25 * law::delay(delay);
        assert!((half / secs - 1.0f32).abs() < 0.15, "delay {delay}: {half} s, not {secs}");
    }
    for (depth, low, high) in [(3.0, 0.0, 0.0), (5.0, 0.0, 0.0), (6.0, 8.0, 10.0), (8.0, 8.0, 10.0), (10.0, 16.0, 19.0), (12.0, 16.0, 19.0), (17.0, 28.0, 37.0)] {
        let cents = 100.0 * law::vibrato(depth, 1.0);
        assert!((low..=high).contains(&cents), "depth {depth}: {cents} cents");
    }
}

/// Read off Living Calliope, Hollowed Harp and Flutish Brass, whose partials lie a few cents apart, and Stereo Polysynth's second at two strengths.
#[test]
fn balance_and_touch_are_as_on_a_d_550() {
    let db = |x: f32| 20.0 * x.log10();
    for (balance, over) in [(32.0, 7.5), (42.0, 4.4), (29.0, 8.5), (50.0, 0.0), (68.0, -7.5)] {
        let [a, b] = law::partials(balance);
        assert!((db(a / b) - over).abs() < 1.5 && a.max(b) == 1.0, "balance {balance}: {} dB, not {over}", db(a / b));
    }
    let [first, second] = [law::partials(0.0), law::partials(100.0)];
    assert!(first[0] == 1.0 && first[1] < 1e-5 && second[0] < 1e-5 && second[1] == 1.0);
    let rise = law::touch(45.0, 1.0) - law::touch(45.0, 90.0 / 127.0);
    assert!((rise - 9.4).abs() < 0.5, "{rise} dB from a strength of 90 to 127");
    // turned round, a soft key is no louder than a hard one is the usual way
    for soft in [1.0 / 127.0, 0.1, 0.5] { assert!(law::touch(-50.0, soft) <= law::touch(50.0, 1.0) + 1e-4) }
    assert!(law::touch(-50.0, 1.0) < -7.0);
}

#[test]
fn every_width_differs_and_the_filter_opens_six_octaves_at_most() {
    assert!((0..100).all(|w| law::duty(w as f32 + 1.0) > law::duty(w as f32)));
    assert!(law::duty(0.0) == 0.5 && (law::duty(100.0) - 0.985).abs() < 1e-3);
    // Glass Voices of a D-550, width 59 and touch 3, at strengths of 90 and 127: harmonics 23.7 and 31.5 are missing
    for (strength, gap) in [(90.0 / 127.0, 23.7), (1.0, 31.5)] {
        let width = 59.0 + 3.0 * 100.0 / 7.0 * (strength - 0.5);
        assert!((1.0 / (1.0 - law::duty(width)) - gap).abs() < 1.0, "{} at {strength}", law::duty(width));
    }
    assert_eq!(law::sweep(100.0, 100.0, 1.0, 4.0), 48.0);
}

/// So a "+" starts with the pitch at its lowest and the level at its highest, as on a D-550's Syn-Harmonium and Horn Section.
#[test]
fn a_triangle_starts_at_its_lowest_point() {
    let s = Slow::default();
    assert_eq!(s.at(0.0), -1.0);
    assert_eq!(Slow { phase: 0.5, ..s }.at(0.0), 1.0);
}

#[test]
fn a_chase_answers_with_the_other_tone_and_fades() {
    let p = |mode: f32| with(&[(patch(Pt::key_mode), 1.0), (patch(Pt::chase), 1.0), (patch(Pt::chase_mode), mode), (patch(Pt::chase_time), 50.0), (patch(Pt::chase_level), 60.0)]);
    let begins = |mode: f32, secs: f32| {
        let p = p(mode);
        let mut s = Hybrid::new(SR);
        s.note_on(60, 1.0, &p);
        let (mut seen, mut ages) = (Vec::new(), [f32::MAX; VOICES]);
        for i in 0..(secs * 1000.0) as usize {
            render(&mut s, &p, 0.001);
            for (v, was) in s.voices.iter().zip(&mut ages) {
                if v.active && v.age < *was { seen.push((i as f32 / 1000.0, v.tone, v.velocity)) }
                *was = if v.active { v.age } else { f32::MAX };
            }
        }
        seen
    };
    let every = law::chase(50.0);
    let ul = begins(0.0, 1.0);
    assert_eq!(ul.iter().map(|b| b.1).collect::<Vec<_>>(), [0, 1]);
    assert!((ul[1].0 - every).abs() < 0.005 && (ul[1].2 - 0.6).abs() < 1e-3, "{ul:?}");
    let ulu: Vec<_> = begins(2.0, 1.0);
    assert!(ulu.len() >= 5 && ulu.iter().enumerate().all(|(i, b)| b.1 == i % 2), "{ulu:?}");
    assert!(ulu.windows(2).all(|w| w[1].2 < w[0].2));
    let ull = begins(1.0, 3.0);
    assert!(ull.iter().skip(1).all(|b| b.1 == 1) && ull.last().unwrap().2 >= 0.03);
}

#[test]
fn a_short_touch_still_gets_its_answer_and_no_note_hangs() {
    let p = with(&[(patch(Pt::key_mode), 1.0), (patch(Pt::chase), 1.0), (patch(Pt::chase_mode), 1.0), (partial(2, Pa::at5), 20.0)]);
    let mut s = Hybrid::new(SR);
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 0.05);
    s.note_off(60, &p);
    let mut answered = false;
    for _ in 0..200 { render(&mut s, &p, 0.001); answered |= s.voices.iter().any(|v| v.active && v.tone == 1) }
    assert!(answered);
    render(&mut s, &p, 1.0);
    assert!(s.voices.iter().all(|v| !v.active) && s.due.iter().all(Option::is_none));
}

#[test]
fn output_modes_part_the_tones() {
    let sides = |mode: f32| {
        let p = with(&[(patch(Pt::key_mode), 2.0), (patch(Pt::out_mode), mode), (patch(Pt::room_bal), 40.0)]);
        let one = |note| { let mut s = Hybrid::new(SR); s.note_on(note, 1.0, &p); render(&mut s, &p, 0.5).map(|x| rms(&x[9600..])) };
        [one(72), one(48)]
    };
    let [upper, lower] = sides(0.0);
    assert!((upper[0] / upper[1]).log2().abs() < 0.5 && (lower[0] / lower[1]).log2().abs() < 0.5);
    let [upper, lower] = sides(2.0);
    assert!(upper[1] > 0.02 && upper[0] < 1e-4 && lower[0] > 0.02 && lower[1] < 1e-4, "{upper:?} {lower:?}");
}

#[test]
fn switching_key_modes_or_settings_leaves_nothing_hanging() {
    let mut s = Hybrid::new(SR);
    let a = with(&[]);
    s.note_on(60, 1.0, &a);
    render(&mut s, &a, 0.1);
    for change in [(patch(Pt::key_mode), 1.0), (patch(Pt::key_mode), 5.0), (patch(Pt::quality), 0.0)] {
        let p = with(&[change]);
        render(&mut s, &p, 0.6);
        assert!(s.voices.iter().all(|v| !v.active), "{change:?}");
        s.note_on(48, 1.0, &p);
        render(&mut s, &p, 0.1);
        assert!(s.voices.iter().any(|v| v.active));
    }
}

/// Every value at random, or all at one end: nothing may blow up, hang or leave the range of numbers.
#[test]
fn extreme_settings_stay_in_bounds() {
    let mut noise = Noise::new(87);
    for round in 0..48 {
        let p = Patch::from(|i| {
            let v = about(i).1;
            let hi = if i == patch(Pt::volume) { 1.0 } else { v.hi as f32 };
            match round { 0 => v.lo as f32, 1 => hi, _ => { let r = 0.5 + 0.5 * noise.next(); if r < 0.2 { v.lo as f32 } else if r > 0.8 { hi } else { (v.lo as f32 + r * (hi - v.lo as f32)).round() } } }
        });
        let mut s = Hybrid::new(SR);
        for n in 0..24u8 { s.note_on(n * 5, 1.0, &p) }
        s.bend(1.0);
        s.wheel(1.0);
        s.express(Expression::Pressure, 1.0);
        let [l, r] = render(&mut s, &p, 0.25);
        for n in 0..24u8 { s.note_off(n * 5, &p) }
        let [a, b] = render(&mut s, &p, 0.1);
        let peak = l.iter().chain(&r).chain(&a).chain(&b).fold(0.0f32, |m, x| if x.is_finite() { m.max(x.abs()) } else { f32::INFINITY });
        assert!(peak < 60.0, "round {round}: {peak}");
    }
    assert_eq!(COUNT, 4 * values::PARTIALS + 2 * values::TONES + values::PATCHES);
}

/// Everything that is not a multiple of the note, against the note itself.
fn alias(quality: f32, note: u8, wave: f32) -> f64 {
    let p = with(&[(patch(Pt::quality), quality), (partial(0, Pa::cutoff), 100.0), (partial(0, Pa::wave), wave), (partial(0, Pa::follow), 11.0), (partial(0, Pa::width), 29.0)]);
    let x = play(&p, note, 1.4);
    let x = at(&x, 0.4, 1.4);
    // the phase counts in single precision, which moves the pitch by a hair: enough to spoil this sum
    let near = hz(note as f64);
    let f = (-200..=200).map(|i| near * (1.0 + i as f64 * 2.5e-7)).max_by(|a, b| level(x, 8.0 * a).total_cmp(&level(x, 8.0 * b))).unwrap();
    let whole = x.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / x.len() as f64;
    let mut rest = x.iter().map(|x| *x as f64).collect::<Vec<_>>();
    let mean = rest.iter().sum::<f64>() / rest.len() as f64;
    rest.iter_mut().for_each(|x| *x -= mean);
    // take the harmonics away by least squares, one by one: over a second they hardly overlap
    for _ in 0..2 {
        for h in 1..(23500.0 / f) as usize + 1 {
            let w = TAU * h as f64 * f / SR as f64;
            let (mut a, mut b) = (0.0, 0.0);
            for (i, x) in rest.iter().enumerate() { let (s, c) = (w * i as f64).sin_cos(); a += x * c; b += x * s }
            let n = rest.len() as f64 / 2.0;
            for (i, x) in rest.iter_mut().enumerate() { let (s, c) = (w * i as f64).sin_cos(); *x -= (a * c + b * s) / n }
        }
    }
    10.0 * (rest.iter().map(|x| x * x).sum::<f64>() / rest.len() as f64 / whole).log10()
}
#[test]
fn the_clean_setting_has_little_aliasing() {
    for (note, wave) in [(72, 1.0), (84, 1.0), (96, 0.0), (96, 1.0)] {
        let (clean, chip) = (alias(1.0, note, wave), alias(0.0, note, wave));
        eprintln!("note {note} wave {wave}: clean {clean:.1} dB, original {chip:.1} dB");
        assert!(clean < -48.0, "{note} {wave}: {clean:.1} dB");
    }
}

/// `cargo test --release -p hybridr87 speed -- --ignored --nocapture`
#[test]
#[ignore]
fn speed() {
    for (what, structure) in [("waves", 1.0), ("sounds", 6.0)] {
        for quality in [0.0, 1.0] {
            let on = [partial(1, Pa::on), partial(3, Pa::on)].map(|i| (i, 1.0));
            let p = with(&[&on[..], &[
                (patch(Pt::key_mode), 1.0), (patch(Pt::quality), quality), (patch(Pt::room_bal), 40.0), (tone(0, To::structure), structure), (tone(1, To::structure), structure),
                (partial(0, Pa::sound), 65.0), (partial(1, Pa::sound), 65.0), (partial(2, Pa::sound), 65.0), (partial(3, Pa::sound), 65.0), (partial(0, Pa::resonance), 20.0),
            ]].concat());
            let mut s = Hybrid::new(SR);
            for n in 0..8 { s.note_on(48 + 3 * n, 1.0, &p) }
            render(&mut s, &p, 0.5);
            assert_eq!(s.voices.iter().filter(|v| v.active).count(), 16);
            let t = std::time::Instant::now();
            render(&mut s, &p, 10.0);
            println!("32 partials, {what}, quality {quality}: {:.1} % of one core", t.elapsed().as_secs_f32() * 10.0);
        }
    }
}

/// Dual or whole, and a chase that answers once.
fn chasing(mode: f32) -> Patch {
    with(&[(patch(Pt::key_mode), mode), (patch(Pt::chase), 1.0), (patch(Pt::chase_mode), 0.0), (partial(0, Pa::at5), 20.0), (partial(2, Pa::at5), 20.0)])
}

#[test]
fn switching_the_chase_off_lets_its_answer_go() {
    let p = chasing(1.0);
    let mut off = p;
    off.own[Pt::chase as usize] = 0.0;
    let mut s = Hybrid::new(SR);
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 0.1);
    s.note_off(60, &p);
    while !s.voices.iter().any(|v| v.active && v.tone == 1) { render(&mut s, &p, 0.001); }
    render(&mut s, &off, 1.0);
    assert!(s.voices.iter().all(|v| !v.active));
}

#[test]
fn an_earlier_answer_does_not_cut_off_the_key_itself() {
    let p = chasing(0.0);
    let mut s = Hybrid::new(SR);
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 0.1);
    s.note_off(60, &p);
    while !s.due.iter().flatten().any(|d| d.ends) { render(&mut s, &p, 0.001); }
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 2.0);
    assert!(s.voices.iter().any(|v| v.active && !v.released && v.note == 60));
}

#[test]
fn a_voice_that_still_rings_takes_on_the_tone_of_its_next_note() {
    let p = |mode: f32| with(&[(patch(Pt::key_mode), mode), (partial(0, Pa::at5), 80.0), (partial(2, Pa::at5), 80.0)]);
    for (from, to) in [(0.0, 1.0), (1.0, 0.0)] {
        let (a, b) = (p(from), p(to));
        let mut s = Hybrid::new(SR);
        for n in 0..16 { s.note_on(40 + n, 1.0, &a) }
        render(&mut s, &a, 0.1);
        for n in 0..16 { s.note_on(60 + n, 1.0, &b) }
        render(&mut s, &b, 0.1);
        let held = |t: usize| s.voices.iter().filter(|v| v.active && !v.released && v.tone == t).count();
        assert_eq!([held(0), held(1)], if to == 0.0 { [16, 0] } else { [8, 8] });
    }
}

#[test]
fn a_change_of_split_while_a_voice_is_taken_leaves_no_note() {
    let p = with(&[(patch(Pt::key_mode), 2.0), (patch(Pt::split), 0.0)]);
    let mut moved = p;
    moved.own[Pt::split as usize] = 20.0;
    let mut s = Hybrid::new(SR);
    for n in 0..8 { s.note_on(60 + n, 1.0, &p) }
    render(&mut s, &p, 0.2);
    s.note_on(80, 1.0, &p);
    s.note_off(80, &p);
    render(&mut s, &moved, 2.0);
    assert!(s.voices.iter().all(|v| !v.active));
}
