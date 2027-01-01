use super::*;
use crate::bench;

fn db(x: f64) -> f64 { 20.0 * x.log10() }
/// Volts at the sockets for so many dBm in 600 Ohm.
const DBM: f64 = 0.774_597;
fn peak(dbm: f64) -> f64 { DBM * 2f64.sqrt() * 10f64.powf(dbm / 20.0) / FULL_V }
/// INPUT, OUTPUT, ATTACK and RELEASE all the way up.
const OPEN_UP: [f32; 7] = [1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1.0];
fn with(changes: &[(usize, f32)]) -> [f32; 7] {
    let mut v = OPEN_UP;
    for (i, x) in changes { v[*i] = *x }
    v
}
const ATTACK: usize = 2;
const RELEASE: usize = 3;
const RATIO: usize = 4;
fn tone(sr: f64, hz: f64, dbm: f64, seconds: f64) -> Vec<f32> {
    (0..(sr * seconds) as usize).map(|i| (peak(dbm) * (std::f64::consts::TAU * hz * i as f64 / sr).sin()) as f32).collect()
}
/// dBm of a tone in its last tenth of a second.
fn heard(y: &[f32], sr: f64, hz: f64) -> f64 {
    let y = &y[y.len() - (sr / 10.0) as usize..];
    let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (std::f64::consts::TAU * hz * i as f64 / sr).sin_cos(); (a + *y as f64 * s, b + *y as f64 * c) });
    db(a.hypot(b) * 2.0 / y.len() as f64 * FULL_V / DBM / 2f64.sqrt())
}
/// Each of them on a thread of its own, two at a time.
fn many<A: Send + Copy, B: Send>(of: impl Iterator<Item = A>, f: impl Fn(A) -> B + Sync) -> Vec<B> {
    let of: Vec<A> = of.collect();
    of.chunks(2).flat_map(|c| std::thread::scope(|s| { let run: Vec<_> = c.iter().map(|a| { let (a, f) = (*a, &f); s.spawn(move || f(a)) }).collect(); run.into_iter().map(|r| r.join().unwrap()).collect::<Vec<_>>() })).collect()
}
/// What the side chain of a new one holds, with the knobs there.
fn stands(rate: f32, v: &[f32]) -> [f64; 2] {
    let mut it = Shunt::new(rate);
    through(&mut it, v, &[0.0]);
    it.side.volts
}
/// Plays one sound in both sides, and gives the left.
fn through(it: &mut Shunt, v: &[f32], x: &[f32]) -> Vec<f32> {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    it.run(v, &mut l, &mut r);
    l
}
fn steady(v: &[f32], hz: f64, dbm: f64, seconds: f64) -> f64 { heard(&through(&mut Shunt::new(48e3), v, &tone(48e3, hz, dbm, seconds)), 48e3, hz) }

