use super::*;
use crate::places::JACKS;
use crate::settings::{IDS, Settings};
use nih_plug::prelude::*;
use std::f64::consts::TAU;

const SR: f32 = 48000.0;

fn setting(id: &str) -> usize {
    IDS.iter().position(|i| *i == id).unwrap_or_else(|| panic!("no {id}"))
}
/// Every setting as it is at first but for these; frequencies in hertz, and times in seconds.
fn patch(change: &[(&str, f32)]) -> Patch {
    let all = Settings::default();
    let params = all.param_map();
    let mut p = Patch(std::array::from_fn(|i| match params[i].1 {
        // Safety: `all` lives as long as this function
        ParamPtr::FloatParam(f) => unsafe { (*f).value() },
        ParamPtr::IntParam(f) => unsafe { (*f).value() as f32 },
        _ => unreachable!(),
    }));
    for (id, v) in change {
        let i = setting(id);
        p.0[i] = if id.ends_with("_freq") { dial(id, *v) } else { *v };
    }
    p
}
/// Where the dial has to be for these hertz.
fn dial(id: &str, hz: f32) -> f32 {
    if id.starts_with("filter") { return 10.0 * (hz / 5.0).log2() / 4000f32.log2() }
    let slow = ["osc10", "osc11", "osc12"].iter().any(|o| id.starts_with(o));
    5.0 + (hz * if slow { 20.0 } else { 1.0 } / 320.0).log2()
}
fn board(pins: &str) -> Board {
    let b = Board::matrix(JACKS);
    let read = b.read(pins);
    assert_eq!(read.len(), pins.split(',').filter(|p| !p.trim().is_empty()).count(), "{pins}");
    b.set(&read);
    b
}
fn with(pins: &str) -> Desk {
    let mut v = Desk::new(SR);
    v.pins(&board(pins));
    v
}
fn render(v: &mut Desk, p: &Patch, secs: f32) -> Vec<f32> {
    let mut out = vec![0.0; (SR * secs) as usize];
    out.chunks_mut(32).for_each(|c| v.render(p, c, &mut [0.0; 32][..c.len()]));
    out
}
/// Volts of a row while a key is held for `held` of `secs` seconds, one for each sample. The row's module runs because of a pin to a channel or,
/// from the second matrix, to a channel's voltage input.
fn volts(p: &Patch, pins: &str, row: J, key: u8, held: f32, secs: f32) -> Vec<f32> {
    let b = board(pins);
    b.plug((row as usize, if JACKS[row as usize].board == 0 { J::ch8 } else { J::cv_ch4 } as usize, 0));
    let mut v = Desk::new(SR);
    v.pins(&b);
    v.note_on(key, 1.0, p);
    (0..(SR * secs) as usize).map(|i| {
        if i == (SR * held) as usize { v.note_off(key, p) }
        v.render(p, &mut [0.0], &mut [0.0]);
        v.volts[row as usize]
    }).collect()
}
/// The same, once the knobs and pins have settled.
fn steady(p: &Patch, pins: &str, row: J, key: u8) -> Vec<f32> {
    volts(p, pins, row, key, 9.0, 1.3).split_off(SR as usize * 3 / 10)
}
fn ends(x: &[f32]) -> (f32, f32) {
    x.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)))
}
fn swing(x: &[f32]) -> f32 {
    ends(x).1 - ends(x).0
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
/// How often it goes up through nothing in a second, between the first time and the last.
fn hertz(x: &[f32]) -> f32 {
    let ups: Vec<f32> = x.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, w)| i as f32 - w[0] / (w[1] - w[0])).collect();
    if ups.len() < 2 { return 0.0 }
    (ups.len() - 1) as f32 * SR / (ups[ups.len() - 1] - ups[0])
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
fn cents(a: f32, b: f32) -> f32 {
    1200.0 * (a / b).log2()
}
fn db(a: f32) -> f32 {
    20.0 * a.log10()
}
#[track_caller]
fn near(got: f32, want: f32, slack: f32) {
    assert!((got - want).abs() <= slack, "{got} for {want}");
}
/// A row of this name.
fn jack(id: &str) -> J {
    let i = JACKS.iter().position(|j| j.id == id).unwrap_or_else(|| panic!("no {id}"));
    // Safety: `J` numbers the jacks from 0 without gaps
    unsafe { std::mem::transmute::<u8, J>(i as u8) }
}

#[test]
fn every_oscillator_follows_the_keys_and_its_dial() {
    let p = patch(&[("osc1_sine", 0.8), ("osc10_freq", 20.0)]);
    for (n, row, base) in [(1, "osc1_ramp", MIDDLE_C), (2, "osc2_ramp", MIDDLE_C), (6, "osc6_ramp", MIDDLE_C), (7, "osc7_tri", MIDDLE_C), (9, "osc9_square", MIDDLE_C)] {
        for key in [36u8, 60, 96] {
            let x = steady(&p, &format!("upper_pitch > osc{n}_freq"), jack(row), key);
            near(cents(hertz(&x), base * ((key as f32 - 60.0) / 12.0).exp2()), 0.0, 1.5);
        }
    }
    near(cents(hertz(&steady(&p, "", J::osc10_tri, 60)), 20.0), 0.0, 8.0);
    // half a volt is an octave
    let p = patch(&[("left_x", 0.5), ("left_range_x", 0.5f32.sqrt())]);
    near(cents(hertz(&steady(&p, "left_x > osc3_freq", J::osc3_ramp, 60)), 2.0 * MIDDLE_C), 0.0, 1.5);
}

