use super::*;
use Channel::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use synth_dsp::rhythm::Vary;

const SR: f32 = 48000.0;

thread_local!(static COUNT: Cell<usize> = const { Cell::new(0) });
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

/// Every knob in the middle but the levels, which are up; nothing in the patterns, and an output for each channel.
fn patch() -> Patch {
    Patch {
        sound: Sound {
            level: [1.0; CHANNELS], bass_tune: 0.5, bass_attack: 0.5, bass_decay: 0.5, snare_tune: 0.5, snare_tone: 0.5, snappy: 0.5, tom_tune: [0.5; 3], tom_decay: [0.5; 3],
            closed_decay: 0.5, open_decay: 0.5, crash_tune: 0.5, ride_tune: 0.5,
        },
        accent: 1.0, volume: 1.0, tempo: 120.0, run: false, with_song: false, fill: false, shuffle: (0.0, 2), flam: 0.03,
        rhythm: Rhythm { len: 16, beats: 0.25, vary: Vary::A, every: 0 },
        rows: [[0; ROWS]; PARTS], apart: true, fine: false,
    }
}
fn set(p: &mut Patch, part: Part, d: Drum, steps: &[usize]) {
    let row = 1 + DRUMS.iter().position(|o| *o == d).unwrap();
    p.rows[part as usize][row] = steps.iter().fold(0, |r, s| r | 1 << s);
}
struct Heard {
    mix: Vec<f32>,
    /// In volts at the channel's own output.
    parts: Vec<Vec<f32>>,
}
/// Renders in blocks as the wrapper does, telling it before each where the song is.
fn render(v: &mut Voice, p: &Patch, samples: usize, block: usize, beat: impl Fn(usize) -> Option<f64>) -> Heard {
    let mut h = Heard { mix: vec![0.0; samples], parts: vec![vec![0.0; samples]; CHANNELS] };
    let mut r = vec![0.0; block];
    let mut from = 0;
    while from < samples {
        let n = block.min(samples - from);
        v.transport(&Transport { tempo: 120.0, beat: beat(from) });
        v.render(p, &mut h.mix[from..from + n], &mut r[..n]);
        for (c, to) in h.parts.iter_mut().enumerate() {
            for (to, x) in to[from..from + n].iter_mut().zip(&v.part(c)[..n]) { *to = x * RAIL }
        }
        from += n;
    }
    assert!(h.mix.iter().chain(h.parts.iter().flatten()).all(|x| x.is_finite()));
    h
}
fn run(v: &mut Voice, p: &Patch, secs: f32) -> Heard {
    render(v, p, (secs * SR) as usize, 32, |_| None)
}
fn song(from: f64) -> impl Fn(usize) -> Option<f64> { move |i| Some(from + i as f64 / 24000.0) }
/// One stroke of a key, as its channel gives it.
fn stroke(key: u8, velocity: f32, p: &Patch, secs: f32) -> Vec<f32> {
    let mut v = Voice::new(SR);
    v.note_on(key, velocity, p);
    run(&mut v, p, secs).parts.swap_remove(struck(key).unwrap().0 as usize)
}
fn peak(x: &[f32]) -> f32 { x.iter().fold(0.0, |a, x| a.max(x.abs())) }
fn loud(x: &[f32]) -> f32 { (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt() }
fn ms(x: &[f32], from: f32, to: f32) -> &[f32] { &x[(from * 48.0) as usize..(to * 48.0) as usize] }
/// The samples at which the rim shot is struck: where it reaches a tenth of the volts of its loudest stroke, after `gap` samples below that.
fn starts(x: &[f32], gap: usize) -> Vec<usize> {
    let least = 0.1 * peak(x);
    let mut quiet = gap + 1;
    let mut out = Vec::new();
    for (i, x) in x.iter().enumerate() {
        if x.abs() > least { if quiet > gap { out.push(i) } quiet = 0 } else { quiet += 1 }
    }
    out
}
fn near(got: &[usize], want: &[usize]) {
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (0..60).contains(&(*g as i64 - *w as i64))), "{got:?} for {want:?}");
}

#[test]
fn an_accent_is_louder_by_as_much_as_its_knob_says() {
    for d in DRUMS {
        let mut p = patch();
        set(&mut p, Part::A, d, &[0]);
        p.run = true;
        let mut heard = |accent: f32, on: bool| {
            p.accent = accent;
            p.rows[0][0] = on as u16;
            loud(&run(&mut Voice::new(SR), &p, 0.1).parts[d.0 as usize])
        };
        let plain = heard(1.0, false);
        assert!((heard(0.0, true) / plain - 1.0).abs() < 1e-3, "{d:?}");
        let (half, full) = (heard(0.5, true), heard(1.0, true));
        println!("{d:?}: {:.1} dB with half of an accent, {:.1} with a whole one", 20.0 * (half / plain).log10(), 20.0 * (full / plain).log10());
        assert!(half > 1.03 * plain && full > 1.03 * half, "{d:?}: {plain} {half} {full}");
    }
}

