use super::*;

const SR: f32 = 48000.0;

/// The values of a new project, with these changed by id.
fn values(set: &[(&str, f32)]) -> Values {
    let p = FxParams::default();
    let mut v: Values = std::array::from_fn(|i| match &p.0[i].1 { Param1::Switch(p) => p.value() as f32, Param1::Knob(p) => p.value() });
    for (id, x) in set {
        v[p.0.iter().position(|(i, _)| i == id).unwrap_or_else(|| panic!("no {id}"))] = *x;
    }
    v
}
/// What comes out for a short beep at the start, block by block, at a tempo for each time.
fn beep(v: &Values, secs: f32, tempo: impl Fn(f32) -> f64) -> (Vec<f32>, Chain) {
    let mut chain = Chain::new(SR);
    let mut x: Vec<f32> = (0..(secs * SR) as usize).map(|i| if i < 480 { (i as f32 * 0.13).sin() } else { 0.0 }).collect();
    for (i, l) in x.chunks_mut(32).enumerate() {
        let mut r = l.to_vec();
        chain.process(v, tempo(i as f32 * 32.0 / SR), l, &mut r);
    }
    (x, chain)
}
/// When the sound comes back, in seconds.
fn returns(x: &[f32]) -> f32 {
    x.iter().enumerate().skip(960).find(|(_, x)| x.abs() > 1e-3).map_or(f32::INFINITY, |(i, _)| i as f32 / SR)
}

/// Hosts keep parameters by number, and projects and patches by id: a new one goes at the end.
#[test]
fn parameters_only_ever_get_added_at_the_end() {
    let p = FxParams::default();
    let ids: Vec<&str> = p.0.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, [
        "fx_eq", "fx_eq_bass", "fx_eq_treble", "fx_eq_level", "fx_chorus", "fx_chorus_rate", "fx_chorus_depth", "fx_chorus_mix",
        "fx_echo", "fx_echo_time", "fx_echo_repeats", "fx_echo_mix", "fx_reverb", "fx_reverb_decay", "fx_reverb_tone", "fx_reverb_mix",
        "fx_phase", "fx_phase_delay", "fx_phase_follow", "fx_phase_fault", "fx_phase_mix", "fx_drive", "fx_drive_amount", "fx_drive_tone", "fx_drive_mix",
        "fx_comp", "fx_comp_threshold", "fx_comp_ratio", "fx_comp_level", "fx_echo_note",
        "fx_pitch", "fx_pitch_left", "fx_pitch_right", "fx_pitch_delay", "fx_pitch_repeats", "fx_pitch_mix",
    ]);
    assert_eq!(ids.len(), COUNT);
    for (e, info) in ALL.iter().enumerate() { assert_eq!(ids[first(e)], format!("fx_{}", info.id)) }
    assert_eq!((ids[STARTS.1], ALL[ECHO].id), ("fx_echo_note", "echo"));
}

#[test]
fn all_off_by_default_and_a_note_alone_changes_nothing() {
    let x: Vec<f32> = (0..4800).map(|i| (i as f32 * 0.05).sin()).collect();
    for v in [values(&[]), values(&[("fx_echo_note", 9.0)])] {
        let mut chain = Chain::new(SR);
        let (mut l, mut r) = (x.clone(), x.clone());
        chain.process(&v, 120.0, &mut l, &mut r);
        assert!(l == x && r == x && !chain.sounding() && chain.shows()[0] == 0.0);
    }
    let v = values(&[]);
    assert_eq!(v[STARTS.1], 0.0, "the time knob sets the time");
}

/// While a synth or another plug-in sends what isn't a number, and after it, the board plays as if that were silence: with each effect, and with all.
#[test]
fn bad_samples_do_not_get_through_the_board() {
    let on = |only: Option<usize>| { let mut v = values(&[]); for e in 0..ALL.len() { v[first(e)] = only.is_none_or(|o| o == e) as u8 as f32 } v };
    for only in (0..ALL.len()).map(Some).chain([None]) {
        let play = |odd: [f32; 4]| {
            let mut chain = Chain::new(SR);
            let mut l: Vec<f32> = (0..9600).map(|i| 0.3 * (i as f32 * 0.05).sin()).collect();
            for (x, odd) in l[2000..4000].iter_mut().zip(odd.into_iter().cycle()) { *x = odd }
            let mut r = l.clone();
            for (l, r) in l.chunks_mut(100).zip(r.chunks_mut(100)) { chain.process(&on(only), 120.0, l, r) }
            [l, r]
        };
        assert!(play([f32::NAN, f32::INFINITY, -1e30, f32::NEG_INFINITY]) == play([0.0; 4]), "{}", only.map_or("all", |e| ALL[e].name));
    }
}