#[test]
fn the_slowest_wave_takes_forty_seconds() {
    // more than four octaves below the end of its dial, which is as low as volts take it
    let p = patch(&[("osc10_freq", 0.5), ("left_x", -1.0), ("left_range_x", 1.0), ("right_x", -1.0), ("right_range_x", 1.0)]);
    let x = volts(&p, "left_x > osc10_freq, right_x > osc10_freq", J::osc10_tri, 60, 99.0, 22.0);
    let (a, b) = (x[SR as usize], x[21 * SR as usize]);
    // half a cycle of a triangle goes from any height to its opposite
    near(a + b, 0.0, 0.03);
}

#[test]
fn levels_at_eight_give_a_volt() {
    let p = patch(&[("osc1_sine", 0.8), ("noise1_level", 0.8), ("filter1_response", 1.0), ("filter5_response", 0.6), ("filter5_freq", 500.0)]);
    for (row, want, slack) in [(J::osc1_sine, 2.0, 0.1), (J::osc1_ramp, 2.0, 0.2), (J::osc7_square, 2.0, 0.3), (J::osc7_tri, 2.0, 0.05), (J::osc12_tri, 2.0, 0.05), (J::noise1, 1.5, 0.2)] {
        near(swing(&steady(&p, "", row, 60)), want, slack);
    }
    // the filters sing at about that
    for row in [J::filter1, J::filter5] {
        let x = swing(&steady(&p, "", row, 60));
        assert!((0.8..3.0).contains(&x), "{row:?} {x}");
    }
}

#[test]
fn the_slow_rows_carry_the_specifications_volts() {
    let p = patch(&[
        ("left_x", 1.0), ("left_range_x", 1.0), ("right_y", -1.0), ("right_range_y", 1.0), ("upper_touch", 1.0), ("random_level1", 1.0), ("random_level2", 1.0),
        ("random_mean", 0.01), ("env1_trap1", 1.0), ("env1_trap2", -1.0),
    ]);
    let last = |row: J, key: u8| *steady(&p, "", row, key).last().unwrap();
    near(last(J::left_x, 60), 2.0, 0.01);
    near(last(J::right_y, 60), -2.0, 0.01);
    near(last(J::upper_touch, 60), 1.5, 0.01);
    near(last(J::upper_pitch, 72), 0.5, 1e-3);
    near(last(J::lower_pitch, 48), -0.5, 1e-3);
    near(last(J::upper_gate, 60), 2.5, 0.01);
    let r = steady(&p, "", J::random1, 60);
    assert!(ends(&r).0 < -2.0 && ends(&r).1 > 2.0 && ends(&r).1 <= 2.5, "{:?}", ends(&r));
    let t = volts(&p, "upper_gate > env1_key", J::env1_t1, 60, 0.2, 1.5);
    near(ends(&t).1, 2.5, 0.01);
    near(ends(&t).0, 0.0, 0.01);
    near(ends(&volts(&p, "upper_gate > env1_key", J::env1_t2, 60, 0.2, 1.5)).0, -2.5, 0.01);
}

#[test]
fn a_column_adds_up_what_is_pinned_to_it_and_the_boards_are_apart() {
    let sum = |pins: &str| {
        let mut v = with(pins);
        (v.volts[J::osc1_sine as usize], v.volts[J::osc2_sine as usize], v.volts[J::random1 as usize]) = (1.0, 0.5, 3.0);
        for _ in 0..5000 { v.wires.step(); }
        v.col(J::ch1, 0) + 100.0 * v.col(J::cv_ch1, 0)
    };
    near(sum("osc1_sine > ch1"), 1.0, 1e-6);
    near(sum("osc1_sine > ch1 red, osc2_sine > ch1"), 1.5, 1e-6);
    near(sum("osc1_sine > ch1 green"), 0.2, 1e-6);
    near(sum("random1 > cv_ch1"), 300.0, 1e-3);
}

#[test]
fn a_high_pass_filter_that_is_pinned_in_late_sings_at_once() {
    let (b, mut v) = (board("osc1_sine > ch1"), Desk::new(SR));
    v.pins(&b);
    v.note_on(60, 1.0, &patch(&[]));
    render(&mut v, &patch(&[]), 0.3);
    let p = patch(&[("filter5_freq", 100.0), ("filter5_response", 0.8), ("filter5_level", 0.8)]);
    render(&mut v, &p, 0.3);
    b.plug((J::filter5 as usize, J::ch2 as usize, 0));
    v.pins(&b);
    render(&mut v, &p, 0.1);
    let x: Vec<f32> = (0..SR as usize / 10).map(|_| { v.render(&p, &mut [0.0], &mut [0.0]); v.volts[J::filter5 as usize] }).collect();
    assert!(swing(&x) > 2.0, "{}", swing(&x));
}

#[test]
fn only_what_is_heard_runs() {
    let run = |pins: &str| { let v = with(pins); (0..MODULES.len()).filter(|m| v.runs(*m)).map(|m| MODULES[m].name).collect::<Vec<_>>() };
    assert!(run("").is_empty());
    assert!(run("osc1_ramp > filter1_in, env1_t1 > osc1_freq").is_empty(), "nothing leads out");
    assert_eq!(run("osc1_ramp > filter1_in, filter1 > ch2, env2_t1 > osc1_freq, osc4_sine > filter2_in"), ["Output channel 2", "Oscillator 1", "Filter 1", "Envelope 2"]);
    assert_eq!(run("osc3_sine > scope_y1"), ["Oscillator 3", "Oscilloscope"]);
    // round a loop
    assert_eq!(run("filter1 > ring1_a, ring1 > filter1_in, ring1 > ch1").len(), 3);
    // a pulled pin still fades, and then its module stops and is at rest
    let b = board("osc1_ramp > reverb1_in, reverb1 > ch1");
    let (mut v, p) = (Desk::new(SR), patch(&[]));
    v.pins(&b);
    v.note_on(60, 1.0, &p);
    render(&mut v, &p, 0.3);
    b.pull(J::reverb1 as usize, J::ch1 as usize);
    v.pins(&b);
    assert!(v.runs(places::REVERB));
    render(&mut v, &p, 0.1);
    assert!(!v.runs(places::REVERB) && v.volts[J::reverb1 as usize] == 0.0);
}

