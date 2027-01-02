use super::*;
use synth_dsp::bench;
use Drum::*;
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

/// Everything in the middle but VOLUME, and nothing in the patterns.
fn patch() -> Patch {
    let mut knobs = [0.5; KNOBS];
    knobs[KNOBS - 1] = 0.75;
    Patch {
        knobs, accent: 0.5, tempo: 120.0, run: false, with_song: false, fill: false, rhythm: Rhythm { len: 16, beats: 0.25, vary: Vary::A, every: 0 }, rows: [[0; ROWS]; PARTS], fine: false,
    }
}
fn set(p: &mut Patch, part: Part, d: Drum, steps: &[usize]) { p.rows[part as usize][1 + d as usize] = steps.iter().fold(0, |r, s| r | 1 << s) }
/// Renders in blocks as the wrapper does, telling it before each where the song is.
fn render(v: &mut Voice, p: &Patch, samples: usize, block: usize, beat: impl Fn(usize) -> Option<f64>) -> Vec<f32> {
    let (mut all, mut r, mut from) = (vec![0.0; samples], vec![0.0; block], 0);
    while from < samples {
        let n = block.min(samples - from);
        v.transport(&Transport { tempo: 120.0, beat: beat(from) });
        v.render(p, &mut all[from..from + n], &mut r[..n]);
        assert_eq!(all[from..from + n], r[..n]);
        from += n;
    }
    assert!(all.iter().all(|x| x.is_finite()));
    all
}
fn run(v: &mut Voice, p: &Patch, secs: f32) -> Vec<f32> { render(v, p, (secs * SR) as usize, 32, |_| None) }
fn song(from: f64) -> impl Fn(usize) -> Option<f64> { move |i| Some(from + i as f64 / 24000.0) }
fn stroke(key: u8, velocity: f32, p: &Patch, secs: f32) -> Vec<f32> {
    let mut v = Voice::new(SR);
    v.note_on(key, velocity, p);
    run(&mut v, p, secs)
}
fn peak(x: &[f32]) -> f32 { x.iter().fold(0.0, |a, x| a.max(x.abs())) }
fn power(x: &[f32]) -> f32 { x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32 }

#[test]
fn every_drum_note_plays_its_drum_and_lights_its_button() {
    let p = patch();
    for key in 0..128 {
        let mut v = Voice::new(SR);
        v.note_on(key, 0.8, &p);
        let loud = peak(&run(&mut v, &p, 0.05));
        match struck(key) {
            Some(d) => {
                assert!(loud > 0.03, "key {key}: {loud}");
                assert_eq!((v.sounding(), v.struck()), (1 << key_of(d), 1 << key_of(d)));
                assert_eq!((struck(key_of(d)), v.strength(key)), (Some(d), Some(0.8)));
            }
            None => assert_eq!(loud, 0.0, "key {key}"),
        }
    }
}

/// Softer below 64, and above it by the trigger's volts as far as ACCENT says.
#[test]
fn velocity_goes_from_nothing_over_a_plain_step_to_an_accented_one() {
    for d in Drum::ALL {
        let p = Patch { accent: 1.0, ..patch() };
        let all: Vec<f32> = [8, 24, 48, 64, 80, 104, 127].iter().map(|v| power(&stroke(key_of(d), *v as f32 / 127.0, &p, 0.1))).collect();
        assert!(all.windows(2).all(|w| w[1] > 1.02 * w[0]), "{d:?} {all:?}");
        // a step is what the key at 64 and at 127 is
        for (accent, velocity) in [(false, MIDDLE), (true, 1.0)] {
            let mut step = Patch { run: true, ..p };
            set(&mut step, Part::A, d, &[0]);
            step.rows[0][0] = accent as u16;
            assert_eq!(run(&mut Voice::new(SR), &step, 0.1)[10..], stroke(key_of(d), velocity, &p, 0.1)[10..], "{d:?}");
        }
        let accented = |accent: f32| power(&stroke(key_of(d), 1.0, &Patch { accent, ..p }, 0.1));
        let [low, half, full] = [0.0, 0.5, 1.0].map(accented);
        println!("ACCENT {d:?}: {:.1} and {:.1} dB over the lowest, which is {:.1} over a plain stroke", 10.0 * (half / low).log10(), 10.0 * (full / low).log10(), 10.0 * (low / all[3]).log10());
        assert!(half > 1.3 * low && full > 1.3 * half && low > all[3], "{d:?}");
    }
}

