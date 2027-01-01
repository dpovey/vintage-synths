use super::*;
use std::f64::consts::TAU;

const SR: f32 = 48000.0;

/// Everything at a clear setting: sources at full level, the filter open, the envelope waiting for a key.
fn plain() -> Patch {
    Patch {
        freq: [6.0, 6.0, 8.0], shape: [0.5; 3], levels: [[1.0, 0.0], [0.0, 1.0], [0.0, 1.0]], colour: 0.5, noise: 1.0, tone: [0.5; 2], level: [0.6; 2],
        pan: [0.5; 2], filter_freq: 10.0, response: 0.0, filter: 1.0, ring: 1.0, attack: Secs(0.002), on: Secs(0.0), decay: Secs(0.05), off: 10.0, trapezoid: 1.0,
        envelope: 1.0, mix: 0.2, reverb: 1.0, spread: [1.0; 2], touch: 0.5, range: [0.5; 2], stick: [0.0; 2], attack_button: false, signal: false,
        sequencer: Mode::Still, length: Secs(25.0), by_sequencer: false, raise: 0.0, random: false,
    }
}
fn board(pins: &str) -> Board {
    let b = Board::matrix(JACKS);
    let read = b.read(pins);
    assert_eq!(read.len(), pins.split(',').filter(|p| !p.trim().is_empty()).count(), "{pins}");
    b.set(&read);
    b
}
fn with(pins: &str) -> Voice {
    let mut v = Voice::new(SR);
    v.pins(&board(pins));
    v
}
fn render(v: &mut Voice, p: &Patch, secs: f32) -> Vec<f32> {
    let mut out = vec![0.0; (SR * secs) as usize];
    out.chunks_mut(32).for_each(|c| v.render(p, c, &mut [0.0; 32][..c.len()]));
    out
}
/// Volts of a row while a key is held for `held` of `secs` seconds, one for each sample.
fn volts(p: &Patch, pins: &str, row: J, key: u8, held: f32, secs: f32) -> Vec<f32> {
    let mut v = with(pins);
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
#[track_caller]
fn near(got: f32, want: f32, slack: f32) {
    assert!((got - want).abs() <= slack, "{got} for {want}");
}

#[test]
fn the_keyboard_tunes_both_oscillators_through_a_red_pin() {
    for (row, pins) in [(J::osc1, "key_pitch > osc1_freq red"), (J::osc2, "key_pitch > osc2_freq red")] {
        for key in [36, 48, 60, 72, 84] {
            near(cents(hertz(&steady(&plain(), pins, row, key)), 440.0 * ((key as f32 - 69.0) / 12.0).exp2()), 0.0, 1.5);
        }
    }
    // a white pin is off by up to 5 % of the interval, and without a pin the keys do nothing
    let off = cents(hertz(&steady(&plain(), "key_pitch > osc1_freq", J::osc1, 84)), 1046.5);
    assert!((5.0..120.0).contains(&off.abs()), "{off}");
    near(cents(hertz(&steady(&plain(), "", J::osc1, 84)), MIDDLE_C), 0.0, 1.5);
}

#[test]
fn the_dials_are_marked_as_the_service_notes_say() {
    for (hz, want) in [(oscillator_hz(0, 8.0), 2093.0), (oscillator_hz(1, 6.0), 261.6), (oscillator_hz(2, 8.0), 62.5), (filter_hz(5.0), 261.6)] { near(hz / want, 1.0, 0.01) }
}

#[test]
fn every_row_carries_its_volts() {
    let p = plain();
    let one = |first, second| Patch { levels: [[first, second]; 3], ..p };
    // lowest and highest: no wave has its middle at 0 V. Two outputs share the row of oscillators 1 and 2, and halve each other
    for (row, p, want) in [
        (J::osc1, one(1.0, 0.0), (-0.90, 0.89)), (J::osc1, one(0.0, 1.0), (-0.90, 1.33)), (J::osc2, one(1.0, 0.0), (-1.28, 1.13)), (J::osc2, one(0.0, 1.0), (-0.55, 1.48)),
        (J::osc3_sq, one(1.0, 0.0), (-2.57, 2.27)), (J::osc3_ramp, one(0.0, 1.0), (-1.28, 2.95)),
        (J::osc2, Patch { shape: [1.0; 3], ..one(0.0, 1.0) }, (-2.63, 1.07)), (J::osc3_ramp, Patch { shape: [0.0; 3], ..one(0.0, 1.0) }, (-4.74, 2.24)),
    ] {
        let got = ends(&steady(&p, "", row, 60));
        near(got.0, want.0, 0.04);
        near(got.1, want.1, 0.04);
    }
    // noise is counted as an engineer reads it off a screen, six times its rms
    near(6.0 * rms(&steady(&p, "", J::noise, 60)), 3.0, 0.3);
    // the trapezoid goes from +2.8 to -3.05, and rests high
    let t = volts(&Patch { decay: Secs(0.2), ..p }, "", J::trapezoid, 60, 0.2, 0.8);
    near(ends(&t).0, -3.05, 0.05);
    near(t[t.len() - 1], 2.8, 0.05);
    let stick = Patch { stick: [1.0, -1.0], range: [1.0; 2], ..p };
    near(steady(&stick, "", J::stick_x, 60)[40_000], 1.5, 0.01);
    near(steady(&stick, "", J::stick_y, 60)[40_000], -1.5, 0.01);
    near(steady(&p, "", J::key_pitch, 84)[100], 0.64, 1e-3);
}

#[test]
fn a_column_adds_up_what_is_pinned_to_it() {
    let sum = |pins: &str| { let mut v = with(pins); v.volts[J::osc1 as usize] = 1.0; v.volts[J::osc2 as usize] = 0.5; for _ in 0..5000 { v.grid.settle() } v.at(J::ch1) };
    near(sum("osc1 > ch1 red"), 1.0, 1e-6);
    near(sum("osc1 > ch1 red, osc2 > ch1 red"), 1.5, 1e-6);
    near(sum("osc1 > ch1"), 1.0, 0.05);
    near(sum("osc1 > ch1 green"), 0.194, 0.011);
    // a pin has its own value, the same every time
    assert_eq!(strength(2, 0, 0), strength(2, 0, 0));
    assert_ne!(strength(2, 0, 0), strength(3, 0, 0));
}

#[test]
fn the_filter_sings_at_its_dial_and_follows_volts() {
    // higher up it is half a semitone flat of its dial, as the circuit is: filter.rs
    for (dial, stick, want) in [(5.0, 0.0, 261.6), (7.0, 0.0, 1163.0), (5.0, 0.4 / 1.5, 1013.0)] {
        let p = Patch { filter_freq: dial, response: 1.0, stick: [stick, 0.0], range: [1.0; 2], ..plain() };
        let x = steady(&p, "stick_x > filter_freq red", J::filter, 60);
        near(cents(hertz(&x), want), 0.0, 15.0);
        assert!((1.0..6.0).contains(&swing(&x)), "{}", swing(&x));
    }
    // below the middle it only rings
    assert!(swing(&steady(&Patch { filter_freq: 5.0, response: 0.45, ..plain() }, "", J::filter, 60)) < 0.02);
}

/// A low filter behind a shut envelope follows its input through a pause, as the circuit does: the note after it is the same, to the last bit, as when a channel hears the filter
/// all the time. One that stood still meanwhile would begin with a thump.
#[test]
fn a_note_after_a_pause_finds_a_low_filter_where_it_would_have_gone() {
    for (dial, response) in [(0.0, 0.1), (2.0, 0.1), (4.0, 0.5)] {
        let p = Patch { filter_freq: dial, response, on: Secs(0.05), ..plain() };
        let note = |pins: &str| {
            let mut v = with(pins);
            v.note_on(60, 1.0, &p);
            render(&mut v, &p, 0.3);
            v.note_off(60, &p);
            render(&mut v, &p, 4.0);
            v.note_on(60, 1.0, &p);
            (0..SR as usize / 5).map(|_| { v.render(&p, &mut [0.0], &mut [0.0]); v.volts[J::envelope as usize] }).collect::<Vec<_>>()
        };
        let pins = "osc1 > filter_in, filter > env_in, envelope > ch1";
        let (alone, heard) = (note(pins), note(&format!("{pins}, filter > ch2")));
        println!("{dial} {response}: {}", swing(&alone));
        assert!(swing(&alone) > 1e-3 && alone == heard, "{dial}: {} and {}", swing(&alone), swing(&heard));
    }
}

#[test]
fn the_ring_modulator_keeps_its_inputs_out() {
    // 763 and 262 Hz, both as loud as it takes them: the sum and the difference, and neither input
    let p = Patch { freq: [7.03, 6.0, 8.0], levels: [[0.87, 0.0], [0.0, 1.0], [0.0, 1.0]], ..plain() };
    let x = steady(&p, "osc1 > ring_a red, osc2 > ring_b red, ring > meter", J::ring, 60);
    let (a, b) = (oscillator_hz(0, 7.03) as f64, MIDDLE_C as f64);
    let (made, left) = (level(&x, a + b), level(&x, a).max(level(&x, b)));
    assert!((4.0..8.0).contains(&swing(&x)), "{}", swing(&x));
    assert!(left < made * 0.01, "{left} {made}");
    // one input alone gives next to nothing
    assert!(swing(&steady(&p, "osc1 > ring_a red, ring > meter", J::ring, 60)) < 0.06);
}

#[test]
fn the_envelope_waits_or_repeats() {
    let p = Patch { attack: Secs(0.005), decay: Secs(0.05), ..plain() };
    let starts = |p: &Patch| volts(p, "", J::trapezoid, 60, 0.3, 1.0).windows(2).filter(|w| w[0] > 0.0 && w[1] <= 0.0).count();
    assert_eq!(starts(&p), 1);
    // a held key holds it on
    let t = volts(&p, "", J::trapezoid, 60, 0.3, 1.0);
    assert!(t[(0.29 * SR) as usize] < -2.9 && t[(0.5 * SR) as usize] > 2.7);
    let n = starts(&Patch { off: 5.0, ..p });
    assert!((2..12).contains(&n), "{n}");
    // the decay follows its column: 0.255 V lower is half as long
    let fast = volts(&Patch { stick: [-0.51 / 1.5, 0.0], range: [1.0; 2], decay: Secs(0.4), ..p }, "stick_x > decay_cv red", J::trapezoid, 60, 0.1, 1.0);
    let slow = volts(&Patch { decay: Secs(0.4), ..p }, "", J::trapezoid, 60, 0.1, 1.0);
    let back = |t: &[f32]| t.iter().rposition(|v| *v < 0.0).unwrap() as f32 / SR - 0.1;
    near(back(&slow) / back(&fast), 4.0, 0.4);
}

#[test]
fn steady_volts_stop_at_the_envelope_shaper_and_the_channels() {
    let p = Patch { stick: [0.5, 0.0], range: [1.0; 2], attack: Secs(0.002), on: Secs(2.0), ..plain() };
    // the stick jumps while it sounds: what comes through dies away
    for (pins, row) in [("stick_x > ch1, noise > ch2 green", J::out1), ("stick_x > ch2", J::out2), ("stick_x > env_in", J::envelope)] {
        let mut v = with(pins);
        v.note_on(60, 1.0, &p);
        render(&mut v, &p, 0.3);
        near(v.volts[row as usize], 0.0, 0.03);
        let p = Patch { stick: [-1.0, 0.0], ..p };
        render(&mut v, &p, 0.012);
        assert!(v.volts[row as usize] < -0.4, "{pins}: a step comes through, {}", v.volts[row as usize]);
        render(&mut v, &p, 0.4);
        near(v.volts[row as usize], 0.0, 0.03);
    }
}

#[test]
fn a_low_first_note_is_whole_from_the_start() {
    for (pins, row) in [("osc1 > ch1, key_pitch > osc1_freq red", J::out1), ("osc1 > env_in, key_pitch > osc1_freq red", J::envelope), ("osc3_ramp > ch1", J::out1), ("osc3_ramp > reverb_in, reverb > ch1", J::out1)] {
        for shape in [0.2, 0.5, 0.8] {
            // only what goes past the springs, and not so loud that it is squashed
            let p = Patch { shape: [shape; 3], attack: Secs(0.002), on: Secs(2.0), mix: 0.0, reverb: 0.2, ..plain() };
            let y = volts(&p, pins, row, 31, 2.0, 1.0);
            // a cycle of 49 Hz, or of oscillator 3's 63
            let cycle = (SR / if pins.starts_with("osc3") { oscillator_hz(2, 8.0) } else { 49.0 }) as usize;
            let (first, late) = (&y[480..480 + cycle], &y[y.len() - cycle..]);
            let mean = |x: &[f32]| x.iter().sum::<f32>() / x.len() as f32;
            near(mean(first), mean(late), 0.05 * swing(late));
            println!("{pins} {shape}: {:.3}", swing(first) / swing(late));
            // the trace of the springs comes later
            near(swing(first) / swing(late), 1.0, if pins.contains("reverb") { 0.15 } else { 0.1 });
        }
    }
}

#[test]
fn a_slow_oscillator_starts_without_a_step() {
    for (levels, row) in [([1.0, 0.0], "osc3_sq"), ([0.0, 1.0], "osc3_ramp")] {
        let p = Patch { freq: [6.0, 6.0, 4.0], levels: [levels; 3], ..plain() };
        let y = volts(&p, &format!("{row} > ch1"), J::out1, 60, 1.0, 0.002);
        assert!(y.iter().all(|y| y.abs() < 0.15), "{row}: {:?}", ends(&y));
    }
}

#[test]
fn a_voltage_opens_a_channel_evenly() {
    let at = |volts: f32, level: f32| {
        let p = Patch { stick: [volts / 1.5, 0.0], range: [1.0; 2], level: [level; 2], levels: [[0.2, 0.0]; 3], ..plain() };
        rms(&steady(&p, "osc1 > ch1 red, stick_x > level1_cv red", J::out1, 60))
    };
    // each volt adds as much as the one before, and one below nothing shuts it
    let [none, half, one] = [0.0, 0.5, 1.0].map(|v| at(v, 0.4));
    near((one - half) / (half - none), 1.0, 0.05);
    assert!(at(-1.0, 0.4) < 0.01 * none && at(0.0, 0.0) < 0.02 * none);
    // a volt is worth what LEVEL gives at 0.6
    near(at(1.0, 0.0) / at(0.0, 0.6), 1.0, 0.05);
}

#[test]
fn pan_is_a_potentiometer() {
    for (knob, db) in [(1.0f32, 0.0), (0.5, -3.0), (0.25, -7.0)] { near(20.0 * side(knob).log10(), db, 0.1) }
    near(side(0.0), 0.0, 1e-6);
}

#[test]
fn a_loaded_drone_waits_for_a_touch() {
    let p = plain();
    let b = board("osc1 > ch1");
    let mut v = Voice::new(SR);
    v.pins(&b);
    assert!(rms(&render(&mut v, &p, 0.5)) == 0.0 && v.silent());
    // any key starts it, and it goes on without
    v.note_on(60, 1.0, &p);
    v.note_off(60, &p);
    render(&mut v, &p, 0.5);
    assert!(rms(&render(&mut v, &p, 0.5)) > 0.05);
    // the next patch is quiet again, and so is PLAY where a patch has it
    b.set(&b.read("osc2 > ch1"));
    v.pins(&b);
    let play = Patch { sequencer: Mode::Play, ..p };
    render(&mut v, &play, 0.3);
    assert!(rms(&render(&mut v, &play, 0.5)) == 0.0);
    // ATTACK does it too; taking a pin out is no load
    render(&mut v, &Patch { attack_button: true, ..play }, 0.1);
    assert!(rms(&render(&mut v, &play, 0.3)) > 0.05);
    b.plug((J::noise as usize, J::ch2 as usize, 0));
    v.pins(&b);
    render(&mut v, &play, 0.1);
    assert!(rms(&render(&mut v, &play, 0.3)) > 0.05);
    v.all_off();
    render(&mut v, &play, 0.1);
    assert!(v.silent());
}

#[test]
fn a_held_key_goes_on_through_a_load() {
    let p = plain();
    let b = board("osc1 > ch1");
    let mut v = Voice::new(SR);
    v.pins(&b);
    v.note_on(60, 1.0, &p);
    render(&mut v, &p, 0.2);
    b.set(&b.read("osc2 > ch1"));
    v.pins(&b);
    render(&mut v, &p, 0.1);
    assert!(rms(&render(&mut v, &p, 0.3)) > 0.05);
}

/// Hands the score over, as the plug-in does before each block.
fn play_on(v: &mut Voice, p: &Patch, s: &Score, secs: f32) {
    for _ in 0..(secs * SR / 32.0) as usize {
        v.score(s);
        v.render(p, &mut [0.0; 32], &mut [0.0; 32]);
    }
}

#[test]
fn the_sequencer_plays_back_what_the_keys_did() {
    let b = board("stick_y > osc1_freq red, osc1 > ch1");
    let s = Score::default();
    let mut v = Voice::new(SR);
    v.pins(&b);
    let (still, rec, play) = (plain(), Patch { sequencer: Mode::Record, length: Secs(4.0), ..plain() }, Patch { sequencer: Mode::Play, length: Secs(4.0), ..plain() });
    play_on(&mut v, &still, &s, 1.0);
    // it waits for the first key
    play_on(&mut v, &rec, &s, 0.5);
    for key in [60, 67] {
        v.note_on(key, 1.0, &rec);
        play_on(&mut v, &rec, &s, 0.4);
        v.note_off(key, &rec);
        play_on(&mut v, &rec, &s, 0.1);
    }
    play_on(&mut v, &play, &s, 0.02);
    assert_eq!(s.len(), 2);
    assert!((s.note(0).key, s.note(1).key) == (60, 67) && (s.note(1).start - 125.0).abs() < 2.0 && (s.end() - 250.0).abs() < 3.0, "{}", s.text());
    // it goes round: the key is heard as down and up, and its pitch is on the row; a pad raises it
    let mut at = |secs: f32, p: &Patch| { play_on(&mut v, p, &s, secs); (v.sounding(), v.volts[J::stick_y as usize]) };
    let raised = Patch { raise: 7.0, ..play };
    for _ in 0..2 {
        let (down, volts) = at(0.2, &play);
        assert_eq!(down, 1 << 60);
        near(volts, 0.0, 0.01);
        let (down, volts) = at(0.5, &raised);
        assert_eq!(down, 1 << 67);
        near(volts, 14.0 / 12.0 * 0.32, 0.01);
        assert_eq!(at(0.23, &play).0, 0);
        at(0.07, &play);
    }
}

#[test]
fn a_project_with_record_down_keeps_its_sequence() {
    let b = board("");
    let s = Score::default();
    let mut v = Voice::new(SR);
    play_on(&mut v, &plain(), &s, 1.0);
    // a project loads: the pins, the sequence and the switch, over some blocks
    b.set(&b.read("osc1 > ch1"));
    v.pins(&b);
    s.load(&Score::parse("100: 60 0 50").unwrap());
    let rec = Patch { sequencer: Mode::Record, ..plain() };
    play_on(&mut v, &rec, &s, 1.0);
    v.note_on(64, 1.0, &rec);
    play_on(&mut v, &rec, &s, 0.5);
    assert_eq!(s.text(), "100: 60 0 50");
    // moved by hand it records
    v.note_off(64, &rec);
    play_on(&mut v, &plain(), &s, 0.1);
    play_on(&mut v, &rec, &s, 0.1);
    v.note_on(64, 1.0, &rec);
    play_on(&mut v, &rec, &s, 0.1);
    assert_eq!((s.len(), s.note(0).key), (1, 64));
}

/// A host resets when its song starts, and so after RECORD has been pressed.
#[test]
fn a_reset_leaves_record_as_it_is() {
    let rec = Patch { sequencer: Mode::Record, ..plain() };
    let keys = |v: &mut Voice, s: &Score| {
        for key in [48, 52, 55] {
            v.note_on(key, 1.0, &rec);
            play_on(v, &rec, s, 0.1);
            v.note_off(key, &rec);
            play_on(v, &rec, s, 0.1);
        }
        play_on(v, &plain(), s, 0.1);
        (0..s.len()).map(|i| s.note(i).key).collect::<Vec<_>>()
    };
    let (mut v, s) = (Voice::new(SR), Score::default());
    play_on(&mut v, &plain(), &s, 1.0);
    play_on(&mut v, &rec, &s, 0.1);
    v.reset();
    assert_eq!(keys(&mut v, &s), [48, 52, 55]);
    // and pressed soon after one it isn't taken for what a project brought
    s.clear();
    v.reset();
    play_on(&mut v, &plain(), &s, 0.1);
    play_on(&mut v, &rec, &s, 0.1);
    assert_eq!(keys(&mut v, &s), [48, 52, 55]);
}

#[test]
fn the_sequencer_can_start_the_envelope_instead_of_the_keys() {
    let s = Score::default();
    s.load(&Score::parse("20: 60 0 10").unwrap());
    let p = Patch { sequencer: Mode::Play, by_sequencer: true, length: Secs(25.0), decay: Secs(0.05), ..plain() };
    let mut v = with("osc1 > env_in, envelope > ch1");
    play_on(&mut v, &p, &s, 0.6);
    assert!(!v.trapezoid.lit());
    v.note_on(72, 1.0, &p);
    let mut lit = 0;
    let mut was = false;
    for _ in 0..100 {
        play_on(&mut v, &p, &s, 0.02);
        lit += (v.trapezoid.lit() && !was) as u32;
        was = v.trapezoid.lit();
    }
    // the sequence is half a second long
    assert!((3..=5).contains(&lit), "{lit}");
}

/// Every hole with every colour, knobs anywhere: nothing runs away, and it is a synth again once the pins are out.
#[test]
fn any_pins_with_any_knobs_stay_in_bounds() {
    let mut seed = 1u32;
    let mut rnd = || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 8) as f32 / 16_777_216.0 };
    for round in 0..40 {
        let full = round < 4;
        let mut r = |lo: f32, hi: f32| if full { [lo, hi][round % 2] } else { lo + (hi - lo) * rnd() };
        let p = Patch {
            freq: [r(0.0, 10.0), r(0.0, 10.0), r(0.0, 10.0)], shape: [r(0.0, 1.0), r(0.0, 1.0), r(0.0, 1.0)],
            levels: [[r(0.2, 1.0), r(0.2, 1.0)], [r(0.2, 1.0), r(0.2, 1.0)], [r(0.2, 1.0), r(0.2, 1.0)]], colour: r(0.0, 1.0), noise: r(0.0, 1.0),
            tone: [r(0.0, 1.0), r(0.0, 1.0)], level: [r(0.5, 1.0), r(0.5, 1.0)], pan: [r(0.0, 1.0), r(0.0, 1.0)], filter_freq: r(0.0, 10.0), response: r(0.0, 1.0),
            filter: r(0.2, 1.0), ring: r(0.2, 1.0), attack: Secs(r(0.002, 1.0)), on: Secs(r(0.0, 0.2)), decay: Secs(r(0.003, 1.0)), off: r(0.0, 10.0),
            trapezoid: r(0.0, 1.0), envelope: r(0.0, 1.0), mix: r(0.0, 1.0), reverb: r(0.2, 1.0), touch: r(0.0, 1.0), stick: [r(-1.0, 1.0), r(-1.0, 1.0)], ..plain()
        };
        let b = Board::matrix(JACKS);
        for row in 0..ROWS { for c in 0..COLUMNS { if full || r(0.0, 1.0) < 0.35 { b.plug((row, ROWS + c, if full { round as u8 / 2 } else { r(0.0, 2.99) as u8 })) } } }
        let mut v = Voice::new(SR);
        v.pins(&b);
        v.note_on(60, 1.0, &p);
        let x = render(&mut v, &p, 0.6);
        assert!(x.iter().all(|y| y.is_finite() && y.abs() <= 1.0), "round {round}");
        assert!(v.volts.iter().all(|y| y.is_finite() && y.abs() <= MOST), "round {round}: {:?}", v.volts);
        b.set(&b.read("osc1 > ch1 red"));
        v.pins(&b);
        render(&mut v, &plain(), 0.5);
        near(cents(hertz(&render(&mut v, &plain(), 0.5)), MIDDLE_C), 0.0, 2.0);
    }
}

