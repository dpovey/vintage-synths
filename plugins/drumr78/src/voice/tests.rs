use super::*;
use synth_dsp::bench;
use crate::beat::{Program, Variation};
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

/// The first rhythm, standing still; BALANCE in the middle, no added voices, both jacks by themselves.
fn patch() -> Patch {
    Patch {
        panel: Panel { balance: 0.5, tambourine: 0.0, guiro: 0.0, metal: 0.0, accent: 0.5, volume: 1.0 },
        score: Score { rhythm: 0, and: None, version: 0, variation: Variation::Off, every: 0, program: None },
        cancel: [false; 4], fades: [0; 2], manual: false, tempo: 120.0, run: false, with_song: false, outputs: Outputs::Apart, fine: false,
    }
}
/// A program that strikes one voice at these clocks of each measure.
fn only(d: Drum, clocks: u64) -> Score { Score { program: Some(Program { rows: [(d as usize, [clocks; 2]), (0, [0; 2]), (0, [0; 2]), (0, [0; 2])] }), ..patch().score } }
struct Heard {
    mix: Vec<f32>,
    /// Volts at LOW and at HIGH.
    jacks: [Vec<f32>; 2],
    /// Each stroke: the sample, and the voice.
    strokes: Vec<(usize, Drum)>,
}
/// Renders in blocks as the wrapper does, telling it before each where the song is.
fn render(v: &mut Voice, p: &Patch, samples: usize, block: usize, beat: impl Fn(usize) -> Option<f64>) -> Heard {
    let mut h = Heard { mix: vec![0.0; samples], jacks: std::array::from_fn(|_| vec![0.0; samples]), strokes: vec![] };
    let mut r = [0.0; BLOCK];
    let mut from = 0;
    while from < samples {
        let n = block.min(samples - from);
        v.transport(&Transport { tempo: 120.0, beat: beat(from) });
        let was = v.since;
        v.render(p, &mut h.mix[from..from + n], &mut r[..n]);
        for (i, d) in Drum::ALL.into_iter().enumerate() { if (v.since[i] as usize) <= n && v.since[i] != was[i].saturating_add(n as u32) { h.strokes.push((from + n - v.since[i] as usize, d)) } }
        for (j, to) in h.jacks.iter_mut().enumerate() { for (to, x) in to[from..from + n].iter_mut().zip(&v.part(j)[..n]) { *to = x * FULL } }
        from += n;
    }
    assert!(h.mix.iter().chain(h.jacks.iter().flatten()).all(|x| x.is_finite()));
    h
}
fn run(v: &mut Voice, p: &Patch, secs: f32) -> Heard { render(v, p, (secs * SR) as usize, 32, |_| None) }
fn song(from: f64) -> impl Fn(usize) -> Option<f64> { move |i| Some(from + i as f64 / 24000.0) }
fn stroke(key: u8, velocity: f32, p: &Patch, secs: f32) -> Heard {
    let mut v = Voice::new(SR);
    v.note_on(key, velocity, p);
    run(&mut v, p, secs)
}
fn peak(x: &[f32]) -> f32 { x.iter().fold(0.0, |a, x| a.max(x.abs())) }
fn loud(x: &[f32]) -> f32 { (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt() }
fn ms(x: &[f32], from: f32, to: f32) -> &[f32] { &x[(from * 48.0) as usize..(to * 48.0) as usize] }
/// All voices up, where a knob can silence one.
fn all_up() -> Patch {
    let mut p = patch();
    (p.panel.tambourine, p.panel.guiro, p.panel.metal) = (1.0, 1.0, 1.0);
    p
}
fn of(h: &Heard, d: Drum) -> Vec<usize> { h.strokes.iter().filter(|s| s.1 == d).map(|s| s.0).collect() }

#[test]
fn a_softer_key_is_softer_and_a_hard_one_has_the_accent() {
    let p = all_up();
    for d in Drum::ALL {
        let all: Vec<f32> = [16, 40, 64, 90, 127].iter().map(|v| loud(&stroke(key_of(d), *v as f32 / 127.0, &p, 0.1).jacks[0])).collect();
        println!("{d:?}: {:.1} dB for an accent", 20.0 * (all[4] / all[3]).log10());
        assert!(all.windows(2).all(|w| w[1] > 1.1 * w[0]), "{d:?} {all:?}");
    }
    // from 90 to 111 it is a plain stroke, as the rhythm's own
    let [a, b] = [90, 111].map(|v| stroke(36, v as f32 / 127.0, &p, 0.1).jacks);
    assert_eq!(a, b);
}

#[test]
fn the_accent_knob_sets_how_much_louder_an_accent_is() {
    let mut p = patch();
    let all: Vec<f32> = [0.0, 0.5, 1.0].iter().map(|k| { p.panel.accent = *k; loud(&stroke(36, 1.0, &p, 0.1).jacks[0]) }).collect();
    let plain = loud(&stroke(36, 0.8, &p, 0.1).jacks[0]);
    println!("ACCENT at 0, half, full: {:?} dB", all.iter().map(|x| 20.0 * (x / plain).log10()).collect::<Vec<_>>());
    assert!(all[0] >= 0.99 * plain && all[1] > 1.1 * all[0] && all[2] > 1.1 * all[1], "{plain} {all:?}");
}

#[test]
fn the_rhythm_strikes_at_its_clocks_by_itself_and_with_the_song() {
    let mut p = patch();
    (p.run, p.score) = (true, only(Drum::Claves, 1 | 1 << 9 | 1 << 24 | 1 << 47));
    let want = [0, 18000, 48000, 94000, 96000];
    for block in [1, 7, 32] { assert_eq!(of(&render(&mut Voice::new(SR), &p, 97_000, block, |_| None), Drum::Claves), want, "{block}") }
    // the song leads it, once START BY says so, and from anywhere in it
    (p.run, p.with_song) = (false, true);
    let near = |got: Vec<usize>, want: &[usize]| assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| a.abs_diff(*b) < 3), "{got:?} for {want:?}");
    near(of(&render(&mut Voice::new(SR), &p, 97_000, 32, song(0.0)), Drum::Claves), &want);
    near(of(&render(&mut Voice::new(SR), &p, 49_000, 32, song(2.0)), Drum::Claves), &[0, 46000, 48000]);
    assert!(run(&mut Voice::new(SR), &p, 0.5).strokes.is_empty());
}

