use super::*;

const SR: f32 = 48000.0;
/// At this tempo a quarter note is 4800 samples and a bar 19200.
const TEMPO: f64 = 600.0;
const BAR: usize = 19200;

fn plain(key: Key) -> Settings {
    Settings { key, speed: 1.0, reverse: false, motor_s: 0.0, looped: false, wow: 0.0, drive: 0.0, input: 0.0, tape: 1.0, record_bar: 1, bars: 1, play_bar: 1 }
}
const STILL: Song = Song { playing: false, beat: 0.0, tempo: TEMPO, beats_in_bar: 4.0 };
type Stereo = [Vec<f32>; 2];

/// Runs `x` through, in blocks of these sizes in turn. The song plays from `from` samples if there is one.
fn run(m: &mut Machine, s: &Settings, from: Option<usize>, x: &Stereo, blocks: &[usize]) -> Stereo {
    let mut out = x.clone();
    let (mut at, mut k) = (0, 0);
    let n = x[0].len();
    while at < n {
        let end = (at + blocks[k % blocks.len()]).min(n);
        let song = from.map_or(STILL, |f| Song { playing: true, beat: (f + at) as f64 / 4800.0, ..STILL });
        let [l, r] = &mut out;
        m.process(s, &song, &mut l[at..end], &mut r[at..end]);
        (at, k) = (end, k + 1);
    }
    out
}
fn silence(n: usize) -> Stereo { [vec![0.0; n], vec![0.0; n]] }
/// Plucked tones up to 3 kHz, different on either side, for as long as asked and then silence.
fn phrase(n: usize, total: usize) -> Stereo {
    [0, 1].map(|c| (0..total).map(|i| if i >= n { 0.0 } else {
        let (note, t) = (i / 4800, (i % 4800) as f32 / SR);
        let hz = [220.0, 330.0, 277.0, 990.0][note % 4] * (1.0 + c as f32 * 0.5);
        0.3 * (-t * 18.0).exp() * ((TAU as f32 * hz * t).sin() + 0.4 * (TAU as f32 * 2.0 * hz * t).sin())
    }).collect())
}
fn join(a: &Stereo, b: &Stereo) -> Stereo { [0, 1].map(|c| [&a[c][..], &b[c][..]].concat()) }
fn peak(x: &[f32]) -> f32 { x.iter().fold(0.0, |m, x| m.max(x.abs())) }
fn apart(a: &[f32], b: &[f32]) -> f32 { a.iter().zip(b).fold(0.0, |m, (a, b)| m.max((a - b).abs())) }
/// The largest third difference: a click has a large one, these phrases small ones.
fn rough(x: &[f32]) -> f32 { x.windows(4).fold(0.0, |m, w| m.max((w[3] - 3.0 * w[2] + 3.0 * w[1] - w[0]).abs())) }
fn sine(hz: f32, n: usize) -> Stereo { let v: Vec<f32> = (0..n).map(|i| 0.5 * (TAU as f32 * hz * i as f32 / SR).sin()).collect(); [v.clone(), v] }
/// The level of `hz` in a sound, as an amplitude.
fn level(x: &[f32], hz: f32) -> f32 {
    let (mut a, mut b) = (0.0f64, 0.0f64);
    for (i, x) in x.iter().enumerate() { let w = TAU * hz as f64 * i as f64 / SR as f64; a += *x as f64 * w.sin(); b += *x as f64 * w.cos() }
    ((a * a + b * b).sqrt() * 2.0 / x.len() as f64) as f32
}

#[test]
fn a_phrase_comes_back_as_it_was_or_backwards() {
    let x = phrase(BAR, BAR);
    for reverse in [false, true] {
        let mut m = Machine::new(SR);
        let rec = run(&mut m, &plain(Key::Record), None, &x, &[512]);
        assert_eq!(peak(&rec[0]), 0.0, "recording is silent with INPUT at 0");
        let y = run(&mut m, &Settings { reverse, ..plain(Key::Play) }, None, &silence(BAR + 2000), &[512]);
        for c in 0..2 {
            let want: Vec<f32> = if reverse { x[c].iter().rev().copied().collect() } else { x[c].clone() };
            // the first note starts at once, so the filter spreads a little of it
            let off = apart(&y[c][200..BAR - 200], &want[200..BAR - 200]);
            println!("reverse {reverse}: {off}");
            assert!(off < 0.004, "{off}");
            assert_eq!(peak(&y[c][BAR + 600..]), 0.0, "and then it ends");
        }
        assert_eq!(m.reading().state, State::Ended);
    }
}

