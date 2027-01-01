use super::*;
use std::f64::consts::TAU;

const SR: f32 = 48000.0;

fn group() -> Group {
    Group {
        lfo_delay: 0.0, lfo_wave: 0, lfo_rate: 40.0, attack_3: 0.0, decay_3: 30.0, amount_3: 32.0, env_1: [0.0, 30.0, 63.0, 10.0], env_2: [0.0, 30.0, 63.0, 10.0],
        cutoff: 63.0, emphasis: 0.0, waves_osc: 63.0, waves_sub: 0.0, env_filter: 0.0, env_loud: 63.0, env_waves: 0.0, upper: false, sub: 3, key_waves: 0,
        key_filter: 0, key_loud: 4, mod_waves: false, mod_filter: false, mod_loud: false, bend_to: 1, bend_by: 0, touch_waves: false, touch_filter: false,
        touch_loud: false, touch_mod: false, vel_filter: false, vel_loud: false, detune: 0, mod_main: true, mod_sub: true, env_main: false, env_sub: false,
    }
}
/// The main oscillator's saw alone.
fn plain() -> Patch {
    Patch {
        groups: [group(); 2], heard: 0, table: 0, mode: 0, split: 60, semitones: [0.0; VOICES], tune: Hz(440.0), depth: 0.0, basis: 0.0, volume: 1.0,
        pattern: None, beat: 0.25, hold: false, clean: false,
    }
}
fn with(f: impl Fn(&mut Group)) -> Patch {
    let mut p = plain();
    p.groups.iter_mut().for_each(f);
    p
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
fn cents_off(x: &[f32], hz: f64) -> f64 {
    let f = |c: f64| hz * (c / 1200.0).exp2();
    (-600..=600).map(|c| c as f64 / 4.0).max_by(|a, b| level(x, f(*a)).total_cmp(&level(x, f(*b)))).unwrap()
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
/// As the panel gets them, but counted from 0 with -1 for a silent one.
fn places(s: &Poly) -> [f32; 4] {
    s.readings().map(|r| r - 1.0)
}
fn gates(s: &Poly) -> Vec<u8> {
    s.voices.iter().filter(|v| v.gate).map(|v| v.key).collect()
}

#[test]
fn it_plays_in_tune_both_ways_and_at_other_rates() {
    for clean in [false, true] {
        let p = Patch { clean, ..plain() };
        for (note, hz) in [(45, 110.0), (69, 440.0), (93, 1760.0)] {
            let x = play(&p, note, 1.0);
            assert!(cents_off(&x[12000..], hz).abs() < 1.6, "{note} clean {clean}: {}", cents_off(&x[12000..], hz));
        }
        for sr in [44100.0, 96000.0, 192000.0] {
            let mut s = Poly::new(sr);
            s.note_on(69, 1.0, &p);
            let [x, _] = render(&mut s, &p, 0.5);
            let up = x[4410..].windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f32 / (x.len() - 4410) as f32 * sr;
            assert!((up - 440.0).abs() < 5.0, "{sr}: {up}");
        }
    }
    let x = play(&Patch { tune: Hz(450.0), ..plain() }, 69, 1.0);
    assert!(cents_off(&x[12000..], 450.0).abs() < 1.6);
}

#[test]
fn both_ways_are_equally_loud() {
    let [a, b] = [false, true].map(|clean| rms(&play(&Patch { clean, ..plain() }, 57, 0.5)[4800..]));
    assert!((a / b - 1.0).abs() < 0.03, "{a} {b}");
}

/// Where the main oscillator is at every look.
fn walk(p: &Patch, note: u8, secs: f32) -> Vec<f32> {
    let mut s = Poly::new(SR);
    s.note_on(note, 1.0, p);
    (0..(secs * SR / 32.0) as usize).map(|_| { render(&mut s, p, 32.0 / SR); places(&s)[0] }).collect()
}

#[test]
fn the_first_envelope_walks_through_the_table_and_past_its_end() {
    // up through every position and back, by itself: the manual's example
    let p = with(|g| { g.env_1 = [55.0, 0.0, 0.0, 46.0]; g.waves_osc = 0.0; g.env_waves = 63.0; });
    let mut s = Poly::new(SR);
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 0.1);
    let g = Patch { groups: [Group { env_2: [0.0, 0.0, 63.0, 63.0], ..p.groups[0] }; 2], ..p };
    s.note_off(60, &g);
    let mut seen = Vec::new();
    for _ in 0..12000 { render(&mut s, &g, 32.0 / SR); seen.push(places(&s)[0]) }
    let top = seen.iter().copied().fold(0.0, f32::max);
    let peak = seen.iter().position(|x| *x == top).unwrap();
    assert!(top >= 62.0 && seen[..peak].windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] <= 1.0), "{top}");
    assert!(seen[peak..].windows(2).all(|w| w[1] <= w[0]), "and falls though the key is up");
    // from the middle it runs on into the upper table
    let p = with(|g| { g.env_1 = [0.0, 0.0, 63.0, 0.0]; g.waves_osc = 40.0; g.env_waves = 50.0; });
    assert_eq!(*walk(&p, 60, 0.2).last().unwrap(), 90.0);
}