#[test]
fn an_oscillator_is_pulled_into_step_by_another() {
    for (n, row) in [(1, "osc1_ramp"), (7, "osc7_tri"), (10, "osc10_tri")] {
        let at = |hz: f32| hertz(&volts(&patch(&[("osc2_freq", 50.0), (&format!("osc{n}_freq"), hz)]), &format!("osc2_ramp > osc{n}_sync"), jack(row), 60, 9.0, 4.0)[SR as usize..]);
        near(at(152.0), 150.0, 0.1);
        near(at(148.0), 150.0, 0.1);
        near(at(172.0), 172.0, 1.5);
    }
}

#[test]
fn the_low_pass_filters_sing_at_their_dials_and_follow_volts() {
    for (n, hz) in [(1, 100.0), (2, 1000.0), (4, 3000.0), (5, 100.0), (6, 1000.0), (8, 3000.0)] {
        let (freq, response) = (format!("filter{n}_freq"), format!("filter{n}_response"));
        for key in [60u8, 72] {
            let p = patch(&[(&freq, hz), (&response, 0.95)]);
            let x = steady(&p, &format!("upper_pitch > {freq}"), jack(&format!("filter{n}")), key);
            let off = cents(hertz(&x), hz * ((key as f32 - 60.0) / 12.0).exp2());
            println!("filter {n} at {hz} Hz, key {key}: {off:+.0} cents, {:.2} V", swing(&x));
            assert!(off.abs() < 60.0);
        }
    }
}

#[test]
fn the_filters_pass_what_they_should() {
    // a sine an octave or three away from the cutoff, against the open filter
    let through = |n: usize, cutoff: f32, hz: f32| {
        let (freq, level) = (format!("filter{n}_freq"), format!("filter{n}_level"));
        let p = patch(&[("osc1_sine", 0.3), ("osc1_freq", hz), (&freq, cutoff), (&level, 0.8), (&format!("filter{n}_response"), 0.0)]);
        // without the little that the amplifiers' input currents put there
        let x = steady(&p, &format!("osc1_sine > filter{n}_in"), jack(&format!("filter{n}")), 60);
        let mean = x.iter().sum::<f32>() / x.len() as f32;
        rms(&x.iter().map(|x| x - mean).collect::<Vec<_>>())
    };
    let drop = |n: usize, cutoff: f32, a: f32, b: f32| db(through(n, cutoff, b) / through(n, cutoff, a));
    near(drop(1, 500.0, 2000.0, 4000.0), -20.0, 3.0);
    near(drop(5, 4000.0, 800.0, 400.0), -11.5, 0.3);
    assert!(drop(1, 8000.0, 200.0, 400.0).abs() < 0.5);
    assert!(drop(5, 100.0, 1600.0, 3200.0).abs() < 0.5);
}

#[test]
fn the_filter_bank_has_a_band_for_each_octave() {
    for (i, id) in ["bank_62", "bank_125", "bank_250", "bank_500", "bank_1k", "bank_2k", "bank_4k", "bank_8k"].iter().enumerate() {
        let hz = 62.5 * (1 << i) as f32;
        let at = |f: f32| {
            let mut p = patch(&[("osc1_sine", 0.8), ("osc1_freq", f), ("bank_500", 0.0), ("bank_2k", 0.0)]);
            p.0[setting(id)] = 0.8;
            // against what the oscillator gives there, whose C52 takes a decibel at 8 kHz
            rms(&steady(&p, "osc1_sine > bank_in", J::bank, 60)) * (1.0 + (f / 18_700.0).powi(2)).sqrt()
        };
        near(db(at(hz) * 2f32.sqrt()), 0.0, 1.2);
        let off = db(at(if i < 7 { 2.0 * hz } else { 0.5 * hz }) / at(hz));
        assert!((-18.0..-14.0).contains(&off), "{id}: {off}");
    }
}

#[test]
fn a_ring_modulator_keeps_its_inputs_out() {
    let p = patch(&[("osc1_sine", 0.6), ("osc2_sine", 0.6), ("osc1_freq", 763.0)]);
    let x = steady(&p, "osc1_sine > ring2_a, osc2_sine > ring2_b", J::ring2, 60);
    let (a, b) = (763.0, MIDDLE_C as f64);
    let (made, left) = (level(&x, a + b).min(level(&x, a - b)), level(&x, a).max(level(&x, b)));
    assert!(made > 0.1 && left < made * 0.01, "{left} {made}");
    // the specification has one input alone 60 dB down
    let alone = steady(&p, "osc1_sine > ring2_a", J::ring2, 60);
    let dry = steady(&p, "", J::osc1_sine, 60);
    assert!(db(rms(&alone) / rms(&dry)) < -55.0, "{}", db(rms(&alone) / rms(&dry)));
    near(db((level(&alone, a) / level(&dry, a)) as f32), -60.0, 1.5);
}