#[test]
fn run_by_the_song_backwards_twice_is_forwards() {
    let s = Settings { reverse: true, bars: 2, play_bar: 3, ..plain(Key::Song) };
    let x = phrase(BAR + 4800, 7 * BAR);
    let once = run(&mut Machine::new(SR), &s, Some(0), &x, &[256]);
    assert_eq!(peak(&once[0][..2 * BAR - 1]), 0.0);
    let twice = run(&mut Machine::new(SR), &Settings { record_bar: 3, play_bar: 5, ..s }, Some(0), &once, &[256]);
    let off = apart(&twice[0][4 * BAR + 100..6 * BAR], &x[0][100..2 * BAR]);
    println!("{off}");
    assert!(off < 0.008, "{off}");
}

#[test]
fn the_same_song_gives_the_same_sound_in_any_blocks_from_any_start_and_again() {
    let s = Settings { speed: 1.37, reverse: true, motor_s: 0.2, wow: 0.7, drive: 0.5, looped: true, input: 0.6, bars: 2, play_bar: 4, ..plain(Key::Song) };
    let x = phrase(6 * BAR, 6 * BAR);
    for looped in [false, true] {
        let s = Settings { looped, ..s.clone() };
        let mut m = Machine::new(SR);
        let first = run(&mut m, &s, Some(0), &x, &[256]);
        assert!(peak(&first[0][3 * BAR..]) > 0.05);
        // the tape still has the last pass, whose sound fades as the next one starts; after a reset it doesn't
        assert!(first[0][200..] == run(&mut m, &s, Some(0), &x, &[256])[0][200..], "again");
        m.clear();
        assert!(first == run(&mut m, &s, Some(0), &x, &[256]), "after a reset");
        for blocks in [&[1][..], &[1024], &[7, 480, 33]] {
            let off = apart(&first[0], &run(&mut Machine::new(SR), &s, Some(0), &x, blocks)[0]);
            assert!(off < 1e-5, "{blocks:?}: {off}");
        }
        let from = 3 * BAR + 7001;
        let late = run(&mut m, &s, Some(from), &[0, 1].map(|c| x[c][from..].to_vec()), &[256]);
        let off = apart(&late[0][1000..], &first[0][from + 1000..]);
        println!("from the middle: {off}");
        assert!(off < 2e-4, "{off}");
        // recorded from the middle of its bars, over what the last pass left there
        let from = BAR / 2;
        let over = run(&mut m, &s, Some(from), &[0, 1].map(|c| x[c][from..].to_vec()), &[256]);
        assert!(apart(&first[0][3 * BAR..], &over[0][3 * BAR - from..]) < 1e-5);
    }
}

#[test]
fn a_tempo_that_does_not_fit_the_samples_makes_no_difference_to_the_length() {
    let s = Settings { bars: 1, play_bar: 2, looped: true, ..plain(Key::Song) };
    let (tempo, x) = (127.3, phrase(200_000, 400_000));
    let go = |block: usize| {
        let (mut m, mut out) = (Machine::new(SR), x.clone());
        for at in (0..400_000).step_by(block) {
            let end = (at + block).min(400_000);
            let [l, r] = &mut out;
            m.process(&s, &Song { playing: true, beat: at as f64 / 48000.0 * tempo / 60.0, tempo, beats_in_bar: 4.0 }, &mut l[at..end], &mut r[at..end]);
        }
        out
    };
    let a = go(256);
    assert!(apart(&a[0], &go(97)[0]) < 1e-5);
    let bar = (4.0 * 60.0 / tempo * 48000.0f64).ceil() as usize;
    assert!(apart(&a[0][bar + 200..bar + 9000], &x[0][200..9000]) < 0.004);
}