#[test]
fn waves_follow_the_keyboard_and_the_sub_has_its_four_ways() {
    let p = with(|g| { g.waves_osc = 2.0; g.key_waves = 4; });
    assert_eq!([36, 48, 96].map(|n| walk(&p, n, 0.01)[5]), [2.0, 14.0, 62.0]);
    for (sub, want) in [(0, 25.0), (1, 5.0), (2, 45.0), (3, -1.0)] {
        let p = with(|g| { g.sub = sub; g.waves_osc = 20.0; g.waves_sub = 5.0; g.amount_3 = 40.0; g.attack_3 = 0.0; g.decay_3 = 63.0; });
        let mut s = Poly::new(SR);
        s.note_on(60, 1.0, &p);
        render(&mut s, &p, 0.02);
        assert!((places(&s)[1] - want).abs() <= 1.0, "{sub}: {:?}", places(&s));
        assert_eq!(places(&s)[2], -1.0, "group B is silent");
    }
    // the upper table alone
    let p = with(|g| { g.waves_osc = 7.0; g.upper = true; });
    assert_eq!(walk(&p, 60, 0.01)[5], 71.0);
}

#[test]
fn the_sub_beats_or_plays_an_interval() {
    let two = |detune: u8| with(|g| { g.sub = 0; g.detune = detune; });
    let x = play(&two(6), 57, 1.0);
    assert!(level(&x[9600..], 440.0) > 0.4 * level(&x[9600..], 220.0));
    // at 20 cents and 440 Hz the two cancel and add five times a second
    let x = play(&two(4), 69, 1.0);
    let parts: Vec<f64> = x[9600..].chunks(2400).map(|c| level(c, 440.0)).collect();
    let (low, high) = (parts.iter().copied().fold(9.0, f64::min), parts.iter().copied().fold(0.0, f64::max));
    assert!(high > 3.0 * low, "{low} {high}");
}

#[test]
fn the_filter_closes_follows_the_keys_and_stops_short_of_ringing() {
    let bright = |p: &Patch| { let x = play(p, 57, 0.6); level(&x[9600..], 2200.0) };
    let open = bright(&plain());
    assert!(bright(&with(|g| g.cutoff = 25.0)) < 0.05 * open);
    // at 3 the filter moves with the keys, at 7 twice as far, and at 0 it stays
    let cutoff = |follow: u8, note: u8| {
        let p = with(|g| { g.cutoff = 30.0; g.key_filter = follow; });
        let mut s = Poly::new(SR);
        s.note_on(note, 1.0, &p);
        render(&mut s, &p, 0.1);
        s.voices[0].now.cutoff
    };
    for (follow, octaves) in [(0, 0.0), (3, 1.0), (7, 2.0)] {
        let got = (cutoff(follow, 72) / cutoff(follow, 60)).log2();
        assert!((got - octaves).abs() < 0.02, "{follow}: {got}");
    }
    // full emphasis: a note that is over leaves nothing behind
    let p = with(|g| { g.cutoff = 40.0; g.emphasis = 63.0; });
    let mut s = Poly::new(SR);
    s.note_on(57, 1.0, &p);
    render(&mut s, &p, 0.3);
    s.voices[0].stepped = [Stepped::default(), Stepped::default()];
    let quiet = Patch { groups: [Group { waves_osc: 0.0, ..p.groups[0] }; 2], table: 28, ..p };
    let _ = render(&mut s, &quiet, 0.5);
    assert!(s.voices[0].filter.process(0.0, 1600.0, 0.88, 96000.0).abs() < 2.0);
    let mut last = 1.0;
    for _ in 0..96000 { last = s.voices[0].filter.process(0.0, 1600.0, RESONANCE, 96000.0) }
    assert!(last.abs() < 1e-4, "{last}");
}