/// The knobs of one step, for tests that look inside a sample.
fn now() -> Now {
    Now { hz: [100.0; 3], shape: [0.5; 3], levels: [[0.0; 2]; 3], colour: 0.5, noise: 0.0, filter: [1000.0, 0.0, 1.0], ring: 0.8, trapezoid: 1.0, envelope: 1.0, mix: 0.0, reverb: 1.0,
        level: [0.36; 2], tone: [0.5; 2], pan: [0.5; 2] }
}
/// Whether it goes before the filter or after it, the ring modulator takes one step at a time and hears what its columns hold in that step.
#[test]
fn the_ring_modulator_takes_single_steps() {
    for (pins, waits) in [("osc1 > ring_a red, osc2 > ring_b red, ring > filter_in", false), ("filter > ring_a red, osc2 > ring_b red, osc1 > filter_in, ring > filter_in green", true),
        // one that feeds itself hears its own sound of the step before, and not the guess that the filter hears
        ("filter > ring_a red, ring > ring_b red, osc2 > ring_b green, osc1 > filter_in, ring > filter_in green", true)] {
        let mut v = with(pins);
        for _ in 0..5000 { v.grid.settle() }
        v.listen();
        assert_eq!((v.heard, v.waits), (true, waits));
        let (mut alone, mut most) = (Ring::new(2.0 * SR), 0.0f32);
        let k = Now { hz: [900.0, 310.0, 1.0], levels: [[0.7, 0.0], [0.0, 0.7], [0.0; 2]], ..now() };
        for i in 0..5000 {
            let before = v.volts[J::ring as usize];
            Voice::step(&mut v, &plain(), &k, 2.0 * SR, i % 2 == 1);
            let now = std::mem::replace(&mut v.volts[J::ring as usize], before);
            let want = k.ring * alone.next([J::ring_a, J::ring_b].map(|c| Ring::PIN * v.at(c)));
            v.volts[J::ring as usize] = now;
            near(v.volts[J::ring as usize], want, 1e-6);
            most = most.max(want.abs());
        }
        assert!(most > 0.5, "{most}");
    }
}
/// A steady voltage doesn't get past the capacitors at its inputs.
#[test]
fn the_ring_modulator_does_not_turn_a_steady_voltage() {
    let mut v = with("stick_x > ring_a red, stick_y > ring_b red, ring > meter");
    let p = Patch { stick: [1.0, 1.0], range: [1.0; 2], ring: 1.0, ..plain() };
    v.note_on(60, 1.0, &p);
    render(&mut v, &p, 1.0);
    near(v.volts[J::ring as usize], 0.0, 0.03);
}