#[test]
fn a_key_struck_in_the_middle_is_a_plain_step_and_softer_ones_are_softer() {
    let p = patch();
    for d in DRUMS {
        let all: Vec<f32> = [8, 24, 48, 64, 80, 104, 127].iter().map(|v| loud(&stroke(key_of(d), *v as f32 / 127.0, &p, 0.1))).collect();
        assert!(all.windows(2).all(|w| w[1] > 1.005 * w[0]), "{d:?} {all:?}");
        assert!(all[0] < 0.05 * all[3], "{d:?} {all:?}");
        let mut step = p;
        set(&mut step, Part::A, d, &[0]);
        step.run = true;
        assert!((loud(&run(&mut Voice::new(SR), &step, 0.1).parts[d.0 as usize]) / all[3] - 1.0).abs() < 1e-3);
    }
}

/// Both hi-hats are one voice with one memory: whichever comes ends the other.
#[test]
fn the_closed_hi_hat_stops_the_open_one() {
    let mut p = patch();
    (p.sound.open_decay, p.sound.closed_decay) = (1.0, 0.0);
    let rings = |key: Option<u8>| {
        let mut v = Voice::new(SR);
        v.note_on(46, 0.5, &p);
        run(&mut v, &p, 0.1);
        if let Some(k) = key { v.note_on(k, 0.5, &p) }
        loud(ms(&run(&mut v, &p, 0.3).parts[Hat as usize], 200.0, 300.0))
    };
    let alone = rings(None);
    assert!(alone > 0.02, "{alone}");
    for k in [22, 42, 44] { assert!(rings(Some(k)) < 0.05 * alone, "key {k}") }
    assert!((rings(Some(36)) / alone - 1.0).abs() < 1e-3);
    // a hand on the cymbal's edge stops that one alone
    let mut v = Voice::new(SR);
    (v.note_on(49, 1.0, &p), v.note_on(36, 1.0, &p));
    run(&mut v, &p, 0.05);
    v.press(49, 1.0);
    let h = run(&mut v, &p, 0.3);
    assert!(peak(ms(&h.parts[Crash as usize], 100.0, 300.0)) < 1e-3 && peak(ms(&h.parts[Bass as usize], 50.0, 100.0)) > 0.1);
}

#[test]
fn a_roll_stays_as_loud_on_every_drum() {
    for d in DRUMS {
        let key = key_of(d);
        let mut v = Voice::new(SR);
        let one = peak(&stroke(key, 1.0, &patch(), 0.1));
        for i in 0..60 {
            v.note_on(key, 1.0, &patch());
            let x = peak(&run(&mut v, &patch(), 0.02).parts[d.0 as usize]);
            assert!(x > 0.15 * one && x <= RAIL, "{d:?}, stroke {i}: {x} V for {one}");
        }
    }
}

#[test]
fn the_pattern_keeps_to_the_song_through_loops_and_changes_of_tempo() {
    let r: Drum = (Rim, false);
    let mut p = Patch { with_song: true, ..patch() };
    set(&mut p, Part::A, r, &[0, 3, 8, 14]);
    set(&mut p, Part::B, r, &[4]);
    set(&mut p, Part::Fill, r, &[0, 2, 4, 6]);
    let heard = |p: &Patch, n: usize, block: usize| render(&mut Voice::new(SR), p, n, block, song(0.0)).parts.swap_remove(Rim as usize);
    // sixteenths of 6000 samples; blocks of any length give the same sound
    let h = heard(&p, 100_000, 32);
    near(&starts(&h, 600), &[0, 18000, 48000, 84000, 96000]);
    for block in [1, 7, 31] { assert!(heard(&p, 30_000, block).iter().zip(&h).all(|(a, b)| (a - b).abs() < 1e-3), "{block}") }
    // both in turn, and a fill in the last bar of two
    p.rhythm.vary = Vary::Turns;
    near(&starts(&heard(&p, 150_000, 32), 600), &[0, 18000, 48000, 84000, 120000]);
    p.rhythm.every = 2;
    near(&starts(&heard(&p, 140_000, 32), 600), &[0, 18000, 48000, 84000, 96000, 108000, 120000, 132000]);
    // and with the song stopped nothing plays
    assert_eq!(peak(&run(&mut Voice::new(SR), &p, 0.5).mix), 0.0);
}