#[test]
fn a_note_sets_the_echos_time_from_the_tempo_and_free_leaves_it_to_the_knob() {
    let at = |note: &str, tempo| {
        let n = NOTES.iter().position(|n| *n == note).unwrap() as f32;
        let (x, chain) = beep(&values(&[("fx_echo", 1.0), ("fx_echo_time", 0.35), ("fx_echo_note", n)]), 5.0, |_| tempo);
        let back = returns(&x);
        assert!((back - chain.shows()[1]).abs() < 1e-3, "{note}: shows {}, comes after {back}", chain.shows()[1]);
        back
    };
    for (note, tempo, s) in [("Free", 120.0, 0.35), ("Free", 60.0, 0.35), ("1/4", 120.0, 0.5), ("1/4", 60.0, 1.0), ("1/8D", 120.0, 0.375),
        ("1/8T", 100.0, 0.2), ("1/1", 60.0, 4.0), ("1/1", 40.0, 3.0)] {
        let got = at(note, tempo);
        assert!((got - s).abs() < 1e-3, "{note} at {tempo}: {got}");
    }
}

#[test]
fn the_compressor_shows_how_much_it_turns_down() {
    let v = values(&[("fx_comp", 1.0), ("fx_comp_threshold", -30.0), ("fx_comp_ratio", 1.0)]);
    let mut chain = Chain::new(SR);
    for _ in 0..1000 {
        // 0 dB on both sides
        let (mut l, mut r) = ([0.5f32.sqrt(); 32], [0.5f32.sqrt(); 32]);
        chain.process(&v, 120.0, &mut l, &mut r);
    }
    assert!((chain.shows()[0] - 30.0).abs() < 0.1, "{}", chain.shows()[0]);
}

/// Every level of the EQ and the compressor at its top would be 36 dB over full scale and more.
#[test]
fn no_setting_is_far_louder_than_full_scale_and_usual_sounds_pass_to_the_bit() {
    let loud = values(&[("fx_eq", 1.0), ("fx_eq_bass", 12.0), ("fx_eq_treble", 12.0), ("fx_eq_level", 6.0), ("fx_comp", 1.0), ("fx_comp_ratio", 0.0), ("fx_comp_level", 20.0)]);
    let peak = |x: &[f32]| x.iter().fold(0.0, |m: f32, x| if x.is_finite() { m.max(x.abs()) } else { f32::INFINITY });
    let got = peak(&beep(&loud, 0.1, |_| 120.0).0);
    assert!(got > CLEAN && got <= SUPPLY, "{got}");

    // the compressor at 1:1 and 0 dB is a wire, so what differs is the bound
    let wire = values(&[("fx_comp", 1.0), ("fx_comp_ratio", 0.0), ("fx_comp_level", 0.0)]);
    for (v, height, same) in [(&wire, 3.99, true), (&wire, 4.5, false), (&values(&[]), 20.0, true)] {
        let x: Vec<f32> = (0..4800).map(|i| height * (i as f32 * 0.05).sin()).collect();
        let (mut l, mut r) = (x.clone(), x.clone());
        Chain::new(SR).process(v, 120.0, &mut l, &mut r);
        assert!(l == r && (l == x) == same, "{height}");
    }
}

#[test]
fn ratios_read_as_on_the_unit_and_can_be_typed() {
    for (s, text) in [(0.0, "1.0:1"), (0.5, "2.0:1"), (0.75, "4.0:1"), (0.95, "20:1"), (1.0, "∞:1")] {
        assert_eq!(ratio(s), text);
        assert!((share(text).unwrap() - s).abs() < 1e-3, "{text}");
    }
    assert_eq!((share("4"), share("inf"), share("0.5"), share("x")), (Some(0.75), Some(1.0), None, None));
}

/// After the host's reset a song that is rendered again sounds the same, with any pedal on and with all of them.
#[test]
fn a_cleared_board_is_as_new() {
    let switches: Vec<&str> = ALL.iter().map(|e| e.id).collect();
    let all: Vec<Vec<&str>> = switches.iter().map(|s| vec![*s]).chain([switches.clone()]).collect();
    let mut other = vec![];
    for on in all {
        let names: Vec<String> = on.iter().map(|s| format!("fx_{s}")).collect();
        let v = values(&names.iter().map(|n| (n.as_str(), 1.0)).collect::<Vec<_>>());
        let play = |c: &mut Chain, hz: f32| {
            let mut l: Vec<f32> = (0..24000).map(|i| 0.3 * (i as f32 * hz * std::f32::consts::TAU / SR).sin()).collect();
            let mut r = l.clone();
            for (l, r) in l.chunks_mut(32).zip(r.chunks_mut(32)) { c.process(&v, 120.0, l, r) }
            [l, r]
        };
        let mut c = Chain::new(SR);
        play(&mut c, 330.0);
        c.clear();
        if play(&mut c, 220.0) != play(&mut Chain::new(SR), 220.0) { other.push(on) }
    }
    assert!(other.is_empty(), "{other:?}");
}