/// Behind C31 the filter's frequency gets two thirds of the way in 9 ms.
#[test]
fn the_filters_frequency_follows_slowly() {
    let mut v = with("stick_x > filter_freq red");
    for _ in 0..5000 { v.grid.settle() }
    Voice::step(&mut v, &plain(), &now(), 2.0 * SR, false);
    v.volts[J::stick_x as usize] = 1.0;
    for i in 0..(0.009 * 2.0 * SR) as usize { Voice::step(&mut v, &plain(), &now(), 2.0 * SR, i % 2 == 1); }
    near(v.slew, 0.632, 0.01);
}

/// What the late step in a loop costs, against one of an eighth the length. `cargo test -p gride71 late -- --nocapture` prints it.
#[test]
fn one_late_step_costs_little_in_a_loop() {
    // two tones past the filter, whose sound comes back to it turned over by the second at every half cycle; near the filter's frequency, where a delay shows most
    let run = |sr: f32, dial: f32| {
        // the dial that sets oscillator 1 to the filter's frequency
        let same = 6.0 + 1.1 / 1.5 * (dial - 5.0);
        let p = Patch { filter_freq: dial, response: 0.3, filter: 0.3, ring: 0.8, freq: [same, 4.0, 0.0], levels: [[0.4, 0.0], [0.0, 1.0], [0.0; 2]], ..plain() };
        let mut v = Voice::new(sr);
        v.pins(&board("osc1 > filter_in red, filter > ring_a red, osc2 > ring_b red, ring > filter_in red"));
        v.note_on(60, 1.0, &p);
        let skip = (0.2 * sr) as usize;
        let n = (0.4 * sr) as usize;
        let x: Vec<f64> = (0..skip + n).map(|_| { v.render(&p, &mut [0.0], &mut [0.0]); v.volts[J::filter as usize] as f64 }).skip(skip).collect();
        let (one, two) = (oscillator_hz(0, same) as f64, oscillator_hz(1, 4.0) as f64);
        [0.0, -1.0, 1.0, -2.0, 2.0].map(|i| {
            let (s, c) = x.iter().enumerate().fold((0.0, 0.0), |(s, c), (j, x)| {
                let window = 1.0 - (std::f64::consts::TAU * j as f64 / n as f64).cos();
                let turn = (std::f64::consts::TAU * ((one + i * two) * j as f64 / sr as f64).fract()).sin_cos();
                (s + x * window * turn.0, c + x * window * turn.1)
            });
            2.0 * s.hypot(c) / n as f64
        })
    };
    for dial in [5.0, 6.0, 7.0] {
        let (now, short) = (run(SR, dial), run(8.0 * SR, dial));
        let off: Vec<f64> = now.iter().zip(short).map(|(a, b)| 20.0 * (a / b).log10()).collect();
        println!("dial {dial}: {short:.3?} V, off by {off:.2?} dB");
        assert!(short[0] > 0.005 && short[1] > 0.0005);
        assert!(off.iter().zip(short).all(|(o, v)| v < 0.0002 || o.abs() < 0.4));
    }
}
/// The same for the filter alone, which sings: in cents.
#[test]
fn the_filter_sings_alike_at_every_rate() {
    let run = |sr: f32, dial: f32| {
        let p = Patch { filter_freq: dial, response: 0.8, ..plain() };
        let mut v = Voice::new(sr);
        v.note_on(60, 1.0, &p);
        let skip = (0.3 * sr) as usize;
        let x: Vec<f32> = (0..(0.7 * sr) as usize).map(|_| { v.render(&p, &mut [0.0], &mut [0.0]); v.volts[J::filter as usize] }).skip(skip).collect();
        let mean = x.iter().sum::<f32>() / x.len() as f32;
        hertz(&x.iter().map(|y| y - mean).collect::<Vec<_>>()) * sr / SR
    };
    for dial in [6.0, 7.0, 8.0] {
        let off = cents(run(SR, dial), run(8.0 * SR, dial));
        println!("dial {dial}: {off:+.1} cents");
        assert!(off.abs() < 12.0);
    }
}