/// The most of its seven settings: every second sixteenth comes an eighth of a beat late, 3000 samples here.
#[test]
fn shuffle_makes_every_second_sixteenth_late() {
    let mut p = Patch { with_song: true, ..patch() };
    set(&mut p, Part::A, (Rim, false), &[0, 1, 2, 3, 4]);
    for (setting, late) in [(0, 0), (2, 1000), (6, 3000)] {
        p.shuffle = (setting as f64 / 24.0, 2);
        let h = render(&mut Voice::new(SR), &p, 30_000, 32, song(0.0));
        near(&starts(&h.parts[Rim as usize], 600), &[0, 6000 + late, 12000, 18000 + late, 24000]);
    }
}

#[test]
fn a_flam_strikes_the_drums_twice_and_the_metal_once() {
    let mut p = Patch { run: true, ..patch() };
    set(&mut p, Part::A, (Rim, false), &[0, 8]);
    set(&mut p, Part::A, (Hat, true), &[0]);
    p.rows[0][FLAMS] = 1;
    p.rows[0][0] = 1;
    let plain = { let mut p = p; p.rows[0][FLAMS] = 0; run(&mut Voice::new(SR), &p, 1.1) };
    let h = run(&mut Voice::new(SR), &p, 1.1);
    // 30 ms are 1440 samples, and the step without a flam stays one
    near(&starts(&h.parts[Rim as usize], 300), &[0, 1440, 48000]);
    assert_eq!(h.parts[Hat as usize], plain.parts[Hat as usize]);
    // the first is a plain stroke and the second has the step's accent
    let [first, second] = [(0.0, 25.0), (30.0, 55.0)].map(|(a, b)| peak(ms(&h.parts[Rim as usize], a, b)));
    assert!(second > 1.1 * first, "{first} {second}");
}

#[test]
fn a_flam_longer_than_a_step_keeps_its_second_strokes_and_a_stop_ends_them() {
    // steps of 37.5 ms and flams of 48: the second strokes come 10.5 ms after the next steps' first
    let mut p = Patch { run: true, tempo: 200.0, flam: 0.048, ..patch() };
    p.rhythm.beats = 0.125;
    (p.rows[0][FLAMS], p.rows[0][0]) = (0xffff, 0xffff);
    set(&mut p, Part::A, (Rim, false), &(0..16).collect::<Vec<_>>());
    let mut v = Voice::new(SR);
    let one = |v: &mut Voice, p: &Patch| {
        v.transport(&Transport { tempo: 120.0, beat: None });
        v.render(p, &mut [0.0; 1], &mut [0.0; 1]);
    };
    let mut struck = vec![];
    let mut count = |v: &mut Voice, p: &Patch, samples: usize| for _ in 0..samples {
        one(v, p);
        let s = &v.strips[Rim as usize];
        if s.struck == 1 { struck.push(s.accent) }
    };
    count(&mut v, &p, 24000);
    // 14 steps in half a second, and the second strokes of all but the last
    let accented = struck.iter().filter(|a| **a > 0.9).count();
    assert_eq!((struck.len(), accented), (27, 13), "{struck:?}");
    // the most of them that can wait
    (p.tempo, p.shuffle) = (300.0, (0.25, 4));
    for _ in 0..48000 {
        one(&mut v, &p);
        assert!(v.strips[Rim as usize].again.iter().any(|a| a.is_none()));
    }
    // stopped, none comes any more
    p.run = false;
    let was = v.strips[Rim as usize].struck;
    for _ in 0..3000 { one(&mut v, &p) }
    assert_eq!(v.strips[Rim as usize].struck, was + 3000);
}

#[test]
fn it_runs_by_itself_from_the_button_or_a_key_and_fills_when_told() {
    let mut p = patch();
    p.rhythm.len = 4;
    set(&mut p, Part::A, (Rim, false), &[0]);
    set(&mut p, Part::Fill, (Rim, false), &[2]);
    let mut v = Voice::new(SR);
    assert!(!v.light() && v.step().is_none());
    v.note_on(RUN_KEY, 0.8, &p);
    let mut got = run(&mut v, &p, 0.2).parts.swap_remove(Rim as usize);
    assert!(v.light() && v.tempo(&p) == Some(120.0));
    v.note_on(FILL_KEY, 0.8, &p);
    v.note_off(FILL_KEY, &p);
    got.extend(run(&mut v, &p, 1.55).parts.swap_remove(Rim as usize));
    // bars of 24000 samples: A, the fill, A and A
    near(&starts(&got, 600), &[0, 36000, 48000, 72000]);
    v.note_off(RUN_KEY, &p);
    run(&mut v, &p, 0.1);
    assert!(!v.light() && v.step().is_none());
}

