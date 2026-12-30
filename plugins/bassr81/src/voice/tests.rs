use super::*;
use std::f64::consts::TAU;
use synth_dsp::pattern::{STEPS, Step, Time};

const SR: f32 = 48000.0;
const N: Step = Step { note: 0, accent: false, slide: false, time: Time::Note };
const REST: Step = Step { time: Time::Rest, ..N };

fn patch() -> Patch {
    Patch {
        tuning: Cents(0.0), square: false, cutoff: 0.6, resonance: 0.3, env_mod: 0.3, decay: 0.6, accent: 0.8, volume: 1.0, tempo: 120.0,
        mode: Mode::Keys, run: false, pattern: Pattern { steps: [REST; STEPS], len: STEPS, beats: 0.25 },
    }
}
/// These steps, then rests.
fn with(steps: &[Step], mode: Mode) -> Patch {
    let mut p = Patch { mode, ..patch() };
    p.pattern.steps[..steps.len()].copy_from_slice(steps);
    p
}
/// Renders in blocks of at most 32 as the wrapper does, telling it before each where the song is.
fn render(v: &mut Voice, p: &Patch, samples: usize, block: usize, beat: impl Fn(usize) -> Option<f64>) -> Vec<f32> {
    let mut l = vec![0.0; samples];
    let mut r = l.clone();
    for (i, (l, r)) in l.chunks_mut(block).zip(r.chunks_mut(block)).enumerate() {
        v.transport(&Transport { tempo: 120.0, beat: beat(i * block) });
        v.render(p, l, r);
    }
    assert!(l == r && l.iter().all(|x| x.is_finite()));
    l
}
fn run(v: &mut Voice, p: &Patch, secs: f32) -> Vec<f32> {
    render(v, p, (secs * SR) as usize, 32, |_| None)
}
fn song(from: f64) -> impl Fn(usize) -> Option<f64> { move |i| Some(from + i as f64 / 24000.0) }
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn level(x: &[f32], hz: f64) -> f64 {
    let n = x.len() as f64;
    let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, v)| {
        let a = TAU * hz * i as f64 / SR as f64;
        let w = *v as f64 * (1.0 - (TAU * i as f64 / n).cos());
        (re + w * a.cos(), im + w * a.sin())
    });
    2.0 * re.hypot(im) / n
}
/// Where notes start and end, by the key that sounds, a sample at a time.
fn keys(v: &mut Voice, p: &Patch, samples: usize, beat: impl Fn(usize) -> Option<f64>) -> Vec<(usize, u128)> {
    let (mut out, mut last) = (Vec::new(), v.sounding());
    for i in 0..samples {
        render(v, p, 1, 1, |_| beat(i));
        if v.sounding() != last { last = v.sounding(); out.push((i, last)) }
    }
    out
}

/// What an echo in time follows: the song, but the TEMPO knob from when the pattern runs by itself until the song plays again.
#[test]
fn it_goes_by_its_own_tempo_only_when_its_pattern_ran_without_the_song() {
    let mut v = Voice::new(SR);
    let still = || Patch { tempo: 97.0, ..with(&[N], Mode::Song) };
    let on = || Patch { run: true, ..still() };
    run(&mut v, &still(), 0.1);
    assert_eq!(v.tempo(&still()), None);
    run(&mut v, &on(), 0.1);
    assert_eq!(v.tempo(&on()), Some(97.0));
    run(&mut v, &still(), 0.1);
    assert_eq!(v.tempo(&still()), Some(97.0), "for the echoes after it");
    render(&mut v, &still(), 4800, 32, song(0.0));
    assert_eq!(v.tempo(&still()), None);
    render(&mut v, &on(), 4800, 32, song(1.0));
    assert_eq!(v.tempo(&on()), None);
}

#[test]
fn plays_in_tune_both_waves() {
    for square in [false, true] {
        let mut v = Voice::new(SR);
        let p = Patch { square, decay: 1.0, ..patch() };
        v.note_on(45, 0.5, &p);
        let x = run(&mut v, &p, 1.0);
        for cents in [-6.0, 6.0] { assert!(level(&x, 110.0) > level(&x, 110.0 * 2f64.powf(cents / 1200.0)), "{square}") }
    }
}