#[test]
fn an_envelope_goes_through_its_four_times_and_its_shaper_covers_sixty_decibels() {
    let p = patch(&[("env1_mode", 2.0), ("env1_delay", 0.1), ("env1_attack", 0.1), ("env1_on", 0.2), ("env1_decay", 0.4), ("env1_trap1", 1.0), ("osc1_sine", 0.8)]);
    let t = volts(&p, "upper_gate > env1_key", J::env1_t1, 60, 0.01, 1.0);
    for (s, want) in [(0.05, 0.0), (0.15, 0.5), (0.3, 1.0), (0.6, 0.5), (0.9, 0.0)] { near(t[(s * SR) as usize] / 2.5, want, 0.02) }
    let x = volts(&p, "upper_gate > env1_key, osc1_sine > env1_in", J::env1, 60, 0.01, 1.0);
    let at = |s: f32| rms(&x[(s * SR) as usize..][..960]);
    near(db(at(0.59) / at(0.3)), -30.0, 1.5);
    assert!(at(0.95) < 1e-6);
    // half a volt more doubles a time
    let p = patch(&[("env1_mode", 2.0), ("env1_decay", 0.2), ("left_x", 0.5), ("left_range_x", 1.0)]);
    let long = |pins: &str| volts(&p, &format!("upper_gate > env1_key{pins}"), J::env1_t1, 60, 0.01, 1.5).iter().rposition(|v| *v > 0.0).unwrap() as f32 / SR - 0.057;
    near(long(", left_x > env1_decay") / long(""), 4.0, 0.1);
}

#[test]
fn a_sound_or_a_button_starts_an_envelope() {
    // a 5 Hz triangle through nothing: five rounds in a second
    let p = patch(&[("env2_mode", 1.0), ("osc7_freq", 5.0), ("env2_on", 0.01), ("env2_decay", 0.02), ("env2_attack", 0.002), ("env2_trap1", 1.0)]);
    let rounds = |x: &[f32]| x.windows(2).filter(|w| w[0] <= 1.0 && w[1] > 1.0).count();
    let n = rounds(&volts(&p, "osc7_tri > env2_trig", J::env2_t1, 60, 9.0, 1.0));
    assert!((5..=6).contains(&n), "{n}");
    // the button wakes it, and holds it
    let mut v = with("env2_t1 > cv_ch1");
    let button = patch(&[("env2_button", 1.0), ("env2_trap1", 1.0)]);
    render(&mut v, &p, 0.6);
    assert!(v.silent());
    render(&mut v, &button, 0.4);
    near(v.volts[J::env2_t1 as usize], 2.5, 0.01);
}

#[test]
fn a_voltage_opens_a_channel_by_six_decibels_for_half_a_volt() {
    let at = |volts: f32| {
        let p = patch(&[("left_x", volts / 2.0), ("left_range_x", 1.0), ("out1_level", 0.7), ("osc1_sine", 0.3)]);
        rms(&steady(&p, "osc1_sine > ch1, left_x > level1", J::out1, 60))
    };
    near(db(at(0.5) / at(0.0)), 6.02, 0.1);
    near(db(at(0.0) / at(-1.0)), 12.04, 0.3);
}

#[test]
fn a_follower_and_a_pitch_converter_turn_a_sound_into_volts() {
    let follow = |level: f32| *steady(&patch(&[("osc1_sine", level), ("osc1_freq", 2000.0)]), "osc1_sine > follow1_in", J::follow1, 60).last().unwrap();
    // twice as loud is half a volt more, which opens a channel by as much
    near(follow(0.8) - follow(0.8 / 2f32.sqrt()), 0.5, 0.02);
    near(follow(0.0), 0.0, 1e-6);
    for key in [36u8, 60, 91] {
        let p = patch(&[]);
        near(*steady(&p, "osc1_ramp > pitch_in, upper_pitch > osc1_freq", J::pitch_out, key).last().unwrap(), (key as f32 - 60.0) / 24.0, 0.005);
    }
}

#[test]
fn a_slew_limiter_takes_its_time_and_follows_volts() {
    // the key's 2.5 V at 0.1 s a volt, and at four times that
    let p = patch(&[("slew1_time", 0.1), ("left_x", 0.5), ("left_range_x", 1.0)]);
    let there = |pins: &str| volts(&p, &format!("upper_gate > slew1_in{pins}"), J::slew1, 60, 9.0, 2.0).iter().position(|v| *v > 2.49).unwrap() as f32 / SR;
    near(there(""), 0.25, 0.01);
    near(there(", left_x > slew1_rate"), 1.0, 0.05);
}

#[test]
fn the_reverb_rings_on_and_its_mix_follows_volts() {
    let pins = "osc1_ramp > env1_in, upper_gate > env1_key, env1 > reverb1_in, reverb1 > ch1";
    let tail = |p: &Patch, pins: &str| {
        let mut v = with(pins);
        v.note_on(60, 1.0, p);
        render(&mut v, p, 0.2);
        v.note_off(60, p);
        rms(&render(&mut v, p, 0.7)[SR as usize * 3 / 10..])
    };
    let p = |mix: f32| patch(&[("reverb1_mix", mix), ("env1_decay", 0.05), ("left_x", 1.0), ("left_range_x", 1.0)]);
    let (wet, dry) = (tail(&p(1.0), pins), tail(&p(0.0), pins));
    assert!(wet > 30.0 * dry.max(1e-5) && wet > 1e-3, "{wet} {dry}");
    near(tail(&p(0.0), &format!("{pins}, left_x > reverb1_mix")) / wet, 0.5, 0.1);
}