#[test]
fn every_drum_note_plays_its_own_channel_and_lights_its_key() {
    let p = patch();
    for key in 0..128 {
        let mut v = Voice::new(SR);
        v.note_on(key, 0.8, &p);
        let h = run(&mut v, &p, 0.02);
        let on: Vec<usize> = (0..CHANNELS).filter(|c| peak(&h.parts[*c]) > 0.0).collect();
        match struck(key) {
            Some(d) => {
                assert_eq!(on, [d.0 as usize], "key {key}");
                assert_eq!((v.sounding(), v.struck()), (1 << key_of(d), 1 << key_of(d)));
                assert_eq!(struck(key_of(d)), Some(d));
            }
            None => assert!(on.is_empty(), "key {key}"),
        }
    }
}

/// The mix is the outputs through their resistors, without what is below its capacitor's 127 Hz.
#[test]
fn the_separate_outputs_add_up_to_the_mix() {
    let p = patch();
    let play = |p: &Patch| {
        let mut v = Voice::new(SR);
        // soft enough that the mixer stays clean
        for key in [36, 39, 45, 46] { v.note_on(key, 0.08, p) }
        run(&mut v, p, 0.3)
    };
    let (apart, mixed) = (play(&p), play(&Patch { apart: false, ..p }));
    assert_eq!((peak(&apart.mix), peak(&mixed.parts.concat())), (0.0, 0.0));
    let (gains, takes, mut held) = (gains(), 1.0 - (-std::f32::consts::TAU * low_end()[0] / SR).exp(), 0.0);
    assert!((low_end()[0] - 127.0).abs() < 8.0, "{:?}", low_end());
    for i in 0..mixed.mix.len() {
        let sum: f32 = (0..CHANNELS).map(|c| apart.parts[c][i] * gains[c][0] / RAIL).sum();
        held += (sum - held) * takes;
        assert!(((sum - held) * MAKE_UP - mixed.mix[i]).abs() < 2e-3, "{i}: {} {}", sum - held, mixed.mix[i]);
    }
}

#[test]
fn anything_goes_without_blowing_up_allocating_or_going_on_for_ever() {
    let mut rng = synth_dsp::Noise::new(83);
    let mut dice = |n: usize| ((rng.next() * 0.5 + 0.5) * n as f32) as usize % n;
    for sr in [44100.0, 48000.0, 96000.0, 192000.0] {
        let mut v = Voice::new(sr);
        let mut p = Patch { apart: false, ..patch() };
        let before = COUNT.get();
        let mut loudest = 0.0f32;
        for i in 0..(if sr < 90000.0 { 5000 } else { 1500 }) {
            // ends and middles, changed all the time
            let mut k = || [0.0, 1.0, 0.3, 0.8][dice(4)];
            if i % 7 == 0 {
                p.sound = Sound {
                    level: std::array::from_fn(|_| k()), bass_tune: k(), bass_attack: k(), bass_decay: k(), snare_tune: k(), snare_tone: k(), snappy: k(),
                    tom_tune: [k(), k(), k()], tom_decay: [k(), k(), k()], closed_decay: k(), open_decay: k(), crash_tune: k(), ride_tune: k(),
                };
                (p.accent, p.apart, p.run, p.flam) = (k(), k() > 0.5, k() > 0.5, 0.016 + 0.032 * k());
                for row in p.rows.iter_mut().flatten() { *row = dice(65536) as u16 }
                p.rhythm = Rhythm { len: 1 + dice(16), beats: [0.25, 0.125][dice(2)], vary: Vary::Turns, every: 2 };
                p.shuffle = (dice(7) as f64 / 24.0, 2);
                p.tempo = 40.0 + dice(260) as f32;
            }
            for _ in 0..dice(4) { v.note_on(dice(128) as u8, dice(128) as f32 / 127.0, &p) }
            match dice(60) { 0 => v.all_off(), 1 => v.reset(), 2 => v.press(49, 1.0), 3 => v.note_off(RUN_KEY, &p), _ => {} }
            let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
            v.render(&p, &mut l, &mut r);
            assert_eq!(v.kit.machine().missed(), 0, "samples without an answer at {i}, {sr} Hz");
            for x in l.iter().chain(&r).chain((0..CHANNELS).flat_map(|c| v.part(c))) {
                assert!(x.is_finite() && x.abs() <= MAKE_UP, "{x} at {i}, {sr} Hz");
                loudest = loudest.max(x.abs());
            }
        }
        assert_eq!(COUNT.get(), before, "it allocates at {sr} Hz");
        assert!(loudest > 0.3, "{loudest}");
        // all of it ends by itself, also with every knob at the long end
        (p.run, p.apart) = (false, false);
        (p.sound.bass_decay, p.sound.tom_decay, p.sound.open_decay, p.sound.crash_tune, p.sound.ride_tune) = (1.0, [1.0; 3], 1.0, 0.0, 0.0);
        v.note_off(RUN_KEY, &p);
        let mut l = vec![0.0; 32];
        for _ in 0..(9.0 * sr / 32.0) as usize { v.render(&p, &mut l, &mut [0.0; 32]) }
        let up: Vec<_> = v.strips.iter().enumerate().filter(|(_, s)| s.awake).map(|(c, s)| (Channel::ALL[c], s.quiet, s.gain)).collect();
        assert!(up.is_empty() && peak(&l) < 1e-6, "still sounding at {sr} Hz: {up:?}, {}", peak(&l));
    }
}

