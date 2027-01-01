use super::*;
use crate::beat::ROWS;
use Drum::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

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

/// As drawn, with nothing in the own steps, which are what plays, and an output for each drum.
fn patch() -> Patch {
    Patch {
        sound: Sound::default(), level: [1.0; DRUMS], accent: 1.0, touch: false, volume: 1.0, tempo: 120.0, run: false, with_song: false, fill: false, every: 0,
        swing: 0.5, swing_all: false, plays: Plays::Own { rows: [[0; ROWS]; OWN], len: 16, beats: 0.25, vary: Vary::A }, skins: Skins::ByRhythm, apart: true, fine: false,
    }
}
fn set(p: &mut Patch, part: usize, d: Drum, steps: &[usize]) {
    let Plays::Own { rows, .. } = &mut p.plays else { panic!() };
    rows[part][1 + d as usize] = steps.iter().fold(0, |r, s| r | 1 << s);
}
struct Heard {
    mix: Vec<f32>,
    parts: Vec<Vec<f32>>,
}
/// Renders in blocks as the wrapper does, telling it before each where the song is.
fn render(v: &mut Voice, p: &Patch, samples: usize, block: usize, beat: impl Fn(usize) -> Option<f64>) -> Heard {
    let mut h = Heard { mix: vec![0.0; samples], parts: vec![vec![0.0; samples]; DRUMS] };
    let mut r = vec![0.0; block];
    let mut from = 0;
    while from < samples {
        let n = block.min(samples - from);
        v.transport(&Transport { tempo: 120.0, beat: beat(from) });
        v.render(p, &mut h.mix[from..from + n], &mut r[..n]);
        for (d, to) in h.parts.iter_mut().enumerate() { to[from..from + n].copy_from_slice(&v.part(d)[..n]) }
        from += n;
    }
    assert!(h.mix.iter().chain(h.parts.iter().flatten()).all(|x| x.is_finite()));
    h
}
fn run(v: &mut Voice, p: &Patch, secs: f32) -> Heard {
    render(v, p, (secs * SR) as usize, 32, |_| None)
}
fn stroke(key: u8, velocity: f32, p: &Patch, secs: f32) -> Vec<f32> {
    let mut v = Voice::new(SR);
    v.note_on(key, velocity, p);
    run(&mut v, p, secs).parts.swap_remove(struck(key).unwrap().0 as usize)
}
fn peak(x: &[f32]) -> f32 { x.iter().fold(0.0, |a, x| a.max(x.abs())) }
fn rms(x: &[f32]) -> f32 { (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt() }
/// Where strokes begin, in samples: it is loud after 20 ms of being far quieter.
fn starts(x: &[f32]) -> Vec<usize> {
    let top = peak(x);
    let (mut out, mut last) = (Vec::new(), usize::MAX / 2);
    for (i, v) in x.iter().enumerate() {
        if v.abs() > 0.1 * top {
            if out.is_empty() || i > last + 960 { out.push(i) }
            last = i;
        }
    }
    out
}

#[test]
fn one_loudness_unless_keys_are_felt_and_an_accent_adds_up_to_6_db() {
    let (still, felt) = (patch(), Patch { touch: true, ..patch() });
    let at = |p: &Patch, v: f32| rms(&stroke(36, v, p, 0.2));
    let plain = at(&still, 0.1);
    assert_eq!((at(&still, 1.0), at(&felt, MIDDLE)), (plain, plain));
    let near = |a: f32, b: f32| assert!((a / b - 1.0).abs() < 0.02, "{a} {b}");
    near(at(&felt, 1.0), 2.0 * plain);
    near(at(&Patch { accent: 0.0, ..felt }, 1.0), plain);
    near(at(&felt, MIDDLE / 2.0), plain / 4.0);
    // the same from an accented step
    let mut p = patch();
    set(&mut p, 0, Bass, &[0]);
    p.run = true;
    let mut accented = p;
    if let Plays::Own { rows, .. } = &mut accented.plays { rows[0][0] = 1 }
    let of = |p: &Patch| rms(&run(&mut Voice::new(SR), p, 0.2).parts[0]);
    near(of(&accented), 2.0 * of(&p));
}

#[test]
fn every_drum_note_plays_its_own_drum() {
    for key in 0..128u8 {
        let mut v = Voice::new(SR);
        v.note_on(key, 0.5, &patch());
        let h = run(&mut v, &patch(), 0.03);
        let loud: Vec<usize> = (0..DRUMS).filter(|d| peak(&h.parts[*d]) > 1e-3).collect();
        assert_eq!(loud, struck(key).map(|s| s.0 as usize).into_iter().collect::<Vec<_>>(), "key {key}");
    }
    for d in Drum::ALL { for conga in [false, true] { assert_eq!(struck(key_of(d, conga)), Some((d, conga && matches!(d, Low | High))), "{d:?}") } }
}

#[test]
fn the_rhythm_starts_strokes_on_its_steps_and_goes_with_the_song() {
    let mut p = patch();
    set(&mut p, 0, Rim, &[0, 4, 6, 12]);
    // 6000 samples to a step, and the decimator's delay
    let want = [0usize, 24000, 36000, 72000, 96000];
    let check = |x: &[f32], want: &[usize]| {
        let got = starts(x);
        assert_eq!(got.len(), want.len(), "{got:?}");
        for (g, w) in got.iter().zip(want) { assert!(g.abs_diff(*w) < 60, "{got:?} for {want:?}") }
    };
    check(&run(&mut Voice::new(SR), &Patch { run: true, ..p }, 2.1).parts[4], &want);
    // from the song's third beat on, whether by its own button or with the song
    for q in [Patch { run: true, ..p }, Patch { with_song: true, ..p }] {
        check(&render(&mut Voice::new(SR), &q, 60000, 32, |i| Some(2.0 + i as f64 / 24000.0)).parts[4], &[24000, 48000]);
    }
    assert_eq!(peak(&run(&mut Voice::new(SR), &Patch { with_song: true, ..p }, 0.5).parts[4]), 0.0);
    // swing moves all but every fourth: 6 to 1 puts step 6 at 6/7 of the beat's half
    let q = Patch { run: true, swing_all: true, swing: 0.75, ..p };
    check(&run(&mut Voice::new(SR), &q, 2.1).parts[4], &[0, 24000, 24000 + 18000, 72000, 96000]);
    assert_eq!(run(&mut Voice::new(SR), &Patch { swing_all: false, ..q }, 0.9).parts[4], run(&mut Voice::new(SR), &Patch { swing: 0.5, ..q }, 0.9).parts[4]);
}

/// The short steps leave the line that strikes a drum less time to come back.
#[test]
fn a_step_is_struck_however_far_it_swings() {
    for beats in [0.25, 0.125] {
        for d in [Bass, Snare, Low, High, Rim, Claves] {
            let mut p = Patch { run: true, swing_all: true, swing: 0.857, ..patch() };
            set(&mut p, 0, d, &(0..16).collect::<Vec<_>>());
            if let Plays::Own { beats: b, .. } = &mut p.plays { *b = beats }
            let x = &run(&mut Voice::new(SR), &p, 2.1).parts[d as usize];
            // what each step brings before the next, the short ones being 2/7 as long as without swing
            let (short, steps) = (24000.0 * beats * 2.0 / 7.0, (1.0 / beats) as usize);
            let least = (0..4 * steps).map(|i| {
                let (beat, i, half) = (i / steps, i % steps, steps / 2);
                let at = beat as f64 * 24000.0 + short * if i < half { 6 * i } else { 5 * half + i } as f64;
                peak(&x[at as usize + 20..(at + short) as usize + 20])
            }).fold(f32::MAX, f32::min);
            println!("{d:?}: {least:.3} of {:.3}", peak(x));
            assert!(least > 0.3 * peak(x), "{d:?} {beats}");
        }
    }
}

#[test]
fn keys_run_it_and_the_fill_comes_at_once() {
    let mut p = patch();
    set(&mut p, 0, Rim, &[0, 4, 8, 12]);
    set(&mut p, 2, Claves, &[0, 4, 8, 12]);
    let mut v = Voice::new(SR);
    v.note_on(RUN_KEY, 1.0, &p);
    assert!(v.light());
    let first = run(&mut v, &p, 0.3);
    v.note_on(FILL_KEY, 1.0, &p);
    assert_eq!(v.step(), Some(2));
    let rest = run(&mut v, &p, 2.0);
    assert_eq!((starts(&first.parts[4]).len(), peak(&first.parts[6])), (1, 0.0));
    // beats 2 to 4 are the fill's, and then bar 1 comes again
    assert_eq!((starts(&rest.parts[6]).len(), starts(&rest.parts[4]).len()), (3, 1));
    v.note_off(RUN_KEY, &p);
    assert!(!v.light() && v.step().is_none());
}

#[test]
fn the_closed_hi_hat_and_stop_end_the_open_one() {
    let mut p = patch();
    set(&mut p, 0, Open, &[0]);
    p.run = true;
    let mut v = Voice::new(SR);
    let on = run(&mut v, &p, 0.06);
    let off = run(&mut v, &Patch { run: false, ..p }, 0.1);
    assert!(peak(&on.parts[8]) > 0.1 && peak(&off.parts[8][2400..]) < 0.01 * peak(&on.parts[8]));
    let mut v = Voice::new(SR);
    v.note_on(46, 0.5, &p);
    let p = patch();
    run(&mut v, &p, 0.06);
    v.note_on(42, 0.5, &p);
    assert!(peak(&run(&mut v, &p, 0.1).parts[8][2400..]) < 0.01);
}

/// The original shorts its mixer soon after a stop. What a key struck rings on.
#[test]
fn a_stop_silences_the_rhythm_but_not_the_keys() {
    let mut p = patch();
    set(&mut p, 0, Low, &[0]);
    p.run = true;
    let mut v = Voice::new(SR);
    run(&mut v, &p, 0.03);
    v.note_on(48, 0.5, &p);
    v.note_on(46, 0.5, &p);
    let off = run(&mut v, &Patch { run: false, ..p }, 0.3);
    let at = |d: Drum, ms: usize| peak(&off.parts[d as usize][ms * 48..(ms + 20) * 48]);
    assert!(at(Low, 90) > 0.03 && at(Low, 180) < 1e-3 && at(High, 180) > 3e-3, "{} {} {}", at(Low, 90), at(Low, 180), at(High, 180));
    let rings = stroke(46, 0.5, &p, 0.3);
    let left = at(Open, 180) / peak(&rings[180 * 48..200 * 48]);
    assert!((left - 1.0).abs() < 0.1, "{left}");
    // and it can be started again at once
    run(&mut v, &p, 0.03);
    run(&mut v, &Patch { run: false, ..p }, 0.05);
    let on = run(&mut v, &p, 0.25);
    assert!(peak(&on.parts[Low as usize][150 * 48..]) > 3e-3);
}

/// A rhythm that starts again while the drums it silenced still ring begins with a whole stroke, and what still rang comes back without a click.
#[test]
fn the_first_stroke_after_a_stop_is_whole() {
    for d in Drum::ALL {
        let mut p = patch();
        set(&mut p, 0, d, &[0]);
        p.run = true;
        let first = run(&mut Voice::new(SR), &p, 0.03).parts.swap_remove(d as usize);
        for pause in [0.13, 0.2, 0.3] {
            let mut v = Voice::new(SR);
            run(&mut v, &p, 0.03);
            let before = run(&mut v, &Patch { run: false, ..p }, pause).parts.swap_remove(d as usize);
            let again = run(&mut v, &p, 0.03).parts.swap_remove(d as usize);
            let db = 20.0 * (peak(&again) / peak(&first)).log10();
            // noise and metal differ from stroke to stroke
            let near = if matches!(d, Bass | Low | High | Rim | Claves) { 0.5 } else { 1.5 };
            let jump = (again[0] - before[before.len() - 1]).abs() / peak(&first);
            assert!(db.abs() < near && jump < 0.1, "{d:?} after {pause} s: {db} dB, {jump}");
        }
    }
}

#[test]
fn a_rhythm_says_whether_its_toms_are_congas() {
    let with = |group, skins| congas(&Patch { plays: Plays::Rhythm { group, variation: 0, time: Time::Own }, skins, ..patch() });
    for (i, g) in groups().iter().enumerate() {
        assert_eq!((with(i, Skins::ByRhythm), with(i, Skins::Toms), with(i, Skins::Congas)), (g.congas, false, true));
    }
    assert_eq!(groups()[SWING].name, "Swing");
    assert!(!congas(&patch()));
}

#[test]
fn every_rhythm_sounds_and_none_overshoots() {
    for group in 0..groups().len() {
        for variation in 0..VARIATIONS {
            let p = Patch { plays: Plays::Rhythm { group, variation, time: Time::Own }, run: true, apart: false, tempo: 240.0, ..patch() };
            let x = render(&mut Voice::new(SR), &p, 48000, 32, |_| None).mix;
            assert!(rms(&x) > 0.01 && peak(&x) <= MAKE_UP, "{group} {variation}: {} {}", rms(&x), peak(&x));
        }
    }
}

#[test]
fn separate_outputs_are_the_drums_of_the_mix() {
    // one at a time, as together they share the mixer's limits
    for key in [36, 38, 45, 37, 46] {
        let apart = stroke(key, 0.5, &patch(), 0.1);
        let mut v = Voice::new(SR);
        let p = Patch { apart: false, ..patch() };
        v.note_on(key, 0.5, &p);
        let h = run(&mut v, &p, 0.1);
        assert!(h.parts.iter().all(|x| peak(x) == 0.0));
        for (a, b) in apart.iter().zip(&h.mix) { assert!((MAKE_UP * a - b).abs() < 1e-5, "{a} {b}") }
    }
}

#[test]
fn anything_goes_without_blowing_up_allocating_or_going_on_for_ever() {
    groups();
    let mut rng = synth_dsp::Noise::new(79);
    let mut dice = |n: usize| ((rng.next() * 0.5 + 0.5) * n as f32) as usize % n;
    for sr in [8000.0, 44100.0, 48000.0, 96000.0, 192000.0] {
        let mut v = Voice::new(sr);
        let mut p = Patch { apart: false, ..patch() };
        let before = COUNT.get();
        let mut loudest = 0.0f32;
        for i in 0..(if sr < 90000.0 { 3000 } else { 1000 }) {
            // ends and middles, changed all the time
            if i % 7 == 0 {
                let mut k = || [0.0, 1.0, 0.3, 0.8][dice(4)];
                p.sound = Sound { balance: std::array::from_fn(|_| k()), tune: std::array::from_fn(|_| k()), decay: std::array::from_fn(|_| k()), ..Default::default() };
                p.level = std::array::from_fn(|_| 2.0 * k());
                (p.accent, p.swing) = (k(), 0.5 + 0.35 * k() as f64);
                (p.touch, p.apart, p.run, p.swing_all, p.fill) = (k() > 0.5, k() > 0.5, k() > 0.5, k() > 0.5, k() > 0.5);
                p.every = [0, 2, 4][dice(3)];
                p.skins = [Skins::ByRhythm, Skins::Toms, Skins::Congas][dice(3)];
                p.plays = if dice(2) == 0 {
                    Plays::Rhythm { group: dice(16), variation: dice(3), time: [Time::Own, Time::Waltz, Time::Ballad, Time::Five][dice(4)] }
                } else {
                    Plays::Own { rows: std::array::from_fn(|_| std::array::from_fn(|_| dice(65536) as u32)), len: 1 + dice(16), beats: [0.25, 0.125][dice(2)], vary: Vary::Turns }
                };
                p.tempo = 40.0 + dice(260) as f32;
            }
            for _ in 0..dice(4) { v.note_on(dice(128) as u8, dice(128) as f32 / 127.0, &p) }
            match dice(60) { 0 => v.all_off(), 1 => v.reset(), 2 => v.press(49, 1.0), 3 => v.note_off(RUN_KEY, &p), _ => {} }
            let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
            if dice(9) == 0 { v.transport(&Transport { tempo: 140.0, beat: (dice(2) == 0).then_some(dice(99) as f64 / 3.0) }) }
            v.render(&p, &mut l, &mut r);
            for x in l.iter().chain((0..DRUMS).flat_map(|d| v.part(d))) {
                assert!(x.is_finite() && x.abs() <= MAKE_UP, "{x} at {i}, {sr} Hz");
                loudest = loudest.max(x.abs());
            }
        }
        assert_eq!(COUNT.get(), before, "it allocates at {sr} Hz");
        assert!(loudest > 0.5);
        // all of it ends by itself, also with every knob at the long end
        (p.run, p.with_song, p.apart, p.sound.decay, p.sound.balance) = (false, false, false, [1.0; DRUMS], [1.0; GROUPS]);
        v.note_off(RUN_KEY, &p);
        let mut l = vec![0.0; 32];
        for _ in 0..(16.0 * sr / 32.0) as usize { v.render(&p, &mut l, &mut [0.0; 32]) }
        let up: Vec<_> = v.strips.iter().enumerate().filter(|(_, s)| s.awake).map(|(d, s)| (Drum::ALL[d], s.quiet, s.gain)).collect();
        assert!(up.is_empty() && peak(&l) < 1e-6, "still sounding at {sr} Hz: {up:?}, {}", peak(&l));
    }
}

#[test]
fn after_a_reset_it_is_silent_and_starts_afresh() {
    let p = Patch { apart: false, ..patch() };
    let mut v = Voice::new(SR);
    for key in [36, 38, 45, 48, 64, 37, 56, 75, 49, 46] { v.note_on(key, 1.0, &p) }
    run(&mut v, &p, 0.05);
    v.reset();
    assert_eq!(peak(&run(&mut v, &p, 0.1).mix), 0.0);
    // each is as from a new one, to the last bit
    for key in [36, 38, 45, 48, 64, 37, 56, 75, 49, 46, 42] {
        v.reset();
        v.note_on(key, 0.8, &patch());
        let (a, b) = (&run(&mut v, &patch(), 0.2).parts[struck(key).unwrap().0 as usize], stroke(key, 0.8, &patch(), 0.2));
        assert!(*a == b, "{key}");
    }
}

/// How loud the knobs' own steps are: a tune, a decay or a balance turned while a tom rings adds nothing far above its tone.
#[test]
fn knobs_turn_without_steps() {
    let rough = |x: &[f32]| x.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0, f32::max);
    let still = stroke(45, 0.5, &patch(), 0.2);
    for which in 0..3 {
        let mut p = patch();
        let mut v = Voice::new(SR);
        v.note_on(45, 0.5, &p);
        let mut x = Vec::new();
        for i in 0..300 {
            let to = 0.5 + 0.4 * (i as f32 / 20.0).sin();
            match which { 0 => p.sound.tune[2] = to, 1 => p.sound.decay[2] = to, _ => p.sound.balance[2] = 0.5 + to }
            x.extend(render(&mut v, &p, 32, 32, |_| None).parts.swap_remove(2));
        }
        assert!(rough(&x[2000..]) < 6.0 * rough(&still[2000..]), "{which}: {} {}", rough(&x[2000..]), rough(&still[2000..]));
    }
}