#[test]
fn loudness_by_key_and_velocity_and_touch() {
    let loud = |p: &Patch, note: u8, velocity: f32, touch: f32| {
        let mut s = Poly::new(SR);
        s.express(Expression::Pressure, touch);
        s.note_on(note, velocity, p);
        let [x, _] = render(&mut s, p, 0.4);
        rms(&x[4800..])
    };
    let [low_0, high_0] = [36, 96].map(|n| loud(&with(|g| g.key_loud = 0), n, 1.0, 0.0));
    let [low_7, high_7] = [36, 96].map(|n| loud(&with(|g| g.key_loud = 7), n, 1.0, 0.0));
    assert!(low_0 < 1e-4 && high_7 < 1e-4 && high_0 > 0.03 && low_7 > 0.03);
    let p = with(|g| g.vel_loud = true);
    assert!(loud(&p, 60, 1.0, 0.0) > 3.0 * loud(&p, 60, 0.3, 0.0));
    assert_eq!(loud(&plain(), 60, 1.0, 0.0), loud(&plain(), 60, 0.3, 1.0), "off, neither counts");
    let p = with(|g| g.touch_loud = true);
    assert!(loud(&p, 60, 1.0, 1.0) > 2.0 * loud(&p, 60, 1.0, 0.0));
}

#[test]
fn the_bender_goes_where_it_is_sent() {
    let bent = |to: u8, by: u8| {
        let p = with(|g| { g.bend_to = to; g.bend_by = by; g.waves_osc = 10.0; g.cutoff = 30.0; g.sub = 0; });
        let mut s = Poly::new(SR);
        s.bend(1.0);
        s.note_on(69, 1.0, &p);
        render(&mut s, &p, 0.02);
        let v = s.voices[0].now;
        [12.0 * (v.hz[0] / 440.0).log2(), 12.0 * (v.hz[1] / 440.0).log2(), v.at[0] - 10.0, 6.3 * (v.cutoff / s.voices[0].quirk / cutoff_hz(30.0)).log2()].map(|x| x.round() as i32)
    };
    assert_eq!(bent(0, 3), [0, 0, 0, 0]);
    assert_eq!([bent(1, 0), bent(1, 1), bent(1, 2), bent(1, 3)].map(|b| [b[0], b[1]]), [[2, 2], [4, 4], [7, 7], [12, 12]]);
    assert_eq!([bent(2, 1), bent(3, 0), bent(4, 2)], [[0, 0, 0, 16], [0, 0, 8, 0], [0, 7, 0, 0]]);
    assert_eq!([bent(5, 0), bent(6, 0), bent(7, 0)], [[2, 2, 0, 8], [2, 2, 8, 0], [0, 0, 8, 8]]);
}