#[test]
fn the_wheel_bends_until_the_stick_is_pinned() {
    let p = plain();
    let at = |pins: &str, row: J| { let mut v = with(pins); v.bend(1.0); v.note_on(60, 1.0, &p); render(&mut v, &p, 0.3); v.volts[row as usize] };
    near(at("", J::key_pitch), 2.0 / 12.0 * 0.32, 1e-3);
    near(at("stick_x > osc1_freq", J::key_pitch), 0.0, 1e-3);
    near(at("stick_x > osc1_freq", J::stick_x), 0.75, 0.01);
}

#[test]
fn the_reverb_rings_on_and_its_mix_follows_volts() {
    let p = Patch { mix: 1.0, freq: [7.0, 6.0, 8.0], ..plain() };
    let tail = |p: &Patch, pins: &str| {
        let mut v = with(pins);
        v.note_on(60, 1.0, p);
        render(&mut v, p, 0.2);
        v.note_off(60, p);
        rms(&render(&mut v, p, 0.7)[SR as usize * 3 / 10..])
    };
    let wet = tail(&p, "osc1 > env_in, envelope > reverb_in, reverb > ch1");
    let dry = tail(&Patch { mix: 0.0, ..p }, "osc1 > env_in, envelope > reverb_in, reverb > ch1");
    // some of the springs is always there, 26 dB below
    near(20.0 * (wet / dry).log10(), 26.0, 1.5);
    // 1.5 V from the stick is nearly all of it, from nothing
    let by_volts = tail(&Patch { mix: 0.2, stick: [1.0, 0.0], range: [1.0; 2], ..p }, "osc1 > env_in, envelope > reverb_in, reverb > ch1, stick_x > mix_cv red");
    assert!(by_volts > 0.8 * wet, "{by_volts} {wet}");
}

