//! Patch cables: every jack, loops, changes under a chord, and what must not change.
use super::tests::*;
use super::*;
use crate::wires::JACKS;
use synth_dsp::env::Adsr;

fn board(cables: &[(J, J)]) -> Plugged {
    cables.iter().fold(Plugged::default(), |p, (from, to)| {
        assert!(JACKS[*from as usize].out && !JACKS[*to as usize].out, "{from:?} > {to:?}");
        p.with(*from as usize, *to as usize)
    })
}
fn wired(cables: &[(J, J)]) -> Frankensynth {
    let mut s = Frankensynth::new(SR);
    s.cables(&board(cables));
    s
}
/// A chord with these cables: the sound of its first `secs`.
fn chord(p: &Patch, cables: &[(J, J)], secs: f32) -> [Vec<f32>; 2] {
    let mut s = wired(cables);
    s.wheel(0.6);
    s.express(Expression::Pressure, 0.5);
    for n in [45, 57, 64] { s.note_on(n, 0.8, p) }
    render(&mut s, p, secs)
}
fn difference(a: &[f32], b: &[f32]) -> f32 {
    rms(&a.iter().zip(b).map(|(a, b)| a - b).collect::<Vec<_>>())
}
fn peak(x: &[Vec<f32>; 2]) -> f32 {
    x.iter().flatten().fold(0.0f32, |m, v| if v.is_finite() { m.max(v.abs()) } else { f32::MAX })
}
fn outs() -> impl Iterator<Item = usize> {
    (0..JACKS.len()).filter(|i| JACKS[*i].out)
}
fn ins() -> impl Iterator<Item = usize> {
    (0..JACKS.len()).filter(|i| !JACKS[*i].out)
}
/// Every input does something in this patch.
fn all_open() -> Patch {
    let p = busy();
    let osc = |o: Oscillating| Oscillating { wave: Wave::Pulse, width: 0.3, width_lfo: 0.4, pitch_lfo: 0.3, ..o };
    Patch {
        osc: [osc(p.osc[0]), Oscillating { part: 1, sync: true, ..osc(p.osc[1]) }], high_pass: 3, chorus: 1, ring_part: 1, velocity: 0.3,
        rows: [
            (Origin::Lfo, Target::Pitch1, 0.3), (Origin::Held, Target::Cutoff, 0.5), (Origin::Env1, Target::Pitch2, 0.4),
            (Origin::Osc2, Target::Cutoff, 0.3), (Origin::Velocity, Target::Pan, 0.5), (Origin::Off, Target::Amp, 0.5),
        ],
        ..p
    }
}

/// Projects save the names, and the engine and the panel count the places. If this fails, a jack was put anywhere but at the end.
#[test]
fn the_jacks_keep_their_names_and_places() {
    let names: Vec<_> = JACKS.iter().map(|j| format!("{}{}", if j.out { "" } else { ">" }, j.id)).collect();
    assert_eq!(names.join(" "), "osc1 sub1 osc2 sub2 ring noise mix hpf filter voice env1 env2 lfo held key gate velocity wheel pressure voices rm amp chorus \
        >key1 >fm1 >pw1 >key2 >fm2 >pw2 >sync2 >ring_a >ring_b >in1 >in2 >in_ring >in_noise >hpf_in >filter_in >cut_env >cut_lfo >cut_key >gate1 >vca_in >vca_add >vca_cv \
        >sh_in >sh_trig >row1 >row2 >row3 >row4 >row5 >row6 >rm_in >amp_in >chorus_in >out_in");
}