#[test]
fn an_overlap_slides_and_a_gap_does_not() {
    let p = patch();
    let mut v = Voice::new(SR);
    v.note_on(36, 0.5, &p);
    run(&mut v, &p, 0.2);
    let before = v.contour.clone().next(&Knobs { env_mod: 0.3, decay: 0.6, accent: 0.8, resonance: 0.3 }).level;
    v.note_on(48, 1.0, &p);
    run(&mut v, &p, 0.022);
    // after its time constant it has gone 63 % of the way, and the envelope went on
    assert!((v.note - 36.0 - 12.0 * 0.632).abs() < 0.1, "{}", v.note);
    assert!(v.contour.clone().next(&Knobs { env_mod: 0.3, decay: 0.6, accent: 0.8, resonance: 0.3 }).level < before);
    run(&mut v, &p, 0.1);
    assert!((v.note - 48.0).abs() < 0.1);
    v.note_off(48, &p);
    assert_eq!((v.target, v.slide), (36.0, true), "back to the key still held");
    v.note_off(36, &p);
    run(&mut v, &p, 0.1);
    assert!(v.idle);
    v.note_on(40, 0.5, &p);
    run(&mut v, &p, 0.001);
    assert_eq!(v.note, 40.0);
}

#[test]
fn hard_keys_are_accented() {
    let p = patch();
    let loud = |velocity: u8| {
        let mut v = Voice::new(SR);
        v.note_on(36, velocity as f32 / 127.0, &p);
        rms(&run(&mut v, &p, 0.1))
    };
    assert_eq!(loud(1), loud(104));
    assert!(loud(105) > 1.4 * loud(104), "{} {}", loud(105), loud(104));
    assert_eq!(loud(105), loud(127));
}

#[test]
fn the_pattern_follows_the_song_to_the_sample_and_the_key_transposes() {
    let p = with(&[N, REST, Step { note: 3, slide: true, ..N }, Step { note: 7, ..N }], Mode::Song);
    let mut v = Voice::new(SR);
    assert_eq!(keys(&mut v, &p, 100, |_| None), [], "the song is stopped");
    assert_eq!(keys(&mut v, &p, 24000, song(0.0)), [(0, 1 << 36), (3500, 0), (12000, 1 << 39), (18000, 1 << 43), (21500, 0)]);
    // bar 2, a fifth up
    v.note_on(43, 0.5, &p);
    let got = keys(&mut v, &p, 24000, song(4.0));
    assert_eq!(got, [(0, 1 << 43), (3500, 0), (12000, 1 << 46), (18000, 1 << 50), (21500, 0)]);
    v.note_off(43, &p);
    assert_eq!(keys(&mut v, &p, 3000, song(8.0)), [(0, 1 << 36)]);
    // stopped in the middle of a note
    assert_eq!(keys(&mut v, &p, 3000, |_| None), [(0, 0)]);
}

#[test]
fn a_held_key_runs_it_from_the_first_step_in_its_own_tempo() {
    let mut p = with(&[N, Step { note: 5, ..N }], Mode::HeldKey);
    p.tempo = 60.0;
    let mut v = Voice::new(SR);
    assert_eq!(keys(&mut v, &p, 1000, |_| None), []);
    v.note_on(40, 1.0, &p);
    assert_eq!(keys(&mut v, &p, 14000, |_| None), [(0, 1 << 40), (7000, 0), (12000, 1 << 45)]);
    // another key takes over from the next step, and the pattern goes on
    v.note_on(36, 1.0, &p);
    v.note_off(40, &p);
    assert_eq!(v.step(), Some(1));
    v.note_off(36, &p);
    assert_eq!((v.sounding(), v.step()), (0, None));
    v.note_on(38, 1.0, &p);
    assert_eq!(keys(&mut v, &p, 100, |_| None), [(0, 1 << 38)]);
}