/// `cargo test --release -p drumk79 cost -- --ignored --nocapture`
#[test]
#[ignore]
fn cost() {
    let mut p = Patch { apart: false, run: true, ..patch() };
    let time = |name: &str, p: &Patch, secs: f32| {
        let mut v = Voice::new(SR);
        let t = std::time::Instant::now();
        run(&mut v, p, secs);
        println!("{name}: {:.2} % of one core", t.elapsed().as_secs_f32() / secs * 100.0);
    };
    time("nothing sounds", &p, 10.0);
    for d in Drum::ALL {
        let mut p = p;
        set(&mut p, 0, d, &(0..16).collect::<Vec<_>>());
        time(&format!("{d:?}"), &p, 10.0);
    }
    if let Plays::Own { rows, .. } = &mut p.plays { *rows = [[0xffff; ROWS]; OWN] }
    time("everything on every step", &p, 10.0);
    let rhythm = Patch { plays: Plays::Rhythm { group: 7, variation: 0, time: Time::Own }, ..p };
    time("a rhythm", &rhythm, 10.0);
    time("a rhythm in fine steps", &Patch { fine: true, ..rhythm }, 10.0);
    time("everything in fine steps", &Patch { fine: true, ..p }, 10.0);
}

/// What a stroke is with these steps, by its own output.
fn stepped(d: Drum, conga: bool, fine: bool, ahead: bool) -> Vec<f32> {
    let p = Patch { fine, ..patch() };
    let mut v = Voice::new(SR);
    v.ahead(ahead);
    v.note_on(key_of(d, conga), 1.0, &p);
    render(&mut v, &p, 24_000, BLOCK, |_| None).parts.swap_remove(d as usize)
}
#[test]
fn finer_steps_come_closer_and_are_as_loud() {
    let treble = |x: &[f32]| x.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>();
    let power = |x: &[f32]| x.iter().map(|x| (*x as f64).powi(2)).sum::<f64>();
    for (d, conga) in Drum::ALL.into_iter().map(|d| (d, false)).chain([(Drum::Low, true), (Drum::High, true)]) {
        let best = stepped(d, conga, false, true);
        let far = |y: &[f32]| {
            // with longer steps a circuit answers a stroke a little earlier: by how much, in samples, and what differs besides
            let slope: Vec<f32> = (0..best.len()).map(|i| 0.5 * (best[(i + 1).min(best.len() - 1)] - best[i.saturating_sub(1)])).collect();
            let off: Vec<f32> = y.iter().zip(&best).map(|(a, b)| a - b).collect();
            let late = -off.iter().zip(&slope).map(|(o, s)| (o * s) as f64).sum::<f64>() / power(&slope);
            let off: Vec<f32> = off.iter().zip(&slope).map(|(o, s)| o + late as f32 * s).collect();
            let [a, b, c] = [(&off[..], &best[..]), (y, &best), (&treble(y), &treble(&best))].map(|(a, b)| 10.0 * (power(a) / power(b)).log10());
            [a, b, c, late]
        };
        let (plain, fine) = (far(&stepped(d, conga, false, false)), far(&stepped(d, conga, true, false)));
        println!("{d:?} {conga}: from eight steps, two are {:.1} dB and four {:.1}; louder by {:.2} and {:.2}, in the treble by {:.2} and {:.2}; earlier by {:.2} and {:.2} of a sample", plain[0], fine[0], plain[1], fine[1], plain[2], fine[2], -plain[3], -fine[3]);
        assert!(plain[1].abs() < 1.2 && fine[1].abs() < 0.25 && plain[2].abs() < 1.2 && fine[2].abs() < 0.5, "{d:?} {conga}");
        // noise and what never stops are never twice the same
        let chance = matches!(d, Drum::Snare | Drum::Bell | Drum::Cymbal | Drum::Open | Drum::Closed) || conga;
        assert!(chance || fine[0] < plain[0] - 6.0 && fine[0] < -20.0 && plain[3].abs() < 1.0, "{d:?} {conga}");
    }
}
#[test]
fn quality_can_change_while_it_plays() {
    let mut p = Patch { run: true, tempo: 300.0, ..patch() };
    p.plays = Plays::Own { rows: [[0xffff; ROWS]; OWN], len: 16, beats: 0.25, vary: Vary::A };
    let mut v = Voice::new(SR);
    let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
    let mut go = |v: &mut Voice, p: &Patch, blocks: usize| {
        let mut top = 0.0f32;
        for _ in 0..blocks {
            v.transport(&Transport::default());
            v.render(p, &mut l, &mut r);
            for i in 0..DRUMS { top = v.part(i).iter().fold(top, |m, x| m.max(x.abs())) }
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
    v.ahead(true);
    go(&mut v, &p, 1);
    assert_eq!(v.kit.steps(), 8);
    v.ahead(false);
    p.fine = false;
    COUNT.with(|c| c.set(0));
    let after = go(&mut v, &p, 1500);
    assert!(v.kit.steps() == 2 && COUNT.with(Cell::get) == 0 && (0.8..1.25).contains(&(after / usual)), "{after} for {usual}");
}

/// A copy of a kit that was made before is as a new one, whose circuits came to rest by themselves: at the rates of two, four and eight steps.
#[test]
fn copies_of_a_kit_are_fresh() {
    let sound = patch().sound;
    synth_dsp::bench::copies_are_fresh(&[88.2e3, 96e3, 192e3, 384e3], Kit::new, <Kit as Machine>::new, |kit| {
        for d in Drum::ALL { kit.hit(d, 0.06, &sound) }
        (0..4000).flat_map(|_| kit.next(&sound, &[true; DRUMS])).collect()
    });
}
/// Kits are made with the engine, and not as it plays, whatever is switched, nor for a reset.
#[test]
fn no_kit_is_made_on_the_audio_thread() {
    let (mut v, mut p) = (Voice::new(SR), patch());
    let made = synth_dsp::made::asked();
    for i in 0..6 {
        (p.fine, p.run) = (i % 2 == 1, i % 3 == 1);
        v.note_on(36, 1.0, &p);
        run(&mut v, &p, 0.05);
        if i > 2 { v.reset() }
    }
    assert_eq!(synth_dsp::made::asked(), made);
}
/// A copy has no room to spare, as what was made anew may have: it takes no memory as it plays either, nor for a reset.
#[test]
fn a_copy_takes_no_memory_as_it_plays() {
    drop(Voice::new(SR));
    let (mut v, mut p) = (Voice::new(SR), patch());
    let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
    COUNT.with(|c| c.set(0));
    for i in 0..6 {
        p.fine = i % 2 == 1;
        for key in 0..128 {
            v.note_on(key, 1.0, &p);
            for _ in 0..3 { v.render(&p, &mut l, &mut r) }
        }
        if i > 2 { v.reset() }
    }
    assert_eq!(COUNT.with(Cell::get), 0);
}
