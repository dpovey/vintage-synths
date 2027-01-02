use super::*;
use synth_dsp::bench;
use crate::beat::{CLOCKS, KEYS};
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

/// Everything up, BALANCE and the trimmers in the middle; ROCK 1, standing still.
fn patch() -> Patch {
    Patch {
        panel: Panel { balance: 0.5, volume: 1.0, quijada: 1.0, guiro: 1.0, tambourine: 1.0, loud: [0.5; 7], scrapes: [0.5; 3], gain: 0.1 },
        score: Score { key: 6, and: None, lower: false },
        tempo: 120.0, run: false, with_song: false, fine: false,
    }
}
struct Heard {
    y: Vec<f32>,
    /// Each stroke: the sample, and the voice.
    strokes: Vec<(usize, Drum)>,
}
/// Renders in blocks as the wrapper does, telling it before each where the song is.
fn render(v: &mut Voice, p: &Patch, samples: usize, block: usize, beat: impl Fn(usize) -> Option<f64>) -> Heard {
    let mut h = Heard { y: vec![0.0; samples], strokes: vec![] };
    let mut r = vec![0.0; block];
    let mut from = 0;
    while from < samples {
        let n = block.min(samples - from);
        v.transport(&Transport { tempo: 120.0, beat: beat(from) });
        let was = v.since;
        v.render(p, &mut h.y[from..from + n], &mut r[..n]);
        assert_eq!(h.y[from..from + n], r[..n]);
        for (i, d) in Drum::ALL.into_iter().enumerate() { if (v.since[i] as usize) <= n && v.since[i] != was[i].saturating_add(n as u32) { h.strokes.push((from + n - v.since[i] as usize, d)) } }
        from += n;
    }
    assert!(h.y.iter().all(|x| x.is_finite()));
    h
}
fn run(v: &mut Voice, p: &Patch, secs: f32) -> Heard { render(v, p, (secs * SR) as usize, 32, |_| None) }
/// A song at 120 beats a minute that plays from this beat.
fn song(from: f64) -> impl Fn(usize) -> Option<f64> { move |i| Some(from + i as f64 / SR as f64 * 2.0) }
fn stroke(key: u8, velocity: f32, p: &Patch, secs: f32) -> Vec<f32> {
    let mut v = Voice::new(SR);
    v.note_on(key, velocity, p);
    run(&mut v, p, secs).y
}
fn peak(x: &[f32]) -> f32 { x.iter().fold(0.0, |a, x| a.max(x.abs())) }
fn loud(x: &[f32]) -> f32 { (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt() }
fn ms(x: &[f32], from: f32, to: f32) -> &[f32] { &x[(from * 48.0) as usize..(to * 48.0) as usize] }
fn of(h: &Heard, d: Drum) -> Vec<usize> { h.strokes.iter().filter(|s| s.1 == d).map(|s| s.0).collect() }

#[test]
fn a_softer_key_is_softer_and_from_90_up_it_is_the_rhythms_own_stroke() {
    let p = patch();
    for d in Drum::ALL {
        let all: Vec<f32> = [16, 40, 64, 90].iter().map(|v| loud(&stroke(key_of(d), *v as f32 / 127.0, &p, 0.1))).collect();
        assert!(all.windows(2).all(|w| w[1] > 1.1 * w[0]), "{d:?} {all:?}");
        assert_eq!(stroke(key_of(d), PLAIN, &p, 0.05), stroke(key_of(d), 1.0, &p, 0.05), "{d:?}");
    }
}

#[test]
fn the_rhythm_strikes_at_its_clocks_by_itself_and_with_the_song() {
    let mut p = patch();
    p.run = true;
    let rows = p.score.measure().rows;
    for block in [1, 7, 32] {
        let h = render(&mut Voice::new(SR), &p, 97_000, block, |_| None);
        for d in Drum::ALL {
            let want: Vec<usize> = (0..=CLOCKS).filter(|c| beat::begins(rows[d as usize], c % CLOCKS)).map(|c| 2000 * c).collect();
            assert_eq!(of(&h, d), want, "{d:?} {block}");
        }
    }
    // the song leads it, once START BY says so, and from anywhere in it
    (p.run, p.with_song) = (false, true);
    let bass = |from, n| of(&render(&mut Voice::new(SR), &p, n, 32, song(from)), Drum::Bass);
    let (whole, half) = (bass(0.0, 95_000), bass(2.0, 47_000));
    assert!(whole.len() > 1 && half.len() == whole.iter().filter(|i| **i >= 47_990).count(), "{whole:?} {half:?}");
    assert!(half.iter().zip(whole.iter().filter(|i| **i >= 47_990)).all(|(a, b)| (a + 48_000).abs_diff(*b) < 3), "{whole:?} {half:?}");
    assert!(run(&mut Voice::new(SR), &p, 0.5).strokes.is_empty());
}
#[test]
fn a_switch_and_two_keys_choose_the_rhythm_at_the_next_measure() {
    let mut p = patch();
    (p.run, p.score.key) = (true, 3);
    let mut v = Voice::new(SR);
    let count = |h: &Heard| -> Vec<usize> { Drum::ALL.map(|d| of(h, d).len()).to_vec() };
    let want = |s: &Score| -> Vec<usize> { let m = s.measure(); m.rows.map(|r| (0..m.clocks).filter(|c| beat::begins(r, *c)).count()).to_vec() };
    assert_eq!(count(&run(&mut v, &p, 1.0)).iter().sum::<usize>() > 0, true);
    let old = p.score;
    p.score = Score { key: 5, and: Some(1), lower: true };
    let rest = count(&run(&mut v, &p, 1.0));
    assert!(rest.iter().zip(want(&old)).all(|(a, b)| *a <= b));
    assert_eq!(count(&run(&mut v, &p, 2.0)), want(&p.score));
}

/// The guiro scrapes for as long as its stroke lasts, in the rhythm and by a key; each slider moves only its own voice.
#[test]
fn a_scrape_hangs_on_the_clock_and_each_slider_has_its_voice() {
    let p = patch();
    let lasts = |tempo: f32, key: u8| {
        let y = stroke(key, 1.0, &Patch { tempo, ..p }, 2.0);
        let top = peak(&y);
        y.chunks(480).rposition(|c| peak(c) > 0.1 * top).unwrap() as f32 * 0.01
    };
    for (tempo, key, want) in [(120.0, 74, 0.458), (60.0, 74, 0.917), (120.0, 73, 0.208)] {
        let got = lasts(tempo, key);
        println!("a scrape by key {key} at {tempo} beats a minute sounds {got:.2} s");
        assert!((got - want).abs() < 0.06, "{key} at {tempo}: {got}");
    }
    for key in [58, 74, 54] {
        let heard = [58, 74, 54].map(|up| {
            let at = |k| (k == up) as u8 as f32;
            loud(&stroke(key, PLAIN, &Patch { panel: Panel { quijada: at(58), guiro: at(74), tambourine: at(54), ..p.panel }, ..p }, 0.1))
        });
        let own = heard.iter().fold(0.0f32, |a, x| a.max(*x));
        for (up, x) in [58, 74, 54].into_iter().zip(heard) { assert!(if up == key { x == own && x > 1e-3 } else { x < 0.01 * own }, "key {key} with {up} up: {x} V of {own}") }
    }
}
/// BALANCE tilts: the bass drum louder and cymbals and hi-hat softer, or the other way round. At either end the 50 k still let the other side through.
#[test]
fn balance_goes_from_the_bass_drum_to_the_cymbals() {
    let at = |key: u8| [0.0, 0.5, 1.0].map(|balance| loud(&stroke(key, 1.0, &Patch { panel: Panel { balance, ..patch().panel }, ..patch() }, 0.2)));
    for key in [36, 42, 49, 51, 38, 75] { let [a, b, c] = at(key); println!("BALANCE at 0, half and full for key {key}: {:.1} and {:.1} dB from the middle", 20.0 * (a / b).log10(), 20.0 * (c / b).log10()) }
    let [a, b, c] = at(36);
    assert!(a > 1.3 * b && b > 1.25 * c);
    for key in [42, 49, 51] { let [a, b, c] = at(key); assert!(c > 1.4 * b && b > 1.4 * a, "{key}") }
}

#[test]
fn a_key_struck_again_soon_sounds_again() {
    let p = patch();
    let mut wrong = vec![];
    for d in Drum::ALL {
        let play = |strokes: &[bool]| {
            let mut v = Voice::new(SR);
            let mut all = vec![];
            for on in strokes { if *on { v.note_on(key_of(d), PLAIN, &p) }; all.extend(run(&mut v, &p, 0.06).y) }
            all
        };
        let (one, two) = (play(&[true, false, false]), play(&[true, true, false]));
        let added: Vec<f32> = one.iter().zip(&two).map(|(a, b)| b - a).collect();
        println!("{d:?}: {:.3}, and a second stroke after 60 ms adds {:.3}", peak(&one), peak(&added));
        if d != Drum::Guiro && peak(&added) < 0.15 * peak(&one) { wrong.push(d) }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn all_notes_off_silences_the_voices_and_the_rhythm_runs_on() {
    let mut p = patch();
    (p.run, p.score) = (true, Score { key: 0, and: None, lower: true });
    let mut v = Voice::new(SR);
    let before = run(&mut v, &p, 0.05);
    v.all_off();
    let after = run(&mut v, &p, 0.1);
    println!("{:.3} is at {:.6} 20 ms after all notes off", peak(&before.y), peak(ms(&after.y, 20.0, 100.0)));
    assert!(peak(ms(&after.y, 20.0, 100.0)) < 0.012 * peak(&before.y) && v.light());
    assert!(!run(&mut v, &p, 1.5).strokes.is_empty());
    // one that hangs on a key ends with it
    let mut v = Voice::new(SR);
    v.note_on(RUN_KEY, 0.8, &patch());
    run(&mut v, &patch(), 0.1);
    v.all_off();
    run(&mut v, &patch(), 0.1);
    assert!(!v.light());
}
#[test]
fn the_run_key_does_what_start_does() {
    let p = patch();
    let mut v = Voice::new(SR);
    assert!(!v.light() && v.step().is_none());
    v.note_on(RUN_KEY, 0.8, &p);
    assert!(!run(&mut v, &p, 0.5).strokes.is_empty() && v.light() && v.tempo(&p) == Some(120.0));
    v.note_off(RUN_KEY, &p);
    assert!(run(&mut v, &p, 0.5).strokes.is_empty() && !v.light() && v.step().is_none());
}

#[test]
fn every_drum_note_plays_its_voice_and_lights_its_key() {
    let p = patch();
    for key in 0..128 {
        if key == RUN_KEY { continue }
        let mut v = Voice::new(SR);
        v.note_on(key, 0.8, &p);
        let (on, struck_keys) = (v.sounding(), v.struck());
        let h = run(&mut v, &p, 0.1);
        match struck(key) {
            Some((d, _)) => {
                assert!(peak(&h.y) > 0.005, "key {key}: {}", peak(&h.y));
                assert_eq!((on, struck_keys), (1 << key_of(d), 1 << key_of(d)));
                assert_eq!(struck(key_of(d)).unwrap().0, d);
            }
            None => assert!(peak(&h.y) < 1e-6 && on == 0, "key {key}"),
        }
    }
}

/// VOLUME up and PRE GAIN where it is: every rhythm, and the whole kit at once.
#[test]
fn the_jack_is_within_full_scale() {
    let mut p = patch();
    p.run = true;
    let mut most = 0.0f32;
    for i in 0..2 * KEYS {
        p.score = Score { key: i % KEYS, and: None, lower: i >= KEYS };
        let top = peak(&run(&mut Voice::new(SR), &p, 2.0).y);
        println!("{}: {top:.2}", beat::book()[i].name);
        most = most.max(top);
    }
    let mut v = Voice::new(SR);
    for d in Drum::ALL { v.note_on(key_of(d), 1.0, &p) }
    let all = peak(&run(&mut v, &Patch { run: false, ..p }, 0.3).y);
    println!("at most {most:.2}; all at once {all:.2}");
    assert!(most > 0.3 && most < 1.0 && all < 1.0);
}

#[test]
fn anything_goes_without_blowing_up_allocating_or_missing_a_sample() {
    beat::book();
    let mut rng = synth_dsp::Noise::new(66);
    let mut dice = |n: usize| ((rng.next() * 0.5 + 0.5) * n as f32) as usize % n;
    for sr in [44100.0, 48000.0, 96000.0, 192000.0] {
        let mut v = Voice::new(sr);
        let mut p = patch();
        let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
        let before = COUNT.get();
        for i in 0..(if sr < 90000.0 { 4000 } else { 1200 }) {
            match dice(14) {
                0 => p.score = Score { key: dice(KEYS), and: [None, Some(dice(KEYS))][dice(2)], lower: dice(2) == 0 },
                1 => p.run = dice(3) > 0,
                2 => p.tempo = [34.0, 120.0, 410.0][dice(3)],
                3 => p.panel.loud[dice(7)] = dice(5) as f32 / 4.0,
                4 => p.panel.scrapes[dice(3)] = dice(5) as f32 / 4.0,
                5 => p.panel.gain = dice(5) as f32 / 4.0,
                6 => (p.panel.balance, p.panel.volume) = (dice(5) as f32 / 4.0, dice(5) as f32 / 4.0),
                7 => (p.panel.quijada, p.panel.guiro, p.panel.tambourine) = (dice(3) as f32 / 2.0, dice(3) as f32 / 2.0, dice(3) as f32 / 2.0),
                8 => v.note_on(24 + dice(60) as u8, dice(128) as f32 / 127.0, &p),
                9 => v.note_off(24 + dice(60) as u8, &p),
                10 if dice(20) == 0 => v.all_off(),
                11 if dice(40) == 0 => v.reset(),
                12 if dice(20) == 0 => p.fine = !p.fine,
                _ => {}
            }
            v.render(&p, &mut l, &mut r);
            assert!(l.iter().all(|x| x.is_finite() && x.abs() <= 1.01), "{sr} at block {i}");
        }
        assert_eq!(COUNT.get(), before, "it allocates at {sr}");
        assert!(v.kit.machine().missed().is_empty(), "{sr}: {:?}", v.kit.machine().missed());
    }
}
/// Any rate a host may have: it starts, strikes each voice and is about as loud.
#[test]
fn it_plays_at_any_rate() {
    let p = patch();
    let mut wrong = vec![];
    for d in Drum::ALL {
        let at = |sr: f32| {
            let mut v = Voice::new(sr);
            // several strokes, for no two bursts of noise are as loud
            let (mut l, mut r) = (vec![0.0; (0.8 * sr) as usize], vec![0.0; (0.8 * sr) as usize]);
            for (l, r) in l.chunks_mut((0.1 * sr) as usize).zip(r.chunks_mut((0.1 * sr) as usize)) {
                v.note_on(key_of(d), 1.0, &p);
                for (l, r) in l.chunks_mut(32).zip(r.chunks_mut(32)) { v.render(&p, l, r) }
            }
            assert!(l.iter().all(|x| x.is_finite()) && v.kit.machine().missed().is_empty(), "{d:?} at {sr}: {:?}", v.kit.machine().missed());
            loud(&l)
        };
        let usual = at(48000.0);
        let all = [8000.0, 11025.0, 22050.0, 44100.0, 96000.0, 192000.0, 384000.0].map(|sr| 20.0 * (at(sr) / usual).log10());
        println!("{d:?} at 8, 11, 22, 44.1, 96, 192 and 384 kHz against 48: {all:.1?} dB");
        // noise of less bandwidth is less of it, and at 8 kHz there is next to none of a cymbal
        if all[3..].iter().any(|x| x.abs() > 2.0) || all.iter().any(|x| *x < -40.0 || *x > 6.0) { wrong.push(d) }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn after_a_reset_it_is_as_new() {
    let mut p = patch();
    p.run = true;
    let mut v = Voice::new(SR);
    run(&mut v, &p, 0.7);
    p.run = false;
    run(&mut v, &p, 0.05);
    v.reset();
    assert_eq!(peak(&run(&mut v, &p, 0.1).y), 0.0);
    for key in [36, 38, 49] {
        v.reset();
        v.note_on(key, 1.0, &p);
        let (again, new) = (run(&mut v, &p, 0.2).y, stroke(key, 1.0, &p, 0.2));
        assert!(again.iter().zip(&new).all(|(a, b)| (a - b).abs() < 1e-3 * peak(&new)), "{key}");
    }
}
#[test]
fn quality_can_change_while_it_plays() {
    let mut p = patch();
    (p.run, p.tempo) = (true, 300.0);
    let mut v = Voice::new(SR);
    let usual = peak(&run(&mut v, &p, 1.0).y);
    for i in 0..40 {
        p.fine = !p.fine;
        let top = peak(&render(&mut v, &p, 32 * (7 + i % 5), 32, |_| None).y);
        assert!(top < 1.5 * usual, "{top} for {usual}");
    }
}


/// Strokes by hand, in milliseconds, and all of it. Key 0 is all notes off.
fn played(p: &Patch, strokes: &[bench::Stroke], ms: f64) -> Vec<f32> {
    let (mut v, mut all, at) = (Voice::new(SR), vec![], |ms: f64| (ms * 48.0) as usize);
    for (i, (from, key, velocity)) in strokes.iter().enumerate() {
        if *key == 0 { v.all_off() } else { v.note_on(*key, *velocity, p) }
        let to = strokes.get(i + 1).map_or(ms, |s| s.0);
        all.extend(render(&mut v, p, at(to) - at(*from), 32, |_| None).y);
    }
    all
}
/// All notes off and a stroke in the same sample: what sounded still fades, and the stroke is whole.
#[test]
fn a_stroke_lets_the_last_one_end() { bench::a_stroke_lets_the_last_one_end(&[36, 38, 40, 37, 42, 49, 51, 56, 64, 61, 60, 75, 58, 74, 54], |strokes, ms| played(&patch(), strokes, ms)) }
fn stand_alone(every: bool) {
    bench::strokes_stand_alone(&[[49, 51], [36, 36], [38, 38], [40, 40], [37, 37], [42, 42], [49, 49], [51, 51], [56, 56], [64, 64], [61, 61], [60, 60], [75, 75], [58, 58], [74, 74], [54, 54]], 100, if every { &[3, 10, 25, 64] } else { &[10] }, every, |strokes, ms| played(&patch(), strokes, ms));
}
/// A soft stroke beside what rings, and a plain one beside a soft one. `-- --ignored` has all of the table.
#[test]
fn every_stroke_is_as_loud_as_by_itself() { stand_alone(false) }
#[test]
#[ignore]
fn every_stroke_is_as_loud_as_by_itself_at_any_moment() { stand_alone(true) }

/// By hand on all voices at once, some twice in the same moment. With finer steps no more sounds ring than may, and the stroke just played is always one of them; and all ring that would in a bounce and in usual steps.
#[test]
fn no_more_sounds_ring_than_may_and_the_last_stroke_always_does() {
    for (sr, fine, ahead, limited) in [(SR, true, false, true), (88200.0, false, false, true), (SR, false, false, false), (SR, true, true, false)] {
        let (mut v, p, mut most, mut full) = (Voice::new(sr), Patch { fine, ..patch() }, 0, 0);
        v.ahead(ahead);
        let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
        v.render(&p, &mut l, &mut r);
        for i in 0..24 {
            for (k, d) in Drum::ALL.into_iter().chain([Drum::Bass, Drum::Conga, Drum::Cymbal2]).enumerate() {
                let loud = [1.0, 0.5, 0.25, 0.12, 0.06][(i * 3 + k * 2 + k / DRUMS) % 5];
                v.strike(d, STROKE_S, loud);
                let [awake, last] = v.kit.machine().ringing(d, loud);
                assert!(last == 1, "{d:?}");
                (most, full) = (most.max(awake), full + (awake == MOST) as usize);
            }
            for _ in 0..(sr * 0.06) as usize / 32 { v.render(&p, &mut l, &mut r) }
        }
        println!("LIMIT at {sr}, fine {fine}, bounce {ahead}: at most {most}, {full} times at the limit");
        assert!(if limited { most == MOST && full > 100 } else { most > 2 * MOST }, "{sr} {fine} {ahead}: {most} {full}");
    }
}
/// A stroke that others give way to is to the bit what it is by itself. The voices of noise aren't compared, whose noise is at another place once others have sounded.
#[test]
fn a_stroke_that_others_give_way_to_is_whole() {
    let p = Patch { fine: true, ..patch() };
    for d in [Drum::Bass, Drum::Rim, Drum::CowBell, Drum::Conga, Drum::LargeBongo, Drum::SmallBongo, Drum::Claves, Drum::Guiro] {
        let play = |others: bool| {
            let mut v = Voice::new(SR);
            run(&mut v, &p, 0.01);
            for loud in [1.0, 0.4, 0.2] {
                for o in Drum::ALL { if others && o != d { v.strike(o, STROKE_S, loud) } }
                run(&mut v, &p, 0.008);
            }
            v.strike(d, STROKE_S, 0.1);
            (0..40).map(|_| { run(&mut v, &p, 0.0007); v.kit.machine().ring(d) }).collect::<Vec<_>>()
        };
        assert!(play(true) == play(false), "{d:?}");
    }
}

/// `cargo test -p drumk66 cost -- --ignored --nocapture`: of real time, by the wall's clock. `scripts/cycles.py` is the exact one.
#[test]
#[ignore]
fn cost() {
    let p = patch();
    let time = |name: &str, p: &Patch, keys: &[u8]| {
        let mut v = Voice::new(SR);
        let t = std::time::Instant::now();
        for _ in 0..40 {
            for k in keys { v.note_on(*k, 1.0, p) }
            run(&mut v, p, 0.125);
        }
        println!("{name}: {:.2} % of one core", t.elapsed().as_secs_f32() / 5.0 * 100.0);
    };
    time("nothing sounds", &p, &[]);
    for d in Drum::ALL { time(&format!("{d:?}"), &p, &[key_of(d)]) }
    let p = Patch { run: true, ..p };
    time("ROCK 1", &p, &[]);
    let all = Patch { score: Score { key: 1, and: Some(3), lower: false }, ..p };
    time("two rhythms", &all, &[]);
    time("the same in fine steps", &Patch { fine: true, ..all }, &[]);
}
