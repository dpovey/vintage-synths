use super::*;
use crate::{Noise, solver::Module};

const SR: f64 = 96000.0;

/// Diodes both ways, a pair that amplifies, an op-amp with feedback, a transistor and a resistor that moves: something of everything.
fn everything() -> (Circuit, Node, Node) {
    let mut c = Circuit::default();
    let (input, a, b, out, minus, amp, e, k) = (c.source(), c.node(), c.node(), c.node(), c.node(), c.node(), c.node(), c.node());
    c.resistor(input, a, 1e3);
    c.capacitor(a, GROUND, 47e-9);
    c.diode(a, GROUND, 2.5e-9, 0.045);
    c.diode(GROUND, a, 2.5e-9, 0.045);
    c.swept(a, b, 680.0);
    c.capacitor(b, GROUND, 100e-9);
    c.pair(b, GROUND, &[(b, GROUND, 0.01), (GROUND, out, 1.0)], 1e-3, 0.0517);
    c.resistor(out, GROUND, 4.7e3);
    c.capacitor(out, b, 1e-9);
    c.amplifier(out, minus, amp);
    c.resistor(minus, GROUND, 10e3);
    c.resistor(minus, amp, 10e3);
    c.capacitor(minus, amp, 100e-12);
    c.transistor(amp, k, e, 1e-3, 200.0);
    c.resistor(e, GROUND, 1e3);
    c.resistor(k, GROUND, 2.2e3);
    c.resistor(k, b, 1e6);
    (c, input, k)
}

#[test]
fn it_gives_what_a_module_gives() {
    let (c, input, out) = everything();
    let mut steps = Steps::<8>::new(&c, &[In::Volts(input)], &[Out::Volts(out, GROUND), Out::Amps(input)], SR).unwrap();
    println!("{:?} steps, {} registers", steps.count(), steps.r.len());
    let mut modules: Vec<_> = (0..8).map(|_| Module::<4, 4, 1, 0, 2>::new(&c, [In::Volts(input)], [], [Out::Volts(out, GROUND), Out::Amps(input)], SR)).collect();
    let mut noise = Noise::new(7);
    let (mut most, mut off) = (0.0f64, 0.0f64);
    for i in 0..50_000 {
        let want: Vec<[f64; 2]> = modules.iter_mut().enumerate().map(|(l, m)| {
            let x = noise.next() as f64 * if i / 1000 % 2 == 0 { 20.0 } else { 0.5 };
            let g = 1.0 / (680.0 + 500.0 * ((i + 300 * l) as f64 * 1e-3).sin());
            m.size(2, g);
            steps.size(2, l, g);
            steps.input(0, l, x);
            m.process([x])
        }).collect();
        steps.process();
        for l in 0..8 {
            most = most.max(want[l][0].abs());
            off = off.max((want[l][0] - steps.output(0)[l]).abs()).max(1e3 * (want[l][1] - steps.output(1)[l]).abs());
        }
    }
    println!("off by {off:e} of {most}; {} strayed, {} missed", steps.strayed, steps.missed);
    assert!(most > 1.0 && off < 1e-5 && steps.missed == 0, "off by {off} of {most}");
}

#[test]
fn a_voice_plays_the_same_whatever_the_others_do() {
    let (c, input, out) = everything();
    let make = || Steps::<4>::new(&c, &[In::Volts(input)], &[Out::Volts(out, GROUND)], SR).unwrap();
    let (mut busy, mut quiet) = (make(), make());
    let (mut own, mut others) = (Noise::new(1), Noise::new(2));
    for i in 0..20_000 {
        let x = 5.0 * own.next() as f64;
        busy.input(0, 2, x);
        quiet.input(0, 2, x);
        for l in [0, 1, 3] { busy.input(0, l, if i % 700 == 9 { f64::NAN } else { 90.0 * others.next() as f64 }) }
        busy.process();
        quiet.process();
        assert_eq!(busy.output(0)[2].to_bits(), quiet.output(0)[2].to_bits(), "at {i}");
    }
    assert_eq!((busy.missed, quiet.missed), (3 * (20_000usize).div_ceil(700), 0));
}

/// A switch with a memory, the hardest case.
#[test]
fn a_pair_that_feeds_itself_settles_as_in_a_module() {
    for gain in [0.5, 1.5, 3.0, 10.0] {
        let mut c = Circuit::default();
        let (input, a) = (c.source(), c.node());
        c.resistor(input, a, 1e3);
        c.capacitor(a, GROUND, 100e-12);
        c.pair(a, GROUND, &[(GROUND, a, 1.0)], gain * 0.0517 / 1e3, 0.0517);
        let mut steps = Steps::<2>::new(&c, &[In::Volts(input)], &[Out::Volts(a, GROUND)], SR).unwrap();
        let mut noise = Noise::new(9);
        let (mut off, mut tops) = (0.0f64, 0);
        for _ in 0..40_000 {
            let s: [f64; 2] = steps.r[steps.states[0].0 as usize];
            let x = [0.2 * noise.next() as f64, 0.2 * noise.next() as f64];
            for l in 0..2 { steps.input(0, l, x[l]) }
            steps.process();
            for l in 0..2 {
                let y = steps.output(0)[l];
                let (g, volts) = (1e-3 + 2.0 * 100e-12 * SR, 0.0517);
                let left = x[l] * 1e-3 + s[l] + gain * volts * 1e-3 * (y / volts).tanh() - g * y;
                off = off.max((left / g / volts).abs());
                if g - gain * 1e-3 * (1.0 - (y / volts).tanh().powi(2)) < -1e-3 * g { tops += 1 }
            }
        }
        println!("gain {gain}: {} strayed, {} missed, off by {off:e}, {tops} on top", steps.strayed, steps.missed);
        assert!(steps.missed == 0 && off < 1e-6 && tops == 0);
    }
}

#[test]
fn capacitors_keep_their_charge_when_a_part_is_added() {
    let build = |more: bool| {
        let mut c = Circuit::default();
        let (input, a) = (c.source(), c.node());
        c.resistor(input, a, 10e3);
        c.capacitor(a, GROUND, if more { 2e-6 } else { 1e-6 });
        if more { c.diode(a, GROUND, 2.5e-9, 0.045); }
        Steps::<1>::new(&c, &[In::Volts(input)], &[Out::Volts(a, GROUND)], SR).unwrap()
    };
    let (mut old, mut new) = (build(false), build(true));
    old.input(0, 0, 0.3);
    new.input(0, 0, 0.3);
    for _ in 0..200_000 { old.process() }
    new.take_over(&old);
    new.process();
    assert!((old.output(0)[0] - 0.3).abs() < 1e-3 && (new.output(0)[0] - 0.3).abs() < 1e-3, "{:?} {:?}", old.output(0), new.output(0));
}

#[test]
fn a_node_that_goes_nowhere_is_no_circuit() {
    let mut c = Circuit::default();
    let (input, a, loose) = (c.source(), c.node(), c.node());
    c.resistor(input, a, 1e3);
    assert!(Steps::<1>::new(&c, &[In::Volts(input)], &[Out::Volts(a, GROUND)], SR).is_none());
    c.resistor(loose, a, 1e3);
    assert!(Steps::<1>::new(&c, &[In::Volts(input)], &[Out::Volts(loose, GROUND)], SR).is_some());
}