/// Triggers last as long as the clock's pulse, and a scrape as many of them as it is written for.
#[test]
fn what_hangs_on_the_clock_gets_longer_as_it_slows() {
    let mut p = all_up();
    (p.run, p.score, p.panel.tambourine) = (true, only(Drum::Claves, 0), 0.0);
    let scraped = |p: &Patch| {
        let h = run(&mut Voice::new(SR), p, 1.9 * 120.0 / p.tempo);
        let top = peak(&h.jacks[0]);
        let every = (SR * 0.02) as usize;
        h.jacks[0].chunks(every).take_while(|c| peak(c) > 0.03 * top).count() as f32 * 0.02
    };
    // the slow scrape is 11 clocks: 0.46 s at 120 beats a minute
    let [fast, slow] = [120.0, 60.0].map(|t| { p.tempo = t; scraped(&p) });
    println!("the first scrape sounds {fast:.2} s at 120 beats a minute and {slow:.2} at 60");
    assert!((0.38..0.62).contains(&fast) && (0.38..0.55).contains(&(slow - fast)), "{fast} {slow}");
    // every other voice takes only its trigger's first edge, and the last clock of a fast one is as good as a slow one's
    for d in [Drum::Bass, Drum::Snare, Drum::Claves, Drum::Cymbal, Drum::Maracas, Drum::Bell] {
        (p.panel, p.score) = (patch().panel, only(d, 1));
        let [quick, long] = [300.0, 40.0].map(|t| { p.tempo = t; loud(&run(&mut Voice::new(SR), &p, 0.19).jacks[0]) });
        println!("{d:?} at 40 beats a minute is {:.3} dB louder than at 300", 20.0 * (long / quick).log10());
        assert!((long / quick - 1.0).abs() < 0.05, "{d:?}: {quick} {long}");
    }
}

