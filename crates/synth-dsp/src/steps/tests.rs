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
    // one capacitor that steps by the other rule
    c.emptied(b, GROUND);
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

/// Their volts would belong to other parts.
#[test]
fn a_circuit_with_more_parts_starts_them_afresh() {
    let build = |diodes: usize| {
        let mut c = Circuit::default();
        let input = c.source();
        let mut out = GROUND;
        for _ in 0..diodes {
            out = c.node();
            c.resistor(input, out, 10e3);
            c.diode(out, GROUND, 2.5e-9, 0.045);
        }
        Steps::<1>::new(&c, &[In::Volts(input)], &[Out::Volts(out, GROUND)], SR).unwrap()
    };
    // two numbers that fill as many bunches
    let (mut old, mut new) = (build(LANES + 1), build(LANES + 4));
    old.input(0, 0, 5.0);
    old.process();
    let fresh = new.v.clone();
    new.take_over(&old);
    assert_eq!(new.v, fresh);
    let mut same = build(LANES + 1);
    same.take_over(&old);
    assert_eq!(same.v, old.v);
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

/// Six nodes with some of everything between them, by chance. Each node has a resistor to ground.
fn by_chance(seed: u32) -> (Circuit, Node, Node) {
    let mut noise = Noise::new(seed);
    let mut chance = |n: usize| ((0.5 + 0.4999 * noise.next() as f64) * n as f64) as usize;
    let mut c = Circuit::default();
    let input = c.source();
    let nodes: Vec<Node> = (0..6).map(|_| c.node()).collect();
    for n in &nodes { c.resistor(*n, GROUND, [1e3, 10e3, 100e3][chance(3)]) }
    let any = |chance: &mut dyn FnMut(usize) -> usize| { let i = chance(8); if i == 6 { GROUND } else if i == 7 { input } else { nodes[i] } };
    for n in 0..4 { let b = any(&mut chance); if b != nodes[n] { c.capacitor(nodes[n], b, [1e-9, 1e-8, 1e-7][chance(3)]) } else { c.capacitor(nodes[n], GROUND, 1e-8) } }
    for _ in 0..5 { let (a, b) = (any(&mut chance), any(&mut chance)); if a != b { c.resistor(a, b, [470.0, 4.7e3, 47e3][chance(3)]) } }
    c.resistor(input, nodes[0], 1e3);
    c.swept(nodes[0], nodes[1 + chance(5)], 10e3);
    c.pair(nodes[chance(6)], nodes[chance(6)], &[(nodes[chance(6)], GROUND, 1.0)], [1e-4, 1e-3][chance(2)], 0.0517);
    let (a, b) = (nodes[chance(3)], nodes[3 + chance(3)]);
    c.diode(a, b, 2.5e-9, 0.045);
    c.diode(b, GROUND, 1e-12, 0.026);
    (c, input, nodes[5])
}

#[test]
fn circuits_by_chance_give_what_a_module_gives_and_each_voice_its_own() {
    let (mut strayed, mut missed, mut odd, mut samples) = (0, 0, 0, 0);
    // the noise takes odd numbers only
    for seed in (1..800).step_by(2) {
        let (c, input, out) = by_chance(seed);
        let ends = (&[In::Volts(input)], &[Out::Volts(out, GROUND)]);
        let Some(mut steps) = Steps::<4>::new(&c, ends.0, ends.1, SR) else { panic!("{seed} is no circuit") };
        let mut alone = steps.clone();
        let mut module = Module::<4, 4, 1, 0, 1>::new(&c, *ends.0, [], *ends.1, SR);
        let mut noise = Noise::new(seed + 1000);
        for i in 0..1500 {
            let x: [f64; 4] = std::array::from_fn(|_| noise.next() as f64 * if i / 200 % 2 == 0 { 10.0 } else { 0.5 });
            let ohms = 1e3 * (5.0 * (0.5 + 0.5 * (i as f64 * 0.01).sin())).exp();
            for l in 0..4 { steps.input(0, l, x[l]); steps.size(0, l, 1.0 / ohms) }
            alone.input(0, 1, x[1]);
            alone.size(0, 1, 1.0 / ohms);
            module.size(0, 1.0 / ohms);
            steps.process();
            alone.process();
            let y = module.process([x[1]])[0];
            assert_eq!(steps.output(0)[1].to_bits(), alone.output(0)[1].to_bits(), "{seed} at {i}: the others change it");
            // a circuit with a memory may come to rest in more than one place
            if (y - steps.output(0)[1]).abs() > 1e-3 { odd += 1 }
        }
        samples += 1500;
        strayed += alone.strayed;
        missed += steps.missed;
    }
    println!("of {samples} samples in each of 4 voices {strayed} strayed and {missed} missed; {odd} came out otherwise than in a module");
    assert!(missed <= 4 * samples / 1000 && odd <= samples / 1000);
}

/// Input that is no number uses up what rounds a voice has; it has to get enough of them again to find its way back.
#[test]
fn after_input_that_is_no_number_it_plays_on() {
    let mut silent = vec![];
    // the noise takes odd numbers only
    for seed in (1..3000).step_by(2) {
        let (c, input, out) = by_chance(seed);
        let mut steps = Steps::<1>::new(&c, &[In::Volts(input)], &[Out::Volts(out, GROUND)], SR).unwrap();
        let mut module = Module::<4, 4, 1, 0, 1>::new(&c, [In::Volts(input)], [], [Out::Volts(out, GROUND)], SR);
        let mut noise = Noise::new(seed + 1000);
        for i in 0..1000 {
            let x = if i < 991 { noise.next() as f64 * if i / 200 % 2 == 0 { 10.0 } else { 0.5 } } else { f64::NAN };
            let siemens = 1e-3 * (-5.0 * (0.5 + 0.5 * (i as f64 * 0.01).sin())).exp();
            steps.input(0, 0, x);
            steps.size(0, 0, siemens);
            module.size(0, siemens);
            steps.process();
            module.process([x]);
        }
        steps.input(0, 0, 2.0);
        for _ in 0..2000 { steps.process(); module.process([2.0]); }
        let before = steps.missed;
        let mut nothing = 0;
        for _ in 0..100 { steps.process(); module.process([2.0]); nothing += (module.silent > 0) as usize }
        if steps.missed == before + 100 || nothing == 100 { silent.push(seed) }
    }
    assert!(silent.is_empty(), "{silent:?} stay silent");
}

/// The switch with a memory, fed through a resistor that moves.
#[test]
fn a_switch_behind_a_moving_resistor_settles() {
    for ohms in [10e3, 1e6] {
        let mut c = Circuit::default();
        let (input, a) = (c.source(), c.node());
        c.swept(input, a, 1e3);
        c.resistor(a, GROUND, ohms);
        c.capacitor(a, GROUND, 100e-12);
        c.pair(a, GROUND, &[(GROUND, a, 1.0)], 3.0 * 0.0517 / 1e3, 0.0517);
        let mut steps = Steps::<1>::new(&c, &[In::Volts(input)], &[Out::Volts(a, GROUND)], SR).unwrap();
        let mut module = Module::<1, 2, 1, 0, 1>::new(&c, [In::Volts(input)], [], [Out::Volts(a, GROUND)], SR);
        let mut noise = Noise::new(4);
        let mut silent = 0;
        for _ in 0..20_000 {
            let x = 0.3 * noise.next() as f64;
            steps.input(0, 0, x);
            steps.process();
            if module.process([x])[0] == 0.0 { silent += 1 }
        }
        println!("{ohms}: {} missed as steps, {silent} in a module", steps.missed);
        assert_eq!((steps.missed, silent), (0, 0));
    }
}

/// Left alone, it doesn't stand on the top between its two sides for ever.
#[test]
fn a_switch_without_an_input_falls_to_a_side() {
    let mut c = Circuit::default();
    let a = c.node();
    c.resistor(a, GROUND, 1e3);
    c.capacitor(a, GROUND, 1e-9);
    c.pair(a, GROUND, &[(GROUND, a, 1.0)], 3.0 * 0.0517 / 1e3, 0.0517);
    let mut steps = Steps::<1>::new(&c, &[], &[Out::Volts(a, GROUND)], SR).unwrap();
    let mut module = Module::<1, 1, 0, 0, 1>::new(&c, [], [], [Out::Volts(a, GROUND)], SR);
    for _ in 0..1000 { steps.process(); module.process([]); }
    let (s, m) = (steps.output(0)[0], module.output(0));
    assert!(s.abs() > 0.1 && (s - m).abs() < 1e-4 && steps.missed == 0, "{s} {m}");
}

/// Code that was written from another circuit is left alone.
#[test]
fn old_code_is_not_used() {
    let mut c = Circuit::default();
    let (input, a) = (c.source(), c.node());
    c.resistor(input, a, 10e3);
    c.capacitor(a, GROUND, 1e-6);
    c.diode(a, GROUND, 2.5e-9, 0.045);
    let never: fn(&mut [[f64; 1]]) = |_| panic!("the code of another circuit");
    let (ins, outs) = ([In::Volts(input)], [Out::Volts(a, GROUND)]);
    let drawn = Steps::<1>::made(&c, &ins, &outs, SR, Some(&[])).unwrap();
    let (mark, shape, order) = (drawn.mark(), drawn.shape(), &*drawn.order.clone().leak());
    let other = Shape { outputs: shape.outputs + 1, ..shape };
    let by = |mark, shape, order| Steps::by(Written { mark, order, lists: [never; 4], shape, play: |_| panic!("the code of another circuit") }, &c, &ins, &outs, SR).unwrap();
    assert!(by(mark, shape, order).is_written(), "this one fits");
    // the sums are others, or how many there are of something, or the order is none of this circuit's
    for (mark, shape, order) in [(mark + 1, shape, order), (mark, other, order), (1, other, &[][..]), (1, shape, &[(0, 0), (1, 1)]), (1, shape, &[(1, 1), (0, 0)]), (1, shape, &[(5, 5), (6, 6)])] {
        let (mut old, mut new) = (by(mark, shape, order), Steps::<1>::new(&c, &ins, &outs, SR).unwrap());
        assert!(!old.is_written());
        for i in 0..1000 {
            for s in [&mut old, &mut new] { s.input(0, 0, (i as f64 * 0.1).sin()); s.process() }
            assert!((old.output(0)[0] - new.output(0)[0]).abs() < 1e-9);
        }
    }
}

/// A channel conducts as its maker's sheet has it, either way round, and not at all with the gate that far above.
#[test]
fn a_p_channel_shuts() {
    let (most, shut) = (4.5e-3, 3.0);
    let through = |gate: f64, source: f64| {
        let mut c = Circuit::default();
        let (g, s, a) = (c.source(), c.source(), c.node());
        c.resistor(a, GROUND, 1.0);
        c.p_channel(g, a, s, most, shut);
        let mut steps = Steps::<1>::new(&c, &[In::Volts(g), In::Volts(s)], &[Out::Volts(a, GROUND)], SR).unwrap();
        steps.input(0, 0, gate);
        steps.input(1, 0, source);
        for _ in 0..20 { steps.process() }
        assert!(steps.missed == 0);
        steps.output(0)[0]
    };
    let near = |a: f64, b: f64| assert!((a - b).abs() < 0.01 * most, "{a} {b}");
    near(through(6.0, 6.0), most);
    near(through(7.5, 6.0), 0.25 * most);
    near(through(9.0, 6.0), 0.0);
    // a few millivolts across it: a resistor, of 333 ohms with the gate at the source
    near(100.0 * through(0.0, 0.01), 100.0 * 0.01 / 334.0);
    near(100.0 * through(0.0, -0.01), 100.0 * -0.01 / 334.0);
    near(through(shut, -6.0), 0.0);
}

/// A pair that turns over between two samples charges its capacitor as one does that is followed in far shorter steps. A plain one is up to a sample out.
#[test]
fn a_switched_pair_turns_over_between_samples() {
    let play = |switched: bool, times: usize| {
        let mut c = Circuit::default();
        let (x, a) = (c.source(), c.node());
        c.capacitor(a, GROUND, 100e-9);
        c.resistor(a, GROUND, 10e3);
        if switched { c.switched(x, GROUND, 0, 0.0, 1e-3, 0.0517); } else { c.pair(x, GROUND, &[(GROUND, a, 1.0)], 1e-3, 0.0517); }
        let mut steps = Steps::<1>::new(&c, &[In::Volts(x)], &[Out::Volts(a, GROUND)], SR * times as f64).unwrap();
        let y: Vec<f64> = (0..2000 * times).map(|i| {
            steps.input(0, 0, 20.0 * (std::f64::consts::TAU * 2345.6 * i as f64 / (SR * times as f64)).sin());
            steps.process();
            steps.output(0)[0]
        }).skip(1000 * times).step_by(times).collect();
        assert!(steps.missed == 0);
        y
    };
    let (exact, mean, plain) = (play(false, 256), play(true, 1), play(false, 1));
    let far = |a: &[f64]| (a.iter().zip(&exact).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / exact.iter().map(|b| b * b).sum::<f64>()).sqrt();
    println!("{:.5} {:.5}", far(&mean), far(&plain));
    assert!(far(&mean) < 0.2 * far(&plain));
}

/// What `begins_here` kept is how every voice starts again.
#[test]
fn every_voice_begins_where_it_is_told() {
    let mut c = Circuit::default();
    let (plus, a) = (c.source(), c.node());
    c.resistor(plus, a, 10e3);
    c.capacitor(a, GROUND, 1e-6);
    c.diode(a, GROUND, 2.5e-9, 0.045);
    let mut steps = Steps::<2>::new(&c, &[In::Volts(plus)], &[Out::Volts(a, GROUND)], SR).unwrap();
    for l in 0..2 { steps.input(0, l, 9.0) }
    steps.charge(0, 0, 0.5);
    for _ in 0..96_000 { steps.process() }
    let rest = steps.output(0)[0];
    steps.begins_here();
    for l in 0..2 { steps.input(0, l, 0.0) }
    for _ in 0..5000 { steps.process() }
    assert!(steps.output(0)[1] < 0.9 * rest);
    steps.empty(1);
    for l in 0..2 { steps.input(0, l, 9.0) }
    steps.process();
    assert!((steps.output(0)[1] - rest).abs() < 1e-6 && steps.output(0)[0] < 0.95 * rest);
}

/// An op-amp that isn't ideal, four times: right and up to its speed when it is quiet, a straight slope when it is hurried, and an end to it.
#[test]
fn an_op_amp_is_slow_and_runs_out() {
    let rate = 20e6;
    let mut c = Circuit::default();
    let (x, fed, out) = (c.source(), c.node(), c.node());
    c.op_amp(x, fed, out, 1e6, 0.5e6, 10.5);
    c.resistor(out, fed, 30e3);
    c.resistor(fed, GROUND, 10e3);
    let mut steps = Steps::<1>::new(&c, &[In::Volts(x)], &[Out::Volts(out, GROUND)], rate).unwrap();
    let mut play = |volts: f64, n: usize| -> Vec<f64> { steps.input(0, 0, volts); (0..n).map(|_| { steps.process(); steps.output(0)[0] }).collect() };
    // a millivolt: four times it, by a time constant of 4 / (2 pi 1 MHz)
    let small = play(1e-3, 200);
    let tau = 4.0 / (std::f64::consts::TAU * 1e6);
    let at = (tau * rate).round() as usize - 1;
    assert!((small[199] - 4e-3).abs() < 1e-5 && (small[at] / 4e-3 - 0.632).abs() < 0.03, "{} {}", small[199], small[at]);
    // two volts: half a volt a microsecond
    let large = play(2.0, 1000);
    assert!(((large[199] - large[99]) / 5e-6 - 0.5e6).abs() < 1e3 && (large[999] - 8.0).abs() < 1e-3);
    // more than there is
    for x in [5.0, -5.0] { assert!((play(x, 2000)[1999] - x.signum() * 10.5).abs() < 0.05) }
}

/// A follower with an n-channel transistor: its source stands where the channel carries what the resistor takes.
#[test]
fn an_n_channel_follows() {
    let (most, shut) = (6e-3, 2.75);
    let mut c = Circuit::default();
    let (gate, plus, minus, source) = (c.source(), c.source(), c.source(), c.node());
    c.n_channel(gate, plus, source, most, shut);
    c.resistor(source, minus, 10e3);
    let mut steps = Steps::<1>::new(&c, &[In::Volts(gate), In::Volts(plus), In::Volts(minus)], &[Out::Volts(source, GROUND)], SR).unwrap();
    for (i, x) in [0.0, 12.0, -12.0].into_iter().enumerate() { steps.input(i, 0, x) }
    for g in [-5.0, 0.0, 5.0] {
        steps.input(0, 0, g);
        for _ in 0..30 { steps.process() }
        let s = steps.output(0)[0];
        let channel = most * (1.0 + (g - s) / shut).powi(2);
        assert!(s > g && s < g + shut && (channel - (s + 12.0) / 10e3).abs() < 1e-6 && steps.missed == 0, "{g}: {s}");
    }
}

/// A coil in a loop with a capacitor and a transistor that bends: with the least sound it is what `Circuit::build` makes of it, for the coil and its direct
/// current, and `at_rest` finds that current.
#[test]
fn a_coil_is_solved_and_starts_at_rest() {
    let mut c = Circuit::default();
    let (input, supply, a, b, k, e) = (c.source(), c.source(), c.node(), c.node(), c.node(), c.node());
    c.resistor(supply, a, 100e3);
    c.inductor(a, b, 0.5);
    c.resistor(b, GROUND, 47e3);
    c.capacitor(a, b, 10e-9);
    c.resistor(input, a, 68e3);
    c.npn(b, k, e, 1e-14, 300.0, 4.0);
    c.resistor(supply, k, 22e3);
    c.resistor(e, GROUND, 10e3);
    let (ins, outs) = ([In::Volts(input), In::Volts(supply)], [Out::Volts(a, b), Out::Volts(k, GROUND)]);
    let mut steps = Steps::<1>::at_rest(None, &c, &ins, &outs, SR, &[0.0, 9.0]).unwrap();
    let mut rest = [0.0; 2];
    for i in 0..48_000 {
        steps.process();
        let now = [steps.output(0)[0], steps.output(1)[0]];
        if i == 0 { rest = now }
        assert!(now.iter().zip(rest).all(|(a, b)| (a - b).abs() < 1e-6), "{i}: {now:?} after {rest:?}");
    }
    println!("rests at {rest:?}");
    // no volts across a coil at rest, and the transistor is on
    assert!(rest[0].abs() < 1e-6 && (1.0..8.0).contains(&rest[1]));
    // where coil and capacitor turn, what is across them is the greatest
    let turn = 1.0 / (std::f64::consts::TAU * (0.5f64 * 10e-9).sqrt());
    let loud = |hz: f64| {
        let mut steps = steps.clone();
        steps.reset();
        crate::bench::harmonics::<1>(SR, hz, 1e-3, 1.0, |x| { steps.input(0, 0, x); steps.process(); steps.output(0)[0] })[0]
    };
    let [below, at, above] = [0.8, 1.0, 1.25].map(|x| loud(2.0 * (0.5 * x * turn).round()));
    println!("{below:.2e} {at:.2e} {above:.2e} V");
    assert!(at > 5.0 * below && at > 5.0 * above && steps.missed == 0);
}

/// Also with a pair that charges its capacitor with the mean, which long steps can't have.
#[test]
fn a_switched_pair_starts_at_rest() {
    let mut c = Circuit::default();
    let (input, supply, plus, held, out) = (c.source(), c.source(), c.node(), c.node(), c.node());
    c.resistor(input, plus, 10e3);
    c.resistor(supply, plus, 47e3);
    c.resistor(plus, GROUND, 47e3);
    c.capacitor(held, GROUND, 10e-9);
    c.resistor(held, GROUND, 1e6);
    c.resistor(held, out, 10e3);
    c.capacitor(out, GROUND, 1e-6);
    c.pair(plus, held, &[(plus, GROUND, 0.01)], 1e-4, 0.0517);
    c.switched(plus, held, 0, 70.0, 1e-4, 0.0517);
    let mut steps = Steps::<1>::at_rest(None, &c, &[In::Volts(input), In::Volts(supply)], &[Out::Volts(held, GROUND), Out::Volts(plus, GROUND)], SR, &[0.0, 9.0]).unwrap();
    steps.process();
    let rest = [steps.output(0)[0], steps.output(1)[0]];
    println!("rests at {rest:?}");
    assert!((0.5..5.0).contains(&rest[0]));
    for _ in 0..96_000 { steps.process() }
    assert!((steps.output(0)[0] - rest[0]).abs() < 1e-5 && (steps.output(1)[0] - rest[1]).abs() < 1e-5, "{:?}", steps.output(0));
}

/// What `charged` reads and `charge` writes carries a sound from one circuit to another in which the capacitors have other places.
#[test]
fn volts_go_from_one_circuit_to_another() {
    let build = |turned: bool| {
        let mut c = Circuit::default();
        let (input, a, b) = (c.source(), c.node(), c.node());
        c.resistor(input, a, 1e3);
        c.resistor(a, b, 10e3);
        let mut caps = [(a, 100e-9), (b, 10e-9)];
        if turned { caps.reverse() }
        for (n, farads) in caps { c.capacitor(n, GROUND, farads) }
        c.diode(b, GROUND, 2.5e-9, 0.045);
        Steps::<2>::new(&c, &[In::Volts(input)], &[Out::Volts(b, GROUND)], SR).unwrap()
    };
    let (mut old, mut new) = (build(false), build(true));
    let mut off = 0.0f64;
    for i in 0..5000 {
        if i == 3000 { for l in 0..2 { for k in 0..2 { new.charge(1 - k, l, old.charged(k, l)) } } }
        for l in 0..2 { for s in [&mut old, &mut new] { s.input(0, l, (1.0 + l as f64) * (0.03 * i as f64).sin()) } }
        old.process();
        new.process();
        if i >= 3000 { for l in 0..2 { off = off.max((old.output(0)[l] - new.output(0)[l]).abs()) } }
    }
    assert!(off < 1e-6, "off by {off}");
}

/// A diode that a square wave switches, whose edges fall within samples: with each edge counted for its share the capacitor fills as it does with steps fifty times as fine. It has to be slow against a sample, as when in the sample an edge came isn't told.
#[test]
fn an_edge_counts_for_its_share_of_a_sample() {
    let (hz, high) = (5431.0, 0.37);
    let make = |sr: f64| {
        let mut c = Circuit::default();
        let (input, a, b) = (c.source(), c.node(), c.node());
        c.resistor(input, a, 1e3);
        c.diode(a, b, 2.5e-9, 0.045);
        c.capacitor(b, GROUND, 330e-9);
        c.resistor(b, GROUND, 47e3);
        Steps::<1>::new(&c, &[In::Volts(input)], &[Out::Volts(b, GROUND)], sr).unwrap()
    };
    // for how much of the time from `t` on, `h` long, the wave is high
    let share = |t: f64, h: f64| {
        let sum = |t: f64| { let x = t * hz; x.floor() * high + x.fract().min(high) };
        ((sum(t + h) - sum(t)) / (h * hz)).clamp(0.0, 1.0)
    };
    // 0: as `shared` does it; 1: at the voltage in the middle; 2: whole samples
    let play = |sr: f64, how: usize| -> Vec<f64> {
        let mut s = make(sr);
        let by = (sr / SR).round() as usize;
        (0..(0.02 * sr) as usize).filter_map(|i| {
            let on = share(i as f64 / sr, 1.0 / sr);
            match how {
                0 => s.shared([0], [([5.0], on), ([0.0], 1.0 - on)]),
                _ => { s.input(0, 0, if how == 1 { 5.0 * on } else { 5.0 * on.round() }); s.process() }
            }
            assert_eq!(s.missed, 0);
            (i % by == by - 1).then(|| s.output(0)[0])
        }).collect()
    };
    let is = play(50.0 * SR, 0);
    let mut last = 0.0;
    let [shared, middle, whole] = [0, 1, 2].map(|how| {
        let y = play(SR, how);
        let off = (y.iter().zip(&is).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / is.len() as f64).sqrt();
        let mean = y.iter().zip(&is).skip(is.len() / 2).map(|(a, b)| a - b).sum::<f64>() / (is.len() / 2) as f64;
        last = y[y.len() - 1];
        println!("{how}: off by {:.2} mV, on average by {:+.2}, of {last:.2} V", off * 1e3, mean * 1e3);
        (off, mean.abs())
    });
    assert!(shared.0 < 7e-3 && shared.1 < 2e-3 && shared.0 < 0.7 * middle.0.min(whole.0), "{shared:?}, {middle:?}, {whole:?}");
    // an edge between samples, or none, is what `process` does
    let (mut a, mut b) = (make(SR), make(SR));
    for i in 0..500 {
        let x = (i / 7 % 2) as f64;
        a.shared([0], [([5.0], x), ([0.0], 1.0 - x)]);
        b.input(0, 0, 5.0 * x);
        b.process();
        assert_eq!(a.output(0), b.output(0));
    }
}

/// Parts by the bunch, as the rounds work them out, against `Curve::at`: every kind but `Curve::Mean`, which has no other way.
#[test]
fn a_bunch_of_parts_is_as_each_by_itself() {
    let bunch = |curve: Curve| {
        let part = Part { curve, size: 0, slope: 0, rest: 0, solved: 0, knee: f64::INFINITY, index: Some(0) };
        Bunch::all::<1>(&[part; LANES], &[[0.0]; LANES]).remove(0)
    };
    let at = |b: &Bunch, curve: Curve, v: &Lanes| match Kind::of(curve) {
        Kind::Diode => b.diodes(v), Kind::Pair => b.pairs(v), Kind::Bent => b.bent(v), Kind::Valve => b.valves(v), Kind::Soft => b.opened(v), Kind::Mean => unreachable!(),
    };
    let valves = [Curve::Valve(0.3037, 0.4648, 1.4534), Curve::Valve(1.47, 0.0, 1.4707), Curve::Valve(0.1, 0.0, 1.0), Curve::Valve(4.0, 15.0, 1.0)];
    for curve in [Curve::Pair(0.0517), Curve::Diode(0.045), Curve::Diode(0.02585), Curve::Square(3.0), Curve::Square(-2.1), Curve::Limit(4.2)].into_iter().chain(valves) {
        let b = bunch(curve);
        for i in -1500..1500 {
            let v: Lanes = std::array::from_fn(|l| i as f64 * 4e-3 + l as f64 * 1e-3);
            let (amps, slope) = at(&b, curve, &v);
            for l in 0..LANES {
                let (a, s) = curve.at(v[l]);
                assert!((a - amps[l]).abs() <= 1e-12 * (1.0 + a.abs()) && (s - slope[l]).abs() <= 1e-12 * (1.0 / curve.volts() + s.abs()), "{curve:?} at {}: {a} {s}, {} {}", v[l], amps[l], slope[l]);
            }
        }
        // what is no number stays none
        let (v, size, mut slope, mut rest) = ([[f64::NAN; LANES]], [[1e-9; LANES]], [[0.0; LANES]], [[0.0; LANES]]);
        lines(std::slice::from_ref(&b), [&v, &size], [&mut slope, &mut rest], |_, b, v, _| at(b, curve, v));
        assert!(rest[0].iter().all(|x| x.is_nan()), "{curve:?}: {rest:?}");
    }
    // a valve far below where it opens, and far above
    for curve in valves {
        for v in [-1e9, -70.0, 90.0, 1e4] {
            let ((a, s), (amps, slope)) = (curve.at(v), at(&bunch(curve), curve, &[v; LANES]));
            assert!((a - amps[0]).abs() <= 1e-12 * a && (s - slope[0]).abs() <= 1e-12 * s, "{curve:?} at {v}: {a} {s}, {amps:?} {slope:?}");
        }
    }
}
/// A part that is still may be left where it was: the line through it is off by no more than was asked for, wherever it was and goes below that.
#[test]
fn a_still_part_conducts_next_to_nothing() {
    for (curve, size) in [(Curve::Diode(0.02585), 1e-14), (Curve::Diode(0.045), 2.5e-9), (Curve::Square(3.0), 1e-3), (Curve::Limit(4.2), 0.1), (Curve::Valve(0.3037, 0.4648, 1.4534), 1.2e-3), (Curve::Valve(4.0, 15.0, 1.0), 1.1e-3)] {
        for amperes in [1e-15, 1e-12] {
            let still = curve.still(size, amperes);
            assert!(still.is_finite());
            for (from, to) in [(0.0, 0.0), (0.0, 10.0), (10.0, 0.0), (0.01, 0.0), (3.0, 1.0)] {
                let (from, to) = (still - from, still - to);
                let (a, s) = curve.at(from);
                // a shut junction's own leak is in both, and no error
                let off = size * (a + s * (to - from) - curve.at(to).0);
                assert!(off.abs() <= 1.0001 * amperes, "{curve:?} {from} to {to}: off by {off:e} of {amperes:e}");
            }
        }
    }
}

/// Which sums a circuit needs hangs on how its parts are joined, not on their values or the sample rate, or its written code wouldn't fit any more: with a part next to not there, as
/// one that was taken out is left, some numbers come out a hair from 1 and others not.
#[test]
fn a_part_that_is_all_but_gone_changes_no_sum() {
    // a stage that amplifies by two resistors, and two diodes and a pair behind it
    let make = |out: Option<usize>, sr: f64, order: Option<&[(usize, usize)]>| {
        let is = |i: usize, value: f64| if out != Some(i) { value } else if value < 1e-3 { 1e-18 } else { 1e12 };
        let mut c = Circuit::default();
        let (input, plus, minus, high, b, last) = (c.source(), c.node(), c.node(), c.node(), c.node(), c.node());
        c.capacitor(input, plus, is(0, 22e-9));
        c.resistor(plus, GROUND, is(1, 1e6));
        c.amplifier(plus, minus, high);
        c.resistor(high, minus, is(2, 100e3));
        c.capacitor(high, minus, is(3, 100e-12));
        c.resistor(minus, GROUND, is(4, 1e3));
        // all but a wire, as one that bridges a part
        c.resistor(high, b, is(5, 0.1));
        c.diode(b, GROUND, 2.5e-9, 0.045);
        c.diode(GROUND, b, 2.5e-9, 0.045);
        c.pair(b, GROUND, &[(GROUND, b, 1.0)], 1e-6, 0.0517);
        if let Some(i @ 6..9) = out { let bend = &mut c.bends[i - 6]; (bend.curve, bend.size) = (bend.curve.gone(), 0.0) }
        c.resistor(b, last, is(9, 1.5e3));
        c.capacitor(last, GROUND, is(10, 3.3e-9));
        c.resistor(last, GROUND, is(11, 100e3));
        Steps::<2>::made(&c, &[In::Volts(input)], &[Out::Volts(last, GROUND)], sr, order).unwrap()
    };
    let order = make(None, SR, None).order;
    let stock = make(None, SR, Some(&order)).mark();
    for out in (0..12).map(Some).chain([None]) {
        for sr in [44.1e3, 48e3, 88.2e3, 96e3, 192e3, 384e3] { assert_eq!(make(out, sr, Some(&order)).mark(), stock, "part {out:?} out, at {sr} Hz") }
    }
}

/// A list whose long sums are added up in pairs gives the same numbers in as many steps, and what is read elsewhere stays where it was.
#[test]
fn sums_in_pairs_give_the_same() {
    let mut noise = Noise::new(5);
    let mut longer = 0;
    for _ in 0..500 {
        let mut chance = |n: usize| ((0.5 + 0.4999 * noise.next() as f64) * n as f64) as usize;
        let (given, steps) = (6, 24);
        // mostly each goes on from the last, as a sum of many parts does
        let list: Vec<Step> = (given..given + steps).map(|d| {
            let mut of = |last: usize| if last > given && chance(5) != 0 { last as Reg - 1 } else { chance(d) as Reg };
            let (a, b, c) = (of(d), of(0), of(0));
            let d = d as Reg;
            match chance(7) { 0 => Step::Mul(d, a, b), 1 => Step::Add(d, a, b), 2 => Step::Sub(d, a, b), 3 => Step::Sub(d, b, a), 4 => Step::More(d, a, b, c), _ => Step::Less(d, a, b, c) }
        }).collect();
        let kept: Vec<bool> = (0..given + steps).map(|r| r + 1 == given + steps || chance(8) == 0).collect();
        let pairs = paired(&list, &kept);
        let [was, is] = [&list, &pairs].map(|list| {
            let mut r: Vec<[f64; 1]> = (0..given + steps).map(|i| [if i < given { 1.0 + 0.1 * i as f64 } else { f64::NAN }]).collect();
            walk(list, &mut r);
            r
        });
        assert_eq!(list.len(), pairs.len());
        for i in (0..given + steps).filter(|i| kept[*i]) { assert!((was[i][0] - is[i][0]).abs() <= 1e-9 * (1.0 + was.iter().flatten().fold(0.0, |a: f64, x| a.max(x.abs()))), "{i}: {} {}", was[i][0], is[i][0]) }
        let [was, is] = [&list, &pairs].map(|l| ready(l, given + steps).1);
        longer += (is > was) as usize;
    }
    assert!(longer == 0, "{longer} lists take longer");
}

/// An order of divisors that the search for quick code may find gives what the solver's own order gives, at every host's rate, and its rounds are no longer.
#[cfg(debug_assertions)]
#[test]
fn a_quick_order_gives_the_same() {
    let mut quicker = 0;
    for seed in (1..40).step_by(2) {
        let (c, input, out) = by_chance(seed);
        let ends = (&[In::Volts(input)], &[Out::Volts(out, GROUND)]);
        // where there is a sound one
        let Some(found) = Steps::<1>::searched(&[Arc::new((c.clone(), ends.0.to_vec(), ends.1.to_vec(), SR))], SR) else { continue };
        let chain = |s: &Steps<1>| ready(&s.round, s.r.len()).1;
        quicker += (chain(&found) < chain(&Steps::made(&c, ends.0, ends.1, SR, Some(&[])).unwrap())) as usize;
        for rate in [16e3, SR, 1.5e6] {
            let [mut own, mut quick] = [&[][..], &found.order].map(|order| Steps::<1>::made(&c, ends.0, ends.1, rate, Some(order)).expect("sound at every rate"));
            let (mut noise, mut odd) = (Noise::new(seed + 1000), 0);
            for i in 0..1000 {
                let x = noise.next() as f64 * if i / 200 % 2 == 0 { 10.0 } else { 0.5 };
                let y = [&mut own, &mut quick].map(|s| { s.input(0, 0, x); s.process(); s.output(0)[0] });
                // as above
                odd += ((y[0] - y[1]).abs() > 1e-5) as usize;
            }
            assert!(odd <= 5 && quick.missed <= own.missed, "circuit {seed} at {rate} Hz: {odd} samples differ, {} missed for {}", quick.missed, own.missed);
        }
    }
    assert!(quicker >= 10, "{quicker}");
}

/// The quickest order of all may have a divisor that comes near 0 with a knob at its end. The test of a code would say so, and the search takes another.
#[cfg(debug_assertions)]
#[test]
fn an_order_that_is_not_sound_is_not_taken() {
    let mut near = 0;
    for seed in [1, 3, 11, 43, 55, 77, 89] {
        let (c, input, out) = by_chance(seed);
        let (ins, outs) = (vec![In::Volts(input)], vec![Out::Volts(out, GROUND)]);
        let all = (0..60).filter_map(|chance| Steps::<1>::made_by(&c, &ins, &outs, SR, Some(&[]), &mut Taking { chance, ..Taking::default() }));
        let quickest = all.min_by(|a, b| a.score().total_cmp(&b.score())).unwrap();
        near += (quickest.soundness().1[0] < MARGIN) as usize;
        let found = Steps::<1>::searched(&[Arc::new((c, ins, outs, SR))], SR).unwrap().soundness().1;
        assert!(found[0] >= MARGIN, "circuit {seed}: {found:?}");
    }
    assert!(near >= 5, "{near} of the quickest: no test of the search");
}
/// A knob that turns a divisor's sign over is as bad: in between it is 0, however large it is at both ends. Here an amplifier gives a node back what 10 k takes from it, and the knob
/// takes more than that, or less.
#[cfg(debug_assertions)]
#[test]
fn an_order_whose_divisor_turns_over_is_not_sound() {
    let made = |ends: [f64; 2]| {
        let (c, ins, outs) = fed_back(0.0, 1e-4, &[(1.0, ends)]);
        let sound = Steps::<1>::new(&c, &ins, &outs, SR).unwrap().soundness();
        // and then there is none to be found
        (sound.1, Steps::<1>::searched(&[sound.0], SR).is_some())
    };
    let [anywhere, above] = [[1e-12, 10.0], [1e-2, 2e-4]].map(made);
    assert!(anywhere.0[1] < 0.0 && !anywhere.1, "{anywhere:?}");
    assert!(above.0[1] >= MARGIN && above.0[0] >= MARGIN && above.1, "{above:?}");
}
/// A node that an amplifier gives `back` siemens back, and from which a megohm takes some. Each knob takes some too (1), or gives (-1), between these siemens, and is drawn with 1 mS or the nearest to it.
#[cfg(debug_assertions)]
fn fed_back(farads: f64, back: f64, knobs: &[(f64, [f64; 2])]) -> Drawing {
    let mut c = Circuit::default();
    let (input, x, half, twice) = (c.source(), c.node(), c.node(), c.node());
    c.resistor(input, x, 1e6);
    c.resistor(x, twice, 1.0 / back);
    c.amplifier(x, half, twice);
    c.resistor(twice, half, 1e4);
    c.resistor(half, GROUND, 1e4);
    c.capacitor(x, GROUND, farads);
    for (takes, ends) in knobs {
        let knob = c.swept(x, if *takes > 0.0 { GROUND } else { twice }, 1e3);
        c.goes(knob, *ends);
    }
    (c, vec![In::Volts(input)], vec![Out::Volts(x, GROUND)])
}
#[cfg(debug_assertions)]
type Drawing = (Circuit, Vec<In>, Vec<Out>);
/// As if code had been written for it with this order, or with the solver's own: that code is never played.
#[cfg(debug_assertions)]
fn as_written((c, ins, outs): &Drawing, order: Option<&[(usize, usize)]>, quicker: f64) -> impl Fn(f64) -> Steps<1> {
    let never: fn(&mut [[f64; 1]]) = |_| panic!("this is never played");
    let first = Steps::<1>::made(c, ins, outs, SR, Some(order.unwrap_or(&[]))).unwrap();
    let written = Written { mark: first.mark(), order: first.order.clone().leak(), lists: [never; 4], shape: first.shape(), play: |_| panic!("this is never played") };
    move |rate| Steps::by(written, c, ins, outs, quicker * rate).unwrap()
}
/// Why the test of a code that fits the first of these refuses it, or nothing.
#[cfg(debug_assertions)]
fn refusal<const K: usize>(makes: [impl Fn(f64) -> Steps<1>; K]) -> String {
    use crate::bench;
    static FILES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let file = std::env::temp_dir().join(format!("steps-code-{}-{}.rs", std::process::id(), FILES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let name = file.to_str().unwrap();
    std::fs::write(&file, bench::code(name, "here", &makes[0](SR))).unwrap();
    let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| bench::code_is_current_for(name, "here", makes)));
    std::fs::remove_file(&file).unwrap();
    found.err().map_or(String::new(), |e| *e.downcast::<String>().unwrap())
}
/// The test of a code refuses a circuit in which a divisor goes through 0 on a knob's way, whichever of them has to be turned for that, and lets a sound one by.
#[cfg(debug_assertions)]
#[test]
fn code_that_is_not_sound_is_refused() {
    let why = |farads, back, knobs: &[(f64, [f64; 2])], quicker| refusal([as_written(&fed_back(farads, back, knobs), None, quicker)]);
    let near = "comes too near 0";
    let (sound, low) = ((1.0, [2e-4, 1e-2]), (1.0, [4e-5, 1e-2]));
    assert_eq!(why(0.0, 1e-4, &[sound], 1.0), "");
    assert!(why(0.0, 1e-4, &[low], 1.0).contains(near));
    // two that only together take too little
    assert!(why(0.0, 1e-4, &[low, low], 1.0).contains(near));
    // one takes and one gives: both down or both up is sound, one alone isn't
    let (takes, gives) = ((1.0, [1e-4, 3e-3]), (-1.0, [1e-5, 5e-4]));
    assert!(why(0.0, 1e-5, &[takes, gives], 1.0).contains(near));
    // far lower than what a knob that is drawn open counts as
    assert!(why(0.0, 1.5e-6, &[(1.0, [1e-9, 1e-2])], 1.0).contains(near));
    // a capacitor takes enough where the circuit always goes 8 times as fast as others, and too little where it doesn't
    assert!(why(2e-9, 1e-4, &[low], 1.0).contains(near));
    assert_eq!(why(2e-9, 1e-4, &[low], 8.0), "");
}
/// Not only the first of the circuits that share a code.
#[cfg(debug_assertions)]
#[test]
fn every_circuit_of_a_code_is_tested() {
    let all = [&[(1.0, [2e-4, 1e-2])][..], &[(1.0, [4e-5, 1e-2])], &[(-1.0, [1e-5, 2e-5])]].map(|knobs| fed_back(0.0, 1e-4, knobs));
    let [sound, low, other] = all.each_ref().map(|c| as_written(c, None, 1.0));
    let (sound, low, other): (&dyn Fn(f64) -> _, &dyn Fn(f64) -> _, &dyn Fn(f64) -> _) = (&sound, &low, &other);
    assert_eq!(refusal([sound, sound]), "");
    assert!(refusal([sound, low]).contains("comes too near 0"));
    assert!(refusal([sound, other]).contains("is old"));
}
/// An order is refused where another is sound in the same circuit: the quickest of some circuits has a divisor that comes near 0 with the knob at its end.
#[cfg(debug_assertions)]
#[test]
fn a_bad_order_is_refused() {
    let mut refused = 0;
    for seed in [1, 3, 11, 43, 55, 77, 89] {
        let (c, input, out) = by_chance(seed);
        let it = (c, vec![In::Volts(input)], vec![Out::Volts(out, GROUND)]);
        let all = (0..60).filter_map(|chance| Steps::<1>::made_by(&it.0, &it.1, &it.2, SR, Some(&[]), &mut Taking { chance, ..Taking::default() }));
        let quickest = all.min_by(|a, b| a.score().total_cmp(&b.score())).unwrap().order;
        let found = Steps::<1>::searched(&[Arc::new((it.0.clone(), it.1.clone(), it.2.clone(), SR))], SR).unwrap().order;
        refused += refusal([as_written(&it, Some(&quickest), 1.0)]).contains("comes too near 0") as usize;
        assert_eq!(refusal([as_written(&it, Some(&found), 1.0)]), "", "circuit {seed}");
    }
    assert!(refused >= 5, "{refused}");
}
/// An order that was sound when it was written is not taken once one of its divisors is a millionth of what could be taken in its place: answers were hundreds of volts off by then.
#[test]
fn an_order_that_a_part_made_unsound_is_not_taken() {
    let fits = |ohms: f64| {
        let mut c = Circuit::default();
        let (input, base, out) = (c.source(), c.node(), c.node());
        c.resistor(input, base, ohms);
        c.transistors.push((base, out, GROUND, 1.0));
        c.resistor(out, GROUND, 1e3);
        c.resistor(out, base, ohms);
        Steps::<1>::made(&c, &[In::Volts(input)], &[Out::Volts(out, GROUND)], SR, Some(&[(input, input), (base, base), (out, out)])).is_some()
    };
    assert_eq!([1e3, 1e4, 2e6, 1e8].map(fits), [true, true, false, false]);
}
/// A voice that used up its rounds has as many again after a reset as a new one.
#[test]
fn a_reset_gives_a_voice_its_rounds_back() {
    let (c, input, out) = everything();
    let mut steps = Steps::<2>::new(&c, &[In::Volts(input)], &[Out::Volts(out, GROUND)], SR).unwrap();
    let new = steps.breath.map(Breath::rounds);
    for _ in 0..8 { for voice in 0..2 { steps.input(0, voice, f64::NAN) } steps.process() }
    assert!(steps.breath.iter().zip(new).all(|(b, new)| b.rounds() < new), "it takes as many rounds as before");
    steps.reset();
    assert_eq!(steps.breath.map(Breath::rounds), new);
}
/// `Circuit::goes` holds.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "is said to go from")]
fn a_part_moves_no_further_than_was_said() {
    let mut c = Circuit::default();
    let (input, x) = (c.source(), c.node());
    c.resistor(input, x, 1e3);
    let knob = c.swept(x, GROUND, 1e3);
    c.goes(knob, [1e-4, 1e-3]);
    Steps::<1>::new(&c, &[In::Volts(input)], &[Out::Volts(x, GROUND)], SR).unwrap().size(knob, 0, 2e-3);
}
/// Nor does one that bends move at all where nobody said how far, in a circuit that is played by written code.
#[cfg(debug_assertions)]
#[test]
fn a_part_that_moves_has_a_range() {
    let moved = |ends: Option<[f64; 2]>, size: f64| {
        let (mut c, ins, outs) = fed_back(0.0, 1e-4, &[(1.0, [2e-4, 1e-2])]);
        let pair = c.pair(1, GROUND, &[(1, GROUND, 1.0)], 1e-4, 0.0517);
        if let Some(ends) = ends { c.goes(pair, ends) }
        let mut it = as_written(&(c, ins, outs), None, 1.0)(SR);
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| it.size(pair, 0, size))).is_ok()
    };
    assert_eq!([1e-4, 2e-4].map(|size| moved(None, size)), [true, false]);
    assert_eq!([0.0, 1e-5, 2e-4, 3e-4].map(|size| moved(Some([1e-5, 2e-4]), size)), [true, true, true, false]);
}

