use super::*;
use std::f64::consts::TAU;

const SR: f32 = 48_000.0;
fn patch() -> Patch {
    Patch { feet16: 8, feet8: 8, feet4: 8, mixture: 8, flutes: 8, reeds: 8, vibrato: false, volume: 1.0, speed: 0.37, gain: 0.2, tune: synth_dsp::unit::Cents(0.0) }
}
fn play(o: &mut Organ, p: &Patch, seconds: f32) -> Vec<f32> {
    let n = (seconds * o.sr) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    for (l, r) in l.chunks_mut(BLOCK).zip(r.chunks_mut(BLOCK)) { o.render(p, l, r) }
    l
}

/// Processor time, so that other programs don't count.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    unsafe extern "C" { fn clock_gettime_nsec_np(id: u32) -> u64; }
    let now = || unsafe { clock_gettime_nsec_np(16) };
    let p = Patch { vibrato: true, ..patch() };
    for sr in [SR, 192_000.0] { for (name, keys, again) in [("none", 0, false), ("one key", 1, false), ("ten keys", 10, false), ("61 keys", 61, false), ("61 keys struck again and again", 61, true)] {
        let mut o = Organ::new(sr);
        let key = |k: usize| if keys > 10 { 36 + k as u8 } else { TEN[k] };
        for k in 0..keys { o.note_on(key(k), 1.0, &p) }
        play(&mut o, &p, 1.0);
        // each block against the time it lasts
        let mut all: Vec<f64> = (0..(2.0 * sr) as usize / BLOCK).map(|i| {
            let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
            let start = now();
            if again && i % 20 == 0 { for k in 0..keys { if i % 40 == 0 { o.note_off(key(k), &p) } else { o.note_on(key(k), 1.0, &p) } } }
            o.render(&p, &mut l, &mut r);
            (now() - start) as f64 * 1e-7 * sr as f64 / BLOCK as f64
        }).collect();
        let mean = all.iter().sum::<f64>() / all.len() as f64;
        all.sort_by(f64::total_cmp);
        println!("{sr} Hz, {name}: {mean:.2} % of a core; of {BLOCK} samples the slowest in a thousand {:.1} %, the slowest {:.1} %", all[all.len() * 999 / 1000], all[all.len() - 1]);
    } }
}
const TEN: [u8; 10] = [48, 52, 55, 60, 64, 67, 72, 76, 79, 84];

/// Volts, or full scale, of a sine of `hz` in `y`, with a window that keeps neighbours apart.
fn part(y: &[f32], hz: f64) -> f64 { let [a, b] = ways(y, hz); a.hypot(b) }
/// The same as its cosine and its sine, counted from the first sample.
fn ways(y: &[f32], hz: f64) -> [f64; 2] {
    let n = y.len() as f64;
    let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| {
        let (s, c) = (TAU * hz * i as f64 / SR as f64).sin_cos();
        let x = *y as f64 * (1.0 - (TAU * i as f64 / n).cos());
        (a + x * c, b + x * s)
    });
    [2.0 * a / n, 2.0 * b / n]
}
fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
fn hertz(note: f64) -> f64 { 440.0 * ((note - 69.0) / 12.0).exp2() }
fn peak(y: &[f32]) -> f32 { y.iter().fold(0.0, |m, x| m.max(x.abs())) }