#[test]
fn modulation_needs_the_wheel_except_for_loudness() {
    let swing = |p: &Patch, wheel: f32| {
        let mut s = Poly::new(SR);
        s.wheel(wheel);
        s.note_on(60, 1.0, p);
        let at: Vec<f32> = (0..800).map(|_| { render(&mut s, p, 32.0 / SR); places(&s)[0] }).collect();
        at.iter().copied().fold(0.0, f32::max) - at.iter().copied().fold(99.0, f32::min)
    };
    let p = with(|g| { g.mod_waves = true; g.waves_osc = 32.0; });
    assert_eq!(swing(&p, 0.0), 0.0);
    assert!(swing(&p, 0.5) > 28.0 && swing(&Patch { depth: 63.0, ..p }, 0.0) > 58.0, "or the depth that is stored");
    let x = play(&with(|g| g.mod_loud = true), 60, 1.0);
    let parts: Vec<f32> = x[9600..].chunks(960).map(rms).collect();
    assert!(parts.iter().copied().fold(0.0, f32::max) > 3.0 * parts.iter().copied().fold(9.0, f32::min));
}

#[test]
fn only_the_original_moves_in_steps() {
    // the loudest jump of the wave's place between two samples
    let p = with(|g| { g.env_1 = [35.0, 0.0, 63.0, 0.0]; g.waves_osc = 0.0; g.env_waves = 63.0; });
    let step = |clean: bool| {
        let p = Patch { clean, ..p };
        let mut s = Poly::new(SR);
        s.note_on(60, 1.0, &p);
        let mut places = std::collections::BTreeSet::new();
        for _ in 0..3000 { render(&mut s, &p, 1.0 / SR); places.insert((if clean { s.voices[0].at[0] } else { s.voices[0].now.at[0].floor() } * 100.0) as i32); }
        places.len()
    };
    assert!(step(false) < 20 && step(true) > 500, "{} {}", step(false), step(true));
}

#[test]
fn an_arpeggio_keeps_the_order_of_the_keys_and_hold_goes_on() {
    let run = |pattern, hold: bool| {
        let p = Patch { pattern: Some(pattern), hold, ..plain() };
        let mut s = Poly::new(SR);
        s.transport(&Transport::default());
        for n in [60, 67, 64] { s.note_on(n, 1.0, &p); }
        // a sixteenth at 120 beats a minute is an eighth of a second; look a little way into each
        let mut out = Vec::new();
        for i in 0..7 {
            if i == 3 { for n in [60, 67, 64] { s.note_off(n, &p); } }
            render(&mut s, &p, 0.03);
            out.extend(gates(&s).first().copied().or(Some(0)));
            assert_eq!(s.struck(), s.sounding(), "the panel hears of each step, also of the same key again");
            render(&mut s, &p, 0.095);
        }
        out
    };
    assert_eq!(run(Pattern::Up, true), [60, 67, 64, 60, 67, 64, 60]);
    assert_eq!(run(Pattern::Down, true), [60, 64, 67, 60, 64, 67, 60]);
    assert_eq!(run(Pattern::Alternating, true), [60, 67, 64, 67, 60, 67, 64]);
    assert_eq!(run(Pattern::UpTwice, true), [60, 60, 67, 67, 64, 64, 60]);
    assert_eq!(run(Pattern::Up, false)[3..], [0; 4]);
}

#[test]
fn starting_and_stopping_the_arpeggio_leaves_no_note_behind() {
    let (still, runs) = (plain(), Patch { pattern: Some(Pattern::Up), ..plain() });
    let mut s = Poly::new(SR);
    for n in [60, 64] { s.note_on(n, 1.0, &still); }
    render(&mut s, &runs, 0.02);
    assert_eq!(gates(&s), [60]);
    render(&mut s, &still, 0.02);
    assert_eq!(gates(&s).len(), 2, "keys that are down play again");
    for n in [60, 64] { s.note_off(n, &still); }
    render(&mut s, &still, 1.0);
    assert!(s.silent() && s.sounding() == 0);
}