/// A held note builds up in the springs, and must stay round there: at the row's rail it would buzz.
#[test]
fn held_notes_stay_off_the_rail_in_the_springs() {
    for key in [40, 52, 64, 76] {
        let p = Patch { mix: 1.0, levels: [[1.0, 0.0], [0.0, 1.0], [0.0, 1.0]], ..plain() };
        let y = steady(&p, "osc2 > reverb_in, key_pitch > osc2_freq red", J::reverb, key);
        let most = y.iter().fold(0f32, |m, y| m.max(y.abs()));
        assert!(most > 0.5 && most < REVERB_OUT + 0.01, "{key}: {most}");
    }
}

/// How loud a quiet sine comes out of the two, over what went in.
#[test]
fn the_shaper_and_the_dry_sound_have_their_circuits_gain() {
    let p = Patch { levels: [[0.1, 0.0], [0.0; 2], [0.0; 2]], on: Secs(2.0), mix: 0.0, ..plain() };
    let pins = "osc1 > env_in white, osc1 > reverb_in white";
    let [x, shaped, dry] = [J::osc1, J::envelope, J::reverb].map(|row| swing(&steady(&p, pins, row, 60)));
    // a white pin is up to 5 % off; the trace of the springs adds to the dry sound or takes from it
    near(shaped / x, 1.194 * Shaper::PIN, 0.06);
    near(dry / x, 2.37, 0.35);
}

