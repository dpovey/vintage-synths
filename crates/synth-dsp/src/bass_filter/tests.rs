use super::*;
use crate::{Noise, diode::DiodeLadder};
use std::time::Instant;

const SR: f64 = 96000.0;

fn gain(mut f: impl FnMut(f64) -> f64, hz: f64, size: f64) -> f64 {
    let n = SR as usize / 2;
    let (mut re, mut im) = (0.0, 0.0);
    for i in 0..3 * n {
        let a = TAU * (hz * i as f64 / SR).fract();
        let y = f(size * a.sin());
        if i >= 2 * n { (re, im) = (re + y * a.sin(), im + y * a.cos()) }
    }
    re.hypot(im) * 2.0 / n as f64 / size
}

#[test]
fn its_modules_linked_are_the_whole() {
    let (mut whole, mut linked) = (Whole::new(Parts::STOCK, SR), Linked::new(Parts::STOCK, SR));
    let mut noise = Noise::new(3);
    let (mut off, mut most) = (0.0f64, 0.0f64);
    for i in 0..60_000 {
        let saw = 1.3 * (2.0 * (65.4 * i as f64 / SR).fract() - 1.0) + 0.3 * noise.next() as f64;
        let (hz, k) = (300.0 * (1.0 + (i as f64 * 1e-4).sin()).exp2().powi(2), 0.5 + 0.5 * (i as f64 * 3e-4).cos());
        let (a, b) = (whole.process(saw, hz, k), linked.process(saw, hz, k));
        off = off.max((a - b).abs());
        most = most.max(a.abs());
    }
    println!("off by {off:e} of {most}, {} missed", linked.links.missed);
    assert!(most > 0.3 && off < 1e-5 && linked.links.missed == 0, "off by {off} of {most}");
}

#[test]
fn its_steps_are_the_whole() {
    let mut whole: Vec<_> = (0..8).map(|_| Whole::new(Parts::STOCK, SR)).collect();
    let t = Instant::now();
    let mut steps = Together::<8>::new(Parts::STOCK, SR).unwrap();
    println!("{:?} steps, made in {:?}", steps.circuit.count(), t.elapsed());
    let mut noise = Noise::new(3);
    let (mut off, mut most) = (0.0f64, 0.0f64);
    for i in 0..30_000 {
        let want: Vec<f64> = whole.iter_mut().enumerate().map(|(l, w)| {
            let t = (i + 5000 * l) as f64;
            let saw = 1.3 * (2.0 * (65.4 * t / SR).fract() - 1.0) + 0.3 * noise.next() as f64;
            let (hz, k) = (300.0 * (1.0 + (t * 1e-4).sin()).exp2().powi(2), 0.5 + 0.5 * (t * 3e-4).cos());
            steps.set(l, saw, hz, k);
            w.process(saw, hz, k)
        }).collect();
        for (a, b) in want.iter().zip(steps.process()) { off = off.max((a - b).abs()); most = most.max(a.abs()) }
    }
    println!("off by {off:e} of {most}, {} strayed", steps.circuit.strayed);
    assert!(most > 0.3 && off < 1e-5 && steps.circuit.missed == 0, "off by {off} of {most}");
}

#[test]
#[ignore = "prints"]
fn against_the_formula() {
    for hz in [300.0, 1000.0, 3000.0] {
        for k in [0.0, 0.5, 0.9, 1.0] {
            print!("cutoff {hz} knob {k}:");
            for at in [30.0, 65.0, 0.5 * hz, 0.8 * hz, hz, 1.25 * hz, 2.0 * hz, 4.0 * hz] {
                let mut c = Linked::new(Parts::STOCK, SR);
                let mut f = DiodeLadder::default();
                let (a, b) = (gain(|x| c.process(x, hz, k), at, 1e-3), gain(|x| f.process(x as f32, hz as f32, 16.6 * k as f32, SR as f32) as f64, at, 1e-3));
                print!("  {at:.0}: {:.1}/{:.1}", 20.0 * a.log10(), 20.0 * b.log10());
            }
            println!();
        }
    }
}