/// The samples at which something begins to sound after silence.
fn starts(x: &[f32]) -> Vec<usize> {
    let (mut quiet, mut out) = (2000, Vec::new());
    for (i, x) in x.iter().enumerate() {
        if x.abs() > 0.01 { if quiet > 1200 { out.push(i) } quiet = 0 } else { quiet += 1 }
    }
    out
}
fn near(got: Vec<usize>, want: &[usize]) { assert!(got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (0..60).contains(&(*g as i64 - *w as i64))), "{got:?} for {want:?}") }

#[test]
fn the_pattern_keeps_to_the_song_through_loops_and_changes_of_tempo() {
    let mut p = Patch { with_song: true, ..patch() };
    set(&mut p, Part::A, ClosedHat, &[0, 3, 8, 14]);
    set(&mut p, Part::B, ClosedHat, &[4]);
    set(&mut p, Part::Fill, ClosedHat, &[0, 2, 4, 6]);
    // sixteenths of 6000 samples; blocks of any length give the same sound
    let all = render(&mut Voice::new(SR), &p, 100_000, 32, song(0.0));
    near(starts(&all), &[0, 18000, 48000, 84000, 96000]);
    for block in [1, 7, 31] { assert!(render(&mut Voice::new(SR), &p, 30_000, block, song(0.0)).iter().zip(&all).all(|(a, b)| (a - b).abs() < 1e-3), "{block}") }
    // both in turn, and a fill in the last bar of two
    p.rhythm.vary = Vary::Turns;
    near(starts(&render(&mut Voice::new(SR), &p, 150_000, 32, song(0.0))), &[0, 18000, 48000, 84000, 120000]);
    p.rhythm.every = 2;
    near(starts(&render(&mut Voice::new(SR), &p, 140_000, 32, song(0.0))), &[0, 18000, 48000, 84000, 96000, 108000, 120000, 132000]);
    // one beat round and round from the third
    p.rhythm = Rhythm { vary: Vary::A, every: 0, ..p.rhythm };
    near(starts(&render(&mut Voice::new(SR), &p, 90_000, 32, |i| Some(2.0 + (i % 24000) as f64 / 24000.0))), &[0, 24000, 48000, 72000]);
    // and with the song stopped nothing plays
    assert_eq!(peak(&run(&mut Voice::new(SR), &p, 0.5)), 0.0);
}

#[test]
fn it_runs_by_itself_from_the_button_or_a_key_and_fills_when_told() {
    let mut p = patch();
    p.rhythm.len = 4;
    set(&mut p, Part::A, ClosedHat, &[0]);
    set(&mut p, Part::Fill, ClosedHat, &[2]);
    let mut v = Voice::new(SR);
    assert!(!v.light() && v.step().is_none());
    v.note_on(RUN_KEY, 0.8, &p);
    let mut got = run(&mut v, &p, 0.2);
    assert!(v.light() && v.tempo(&p) == Some(120.0));
    v.note_on(FILL_KEY, 0.8, &p);
    v.note_off(FILL_KEY, &p);
    got.extend(run(&mut v, &p, 1.55));
    // bars of 24000 samples: A, the fill, A and A
    near(starts(&got), &[0, 36000, 48000, 72000]);
    v.note_off(RUN_KEY, &p);
    run(&mut v, &p, 0.1);
    assert!(!v.light() && v.step().is_none());
    // the button does the same, and a held FILL asks once
    (p.run, p.fill) = (true, true);
    near(starts(&run(&mut Voice::new(SR), &p, 1.4)), &[12000, 24000, 48000]);
}