#[test]
fn cancel_takes_voices_out_at_once_and_leaves_the_rest() {
    let mut p = patch();
    p.run = true;
    let mut v = Voice::new(SR);
    let h = run(&mut v, &p, 1.0);
    assert_eq!((of(&h, Drum::Hat).len(), of(&h, Drum::Bass).len(), of(&h, Drum::Snare).len()), (4, 1, 1), "{:?}", h.strokes);
    p.cancel = [true, false, true, false];
    let h = run(&mut v, &p, 1.0);
    assert_eq!((of(&h, Drum::Hat).len(), of(&h, Drum::Bass).len(), of(&h, Drum::Snare).len()), (0, 2, 0), "{:?}", h.strokes);
    // each of them its own, and both where it has two
    use Drum::*;
    for (i, its) in [vec![Cymbal, Hat], vec![Bass], vec![Snare], vec![Bell, Claves]].into_iter().enumerate() {
        for all in [[Cymbal, Hat, Bass, Snare], [Bell, Claves, Rim, Conga]] {
            p.cancel = std::array::from_fn(|c| c == i);
            p.score.program = Some(Program { rows: all.map(|d| (d as usize, [1; 2])) });
            let h = run(&mut Voice::new(SR), &p, 0.1);
            for d in all { assert_eq!(of(&h, d).is_empty(), its.contains(&d), "{d:?} with CANCEL {i}") }
        }
    }
}

/// The two scrapes that a rhythm has are those of the two keys, and a slider moves only its own voice.
#[test]
fn a_rhythm_s_scrapes_are_the_keys_and_each_slider_has_its_voice() {
    let p = all_up();
    for (key, row, clocks) in [(74, Drum::Guiro as usize, 11), (73, beat::FAST, 5)] {
        let program = Program { rows: [(row, [(1 << clocks) - 1, 0]), (0, [0; 2]), (0, [0; 2]), (0, [0; 2])] };
        let beat = run(&mut Voice::new(SR), &Patch { run: true, score: Score { program: Some(program), ..p.score }, panel: Panel { tambourine: 0.0, metal: 0.0, ..p.panel }, ..p }, 0.4);
        let keyed = stroke(key, PLAIN, &p, 0.4);
        let far: Vec<f32> = beat.jacks[0].iter().zip(&keyed.jacks[0]).map(|(a, b)| a - b).collect();
        println!("key {key}: {:.4} V, the rhythm's differs by {:.5}", loud(&keyed.jacks[0]), loud(&far));
        assert!(loud(&far) < 0.05 * loud(&keyed.jacks[0]), "{key}");
    }
    for key in [54, 74, 53] {
        let heard = [54, 74, 53].map(|up| {
            let at = |k| (k == up) as u8 as f32;
            loud(&stroke(key, PLAIN, &Patch { panel: Panel { tambourine: at(54), guiro: at(74), metal: at(53), ..p.panel }, ..p }, 0.1).jacks[0])
        });
        for (up, x) in [54, 74, 53].into_iter().zip(heard) { assert!(if up == key { x > 0.003 } else { x < 1e-4 }, "key {key} with {up} up: {x} V") }
    }
}