#[test]
fn speed_changes_the_pitch_and_nothing_folds_back() {
    for (speed, hz) in [(0.25, 4000.0), (0.5, 1000.0), (2.0, 1000.0), (4.0, 1000.0), (4.0, 9000.0)] {
        let mut m = Machine::new(SR);
        run(&mut m, &plain(Key::Record), None, &sine(hz, 96000), &[512]);
        let y = run(&mut m, &Settings { speed, ..plain(Key::Play) }, None, &silence(16800), &[512]);
        let y = &y[0][2400..16800];
        let at = level(y, hz * speed);
        let all = (y.iter().map(|x| x * x).sum::<f32>() / y.len() as f32 * 2.0).sqrt();
        println!("{hz} Hz at {speed}: {at} of {all}");
        if hz * speed < 20000.0 { assert!((at - 0.5).abs() < 0.03 && (all - at).abs() < 0.003, "{speed}: {at} {all}") }
        else { assert!(all < 0.001, "{hz} Hz at {speed} should be gone: {all}") }
    }
}

#[test]
fn the_motor_takes_its_time_and_the_formula_agrees_with_it() {
    let mut m = Machine::new(SR);
    run(&mut m, &plain(Key::Record), None, &sine(440.0, 96000), &[512]);
    let s = Settings { motor_s: 0.5, speed: 1.5, ..plain(Key::Play) };
    run(&mut m, &s, None, &silence(9600), &[512]);
    let (speed, place, gone) = (m.speed, m.place, m.run);
    assert!((0.7..1.3).contains(&speed), "{speed}");
    m.start(9600, 1.5, 1.0 - (-4.0 / (0.5 * SR as f64)).exp());
    assert!((m.speed - speed).abs() < 1e-9 && (m.run - gone).abs() < 1e-6 && (gone - place).abs() < 1e-6, "{place} {}", m.run);
    // and it runs down to silence
    m.key = None;
    run(&mut m, &s, None, &silence(24000), &[512]);
    let stop = run(&mut m, &Settings { key: Key::Stop, ..s }, None, &silence(96000), &[512]);
    assert!(peak(&stop[0][..4800]) > 0.4 && peak(&stop[0][72000..]) == 0.0);
    assert!(!m.busy() && m.reading().state == State::Stopped);
}

#[test]
fn keys_jumps_and_loops_do_not_click() {
    // the phrase is cut in the middle of a loud low tone, so any jump is a large one
    for motor_s in [0.0, 0.05, 0.5] {
        for reverse in [false, true] {
            let s = Settings { motor_s, reverse, looped: true, ..plain(Key::Play) };
            let mut m = Machine::new(SR);
            let (tone, mut at) = (sine(100.0, 200_000), 0);
            let mut step = |m: &mut Machine, s: Settings, n: usize| {
                at += n;
                run(m, &s, None, &[0, 1].map(|c| tone[c][at - n..at].to_vec()), &[64])
            };
            step(&mut m, plain(Key::Stop), 4800);
            let mut out = step(&mut m, plain(Key::Record), 10_111);
            for (s, n) in [
                (s.clone(), 30_000), (Settings { reverse: !reverse, ..s.clone() }, 9_000), (Settings { speed: 2.0, ..s.clone() }, 9_000),
                (Settings { key: Key::Stop, ..s.clone() }, 3_000), (s.clone(), 9_000), (Settings { key: Key::Stop, ..s.clone() }, 30_000), (s.clone(), 9_000),
                (Settings { key: Key::Record, ..s.clone() }, 7_013), (Settings { looped: false, ..s.clone() }, 20_000), (Settings { key: Key::Stop, ..s }, 3_000),
            ] { out = join(&out, &step(&mut m, s, n)) }
            let r = rough(&out[0]);
            println!("motor {motor_s} reverse {reverse}: {r}");
            // a cut leaves a corner, about as steep as the tone; a jump would be 0.1 to 1
            assert!(peak(&out[0]) < 0.9 && r < 0.02, "{r}");
        }
    }
    // the song jumps about, as in a cycle
    let s = Settings { looped: true, bars: 1, play_bar: 2, ..plain(Key::Song) };
    let mut m = Machine::new(SR);
    let mut out = silence(0);
    for (from, n) in [(0, 3 * BAR + 1234), (BAR / 3, BAR), (2 * BAR + 77, 9000), (0, BAR + 9000), (5 * BAR, 5000)] { out = join(&out, &run(&mut m, &s, Some(from), &sine(100.0, n), &[256])) }
    let r = rough(&out[0]);
    println!("song {r}");
    assert!(peak(&out[0]) > 0.4 && r < 0.02, "{r}");
}