/// Without springs, so before the first echo: the dry sound goes evenly with MIX, from 2 to 6.2, and with volts.
#[test]
fn the_dry_sound_goes_as_the_springs_come() {
    let dry = |mix: f32, volts: f32| {
        let mut v = with("stick_x > mix_cv red");
        for _ in 0..5000 { v.grid.settle() }
        v.volts[J::stick_x as usize] = volts;
        1.0 - v.opened(&Now { mix: mix - 0.2, ..now() })
    };
    for (mix, volts, want) in [(0.0, 0.0, 1.0), (0.2, 0.0, 1.0), (0.41, 0.0, 0.5), (0.62, 0.0, 0.0), (1.0, 0.0, 0.0), (0.2, 0.82, 0.5), (0.2, 1.65, 0.0), (0.41, -0.82, 1.0), (0.0, 0.5, 1.0)] {
        near(dry(mix, volts), want, 0.01);
    }
}

/// A host makes a new engine when its sample rate changes; the sequence is the project's.
#[test]
fn a_recording_outlives_its_engine_and_a_patch_ends_it() {
    let (b, s) = (board("osc1 > ch1"), Score::default());
    let rec = Patch { sequencer: Mode::Record, ..plain() };
    let play = Patch { sequencer: Mode::Play, ..plain() };
    let start = |v: &mut Voice| {
        v.pins(&b);
        play_on(v, &plain(), &s, 0.6);
    };
    let mut v = Voice::new(SR);
    start(&mut v);
    play_on(&mut v, &rec, &s, 0.1);
    v.note_on(60, 1.0, &rec);
    play_on(&mut v, &rec, &s, 0.2);
    // the song starts meanwhile: what comes next is still later
    v.transport(&Transport { tempo: 120.0, beat: Some(0.0) });
    v.note_on(62, 1.0, &rec);
    play_on(&mut v, &rec, &s, 0.2);
    play_on(&mut v, &play, &s, 0.1);
    assert!(s.len() == 2 && s.note(1).start > 7.0, "{}", s.text());
    let mut new = Voice::new(SR);
    start(&mut new);
    play_on(&mut new, &play, &s, 0.1);
    assert_eq!(new.sounding(), 1 << 60);
    // a patch without RECORD is loaded while it is on
    let mut v = Voice::new(SR);
    start(&mut v);
    play_on(&mut v, &rec, &s, 0.1);
    b.set(&b.read("osc2 > ch1"));
    v.pins(&b);
    play_on(&mut v, &plain(), &s, 1.0);
    v.note_on(60, 1.0, &plain());
    play_on(&mut v, &plain(), &s, 0.2);
    assert!(s.is_empty(), "{}", s.text());
}