/// dBm out for a tone at so many dBm, settled, at each ratio. ngspice's, where the whole unit is one circuit: `scripts/fet_limiter_circuit.py static`.
#[test]
fn it_turns_down_as_ngspice_says() {
    const IN: [f64; 6] = [-40.0, -30.0, -25.0, -20.0, -15.0, -10.0];
    for (ratio, out) in [[4.96, 14.94, 18.84, 20.55, 21.86, 23.28], [4.96, 14.96, 19.96, 22.53, 23.22, 23.98], [4.96, 14.96, 19.96, 23.48, 23.96, 24.44], [4.97, 14.96, 19.96, 24.94, 25.47, 25.68], [6.0, 16.01, 21.01, 22.62, 22.94, 23.37]].into_iter().enumerate() {
        let y = many(IN.into_iter(), |dbm| steady(&with(&[(RATIO, ratio as f32)]), 1000.0, dbm, 4.0));
        println!("{ratio} {y:5.2?}");
        for (y, out) in y.iter().zip(out) { assert!((y - out).abs() < 0.1, "{ratio}: {y} for {out}") }
    }
}
/// Milliseconds to 63 and to 90 % of the way for what the side chain holds, after a tone of 4 kHz jumped. ngspice's: `times`.
#[test]
fn it_is_as_fast_as_ngspice_says() {
    let all = [
        ("4:1, fastest", with(&[]), [-50.0, -15.0], [0.02, 0.03], [0.073, 0.562, -1.546]), ("4:1, ATTACK in the middle", with(&[(ATTACK, 0.5 * (1.0 + OFF))]), [-50.0, -15.0], [0.02, 0.05], [1.427, 4.188, -1.560]), ("4:1, slowest", with(&[(ATTACK, OFF)]), [-50.0, -15.0], [0.02, 0.05], [2.427, 6.708, -1.569]),
        ("20:1, fastest", with(&[(RATIO, 3.0)]), [-50.0, -15.0], [0.02, 0.03], [0.052, 0.062, -1.642]), ("all, fastest", with(&[(RATIO, 4.0)]), [-50.0, -15.0], [0.02, 0.2], [0.062, 0.094, -0.703]),
        ("release, fastest", with(&[]), [-15.0, -60.0], [0.1, 0.5], [53.458, 123.698, -1.823]), ("release after 20 ms", with(&[]), [-15.0, -60.0], [0.02, 0.5], [53.302, 123.104, -1.824]), ("release, in the middle", with(&[(RELEASE, 0.5)]), [-15.0, -60.0], [0.1, 2.0], [377.042, 963.729, -1.812]),
        ("release of all", with(&[(RATIO, 4.0)]), [-15.0, -60.0], [0.2, 0.5], [53.594, 124.312, -3.254]),
    ];
    for (name, v, dbm, seconds, want) in all {
        let mut it = Shunt::new(96e3);
        through(&mut it, &v, &tone(96e3, 4000.0, dbm[0], seconds[0]));
        let first = it.side.volts[0];
        let y: Vec<f64> = tone(96e3, 4000.0, dbm[1], seconds[1]).iter().map(|x| { through(&mut it, &v, &[*x]); it.side.volts[0] }).collect();
        let [a, b] = [0.632, 0.9].map(|share| bench::reached(&y, first, share) as f64 / 96.0);
        let end = *y.last().unwrap();
        println!("{name}: {a:.3}, {b:.3} ms, {first:.3} to {end:.3} V; in ngspice {want:.3?}");
        // a step is 0.01 ms; and with all buttons in it comes up in steps, one for each half of a turn
        for (is, want) in [a, b].into_iter().zip(want) { assert!((is - want).abs() < 0.07 + 0.03 * want, "{name}: {is} for {want}") }
        assert!((end - want[2]).abs() < 0.01, "{name}: {end}");
    }
}
/// The harmonics of a tone at the output, in dB below it. ngspice's: `dirt`.
#[test]
fn it_bends_as_ngspice_says() {
    let off = with(&[(ATTACK, 0.0)]);
    // OUTPUT is 6 dB down for what is limited: full up, the real line amplifier's capacitors begin to move
    let down = |ratio: f32| with(&[(1, 0.875), (RATIO, ratio)]);
    let all = [
        ("nothing limited, 15 dB more", -30.0, 1000.0, off, [14.97, -79.1, -83.4, -109.6, -109.3]), ("4:1", -15.0, 1000.0, down(0.0), [14.98, -62.4, -63.6, -80.9, -71.2]), ("4:1", -15.0, 50.0, down(0.0), [15.07, -47.1, -37.4, -56.6, -46.5]),
        ("20:1", -15.0, 1000.0, down(3.0), [18.61, -58.9, -63.3, -67.8, -69.7]), ("20:1", -15.0, 50.0, down(3.0), [18.81, -37.3, -38.8, -45.7, -45.5]), ("all", -15.0, 1000.0, down(4.0), [16.08, -50.0, -41.6, -58.1, -48.1]),
        ("all", -15.0, 50.0, down(4.0), [16.93, -38.0, -18.4, -43.2, -29.5]),
    ];
    let y = many(all.into_iter(), |(_, dbm, hz, v, _)| {
        let mut it = Shunt::new(96e3);
        let h = bench::harmonics::<5>(96e3, hz, peak(dbm), 4.0, |x| through(&mut it, &v, &[x as f32])[0] as f64);
        [db(h[0] * FULL_V / DBM / 2f64.sqrt()), db(h[1] / h[0]), db(h[2] / h[0]), db(h[3] / h[0]), db(h[4] / h[0])]
    });
    for ((name, dbm, hz, _, want), y) in all.iter().zip(y) {
        println!("{name} at {dbm}, {hz} Hz: {y:.1?}, in ngspice {want:.1?}");
        assert!((y[0] - want[0]).abs() < 0.1, "{name}: {y:?}");
        for (y, want) in y.iter().zip(want).skip(1).filter(|w| *w.1 > -66.0) { assert!((y - want).abs() < if *want > -50.0 { 1.5 } else { 3.0 }, "{name}: {y} for {want}") }
    }
}
/// Nothing limited, a tone that runs out of volts. ngspice's: `clip`.
#[test]
fn it_runs_out_of_volts_as_ngspice_says() {
    // far into clipping the real one's capacitors move and make its two sides uneven, which this hasn't got: there it is as much as 4 dB softer
    for (dbm, out) in [(-26.0, 18.97), (-23.0, 21.97), (-20.0, 24.96), (-17.0, 27.01), (-10.0, 28.81)] {
        let y = through(&mut Shunt::new(96e3), &with(&[(ATTACK, 0.0)]), &tone(96e3, 1000.0, dbm, 2.0));
        let y = &y[y.len() - 9600..];
        let h = [1000.0, 2000.0, 3000.0].map(|hz| heard(y, 96e3, hz));
        println!("{dbm}: {:.2} dBm, {:.1} and {:.1} dB, {:.2} and {:.2} V", h[0], h[1] - h[0], h[2] - h[0], y.iter().fold(0.0f32, |m, y| m.max(*y)) as f64 * FULL_V, y.iter().fold(0.0f32, |m, y| m.min(*y)) as f64 * FULL_V);
        assert!((h[0] - out).abs() < if dbm < -18.0 { 0.1 } else if dbm < -15.0 { 1.5 } else { 4.5 });
    }
}
#[test]
fn the_code_is_that_of_the_cell() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/shunt_written/cell.rs"), "shunt_circuit.rs", |rate| Cell::new(rate, Side::new(96e3).volts[0]).steps);
}