#[test]
#[ignore = "prints"]
fn cost() {
    let n = 2 * SR as usize;
    let saw = |i: usize| 0.63 * (2.0 * (110.0 * i as f64 / SR).fract() - 1.0);
    for (hz, k) in [(500.0, 0.3), (500.0, 1.0), (2500.0, 1.0), (8000.0, 1.0)] {
        let (mut whole, mut linked, mut formula) = (Whole::new(Parts::STOCK, SR), Linked::new(Parts::STOCK, SR), DiodeLadder::default());
        let t = Instant::now();
        let (mut rounds, mut worst, mut sum) = (0, 0, 0.0);
        for i in 0..n { sum += linked.process(saw(i), hz, k); rounds += linked.links.rounds; worst = worst.max(linked.links.rounds) }
        let a = t.elapsed();
        let t = Instant::now();
        for i in 0..n { sum += whole.process(saw(i), hz, k) }
        let b = t.elapsed();
        let t = Instant::now();
        for i in 0..n { sum += formula.process(saw(i) as f32, hz as f32, 16.6 * k as f32, SR as f32) as f64 }
        let of = t.elapsed();
        fn together<const N: usize>(n: usize, x: impl Fn(usize) -> f64, hz: f64, k: f64) -> (f64, f64) {
            let mut f = Together::<N>::new(Parts::STOCK, SR).unwrap();
            let (mut sum, mut rounds) = (0.0, 0);
            let t = Instant::now();
            for i in 0..n {
                for l in 0..N { f.set(l, x(i + 97 * l), hz, k) }
                sum += f.process()[0];
                rounds += f.circuit.rounds;
            }
            std::hint::black_box(sum);
            (t.elapsed().as_secs_f64() * 50.0, rounds as f64 / n as f64)
        }
        let (a1, a8) = (together::<1>(n, saw, hz, k), together::<8>(n, saw, hz, k));
        println!("  as steps: one voice {:.2} % with {:.2} rounds, eight {:.2} % with {:.2}", a1.0, a1.1, a8.0, a8.1);
        println!("{hz} Hz, knob {k}: linked {:.2} %, whole {:.2} %, formula {:.2} % of a core; {:.2} rounds, at most {worst} ({sum:.0})",
            a.as_secs_f64() * 50.0, b.as_secs_f64() * 50.0, of.as_secs_f64() * 50.0, rounds as f64 / n as f64);
    }
}

/// The level of what is left a second after a knock, and its pitch.
fn ring(hz: f64, knob: f64) -> (f64, f64) {
    let mut f = Linked::new(Parts::STOCK, SR);
    let y: Vec<f64> = (0..SR as usize * 3 / 2).map(|i| f.process(if i < 40 { 1.0 } else { 0.0 }, hz, knob)).collect();
    let late = &y[SR as usize..];
    let ups: Vec<f64> = late.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, w)| i as f64 - w[0] / (w[1] - w[0])).collect();
    let pitch = if ups.len() > 2 { SR * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]) } else { 0.0 };
    (late.iter().fold(0.0, |m, x| m.max(x.abs())), pitch)
}

#[test]
#[ignore = "prints"]
fn how_it_rings() {
    for hz in [300.0, 1000.0, 2000.0, 3000.0, 5000.0, 10_000.0] { println!("{hz}: {:?} at 0.9, {:?} at the top", ring(hz, 0.9), ring(hz, 1.0)) }
}

#[test]
fn settles_whatever_it_is_given() {
    let mut f = Linked::new(Parts::STOCK, 88200.0);
    let mut noise = Noise::new(3);
    let mut most = 0;
    for i in 0..200_000 {
        let (hz, k) = (20.0 * (0.5 + 0.5 * noise.next() as f64).powi(2) * 1400.0, 0.5 + 0.5 * noise.next() as f64);
        let y = f.process(20.0 * noise.next() as f64, if i % 50 < 25 { hz } else { 28000.0 }, k);
        assert!(y.is_finite() && y.abs() < 40.0, "{y} at {i}");
        most = most.max(f.links.rounds);
    }
    println!("{most} rounds at most, {} missed", f.links.missed);
    assert_eq!(f.links.missed, 0);
}