#[test]
fn a_loaded_drone_waits_for_a_touch_and_the_last_ones_reverb_is_gone() {
    let p = patch(&[]);
    let b = board("osc1_ramp > reverb1_in, reverb1 > ch1");
    let mut v = Desk::new(SR);
    v.pins(&b);
    assert!(rms(&render(&mut v, &p, 0.5)) == 0.0 && v.silent());
    // any key starts it, and it goes on without
    v.note_on(60, 1.0, &p);
    v.note_off(60, &p);
    render(&mut v, &p, 0.5);
    assert!(rms(&render(&mut v, &p, 0.5)) > 0.02);
    // the next patch is quiet again, whatever its buttons
    b.set(&b.read("reverb1 > ch1"));
    v.pins(&b);
    render(&mut v, &patch(&[("env1_button", 1.0)]), 0.3);
    assert!(rms(&render(&mut v, &patch(&[("env1_button", 1.0)]), 0.5)) == 0.0);
    v.note_on(60, 1.0, &p);
    assert!(rms(&render(&mut v, &p, 0.5)) < 1e-4);
    // a held key goes on through a load
    b.set(&b.read("osc2_ramp > ch1"));
    v.pins(&b);
    render(&mut v, &p, 0.1);
    assert!(rms(&render(&mut v, &p, 0.3)) > 0.05);
    v.all_off();
    render(&mut v, &p, 0.1);
    assert!(v.silent());
}

#[test]
fn the_wheels_move_the_left_joystick_once_it_is_pinned() {
    let p = patch(&[("left_range_x", 1.0), ("left_range_y", 1.0)]);
    let at = |pins: &str, row: J| { let mut v = with(pins); v.bend(1.0); v.wheel(0.5); v.note_on(60, 1.0, &p); render(&mut v, &p, 0.3); v.volts[row as usize] };
    near(at("", J::upper_pitch), 2.0 / 24.0, 1e-3);
    near(at("left_x > osc1_freq", J::upper_pitch), 0.0, 1e-3);
    near(at("left_x > osc1_freq", J::left_x), 2.0, 0.01);
    near(at("", J::left_y), 1.0, 0.01);
}

const RECORDS: &str = "upper_pitch > seq_ace_in, upper_touch > seq_bdf_in, upper_gate > seq_key_in, seq_a > osc1_freq, seq_key1 > env1_key, osc1_ramp > env1_in, env1 > ch1";

#[test]
fn the_sequencer_records_the_keys_through_its_pins_and_plays_them_back_in_tune() {
    // 50 counts a second, with the counts and the keys as they are pinned
    let rate = |hz: f32| 0.04 + 0.96 * (hz / 0.2).log10() / 3.0;
    let own = [("seq_clock", 0.0), ("seq_rate", rate(50.0)), ("env1_on", 0.002)];
    let with = |more: &[(&str, f32)]| patch(&[&own[..], more].concat());
    let (still, run, rec) = (with(&[]), with(&[("seq_run", 1.0)]), with(&[("seq_run", 1.0), ("seq_record", 1.0)]));
    let mut v = Desk::new(SR);
    v.pins(&board(RECORDS));
    // RECORD as a project has it records nothing
    render(&mut v, &rec, 0.6);
    v.note_on(50, 1.0, &rec);
    render(&mut v, &rec, 0.2);
    v.note_off(50, &rec);
    assert!(v.seq.tape.is_empty());
    v.all_off();
    render(&mut v, &still, 0.1);
    // pressed, and running, it does
    render(&mut v, &rec, 0.1);
    for key in [60u8, 67] {
        v.note_on(key, 0.5, &rec);
        render(&mut v, &rec, 0.2);
        v.note_off(key, &rec);
        render(&mut v, &rec, 0.2);
    }
    render(&mut v, &still, 0.1);
    let all = v.seq.tape.events();
    assert_eq!(all.iter().map(|e| (e.layer, e.first, e.stop - e.start)).collect::<Vec<_>>(), [(0, 24, 10), (0, 31, 10)], "{}", v.seq.tape.text());
    assert!(all[0].second > 24 && all[1].start - all[0].start == 20);
    // back to the start, and round
    v.all_off();
    render(&mut v, &still, 0.1);
    render(&mut v, &run, all[1].start as f32 / 50.0 + 0.02);
    let x = render(&mut v, &run, 0.17);
    near(cents(hertz(&x), MIDDLE_C * (7.0f32 / 12.0).exp2()), 0.0, 3.0);
    assert_eq!(v.sounding(), 1 << 67);
}

/// A host resets when its song starts, and so after RECORD has been pressed.
#[test]
fn a_reset_leaves_record_as_it_is() {
    let own = [("seq_clock", 0.0), ("seq_rate", 0.8), ("seq_run", 1.0)];
    let (still, rec) = (patch(&own), patch(&[&own[..], &[("seq_record", 1.0)]].concat()));
    let b = board(RECORDS);
    for resets in [[true, false], [false, true], [true, true]] {
        let mut v = Desk::new(SR);
        v.pins(&b);
        render(&mut v, &still, 0.6);
        if resets[0] { v.reset() }
        v.pins(&b);
        render(&mut v, &still, 0.1);
        render(&mut v, &rec, 0.1);
        if resets[1] { v.reset() }
        v.pins(&b);
        for key in [60, 64, 67] {
            v.note_on(key, 0.5, &rec);
            render(&mut v, &rec, 0.2);
            v.note_off(key, &rec);
            render(&mut v, &rec, 0.2);
        }
        render(&mut v, &still, 0.1);
        assert_eq!(v.seq.tape.events().iter().map(|e| e.first).collect::<Vec<_>>(), [24, 28, 31], "{resets:?}");
    }
}

