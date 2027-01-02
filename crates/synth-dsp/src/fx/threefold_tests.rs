use super::*;
use crate::bench;
use circuit::*;
use std::time::Instant;

macro_rules! code { ($($test:ident $name:ident;)*) => { $(
    #[test]
    fn $test() {
        bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/threefold_written/", stringify!($name), ".rs"), "threefold_circuit.rs", |rate| $name::board(rate).steps);
    }
)* } }
code! {
    the_code_is_that_of_the_sound sound;
}

/// The constants that say where the boards rest are what the boards do.
#[test]
fn they_rest_where_it_says() {
    fn rest<const I: usize, const O: usize>(parts: Parts<I, O, 0>) -> [f64; O] {
        let mut b: Board<1, 0> = Board::new(parts, None, OPENS, 48e3);
        b.steps.process();
        std::array::from_fn(|o| b.steps.output(o)[0])
    }
    let (a, c) = (rest(circuit::splitter()), rest(circuit::expander(220e3)));
    let is = [Threefold::new(48e3).drive[1][0], a[0], a[1], c[0], c[1], rest(circuit::expander_amplifier())[0]];
    println!("{is:.6?}");
    let says = [circuit::DRIVE_REST_V, circuit::SPLITTER_REST_V[0], circuit::SPLITTER_REST_V[1], circuit::EXPANDER_REST_V[0], circuit::EXPANDER_REST_V[1], circuit::LIFT_REST_V];
    for (is, says) in is.iter().zip(says) { assert!((is - says).abs() < 2e-6, "{is} {says}") }
}