/// An open hi-hat lasts a beat of whatever runs: the song, the TEMPO knob, and that also where no pattern plays.
#[test]
fn the_open_hat_is_as_long_as_the_tempo_has_it() {
    let lasts = |tempo: f32, beat: Option<f64>| {
        let p = Patch { tempo, ..patch() };
        let mut v = Voice::new(SR);
        v.note_on(46, MIDDLE, &p);
        let mut all = vec![];
        for i in 0..2 * SR as usize / 32 {
            v.transport(&Transport { tempo: 240.0, beat: beat.map(|b| b + (i * 32) as f64 / 12000.0) });
            let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
            v.render(&p, &mut l, &mut r);
            all.extend(l);
        }
        let parts: Vec<f32> = all.chunks(240).map(power).collect();
        5 * parts.iter().rposition(|x| *x > 1e-3 * parts.iter().fold(0.0, |a: f32, x| a.max(*x))).unwrap()
    };
    let (slow, usual, fast, song) = (lasts(60.0, None), lasts(120.0, None), lasts(240.0, None), lasts(60.0, Some(0.0)));
    println!("OPEN HAT: {slow} ms at 60, {usual} at 120, {fast} at 240, {song} in a song at 240");
    // what 48 ticks to a beat make of it
    for (ms, want) in [(slow, 790), (usual, 460), (fast, 255), (song, 255)] { assert!(ms.abs_diff(want) * 10 < want, "{ms} ms for {want}") }
}

/// A hand on the cymbal's edge stops that one alone, and all-notes-off stops what sounds but not the pattern.
#[test]
fn what_sounds_can_be_stopped() {
    let mut p = patch();
    let mut v = Voice::new(SR);
    (v.note_on(49, 1.0, &p), v.note_on(36, 1.0, &p));
    run(&mut v, &p, 0.03);
    v.press(49, 1.0);
    let after = run(&mut v, &p, 0.1);
    let mut alone = Voice::new(SR);
    alone.note_on(36, 1.0, &p);
    run(&mut alone, &p, 0.03);
    let bass = run(&mut alone, &p, 0.1);
    assert!(after[1200..].iter().zip(&bass[1200..]).all(|(a, b)| (a - b).abs() < 2e-3));
    v.note_on(49, 1.0, &p);
    run(&mut v, &p, 0.05);
    v.all_off();
    assert!(peak(&run(&mut v, &p, 0.05)[960..]) < 1e-3);
    p.run = true;
    set(&mut p, Part::A, Snare, &[0, 4, 8, 12]);
    v.all_off();
    assert!(peak(&run(&mut v, &p, 1.0)) > 0.05);
}

/// 1.3 V at the jack are full scale.
#[test]
fn the_jack_s_volts_are_the_host_s() {
    let (p, mut kit) = (patch(), Kit::new(2.0 * SR));
    let plain = kit.trigger(p.accent)[0];
    kit.hit(Bass, plain, 0.25);
    let volts = (0..9600).map(|_| kit.next(&p.knobs)).fold(0.0f32, |m, y| m.max(y.abs()));
    let host = peak(&stroke(36, 0.5 * MIDDLE, &p, 0.1));
    println!("FULL: {volts:.4} V at the jack are {host:.4}");
    assert!((host * 1.3 / volts - 1.0).abs() < 0.02);
}

/// All drums accented at once with everything up is at full scale and no further.
#[test]
fn it_is_never_over_full_scale() {
    let mut p = Patch { knobs: [1.0; KNOBS], accent: 1.0, run: true, rows: [[0xffff; ROWS]; PARTS], ..patch() };
    let loud = peak(&run(&mut Voice::new(SR), &p, 3.0));
    println!("FULL: {loud:.3}");
    assert!(loud <= 1.0 && loud > 0.7);
    p.knobs[KNOBS - 1] = 0.0;
    let none = peak(&run(&mut Voice::new(SR), &p, 1.0));
    println!("FULL with VOLUME down: {none:.5}");
    assert!(none < 5e-3);
}