#[test]
fn a_loop_through_the_reset_keeps_time_and_the_song_starts_it() {
    let tape = Arc::new(Tape::default());
    tape.load(&Tape::parse("1 0 4 24 24, 4 8 9").unwrap());
    let mut v = with("key4 > seq_reset, seq_key1 > env1_key, osc1_ramp > env1_in, env1 > ch1");
    v.tape(&tape);
    // sixteen counts to a beat at 120: a round is a quarter of a second
    let p = patch(&[("seq_run", 1.0), ("seq_division", 4.0)]);
    render(&mut v, &p, 0.6);
    assert!(v.silent(), "a patch doesn't start by itself");
    let (mut on, mut was) = (Vec::new(), false);
    for i in 0..(3.0 * SR) as usize / 32 {
        v.transport(&synth_dsp::arp::Transport { tempo: 120.0, beat: Some(i as f64 * 64.0 / SR as f64) });
        v.render(&p, &mut [0.0; 32], &mut [0.0; 32]);
        let key = v.volts[J::seq_key1 as usize] > 0.1;
        if key && !was { on.push(i as i32 * 32) }
        was = key;
    }
    assert_eq!(on.len(), 12, "{on:?}");
    assert!(on.iter().enumerate().all(|(n, at)| (at - 12_000 * n as i32).abs() <= 64), "{on:?}");
}

#[test]
fn a_song_that_already_plays_starts_it_and_a_loaded_patch_does_not_record() {
    let song = |i: usize| synth_dsp::arp::Transport { tempo: 120.0, beat: Some(i as f64 * 64.0 / SR as f64) };
    let p = patch(&[("seq_run", 1.0), ("seq_record", 1.0)]);
    let mut v = Desk::new(SR);
    let b = board("osc1_ramp > ch1");
    let play = |v: &mut Desk, blocks: std::ops::Range<usize>| {
        let mut most = 0f32;
        for i in blocks {
            v.transport(&song(i));
            v.pins(&b);
            let mut x = [0.0; 32];
            v.render(&p, &mut x, &mut [0.0; 32]);
            most = x.iter().fold(most, |m, x| m.max(x.abs()));
        }
        most
    };
    assert!(play(&mut v, 0..200) > 0.05, "the first block is in the middle of a song");
    v.reset();
    assert!(play(&mut v, 200..400) > 0.05, "and after a reset");
    // RECORD was on before the load, and is in what was loaded
    v.armed = true;
    b.set(&b.cables());
    play(&mut v, 400..401);
    assert!(!v.armed);
}

#[test]
fn a_channels_switch_fades() {
    let mut v = with("osc1_sine > ch1");
    let p = patch(&[("osc1_sine", 0.8), ("osc1_freq", 60.0)]);
    v.note_on(60, 1.0, &p);
    let mut x = render(&mut v, &p, 0.3).split_off((0.2 * SR) as usize);
    x.extend(render(&mut v, &patch(&[("osc1_sine", 0.8), ("osc1_freq", 60.0), ("out1_on", 0.0)]), 0.1));
    let step = x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    assert!(step < 0.005 && x[x.len() - 2000..].iter().all(|x| x.abs() < 0.05), "{step}");
}

#[test]
fn the_displays_show_what_the_engine_does() {
    let s = Screen::default();
    let p = patch(&[("osc1_sine", 0.8), ("osc1_freq", 500.0), ("env1_on", 1.0), ("env1_trap1", 0.0)]);
    let mut v = with("osc1_sine > ch3, osc1_sine > counter, osc1_sine > scope_y1, upper_gate > env1_key, env1_t1 > osc1_freq");
    v.note_on(60, 1.0, &p);
    render(&mut v, &p, 0.5);
    v.show(&s);
    near(s.get(show::HERTZ), 500.0, 1.0);
    near(s.get(show::METERS + 2), 1.0, 0.05);
    assert_eq!((s.get(show::METERS), s.get(show::LAMPS), s.get(show::LAMPS + 1), s.get(show::SCOPE)), (0.0, 1.0, 0.0, 1.0));
    // twenty milliseconds of it: ten waves, the first from nothing upwards
    let trace: Vec<f32> = (0..show::TRACE).map(|i| s.get(show::TRACES + i)).collect();
    assert!(trace[0].abs() < 0.1 && trace[3] > trace[0]);
    near(trace.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f32, 9.0, 1.0);
}

/// A filter whose last pin comes out and goes in again starts from rest, and doesn't sing on.
#[test]
fn a_low_pass_filter_rests_without_pins() {
    let p = patch(&[("filter1_freq", 100.0), ("filter1_response", 0.9)]);
    let mut v = with("filter1 > ch1");
    v.note_on(60, 1.0, &p);
    render(&mut v, &p, 1.0);
    assert!(v.volts[J::filter1 as usize] != 0.0 && swing(&render(&mut v, &p, 0.1)) > 0.05);
    v.pins(&board(""));
    render(&mut v, &p, 0.1);
    v.pins(&board("filter1 > ch1"));
    let volts: Vec<f32> = (0..48).map(|_| { render(&mut v, &p, 1.0 / SR); v.volts[J::filter1 as usize] }).collect();
    assert!(swing(&volts) < 1e-2, "it sings on");
}