#[test]
fn run_works_without_a_song_and_joins_one() {
    let mut p = with(&[N; 16], Mode::Keys);
    let mut v = Voice::new(SR);
    p.run = true;
    assert_eq!(keys(&mut v, &p, 6100, |_| None), [(0, 1 << 36), (3500, 0), (6000, 1 << 36)]);
    assert!(v.light());
    // the song starts at step 5
    keys(&mut v, &p, 100, song(1.0));
    assert_eq!(v.step(), Some(4));
    p.run = false;
    render(&mut v, &p, 32, 32, song(1.1));
    assert_eq!((v.sounding(), v.light()), (0, false));
    run(&mut v, &p, 0.1);
    assert!(v.idle);
}

#[test]
fn the_size_of_blocks_does_not_change_the_sound() {
    let p = with(&[Step { accent: true, slide: true, ..N }, Step { note: 12, ..N }, REST, Step { note: -5, accent: true, ..N }], Mode::Song);
    let whole = render(&mut Voice::new(SR), &p, 48000, 32, song(2.0));
    for block in [1, 7, 31] {
        let x = render(&mut Voice::new(SR), &p, 48000, block, song(2.0));
        let off = x.iter().zip(&whole).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(off < 1e-3, "{block}: {off}");
    }
}

#[test]
fn no_note_is_left_sounding() {
    let mut noise = synth_dsp::Noise::new(9);
    let mut r = move |n: usize| ((0.5 + 0.5 * noise.next()) * n as f32) as usize % n;
    let mut v = Voice::new(SR);
    let mut p = with(&[N; 16], Mode::Keys);
    let (mut down, mut beat, mut playing) = ([false; 128], 0.0, false);
    for _ in 0..6000 {
        match r(12) {
            0 => p.mode = [Mode::Keys, Mode::HeldKey, Mode::Song][r(3)],
            1 => p.run = r(3) == 0,
            2 => playing = !playing,
            3 => beat = r(40) as f64 / 3.0,
            4 => p.pattern.steps[r(16)] = Step { note: r(25) as i8 - 12, accent: r(2) == 0, slide: r(2) == 0, time: [Time::Note, Time::Tie, Time::Rest][r(3)] },
            5 => v.pedal(r(2) == 0, &p),
            6 if r(10) == 0 => { v.all_off(); down = [false; 128] }
            _ => {
                let k = 30 + r(20);
                down[k] = !down[k];
                if down[k] { v.note_on(k as u8, 0.9, &p) } else { v.note_off(k as u8, &p) }
            }
        }
        let n = 1 + r(900);
        render(&mut v, &p, n, 32, |i| playing.then_some(beat + i as f64 / 24000.0));
        beat += n as f64 / 24000.0;
    }
    (p.run, p.mode) = (false, Mode::Keys);
    v.pedal(false, &p);
    for (k, down) in down.iter().enumerate() { if *down { v.note_off(k as u8, &p) } }
    run(&mut v, &p, 0.2);
    assert!(v.sounding() == 0 && v.idle);
    assert!(run(&mut v, &p, 0.1).iter().all(|x| *x == 0.0));
}

#[test]
fn panic_ends_the_note_and_the_pattern_goes_on() {
    let p = with(&[N; 16], Mode::Song);
    let mut v = Voice::new(SR);
    keys(&mut v, &p, 1000, song(0.0));
    v.all_off();
    assert_eq!(v.sounding(), 0);
    assert_eq!(keys(&mut v, &p, 6000, song(1000.0 / 24000.0)), [(5000, 1 << 36)]);
}

#[test]
fn the_original_s_calibration_point_gives_500_hz() {
    // the service notes: cutoff in the middle, full resonance, no envelope: the filter rings at 500 Hz, to within 100
    let mut v = Accent::new(SR);
    let rest = (0..48000).map(|_| v.next(&Knobs { env_mod: 0.0, decay: 0.0, accent: 0.0, resonance: 1.0 }).cutoff).last().unwrap();
    let hz = cutoff_hz(0.5) * rest.exp();
    assert!((400.0..600.0).contains(&hz), "{hz}");
}