fn db(x: f64) -> f64 { 20.0 * x.log10() }
/// Volts at the sockets for so many dBm in 600 Ohm.
const DBM: f64 = 0.774_597;
/// INPUT and OUTPUT full up, and the rest off.
const OPEN_UP: [f32; 13] = [1.0, 1.0, 0.0, 5.0, 1.0, 3.0, 0.0, 1.0, 1.0, 1.0, 0.9, 1.0, 3.0];
fn with(changes: &[(usize, f32)]) -> [f32; 13] {
    let mut v = OPEN_UP;
    for (i, x) in changes { v[*i] = *x }
    v
}
fn tone(sr: f64, hz: f64, dbm: f64, seconds: f64) -> Vec<f32> {
    let volts = DBM * 2f64.sqrt() * 10f64.powf(dbm / 20.0) / FULL_V;
    (0..(sr * seconds) as usize).map(|i| (volts * (std::f64::consts::TAU * hz * i as f64 / sr).sin()) as f32).collect()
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
/// How many samples of the cell's began again from rest, and how many were given up on.
fn troubles(it: &Threefold) -> [usize; 2] { [it.sound.steps.strayed, it.sound.steps.missed] }
/// Plays one sound in both sides, and gives the left.
fn through(it: &mut Threefold, v: &[f32], x: &[f32]) -> Vec<f32> {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    it.run(v, &mut l, &mut r);
    l
}
fn steady(v: &[f32], hz: f64, dbm: f64, seconds: f64) -> f64 {
    heard(&through(&mut Threefold::new(48e3), v, &tone(48e3, hz, dbm, seconds)), 48e3, hz)
}
const RATIO: usize = 2;
const TIMES: (usize, usize) = (4, 5);
const LIMIT: usize = 6;
const EXPAND: usize = 7;
const MEDIUM: f32 = 1.0;
const SLOW: f32 = 0.0;
const FAST: f32 = 2.0;
/// dBm out for a tone at -40 to 0 dBm, as `scripts/compex_circuit.py curve` has them from ngspice: the whole unit there is one circuit.
#[test]
fn it_turns_down_as_ngspice_says() {
    const IN: [f64; 6] = [-40.0, -28.0, -24.0, -20.0, -12.0, -4.0];
    for (name, v, out) in [
        ("2:1", with(&[(RATIO, 1.0)]), [-2.9, 7.1, 9.0, 10.4, 12.7, 15.0]),
        ("3:1", with(&[(RATIO, 2.0)]), [-2.9, 4.5, 5.3, 6.1, 7.6, 9.4]),
        ("5:1", with(&[(RATIO, 3.0)]), [-2.9, 3.4, 4.0, 4.5, 5.7, 7.4]),
        ("10:1", with(&[(RATIO, 4.0)]), [-2.9, 1.8, 2.0, 2.1, 2.5, 3.2]),
        ("20:1", with(&[(RATIO, 5.0)]), [-2.9, 1.7, 1.8, 1.9, 2.1, 2.6]),
        ("the limiter", with(&[(LIMIT, 1.0)]), [-2.9, 9.1, 13.1, 14.0, 14.3, 14.4]),
    ] {
        let y = many(IN.into_iter(), |dbm| steady(&v, 1000.0, dbm, 0.6));
        println!("{name:>12} {y:5.2?}");
        for (y, out) in y.iter().zip(out) { assert!((y - out).abs() < 0.12, "{name}: {y} for {out}") }
    }
}
/// dB that the expander and the gate take, which start shut. ngspice's: `below`.
#[test]
fn it_shuts_below_as_ngspice_says() {
    const IN: [f64; 6] = [-68.0, -60.0, -52.0, -48.0, -44.0, -36.0];
    for (name, v, less) in [
        ("the expander", with(&[(EXPAND, 0.0), (9, FAST), (10, 0.71)]), [20.4, 19.2, 14.0, 7.0, 0.2, 0.0]),
        ("the gate", with(&[(EXPAND, 2.0), (9, FAST), (10, 0.71)]), [19.7, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ] {
        let y = many(IN.into_iter(), |dbm| dbm + 37.12 - steady(&v, 1000.0, dbm, 1.5));
        println!("{name:>12} {y:5.2?}");
        for (y, less) in y.iter().zip(less) { assert!((y - less).abs() < 0.8, "{name}: {y} for {less}") }
    }
}
/// The needle's place for so many dB less, as shares of the swing. ngspice's: `law`.
#[test]
fn the_meter_is_right() {
    let mut t = Threefold::new(48e3);
    let mut seen = vec![];
    for i in 0..40 {
        t.hold.volts = [0.2 * i as f64; 2];
        let drive = t.mixed(0.0)[0];
        let needle = t.meeting.meter(t.hold.volts[0], t.met[0]);
        let mut b = sound::board(96e3);
        let tone = bench::harmonics::<1>(96e3, 1000.0, 1e-4, 0.1, |x| { for l in 0..2 { b.steps.input(0, l, x); b.steps.input(1, l, drive) } b.steps.process(); b.steps.output(0)[0] });
        seen.push((db(tone[0] / 1e-4), needle));
    }
    let less: Vec<(f64, f64)> = seen.iter().map(|s| (seen[0].0 - s.0, s.1)).collect();
    let at = |db: f64| { let i = less.iter().position(|l| l.0 > db).unwrap(); let (a, b) = (less[i - 1], less[i]); a.1 + (b.1 - a.1) * (db - a.0) / (b.0 - a.0) };
    println!("gain {:.2} dB; rest {:.4}, 20 dB {:.4}", seen[0].0, less[0].1, at(20.0));
    // ngspice's, and what the maker printed on the meter
    for (mark, place, printed) in [(4.0, 0.316, 0.262), (8.0, 0.475, 0.460), (12.0, 0.622, 0.653), (16.0, 0.786, 0.822)] {
        let is = (at(mark) - less[0].1) / (at(20.0) - less[0].1);
        println!("{mark} {is:.3}, in ngspice {place}, printed {printed}");
        assert!((is - place).abs() < 0.006);
    }
    assert!((less[0].1 - METER[0]).abs() < 1e-3 && (at(20.0) - METER[1]).abs() < 0.02);
}
/// A high tone is turned down as far as a low one, in ngspice within 0.07 dB. Here the crests between samples are missed.
#[test]
fn high_tones_are_turned_down_too() {
    for v in [with(&[(RATIO, 1.0)]), with(&[(RATIO, 3.0), (TIMES.0, FAST)]), with(&[(LIMIT, 1.0)])] {
        let y = many([(1000.0, -20.0), (4100.0, -20.0), (9300.0, -20.0), (1000.0, -6.0), (4100.0, -6.0), (9300.0, -6.0)].into_iter(), |(hz, dbm)| steady(&v, hz, dbm, 0.6));
        println!("{y:.2?}");
        for y in y.chunks(3) { assert!((y[1] - y[0]).abs() < 0.1 && (y[2] - y[0]).abs() < 0.4, "{y:?}") }
    }
}
/// dB that the cell takes, for the volts that are wanted at its gate: as in the script.
fn taken(drive: f64) -> f64 {
    let (soft, gate) = (2.0 * 0.02585, drive * 100.0 / (147.0 + 7500.0 / 85.0 / 10.0));
    let over = (2.02 - gate) / soft;
    db(1.0 + 47e3 * 2.0 * 1.25e-3 * soft * over.exp().ln_1p() / (1.0 + (-over).exp()) / (1.0 + 47e3 / 560e3 + 47e3 / 220e3))
}
/// Milliseconds to 63 and to 90 % of the way in dB after a tone of 4 kHz jumped, and where that ends. ngspice's: `times`.
#[test]
fn it_is_as_fast_as_ngspice_says() {
    let all = [
        ("limiter", with(&[(LIMIT, 1.0)]), [-40.0, -10.0], [0.02, 0.04], [0.16, 0.19, 13.1]),
        ("fast", with(&[(RATIO, 3.0), (TIMES.0, FAST)]), [-40.0, -10.0], [0.02, 0.01], [0.15, 0.96, 20.5]),
        ("medium", with(&[(RATIO, 3.0), (TIMES.0, MEDIUM)]), [-40.0, -10.0], [0.02, 0.03], [0.55, 5.96, 21.6]),
        ("slow", with(&[(RATIO, 3.0), (TIMES.0, SLOW)]), [-40.0, -10.0], [0.02, 0.15], [5.57, 12.38, 20.6]),
        ("release .025", with(&[(RATIO, 3.0), (TIMES.0, FAST), (TIMES.1, 0.0)]), [-10.0, -45.0], [0.05, 0.175], [28.1, 53.8, 0.0]),
        ("release .2", with(&[(RATIO, 3.0), (TIMES.0, FAST), (TIMES.1, 3.0)]), [-10.0, -45.0], [0.05, 1.4], [227.6, 428.4, 0.0]),
        ("release Auto", with(&[(RATIO, 3.0), (TIMES.0, FAST), (TIMES.1, 8.0)]), [-10.0, -45.0], [1.5, 3.0], [1001.7, 1980.2, 1.2]),
        ("limiter's release", with(&[(LIMIT, 1.0)]), [-10.0, -45.0], [0.1, 1.0], [27.4, 52.6, 0.0]),
        ("2:1, near -18", with(&[(RATIO, 1.0), (TIMES.0, FAST), (TIMES.1, 0.0)]), [-40.0, -18.0], [0.02, 0.08], [3.96, 22.7, 7.9]),
    ];
    let y = many(all.iter().enumerate().map(|a| a.0), |i| {
        let (_, v, dbm, seconds, _) = &all[i];
        let mut it = Threefold::new(48e3);
        through(&mut it, v, &tone(48e3, 4000.0, dbm[0], seconds[0]));
        let rest = taken(Threefold::new(48e3).drive[1][0]);
        let first = taken(it.drive[1][0]) - rest;
        let y: Vec<f64> = tone(48e3, 4000.0, dbm[1], seconds[1]).iter().map(|x| { through(&mut it, v, &[*x]); taken(it.drive[1][0]) - rest }).collect();
        let at = |share| bench::reached(&y, first, share) as f64 / 48.0;
        // how far it was off in dB when ngspice's had gone that far
        let end = *y.last().unwrap();
        let off = |share, ms: f64| y[(48.0 * ms) as usize] - (first + share * (end - first));
        [at(0.632), at(0.9), end, off(0.632, all[i].4[0]), off(0.9, all[i].4[1])]
    });
    for ((name, .., want), y) in all.iter().zip(y) {
        println!("{name}: {y:.2?}, in ngspice {want:?}");
        // a curve that creeps through 90 % is late by much for next to no dB
        for k in 0..2 { assert!((y[k] - want[k]).abs() < 0.08 + 0.12 * want[k] || y[3 + k].abs() < 0.8, "{name}: {y:?}") }
        assert!((y[2] - want[2]).abs() < 0.8, "{name}: {y:?}");
    }
}
/// What the cell takes is what is missing at the output: the gain of a tone, turn by turn.
#[test]
fn the_sound_goes_with_the_cell() {
    let mut it = Threefold::new(48e3);
    let volts = [-40.0, -10.0].map(|dbm: f64| DBM * 2f64.sqrt() * 10f64.powf(dbm / 20.0) / FULL_V);
    let v = with(&[(RATIO, 3.0)]);
    let [before, after] = bench::jump(48e3, 1000.0, volts, [0.1, 0.15], |x| through(&mut it, &v, &[x as f32])[0] as f64);
    let (less, cell) = (before.last().unwrap() - after.last().unwrap(), taken(it.drive[1][0]) - taken(Threefold::new(48e3).drive[1][0]));
    println!("{less:.2} dB less, the cell takes {cell:.2}; 90 % after {} ms", bench::reached(&after, *before.last().unwrap(), 0.9));
    assert!((less - cell).abs() < 0.5);
}
/// The second and third harmonic of a tone of 1 kHz at the output, in dB below it. ngspice's: `dirt`.
#[test]
fn it_bends_as_ngspice_says() {
    let all = [
        (with(&[]), -27.0, [-68.5, -58.9]), (with(&[]), -20.0, [-60.9, -44.9]), (with(&[(RATIO, 3.0)]), -20.0, [-59.3, -61.7]), (with(&[(LIMIT, 1.0)]), -20.0, [-54.1, -42.2]),
        (with(&[(LIMIT, 1.0)]), -10.0, [-50.8, -44.9]),
    ];
    let y = many(all.into_iter(), |(v, dbm, _)| {
        let mut it = Threefold::new(48e3);
        let h = bench::harmonics::<3>(48e3, 1000.0, DBM * 2f64.sqrt() * 10f64.powf(dbm / 20.0) / FULL_V, 0.6, |x| through(&mut it, &v, &[x as f32])[0] as f64);
        [db(h[1] / h[0]), db(h[2] / h[0])]
    });
    for ((v, dbm, want), y) in all.iter().zip(y) {
        println!("ratio {} limit {} at {dbm}: {y:.1?}, in ngspice {want:?}", v[RATIO], v[LIMIT]);
        assert!((y[1] - want[1]).abs() < 1.5 && (y[0] - want[0]).abs() < 4.0, "{y:?}");
    }
}
/// As it opens, with everything on.
fn busy() -> [f32; 13] {
    let mut v = [0.0; 13];
    for (v, k) in v.iter_mut().zip(INFO.knobs) { *v = k.default }
    v[EXPAND] = 0.0;
    v
}
fn most(x: &[f32]) -> f32 { x.iter().fold(0.0f32, |m, x| m.max(x.abs())) }
/// The same to the last bit, however the host cuts it up.
#[test]
fn blocks_change_nothing() {
    let mut noise = crate::Noise::new(5);
    let x: Vec<f32> = (0..9600).map(|_| 0.5 * noise.next()).collect();
    let play = |n: usize| { let mut it = Threefold::new(48e3); x.chunks(n).flat_map(|x| through(&mut it, &busy(), x)).collect::<Vec<f32>>() };
    let whole = play(9600);
    for n in [1, 32, 441, 1024] { assert!(play(n) == whole, "in blocks of {n}") }
}
#[test]
fn a_microvolt_is_not_heard() {
    let mut noise = crate::Noise::new(6);
    let x: Vec<f32> = (0..24_000).map(|_| 0.2 * noise.next()).collect();
    let near: Vec<f32> = x.iter().enumerate().map(|(i, x)| x + if i == 100 { 1e-7 } else { 0.0 }).collect();
    let (a, b) = (through(&mut Threefold::new(48e3), &busy(), &x), through(&mut Threefold::new(48e3), &busy(), &near));
    let far: Vec<f32> = a.iter().zip(&b).map(|(a, b)| a - b).collect();
    println!("at most {:.1} dB", db(most(&far) as f64));
    assert!(most(&far) < 1e-5);
}
/// Noise far too loud while every knob jumps: each sample is solved, and afterwards it is as it was at the start.
#[test]
fn nothing_throws_it_off() {
    for rate in [44.1e3, 96e3] {
        let mut noise = crate::Noise::new(7);
        let mut it = Threefold::new(rate);
        for k in 0..60 {
            let v: Vec<f32> = INFO.knobs.iter().map(|n| { let x = 0.5 + 0.5 * noise.next(); if n.unit == Unit::Step { (x * n.max).round() } else { x } }).collect();
            let loud = [0.0, 0.1, 1.0, 10.0][k % 4];
            let x: Vec<f32> = (0..1024).map(|i| if k % 7 == 3 { if i / 50 % 2 == 0 { loud } else { -loud } } else { loud * noise.next() }).collect();
            let y = through(&mut it, &v, &x);
            assert!(y.iter().all(|y| y.is_finite() && y.abs() < 2.5), "{}", most(&y));
            // no capacitor beyond where its follower's gate would hold it: the expander's is held, the compressor's doesn't get there
            for l in 0..2 { assert!(it.lift.volts[l] < 24.2 && it.hold.volts[l] < 23.5, "{} {}", it.lift.volts[l], it.hold.volts[l]) }
        }
        println!("{rate}: strayed and missed {:?}", troubles(&it));
        assert!(troubles(&it)[1] == 0);
        through(&mut it, &with(&[(TIMES.1, 0.0)]), &vec![0.0; (4.0 * rate) as usize]);
        let (rest, want) = (it.drive[1], Threefold::new(rate).drive[1]);
        assert!((rest[0] - want[0]).abs() < 1e-3 && (rest[1] - want[1]).abs() < 1e-3, "{rest:?} {want:?}");
    }
}
/// Nothing in, nothing out, whatever the knobs do.
#[test]
fn silence_stays_silent() {
    let mut noise = crate::Noise::new(8);
    let mut it = Threefold::new(48e3);
    let mut loudest = 0.0f32;
    for _ in 0..40 {
        let v: Vec<f32> = INFO.knobs.iter().map(|n| { let x = 0.5 + 0.5 * noise.next(); if n.unit == Unit::Step { (x * n.max).round() } else { x } }).collect();
        loudest = loudest.max(most(&through(&mut it, &v, &[0.0; 2400])));
    }
    println!("at most {:.1} dB", db(loudest as f64));
    assert!(loudest < 1e-3);
}
/// Two units whose couplings are joined turn down alike; else each goes by its own side.
#[test]
fn the_coupling_joins_both_sides() {
    let x = tone(48e3, 1000.0, -12.0, 0.4);
    let play = |link: f32| {
        let mut it = Threefold::new(48e3);
        let (mut l, mut r): (Vec<f32>, Vec<f32>) = (x.clone(), x.iter().map(|x| 0.05 * x).collect());
        it.run(&with(&[(RATIO, 3.0), (12, link)]), &mut l, &mut r);
        [heard(&l, 48e3, 1000.0), heard(&r, 48e3, 1000.0)]
    };
    let (own, joined) = (play(0.0), play(1.0));
    println!("apart {own:.2?}, joined {joined:.2?}");
    assert!((own[1] - (-12.0 - 26.02 + 37.12)).abs() < 0.1 && (joined[0] - own[0]).abs() < 0.3 && (joined[0] - joined[1] - 26.02).abs() < 0.3);
}
#[test]
fn every_rate_sounds_the_same() {
    for (name, v) in [("compressor", with(&[(RATIO, 3.0)])), ("limiter", with(&[(LIMIT, 1.0)])), ("expander", with(&[(EXPAND, 0.0), (10, 0.71)]))] {
        let y = many([32e3, 44.1e3, 48e3, 96e3, 192e3].into_iter(), |sr: f64| heard(&through(&mut Threefold::new(sr as f32), &v, &tone(sr, 1000.0, if name == "expander" { -50.0 } else { -12.0 }, 0.8)), sr, 1000.0));
        println!("{name} {y:.2?}");
        for x in &y { assert!((x - y[2]).abs() < 0.25) }
    }
}
/// What folds back of a tone that clips, and of one that doesn't.
#[test]
fn little_folds_back() {
    for (dbm, most) in [(-20.0, -75.0), (-10.0, -25.0)] {
        let hz = 5390.0;
        let y = through(&mut Threefold::new(48e3), &with(&[]), &tone(48e3, hz, dbm, 0.6));
        let y = &y[y.len() - 4800..];
        let part = |hz: f64| { let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (std::f64::consts::TAU * hz * i as f64 / 48e3).sin_cos(); (a + *y as f64 * s, b + *y as f64 * c) }); a.hypot(b) };
        let whole = part(hz);
        // every 10 Hz but the tone and its harmonics
        let folded = (2..2200).map(|i| 10.0 * i as f64).filter(|f| f % hz != 0.0).map(|f| part(f).powi(2)).sum::<f64>().sqrt();
        println!("{dbm} dBm: {:.1} dB", db(folded / whole));
        assert!(db(folded / whole) < most);
    }
}
/// A step of any knob in a steady tone makes no jump between two samples that the tone itself doesn't.
#[test]
fn the_knobs_do_not_click() {
    let x = tone(48e3, 200.0, -24.0, 0.6);
    for i in 0..13 {
        let v = with(&[(0, 0.6), (RATIO, 1.0)]);
        let mut it = Threefold::new(48e3);
        through(&mut it, &v, &x);
        let mut to = v;
        to[i] = if v[i] > 0.5 * INFO.knobs[i].max { 0.0 } else { INFO.knobs[i].max };
        let y = through(&mut it, &to, &x[..9600]);
        let jump = y.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).fold(0.0f32, f32::max);
        println!("{}: {:.1} dB", INFO.knobs[i].name, db((jump / most(&y)) as f64));
        assert!(jump < 0.03 * most(&y).max(0.01), "{}", INFO.knobs[i].name);
    }
}
/// `cargo test --release -p synth-dsp --lib what_threefold_costs -- --ignored --nocapture`: shares of a core in blocks of 64, and of the slowest block. Silence, a chord that comes
/// again twice a second, drums, and noise above full scale.
#[test]
#[ignore = "prints how long it takes"]
fn what_threefold_costs() {
    let opens: Vec<f32> = INFO.knobs.iter().map(|k| k.default).collect();
    let mut all = busy().to_vec();
    (all[0], all[LIMIT]) = (0.5, 1.0);
    for sr in [48e3f32, 96e3, 192e3] {
        let mut noise = crate::Noise::new(3);
        let mut sound = |f: &mut dyn FnMut(f32, f32) -> f32| (0..sr as usize).map(|i| f(i as f32 / sr, noise.next())).collect::<Vec<f32>>();
        let sounds = [
            ("silence", sound(&mut |_, _| 0.0)),
            ("a chord", sound(&mut |t, _| 0.1 * (-(t % 0.5) * 6.0).exp() * [110.0, 220.3, 277.1, 329.9, 659.0].iter().map(|f| (6.2832 * f * t).sin()).sum::<f32>())),
            ("drums", sound(&mut |t, n| { let at = t % 0.25; if t % 0.5 < 0.25 { 0.6 * (-at * 14.0).exp() * (6.2832 * 60.0 * at).sin() } else { 0.35 * (-at * 22.0).exp() * (n + (1194.0 * at).sin()) } })),
            ("noise", sound(&mut |_, n| 2.0 * n)),
        ];
        for (name, v) in [("as it opens", &opens), ("all three", &all)] {
            for (sound, x) in &sounds {
                // the best of seven of each block, so that other work on the computer counts little
                let mut best = vec![f64::MAX; x.len() / 64];
                for _ in 0..7 {
                    let mut it = Threefold::new(sr);
                    for (b, x) in best.iter_mut().zip(x.chunks_exact(64)) { let t = Instant::now(); std::hint::black_box(through(&mut it, v, x)); *b = b.min(t.elapsed().as_secs_f64()) }
                }
                let share = 100.0 * sr as f64 / 64.0;
                println!("{} kHz, {name}, {sound}: {:.1} %, slowest block {:.1}", sr / 1e3, best.iter().sum::<f64>() / best.len() as f64 * share, best.iter().fold(0.0f64, |m, x| m.max(*x)) * share);
            }
        }
    }
}
/// The curves' constants are their circuits'.
#[test]
fn the_curves_stand_where_it_says() {
    let amplifier = curves::amplifier();
    println!("gain {:.4} of {GAIN}", (amplifier.at(0.05) - amplifier.at(-0.05)) / 0.1 * GAIN);
    for v in [-12.0, -8.0, -4.0, -1.0, 0.0, 1.0, 4.0, 8.0, 12.0] { print!("{:.3} ", amplifier.at(v)) }
    println!();
    // what 220 k leave of a small sound says what it goes into
    let [far, near] = [220e3, 1.0].map(|ohms| { let [t, _] = curves::walk(circuit::expander(ohms), 0, ([-0.02, 0.0, 0.02], 64)); t.at(0.01) - t.at(-0.01) });
    println!("into {:.1} of {:.1} kOhm", 0.22e3 * far / (near - far), Lifters::INTO / 1e3);
    assert!((220e3 * far / (near - far) / Lifters::INTO - 1.0).abs() < 1e-2);
    assert!(((amplifier.at(0.05) - amplifier.at(-0.05)) / 0.1 - 1.0).abs() < 1e-3);
}
/// Solved by hand, the rectifier does what its circuit does at sixteen times the steps: at each ratio, for tones of several levels that follow each other at once.
#[test]
fn the_rectifier_is_its_circuit() {
    let (amperes, volts) = in_series(circuit::IS, circuit::DIODE);
    assert!((amperes / circuit::HALF.0 - 1.0).abs() < 1e-3 && (volts - circuit::HALF.1).abs() < 1e-5);
    for ohms in &super::RATIO[1..] {
        let mut a: Board<2, 1> = Board::new(circuit::rectifier(), None, OPENS, 16.0 * 96e3);
        for l in 0..2 { a.ohms(0, l, *ohms) }
        let mut b = Rectifier::new(96e3);
        let wave = |i: usize| { let t = i as f64 / (16.0 * 96e3); let at = (i - 1) / 16; [0.3, 1.0, 2.0, 0.6][at / 2400] * (std::f64::consts::TAU * if at % 2400 < 1200 { 1000.0 } else { 7300.0 } * t).sin() };
        let (mut off, mut all) = (0.0, 0.0);
        for i in 1..=9600 * 16 {
            let x = wave(i);
            let halves = [[0.5 + x, 0.5 - x], [0.2 + 0.5 * x, 0.2 - 0.5 * x]];
            for l in 0..2 { for k in 0..2 { a.steps.input(k, l, halves[l][k]) } }
            a.steps.process();
            if i % 16 == 0 {
                let (a, b) = (a.steps.output(0), b.process(halves, 1.0 / ohms));
                for l in 0..2 { off += (a[l] - b[l]).powi(2); all += a[l].powi(2) }
            }
        }
        println!("{ohms:.0e}: {:.1} dB, {:.2} rounds, {} missed", 0.5 * db(off / all), b.rounds as f64 / 19200.0, a.steps.missed);
        assert!(0.5 * db(off / all) < -24.0);
    }
}
/// As it opens, a sound of the usual level comes out about as loud as it goes in, with the needle off its rest.
#[test]
fn it_opens_as_loud_as_it_is() {
    let v: Vec<f32> = INFO.knobs.iter().map(|k| k.default).collect();
    for dbfs in [-30.0, -24.0, -18.0, -12.0, -6.0] {
        let dbm = dbfs + db(FULL_V / DBM / 2f64.sqrt());
        let mut it = Threefold::new(48e3);
        let y = heard(&through(&mut it, &v, &tone(48e3, 1000.0, dbm, 1.5)), 48e3, 1000.0) - dbm;
        println!("{dbfs} dB: {y:.1} dB louder, needle {:.2}, {:.1} dB less", it.needle(), taken(it.drive[1][0]) - taken(Threefold::new(48e3).drive[1][0]));
        if dbfs == -18.0 { assert!(y.abs() < 1.0 && it.needle() > 0.1) }
    }
}
/// Nothing on and both knobs full up, a tone that runs out of volts: dB out, its harmonics, and how high and low it goes. ngspice's: `clip`.
#[test]
fn it_runs_out_of_volts_as_ngspice_says() {
    // far into clipping the real one's capacitors move, which makes the two sides uneven: its second harmonic isn't held to
    for (dbm, out, third) in [(-20.0, 16.97, -44.9), (-17.0, 19.72, -33.0), (-14.0, 20.71, -16.9), (-10.0, 21.21, -11.9), (0.0, 21.39, -10.2)] {
        let x = tone(96e3, 1000.0, dbm, 0.6);
        let y = through(&mut Threefold::new(96e3), &with(&[]), &x);
        let y = &y[y.len() - 9600..];
        let h: Vec<f64> = [1000.0, 2000.0, 3000.0].iter().map(|hz| heard(y, 96e3, *hz)).collect();
        println!("{dbm}: {:.2} and {:.2} V, {:.2} dBm, harmonics {:.1} and {:.1}", y.iter().fold(0.0f32, |m, y| m.max(*y)) as f64 * FULL_V, y.iter().fold(0.0f32, |m, y| m.min(*y)) as f64 * FULL_V, h[0], h[1] - h[0], h[2] - h[0]);
        assert!((h[0] - out).abs() < 0.1 && (h[2] - h[0] - third).abs() < 1.0, "{dbm}: {h:?}");
    }
}
/// THRESHOLD counts down from the limiter's level: dBm out at 20:1 for -16 dBm. ngspice's: `threshold`.
#[test]
fn the_threshold_counts_down_from_the_limiter() {
    let limiter = steady(&with(&[(LIMIT, 1.0)]), 1000.0, -16.0, 1.5);
    let y = many(0..11, |i| steady(&with(&[(RATIO, 5.0), (3, i as f32)]), 1000.0, -16.0, 1.5));
    println!("{y:.1?}, the limiter {limiter:.1}");
    assert!((y[0] - limiter).abs() < 1.0);
    assert!(y.windows(2).all(|y| y[1] < y[0] - 1.0));
}
/// Milliseconds to 63 and to 90 % of the way for the expander, as it opens at each ATTACK and as it shuts after a loud sound. ngspice's: `doors`.
#[test]
fn the_expander_is_as_fast_as_ngspice_says() {
    let all = [("fast", FAST, [-65.0, -30.0], 0.03, [0.10, 0.12]), ("medium", MEDIUM, [-65.0, -30.0], 0.05, [0.34, 0.64]), ("slow", SLOW, [-65.0, -30.0], 0.15, [4.34, 6.76]), ("shuts", FAST, [-30.0, -65.0], 0.45, [108.0, 170.5])];
    let y = many(0..4, |i| {
        let (_, attack, dbm, seconds, _) = all[i];
        let mut it = Threefold::new(48e3);
        let v = with(&[(EXPAND, 0.0), (9, attack), (10, 0.35)]);
        through(&mut it, &v, &tone(48e3, 1000.0, dbm[0], 0.25));
        let (first, held) = (taken(it.drive[1][0]), it.lift.volts[0]);
        let y: Vec<f64> = tone(48e3, 1000.0, dbm[1], seconds).iter().map(|x| { through(&mut it, &v, &[*x]); taken(it.drive[1][0]) }).collect();
        ([0.632, 0.9].map(|share| bench::reached(&y, first, share) as f64 / 48.0), first, *y.last().unwrap(), held)
    });
    for ((name, .., want), y) in all.iter().zip(&y) {
        println!("{name}: {y:.2?}, in ngspice {want:?}");
        for (y, want) in y.0.iter().zip(want) { assert!((y - want).abs() < 0.06 + 0.05 * want, "{name}: {y} for {want}") }
    }
    // the follower's gate holds its capacitor there, in ngspice at 24.0 to 24.1 V
    assert!((y[3].3 - 24.05).abs() < 0.1, "{}", y[3].3);
}
/// Each side chain lights its own lamp, and the limiter's only from about 7 dB on.
#[test]
fn each_lamp_is_its_own() {
    let lit = |v: &[f32], dbm: f64| { let mut it = Threefold::new(48e3); through(&mut it, v, &tone(48e3, 1000.0, dbm, 1.0)); it.lamps };
    let limiter = [-24.0, -20.0, -13.0].map(|dbm| lit(&with(&[(LIMIT, 1.0)]), dbm));
    let expander = [-36.0, -52.0].map(|dbm| lit(&with(&[(EXPAND, 0.0), (9, FAST)]), dbm));
    println!("{limiter:.2?} {expander:.2?}");
    assert!(limiter[0] == [0.0; 2] && limiter[1][0] < 0.05 && limiter[2][0] > 0.95 && limiter[2][1] == 0.0);
    assert!(expander[0][1] < 0.05 && expander[1][1] > 0.95 && expander[1][0] == 0.0);
}
/// With the expanders joined the loud side holds the soft one open; else each goes by its own.
#[test]
fn the_coupling_joins_the_expanders() {
    let (loud, soft) = (tone(48e3, 1000.0, -30.0, 0.5), tone(48e3, 1000.0, -65.0, 0.5));
    let less = [0.0, 1.0, 2.0, 3.0].map(|link| {
        let mut it = Threefold::new(48e3);
        let (mut l, mut r) = (loud.clone(), soft.clone());
        it.run(&with(&[(EXPAND, 0.0), (9, FAST), (12, link)]), &mut l, &mut r);
        -65.0 + 37.12 - heard(&r, 48e3, 1000.0)
    });
    println!("{less:.1?}");
    assert!(less[0] > 15.0 && less[1] > 15.0 && less[2].abs() < 0.3 && less[3].abs() < 0.3);
}