/// A coil's ends always move together, so most of what one end does to another part cancels what the other does. The sums are the same ones at every rate, though there the last digit isn't.
#[test]
fn what_cancels_is_gone_at_every_rate() {
    let mut c = Circuit::default();
    let x = c.source();
    let [core, a, b, d, e, held, load] = std::array::from_fn(|_| c.node());
    let coils = [(a, b, 1.0, 200.0), (d, e, 0.5, 25.0), (held, load, 0.2, 50.0)];
    for (from, to, turns, ohms) in coils {
        c.resistor(from, to, ohms);
        c.resistor(core, GROUND, ohms / (turns * turns));
        for (by, out, g) in [(core, from, -1.0), (core, to, 1.0), (from, core, -1.0), (to, core, 1.0)] { c.transistors.push((by, out, GROUND, g * turns / ohms)) }
    }
    c.inductor(core, GROUND, 15.0);
    c.resistor(x, a, 1234.0);
    c.resistor(b, GROUND, 2700.0);
    c.resistor(held, GROUND, 560.0);
    c.resistor(load, GROUND, 560.0);
    c.resistor(d, GROUND, 1e9);
    for end in [d, e] { c.capacitor(end, GROUND, 40e-12) }
    c.diode(d, e, 1e-9, 0.05);
    let marks: std::collections::BTreeSet<u64> = (0..400).map(|i| Steps::<1>::new(&c, &[In::Volts(x)], &[Out::Volts(e, GROUND)], 16e3 * 1.01f64.powi(i)).unwrap().mark()).collect();
    assert_eq!(marks.len(), 1);
}
/// Two voices that ask the same get one answer, and it is the one that each would have got by itself. And what is left out changes nothing that counts. Without `saves_rounds` each voice costs its own rounds.
#[test]
fn the_slow_way_saves_what_it_can() {
    let (mut strayed, mut rounds, mut apart, mut odd, mut samples) = ([0; 4], [0; 4], 0.0f64, 0, 0);
    for seed in (1..800).step_by(2) {
        let (c, input, out) = by_chance(seed);
        let mut alone = Steps::<1>::new(&c, &[In::Volts(input)], &[Out::Volts(out, GROUND)], SR).unwrap();
        let mut two = Steps::<2>::new(&c, &[In::Volts(input)], &[Out::Volts(out, GROUND)], SR).unwrap();
        let mut narrow = alone.clone();
        narrow.saves_rounds();
        let mut both = two.clone();
        two.saves_rounds();
        let mut noise = Noise::new(seed + 1000);
        for i in 0..1500 {
            // the second voice differs for a while, and is then the same again once both have been emptied
            let x = noise.next() as f64 * 10.0;
            let apart_now = (500..700).contains(&i);
            if i == 700 { for l in 0..2 { two.empty(l); both.empty(l) } alone.empty(0); narrow.empty(0) }
            for l in 0..2 { for t in [&mut two, &mut both] { t.input(0, l, if l == 1 && apart_now { 0.5 * x } else { x }) } }
            alone.input(0, 0, x);
            narrow.input(0, 0, x);
            two.process(); both.process(); alone.process(); narrow.process();
            let y = [two.output(0)[0], two.output(0)[1], alone.output(0)[0], narrow.output(0)[0]];
            assert_eq!(y[0].to_bits(), y[3].to_bits(), "{seed} at {i}");
            assert!(apart_now || y[1].to_bits() == y[3].to_bits(), "{seed} at {i}: {y:?}");
            let off = (y[3] - y[2]).abs();
            // a circuit with a memory may fall to another side
            if off > 1e-6 { odd += 1 } else { apart = apart.max(off) }
        }
        samples += 1500;
        for (k, (s, r)) in [(two.strayed, two.slow_rounds), (alone.strayed, alone.slow_rounds), (narrow.strayed, narrow.slow_rounds), (both.strayed, both.slow_rounds)].into_iter().enumerate() { strayed[k] += s; rounds[k] += r }
    }
    println!("of {samples} samples strayed: two voices that save, one that doesn't, one that does, two that don't {strayed:?}, in {rounds:?} rounds; the last at most {apart:.1e} V from the one before, and elsewhere in {odd}");
    assert!(strayed[1] > 100 && odd <= samples / 1000);
    assert!(rounds[0] < rounds[2] * 14 / 10, "only what differs is asked twice");
    assert!(rounds[3] > rounds[1] * 17 / 10, "each asks for itself where nothing is saved");
}
/// One answer serves two voices only if nothing differs that the slow way goes by: the inputs, the states, where the parts stood, a swept and another part's size, and the rounds that are left.
/// Here the second voice becomes the first one to the last bit, but for one thing that the slow way goes by. Each voice has to play what it plays in a `Steps` of its own.
#[test]
fn one_answer_serves_both_only_if_nothing_differs() {
    let (mut strayed, mut wrong) = ([0usize; 8], [0usize; 8]);
    for seed in (1..800).step_by(2) {
        let (c, input, out) = by_chance(seed);
        let ends = (&[In::Volts(input)], &[Out::Volts(out, GROUND)]);
        let mut two = Steps::<2>::new(&c, ends.0, ends.1, SR).unwrap();
        let mut one = Steps::<1>::new(&c, ends.0, ends.1, SR).unwrap();
        two.saves_rounds();
        one.saves_rounds();
        let mut own = [one.clone(), one];
        let mut noise = Noise::new(seed + 1000);
        let mut dice = Noise::new(seed + 5000);
        let swept = (0..c.bends.len()).find(|i| two.sizes[*i].1).unwrap();
        let bending = (0..c.bends.len()).find(|i| !two.sizes[*i].1).unwrap();
        for i in 0..1500 {
            let x = noise.next() as f64 * if i / 200 % 2 == 0 { 10.0 } else { 3.0 };
            let mut xs = [x; 2];
            let ohms = 1e3 * (5.0 * (0.5 + 0.5 * (i as f64 * 0.01).sin())).exp();
            for l in 0..2 { two.size(swept, l, 1.0 / ohms); own[l].size(swept, 0, 1.0 / ohms) }
            // 0: as they come, apart or not; 1: all the same; 2..: but for one
            let what = if i % 3 == 0 { 1 + ((0.5 + 0.499 * dice.next()) * 7.0) as usize } else { 0 };
            let size = c.bends[bending].size;
            for l in 0..2 { two.size(bending, l, size); own[l].size(bending, 0, size) }
            if what == 0 { if dice.next() > 0.6 { xs[1] *= 0.9 } } else {
                for r in &mut two.r { r[1] = r[0] }
                for x in two.v.iter_mut().chain(&mut two.before).chain(&mut two.gone).chain(&mut two.more).chain(&mut two.told) { x[1] = x[0] }
                (two.breath[1], two.silent[1], two.odd[1]) = (two.breath[0], two.silent[0], two.odd[0]);
                own[1] = own[0].clone();
                match what {
                    2 => xs[1] *= 1.5,
                    3 => for k in 0..two.states.len() { let (s, t) = (two.states[k].0 as usize, own[1].states[k].0 as usize); two.r[s][1] *= 1.2; own[1].r[t][0] *= 1.2 },
                    4 => for k in (0..c.bends.len()).filter(|k| !two.sizes[*k].1).collect::<Vec<_>>() {
                        let (a, b) = (two.parts.iter().position(|p| p.index == Some(k)).unwrap(), own[1].parts.iter().position(|p| p.index == Some(k)).unwrap());
                        two.before[a][1] += 0.3; own[1].before[b][0] += 0.3;
                    },
                    5 => { two.size(swept, 1, 3.0 / ohms); own[1].size(swept, 0, 3.0 / ohms) }
                    6 => { two.size(bending, 1, 2.0 * size); own[1].size(bending, 0, 2.0 * size) }
                    7 => { two.breath[1].spent(390); own[1].breath[0].spent(390) }
                    _ => {}
                }
            }
            let was = two.strayed;
            for l in 0..2 { two.input(0, l, xs[l]); own[l].input(0, 0, xs[l]) }
            two.process();
            for o in &mut own { o.process() }
            let same = (0..2).all(|l| two.output(0)[l].to_bits() == own[l].output(0)[0].to_bits() && two.breath[l] == own[l].breath[0] && two.states.iter().zip(&own[l].states).all(|(a, b)| two.r[a.0 as usize][l].to_bits() == own[l].r[b.0 as usize][0].to_bits()));
            if two.strayed == was + 2 { strayed[what] += 1 }
            if !same { wrong[what] += 1; for l in 0..2 { two.empty(l); own[l].empty(0); two.breath[l] = Breath::default(); own[l].breath[0] = Breath::default() } }
        }
    }
    println!("both strayed, by what differed (as they come; nothing; inputs; states; where the parts stood; a swept size; another size; rounds left): {strayed:?}; of these not as alone: {wrong:?}");
    assert!(strayed.iter().all(|n| *n > 20), "{strayed:?}");
    assert_eq!(wrong, [0; 8]);
}
/// What a `damped` capacitor is for. A switch shorts it to a source that jumps, and lets it go: nothing of the jump is left, as with an `emptied` one, where the trapezoidal rule has all of it
/// still swinging. And a coil rings on through it, which `emptied` ends.
#[test]
fn a_damped_capacitor_neither_swings_nor_stops_what_rings() {
    let rule = |c: &mut Circuit, a: Node, b: Node, how: usize| match how { 0 => {}, 1 => c.emptied(a, b), _ => c.damped(a, b) };
    let left = [0, 1, 2].map(|how| {
        let mut c = Circuit::default();
        let (source, a) = (c.source(), c.node());
        c.capacitor(source, a, 10e-9);
        let switch = c.swept(a, GROUND, 1.0);
        rule(&mut c, a, source, how);
        let mut s = Steps::<1>::new(&c, &[In::Volts(source)], &[Out::Volts(a, GROUND)], SR).unwrap();
        for i in 0..30 {
            s.input(0, 0, if i < 10 { 0.0 } else { 1.0 });
            if i == 25 { s.size(switch, 0, 1e-6) }
            s.process();
        }
        s.output(0)[0].abs()
    });
    // at a twentieth of the sample rate
    let rings = [0, 1, 2].map(|how| {
        let mut c = Circuit::default();
        let a = c.node();
        c.resistor(a, GROUND, 1e6);
        c.capacitor(a, GROUND, 11e-9);
        c.inductor(a, GROUND, 0.1);
        rule(&mut c, a, GROUND, how);
        let mut s = Steps::<1>::new(&c, &[In::Amps(a)], &[Out::Volts(a, GROUND)], SR).unwrap();
        let play = |s: &mut Steps<1>| -> Vec<f64> { (0..420).map(|i| { s.input(0, 0, if i < 10 { 1e-3 } else { 0.0 }); s.process(); s.output(0)[0] }).collect() };
        let y = play(&mut s);
        s.reset();
        assert_eq!(y, play(&mut s), "after a reset it starts as at first");
        let loud = |y: &[f64]| 10.0 * y.iter().map(|x| x * x).sum::<f64>().log10();
        loud(&y[20..220]) - loud(&y[220..])
    });
    println!("left of 1 V: {left:.5?}; the coil falls in 200 samples by {rings:.2?} dB");
    assert!(left[0] > 0.5 && left[1] < 1e-3 && left[2] < 1e-3, "{left:?}");
    assert!(rings[0] < 1.0 && rings[1] > 30.0 && rings[2] < 0.1 * rings[1], "{rings:?}");
}
/// `shared` begins each of its ways where the sample began, and knows nothing of where a `damped` capacitor stood the sample before.
#[test]
#[should_panic(expected = "no `damped` capacitors")]
fn a_shared_sample_has_no_damped_capacitors() {
    let mut c = Circuit::default();
    let (source, a) = (c.source(), c.node());
    c.resistor(source, a, 1e3);
    c.capacitor(a, GROUND, 10e-9);
    c.damped(a, GROUND);
    Steps::<1>::new(&c, &[In::Volts(source)], &[Out::Volts(a, GROUND)], SR).unwrap().shared([0], [([5.0], 1.0)]);
}