#[test]
fn resonance_peaks_at_the_cutoff_and_never_rings_by_itself() {
    let mut v = Voice::new(SR);
    let p = Patch { cutoff: 1.0, resonance: 1.0, env_mod: 0.0, ..patch() };
    v.note_on(36, 0.5, &p);
    let x = run(&mut v, &p, 1.0);
    let of = |n: i32| level(&x, n as f64 * 65.406);
    let peak = (25..58).max_by(|a, b| of(*a).total_cmp(&of(*b))).unwrap();
    assert!((1950.0..2350.0).contains(&(peak as f32 * 65.4)), "{peak}");
    // against the saw's own fall towards it
    let db = 20.0 * (of(peak) * peak as f64 / (of(3) * 3.0)).log10();
    assert!((12.0..30.0).contains(&db), "{db} dB");
    // held far past the end of its envelope there is nothing left
    run(&mut v, &p, 4.0);
    assert!(rms(&run(&mut v, &p, 0.1)) < 1e-4);
}

#[test]
fn it_has_the_level_of_the_others_and_stays_in_range() {
    for (square, resonance, accent, hard) in [(false, 0.3, 0.5, 0.5), (true, 0.3, 0.5, 0.5), (false, 0.9, 1.0, 1.0), (true, 1.0, 1.0, 1.0)] {
        let p = Patch { square, resonance, accent, volume: 0.8, ..patch() };
        let mut v = Voice::new(SR);
        v.note_on(40, hard, &p);
        let x = run(&mut v, &p, 0.3);
        println!("{square} {resonance} {accent}: rms {:.3}, peak {:.3}", rms(&x), x.iter().fold(0.0f32, |m, v| m.max(v.abs())));
        assert!(rms(&x) > 0.04 && x.iter().all(|x| x.abs() < 1.2));
    }
}

/// `cargo test --release -p bassr81 cost -- --ignored --nocapture`
#[test]
#[ignore]
fn cost() {
    let p = with(&[Step { accent: true, slide: true, ..N }; 16], Mode::Song);
    let mut v = Voice::new(SR);
    let t = std::time::Instant::now();
    render(&mut v, &p, 60 * SR as usize, 32, song(0.0));
    println!("{:.2} % of one core", t.elapsed().as_secs_f32() / 60.0 * 100.0);
}

/// Both ways to calculate the filter, for ears and for the clock: 32-bit floats at 48 kHz, in the folder that OUT names.
#[test]
#[ignore = "writes files"]
fn the_formula_and_the_circuit() {
    let out = std::path::PathBuf::from(std::env::var("OUT").expect("OUT, a folder"));
    let a = |note| Step { note, accent: true, ..N };
    let s = |note| Step { note, slide: true, ..N };
    let n = |note| Step { note, ..N };
    let steps = [n(0), a(12), n(0), s(3), n(0), REST, a(0), s(10), n(12), n(0), a(7), s(5), n(3), REST, a(0), s(-2)];
    for (name, square, cutoff, resonance, env_mod) in [("low", false, 0.3, 0.2, 0.3), ("squelch", false, 0.35, 0.85, 0.6), ("full", false, 0.6, 1.0, 0.6), ("square", true, 0.4, 0.9, 0.5)] {
        let p = Patch { square, cutoff, resonance, env_mod, decay: 0.5, tempo: 126.0, run: true, ..with(&steps, Mode::Keys) };
        for (kind, mut v) in [("formula", Voice::new(SR)), ("circuit", Voice::new(SR).with_parts(synth_dsp::bass_filter::Parts::STOCK))] {
            let t = std::time::Instant::now();
            let y = run(&mut v, &p, 8.0);
            println!("{name} {kind}: {:.2} % of a core, rms {:.4}, peak {:.3}", t.elapsed().as_secs_f64() / 8.0 * 100.0, rms(&y), y.iter().fold(0.0f32, |m, x| m.max(x.abs())));
            std::fs::write(out.join(format!("{name}-{kind}.f32")), y.iter().flat_map(|y| y.to_le_bytes()).collect::<Vec<_>>()).unwrap();
        }
    }
}
