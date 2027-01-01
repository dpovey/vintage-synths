use super::*;
use crate::wheels::hertz;
use std::f64::consts::TAU;
use synth_plugin::BLOCK;

const SR: f32 = 48_000.0;
/// The line, without the cabinet: every drawbar in but what a test pulls out.
fn plain() -> Patch {
    Patch {
        pedal16: 0, pedal8: 0, feet16: 0, feet513: 0, feet8: 0, feet4: 0, feet223: 0, feet2: 0, feet135: 0, feet113: 0, feet1: 0, percussion: false, soft: false, fast: true, third: true, shake: false,
        shake_pedals: false, kind: 5, quiet: false, volume: 1.0, tone: 0.82, tune: synth_dsp::unit::Cents(0.0), cabinet: false, rotor: 1, drive: 0.5, distance: 0.5, width: 0.5, level: 1.0,
    }
}
fn full() -> Patch {
    Patch { pedal16: 8, pedal8: 8, feet16: 8, feet513: 8, feet8: 8, feet4: 8, feet223: 8, feet2: 8, feet135: 8, feet113: 8, feet1: 8, ..plain() }
}
fn play(o: &mut Organ, p: &Patch, seconds: f32) -> Vec<f32> {
    let n = (seconds * o.sr) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    for (l, r) in l.chunks_mut(BLOCK).zip(r.chunks_mut(BLOCK)) { o.render(p, l, r) }
    l
}
/// Full scale of a sine of `hz` in `y`, with a window that keeps neighbours apart.
fn part(y: &[f32], hz: f64) -> f64 {
    let n = y.len() as f64;
    let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| {
        let (s, c) = (TAU * hz * i as f64 / SR as f64).sin_cos();
        let x = *y as f64 * (1.0 - (TAU * i as f64 / n).cos());
        (a + x * s, b + x * c)
    });
    2.0 * a.hypot(b) / n
}
fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
fn peak(y: &[f32]) -> f32 { y.iter().fold(0.0, |m, x| m.max(x.abs())) }
fn missed(o: &Organ) -> usize {
    o.mixer.solved.missed + o.driver.solved.missed + o.percussion.strike.missed + o.percussion.pair.missed + o.output.solved.missed + o.amplifier.missed()
}