#[test]
fn a_loop_of_a_steady_tone_is_steady() {
    let mut m = Machine::new(SR);
    // whole turns, so only the seam could show
    run(&mut m, &plain(Key::Record), None, &sine(100.0, 480), &[64]);
    run(&mut m, &plain(Key::Stop), None, &sine(100.0, 480), &[64]);
    run(&mut m, &plain(Key::Record), None, &sine(100.0, 9600), &[64]);
    for reverse in [false, true] {
        let y = run(&mut m, &Settings { looped: true, reverse, ..plain(Key::Play) }, None, &silence(48000), &[64]);
        let at = level(&y[0][4800..43200], 100.0);
        assert!((at - 0.5).abs() < 0.002, "{at}");
        run(&mut m, &plain(Key::Stop), None, &silence(4800), &[64]);
    }
}

#[test]
fn a_stopped_machine_changes_nothing_and_a_full_tape_stops() {
    let mut m = Machine::new(8000.0);
    let x = phrase(8000, 8000);
    let thru = Settings { input: 1.0, ..plain(Key::Stop) };
    assert_eq!(run(&mut m, &thru, None, &x, &[100]), x);
    assert_eq!(m.reading().state, State::Empty);
    assert_eq!(run(&mut m, &Settings { key: Key::Record, ..thru.clone() }, None, &x, &[100]), x);
    assert_eq!(m.reading().state, State::Recording);
    run(&mut m, &Settings { key: Key::Record, ..thru.clone() }, None, &silence(60 * 8000), &[512]);
    let r = m.reading();
    assert_eq!((r.state, r.length_s), (State::Full, LONGEST_S));
    run(&mut m, &Settings { key: Key::Play, ..thru.clone() }, None, &silence(4000), &[100]);
    m.clear();
    assert_eq!(run(&mut m, &thru, None, &x, &[100]), x);
    assert_eq!(m.reading().length_s, LONGEST_S, "the tape stays over a reset");
    // more bars than fit
    let long = Settings { bars: 32, play_bar: 1, ..plain(Key::Song) };
    m.process(&long, &Song { playing: true, beat: 0.0, tempo: 60.0, beats_in_bar: 4.0 }, &mut [0.1; 64], &mut [0.1; 64]);
    assert_eq!(m.reading().length_s, LONGEST_S);
}