/// The rule all else rests on: a cable where a connection is anyway changes nothing.
#[test]
fn cables_in_place_of_the_fixed_connections_sound_the_same() {
    let fixed = [
        (J::key, J::key1), (J::key, J::key2), (J::lfo, J::fm1), (J::lfo, J::fm2), (J::lfo, J::pw1), (J::lfo, J::pw2),
        (J::osc2, J::in2), (J::ring, J::in_ring), (J::noise, J::in_noise), (J::env1, J::cut_env), (J::lfo, J::cut_lfo), (J::key, J::cut_key),
        (J::gate, J::gate1), (J::env2, J::vca_cv), (J::lfo, J::row1), (J::held, J::row2), (J::env1, J::row3), (J::velocity, J::row5),
        (J::voices, J::rm_in), (J::rm, J::amp_in), (J::amp, J::chorus_in), (J::chorus, J::out_in),
    ];
    let before = [(J::mix, J::hpf_in), (J::hpf, J::filter_in), (J::filter, J::vca_in)];
    let after = [(J::mix, J::filter_in), (J::filter, J::hpf_in), (J::hpf, J::vca_in)];
    for (high_pass, chain) in [(3, before), (4, before), (2, after), (1, after)] {
        for amp in [0, 1] {
            let mut p = Patch { high_pass, high: Hz(200.0), high_peak: 0.4, amp, ..all_open() };
            // the first attack would show how envelope 2 closes; and the cables carry no sub
            p.osc[0].sub = 0.0;
            p.osc[1].sub = 0.0;
            p.env[1].1.adsr.attack_s = 0.001;
            let plain = &chord(&p, &[], 0.6)[0];
            for one in fixed.iter().chain(&chain) {
                let d = db(difference(&chord(&p, &[*one], 0.6)[0], plain) / rms(plain));
                // the gate goes up a moment later
                assert!(d < if one.0 == J::gate { -40.0 } else { -50.0 }, "{one:?} with high-pass {high_pass}: {d:.0} dB");
            }
            let all: Vec<_> = fixed.iter().chain(&chain).copied().collect();
            let d = db(difference(&chord(&p, &all, 0.6)[0], plain) / rms(plain));
            assert!(d < -40.0, "all together: {d:.0} dB");
        }
    }
}

#[test]
fn every_output_reaches_every_input_and_none_runs_away() {
    let p = Patch { lfo_hz: 40.0, ..all_open() };
    let plain = chord(&p, &[], 0.15);
    side_by_side(ins().collect(), |i| {
        let mut heard = 0;
        for o in outs() {
            let mut s = Frankensynth::new(SR);
            s.cables(&Plugged::default().with(o, i));
            s.wheel(0.6);
            s.express(Expression::Pressure, 0.5);
            for n in [45, 57, 64] { s.note_on(n, 0.8, &p) }
            let x = render(&mut s, &p, 0.15);
            let what = format!("{} > {}", JACKS[o].id, JACKS[i].id);
            assert!(peak(&x) < 6.0, "{what}: {}", peak(&x));
            heard += (difference(&x[0], &plain[0]) > 1e-3 * rms(&plain[0])) as usize;
            // no key, no sound
            s.all_off();
            render(&mut s, &p, 2.0);
            assert!(s.silent() && peak(&render(&mut s, &p, 0.05)) < 1e-4, "{what} goes on");
        }
        assert!(heard >= 15, "{} hears only {heard} outputs", JACKS[i].id);
    });
}
/// These take long one after another.
fn side_by_side<T: Send>(mut work: Vec<T>, f: impl Fn(T) + Sync) {
    let share = work.len().div_ceil(4);
    std::thread::scope(|s| {
        while !work.is_empty() {
            let (f, mine) = (&f, work.split_off(work.len().saturating_sub(share)));
            s.spawn(move || mine.into_iter().for_each(f));
        }
    });
}

#[test]
fn an_oscillator_goes_past_the_filter_and_the_filter_into_an_oscillator() {
    // the filter is shut: only what goes round it is heard
    let p = Patch { cutoff: Hz(20.0), osc: [Oscillating { wave: Wave::Triangle, ..oscillating(1) }; 2], ..plain() };
    let one = |c: &[(J, J)]| { let mut s = wired(c); s.note_on(69, 1.0, &p); render(&mut s, &p, 1.0)[0][9600..].to_vec() };
    assert!(level(&one(&[]), 440.0) < 0.01);
    for to in [J::vca_in, J::vca_add, J::rm_in, J::amp_in, J::chorus_in, J::out_in] { assert!(level(&one(&[(J::osc1, to)]), 440.0) > 0.1, "{to:?}") }
    // octaves: 1 is three of them
    let p = Patch { osc: [oscillating(1); 2], ..plain() };
    let hz = |c, want| { let mut s = wired(&[(c, J::key1)]); s.wheel(1.0); s.note_on(48, 1.0, &p); peak_hz(&render(&mut s, &p, 1.0)[0][9600..], want, 50) };
    assert!((hz(J::wheel, 2093.0) - 2093.0).abs() < 3.0);
    assert!((hz(J::key, 130.81) - 130.81).abs() < 0.3);
}