#[test]
fn its_pitch_is_the_same_at_every_rate() {
    // a little more load makes it ring
    let more = List::read(Parts::STOCK.list).part("R110").value;
    let list = Parts::STOCK.list.replace(&format!("R110 resistor {more} "), "R110 resistor 26k ").leak();
    assert!(*list != *Parts::STOCK.list);
    for hz in [3000.0, 12_000.0] {
        let [low, high] = [88200.0, 384_000.0].map(|sr| {
            let mut f = Linked::new(Parts { list, early: 1e9, ..Parts::STOCK }, sr);
            let y: Vec<f64> = (0..sr as usize / 2).map(|i| f.process(if i < 40 { 1.0 } else { 0.0 }, hz, 1.0)).collect();
            let late = &y[sr as usize / 4..];
            let ups: Vec<f64> = late.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, w)| i as f64 - w[0] / (w[1] - w[0])).collect();
            assert!(ups.len() > 100, "{hz} at {sr} doesn't ring");
            sr * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0])
        });
        assert!((low / high - 1.0).abs() < 0.005 && (high / hz - 1.0).abs() < 0.03, "{hz}: {low} and {high}");
    }
}

/// As stock TB-303s don't, up to a cutoff no pattern reaches. Without the Early effect it would from 5 kHz.
#[test]
fn it_does_not_ring_by_itself() {
    let sr = 48000.0;
    let late = |early: f64| {
        let mut f = Linked::new(Parts { early, ..Parts::STOCK }, sr);
        (0..sr as usize).map(|i| f.process(if i < 20 { 1.0 } else { 0.0 }, 5000.0, 1.0)).skip(sr as usize * 3 / 4).fold(0.0, |m: f64, y| m.max(y.abs()))
    };
    let (ours, without) = (late(Parts::STOCK.early), late(1e9));
    assert!(ours < 1e-3 && without > 1e-2, "{ours} {without}");
}

/// The whole drawing at rest, with every transistor: the currents that the filter takes for steady are about those of its parts, and as far off as they were found (F-1692). So a part that sets one can't be changed without it.
#[test]
fn its_steady_currents_are_those_of_the_parts() {
    let list = List::read(Parts::STOCK.list);
    let mut b = list.board();
    let amperes = |name: &str| (list.part(name).other("gnd"), list.part(name).number());
    let loads = [amperes("R108"), amperes("R96"), amperes("R94")];
    let tail = b.at(list.edge("TAIL"));
    b.source(list.edge("WAVE"));
    let wave = b.at(list.edge("WAVE"));
    list.divider(&mut b, "VR4a", "B");
    for hangs in [list.edge("TAIL"), "rung1a", "rung2a", "rung3a", "e21"] { b.leak(hangs, "gnd", 1e10) }
    list.place(&mut b, &[]);
    let ways = [In::Volts(b.at("+12")), In::Volts(b.at("+5.3")), In::Volts(wave), In::Amps(tail)];
    let out = loads.map(|(net, _)| b.volts(net));
    let mut s = Steps::<1>::at_rest(None, &b.c, &ways, &out, SR, &[12.0, 16.0 / 3.0, 8.0, -8e-6]).unwrap();
    for _ in 0..100 { s.process() }
    let found = [0, 1, 2].map(|i| s.output(i)[0] / loads[i].1);
    let ours = [Parts::STOCK.tail, Parts::STOCK.followers[0], Parts::STOCK.followers[1]];
    println!("{found:?} for {ours:?}");
    for ((a, b), off) in found.iter().zip(ours).zip([1.010, 1.011, 0.954]) { assert!((a / b / off - 1.0).abs() < 0.005, "{found:?} A, and the filter takes {ours:?}") }
}

/// `WRITE=1` writes it anew.
#[test]
fn the_code_is_that_of_the_loaded_filter() {
    let of = |sr| Loaded::new(Parts::STOCK, sr).unwrap().circuit;
    let code = format!("//! Made by `the_code_is_that_of_the_loaded_filter` in `tests.rs`: change `Loaded` instead.\nuse crate::steps::{{Shape, Side, Written, sums::*}};\n\n{}", of(96e3).write());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bass_filter/loaded_code.rs");
    if std::env::var_os("WRITE").is_some() { return std::fs::write(path, code).unwrap() }
    assert!(code == std::fs::read_to_string(path).unwrap().replace('\r', ""), "run this test with WRITE=1");
    for sr in [44.1e3, 48e3, 88.2e3, 96e3, 176.4e3, 192e3] { for steps in [2.0, 4.0, 8.0] { assert!(of(steps * sr).is_written(), "{sr} Hz, {steps} steps") } }
}