/// A low filter behind a shut envelope follows its input through a pause, as the circuit does: the note after it is the same, to the last bit, as when another channel hears the
/// filter all the time. One that stood still meanwhile would begin with a thump.
#[test]
fn a_note_after_a_pause_finds_a_low_filter_where_it_would_have_gone() {
    for filter in ["filter1", "filter5"] {
        let p = patch(&[(&*format!("{filter}_freq"), 60.0), (&*format!("{filter}_response"), 0.0), ("env1_attack", 0.002), ("env1_decay", 0.05)]);
        let pins = format!("osc1_ramp > {filter}_in, {filter} > env1_in, upper_gate > env1_key, env1 > ch1");
        let note = |pins: &str| {
            let mut v = with(pins);
            v.note_on(60, 1.0, &p);
            render(&mut v, &p, 0.3);
            v.note_off(60, &p);
            render(&mut v, &p, 4.0);
            v.note_on(60, 1.0, &p);
            (0..SR as usize / 5).map(|_| { v.render(&p, &mut [0.0], &mut [0.0]); v.volts[J::env1 as usize] }).collect::<Vec<_>>()
        };
        let (alone, heard) = (note(&pins), note(&format!("{pins}, {filter} > ch2")));
        assert!(swing(&alone) > 1e-3 && alone == heard, "{filter}: {} and {}", swing(&alone), swing(&heard));
    }
}

/// A filter that comes in rests where its dial and its column put it, wherever they were before, and after silence too. From elsewhere it would thump by volts.
#[test]
fn a_filter_comes_in_without_a_thump() {
    let moves = [(1000.0, 5.0, 0.0), (5.0, 1000.0, 0.0), (1000.0, 5.0, 1.0), (20.0, 20.0, 1.0)];
    for ((was, is, stick), n) in moves.into_iter().flat_map(|m| [(m, 1), (m, 5)]) {
        let jack = J::filter1 as usize + n - 1;
        let set = |hz: f32| patch(&[(&format!("filter{n}_freq"), hz), (&format!("filter{n}_response"), 0.3), ("left_y", stick), ("left_range_y", 1.0)]);
        let (alone, p) = (format!("left_y > filter{n}_freq"), set(is));
        let pins = &format!("{alone}, filter{n} > ch1");
        let peak = |v: &mut Desk| (0..4800).fold(0.0f32, |m, _| { render(v, &p, 1.0 / SR); m.max(v.volts[jack].abs()) });
        let (b, mut v) = (board(pins), with(pins));
        v.note_on(60, 1.0, &set(was));
        render(&mut v, &set(was), 0.2);
        for (pins, secs) in [(&alone, 0.5), (pins, 0.0)] {
            b.set(&b.read(pins));
            v.pins(&b);
            render(&mut v, &p, secs);
        }
        assert!(n > 4 || v.fresh[0], "it never stopped");
        let back = peak(&mut v);
        let mut v = with(pins);
        // a pin fades in, but not in silence
        render(&mut v, &p, 0.1);
        v.note_on(60, 1.0, &p);
        let first = peak(&mut v);
        println!("filter {n}, {was} to {is} Hz, joystick {stick}: {back:.4} V, from silence {first:.4} V");
        assert!(back < 0.03 && first < 0.03);
    }
}

/// Every hole with every colour, or a third of them, and knobs anywhere: nothing runs away, and it is a synth again once the pins are out.
#[test]
fn any_pins_with_any_knobs_stay_in_bounds() {
    let mut n = Noise::new(77);
    let all = Settings::default();
    let params = all.param_map();
    let mut rnd = move || 0.5 + 0.5 * n.next();
    for round in 0..14 {
        let full = round < 4;
        let mut p = patch(&[]);
        for (i, (id, ptr, _)) in params.iter().enumerate() {
            let at = if full { (round % 2) as f32 } else { rnd() };
            // keys stay where they are, or the last part would have nothing to play
            // Safety: `all` lives as long as this function
            if !id.starts_with("keys") { p.0[i] = unsafe { ptr.preview_plain(at) } }
        }
        let b = Board::matrix(JACKS);
        let mut pins = Vec::new();
        for board in 0..2 {
            for row in b.side(board, true) { for c in b.side(board, false) { if full || rnd() < 0.3 { pins.push((row, c, if full { round as u8 / 2 } else { (rnd() * 2.99) as u8 })) } } }
        }
        b.set(&pins);
        let mut v = Desk::new(SR);
        v.pins(&b);
        v.note_on(60, 1.0, &p);
        let x = render(&mut v, &p, 0.4);
        assert!(x.iter().all(|y| y.is_finite() && y.abs() <= 1.0), "round {round}");
        assert!(v.volts.iter().all(|y| y.is_finite() && y.abs() <= MOST), "round {round}: {:?}", v.volts);
        let p = patch(&[]);
        b.set(&b.read("osc1_ramp > ch1"));
        v.pins(&b);
        render(&mut v, &p, 0.5);
        near(cents(hertz(&render(&mut v, &p, 0.5)), MIDDLE_C), 0.0, 2.0);
    }
}