#[test]
fn a_string_a74_oscillator_takes_its_pitch_from_a_cable_too() {
    let clocked = OSCILLATORS.iter().position(|o| o.has.clocked()).unwrap();
    let mut p = Patch { osc: [Oscillating { pitch_lfo: 0.5, ..oscillating(clocked) }; 2], lfo_hz: 0.05, ..plain() };
    p.env[0].1.adsr.sustain = 1.0;
    let hz = |cables: &[(J, J)], want| { let mut s = wired(cables); s.wheel(1.0); s.note_on(48, 1.0, &p); peak_hz(&render(&mut s, &p, 1.0)[0][24000..], want, 60) };
    let up = hz(&[(J::wheel, J::key1), (J::velocity, J::fm1)], 2093.0 * 2f64.powf(3.0 / 12.0));
    assert!((up / 2093.0).log2() > 0.24 && (up / 2093.0).log2() < 0.26, "{up}");
}

#[test]
fn an_lfo_can_play_envelope_one_and_the_sampler() {
    let mut p = Patch { cutoff: Hz(60.0), filter_env: 0.8, lfo_hz: 5.0, ..plain() };
    p.env[0].1.adsr = Adsr { attack_s: 0.001, decay_s: 0.05, sustain: 0.0, release_s: 0.05 };
    let bursts = |cables: &[(J, J)]| {
        let mut s = wired(cables);
        s.note_on(45, 1.0, &p);
        let x = &render(&mut s, &p, 2.0)[0];
        let loud: Vec<bool> = x.chunks(480).map(|c| rms(c) > 0.05).collect();
        loud.windows(2).filter(|w| !w[0] && w[1]).count()
    };
    assert_eq!(bursts(&[]), 0);
    assert!((9..=11).contains(&bursts(&[(J::lfo, J::gate1)])), "{}", bursts(&[(J::lfo, J::gate1)]));
    // each key starts it through a cable from the gate, also one that takes over a sounding voice
    let mut s = wired(&[(J::gate, J::gate1)]);
    for _ in 0..3 {
        s.note_on(45, 1.0, &p);
        assert!(rms(&render(&mut s, &p, 0.05)[0][480..]) > 0.05);
        assert!(rms(&render(&mut s, &p, 0.5)[0][20000..]) < 0.05);
    }
    // a sampler that takes the wheel at each cycle of the LFO holds it until the next
    let p = Patch { lfo_hz: 2.0, rows: { let mut r = plain().rows; r[0] = (Origin::Held, Target::Amp, -1.0); r }, ..plain() };
    let mut s = wired(&[(J::wheel, J::sh_in), (J::lfo, J::sh_trig)]);
    s.note_on(45, 1.0, &p);
    render(&mut s, &p, 1.02);
    s.wheel(1.0);
    let held = rms(&render(&mut s, &p, 0.03)[0]);
    render(&mut s, &p, 0.5);
    assert!(held > 0.05 && rms(&render(&mut s, &p, 0.1)[0]) < 0.01, "{held}");
}

#[test]
fn sync_follows_whatever_is_plugged_in() {
    let p = Patch { osc: [oscillating(5), Oscillating { tune: Semis(6.4), sync: true, ..oscillating(4) }], level: [0.0, 0.8], ..plain() };
    let low = |hz, sync, c: &[(J, J)]| { let mut p = p; p.osc[1].sync = sync; let mut s = wired(c); s.note_on(57, 1.0, &p); level(&render(&mut s, &p, 1.0)[0][9600..], hz) };
    let osc1 = low(220.0, true, &[(J::osc1, J::sync2)]);
    assert!(osc1 > 0.03 && low(110.0, true, &[(J::osc1, J::sync2)]) < 0.001 && low(110.0, true, &[(J::sub1, J::sync2)]) > 0.02, "{osc1}");
    assert!(low(220.0, false, &[(J::osc1, J::sync2)]) < 0.003, "the switch still decides");
}