/// JMI's wiring list for the single manual: from which key to which each rank sounds, and from which note.
#[test]
fn the_contacts_lead_where_the_wiring_list_says() {
    let (first, last) = (*KEYS.start(), *KEYS.end());
    let all = |key: u8| (0..4).flat_map(move |c| notes(key, c)).collect::<Vec<_>>();
    assert_eq!(all(first), [36, 48, 60, 67, 72, 76, 84]);
    // 2 2/3' and 2' on every key, 1 3/5' up to the 44th, 1' up to the 37th, whose C is the one below again
    assert_eq!(all(last), [84, 96, 108, 115, 108]);
    let count = |rank: usize| KEYS.filter(|k| notes(*k, 3).any(|n| n == *k as usize + rank || (n == 108 && *k as usize + rank == 120))).count();
    assert_eq!([count(19), count(24), count(28), count(36)], [49, 49, 44, 37]);
    // beyond the original's keys nothing leads to a generator that isn't there
    for key in 0..128 { assert!(all(key).iter().all(|n| *n <= HIGHEST)) }
}
/// Every key of MIDI's 128 that has a generator sounds at its pitch, and lets go again.
#[test]
fn every_key_sounds_and_stops() {
    let p = Patch { feet16: 0, feet4: 0, mixture: 0, flutes: 0, ..patch() };
    let mut o = Organ::new(SR);
    for key in [0u8, 12, 24, 36, 48, 60, 77, 96, 108, 119, 120, 127] {
        o.note_on(key, 0.1, &p);
        play(&mut o, &p, 0.05);
        let y = play(&mut o, &p, 1.0);
        let level = db(part(&y, hertz(key as f64)));
        println!("{key}: {level:.1} dB");
        assert!(if key < 120 { level > -45.0 } else { peak(&y) < 1e-3 });
        assert_eq!(o.sounding(), 1 << key);
        o.note_off(key, &p);
        play(&mut o, &p, 0.1);
        assert!(o.heard == 0 && o.hanging == [0; 4] && o.wanted == [[0; 4]; 128]);
    }
    play(&mut o, &p, 40.0);
    assert!(o.silent());
}
/// All 128 at once: no key takes another's place, no sample is missed, and it is quiet afterwards.
#[test]
fn all_keys_at_once() {
    let p = patch();
    let mut o = Organ::new(SR);
    for k in 0..128 { o.note_on(k, 1.0, &p) }
    let y = play(&mut o, &p, 1.0);
    println!("peak {:.3}, strayed {}", peak(&y), o.preamp.steps.strayed);
    assert!(peak(&y) < 1.0 && o.preamp.steps.missed == 0 && o.sounding() == u128::MAX);
    o.all_off();
    play(&mut o, &p, 40.0);
    assert!(o.silent() && peak(&play(&mut o, &p, 0.1)) == 0.0);
}
/// The first harmonics of one key on one drawbar are those of the solved card behind the drawbars and the preamplifier.
#[test]
fn a_key_is_its_generator_through_the_drawbars() {
    let p = Patch { feet8: 0, feet4: 0, mixture: 0, flutes: 0, ..patch() };
    let mut o = Organ::new(SR);
    o.note_on(69, 1.0, &p);
    play(&mut o, &p, 0.5);
    let y = play(&mut o, &p, 1.0);
    // key A4 on 16' is the A below: output 5 of its card, counted from 0. The reeds' way is even
    let wave = &WAVES[9][5];
    let ours: Vec<f64> = (1..=9).map(|h| db(part(&y, 220.0 * h as f64))).collect();
    let want: Vec<f64> = (1..=9).map(|h| db(f64::hypot(wave[h - 1][0] as f64, wave[h - 1][1] as f64))).collect();
    println!("{ours:.1?}\n{want:.1?}");
    for h in 1..9 { assert!(((ours[h] - ours[0]) - (want[h] - want[0])).abs() < 0.7, "harmonic {}", h + 1) }
}
/// Struck again and again, a C and the C above it stay at the same place of each other's cycle: all octaves come from one oscillator.
#[test]
fn octaves_stay_locked() {
    let p = Patch { vibrato: true, ..patch() };
    let mut o = Organ::new(SR);
    for _ in 0..40 {
        o.note_on(60, 1.0, &p);
        play(&mut o, &p, 0.03);
        assert!(o.clock.phase(72).wrapping_sub(o.clock.phase(60).wrapping_mul(2)) <= 1);
        o.note_off(60, &p);
        play(&mut o, &p, 0.02);
    }
}
/// The contacts of a key close one after the other, within 6 ms, and differently from key to key.
#[test]
fn contacts_close_one_after_the_other() {
    let p = patch();
    let mut o = Organ::new(SR);
    let mut orders = std::collections::HashSet::new();
    for key in KEYS {
        o.note_on(key, 1.0, &p);
        let (mut l, mut r) = ([0.0], [0.0]);
        let mut at = [0usize; 4];
        for i in 1..400 {
            o.render(&p, &mut l, &mut r);
            for c in 0..4 { if at[c] == 0 && o.closed[c] >> key & 1 == 1 { at[c] = i } }
        }
        let ms = at.map(|a| a as f32 / 48.0);
        assert!(at.iter().all(|a| *a > 0 && *a <= 297), "{key}: {ms:?}");
        let mut order = [0, 1, 2, 3];
        order.sort_by_key(|c| at[*c]);
        orders.insert(order);
        o.note_off(key, &p);
        for _ in 1..400 { o.render(&p, &mut l, &mut r) }
        assert_eq!(o.closed, [0; 4]);
    }
    assert!(orders.len() > 2);
}
/// A host may ask for any number of samples at a time.
#[test]
fn blocks_make_no_difference() {
    let p = Patch { vibrato: true, ..patch() };
    let run = |size: usize| {
        let mut o = Organ::new(SR);
        o.note_on(50, 1.0, &p);
        o.note_on(57, 1.0, &p);
        let (mut l, mut r) = (vec![0.0; 9600], vec![0.0; 9600]);
        for (l, r) in l.chunks_mut(size).zip(r.chunks_mut(size)) { o.render(&p, l, r) }
        l
    };
    let whole = run(32);
    for size in [1, 7, 31] { assert!(run(size).iter().zip(&whole).all(|(a, b)| (a - b).abs() < 1e-5), "{size}") }
}
/// The vibrato moves every card, all at once, about as fast and as far as in the one recording that was found: 6.56 Hz, and 19 cents either way.
#[test]
fn the_vibrato_moves_all_twelve() {
    let mut p = Patch { vibrato: true, speed: 0.37, ..patch() };
    let mut o = Organ::new(SR);
    let mut all = vec![];
    for _ in 0..4500 { play(&mut o, &p, 32.5 / SR); all.push(o.pulled) }
    for n in 0..12 {
        let (low, high) = all.iter().fold((9.0f32, -9.0f32), |m, x| (m.0.min(x[n]), m.1.max(x[n])));
        println!("card {n}: {:+.1} to {:+.1} cents", 100.0 * low, 100.0 * high);
        assert!(high - low > 0.15 && high - low < 0.7);
    }
    let turns = all.windows(2).filter(|w| w[0][0] < 0.0 && w[1][0] >= 0.0).count();
    println!("{turns} turns in 3 s");
    assert!((18..=21).contains(&turns));
    // switched off, what leaks through 1 M is under a fifth of a cent
    p.vibrato = false;
    play(&mut o, &p, 1.0);
    for _ in 0..500 { play(&mut o, &p, 32.5 / SR); assert!(o.pulled.iter().all(|x| x.abs() < 0.004), "{:?}", o.pulled) }
    // the wheel is the same switch
    o.wheel(1.0);
    let far = (0..500).map(|_| { play(&mut o, &p, 32.5 / SR); o.pulled[0].abs() }).fold(0.0, f32::max);
    assert!(far > 0.05);
}
/// What folds back: the lines that belong to no harmonic of the highest key, at the host's lowest usual rate, bent up as far as it goes.
#[test]
fn nothing_folds_back_that_is_heard() {
    let sr = 44_100.0;
    let p = patch();
    let mut o = Organ::new(sr);
    o.bend(0.37);
    o.note_on(96, 1.0, &p);
    play(&mut o, &p, 0.5);
    let y = play(&mut o, &p, 1.0);
    let y: Vec<f64> = y.iter().enumerate().map(|(i, y)| *y as f64 * (1.0 - (TAU * i as f64 / y_len(sr)).cos())).collect();
    let line = |hz: f64| { let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (TAU * hz * i as f64 / sr as f64).sin_cos(); (a + y * s, b + y * c) }); 2.0 * a.hypot(b) / y.len() as f64 };
    let base = hertz(84.0 + 0.74 + 100.0 * 0.0);
    let loud = line(base);
    // every multiple of the 16' note's pitch belongs there, also those that add and subtract; the rest was folded
    let worst = (60..18_000).step_by(20).map(|f| f as f64).filter(|f| { let r = (f / base).fract(); r.min(1.0 - r) * base > 60.0 }).map(line).fold(0.0, f64::max);
    println!("folded {:.1} dB below the first harmonic", db(worst / loud));
    assert!(db(worst / loud) < -60.0);
}
fn y_len(sr: f32) -> f64 { sr as f64 }
/// At other rates it is as loud and has the same harmonics.
#[test]
fn rates_agree() {
    let p = Patch { gain: 0.1, ..patch() };
    let at = |sr: f32| {
        let mut o = Organ::new(sr);
        for k in [48, 55, 64] { o.note_on(k, 1.0, &p) }
        play(&mut o, &p, 0.5);
        let y = play(&mut o, &p, 1.0);
        db((y.iter().map(|y| (*y as f64).powi(2)).sum::<f64>() / y.len() as f64).sqrt())
    };
    let usual = at(48_000.0);
    for sr in [22_050.0, 44_100.0, 88_200.0, 96_000.0, 192_000.0] { let x = at(sr); println!("{sr}: {x:.2} dB, {usual:.2}"); assert!((x - usual).abs() < 0.3) }
}
/// How long a contact's step takes to come out, against when it closed.
#[test]
fn the_host_is_told_of_the_delay() {
    let mut up = Doubled::default();
    // a slow sine, up and down again: how far it lags
    let hz = 1000.0;
    let y: Vec<f32> = (0..4800).map(|i| { let x = (TAU * hz * i as f64 / SR as f64).sin() as f32; let u = up.up(x); up.down(u) }).collect();
    let (a, b) = y[2400..].iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (TAU * hz * (i + 2400) as f64 / SR as f64).sin_cos(); (a + *y as f64 * s, b + *y as f64 * c) });
    let lag = (-b).atan2(a) / TAU * SR as f64 / hz;
    println!("{lag:.2} samples");
    assert!((lag - LATENCY as f64).abs() < 0.5);
}
/// How loud the registrations are, for whoever sets LEVEL.
#[test]
fn chords_bend_it_as_the_circuit_would() {
    for (name, keys) in [("one", &[60u8][..]), ("a chord", &[48, 55, 60, 64]), ("ten keys", &[48, 52, 55, 60, 64, 67, 72, 76, 79, 84])] {
        for gain in [0.0, 0.2, 0.5] {
            let p = Patch { gain, ..patch() };
            let mut o = Organ::new(SR);
            for k in keys { o.note_on(*k, 1.0, &p) }
            play(&mut o, &p, 0.5);
            let y = play(&mut o, &p, 0.5);
            let rms = (y.iter().map(|y| y * y).sum::<f32>() / y.len() as f32).sqrt();
            println!("{name}, gain {gain}: peak {:.3}, rms {:.1} dB, first stage {:.2} V", peak(&y), db(rms as f64), o.preamp.steps.output(1)[0]);
            assert!(peak(&y) < 1.0 && peak(&y) > 0.01);
        }
    }
}