#[test]
fn after_a_reset_it_is_silent_and_starts_afresh() {
    let p = Patch { apart: false, ..patch() };
    let mut v = Voice::new(SR);
    for d in DRUMS { v.note_on(key_of(d), 1.0, &p) }
    run(&mut v, &p, 0.05);
    v.reset();
    assert!(peak(&run(&mut v, &p, 0.1).mix) == 0.0);
    // what has no noise in it is as from a new one, on the grid that its counters start from
    v.reset();
    v.note_on(37, 0.8, &patch());
    let (again, new) = (run(&mut v, &patch(), 0.2).parts.swap_remove(Rim as usize), stroke(37, 0.8, &patch(), 0.2));
    assert!(again.iter().zip(&new).all(|(a, b)| (a - b).abs() < 1e-3 * peak(&new)));
}

#[test]
fn quality_can_change_while_it_plays() {
    let mut p = Patch { run: true, tempo: 300.0, ..patch() };
    p.rows = [[0xffff; ROWS]; PARTS];
    let mut v = Voice::new(SR);
    let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
    let mut go = |v: &mut Voice, p: &Patch, blocks: usize| {
        let mut top = 0.0f32;
        for _ in 0..blocks {
            v.transport(&Transport::default());
            v.render(p, &mut l, &mut r);
            for i in 0..CHANNELS { top = v.part(i).iter().fold(top, |m, x| m.max(x.abs())) }
        }
        top
    };
    let usual = go(&mut v, &p, 1500);
    COUNT.with(|c| c.set(0));
    for i in 0..60 {
        p.fine = !p.fine;
        // so that it changes at another place in the sounds each time
        let top = go(&mut v, &p, 7 + i % 5);
        assert!(top < 1.5 * usual, "{top} for {usual}");
    }
    assert_eq!(COUNT.with(Cell::get), 0, "memory taken or given back while it plays");
}

/// `cargo test -p drumr83 cost -- --ignored --nocapture`: of real time, by the thread's own clock's neighbour, the wall. `scripts/cycles.py` is the exact one.
#[test]
#[ignore]
fn cost() {
    let p = Patch { apart: false, run: true, ..patch() };
    let time = |name: &str, p: &Patch, secs: f32| {
        let mut v = Voice::new(SR);
        let t = std::time::Instant::now();
        run(&mut v, p, secs);
        println!("{name}: {:.2} % of one core", t.elapsed().as_secs_f32() / secs * 100.0);
    };
    time("nothing sounds", &p, 5.0);
    for d in DRUMS {
        let mut p = p;
        set(&mut p, Part::A, d, &(0..16).collect::<Vec<_>>());
        time(&format!("{d:?}"), &p, 5.0);
    }
    let mut beat = p;
    for (d, steps) in [((Bass, false), &[0, 4, 8, 12][..]), ((Clap, false), &[4, 12]), ((Hat, true), &[0, 1, 3, 4, 5, 7, 8]), ((Hat, false), &[2, 6, 10, 14])] { set(&mut beat, Part::A, d, steps) }
    time("bass, clap and hats in a usual beat", &beat, 5.0);
    let mut all = p;
    all.rows = [[0xffff; ROWS]; PARTS];
    time("everything on every step", &all, 5.0);
    time("the usual beat in fine steps", &Patch { fine: true, ..beat }, 5.0);
    time("everything in fine steps", &Patch { fine: true, ..all }, 5.0);
}