/// What the cell takes of a small sound while the side chain holds so much, and where the needle is. ngspice's: `trims`, where 147.4 uA are 0 VU.
#[test]
fn the_meter_is_right() {
    let mut it = Shunt::new(48e3);
    through(&mut it, &with(&[]), &[0.0]);
    let less = |held: f64| {
        let mut c = Cell::new(96e3, it.side.volts[0]);
        c.rest(held);
        let h = bench::harmonics::<1>(96e3, 1000.0, 1e-4, 0.2, |x| c.process([x; 2], [held; 2])[0]);
        db(h[0] / 1e-4)
    };
    let rest = less(it.side.volts[0]);
    println!("{rest:.2} dB before OUTPUT, and {:.2} behind it", rest + db((it.line.at(0.01) - it.line.at(-0.01)) / 0.02));
    for (held, taken, microamperes) in [(-1.7, 6.0, 89.4), (-1.604, 10.0, 48.2), (-1.5, 12.9, 13.9), (-1.3, 16.6, 0.6), (-1.0, 20.2, 0.6), (-0.5, 24.1, 0.7), (0.0, 26.8, 0.7)] {
        let (is, needle) = (rest - less(held), it.meter.at(held));
        println!("{held} V: {is:.2} dB, in ngspice {taken}; the needle at {needle:.3}, in ngspice {:.3}", microamperes / 147.4);
        assert!((is - taken).abs() < 0.3 && (needle - microamperes / 147.4).abs() < 0.01);
    }
    assert!((it.meter.at(it.side.volts[0]) - 1.0).abs() < 0.03);
}
/// What turns the sound down: how it goes in time is the side chain's, and no tone is too high for it.
#[test]
fn high_tones_are_turned_down_too() {
    for ratio in [0.0, 3.0, 4.0] {
        let y = many([1000.0, 4100.0, 9300.0, 15100.0].into_iter(), |hz| steady(&with(&[(RATIO, ratio)]), hz, -15.0, 2.0));
        println!("{ratio}: {y:.2?}");
        for x in &y { assert!((x - y[0]).abs() < 1.0) }
    }
}
fn jumping(noise: &mut crate::Noise) -> Vec<f32> { INFO.knobs.iter().map(|n| { let x = 0.5 + 0.5 * noise.next(); if n.unit == Unit::Step { (x * n.max).round() } else { x } }).collect() }
fn most(x: &[f32]) -> f32 { x.iter().fold(0.0f32, |m, x| m.max(x.abs())) }
fn opens() -> Vec<f32> { INFO.knobs.iter().map(|k| k.default).collect() }
/// The same to the last bit, however the host cuts it up.
#[test]
fn blocks_change_nothing() {
    let mut noise = crate::Noise::new(5);
    let x: Vec<f32> = (0..9600).map(|_| 0.5 * noise.next()).collect();
    let play = |n: usize| { let mut it = Shunt::new(48e3); x.chunks(n).flat_map(|x| through(&mut it, &opens(), x)).collect::<Vec<f32>>() };
    let whole = play(9600);
    for n in [1, 32, 441, 1024] { assert!(play(n) == whole, "in blocks of {n}") }
}
/// Nor is it heard with all buttons in, where the loop is at its tightest: so nothing in it howls.
#[test]
fn a_microvolt_is_not_heard() {
    for ratio in 0..5 {
        let v = with(&[(1, 0.625), (RATIO, ratio as f32)]);
        let mut noise = crate::Noise::new(6);
        let x: Vec<f32> = (0..24_000).map(|_| 0.2 * noise.next()).collect();
        let near: Vec<f32> = x.iter().enumerate().map(|(i, x)| x + if i == 100 { 1e-7 } else { 0.0 }).collect();
        let (a, b) = (through(&mut Shunt::new(48e3), &v, &x), through(&mut Shunt::new(48e3), &v, &near));
        let far: Vec<f32> = a.iter().zip(&b).map(|(a, b)| a - b).collect();
        println!("{ratio}: at most {:.1} dB, at the end {:.1}", db(most(&far) as f64), db(most(&far[20_000..]) as f64));
        assert!(most(&far) < 1e-4);
    }
}
/// Noise far too loud while every knob jumps: each sample is solved, and afterwards it is as it was at the start.
#[test]
fn nothing_throws_it_off() {
    let seeds = std::env::var("SEEDS").map_or(1, |n| n.parse().unwrap());
    let missed = many([44.1e3f32, 48e3, 96e3, 192e3].into_iter().flat_map(|rate| (0..seeds).map(move |seed| (rate, seed))), |(rate, seed)| {
        let mut noise = crate::Noise::new(7 + 2 * seed);
        let mut it = Shunt::new(rate);
        for k in 0..60 {
            let v = jumping(&mut noise);
            let loud = [0.0, 0.1, 1.0, 10.0][k % 4];
            let x: Vec<f32> = (0..1024).map(|i| if k % 7 == 3 { if i / 50 % 2 == 0 { loud } else { -loud } } else { loud * noise.next() }).collect();
            let y = through(&mut it, &v, &x);
            assert!(y.iter().all(|y| y.is_finite() && y.abs() < 4.0), "{}", most(&y));
            for held in it.side.volts { assert!((-9.0..18.0).contains(&held), "{held}") }
        }
        println!("{rate}, {seed}: strayed {}, missed {}", it.cell.steps.strayed, it.cell.steps.missed);
        through(&mut it, &with(&[]), &vec![0.0; (8.0 * rate) as usize]);
        let (rest, want) = (it.side.volts, stands(rate, &with(&[])));
        assert!((rest[0] - want[0]).abs() < 3e-3 && (rest[1] - want[1]).abs() < 3e-3, "{rest:?} {want:?}");
        let y = heard(&through(&mut it, &with(&[]), &tone(rate as f64, 1000.0, -40.0, 0.3)), rate as f64, 1000.0);
        assert!((y - 4.98).abs() < 0.1, "{y}");
        it.cell.steps.missed
    });
    assert!(missed.iter().all(|m| *m == 0), "{missed:?}");
}
/// Nothing in, nothing out, whatever the knobs do but for the ratio: its buttons move the bias, and that is heard as a thump, as it was.
#[test]
fn silence_stays_silent() {
    for buttons in [false, true] {
        let mut noise = crate::Noise::new(8);
        let mut it = Shunt::new(48e3);
        let mut loudest = 0.0f32;
        // until something has come in it isn't worked out at all
        through(&mut it, &opens(), &[1e-9]);
        for _ in 0..40 {
            let mut v = jumping(&mut noise);
            if !buttons { v[RATIO] = 2.0 }
            loudest = loudest.max(most(&through(&mut it, &v, &[0.0; 2400])));
        }
        println!("buttons {buttons}: at most {:.1} dB", db(loudest as f64));
        assert!(loudest < if buttons { 0.1 } else { 1e-3 });
    }
}
/// Two units that are joined turn down alike; else each goes by its own side.
#[test]
fn the_link_joins_both_sides() {
    let x = tone(48e3, 1000.0, -18.0, 2.0);
    let play = |link: f32| {
        let mut it = Shunt::new(48e3);
        let (mut l, mut r): (Vec<f32>, Vec<f32>) = (x.clone(), x.iter().map(|x| 0.05 * x).collect());
        it.run(&with(&[(6, link)]), &mut l, &mut r);
        [heard(&l, 48e3, 1000.0), heard(&r, 48e3, 1000.0)]
    };
    let (own, joined) = (play(0.0), play(1.0));
    println!("apart {own:.2?}, joined {joined:.2?}");
    assert!((own[1] - (4.98 + 22.0 - 26.02)).abs() < 0.1 && (joined[0] - own[0]).abs() < 0.6 && (joined[0] - joined[1] - 26.02).abs() < 0.3);
}
#[test]
fn every_rate_sounds_the_same() {
    for ratio in [0.0, 3.0, 4.0] {
        let y = many([8e3, 32e3, 44.1e3, 48e3, 96e3, 192e3, 384e3].into_iter(), |sr: f64| heard(&through(&mut Shunt::new(sr as f32), &with(&[(RATIO, ratio)]), &tone(sr, 1000.0, -18.0, 1.5)), sr, 1000.0));
        println!("{ratio} {y:.2?}");
        for x in &y { assert!((x - y[3]).abs() < 0.25) }
    }
}
/// What folds back of a tone that is limited and of one that clips.
#[test]
fn little_folds_back() {
    for (name, v, dbm, most) in [("limited", with(&[]), -15.0, -60.0), ("all buttons", with(&[(RATIO, 4.0)]), -15.0, -50.0), ("clips", with(&[(ATTACK, 0.0)]), -17.0, -25.0)] {
        let hz = 5390.0;
        let y = through(&mut Shunt::new(48e3), &v, &tone(48e3, hz, dbm, 2.0));
        let y = &y[y.len() - 4800..];
        let part = |hz: f64| { let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (std::f64::consts::TAU * hz * i as f64 / 48e3).sin_cos(); (a + *y as f64 * s, b + *y as f64 * c) }); a.hypot(b) };
        let whole = part(hz);
        // every 10 Hz but the tone and its harmonics
        let folded = (2..2200).map(|i| 10.0 * i as f64).filter(|f| f % hz != 0.0).map(|f| part(f).powi(2)).sum::<f64>().sqrt();
        println!("{name}: {:.1} dB", db(folded / whole));
        assert!(db(folded / whole) < most);
    }
}
/// A step of any knob in a steady tone makes no jump between two samples that the tone itself doesn't.
#[test]
fn the_knobs_do_not_click() {
    let x = tone(48e3, 200.0, -24.0, 0.6);
    for i in 0..INFO.knobs.len() {
        let v = with(&[(0, 0.9), (1, 0.6)]);
        let mut it = Shunt::new(48e3);
        through(&mut it, &v, &x);
        let mut to = v;
        to[i] = if v[i] > 0.5 * INFO.knobs[i].max { 0.0 } else { INFO.knobs[i].max };
        let y = through(&mut it, &to, &x[..9600]);
        let jump = y.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).fold(0.0f32, f32::max);
        println!("{}: {:.1} dB", INFO.knobs[i].name, db((jump / most(&y)) as f64));
        assert!(jump < 0.03 * most(&y).max(0.01), "{}", INFO.knobs[i].name);
    }
}
/// As it opens, a sound of the usual level comes out about as loud as it goes in, with the needle off its rest.
#[test]
fn it_opens_as_loud_as_it_is() {
    for dbfs in [-30.0, -24.0, -18.0, -12.0, -6.0, 0.0] {
        let dbm = dbfs + db(FULL_V / DBM / 2f64.sqrt());
        let mut it = Shunt::new(48e3);
        let y = heard(&through(&mut it, &opens(), &tone(48e3, 1000.0, dbm, 3.0)), 48e3, 1000.0) - dbm;
        println!("{dbfs} dB: {y:.1} dB louder, needle {:.2}", it.needle());
        if dbfs == -18.0 { assert!(y.abs() < 1.5 && it.needle() < 0.9) }
    }
}
/// A new one, and one that is woken, stands where it comes to rest by itself: with ATTACK and RELEASE as they are, and with the buttons that are in by then.
#[test]
fn it_stands_where_it_comes_to_rest() {
    let after = tone(48e3, 1000.0, -5.0, 0.1);
    for (ratio, attack, release) in [(0, 0.5, 0.0), (0, 0.5, 0.75), (0, 1.0, 1.0), (2, 0.0, 0.3), (4, 0.5, 0.0)] {
        let v = with(&[(0, 0.5), (1, 0.68), (RATIO, ratio as f32), (ATTACK, attack), (RELEASE, release)]);
        let mut new = Shunt::new(48e3);
        through(&mut new, &v, &[0.0]);
        let mut it = Shunt::new(48e3);
        // other buttons first, and a sound; then these, and forty seconds of silence
        through(&mut it, &with(&[(RATIO, 1.0)]), &after);
        through(&mut it, &v, &vec![0.0; 40 * 48_000]);
        let (is, stands) = (it.side.volts[0], new.side.volts[0]);
        let (a, b) = (through(&mut it, &v, &after), through(&mut new, &v, &after));
        let apart = a.iter().zip(&b).fold(0.0f32, |m, (a, b)| m.max((a - b).abs())) / most(&b);
        println!("{ratio}, ATTACK {attack}, RELEASE {release}: {is:.5} V, a new one {stands:.5}; what it plays is {:.1} dB apart", db(apart as f64));
        assert!((is - stands).abs() < 2e-4 && apart < 1e-3);
    }
}
/// Through a slot, the same to the last bit however the host cuts it up: with a pause in it that is long enough to rest, buttons that are pressed in the pause, and two within the few
/// milliseconds that one takes. And after the pause as a new one.
#[test]
fn a_pause_and_buttons_change_nothing() {
    let sr = 48e3f32;
    let at = |s: f32| (s * sr) as usize;
    let sound = tone(sr as f64, 1000.0, 4.0, 0.5);
    let back = at(12.8) + 13;
    let mut x = vec![0.0; back + sound.len()];
    x[5..5 + sound.len()].copy_from_slice(&sound);
    x[back..].copy_from_slice(&sound);
    let presses = [(at(0.2) + 7, 4.0), (at(0.2) + 57, 1.0), (at(0.2) + 124, 0.0), (at(11.9) + 3, 3.0)];
    let play = |block: usize| {
        let mut slot = Slot::new(&INFO, sr);
        let (mut v, mut l, mut r) = (opens(), x.clone(), x.clone());
        let mut from = 0;
        for (to, ratio) in presses.into_iter().chain([(x.len(), 0.0)]) {
            while from < to { let end = to.min(from + block); slot.process(true, &v, &mut l[from..end], &mut r[from..end]); from = end }
            v[RATIO] = ratio;
        }
        l
    };
    let blocks = [x.len(), 1, 7, 33, 64, 441];
    let y = many(blocks.into_iter(), play);
    for (n, other) in blocks.iter().zip(&y).skip(1) {
        // where it goes to rest hangs on the blocks by a few samples, and by then there is less than a slot calls a sound
        let pause = at(11.0)..back;
        let first = other.iter().zip(&y[0]).enumerate().position(|(i, (a, b))| a.to_bits() != b.to_bits() && !(pause.contains(&i) && a.abs().max(b.abs()) < 1e-6));
        assert!(first.is_none(), "in blocks of {n}: other bits from {:.4} s", first.unwrap() as f32 / sr);
    }
    let mut v = opens();
    v[RATIO] = 3.0;
    let new = through(&mut Shunt::new(sr), &v, &sound);
    let apart = new.iter().zip(&y[0][back..]).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    println!("after the pause {:.1} dB, a new one {:.1}; {:.1} dB apart", db(most(&y[0][back..]) as f64), db(most(&new) as f64), db(apart as f64));
    assert!(apart < 1e-5);
}
/// Opened again it is a copy, and plays what one plays that was made by itself.
#[test]
fn copies_are_fresh() {
    let x = tone(48e3, 1000.0, -12.0, 0.1);
    bench::copies_are_fresh(&[44.1e3, 48e3], |sr| Box::new(Shunt::new(sr)) as Box<dyn Effect>, INFO.make, |it| { let (mut l, mut r) = (x.clone(), x.clone()); it.run(&opens(), &mut l, &mut r); l });
}
/// INPUT and OUTPUT do what is printed beside them.
#[test]
fn the_marks_are_right() {
    for (i, mark) in [48.0, 36.0, 30.0, 24.0, 18.0, 12.0, 6.0, 0.0].into_iter().enumerate() { assert!((db(attenuator((i + 1) as f32 / 8.0)) + mark).abs() < 1e-4) }
    assert!(attenuator(0.0) == 0.0);
    for i in 0..1000 { assert!(attenuator(i as f32 / 1000.0) < attenuator((i + 1) as f32 / 1000.0)) }
}
/// `cargo test --release -p synth-dsp --lib what_shunt_costs -- --ignored --nocapture`: shares of a core in blocks of 64, and of the slowest block.
#[test]
#[ignore = "prints how long it takes"]
fn what_shunt_costs() {
    for sr in [48e3f32, 96e3] {
        let mut noise = crate::Noise::new(3);
        let mut sound = |f: &mut dyn FnMut(f32, f32) -> f32| (0..sr as usize).map(|i| f(i as f32 / sr, noise.next())).collect::<Vec<f32>>();
        let sounds = [
            ("silence", sound(&mut |_, _| 0.0)),
            ("a chord", sound(&mut |t, _| 0.1 * (-(t % 0.5) * 6.0).exp() * [110.0, 220.3, 277.1, 329.9, 659.0].iter().map(|f| (6.2832 * f * t).sin()).sum::<f32>())),
            ("drums", sound(&mut |t, n| { let at = t % 0.25; if t % 0.5 < 0.25 { 0.6 * (-at * 14.0).exp() * (6.2832 * 60.0 * at).sin() } else { 0.35 * (-at * 22.0).exp() * (n + (1194.0 * at).sin()) } })),
            ("noise", sound(&mut |_, n| 2.0 * n)),
        ];
        let mut all = opens();
        (all[0], all[RATIO]) = (0.9, 4.0);
        for (name, v) in [("as it opens", &opens()), ("all buttons, loud", &all)] {
            for (sound, x) in &sounds {
                // the best of seven of each block, so that other work on the computer counts little
                let mut best = vec![f64::MAX; x.len() / 64];
                for _ in 0..7 {
                    let mut it = Shunt::new(sr);
                    for (b, x) in best.iter_mut().zip(x.chunks_exact(64)) { let t = std::time::Instant::now(); std::hint::black_box(through(&mut it, v, x)); *b = b.min(t.elapsed().as_secs_f64()) }
                }
                let share = 100.0 * sr as f64 / 64.0;
                println!("{} kHz, {name}, {sound}: {:.1} %, slowest block {:.1}", sr / 1e3, best.iter().sum::<f64>() / best.len() as f64 * share, best.iter().fold(0.0f64, |m, x| m.max(*x)) * share);
            }
        }
    }
}
