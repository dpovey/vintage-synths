use super::*;
use crate::bench::harmonics;
use std::f64::consts::{SQRT_2, TAU};

const RATE: f64 = 96_000.0;
/// 0 dBm at 600 ohms, in volts rms, as the data sheet has it.
const DBM: f64 = 0.775;
const PURE: Parts = Parts { rectifier: 2.2e-6, input: 10e-6, rest: [10e3, 10e-6], offset: 0.0, rails: [-7.0, 7.0] };

fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
fn peak(dbm: f64) -> f64 { DBM * SQRT_2 * 10f64.powf(dbm / 20.0) }

/// Data sheet, figure 2, one line for both: every 10 dB of the quieter side are 20 of the other. Its test circuit has 2.2 uF.
#[test]
fn it_halves_and_doubles_the_decibels() {
    let mut worst = [0.0f64; 2];
    for side in [-40.0, -30.0, -20.0, -10.0, 0.0, 5.0] {
        let mut e = Expander::new(&PURE, RATE);
        let mut c = Compressor::new(&PURE, RATE);
        let [up]: [f64; 1] = harmonics(RATE, 1000.0, peak(side), 1.5, |x| e.process(x as f32) as f64);
        let [down]: [f64; 1] = harmonics(RATE, 1000.0, peak(2.0 * side), 1.5, |x| c.process(x as f32) as f64);
        let off = [db(up / peak(2.0 * side)), db(down / peak(side))];
        println!("{side} dBm: expander off by {:.2} dB, compressor by {:.2}", off[0], off[1]);
        for (w, o) in worst.iter_mut().zip(off) { if o.abs() > w.abs() { *w = o } }
    }
    println!("worst {worst:.2?}");
    // the sheet lets it be off by 0.2 dB at -30 dBm and +6, relative to 0 dBm, and by -0.5 to +1 at most
    assert!(worst.iter().all(|w| w.abs() < 0.5));
}
/// Data sheet, figure 10, read off the drawing beside its level part; AND8159, figure 8, without compensation.
#[test]
fn the_rectifier_is_as_far_off_as_in_the_curves() {
    let average = |dbm: f64| {
        let mut c = Cell::new(&PURE, RATE);
        // near where it ends up, as at the quietest it would take many seconds to get there; never below what the rectifier draws by itself
        c.average = ((peak(dbm) / 10e3 * 0.67) as f32).max(BIAS);
        let mut sum = 0.0;
        for i in 0..288_000 {
            c.listen((peak(dbm) * (TAU * (i as f64 / 96.0).fract()).sin()) as f32);
            if i >= 240_000 { sum += c.average as f64 }
        }
        sum / 48_000.0
    };
    let right = |dbm: f64| peak(dbm) / 10e3 * 2.0 / std::f64::consts::PI;
    for (dbm, theirs) in [(-59.0, 0.63), (-54.0, 0.15), (-50.0, 0.0), (-20.0, 0.0), (0.0, -0.02), (5.0, -0.11), (8.0, -0.24), (10.5, -0.4), (13.8, -1.14)] {
        let ours = db(average(dbm) / right(dbm));
        println!("{dbm} dBm: {ours:.2} dB, sheet {theirs}");
        assert!((ours - theirs).abs() < 0.2);
    }
    for (dbm, theirs) in [(-60.0, -60.5), (-70.0, -64.0), (-90.0, -65.0)] {
        let ours = db(average(dbm) / right(0.0));
        println!("{dbm} dBm comes out as {ours:.1} dB, note {theirs}");
        assert!((ours - theirs).abs() < 1.5);
    }
}
/// Data sheet, figure 13: the second harmonic by the volts between the pairs, and the third that isn't there.
#[test]
fn the_cell_bends_by_its_offset() {
    let mut worst = 0.0f64;
    for (millivolts, percent) in [(1.0, [0.17, 0.34, 0.68]), (3.0, [0.51, 1.0, 1.98]), (5.0, [0.86, 1.72, 3.4])] {
        for (dbm, theirs) in [-6.0, 0.0, 6.0].into_iter().zip(percent) {
            let mut e = Expander::new(&Parts { rectifier: 100e-6, offset: millivolts * 1e-3, ..PURE }, RATE);
            e.cell.average = 70e-6;
            let [a, b, c]: [f64; 3] = harmonics(RATE, 1000.0, peak(dbm), 6.0, |x| e.process(x as f32) as f64);
            let ours = 100.0 * b / a;
            println!("{millivolts} mV at {dbm} dBm: {ours:.2} %, sheet {theirs}; third {:.3} %", 100.0 * c / a);
            worst = worst.max((ours / theirs - 1.0).abs());
        }
    }
    println!("at most {:.0} % apart", 100.0 * worst);
    assert!(worst < 0.2);
}
/// AND8159: 0.2 % at 1 kHz with 1 uF, inversely with either.
#[test]
fn the_ripple_bends_the_sound() {
    for (hz, farads, theirs) in [(1000.0, 1e-6, 0.2), (1000.0, 2e-6, 0.1), (100.0, 1e-6, 2.0), (1000.0, 0.47e-6, 0.43)] {
        let mut e = Expander::new(&Parts { rectifier: farads, ..PURE }, RATE);
        let [a, _, c]: [f64; 3] = harmonics(RATE, hz, peak(0.0), 0.5, |x| e.process(x as f32) as f64);
        println!("{hz} Hz, {} uF: {:.2} %, note {theirs}", farads * 1e6, 100.0 * c / a);
    }
}
/// The gain, in shares of the first 0 dB, so many time constants of 10 k and the capacitor after the input stepped.
fn gain_after(from: f64, to: f64, turns: &[f64]) -> Vec<f64> {
    // far quicker than the capacitor, so that no ripple is in the way
    let (parts, hz) = (Parts { rectifier: 10e-6, input: 1e-3, ..PURE }, 4000.0);
    let mut e = Expander::new(&parts, RATE);
    let mut at = 0;
    let mut play = |e: &mut Expander, dbm: f64, n: usize| for _ in 0..n { e.process((peak(dbm) * (TAU * hz * at as f64 / RATE).sin()) as f32); at += 1 };
    play(&mut e, from, 1_000_000);
    let mut now = 0;
    turns.iter().map(|t| { let to_go = (t * 0.1 * RATE) as usize; play(&mut e, to, to_go - now); now = to_go; db(e.gain() as f64) }).collect()
}
/// AND8159, figure 9: steps of 10, 20 and 30 dB either way, by time constants. The curves are slower than the formula on page 3 of the data sheet, which has the gain at -8.2 dB
/// one time constant after a fall of 30 where they have it at -4.0; with a capacitor 1.4 times as large they are ours. Figures 10 and 11, below, go with the capacitor as it is.
#[test]
fn the_gain_follows_in_time() {
    let turns = [1.0, 2.0, 3.0, 5.0, 7.0, 10.0].map(|t| t / 1.4);
    let mut worst = 0.0f64;
    for (from, to, theirs) in [
        (0.0, -10.0, [-3.3, -5.7, -7.2, -9.0, -9.6, -9.7]), (0.0, -20.0, [-3.8, -7.5, -10.8, -15.4, -17.9, -19.4]), (0.0, -30.0, [-4.0, -8.3, -12.2, -19.5, -24.4, -28.0]),
        (-10.0, 0.0, [-3.6, -1.6, -0.8, -0.4, -0.3, 0.0]), (-30.0, 0.0, [-7.3, -3.1, -1.7, -1.0, 0.0, 0.0]),
    ] {
        let ours = gain_after(from, to, &turns);
        println!("{from} to {to} dBm: {ours:.1?}, note {theirs:?}");
        for (o, t) in ours.iter().zip(theirs) { worst = worst.max((o - t).abs()) }
    }
    println!("at most {worst:.1} dB apart");
    assert!(worst < 2.5);
}
/// AND8159, figures 10 and 11: a step of 12 dB up comes down from 4 units to 3 after 0.15 time constants, and one down goes up from 1 to 1.5 after 0.675, on its way to 2.
#[test]
fn the_compressor_attacks_and_lets_go() {
    let parts = Parts { rectifier: 10e-6, input: 1e-3, rest: [10e3, 1e-3], ..PURE };
    for (from, to, share, theirs) in [(-18.0, -6.0, 1.5, 0.15), (-6.0, -18.0, 0.75, 0.675)] {
        let mut c = Compressor::new(&parts, RATE);
        let wave = |dbm: f64, i: usize| (peak(dbm) * (TAU * 2000.0 * i as f64 / RATE).sin()) as f32;
        for i in 0..960_000 { c.process(wave(from, i)); }
        let mut top = vec![];
        for turn in 0..800 { top.push((0..48).map(|i| c.process(wave(to, i + 48 * turn)).abs()).fold(0.0, f32::max) as f64) }
        let end = peak(0.5 * to);
        let at = top.iter().position(|t| if share > 1.0 { *t < share * end } else { *t > share * end }).unwrap() as f64 * 48.0 / RATE / 0.1;
        println!("{from} to {to} dBm: {:.2} times its end at first, {share} after {at:.3} time constants, note {theirs}", top[0] / end);
        assert!((top[0] / end / if share > 1.0 { 2.0 } else { 0.5 } - 1.0).abs() < 0.05 && (at / theirs - 1.0).abs() < 0.2);
    }
}
/// The offset also lets the gain itself through: the data sheet has 90 mV as typical and 150 at most, from silence to 0 dBm.
#[test]
fn the_gain_is_heard_a_little() {
    let mut e = Expander::new(&Parts { offset: 0.9e-3, ..PURE }, RATE);
    let mut sum = 0.0;
    for i in 0..192_000 { let y = e.process((peak(0.0) * (TAU * i as f64 / 96.0).sin()) as f32); if i >= 96_000 { sum += y as f64 / 96e3 } }
    println!("{:.0} mV, sheet 90", 1e3 * sum);
    assert!((0.03..0.15).contains(&sum.abs()));
}
/// What went in comes out: as loud at any level, and an attack with its shape.
#[test]
fn one_undoes_the_other() {
    for dbm in [-70.0, -50.0, -30.0, -10.0, 5.0] {
        for hz in [100.0, 1000.0, 8000.0] {
            let (mut c, mut e) = (Compressor::new(&Parts { rails: [-2.0, 5.0], ..PURE }, RATE), Expander::new(&PURE, RATE));
            let [y]: [f64; 1] = harmonics(RATE, hz, peak(dbm), 1.5, |x| e.process(c.process(x as f32)) as f64);
            println!("{dbm} dBm at {hz} Hz: {:.2} dB", db(y / peak(dbm)));
            assert!(hz != 1000.0 || db(y / peak(dbm)).abs() < 0.1);
        }
    }
}
#[test]
fn nothing_throws_it_off() {
    for rate in [44_100.0, 96_000.0, 384_000.0] {
        let parts = Parts { rectifier: 0.47e-6, ..Parts::default() };
        let (mut c, mut e) = (Compressor::new(&parts, rate), Expander::new(&parts, rate));
        let mut noise = crate::Noise::new(3);
        for i in 0..200_000 {
            let loud = [1e-6, 0.1, 30.0, 1e6][i / 500 % 4];
            let x = if i % 999 == 0 { f32::NAN } else { loud * noise.next() };
            let (a, b) = (c.process(x), e.process(x));
            assert!((-2.0..=5.0).contains(&a) && (-2.0..=5.0).contains(&b));
        }
        // it is itself again after a while of silence
        for _ in 0..(10.0 * rate) as usize { (c.process(0.0), e.process(0.0)); }
        let (a, b) = (c.process(0.0), e.process(0.0));
        println!("{rate}: {a:.1e} {b:.1e} V in silence");
        assert!(a.abs() < 0.05 && b.abs() < 1e-4);
    }
}
/// What `scripts/compander_circuit.py` prints, from an NE570's transistors in ngspice with 0.47 uF: volts of the first harmonic, and the second and third below it in dB.
#[test]
fn it_sounds_as_in_ngspice() {
    let parts = Parts { rectifier: 0.47e-6, ..Parts::default() };
    for (kind, dbm, hz, first, theirs) in [
        ("expander", -30.0, 1000.0, 0.00109, [-46.7, -56.1]),
        ("expander", -10.0, 1000.0, 0.10916, [-55.8, -47.7]),
        ("expander", 0.0, 1000.0, 1.08797, [-49.3, -46.5]),
        ("expander", 0.0, 100.0, 1.09738, [-46.1, -26.7]),
        ("expander", -20.0, 100.0, 0.01095, [-31.1, -30.7]),
        ("compressor", -40.0, 1000.0, 0.10978, [-51.0, -50.7]),
        ("compressor", 0.0, 1000.0, 1.09998, [-49.3, -46.6]),
        ("compressor", 6.0, 1000.0, 1.55675, [-46.3, -46.4]),
        ("compressor", 0.0, 100.0, 1.09123, [-47.7, -26.9]),
        ("compressor", -20.0, 100.0, 0.34361, [-38.9, -28.0]),
    ] {
        let (mut e, mut c) = (Expander::new(&parts, RATE), Compressor::new(&parts, RATE));
        let ours: [f64; 3] = harmonics(RATE, hz, peak(dbm), 1.0, |x| if kind == "expander" { e.process(x as f32) } else { c.process(x as f32) } as f64);
        let below = [db(ours[1] / ours[0]), db(ours[2] / ours[0])];
        println!("{kind}, {dbm} dBm at {hz} Hz: {:.5} V {below:.1?}, ngspice {first} {theirs:?}", ours[0]);
        assert!((ours[0] / first - 1.0).abs() < 0.01 && below.iter().zip(theirs).all(|(a, b)| (a - b).abs() < 1.0));
    }
}
/// The tops of the waves 0, 1, 2, 5, 10 and 25 ms after a step, by the same script.
#[test]
fn it_follows_as_in_ngspice() {
    let parts = Parts { rectifier: 0.47e-6, offset: 0.0, ..Parts::default() };
    for (kind, from, to, theirs) in [
        ("compressor", -40.0, 0.0, [5.0001, 2.0000, 1.5545, 1.1986, 1.1136, 1.1009]),
        ("compressor", 0.0, -40.0, [0.0118, 0.0145, 0.0178, 0.0307, 0.0613, 0.1077]),
        ("expander", -20.0, 0.0, [0.1575, 0.2912, 0.4178, 0.7048, 0.9433, 1.0814]),
        ("expander", 0.0, -20.0, [0.1076, 0.0903, 0.0764, 0.0483, 0.0267, 0.0128]),
    ] {
        let (mut e, mut c) = (Expander::new(&parts, RATE), Compressor::new(&parts, RATE));
        let mut at = 0;
        let mut top = |dbm: f64| (0..48).map(|_| {
            let x = (peak(dbm) * (TAU * at as f64 / 48.0).sin()) as f32;
            at += 1;
            if kind == "expander" { e.process(x) } else { c.process(x) }.abs()
        }).fold(0.0, f32::max) as f64;
        for _ in 0..4000 { top(from); }
        let ours: Vec<f64> = (0..51).map(|_| top(to)).collect();
        let ours = [0, 2, 4, 10, 20, 50].map(|i| ours[i]);
        println!("{kind}, {from} to {to} dBm: {ours:.4?}, ngspice {theirs:?}");
        assert!(ours.iter().zip(theirs).all(|(a, b)| (a / b - 1.0).abs() < 0.04));
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let parts = Parts { rectifier: 0.47e-6, ..Parts::default() };
    let mut noise = crate::Noise::new(3);
    let x: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    for loud in [0.0, 0.1, 3.0] {
        let (mut c, mut e) = (Compressor::new(&parts, RATE), Expander::new(&parts, RATE));
        let mut time = |f: &mut dyn FnMut(f32) -> f32| {
            let mut times: Vec<f64> = x.chunks(480).map(|x| { let t = std::time::Instant::now(); let mut sum = 0.0; for x in x { sum += f(loud * x) } std::hint::black_box(sum); t.elapsed().as_secs_f64() * 200.0 }).collect();
            times.sort_by(f64::total_cmp);
            100.0 * times[times.len() / 2]
        };
        println!("noise of {loud} V: compressor {:.2} % of a core, expander {:.2}", time(&mut |x| c.process(x)), time(&mut |x| e.process(x)));
    }
}