#[test]
fn a_key_struck_again_soon_sounds_again_at_any_tempo() {
    let mut wrong = vec![];
    for tempo in [40.0, 120.0, 300.0] {
        for d in [Drum::Snare, Drum::Bass, Drum::Hat, Drum::Claves, Drum::Bell] {
            let p = Patch { tempo, ..patch() };
            let play = |strokes: &[bool]| {
                let mut v = Voice::new(SR);
                let mut all = vec![];
                for on in strokes { if *on { v.note_on(key_of(d), PLAIN, &p) }; all.extend(run(&mut v, &p, 0.012).jacks[0].iter()) }
                all
            };
            let (one, two) = (play(&[true, false, false]), play(&[true, true, false]));
            let added: Vec<f32> = one.iter().zip(&two).map(|(a, b)| b - a).collect();
            println!("{d:?} at {tempo}: {:.3} V, and a second stroke after 12 ms adds {:.3}", peak(&one), peak(&added));
            if peak(&added) < 0.15 * peak(&one) { wrong.push((d, tempo)) }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn all_notes_off_silences_the_voices_and_the_rhythm_runs_on() {
    let mut p = patch();
    (p.run, p.score) = (true, only(Drum::Cymbal, 1 | 1 << 24));
    let mut v = Voice::new(SR);
    let before = run(&mut v, &p, 0.1);
    v.all_off();
    let after = run(&mut v, &p, 0.1);
    println!("a cymbal of {:.3} V is at {:.6} 20 ms after all notes off", peak(&before.jacks[0]), peak(ms(&after.jacks[0], 20.0, 100.0)));
    assert!(peak(ms(&after.jacks[0], 20.0, 100.0)) < 1e-3 * peak(&before.jacks[0]) && v.light());
    let h = run(&mut v, &p, 1.0);
    assert!(of(&h, Drum::Cymbal).len() == 1 && peak(&h.jacks[0]) > 0.5 * peak(&before.jacks[0]), "{:?}", h.strokes);
    // also one that runs by the song, and one that fades; a rhythm that hangs on a key ends with it
    (p.run, p.with_song) = (false, true);
    let mut v = Voice::new(SR);
    render(&mut v, &p, 4800, 32, song(1.4));
    v.all_off();
    assert_eq!(of(&render(&mut v, &p, 24000, 32, song(1.6)), Drum::Cymbal).len(), 1);
    let mut v = Voice::new(SR);
    v.note_on(RUN_KEY, 0.8, &patch());
    run(&mut v, &patch(), 0.1);
    v.all_off();
    run(&mut v, &patch(), 0.1);
    assert!(!v.light());
}

/// One gate fades all in the original. Keys, which it hasn't got, go past it.
#[test]
fn keys_sound_while_the_rhythm_fades_and_neither_cuts_the_other_off() {
    let plain = stroke(49, PLAIN, &patch(), 0.2).jacks[0].clone();
    for fades in [[1, 1], [2, 2]] {
        let p = Patch { run: true, fades, ..patch() };
        // the same twice, once with a key in the fade
        let play = |key: bool| {
            let mut v = Voice::new(SR);
            run(&mut v, &p, 12.0);
            let stopped = Patch { run: false, ..p };
            run(&mut v, &stopped, 1.1);
            if key { v.note_on(49, PLAIN, &stopped) }
            let now = run(&mut v, &stopped, 0.2);
            let gate = v.gate;
            (now, gate, run(&mut v, &stopped, 1.0), v.light())
        };
        let ((a, ..), (b, gate, later, lit)) = (play(false), play(true));
        let added: Vec<f32> = a.jacks[0].iter().zip(&b.jacks[0]).map(|(a, b)| b - a).collect();
        println!("FADE {fades:?}: a key adds {:.3} V where it has {:.3} alone", loud(&added), loud(&plain));
        assert!((loud(&added) / loud(&plain) - 1.0).abs() < 0.15 && gate == Gate::Closing && lit && !later.strokes.is_empty());
        // a cymbal that rings as START fades a rhythm in rings on, and to the same samples
        let silent = Patch { score: only(Drum::Bass, 0), ..p };
        let mut v = Voice::new(SR);
        v.note_on(49, PLAIN, &patch());
        let before = run(&mut v, &Patch { run: false, ..silent }, 0.05).jacks[0].clone();
        let after = run(&mut v, &silent, 0.15).jacks[0].clone();
        let far = peak(&[before, after].concat().iter().zip(&plain).map(|(a, b)| a - b).collect::<Vec<_>>());
        println!("FADE {fades:?}: START moves a ringing cymbal by {far:.6} V of {:.3}", peak(&plain));
        assert!(far < 1e-3 * peak(&plain));
    }
}

#[test]
fn output_goes_from_one_jack_to_the_other_without_a_step() {
    let bend = |y: &[f32]| y.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0, f32::max);
    let play = |to: Outputs| {
        let p = Patch { outputs: Outputs::Low, ..patch() };
        let mut v = Voice::new(SR);
        v.note_on(36, PLAIN, &p);
        run(&mut v, &p, 0.03);
        let h = run(&mut v, &Patch { outputs: to, ..p }, 0.03);
        (peak(&h.mix), bend(&h.mix), bend(&h.jacks[0]) / FULL)
    };
    for to in [Outputs::Low, Outputs::High, Outputs::Apart] { println!("OUTPUT from LOW to {to:?}: of {:?}", play(to)) }
    for to in [Outputs::High, Outputs::Apart] { let (top, mix, part) = play(to); assert!(mix < 0.01 * top && part < 0.01 * top, "{to:?}") }
}

#[test]
fn the_metallic_beat_follows_cymbal_and_hi_hat_or_goes_its_own_way_without_them() {
    let mut p = patch();
    (p.run, p.panel.metal) = (true, 1.0);
    let h = run(&mut Voice::new(SR), &p, 1.99);
    assert_eq!(of(&h, Drum::Metal), of(&h, Drum::Hat));
    p.cancel[0] = true;
    let h = run(&mut Voice::new(SR), &p, 1.99);
    assert!(of(&h, Drum::Hat).is_empty() && of(&h, Drum::Metal) == (0..8).map(|i| 12000 * i).collect::<Vec<_>>(), "{:?}", h.strokes);
    // SWING's maracas also strike it
    (p.cancel[0], p.score.rhythm) = (false, 9);
    let h = run(&mut Voice::new(SR), &p, 1.99);
    let mut both = [of(&h, Drum::Cymbal), of(&h, Drum::Maracas)].concat();
    (both.sort(), both.dedup());
    assert_eq!(of(&h, Drum::Metal), both);
    // and a key does, with the slider up
    let mut v = Voice::new(SR);
    v.note_on(42, 0.8, &p);
    assert_eq!(v.struck(), 1 << 42 | 1 << 53);
}

#[test]
fn stop_ends_it_at_once_or_fades_and_the_keys_still_play() {
    let mut p = patch();
    p.run = true;
    for (fade, least, most) in [(0, 0.0, 0.3), (1, 1.5, 10.0), (2, 4.0, 20.0)] {
        p.fades[1] = fade;
        let mut v = Voice::new(SR);
        run(&mut v, &p, 2.0);
        let stopped = Patch { run: false, ..p };
        let mut secs = 0.0;
        let mut last = f32::MAX;
        while v.gate == Gate::Closing || secs == 0.0 {
            last = peak(&run(&mut v, &stopped, 0.1).jacks[0]);
            secs += 0.1;
            assert!(secs < most, "FADE OUT {fade} goes on after {secs} s");
        }
        println!("FADE OUT {fade}: {secs:.1} s, then {last} V");
        assert!(secs >= least && !v.light(), "{secs}");
        assert!(peak(&run(&mut v, &stopped, 0.3).jacks[0]) < 1e-3);
        v.note_on(36, 0.8, &stopped);
        let (again, new) = (run(&mut v, &stopped, 0.1), stroke(36, 0.8, &stopped, 0.1));
        assert!((loud(&again.jacks[0]) / loud(&new.jacks[0]) - 1.0).abs() < 0.02);
    }
}

#[test]
fn fade_in_brings_it_up_slowly() {
    let mut p = patch();
    p.run = true;
    let heard = |fade: usize| {
        let p = Patch { fades: [fade, 0], ..p };
        let h = run(&mut Voice::new(SR), &p, 10.0);
        h.jacks[0].chunks(SR as usize).map(loud).collect::<Vec<_>>()
    };
    let [off, short, long] = [0, 1, 2].map(heard);
    println!("seconds with FADE IN off {off:.3?}, short {short:.3?}, long {long:.3?}");
    assert!(short[0] < 0.5 * off[0] && long[1] < short[1] && short[9] > 0.9 * off[9]);
}

#[test]
fn the_run_key_and_the_vary_key_do_what_the_buttons_do() {
    let mut p = patch();
    p.score.variation = Variation::Break;
    let mut v = Voice::new(SR);
    assert!(!v.light() && v.step().is_none());
    v.note_on(RUN_KEY, 0.8, &p);
    run(&mut v, &p, 0.5);
    assert!(v.light() && v.tempo(&p) == Some(120.0) && v.readings()[0] == 0.0);
    v.note_on(VARY_KEY, 0.8, &p);
    assert_eq!(v.readings()[0], 1.0);
    run(&mut v, &p, 1.51);
    // the next measure rests, and the one after plays
    assert!(run(&mut v, &p, 1.9).strokes.is_empty() && !run(&mut v, &p, 0.5).strokes.is_empty());
    v.note_off(RUN_KEY, &p);
    run(&mut v, &p, 0.5);
    assert!(!v.light() && v.step().is_none());
    // MANUAL asks once, however long it is held
    p.run = true;
    run(&mut v, &p, 0.1);
    p.manual = true;
    run(&mut v, &p, 2.0);
    assert!(run(&mut v, &p, 1.7).strokes.is_empty() && !run(&mut v, &p, 0.5).strokes.is_empty());
}

#[test]
fn every_drum_note_plays_its_voice_and_lights_its_key() {
    let p = all_up();
    for key in 0..128 {
        if key == RUN_KEY { continue }
        let mut v = Voice::new(SR);
        v.note_on(key, 0.8, &p);
        let (on, struck_keys) = (v.sounding(), v.struck());
        let h = run(&mut v, &p, 0.1);
        match struck(key) {
            Some((d, _)) => {
                assert!(peak(&h.jacks[0]) > 0.005, "key {key}: {} V", peak(&h.jacks[0]));
                let keys = 1 << key_of(d) | if matches!(d, Drum::Hat | Drum::Cymbal) { 1 << key_of(Drum::Metal) } else { 0 };
                assert_eq!((on, struck_keys), (keys, keys));
                assert_eq!(struck(key_of(d)).unwrap().0, d);
            }
            None => assert!(peak(&h.jacks[0]) < 1e-6 && on == 0, "key {key}"),
        }
    }
}

#[test]
fn the_jacks_are_in_the_mix_one_at_a_time() {
    let p = patch();
    let play = |outputs| {
        let p = Patch { outputs, ..p };
        stroke(36, 0.3, &p, 0.2)
    };
    let [low, high, apart] = [Outputs::Low, Outputs::High, Outputs::Apart].map(play);
    assert!(peak(&apart.mix) == 0.0 && peak(&low.jacks.concat()) == 0.0 && peak(&high.jacks.concat()) == 0.0);
    for (h, jack) in [(low, 0), (high, 1)] { for (a, b) in h.mix.iter().zip(&apart.jacks[jack]) { assert!((a - overload(MAKE_UP * b / FULL)).abs() < 1e-5) } }
}

/// VOLUME up, every rhythm and its accents, and the whole kit at once: what the amplifier can give fits.
#[test]
fn the_jacks_are_within_full_scale() {
    let mut p = all_up();
    (p.run, p.panel.accent, p.panel.metal) = (true, 1.0, 1.0);
    let mut most = [0.0f32; 2];
    for rhythm in 0..beat::BUTTONS {
        p.score.rhythm = rhythm;
        let h = run(&mut Voice::new(SR), &p, 2.0);
        for (m, j) in most.iter_mut().zip(&h.jacks) { *m = m.max(peak(j)) }
    }
    println!("LOW has {:.2} V at most, HIGH {:.2}", most[0], most[1]);
    let mut v = Voice::new(SR);
    for d in Drum::ALL { v.note_on(key_of(d), 1.0, &p) }
    let all = run(&mut v, &Patch { run: false, ..p }, 0.3).jacks.map(|j| peak(&j));
    println!("all at once: LOW {:.2} V, HIGH {:.2}", all[0], all[1]);
    assert!(most.into_iter().chain(all).all(|x| x < 1.15 * FULL) && most[0] > 0.3 * FULL);
}

#[test]
fn anything_goes_without_blowing_up_allocating_or_going_on_for_ever() {
    beat::book();
    let mut rng = synth_dsp::Noise::new(78);
    let mut dice = |n: usize| ((rng.next() * 0.5 + 0.5) * n as f32) as usize % n;
    for sr in [44100.0, 48000.0, 96000.0, 192000.0] {
        let mut v = Voice::new(sr);
        let mut p = patch();
        let before = COUNT.get();
        let mut loudest = 0.0f32;
        for i in 0..(if sr < 90000.0 { 5000 } else { 1500 }) {
            // ends and middles, changed all the time
            let mut k = || [0.0, 1.0, 0.3, 0.8][dice(4)];
            if i % 7 == 0 {
                p.panel = Panel { balance: k(), tambourine: k(), guiro: k(), metal: k(), accent: k(), volume: k() };
                (p.run, p.manual, p.cancel) = (k() > 0.1, k() > 0.5, std::array::from_fn(|_| k() > 0.9));
                p.outputs = [Outputs::Low, Outputs::High, Outputs::Apart][dice(3)];
                p.fades = [dice(3), dice(3)];
                p.tempo = 40.0 + dice(260) as f32;
                p.score = Score {
                    rhythm: dice(beat::BUTTONS), and: (dice(3) == 0).then(|| dice(beat::BUTTONS)), version: dice(2), variation: [Variation::Other, Variation::Break, Variation::Fill(dice(9))][dice(3)], every: 2,
                    program: (dice(3) == 0).then(|| Program { rows: std::array::from_fn(|_| (dice(beat::ROWS), [dice(1 << 20) as u64, (dice(1 << 20) as u64) << 27])) }),
                };
            }
            for _ in 0..dice(4) { v.note_on(dice(128) as u8, dice(128) as f32 / 127.0, &p) }
            match dice(60) { 0 => v.all_off(), 1 => v.reset(), 3 => v.note_off(RUN_KEY, &p), _ => {} }
            let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
            v.render(&p, &mut l, &mut r);
            assert!(!v.kit.machine().any_missed(), "samples without an answer at {i}, {sr} Hz: {:?}", v.kit.machine().missed());
            for x in l.iter().chain(&r).chain((0..2).flat_map(|c| v.part(c))) {
                assert!(x.is_finite() && x.abs() <= MAKE_UP, "{x} at {i}, {sr} Hz");
                loudest = loudest.max(x.abs());
            }
        }
        assert_eq!(COUNT.get(), before, "it allocates at {sr} Hz");
        assert!(loudest > 0.3, "{loudest}");
        // all of it ends by itself
        (p.run, p.outputs, p.fades) = (false, Outputs::Low, [0; 2]);
        v.note_off(RUN_KEY, &p);
        let mut l = vec![0.0; 32];
        for _ in 0..(4.0 * sr / 32.0) as usize { v.render(&p, &mut l, &mut [0.0; 32]) }
        assert!(!v.kit.machine().awake() && peak(&l) < 1e-6, "still sounding at {sr} Hz: {}", peak(&l));
    }
}

#[test]
fn after_a_reset_it_is_silent_and_starts_afresh() {
    let p = all_up();
    let mut v = Voice::new(SR);
    for d in Drum::ALL { v.note_on(key_of(d), 1.0, &p) }
    run(&mut v, &p, 0.05);
    v.reset();
    assert_eq!(peak(&run(&mut v, &p, 0.1).jacks[0]), 0.0);
    v.reset();
    // a voice without noise is as from a new one
    v.note_on(36, 0.8, &p);
    let (again, new) = (run(&mut v, &p, 0.2), stroke(36, 0.8, &p, 0.2));
    assert!(again.jacks[0].iter().zip(&new.jacks[0]).all(|(a, b)| (a - b).abs() < 1e-3 * peak(&new.jacks[0])));
}

#[test]
fn quality_can_change_while_it_plays() {
    let mut p = all_up();
    (p.run, p.tempo, p.panel.metal) = (true, 300.0, 1.0);
    let mut v = Voice::new(SR);
    let usual = peak(&run(&mut v, &p, 1.0).jacks[0]);
    for i in 0..40 {
        p.fine = !p.fine;
        let top = peak(&render(&mut v, &p, 32 * (7 + i % 5), 32, |_| None).jacks[0]);
        assert!(top < 1.5 * usual, "{top} for {usual}");
    }
}


/// Strokes by hand, in milliseconds, and all of it. Key 0 is all notes off.
fn played(p: &Patch, strokes: &[bench::Stroke], ms: f64) -> Vec<f32> {
    let (mut v, mut all, at) = (Voice::new(SR), vec![], |ms: f64| (ms * 48.0) as usize);
    for (i, (from, key, velocity)) in strokes.iter().enumerate() {
        if *key == 0 { v.all_off() } else { v.note_on(*key, *velocity, p) }
        let to = strokes.get(i + 1).map_or(ms, |s| s.0);
        all.extend(render(&mut v, p, at(to) - at(*from), 32, |_| None).mix);
    }
    all
}
/// All notes off and a stroke in the same sample: what sounded still fades, and the stroke is whole.
#[test]
fn a_stroke_lets_the_last_one_end() { bench::a_stroke_lets_the_last_one_end(&[36, 38, 37, 42, 49, 70, 75, 56, 60, 61, 64, 54, 82, 74, 53], |strokes, ms| played(&Patch { outputs: Outputs::Low, ..all_up() }, strokes, ms)) }
fn stand_alone(every: bool) {
    bench::strokes_stand_alone(&[[42, 49], [42, 70], [49, 70], [54, 82], [74, 73], [36, 36], [38, 38], [37, 37], [42, 42], [49, 49], [70, 70], [75, 75], [56, 56], [60, 60], [61, 61], [64, 64], [54, 54], [82, 82], [74, 74], [53, 53]], 100, if every { &[3, 10, 25, 64] } else { &[10] }, every, |strokes, ms| played(&Patch { outputs: Outputs::Low, ..all_up() }, strokes, ms));
}
/// A soft stroke beside what rings, and a plain one beside a soft one. `-- --ignored` has all of the table.
#[test]
fn every_stroke_is_as_loud_as_by_itself() { stand_alone(false) }
#[test]
#[ignore]
fn every_stroke_is_as_loud_as_by_itself_at_any_moment() { stand_alone(true) }

/// `cargo test -p drumr78 cost -- --ignored --nocapture`: of real time, by the wall's clock. `scripts/cycles.py` is the exact one.
#[test]
#[ignore]
fn cost() {
    let mut p = Patch { outputs: Outputs::Low, ..patch() };
    let time = |name: &str, p: &Patch| {
        let mut v = Voice::new(SR);
        let t = std::time::Instant::now();
        run(&mut v, p, 5.0);
        println!("{name}: {:.2} % of one core", t.elapsed().as_secs_f32() / 5.0 * 100.0);
    };
    time("nothing sounds", &p);
    p.run = true;
    time("the first rhythm", &p);
    for d in Drum::ALL {
        // each sixteenth, for a guiro it scrapes as long
        let sixteenths = (0..16).fold(0, |r, i| r | if d == Drum::Guiro { 0b11 } else { 1 } << (3 * i));
        let mut p = Patch { score: only(d, sixteenths), ..p };
        p.panel.metal = (d == Drum::Metal) as u8 as f32;
        time(&format!("{d:?}"), &p);
    }
    let mut all = p;
    (all.panel.tambourine, all.panel.guiro, all.panel.metal, all.score.rhythm, all.score.and) = (1.0, 1.0, 1.0, 14, Some(13));
    time("two rhythms and all added voices", &all);
    time("the same in fine steps", &Patch { fine: true, ..all });
}