/// The hardest wiring there is, with everything turned up.
#[test]
fn loops_stay_finite_and_within_reach() {
    let mut p = busy();
    (p.resonance, p.drive_db, p.amp_drive, p.level, p.ring, p.noise) = (1.0, 18.0, 1.0, [1.0; 2], 1.0, 1.0);
    (p.pair_resonance, p.pair_high, p.ring_set) = (1.0, p.cutoff, RingSet { mix: 1.0, log_hz: 7.6, depth: 1.0, ..p.ring_set });
    (p.high_peak, p.filter_env, p.filter_lfo, p.filter_key) = (1.0, 1.0, 1.0, 1.0);
    p.osc.iter_mut().for_each(|o| (o.pitch_lfo, o.width_lfo) = (1.0, 1.0));
    p.rows = [
        (Origin::Off, Target::Pitch2, 1.0), (Origin::Off, Target::Cutoff, 1.0), (Origin::Off, Target::Amp, 1.0),
        (Origin::Off, Target::HighPass, -1.0), (Origin::Off, Target::Resonance, 1.0), (Origin::Off, Target::Index1, 1.0),
    ];
    let everywhere = |o: J| ins().fold(Plugged::default(), |p, i| p.with(o as usize, i));
    let wirings = [
        board(&[(J::filter, J::filter_in), (J::hpf, J::hpf_in), (J::voice, J::vca_in), (J::mix, J::in1)]),
        board(&[(J::filter, J::in1), (J::voice, J::in2), (J::hpf, J::in_ring), (J::mix, J::in_noise), (J::filter, J::vca_add), (J::filter, J::row2)]),
        board(&[(J::chorus, J::in1), (J::amp, J::in2), (J::voices, J::filter_in), (J::rm, J::row1), (J::filter, J::fm1), (J::osc2, J::fm1)]),
        board(&[(J::chorus, J::rm_in), (J::chorus, J::amp_in), (J::amp, J::chorus_in), (J::rm, J::out_in)]),
        board(&[(J::amp, J::amp_in), (J::chorus, J::chorus_in), (J::amp, J::rm_in)]),
        board(&[(J::osc1, J::fm2), (J::osc2, J::fm1), (J::osc2, J::key1), (J::osc1, J::key2), (J::filter, J::cut_env), (J::filter, J::cut_lfo), (J::voice, J::cut_key), (J::filter, J::row4)]),
        board(&[(J::ring, J::ring_a), (J::filter, J::ring_b), (J::filter, J::sync2), (J::voice, J::gate1), (J::filter, J::sh_in), (J::filter, J::sh_trig), (J::filter, J::vca_cv), (J::filter, J::row3)]),
        everywhere(J::filter), everywhere(J::chorus), everywhere(J::ring),
    ];
    let wirings: Vec<(usize, Plugged)> = wirings.into_iter().enumerate().collect();
    side_by_side(wirings, |(n, wiring)| {
        for (what, p) in every_part(p) {
            let mut s = Frankensynth::new(SR);
            s.cables(&wiring);
            for n in 0..8 { s.note_on(24 + 11 * n, 1.0, &p) }
            s.wheel(1.0);
            let x = peak(&render(&mut s, &p, 0.2));
            // as `it_never_blows_up` has it without cables
            assert!(x < 30.0, "wiring {n}, {what}: {x}");
            s.all_off();
            render(&mut s, &p, 2.5);
            assert!(s.silent() && peak(&render(&mut s, &p, 0.05)) < 1e-3, "wiring {n}, {what} goes on");
            // and it still works
            s.cables(&Plugged::default());
            s.note_on(60, 1.0, &plain());
            let level = rms(&render(&mut s, &plain(), 0.5)[0][12000..]);
            assert!(level > 0.05, "wiring {n}, {what}: broken afterwards, {level}");
        }
    });
}
/// Soft sounds, so that a step would show.
fn soft() -> Patch {
    let mut p = plain();
    (p.cutoff, p.high_pass, p.high) = (Hz(300.0), 2, Hz(60.0));
    p.osc = [Oscillating { wave: Wave::Triangle, ..oscillating(1) }; 2];
    p.level = [0.6, 0.3];
    (p.osc[1].tune, p.filter_lfo, p.osc[0].pitch_lfo) = (Semis(12.0), 0.2, 0.1);
    p
}

