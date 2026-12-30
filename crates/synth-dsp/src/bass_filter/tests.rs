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
        println!("{hz} Hz, knob {k}: linked {:.2} %, whole {:.2} %, formula {:.2} % of a core; {:.2} rounds, at most {worst} ({sum:.0})",
            a.as_secs_f64() * 50.0, b.as_secs_f64() * 50.0, t.elapsed().as_secs_f64() * 50.0, rounds as f64 / n as f64);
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
    for hz in [3000.0, 12_000.0] {
        let [low, high] = [88200.0, 384_000.0].map(|sr| {
            let mut f = Linked::new(Parts { collector: 26e3, ..Parts::STOCK }, sr);
            let y: Vec<f64> = (0..sr as usize / 2).map(|i| f.process(if i < 40 { 1.0 } else { 0.0 }, hz, 1.0)).collect();
            let late = &y[sr as usize / 4..];
            let ups: Vec<f64> = late.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, w)| i as f64 - w[0] / (w[1] - w[0])).collect();
            assert!(ups.len() > 100, "{hz} at {sr} doesn't ring");
            sr * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0])
        });
        assert!((low / high - 1.0).abs() < 0.005 && (high / hz - 1.0).abs() < 0.03, "{hz}: {low} and {high}");
    }
}