/// Only REEDS, which lets everything through evenly, and so soft that nothing bends.
fn even() -> Patch { Patch { feet16: 0, feet8: 0, feet4: 0, mixture: 0, flutes: 0, gain: 0.0, ..patch() } }
/// How loud each of these generators' first harmonic is in what a chord gives, in dB, but for one number that is the same for every chord.
fn expected(p: &Patch, keys: &[u8]) -> Vec<(usize, f64)> {
    let drawbars = [p.feet16, p.feet8, p.feet4, p.mixture];
    let all: Vec<(usize, usize)> = keys.iter().flat_map(|k| (0..4).flat_map(move |c| notes(*k, c).map(move |n| (c, n)))).collect();
    let (share, _) = footage(std::array::from_fn(|c| (drawbars[c], all.iter().filter(|a| a.0 == c).count() as f64 / ISOLATOR)));
    let mut found: Vec<(usize, f64)> = vec![];
    for (c, n) in all {
        if drawbars[c] == 0 { continue }
        if let Some(f) = found.iter_mut().find(|f| f.0 == n) { f.1 += share[c] } else { found.push((n, share[c])) }
    }
    found.into_iter().map(|(n, share)| { let [a, b] = WAVES[n % 12][9 - n / 12][0]; (n, db(share * f64::hypot(a as f64, b as f64))) }).collect()
}
/// All 49 keys on each drawbar alone: every generator that a key leads there is as loud as its card and the drawbars make it. Two notes of the mixture that are
/// harmonics of a lower one are left out, as that adds to them.
#[test]
fn every_key_is_as_loud_as_its_generators() {
    let mut usual = None;
    for bar in [1, 0, 2, 3] {
        let p = match bar { 0 => Patch { feet16: 8, ..even() }, 1 => Patch { feet8: 8, ..even() }, 2 => Patch { feet4: 8, ..even() }, _ => Patch { mixture: 8, ..even() } };
        let mut levels = vec![];
        for key in KEYS {
            let mut o = Organ::new(SR);
            o.note_on(key, 1.0, &p);
            play(&mut o, &p, 0.1);
            let y = play(&mut o, &p, 0.25);
            let want = expected(&p, &[key]);
            for (n, level) in &want {
                if want.iter().any(|(low, _)| low < n && [12, 19, 24, 28].contains(&(n - low))) { continue }
                let off = db(part(&y, hertz(*n as f64))) - level;
                let usual = *usual.get_or_insert(off);
                levels.push(off - usual);
                assert!((off - usual).abs() < 0.4, "drawbar {bar}, key {key}, generator {n}: {:+.2} dB", off - usual);
            }
        }
        assert!(levels.len() >= 49);
        println!("drawbar {bar}: {} levels, {:+.2} to {:+.2} dB", levels.len(), levels.iter().fold(9.0f64, |m, x| m.min(*x)), levels.iter().fold(-9.0f64, |m, x| m.max(*x)));
    }
}
/// The cards are parts of one kind, so an output is about as loud on all twelve.
#[test]
fn no_card_is_left_behind() {
    for k in 0..7 {
        let first: Vec<f64> = WAVES.iter().map(|w| db(f64::hypot(w[k][0][0] as f64, w[k][0][1] as f64))).collect();
        let (low, high) = first.iter().fold((99.0f64, -99.0f64), |m, x| (m.0.min(*x), m.1.max(*x)));
        println!("output {k}: {low:.1} to {high:.1} dB of a volt");
        assert!(high - low < 3.0);
    }
}
/// Two keys that lead one generator to one drawbar give twice its current there: 2' of the lower and 2 2/3' of the higher.
#[test]
fn two_contacts_are_twice_one() {
    let p = Patch { mixture: 8, ..even() };
    let level = |keys: &[u8]| {
        let mut o = Organ::new(SR);
        for k in keys { o.note_on(*k, 1.0, &p) }
        play(&mut o, &p, 0.2);
        db(part(&play(&mut o, &p, 0.5), hertz(72.0)))
    };
    let want = |keys: &[u8]| expected(&p, keys).into_iter().find(|f| f.0 == 72).unwrap().1;
    let (ours, want) = (level(&[48, 53]) - level(&[48]), want(&[48, 53]) - want(&[48]));
    println!("{ours:+.2} dB, {want:+.2} by the drawbars");
    assert!(want > 4.0 && (ours - want).abs() < 0.3);
}
/// Each octave stands in the sound where the flip-flops put it against the one below: the first harmonics of two neighbours, against their cards.
#[test]
fn octaves_are_heard_in_step() {
    for (p, low) in [(Patch { feet16: 8, feet8: 8, ..even() }, 12), (Patch { feet8: 8, feet4: 8, ..even() }, 0)] {
        for key in [48u8, 53, 60, 66, 72, 79, 84, 92, 96] {
            let mut o = Organ::new(SR);
            o.note_on(key, 1.0, &p);
            play(&mut o, &p, 0.2);
            let y = play(&mut o, &p, 0.5);
            let n = key as usize - low;
            let angle = |[a, b]: [f64; 2]| f64::atan2(b, a) / TAU;
            let wave = |n: usize, h: usize| WAVES[n % 12][9 - n / 12][h - 1].map(|x| x as f64);
            // the upper one's line also has the lower one's second harmonic
            let hz = hertz(n as f64);
            let (first, both) = (ways(&y, hz), ways(&y, 2.0 * hz));
            let ([a, b], [c, d]) = (wave(n, 2), wave(n + 12, 1));
            let off = (angle(both) - 2.0 * angle(first)) - (angle([a + c, b + d]) - 2.0 * angle(wave(n, 1)));
            let off = 360.0 * (off - off.round());
            println!("generators {n} and {}: {off:+.1} degrees", n + 12);
            assert!(off.abs() < 20.0);
        }
    }
}
/// Cents, lowest and highest, of a tone with few harmonics.
fn bends(y: &[f32], hz: f64) -> (f64, f64) {
    let at: Vec<f64> = (1..y.len()).filter(|i| y[i - 1] < 0.0 && y[*i] >= 0.0).map(|i| i as f64 - y[i] as f64 / (y[i] - y[i - 1]) as f64).collect();
    at.windows(9).map(|w| 1200.0 * (8.0 * SR as f64 / (w[8] - w[0]) / hz).log2()).fold((99.0, -99.0), |m, x| (m.0.min(x), m.1.max(x)))
}
#[test]
fn the_vibrato_is_heard() {
    let p = Patch { feet8: 8, flutes: 8, reeds: 0, ..even() };
    let bent = |p: &Patch, wheel: f32| {
        let mut o = Organ::new(SR);
        o.wheel(wheel);
        o.note_on(69, 1.0, p);
        play(&mut o, p, 1.0);
        bends(&play(&mut o, p, 1.0), 440.0)
    };
    let (off, on, wheel) = (bent(&p, 0.0), bent(&Patch { vibrato: true, ..p }, 0.0), bent(&p, 1.0));
    println!("off {off:.1?} cents, on {on:.1?}, by the wheel {wheel:.1?}");
    assert!(off.0 > -1.0 && off.1 < 1.0);
    for (low, high) in [on, wheel] { assert!((-18.0..-9.0).contains(&low) && (9.0..18.0).contains(&high)) }
}
/// The trimmer is the second amplifier's feedback, so a soft sound gets louder by nearly what it grows.
#[test]
fn the_trimmer_is_heard() {
    let at = |gain: f32| {
        let p = Patch { feet8: 1, gain, ..even() };
        let mut o = Organ::new(SR);
        o.note_on(60, 1.0, &p);
        play(&mut o, &p, 0.5);
        db(part(&play(&mut o, &p, 0.5), hertz(60.0)))
    };
    for (from, to) in [(0.1, 0.2), (0.2, 0.4), (0.4, 0.8)] {
        let (ours, most) = (at(to) - at(from), db((250.0 * to as f64 + 4.7) / (250.0 * from as f64 + 4.7)));
        println!("{from} to {to}: {ours:+.2} dB, {most:+.2} with an amplifier without limits");
        assert!(ours < most + 0.1 && ours > 0.6 * most);
    }
}
/// What the pedal holds sounds on as it was, and stops with it.
#[test]
fn the_sustain_pedal_is_heard() {
    let p = Patch { feet8: 8, ..even() };
    let mut o = Organ::new(SR);
    o.note_on(60, 1.0, &p);
    play(&mut o, &p, 0.3);
    let held = part(&play(&mut o, &p, 0.3), hertz(60.0));
    o.pedal(true, &p);
    o.note_off(60, &p);
    play(&mut o, &p, 0.3);
    let on = part(&play(&mut o, &p, 0.3), hertz(60.0));
    o.pedal(false, &p);
    play(&mut o, &p, 0.3);
    let after = part(&play(&mut o, &p, 0.3), hertz(60.0));
    println!("held {:.1} dB, by the pedal {:.1}, after it {:.1}", db(held), db(on), db(after));
    assert!(db(on / held).abs() < 0.05 && db(after / held) < -60.0);
}
/// It goes to rest without a step, also after what bends it most: the last sample before the silence is below -100 dB of full scale.
#[test]
fn it_goes_to_rest_unheard() {
    for (name, p) in [("as it opens", Patch { mixture: 0, ..patch() }), ("loud", Patch { gain: 0.75, ..patch() }), ("loud, pedal shut", Patch { gain: 0.75, volume: 0.1, ..patch() })] {
        let mut o = Organ::new(SR);
        for k in TEN { o.note_on(k, 1.0, &p) }
        play(&mut o, &p, 2.0);
        o.all_off();
        let (mut after, mut last) = (0.0, 0.0f32);
        while !o.silent() {
            let y = play(&mut o, &p, 32.5 / SR);
            if !o.silent() { last = peak(&y) }
            after += 32.0 / SR;
            assert!(after < 120.0, "{name}: {:.1} dB left", db(last as f64));
        }
        println!("{name}: rests {after:.1} s after the keys, from {:.1} dB", db(last as f64));
        assert!(last < 1.1e-5 && peak(&play(&mut o, &p, 0.1)) == 0.0);
    }
}