#[test]
fn the_last_patchs_reverb_and_its_random_key_end_with_it() {
    let b = board("noise > reverb_in, reverb > ch1");
    let mut v = Voice::new(SR);
    v.pins(&b);
    let p = Patch { mix: 1.0, ..plain() };
    render(&mut v, &p, 0.6);
    let dice = Patch { random: true, ..p };
    assert!(rms(&render(&mut v, &dice, 1.0)) > 0.01 && v.sounding() != 0);
    b.set(&b.read("reverb > ch1"));
    v.pins(&b);
    render(&mut v, &p, 1.0);
    assert_eq!(v.sounding(), 0);
    v.note_on(60, 1.0, &p);
    let left = rms(&render(&mut v, &p, 0.5));
    assert!(left < 1e-4, "{left}");
}

/// As in a browser, where the engine can fail and be replaced while the panel stays.
#[test]
fn another_engine_plays_what_the_one_before_recorded() {
    use synth_plugin::apart::{Face, Player, Plays, Shows};
    let ix = |id: &str| <crate::GridE71 as synth_plugin::Instrument>::IDS.iter().position(|x| *x == id).unwrap();
    let mut face = Face::<crate::GridE71>::default();
    let run = |face: &mut Face<crate::GridE71>, e: &mut Player<crate::GridE71>, blocks: usize| {
        let (mut l, mut r, mut most) = ([0.0; 128], [0.0; 128], 0.0f32);
        for m in face.messages() { e.hear(m) }
        for _ in 0..blocks {
            e.render(&mut l, &mut r);
            most = l.iter().fold(most, |m, x| m.max(x.abs()));
        }
        e.news(&mut |m| face.hear(m));
        most
    };
    let mut e = Player::new(SR).unwrap();
    face.afresh();
    // for half a second its switches are as the patch put them
    run(&mut face, &mut e, 300);
    face.turn(ix("sequencer"), 0.5);
    run(&mut face, &mut e, 10);
    face.midi([0x90, 60, 100]);
    run(&mut face, &mut e, 200);
    face.midi([0x80, 60, 0]);
    run(&mut face, &mut e, 200);
    face.turn(ix("sequencer"), 0.0);
    run(&mut face, &mut e, 2000);
    let left = run(&mut face, &mut e, 10);
    assert_eq!((face.shared().score.len(), left < 0.01), (1, true), "{left}");
    let mut e = Player::new(SR).unwrap();
    e.render(&mut [0.0; 128], &mut [0.0; 128]);
    face.afresh();
    run(&mut face, &mut e, 300);
    face.turn(ix("trigger"), 1.0);
    face.turn(ix("sequencer"), 1.0);
    assert!(run(&mut face, &mut e, 400) > 0.01);
}

/// Its circuits are made once for each rate and copied: an engine plays as the first did, whatever that has played since, and two at once don't hear each other.
/// Nothing is made as it plays, nor for a reset.
#[test]
fn an_engine_is_as_new_after_another_has_played() {
    let p = Patch { filter_freq: 6.0, response: 0.5, ..plain() };
    let new = || with("noise > filter_in, filter > ring_a red, osc2 > ring_b red, ring > ch1 red, filter > ch2 red");
    let mut first = new();
    let (mut beside, made) = (new(), synth_dsp::made::asked());
    let mut play = |v: &mut Voice| {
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