#[test]
fn anything_goes_without_blowing_up_allocating_or_going_on_for_ever() {
    let mut rng = synth_dsp::Noise::new(81);
    let mut dice = |n: usize| ((rng.next() * 0.5 + 0.5) * n as f32) as usize % n;
    for sr in [44100.0, 48000.0, 96000.0, 192000.0] {
        let mut v = Voice::new(sr);
        let mut p = patch();
        let before = COUNT.get();
        let mut loudest = 0.0f32;
        for i in 0..(if sr < 90000.0 { 6000 } else { 2000 }) {
            // ends and middles, changed all the time
            let mut k = || [0.0, 1.0, 0.3, 0.8][dice(4)];
            if i % 7 == 0 {
                p = Patch { knobs: std::array::from_fn(|_| k()), accent: k(), run: k() > 0.5, fill: k() > 0.5, with_song: k() > 0.5, ..p };
                for row in p.rows.iter_mut().flatten() { *row = dice(65536) as u16 }
                p.rhythm = Rhythm { len: 1 + dice(16), beats: [0.25, 0.125][dice(2)], vary: Vary::Turns, every: 2 };
                p.tempo = 40.0 + dice(260) as f32;
            }
            for _ in 0..dice(4) { v.note_on(dice(128) as u8, dice(128) as f32 / 127.0, &p) }
            match dice(60) { 0 => v.all_off(), 1 => v.reset(), 2 => v.press(49, 1.0), 3 => v.note_off(RUN_KEY, &p), _ => {} }
            v.transport(&Transport { tempo: 120.0, beat: (i % 300 > 200).then_some(i as f64 / 50.0) });
            let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
            v.render(&p, &mut l, &mut r);
            assert_eq!(v.kit.machine().missed(), [0; 8], "samples without an answer at {i}, {sr} Hz");
            for x in l { assert!(x.abs() <= 1.0, "{x} at {i}, {sr} Hz"); loudest = loudest.max(x.abs()) }
        }
        assert_eq!(COUNT.get(), before, "it allocates at {sr} Hz");
        assert!(loudest > 0.3);
        (p.run, p.with_song) = (false, false);
        v.note_off(RUN_KEY, &p);
        let mut l = [0.0; 32];
        for _ in 0..(8.0 * sr / 32.0) as usize { v.render(&p, &mut l, &mut [0.0; 32]) }
        assert!(!v.kit.machine().awake() && peak(&l) == 0.0, "still sounding at {sr} Hz");
    }
}

/// The host's rate changes nothing that is heard: each drum's power at other rates beside that at 48 kHz.
#[test]
fn it_is_the_same_at_any_rate() {
    for d in Drum::ALL {
        let heard = |sr: f32| {
            let p = patch();
            let mut v = Voice::new(sr);
            v.note_on(key_of(d), MIDDLE, &p);
            render(&mut v, &p, (0.2 * sr) as usize, 32, |_| None).iter().map(|x| x * x).sum::<f32>() / sr
        };
        let usual = heard(48000.0);
        let all = [8000.0, 22050.0, 44100.0, 88200.0, 96000.0, 176400.0, 192000.0, 384000.0].map(|sr| 10.0 * (heard(sr) / usual).log10());
        println!("RATES {d:?}: {all:.2?} dB at 8, 22.05, 44.1, 88.2, 96, 176.4, 192 and 384 kHz");
        // the lowest rates have no room for the metal
        assert!(all[2..].iter().all(|x| x.abs() < 1.5), "{d:?}");
    }
}