#[test]
fn drive_adds_overtones_and_keeps_about_the_level() {
    let go = |drive: f32, hz: f32| {
        let mut m = Machine::new(SR);
        run(&mut m, &plain(Key::Record), None, &sine(hz, 48000), &[512]);
        run(&mut m, &Settings { drive, ..plain(Key::Play) }, None, &silence(36000), &[512])[0][2400..].to_vec()
    };
    let rms = |x: &[f32]| (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt();
    let clean = go(0.0, 400.0);
    assert!(level(&clean, 1200.0) < 2e-5);
    let mut thirds = vec![];
    for d in [0.25, 0.5, 1.0] {
        let y = go(d, 400.0);
        let (db, third) = (20.0 * (rms(&y) / rms(&clean)).log10(), 20.0 * (level(&y, 1200.0) / level(&y, 400.0)).log10());
        println!("drive {d}: {db:.1} dB, third {third:.1} dB");
        assert!(db.abs() < 6.0);
        thirds.push(third);
    }
    assert!(thirds[0] < thirds[1] && thirds[1] < thirds[2] && thirds[0] > -50.0);
    // the 5th overtone of 7 kHz would fold to 13 kHz
    let fold = 20.0 * (level(&go(0.5, 7000.0), 13000.0) / 0.5).log10();
    println!("folded back: {fold:.0} dB");
    assert!(fold < -40.0);
}

#[test]
fn wow_sways_the_pitch_by_what_it_says() {
    let mut m = Machine::new(SR);
    run(&mut m, &plain(Key::Record), None, &sine(1000.0, 144_000), &[512]);
    let y = run(&mut m, &Settings { wow: 1.0, ..plain(Key::Play) }, None, &silence(140_000), &[512]);
    let up: Vec<f32> = y[0].windows(2).enumerate().filter(|(_, w)| w[0] < 0.0 && w[1] >= 0.0).map(|(i, w)| i as f32 + w[0] / (w[0] - w[1])).collect();
    let hz: Vec<f32> = up.windows(21).skip(50).map(|w| 20.0 * SR / (w[20] - w[0])).collect();
    let (lo, hi) = hz.iter().fold((f32::MAX, 0.0f32), |(a, b), x| (a.min(*x), b.max(*x)));
    println!("{lo} to {hi} Hz");
    assert!((984.0..990.0).contains(&lo) && (1010.0..1016.0).contains(&hi));
}

#[test]
fn bad_input_does_not_stay_on_the_tape() {
    let mut m = Machine::new(SR);
    let mut x = phrase(9600, 9600);
    (x[0][3000], x[1][4000]) = (f32::NAN, f32::INFINITY);
    let wild = Settings { drive: 1.0, wow: 1.0, looped: true, ..plain(Key::Play) };
    run(&mut m, &plain(Key::Record), None, &x, &[512]);
    let y = run(&mut m, &wild, None, &silence(20_000), &[512]);
    assert!(y.iter().flatten().all(|x| x.is_finite()));
}

#[test]
fn record_can_be_pushed_while_the_song_runs_the_machine() {
    let (mut m, x) = (Machine::new(SR), phrase(9600, 9600));
    let song = Settings { record_bar: 5, ..plain(Key::Song) };
    run(&mut m, &song, Some(0), &silence(4800), &[256]);
    run(&mut m, &plain(Key::Record), Some(4800), &x, &[256]);
    let y = run(&mut m, &plain(Key::Play), Some(14400), &silence(9600), &[256]);
    assert!(apart(&x[0][200..9000], &y[0][200..9000]) < 1e-3);
}

#[test]
fn a_reset_during_a_take_loses_nothing() {
    let (mut m, x) = (Machine::new(SR), phrase(19200, 19200));
    let half = |r: std::ops::Range<usize>| [x[0][r.clone()].to_vec(), x[1][r].to_vec()];
    run(&mut m, &plain(Key::Record), None, &half(0..9600), &[256]);
    m.clear();
    run(&mut m, &plain(Key::Record), None, &half(9600..19200), &[256]);
    let y = run(&mut m, &plain(Key::Play), None, &silence(19200), &[256]);
    assert!(apart(&x[0][200..9000], &y[0][200..9000]) < 1e-3 && apart(&x[0][9800..19000], &y[0][9800..19000]) < 1e-3);
}

#[test]
fn nothing_is_heard_after_the_end_and_play_starts_again_from_there() {
    let s = |key| Settings { wow: 1.0, motor_s: 0.3, ..plain(key) };
    for (reverse, speed) in [(false, 1.0), (true, 1.0), (true, 4.0), (false, 4.0)] {
        let mut m = Machine::new(SR);
        // sound on both sides of the take
        run(&mut m, &plain(Key::Stop), None, &sine(440.0, 9600), &[256]);
        run(&mut m, &plain(Key::Record), None, &sine(440.0, 9600), &[256]);
        run(&mut m, &plain(Key::Stop), None, &sine(440.0, 9600), &[256]);
        let go = |key| Settings { reverse, speed, ..s(key) };
        run(&mut m, &go(Key::Play), None, &silence(48000), &[256]);
        let after = run(&mut m, &go(Key::Play), None, &silence(4 * 48000), &[256]);
        assert_eq!(peak(&after[0]), 0.0, "reverse {reverse} speed {speed}");
        run(&mut m, &go(Key::Stop), None, &silence(2400), &[256]);
        assert!(peak(&run(&mut m, &go(Key::Play), None, &silence(9600), &[256])[0]) > 0.3, "reverse {reverse} speed {speed}");
    }
}