#[test]
fn a_reset_while_an_arpeggio_runs_keeps_the_pedal_down() {
    let p = plain();
    let arp = Patch { pattern: Some(Pattern::Up), ..p };
    let mut s = Poly::new(SR);
    s.pedal(true, &p);
    s.note_on(60, 0.8, &arp);
    render(&mut s, &arp, 0.1);
    s.reset();
    s.note_on(60, 0.8, &p);
    s.note_off(60, &p);
    assert_eq!(gates(&s), [60]);
    s.pedal(false, &p);
    assert!(gates(&s).is_empty());
}
#[test]
fn every_mode_plays_lets_go_and_can_be_changed_while_it_sounds() {
    let mut s = Poly::new(SR);
    for mode in (0..MODES as u8).chain([0]) {
        for heard in 0..2 {
            let p = Patch { mode, heard, ..plain() };
            for n in [40, 50, 64, 71] { s.note_on(n, 1.0, &p); }
            let [l, _] = render(&mut s, &p, 0.05);
            assert!(rms(&l) > 0.02 && l.iter().all(|x| x.abs() < 4.0), "mode {mode}: {}", rms(&l));
            if (mode, heard) != (3, 1) { for n in [40, 50, 64, 71] { s.note_off(n, &p); } }
        }
    }
    let p = plain();
    render(&mut s, &p, 1.0);
    assert!(s.silent());
}

#[test]
fn the_voices_stack_into_a_chord_and_the_groups_stand_apart() {
    let p = Patch { mode: 3, semitones: [0.0, 12.0, 0.0, 12.0, 7.0, 7.0, 0.0, 0.0], basis: 1.0, ..plain() };
    let mut s = Poly::new(SR);
    s.note_on(57, 1.0, &p);
    let [l, r] = render(&mut s, &p, 1.0);
    // the fifth is on both sides, and the octave above only on the right
    let at = |x: &[f32], hz: f64| level(&x[9600..], hz);
    assert!(at(&l, 329.6) > 0.02 && at(&r, 329.6) > 0.02);
    assert!(at(&l, 220.0) > 0.02 && (at(&r, 440.0) - at(&l, 440.0)).abs() > 0.02);
}

#[test]
fn choosing_the_other_group_to_edit_leaves_stacked_and_split_keys_alone() {
    for mode in 0..MODES as u8 {
        let p = Patch { mode, ..plain() };
        let mut s = Poly::new(SR);
        s.note_on(64, 1.0, &p);
        render(&mut s, &p, 0.02);
        render(&mut s, &Patch { heard: 1, ..p }, 0.02);
        assert_eq!(gates(&s).is_empty(), mode == 0, "mode {mode}");
    }
}

#[test]
fn the_hardest_pressed_key_counts_until_it_is_let_go() {
    let p = with(|g| { g.touch_waves = true; g.waves_osc = 10.0; });
    let mut s = Poly::new(SR);
    let mut at = |act: &mut dyn FnMut(&mut Poly)| { act(&mut s); render(&mut s, &p, 0.02); places(&s)[0] };
    assert_eq!(at(&mut |s| { s.note_on(60, 1.0, &p); s.note_on(64, 1.0, &p); s.press(60, 1.0) }), 42.0);
    assert_eq!(at(&mut |s| s.press(64, 0.25)), 42.0);
    assert_eq!(at(&mut |s| s.note_off(60, &p)), 18.0);
    assert_eq!(at(&mut |s| s.express(Expression::Pressure, 0.5)), 26.0, "or that of the whole keyboard");
}

#[test]
fn a_key_let_go_between_its_two_times_is_not_played_again() {
    let p = Patch { pattern: Some(Pattern::UpTwice), ..plain() };
    let mut s = Poly::new(SR);
    s.transport(&Transport::default());
    for n in [60, 67] { s.note_on(n, 1.0, &p); }
    render(&mut s, &p, 0.03);
    assert_eq!(gates(&s), [60]);
    s.note_off(60, &p);
    render(&mut s, &p, 0.125);
    assert_eq!(gates(&s), [67]);
}

#[test]
fn it_is_silent_when_nothing_is_played_and_after_reset() {
    let p = plain();
    let mut s = Poly::new(SR);
    let [l, r] = render(&mut s, &p, 0.05);
    assert!(s.silent() && l.iter().chain(&r).all(|x| *x == 0.0));
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 0.1);
    s.all_off();
    render(&mut s, &p, 1.0);
    assert!(s.silent());
}