#[test]
fn a_plug_goes_in_and_out_without_a_click() {
    let p = soft();
    let cables = [
        (J::osc2, J::vca_in), (J::osc1, J::vca_add), (J::filter, J::in2), (J::osc2, J::filter_in), (J::mix, J::hpf_in), (J::env1, J::cut_lfo), (J::voices, J::chorus_in),
        (J::osc1, J::out_in), (J::osc2, J::amp_in), (J::held, J::fm1), (J::env1, J::vca_cv), (J::filter, J::vca_add), (J::chorus, J::rm_in),
    ];
    for c in cables {
        let mut s = Frankensynth::new(SR);
        for n in [45, 52] { s.note_on(n, 1.0, &p) }
        render(&mut s, &p, 0.5);
        let mut still = jerk(&render(&mut s, &p, 0.2)[0]);
        for plugged in [board(&[c]), Plugged::default()] {
            s.cables(&plugged);
            let change = jerk(&render(&mut s, &p, 0.1)[0]);
            let after = jerk(&render(&mut s, &p, 0.2)[0]);
            assert!(change < 3.0 * still.max(after) + 2e-4, "{c:?}: {still} {change} {after}");
            still = after;
        }
    }
}

#[test]
fn a_part_changes_with_cables_in_its_slot_without_a_click() {
    let p = soft();
    let cables = [(J::osc1, J::hpf_in), (J::hpf, J::vca_in), (J::filter, J::vca_add), (J::osc2, J::filter_in), (J::lfo, J::cut_env), (J::voices, J::amp_in), (J::env1, J::vca_cv), (J::chorus, J::in_ring)];
    let all = every_part(p);
    for slot in ["osc 1", "osc 2", "high-pass", "filter", "env 1", "env 2", "lfo", "sampler", "ring mod", "amp", "chorus"] {
        let parts: Vec<_> = all.iter().filter(|a| a.0.starts_with(slot)).map(|a| a.1).collect();
        for (i, a) in parts.iter().enumerate() {
            for (j, b) in parts.iter().enumerate().filter(|(j, _)| *j != i) {
                let mut s = wired(&cables);
                for n in [45, 52] { s.note_on(n, 1.0, a) }
                render(&mut s, a, 0.4);
                let still = jerk(&render(&mut s, a, 0.2)[0]);
                let change = jerk(&render(&mut s, b, 0.1)[0]);
                let after = jerk(&render(&mut s, b, 0.2)[0]);
                assert!(change < 3.0 * still.max(after) + 2e-3, "{slot} {i} to {j}: {still} {change} {after}");
            }
        }
    }
}

#[test]
fn envelope_two_ends_every_voice_without_a_step() {
    let mut p = soft();
    p.env[1].1.adsr = Adsr { attack_s: 0.01, decay_s: 0.3, sustain: 1.0, release_s: 0.2 };
    for c in [(J::velocity, J::vca_cv), (J::osc1, J::out_in), (J::osc1, J::chorus_in), (J::velocity, J::amp_in)] {
        let mut s = wired(&[c]);
        s.note_on(45, 1.0, &p);
        let still = jerk(&render(&mut s, &p, 0.5)[0][4800..]);
        s.note_off(45, &p);
        let x = &render(&mut s, &p, 2.0)[0];
        assert!(jerk(x) < 2.0 * still + 1e-3, "{c:?}: {still} {}", jerk(x));
        assert!(s.silent() || s.wires.any() && rms(&x[72000..]) < 1e-5, "{c:?}");
    }
}

#[test]
fn the_gate_as_a_level_makes_no_step() {
    let mut p = soft();
    p.env[1].1.adsr = Adsr { attack_s: 0.01, decay_s: 0.3, sustain: 1.0, release_s: 1.0 };
    let mut s = wired(&[(J::gate, J::vca_cv)]);
    s.note_on(45, 1.0, &p);
    render(&mut s, &p, 0.5);
    let still = jerk(&render(&mut s, &p, 0.3)[0]);
    s.note_on(45, 1.0, &p);
    let again = jerk(&render(&mut s, &p, 0.2)[0]);
    s.note_off(45, &p);
    let gone = jerk(&render(&mut s, &p, 0.2)[0]);
    assert!(again < 3.0 * still && gone < 2e-3, "{still} {again} {gone}");
}