/// What the one late step in a loop costs, against one of an eighth the length. `cargo test -p deske71 late -- --nocapture` prints it.
#[test]
fn one_late_step_costs_little_in_a_loop() {
    // the filter's output through a high-pass filter that is far below, and fed back, with RESPONSE where it just sings: with that it does so at another
    // pitch, which depends on the delay
    let run = |sr: f32, hz: f32, pins: &str, response: f32| {
        let p = patch(&[("filter1_freq", hz), ("filter1_response", response), ("filter5_freq", 5.0), ("filter5_response", 0.0), ("filter5_level", 0.4)]);
        let mut v = Desk::new(sr);
        v.pins(&board(&format!("filter1 > ch1{pins}")));
        v.note_on(60, 1.0, &p);
        let skip = (0.6 * sr) as usize;
        let x: Vec<f32> = (0..(0.9 * sr) as usize).map(|_| { v.render(&p, &mut [0.0], &mut [0.0]); v.volts[J::filter1 as usize] }).skip(skip).collect();
        let mean = x.iter().sum::<f32>() / x.len() as f32;
        let x: Vec<f32> = x.iter().map(|y| y - mean).collect();
        (hertz(&x) * sr / SR, swing(&x))
    };
    let back = ", filter1 > filter5_in, filter5 > filter1_in";
    for (hz, pins, response, most) in [(300.0, back, 0.57, 5.0), (1000.0, back, 0.57, 13.0), (3000.0, back, 0.57, 33.0), (300.0, "", 0.9, 5.0), (1000.0, "", 0.9, 5.0), (3000.0, "", 0.9, 12.0)] {
        let (now, short) = (run(SR, hz, pins, response), run(8.0 * SR, hz, pins, response));
        let off = cents(now.0, short.0);
        println!("{hz} Hz, {}: {:.1} Hz {:.2} V against {:.1} Hz {:.2} V, {off:+.0} cents", if pins.is_empty() { "alone" } else { "loop" }, now.0, now.1, short.0, short.1);
        assert!(short.1 > 0.3 && off.abs() < most);
    }
}

/// `cargo test --release -p deske71 folds -- --ignored --nocapture`: how far what folds back lies below the wave, through an open channel.
#[test]
#[ignore = "a measurement"]
fn folds() {
    for (row, pins) in [("osc1_ramp", ""), ("osc7_square", ""), ("osc7_tri", ""), ("osc1_ramp", ", osc2_ramp > osc1_sync"), ("osc7_square", ", osc2_ramp > osc7_sync")] {
        for hz in [523.0f64, 2093.0, 4186.0] {
            let slave = if pins.is_empty() { hz } else { 2.03 * hz } as f32;
            let p = patch(&[("osc1_freq", slave), ("osc7_freq", slave), ("osc2_freq", hz as f32), ("out1_level", 0.7)]);
            let mut v = with(&format!("{row} > ch1{pins}"));
            v.note_on(60, 1.0, &p);
            let x = render(&mut v, &p, 1.3).split_off(SR as usize * 3 / 10);
            let main = (1..6).map(|n| level(&x, n as f64 * hz)).fold(0.0, f64::max);
            // everything between the harmonics that can be heard
            let worst = (1..150).map(|k| k as f64 * 100.0 + 37.0).chain((1..200).map(|n| (SR as f64 - n as f64 * hz).abs()).chain((1..200).map(|n| (2.0 * SR as f64 - n as f64 * hz).abs())))
                .filter(|f| *f < 16_000.0 && *f > 30.0 && ((f / hz) - (f / hz).round()).abs() * hz > 8.0).map(|f| level(&x, f)).fold(0.0, f64::max);
            println!("{row}{pins} at {hz} Hz: {:.0} dB", 20.0 * (worst / main).log10());
        }
    }
}

/// `cargo test --release -p deske71 cost -- --ignored --nocapture`: percent of one core for a second of sound.
#[test]
#[ignore = "a measurement"]
fn cost() {
    let p = patch(&[]);
    let every = |b: &Board| (0..2).flat_map(|m| b.side(m, true).flat_map(move |r| b.side(m, false).map(move |c| (r, c, 0)))).collect::<Vec<_>>();
    let one_each = |b: &Board| (0..2).flat_map(|m| {
        let rows: Vec<_> = b.side(m, true).collect();
        b.side(m, false).enumerate().map(move |(i, c)| (rows[i % rows.len()], c, 0)).collect::<Vec<_>>()
    }).collect::<Vec<_>>();
    for (name, pins) in [("nothing", Some("")), ("first pins", Some(PLUGGED)), ("a pin in every column", None), ("every hole", None)] {
        let b = Board::matrix(JACKS);
        b.set(&match pins { Some(t) => b.read(t), None if name.starts_with('a') => one_each(&b), None => every(&b) });
        let mut v = Desk::new(SR);
        v.pins(&b);
        v.note_on(60, 1.0, &p);
        render(&mut v, &p, 0.2);
        let best = (0..5).map(|_| { let t = std::time::Instant::now(); render(&mut v, &p, 2.0); t.elapsed().as_secs_f32() / 2.0 }).fold(f32::MAX, f32::min);
        println!("{name}: {:.2} %", 100.0 * best);
    }
}

/// Its circuits are made once for each rate and copied: an engine plays as the first did, whatever that has played since, and two at once don't hear each other.
/// Nothing is made as it plays, nor for a reset.
#[test]
fn an_engine_is_as_new_after_another_has_played() {
    let p = patch(&[("filter1_freq", 900.0), ("filter5_freq", 300.0), ("osc2_sine", 0.8)]);
    let new = || with("noise1 > filter1_in, filter1 > filter5_in, filter5 > ring1_a, osc2_sine > ring1_b, ring1 > ch1, filter1 > ch2, filter5 > ch3");
    let mut first = new();
    let (mut beside, made) = (new(), synth_dsp::made::asked());
    let play = |v: &mut Desk| {
        v.note_on(48, 1.0, &p);
        render(v, &p, 0.3)
    };
    let want = play(&mut first);
    assert!(rms(&want) > 1e-3 && play(&mut first) != want);
    first.reset();
    play(&mut first);
    assert_eq!(synth_dsp::made::asked(), made);
    assert!(play(&mut beside) == want && play(&mut new()) == want);
}