#[test]
fn after_a_reset_it_is_silent_and_starts_afresh() {
    let p = patch();
    let mut v = Voice::new(SR);
    for d in Drum::ALL { v.note_on(key_of(d), 1.0, &p) }
    run(&mut v, &p, 0.05);
    v.reset();
    assert_eq!(peak(&run(&mut v, &p, 0.1)), 0.0);
    for d in Drum::ALL {
        v.reset();
        v.note_on(key_of(d), 0.8, &p);
        assert_eq!(run(&mut v, &p, 0.3), stroke(key_of(d), 0.8, &p, 0.3), "{d:?}");
    }
}


/// Strokes by hand, in milliseconds, and all of it. Key 0 is all notes off.
fn played(p: &Patch, strokes: &[bench::Stroke], ms: f64) -> Vec<f32> {
    let (mut v, mut all, at) = (Voice::new(SR), vec![], |ms: f64| (ms * 48.0) as usize);
    for (i, (from, key, velocity)) in strokes.iter().enumerate() {
        if *key == 0 { v.all_off() } else { v.note_on(*key, *velocity, p) }
        let to = strokes.get(i + 1).map_or(ms, |s| s.0);
        all.extend(render(&mut v, p, at(to) - at(*from), 32, |_| None));
    }
    all
}
/// All notes off and a stroke in the same sample: what sounded still fades, and the stroke is whole.
#[test]
fn a_stroke_lets_the_last_one_end() { bench::a_stroke_lets_the_last_one_end(&[36, 38, 43, 48, 49, 42, 46], |strokes, ms| played(&patch(), strokes, ms)) }
fn stand_alone(every: bool) {
    bench::strokes_stand_alone(&[[43, 48], [42, 46], [36, 36], [38, 38], [43, 43], [48, 48], [49, 49], [42, 42], [46, 46]], 127, if every { &[3, 10, 25, 50] } else { &[10] }, every, |strokes, ms| played(&patch(), strokes, ms));
}
/// A soft stroke beside what rings, and a plain one beside a soft one. `-- --ignored` has all of the table.
#[test]
fn every_stroke_is_as_loud_as_by_itself() { stand_alone(false) }
#[test]
#[ignore]
fn every_stroke_is_as_loud_as_by_itself_at_any_moment() { stand_alone(true) }

/// `cargo test --release -p drumr81 cost -- --ignored --nocapture`
#[test]
#[ignore]
fn cost() {
    let p = Patch { run: true, ..patch() };
    let time = |name: &str, p: &Patch| {
        let mut v = Voice::new(SR);
        let t = std::time::Instant::now();
        run(&mut v, p, 10.0);
        println!("{name}: {:.2} % of one core", t.elapsed().as_secs_f32() * 10.0);
    };
    time("nothing sounds", &p);
    for d in Drum::ALL {
        let mut p = p;
        set(&mut p, Part::A, d, &(0..16).collect::<Vec<_>>());
        time(&format!("{d:?}"), &p);
    }
    let all = Patch { rows: [[0xffff; ROWS]; PARTS], ..p };
    time("everything on every step", &all);
    time("everything in fine steps", &Patch { fine: true, ..all });
}
/// Switched while every copy rings, what sounds fades: no step is larger than the strokes' own.
#[test]
fn fine_switches_without_a_click_while_all_copies_ring() {
    let play = |fine: [bool; 2]| {
        let (mut v, mut p, mut all) = (Voice::new(SR), patch(), vec![]);
        p.fine = fine[0];
        for velocity in [64, 50, 35, 22] {
            for key in [36, 43, 46, 49] { v.note_on(key, velocity as f32 / 127.0, &p) }
            all.extend(render(&mut v, &p, 960, 32, |_| None));
        }
        p.fine = fine[1];
        all.extend(render(&mut v, &p, 4800, 32, |_| None));
        all
    };
    let step = |y: &[f32]| y.windows(2).fold(0.0f32, |m, y| m.max((y[1] - y[0]).abs()));
    for on in [true, false] {
        let y = play([!on, on]);
        let (at, before) = (step(&y[3800..]), step(&y[..3800]));
        println!("SWITCH: FINE {on}: {at:.4} against {before:.4}");
        assert!(at < before, "FINE {on}: {at} against {before}");
    }
}
