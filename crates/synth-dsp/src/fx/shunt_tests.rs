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
        for (is, want) in [a, b].into_iter().zip(want) { assert!((is - want).abs() < if name.starts_with("all") { 0.07 } else { 0.02 } + 0.03 * want, "{name}: {is} for {want}") }
        assert!((end - want[2]).abs() < 0.01, "{name}: {end}");
    }
}
/// What the side chain holds at each of these seconds after a tone of 4 kHz jumped from one level in dBm to another, `before` seconds after the start. `rate`: high, for the first hundredths of a millisecond.
fn held_after(rate: f32, v: &[f32], dbm: [f64; 2], before: f64, at: &[f64]) -> Vec<f64> {
    let mut it = Shunt::new(rate);
    through(&mut it, v, &tone(rate as f64, 4000.0, dbm[0], before));
    let y: Vec<f64> = tone(rate as f64, 4000.0, dbm[1], at[at.len() - 1] + 1e-4).iter().map(|x| { through(&mut it, v, &[*x]); it.side.volts[0] }).collect();
    at.iter().map(|at| y[(at * rate as f64) as usize]).collect()
}
/// The first half of a millisecond: how fast it is hangs on the diodes' way through ATTACK, and on the small capacitor beside it. ngspice's: `early`.
#[test]
fn it_starts_as_ngspice_says() {
    let all = [
        ("4:1", with(&[]), [-1.8183, -1.7352, -1.6662, -1.6306, -1.6002, -1.5746]), ("20:1", with(&[(RATIO, 3.0)]), [-1.8245, -1.7341, -1.6625, -1.6515, -1.6488, -1.6422]),
        ("4:1, ATTACK at a tenth", with(&[(ATTACK, 1.0 - 0.1 * (1.0 - OFF))]), [-1.8234, -1.8061, -1.7769, -1.7374, -1.6966, -1.6345]), ("all", with(&[(RATIO, 4.0)]), [-3.0651, -2.4184, -1.682, -0.9346, -0.2665, -0.2144]),
    ];
    for (name, v, want) in all {
        let y = held_after(384e3, &v, [-50.0, -15.0], 0.02, &[20e-6, 40e-6, 60e-6, 100e-6, 200e-6, 500e-6]);
        println!("{name}: {y:.4?}, in ngspice {want:.4?}");
        let most = y.iter().zip(want).fold(0.0f64, |m, (y, want)| m.max((y - want).abs()));
        // with all buttons in it goes 0.03 V in a step of ngspice's
        assert!(most < if name == "all" { 0.06 } else { 0.02 }, "{name}: {most}");
    }
}
/// After a second and a half of a loud tone the threshold has followed, and it lets go otherwise than after a stroke. ngspice's: `long`.
#[test]
fn it_lets_go_as_ngspice_says() {
    for (name, ratio, want) in [("20:1", 3.0, [-1.6767, -1.7358, -1.7836, -1.8103, -1.8165]), ("all", 4.0, [-2.0061, -2.5155, -2.9275, -3.1572, -3.2101])] {
        let y = held_after(96e3, &with(&[(RATIO, ratio)]), [-10.0, -60.0], 1.5, &[0.02, 0.05, 0.1, 0.2, 0.4]);
        println!("{name}: {y:.4?}, in ngspice {want:.4?}");
        for (y, want) in y.iter().zip(want) { assert!((y - want).abs() < 0.005, "{name}: {y} for {want}") }
    }
}
/// A tone of 20 Hz, limited: the capacitors between the parts are heard most there. ngspice's: `low`.
#[test]
fn low_tones_bend_as_ngspice_says() {
    for (name, ratio, want) in [("4:1", 0.0, [14.37, -58.2, -49.7, -67.5, -59.1]), ("20:1", 3.0, [18.87, -45.1, -50.0, -56.2, -57.2]), ("all", 4.0, [15.87, -38.0, -30.1, -45.9, -37.6])] {
        let mut it = Shunt::new(96e3);
        let v = with(&[(1, 0.875), (RELEASE, 0.5), (RATIO, ratio)]);
        let h = bench::harmonics::<5>(96e3, 20.0, peak(-15.0), 4.0, |x| through(&mut it, &v, &[x as f32])[0] as f64);
        let y = [db(h[0] * FULL_V / DBM / 2f64.sqrt()), db(h[1] / h[0]), db(h[2] / h[0]), db(h[3] / h[0]), db(h[4] / h[0])];
        println!("{name}: {y:.1?}, in ngspice {want:.1?}");
        // the output transformer makes 20 Hz 0.4 dB louder, and a curve doesn't
        assert!((y[0] - want[0]).abs() < 0.5, "{name}: {y:?}");
        for (y, want) in y.iter().zip(want).skip(1).filter(|w| w.1 > -51.0) { assert!((y - want).abs() < 2.0, "{name}: {y} for {want}") }
    }
}
/// 20 Hz at -10 dBm through the cell alone, while the side chain holds so much: dBm before OUTPUT, and the second harmonic. With little of it left, the capacitor at the transistor's source
/// counts. ngspice's: `held`.
#[test]
fn the_cell_passes_low_tones_as_ngspice_says() {
    for (held, want) in [(-1.6, [0.72, -53.6]), (-1.3, [-5.73, -61.4]), (-0.5, [-13.11, -69.6])] {
        let mut c = Cell::new(96e3, -1.827);
        c.rest(held);
        let h = bench::harmonics::<2>(96e3, 20.0, peak(-10.0) * FULL_V, 2.0, |x| c.process([x; 2], [held; 2])[0]);
        let y = [db(h[0] / DBM / 2f64.sqrt()), db(h[1] / h[0])];
        println!("{held} V: {y:.2?}, in ngspice {want:.2?}");
        assert!((y[0] - want[0]).abs() < 0.3 && (y[1] - want[1]).abs() < 2.0);
    }
}
/// The line amplifier is a curve, so what its first capacitor takes isn't heard in ours. That is right only as long as it takes nothing: below 2 Hz.
#[test]
fn the_line_amplifier_has_no_low_cut() {
    let hz = 1.0 / (std::f64::consts::TAU * circuit::LINE_OHMS * circuit::line_list().part("C8").number());
    println!("{hz:.2} Hz");
    assert!(hz < 2.0);
}
/// Where each ratio begins to turn down: dBm behind INPUT at which the sound is 1 dB softer than it would be.
#[test]
fn it_begins_above_the_printed_thresholds() {
    for (ratio, want) in [(0, -25.2), (1, -21.8), (2, -20.6), (3, -18.7)] {
        let (mut a, mut b) = (-32.0, -14.0);
        let gain = |dbm: f64| steady(&with(&[(1, 0.5), (RATIO, ratio as f32)]), 1000.0, dbm, 1.5) - dbm;
        let whole = gain(-45.0);
        for _ in 0..8 { let m = 0.5 * (a + b); if gain(m) < whole - 1.0 { b = m } else { a = m } }
        println!("{ratio}: {a:.1} dBm");
        assert!((a - want).abs() < 0.3, "{ratio}: {a}");
    }
}
/// A steady tone while the buttons change: peaks in 2 ms, in dB against those before. ngspice's: `switch`.
#[test]
fn the_buttons_change_as_ngspice_says() {
    const AT: [f64; 9] = [2.0, 6.0, 10.0, 20.0, 50.0, 100.0, 200.0, 400.0, 800.0];
    let all = [
        (3.0, 0.0, [0.71, 1.49, 2.29, 4.33, 9.14, 11.04, 9.66, 5.75, 1.08]), (0.0, 3.0, [-3.28, -5.59, -6.4, -6.84, -6.85, -6.34, -4.96, -2.43, 0.81]), (4.0, 0.0, [-0.01, 0.23, 0.5, 1.14, 2.79, 4.76, 5.75, 3.55, 1.18]),
        (0.0, 4.0, [-3.28, -4.4, -4.73, -4.95, -4.81, -4.34, -3.42, -2.18, -1.11]), (3.0, 4.0, [0.71, 1.5, 2.31, 3.51, 3.26, 2.71, 1.64, 0.02, -1.63]),
    ];
    let y = many(all.into_iter(), |(from, to, _)| {
        let v = |ratio: f32| with(&[(1, outlet(0.2)), (ATTACK, 1.0 - 0.5 * (1.0 - OFF)), (RELEASE, 0.75), (RATIO, ratio)]);
        let mut it = Shunt::new(96e3);
        let x = tone(96e3, 1000.0, -8.0, 1.0);
        let before = most(&through(&mut it, &v(from), &x)[95_040 - 960..]) as f64;
        let y = through(&mut it, &v(to), &x);
        AT.map(|ms| db(most(&y[(ms * 96.0) as usize..][..192]) as f64 / before))
    });
    for ((from, to, want), y) in all.iter().zip(y) {
        println!("{from} to {to}: {y:.2?}, in ngspice {want:.2?}");
        // while the buttons move, both go over by a law of their own
        for (y, want) in y.iter().zip(want).skip(1) { assert!((y - want).abs() < 0.7, "{from} to {to}: {y} for {want}") }
    }
}
/// Where OUTPUT lets so much through.
fn outlet(share: f64) -> f32 { let (mut a, mut b) = (0.0f32, 1.0f32); for _ in 0..40 { let m = 0.5 * (a + b); if attenuator(m) < share { a = m } else { b = m } } a }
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
        through(&mut it, &with(&[(RATIO, if buttons { 0.0 } else { 2.0 })]), &std::array::from_fn::<f32, 4800, _>(|i| if i == 0 { 1.1 * HUSH } else { 0.0 }));
        for _ in 0..40 {
            let mut v = jumping(&mut noise);
            if !buttons { v[RATIO] = 2.0 }
            loudest = loudest.max(most(&through(&mut it, &v, &[0.0; 2400])));
        }
        println!("buttons {buttons}: at most {:.1} dB", db(loudest as f64));
        assert!(loudest < if buttons { 0.1 } else { 1e-3 });
    }
}
/// With one sound in both sides it makes no difference whether they are joined: neither goes further nor faster.
#[test]
fn joined_sides_are_as_fast() {
    for ratio in [0.0, 3.0, 4.0] {
        let x: Vec<f32> = tone(96e3, 400.0, -45.0, 0.02).into_iter().chain(tone(96e3, 400.0, -12.0, 0.05)).collect();
        let [apart, joined] = [0.0, 1.0].map(|link| through(&mut Shunt::new(96e3), &with(&[(6, link), (RATIO, ratio)]), &x));
        let most = apart.iter().zip(&joined).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("{ratio}: {:.1} dB apart", db(most as f64));
        assert!(most < 1e-4);
        // with the sound in one of them, both hold the same at every step
        let mut it = Shunt::new(96e3);
        let v = with(&[(6, 1.0), (RATIO, ratio)]);
        let mut apart = 0.0f64;
        for x in &x { it.run(&v, &mut [*x], &mut [0.0]); apart = apart.max((it.side.volts[0] - it.side.volts[1]).abs()) }
        println!("  one sided: {apart:.1e} V apart");
        assert!(apart < 1e-3);
    }
}
/// A button pressed at the top of a low tone's wave makes no edge.
#[test]
fn the_buttons_go_over() {
    let sr = 48e3;
    let x = tone(sr, 100.0, -20.0, 0.5);
    for (from, to) in [(0, 3), (3, 0), (4, 0), (0, 4), (3, 4), (4, 3)] {
        let v = |ratio: i32| with(&[(1, 0.6), (ATTACK, 0.5), (RELEASE, 0.2), (RATIO, ratio as f32)]);
        let mut it = Shunt::new(sr as f32);
        through(&mut it, &v(from), &x);
        // what three differences leave of it
        let sharp = |y: &[f32]| y.windows(4).map(|w| (w[3] - 3.0 * w[2] + 3.0 * w[1] - w[0]).abs()).fold(0.0f32, f32::max);
        through(&mut it, &v(from), &x[..120]);
        let y = through(&mut it, &v(to), &x[120..4920]);
        let edge = db((sharp(&y) / most(&y)) as f64);
        println!("{from} to {to}: {edge:.1} dB");
        assert!(edge < -80.0);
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
/// What folds back of tones that are limited and that clip, at the rate where it is worst.
#[test]
fn little_folds_back() {
    const TONES: [f64; 11] = [1010.0, 3010.0, 5390.0, 7010.0, 9010.0, 11_010.0, 12_010.0, 13_010.0, 15_010.0, 17_010.0, 19_010.0];
    let sr = 44.1e3;
    for (name, v, dbm, limit) in [("limited", with(&[]), -15.0, -50.0), ("all buttons", with(&[(RATIO, 4.0)]), -15.0, -33.0), ("clips", with(&[(ATTACK, 0.0)]), -17.0, -25.0)] {
        let y = many(TONES.into_iter(), |hz| {
            let y = through(&mut Shunt::new(sr as f32), &v, &tone(sr, hz, dbm, 2.5));
            let y = &y[y.len() - 4410..];
            let part = |hz: f64| { let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (std::f64::consts::TAU * hz * i as f64 / sr).sin_cos(); (a + *y as f64 * s, b + *y as f64 * c) }); a.hypot(b) };
            // every 10 Hz but the tone and its harmonics
            db((2..2200).map(|i| 10.0 * i as f64).filter(|f| f % hz != 0.0).map(|f| part(f).powi(2)).sum::<f64>().sqrt() / part(hz))
        });
        println!("{name}: {y:.1?}");
        for (hz, y) in TONES.iter().zip(&y) { assert!(*y < limit, "{name}, {hz} Hz: {y}") }
    }
}
/// White noise at full scale with INPUT full up and nothing limited is more than the solver can follow: it misses a few steps, and stays in bounds.
#[test]
fn full_scale_noise_misses_few() {
    for seed in [1, 3, 5] {
        let mut noise = crate::Noise::new(seed);
        let mut it = Shunt::new(48e3);
        let x: Vec<f32> = (0..48_000).map(|_| noise.next()).collect();
        let y = through(&mut it, &with(&[(ATTACK, 0.0)]), &x);
        println!("{seed}: {} of 96000 missed, at most {:.2}", it.cell.steps.missed, most(&y));
        assert!(it.cell.steps.missed < 1000 && most(&y) < 4.0);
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
/// Nor does it matter how the host cuts up a pause that is never quite silent: a sound that fades in from nothing, and hiss under what a slot calls silence.
#[test]
fn a_faint_pause_changes_nothing() {
    for sr in [44.1e3f32, 48e3, 96e3] {
        let at = |s: f32| (s * sr) as usize;
        let sound = tone(sr as f64, 1000.0, 4.0, 0.3);
        let back = at(12.0) + 13;
        let mut noise = crate::Noise::new(9);
        let mut x: Vec<f32> = (0..back + sound.len()).map(|i| if i > at(6.0) { 3e-7 * noise.next() } else { 0.0 }).collect();
        for (i, s) in sound.iter().enumerate() {
            x[5 + i] += s;
            // from -160 dB up in a fifth of a second
            x[back + i] += s * 10f32.powf(-8.0 * (1.0 - i as f32 / at(0.2) as f32).max(0.0));
        }
        let play = |block: usize| {
            let mut slot = Slot::new(&INFO, sr);
            let (mut l, mut r) = (x.clone(), x.clone());
            for (l, r) in l.chunks_mut(block).zip(r.chunks_mut(block)) { slot.process(true, &opens(), l, r) }
            l
        };
        let blocks = [x.len(), 1, 7, 33, 441];
        let y = many(blocks.into_iter(), play);
        // the first that a slot calls a sound
        let first = back + x[back..].iter().position(|x| x.abs() >= HUSH).unwrap();
        for (n, other) in blocks.iter().zip(&y).skip(1) { assert!(other[first..].iter().zip(&y[0][first..]).all(|(a, b)| a.to_bits() == b.to_bits()), "{sr}: in blocks of {n}") }
        assert!(most(&y[0][first..]) > 0.05);
    }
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
            ("silence after a sound", sound(&mut |t, _| if t == 0.0 { 1.1 * HUSH } else { 0.0 })),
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