#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let f = full();
    for (name, keys, p) in [
        ("one key, line", 1, f), ("ten keys, line", 10, f), ("ten keys, cabinet", 10, Patch { cabinet: true, ..f }), ("ten keys, chorus, cabinet", 10, Patch { cabinet: true, shake: true, ..f }),
        ("ten keys, percussion, chorus, cabinet", 10, Patch { cabinet: true, shake: true, percussion: true, ..f }), ("all 61 and the pedals", 73, Patch { cabinet: true, shake: true, percussion: true, drive: 1.0, ..f }), ("none", 0, f),
    ] {
        let mut o = Organ::new(SR);
        for k in 0..keys { o.note_on(if keys > 10 { 24 + k } else { 48 + 4 * k } as u8, 1.0, &p) }
        play(&mut o, &p, 0.5);
        let start = std::time::Instant::now();
        let y = play(&mut o, &p, 2.0);
        println!("{name}: {:.2} % of a core, peak {:.3}; missed {}", 50.0 * start.elapsed().as_secs_f32(), peak(&y), missed(&o));
    }
}
/// The shop's rule: one key, the 25th, with the first four drawbars, gives 3 to 5 V on the line.
#[test]
fn a_key_gives_the_volts_that_the_shops_set() {
    let p = Patch { feet16: 8, feet513: 8, feet8: 8, feet4: 8, tone: 1.0, ..plain() };
    let mut o = Organ::new(SR);
    o.note_on(60, 1.0, &p);
    play(&mut o, &p, 0.5);
    let y = play(&mut o, &p, 1.0);
    let volts = (y.iter().map(|y| (y * y) as f64).sum::<f64>() / y.len() as f64).sqrt() / LINE as f64;
    println!("{volts:.2} V");
    assert!((3.0..5.5).contains(&volts));
}
/// Every key of MIDI's 128 sounds the wheel it is wired to, or nothing below the pedals, and lets go again.
#[test]
fn every_key_sounds_and_stops() {
    let p = Patch { feet8: 8, pedal16: 8, ..plain() };
    let mut o = Organ::new(SR);
    for key in [0u8, 23, 24, 35, 36, 48, 60, 77, 96, 108, 127] {
        o.note_on(key, 1.0, &p);
        play(&mut o, &p, 0.05);
        let y = play(&mut o, &p, 0.5);
        let wheel = if key < 24 { None } else if key < 36 { Some(key as usize - 24) } else { wiring::wheel(key, 2) };
        let level = wheel.map_or(db(peak(&y) as f64), |w| db(part(&y, hertz(w))));
        println!("{key}: {level:.1} dB");
        assert!(if key < 24 { peak(&y) < 1e-3 } else { level > -45.0 });
        assert_eq!(o.sounding(), 1 << key);
        o.note_off(key, &p);
        play(&mut o, &p, 0.1);
        assert!(o.closed == [0; BARS] && o.going == [0; BARS] && o.loud.iter().all(|l| l.silent()));
    }
    play(&mut o, &p, 3.0);
    assert!(o.silent());
}
/// All at once: no key takes another's place, no sample is missed, and it is quiet afterwards.
#[test]
fn all_keys_at_once() {
    let p = Patch { cabinet: true, percussion: true, shake: true, shake_pedals: true, drive: 1.0, ..full() };
    let mut o = Organ::new(SR);
    for k in 0..128 { o.note_on(k, 1.0, &p) }
    let y = play(&mut o, &p, 1.0);
    println!("peak {:.3}", peak(&y));
    assert!(peak(&y) < 4.0 && missed(&o) == 0 && o.sounding() == u128::MAX);
    o.all_off();
    play(&mut o, &p, 3.0);
    assert!(o.silent() && peak(&play(&mut o, &p, 0.1)) == 0.0);
}
/// Each drawbar at 8 against the 8' one, on a key in the middle: what the wheels, wires and filters make of them, in dB. And each place of a drawbar is 3 dB or so.
#[test]
fn the_drawbars_go_in_steps() {
    let level = |p: &Patch, hz: f64| { let mut o = Organ::new(SR); o.note_on(60, 1.0, p); play(&mut o, p, 0.3); db(part(&play(&mut o, p, 0.5), hz)) };
    let hz = hertz(wiring::wheel(60, 2).unwrap());
    let steps: Vec<f64> = (1..=8).map(|at| level(&Patch { feet8: at, ..plain() }, hz)).collect();
    println!("{steps:.1?}");
    for (i, two) in steps.windows(2).enumerate() { let want = 20.0 * (wiring::TAPS[i + 2] / wiring::TAPS[i + 1]).log10(); assert!((two[1] - two[0] - want).abs() < 0.7, "{i}") }
}
/// Percussion sounds for the first key only, dies away, and takes the 1' drawbar with it.
#[test]
fn percussion_strikes_once() {
    let p = Patch { percussion: true, third: false, feet1: 8, ..plain() };
    let hz = hertz(wiring::wheel(60, 3).unwrap());
    let mut o = Organ::new(SR);
    play(&mut o, &p, 0.5);
    o.note_on(60, 1.0, &p);
    let y = play(&mut o, &p, 1.5);
    let at = |s: f32| db(part(&y[(s * SR) as usize..][..4800], hz));
    println!("fast: {:.1} {:.1} {:.1} {:.1} {:.1} dB", at(0.02), at(0.1), at(0.2), at(0.4), at(0.8));
    assert!(at(0.02) > -50.0 && at(0.2) < at(0.02) - 3.0 && at(0.8) < at(0.02) - 25.0);
    // a second key while the first is down brings nothing
    o.note_on(64, 1.0, &p);
    let second = db(part(&play(&mut o, &p, 0.2)[960..], hertz(wiring::wheel(64, 3).unwrap())));
    assert!(second < at(0.02) - 25.0, "{second}");
    o.note_off(60, &p);
    o.note_off(64, &p);
    play(&mut o, &p, 0.3);
    o.note_on(64, 1.0, &p);
    let again = db(part(&play(&mut o, &p, 0.2)[960..], hertz(wiring::wheel(64, 3).unwrap())));
    assert!(again > at(0.02) - 8.0, "{again}");
}
/// The vibrato goes 6.87 times a second and bends the pitch more from V-1 to V-3; without it the pitch stands still.
#[test]
fn the_vibrato_bends_the_pitch() {
    let hz = hertz(wiring::wheel(72, 2).unwrap());
    // how far the phase goes to and fro, in turns
    let bend = |p: &Patch| {
        let mut o = Organ::new(SR);
        o.note_on(72, 1.0, p);
        play(&mut o, p, 0.5);
        let y = play(&mut o, p, 0.5);
        let piece = 480;
        let phases: Vec<f64> = y.chunks_exact(piece).enumerate().map(|(k, c)| {
            let (a, b) = c.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, co) = (TAU * hz * (k * piece + i) as f64 / SR as f64).sin_cos(); (a + *y as f64 * s, b + *y as f64 * co) });
            b.atan2(a) / TAU
        }).collect();
        let mut sum = phases[0];
        let gone: Vec<f64> = phases.windows(2).map(|w| { let d = w[1] - w[0]; sum += d - d.round(); sum }).collect();
        gone.iter().fold(f64::MIN, |m, x| m.max(*x)) - gone.iter().fold(f64::MAX, |m, x| m.min(*x))
    };
    let base = Patch { feet8: 8, ..plain() };
    let still = bend(&base);
    let v: [f64; 3] = std::array::from_fn(|k| bend(&Patch { shake: true, kind: k, ..base }));
    println!("without {still:.4}, V-1 to V-3 {v:.3?} turns of {hz:.0} Hz");
    assert!(still < 0.01 && v[0] > 0.05 && v[1] > 1.2 * v[0] && v[2] > 1.2 * v[1]);
}
/// The contacts of a key close one after the other, sooner for a fast key, and differently from key to key.
#[test]
fn contacts_close_one_after_the_other() {
    let p = full();
    let mut o = Organ::new(SR);
    let mut orders = std::collections::HashSet::new();
    for (key, velocity, most_ms) in (36..97).map(|k| (k as u8, 1.0, 1.6)).chain([(60, 0.0, 21.6), (61, 0.5, 6.6)]) {
        o.note_on(key, velocity, &p);
        let (mut l, mut r) = ([0.0], [0.0]);
        let mut at = [0usize; BARS];
        for i in 1..1100 {
            o.render(&p, &mut l, &mut r);
            for c in 0..BARS { if at[c] == 0 && o.closed[c] >> key & 1 == 1 { at[c] = i } }
        }
        let last = *at.iter().max().unwrap() as f32 / 48.0;
        assert!(at.iter().all(|a| *a > 0) && last <= most_ms && last > 0.6 * most_ms, "{key}: {at:?}");
        let mut order: [usize; BARS] = std::array::from_fn(|i| i);
        order.sort_by_key(|c| at[*c]);
        orders.insert(order);
        o.note_off(key, &p);
        for _ in 1..400 { o.render(&p, &mut l, &mut r) }
        assert_eq!(o.closed, [0; BARS]);
    }
    assert!(orders.len() > 4);
}
/// A host may ask for any number of samples at a time.
#[test]
fn blocks_make_no_difference() {
    let p = Patch { shake: true, percussion: true, cabinet: true, ..full() };
    let run = |size: usize| {
        let mut o = Organ::new(SR);
        o.note_on(50, 1.0, &p);
        o.note_on(57, 0.4, &p);
        let (mut l, mut r) = (vec![0.0; 9600], vec![0.0; 9600]);
        for (l, r) in l.chunks_mut(size).zip(r.chunks_mut(size)) { o.render(&p, l, r) }
        l
    };
    let (a, b) = (run(BLOCK), run(7));
    let apart = a.iter().zip(&b).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    println!("{apart:.1e} apart of {:.2}", peak(&a));
    assert!(peak(&a) > 0.01 && apart < 2e-3 * peak(&a));
}
/// A key sounds the same at every rate that a host uses.
#[test]
fn rates_agree() {
    let p = Patch { feet16: 8, feet8: 8, feet2: 8, ..plain() };
    let at = |sr: f32| {
        let mut o = Organ::new(sr);
        o.note_on(60, 1.0, &p);
        play(&mut o, &p, 0.3);
        let y = play(&mut o, &p, 1.0);
        [0, 2, 5].map(|b| {
            let hz = hertz(wiring::wheel(60, b).unwrap());
            let (a, c) = y.iter().enumerate().fold((0.0, 0.0), |(a, c), (i, y)| { let (s, k) = (TAU * hz * i as f64 / sr as f64).sin_cos(); (a + *y as f64 * s, c + *y as f64 * k) });
            db(2.0 * a.hypot(c) / y.len() as f64)
        })
    };
    let first = at(48_000.0);
    for sr in [44_100.0, 96_000.0, 192_000.0] { let other = at(sr); println!("{sr}: {other:.2?}, {first:.2?}"); for (a, b) in first.iter().zip(other) { assert!((a - b).abs() < 0.2) } }
}
/// How long a contact's click takes to come out, against `latency`: the middle of what a high tone's beginning does.
#[test]
fn the_latency_is_what_it_says() {
    let p = Patch { feet8: 8, ..plain() };
    // two organs, one with its keys a while later: no. The way of `Doubled` alone is what counts, as all circuits are as they are in the original
    let mut d = Doubled::default();
    let (hz, sr) = (3000.0, SR as f64);
    let (mut a, mut b) = (0.0, 0.0);
    for i in 0..48_000 {
        let y = d.down([0.0, 0.5].map(|half| (TAU * hz * (i as f64 + half) / sr).sin() as f32)) as f64;
        if i >= 4800 { let (s, c) = (TAU * hz * i as f64 / sr).sin_cos(); (a, b) = (a + y * s, b + y * c) }
    }
    let late = (-b.atan2(a) / TAU).rem_euclid(1.0) * sr / hz;
    println!("{late:.2} samples at 3 kHz, `latency` {}", LATENCY);
    assert!((late - LATENCY as f64).abs() < 0.5 && Organ::new(SR).latency(&p) == LATENCY);
}
/// After a reset it is as a new one, whatever was set before.
#[test]
fn a_reset_is_a_new_organ() {
    let p = Patch { shake: true, percussion: true, cabinet: true, rotor: 2, ..full() };
    let first = |o: &mut Organ| { o.wheel(0.5); for k in [48, 52, 55] { o.note_on(k, 0.7, &p) } play(o, &p, 0.3) };
    let new = first(&mut Organ::new(SR));
    for (name, other) in [
        ("as it is", p), ("drawbars", Patch { feet16: 2, feet1: 3, pedal16: 1, ..p }), ("percussion", Patch { percussion: false, ..p }), ("soft", Patch { soft: true, ..p }), ("slow", Patch { fast: false, ..p }),
        ("second", Patch { third: false, ..p }), ("vibrato", Patch { shake: false, shake_pedals: true, ..p }), ("kind", Patch { kind: 0, ..p }), ("quiet", Patch { quiet: true, ..p }), ("volume", Patch { volume: 0.2, ..p }),
        ("tone", Patch { tone: 0.1, ..p }), ("tune", Patch { tune: synth_dsp::unit::Cents(100.0), ..p }), ("cabinet", Patch { cabinet: false, ..p }), ("rotor", Patch { rotor: 0, ..p }), ("drive", Patch { drive: 1.0, ..p }),
        ("distance", Patch { distance: 0.0, ..p }), ("width", Patch { width: 1.0, ..p }), ("level", Patch { level: 0.3, ..p }),
    ] {
        let mut o = Organ::new(SR);
        first(&mut o);
        play(&mut o, &other, 0.2);
        o.reset();
        let off = first(&mut o).iter().zip(&new).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("{name}: {off:.1e}");
        assert!(off < 1e-7, "{name}: {off:e}");
        o.reset();
        assert!(peak(&play(&mut o, &p, 0.05)) == 0.0);
    }
}
/// The highest key with its highest drawbars, into a cabinet at full drive: what folds back from above the rate lies far below the tone.
#[test]
fn little_folds_back() {
    for cabinet in [false, true] {
        // a tone far off the grid of the rate, and a rotor that stands still
        let p = Patch { feet1: 8, cabinet, drive: 1.0, rotor: 0, tune: synth_dsp::unit::Cents(17.0), ..plain() };
        let hz = hertz(wiring::wheel(96, 8).unwrap()) * (17.0f64 / 1200.0).exp2();
        let mut o = Organ::new(SR);
        for k in [96, 84, 72] { o.note_on(k, 1.0, &p) }
        play(&mut o, &p, 0.5);
        let y = play(&mut o, &p, 1.0);
        let tone = part(&y, hz);
        let folded: Vec<(usize, f64, f64)> = (5..40).filter_map(|k| {
            let at = (k as f64 * hz).rem_euclid(SR as f64);
            let at = at.min(SR as f64 - at);
            let near = (1..5).any(|h| (at - h as f64 * hz).abs() < 20.0) || at < 20.0;
            (!near).then(|| (k, at, db(part(&y, at) / tone)))
        }).collect();
        let worst = folded.iter().copied().max_by(|a, b| a.2.total_cmp(&b.2)).unwrap();
        println!("cabinet {cabinet}: {hz:.0} Hz at {:.1} dB; the most that folds is harmonic {} at {:.0} Hz, {:.1} dB below", db(tone), worst.0, worst.1, -worst.2);
        assert!(worst.2 < -60.0);
    }
}
/// A tablet, a drawbar or the cabinet's switch under a held chord makes no step that the chord itself doesn't.
#[test]
fn switches_do_not_click() {
    let base = Patch { feet16: 8, feet8: 6, rotor: 0, drive: 0.3, ..plain() };
    // what lies above the chord's own tones, which end far below it
    let treble = |y: &[f32]| y.windows(4).fold(0.0f32, |m, w| m.max((w[3] - 3.0 * w[2] + 3.0 * w[1] - w[0]).abs()));
    for (name, other) in [
        ("cabinet", Patch { cabinet: true, ..base }), ("drawbar", Patch { feet4: 8, ..base }), ("vibrato", Patch { shake: true, ..base }), ("volume", Patch { quiet: true, ..base }), ("tone", Patch { tone: 0.2, ..base }),
        ("percussion", Patch { percussion: true, ..base }),
    ] {
        let mut o = Organ::new(SR);
        for k in [48, 52, 55] { o.note_on(k, 1.0, &base) }
        play(&mut o, &base, 0.5);
        let loud = peak(&play(&mut o, &base, 0.3));
        let still = treble(&play(&mut o, &base, 0.3)).max(treble(&{ let mut o = Organ::new(SR); for k in [48, 52, 55] { o.note_on(k, 1.0, &other) } play(&mut o, &other, 0.5); play(&mut o, &other, 0.3) }));
        let mut worst = 0.0f32;
        let mut peaks = [0.0; 6];
        for i in 0..6 { let y = play(&mut o, if i % 2 == 0 { &other } else { &base }, 0.1); worst = worst.max(treble(&y)); peaks[i] = peak(&y) }
        println!("{name}: {still:.1e} while nothing moves, {worst:.1e} when it does; peaks {loud:.2}, then {peaks:.2?}");
    }
}