#[test]
fn a_loop_of_shared_modules_is_unplugged_without_a_click_after_the_last_note() {
    let mut p = soft();
    p.env[1].1.adsr.release_s = 0.01;
    let mut s = wired(&[(J::chorus, J::rm_in), (J::osc1, J::amp_in)]);
    s.cables(&board(&[(J::chorus, J::chorus_in), (J::voice, J::out_in)]));
    for (cables, next) in [([(J::chorus, J::rm_in)], vec![]), ([(J::amp, J::out_in)], vec![(J::rm, J::out_in)])] {
        s.cables(&board(&cables));
        for n in [45, 52] { s.note_on(n, 1.0, &p) }
        render(&mut s, &p, 0.5);
        s.all_off();
        let still = jerk(&render(&mut s, &p, 0.1)[0]);
        assert!(!s.voices.iter().any(Voice::active));
        s.cables(&board(&next));
        let change = jerk(&render(&mut s, &p, 0.1)[0]);
        assert!(change < 1.5 * still + 1e-5, "{cables:?}: {still} {change}");
    }
}

#[test]
fn envelope_one_belongs_to_the_key_or_the_cable_but_never_to_neither() {
    let p = Patch { lfo_hz: 40.0, ..soft() };
    let cable = board(&[(J::lfo, J::gate1)]);
    // in and out again, within the time a fade takes
    let mut s = Frankensynth::new(SR);
    s.note_on(45, 1.0, &p);
    render(&mut s, &p, 0.3);
    for c in [cable, Plugged::default()] {
        s.cables(&c);
        render(&mut s, &p, 0.002);
    }
    render(&mut s, &p, 0.5);
    let level = |s: &Frankensynth| s.voices.iter().map(|v| v.outs.get(J::env1 as usize)).fold(0.0, f32::max);
    // the jack is read only while there are cables
    s.cables(&board(&[(J::env1, J::row1)]));
    render(&mut s, &p, 0.05);
    assert!(level(&s) > 0.9 * p.env[0].1.adsr.sustain, "{}", level(&s));
    // out and in again, with a key in between
    let mut s = wired(&[(J::lfo, J::gate1)]);
    s.note_on(45, 1.0, &p);
    render(&mut s, &p, 0.3);
    s.cables(&Plugged::default());
    render(&mut s, &p, 0.002);
    s.cables(&cable);
    s.note_on(52, 1.0, &p);
    render(&mut s, &p, 0.005);
    assert!(s.voices.iter().filter(|v| v.gate).all(|v| v.outs.get(J::env1 as usize) > 0.0));
}

#[test]
fn unplugging_everything_brings_the_first_sound_back() {
    let p = soft();
    let mut s = wired(&[(J::filter, J::in1), (J::lfo, J::gate1), (J::osc2, J::out_in)]);
    s.note_on(45, 1.0, &p);
    render(&mut s, &p, 0.5);
    s.cables(&Plugged::default());
    render(&mut s, &p, 1.0);
    assert!(!s.wires.any());
    let x = rms(&render(&mut s, &p, 0.5)[0]);
    let mut t = Frankensynth::new(SR);
    t.note_on(45, 1.0, &p);
    render(&mut t, &p, 1.5);
    let y = rms(&render(&mut t, &p, 0.5)[0]);
    assert!((x / y - 1.0).abs() < 0.03, "{x} {y}");
}

#[test]
fn nothing_allocates_while_cables_and_parts_change() {
    let all = every_part(busy());
    let mut s = Frankensynth::new(SR);
    let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
    let boards: Vec<Plugged> = outs().flat_map(|o| ins().map(move |i| Plugged::default().with(o, i).with((o + 5) % 23, 23 + (i + 7) % 34))).collect();
    let before = ALLOCATED.get();
    for (i, b) in boards.iter().enumerate() {
        s.cables(b);
        let p = &all[i % all.len()].1;
        if i % 7 == 0 { s.note_on(30 + (i % 60) as u8, 1.0, p) }
        if i % 11 == 0 { s.note_off(30 + (i % 60) as u8, p) }
        for _ in 0..1 + i % 20 { s.render(p, &mut l, &mut r) }
    }
    assert_eq!(ALLOCATED.get(), before);
    assert!(l.iter().chain(&r).all(|v| v.is_finite()));
}

/// With every source off, on a synth that has made no sound yet, without cables and with one that changes nothing here.
#[test]
fn the_filter_starts_to_ring_from_silence() {
    let p = Patch { level: [0.0; 2], filter: 0, cutoff: Hz(1000.0), resonance: 1.0, ..plain() };
    for cables in [&[][..], &[(J::osc1, J::ring_a)]] {
        let mut s = wired(cables);
        s.note_on(60, 1.0, &p);
        let x = rms(&render(&mut s, &p, 1.0)[0][24000..]);
        assert!(x > 0.05, "{cables:?}: {x}");
    }
}
