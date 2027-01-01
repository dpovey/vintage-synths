use super::*;
use crate::Noise;

const SR: f64 = 96000.0;

#[test]
fn without_bending_parts_it_is_what_build_gives() {
    let mut c = Circuit::default();
    let (input, a, minus, mid, out) = (c.source(), c.node(), c.node(), c.node(), c.node());
    c.resistor(input, a, 10e3);
    c.resistor(a, GROUND, 220.0);
    c.amplifier(a, minus, out);
    c.resistor(minus, out, 1e6);
    c.capacitor(minus, mid, 15e-9);
    c.resistor(mid, GROUND, 20e3);
    c.capacitor(mid, out, 15e-9);
    let mut old = c.build([input], [out, a], SR);
    let mut new = Module::<2, 0, 1, 0, 2>::new(&c, [In::Volts(input)], [], [Out::Volts(out, GROUND), Out::Volts(a, GROUND)], SR);
    for i in 0..20_000 {
        let x = if i < 96 { 5.0 } else { 0.0 };
        let (a, b) = (old.process([x as f32]), new.process([x]));
        assert!((0..2).all(|i| (a[i] as f64 - b[i]).abs() < 2e-5), "{i}: {a:?} {b:?}");
    }
}

#[test]
fn a_diode_takes_the_current_that_its_equation_says() {
    let (ohms, amps, volts) = (2200.0, 2.5e-9, 0.045);
    let mut c = Circuit::default();
    let (input, a) = (c.source(), c.node());
    c.resistor(input, a, ohms);
    c.diode(a, GROUND, amps, volts);
    let mut m = Module::<0, 1, 1, 0, 2>::new(&c, [In::Volts(input)], [], [Out::Volts(a, GROUND), Out::Amps(input)], SR);
    for x in [0.0, 0.3, 5.0, -5.0, 100.0, 0.6, -100.0, 12.0] {
        let [v, i] = m.process([x]);
        let (mut low, mut high) = (-200.0f64, 200.0f64);
        for _ in 0..200 {
            let v = 0.5 * (low + high);
            if (x - v) / ohms > amps * ((v / volts).exp() - 1.0) { low = v } else { high = v }
        }
        assert!((v - low).abs() < 1e-6 && (i - (x - low) / ohms).abs() < 1e-9, "{x}: {v} for {low}, {i}");
    }
}

/// Well open it is the resistor that the square law says, the same for both signs, and where it shuts it still lets a little through.
#[test]
fn a_soft_channel_is_a_resistor_that_its_gate_sets() {
    let (amperes, shut, ohms) = (1.25e-3, 2.0, 1000.0);
    // a p-channel one shuts with its gate above the source, the other kind with its gate below
    for (way, kind) in [(1.0, Circuit::soft_p_channel as fn(&mut Circuit, Node, Node, Node, f64, f64) -> [Which; 2]), (-1.0, Circuit::soft_n_channel)] {
        let mut c = Circuit::default();
        let (input, gate, x) = (c.source(), c.source(), c.node());
        c.resistor(input, x, ohms);
        kind(&mut c, gate, x, GROUND, amperes, shut);
        let mut m = Module::<0, 2, 2, 0, 1>::new(&c, [In::Volts(input), In::Volts(gate)], [], [Out::Volts(x, GROUND)], SR);
        let mut siemens = |volts: f64, gate: f64| { let [x] = m.process([volts, way * gate]); (volts - x) / ohms / x };
        for gate in [0.0, 0.5, 1.0, 1.5] {
            let says = 2.0 * amperes * (shut - gate);
            for volts in [1e-3, -1e-3] { let is = siemens(volts, gate); assert!((is / says - 1.0).abs() < 2e-3, "gate at {gate}: {is:.3e} for {says:.3e}") }
        }
        let (at, above) = (siemens(1e-3, shut), siemens(1e-3, shut + 1.0));
        assert!(at > 1e-5 && at < 2e-4 && above < 1e-9, "{at:.2e} {above:.2e}");
        // with more volts across it, it bends as the square law does, the other way for the other kind
        let is = siemens(way * 2.0, 0.0) / siemens(way * -2.0, 0.0);
        assert!(is > 1.05, "{is}");
    }
}
#[test]
fn a_zener_holds_its_volts() {
    let mut c = Circuit::default();
    let (input, x) = (c.source(), c.node());
    c.resistor(input, x, 1000.0);
    c.zener(x, GROUND, 6.8, 5e-3);
    let mut m = Module::<0, 1, 1, 0, 1>::new(&c, [In::Volts(input)], [], [Out::Volts(x, GROUND)], SR);
    // at its own 5 mA it stands at its volts, and below them nothing flows
    for (volts, want) in [(11.8, 6.8), (3.0, 3.0), (-3.0, -3.0)] { let [x] = m.process([volts]); assert!((x - want).abs() < 1e-3, "{x} for {want}") }
}

/// A pulse that fills a capacitor through a diode in 2 us, a fifth of a sample: the trapezoidal rule goes past the pulse's top and the diode keeps it, unless
/// the capacitor is `emptied` (F-746).
#[test]
fn a_capacitor_that_a_diode_fills_at_once_must_be_emptied() {
    let filled = |emptied| {
        let mut c = Circuit::default();
        let (input, a, top) = (c.source(), c.node(), c.node());
        c.resistor(input, a, 100.0);
        c.diode(a, top, 2.5e-9, 0.045);
        c.capacitor(top, GROUND, 0.02e-6);
        c.resistor(top, GROUND, 1e9);
        if emptied { c.emptied(top, GROUND) }
        let mut m = Module::<1, 1, 1, 0, 1>::new(&c, [In::Volts(input)], [], [Out::Volts(top, GROUND)], SR);
        (0..200).map(|i| m.process([if (10..106).contains(&i) { 14.0 } else { 0.0 }])[0]).last().unwrap()
    };
    let (kept, right) = (filled(false), filled(true));
    assert!(kept > 15.0 && (13.2..14.0).contains(&right), "{kept} {right}");
}

/// Its three currents against its equations, from shut, over working, to pulled down as far as it goes.
#[test]
fn a_transistor_obeys_its_equations_and_saturates() {
    let (amps, gain, reverse, vt) = (1e-14, 300.0, 4.0, 0.02585);
    let mut c = Circuit::default();
    let (supply, drive, base, collector, emitter) = (c.source(), c.source(), c.node(), c.node(), c.node());
    c.resistor(supply, collector, 20e3);
    c.resistor(drive, base, 100e3);
    c.resistor(emitter, GROUND, 100.0);
    c.npn(base, collector, emitter, amps, gain, reverse);
    let mut m = Module::<0, 2, 2, 0, 5>::new(&c, [In::Volts(supply), In::Volts(drive)], [],
        [Out::Volts(base, GROUND), Out::Volts(collector, GROUND), Out::Volts(emitter, GROUND), Out::Amps(supply), Out::Amps(drive)], SR);
    let mut lowest = f64::MAX;
    for supply in [0.05, 0.5, 5.0, 15.0] {
        for drive in [-5.0, 0.0, 0.5, 0.65, 0.7, 1.0, 5.0, 15.0] {
            for _ in 0..3 { m.process([supply, drive]); }
            let [b, c, e, ic, ib] = m.process([supply, drive]);
            let (f, r) = (amps * (((b - e) / vt).exp() - 1.0), amps * (((b - c) / vt).exp() - 1.0));
            let (jc, jb) = (f - r * (1.0 + 1.0 / reverse), f / gain + r / reverse);
            assert!((ic - jc).abs() < 1e-3 * ic.abs() + 1e-10 && (ib - jb).abs() < 1e-3 * ib.abs() + 1e-10, "{supply} {drive}: {ic} {jc}, {ib} {jb}");
            assert!((e - 100.0 * (ic + ib)).abs() < 1e-9);
            if supply == 15.0 { lowest = lowest.min(c - e) }
        }
    }
    assert!((0.01..0.2).contains(&lowest), "{lowest}");
}

/// Everything the other way round.
#[test]
fn a_pnp_transistor_mirrors_an_npn() {
    let build = |pnp: bool| {
        let mut c = Circuit::default();
        let (supply, drive, base, collector, emitter) = (c.source(), c.source(), c.node(), c.node(), c.node());
        c.resistor(supply, collector, 20e3);
        c.resistor(drive, base, 100e3);
        c.resistor(emitter, GROUND, 100.0);
        if pnp { c.pnp(base, collector, emitter, 1e-14, 300.0, 4.0) } else { c.npn(base, collector, emitter, 1e-14, 300.0, 4.0) };
        Module::<0, 2, 2, 0, 3>::new(&c, [In::Volts(supply), In::Volts(drive)], [], [base, collector, emitter].map(|n| Out::Volts(n, GROUND)), SR)
    };
    let (mut npn, mut pnp) = (build(false), build(true));
    for supply in [-1.0, 0.05, 5.0, 15.0] {
        for drive in [-5.0, 0.6, 1.0, 15.0] {
            for _ in 0..3 { npn.process([supply, drive]); pnp.process([-supply, -drive]); }
            let (n, p) = (npn.process([supply, drive]), pnp.process([-supply, -drive]));
            for (n, p) in n.iter().zip(p) { assert!((n + p).abs() < 1e-6, "{supply} {drive}: {n} {p}") }
        }
    }
}

/// After `settle` a module gives what a new one does.
#[test]
fn a_settled_module_is_as_new() {
    let mut c = Circuit::default();
    let input = c.source();
    let a = stages(&mut c, input);
    let out = loads(&mut c, a);
    let new = Module::<3, 4, 1, 0, 1>::new(&c, [In::Volts(input)], [], [Out::Volts(out, GROUND)], SR);
    let (mut used, mut fresh, mut noise) = (new.clone(), new, Noise::new(3));
    for _ in 0..1000 { used.process([5.0 * noise.next() as f64]); }
    used.settle();
    for _ in 0..1000 {
        let x = [5.0 * noise.next() as f64];
        assert_eq!(used.process(x), fresh.process(x));
    }
}

/// What a supply has charged stays charged, by `settle` and when the solver has given up.
#[test]
fn a_module_begins_again_where_it_was_told_to() {
    let mut c = Circuit::default();
    let input = c.source();
    let a = stages(&mut c, input);
    let out = loads(&mut c, a);
    let mut m = Module::<3, 4, 1, 0, 1>::new(&c, [In::Volts(input)], [], [Out::Volts(out, GROUND)], SR);
    for i in 0..3 { m.charge(i, 1e-6 * (i + 1) as f64) }
    let first = m.s;
    m.begins_here();
    for _ in 0..100 { m.process([2.0]); }
    assert!(m.s != first);
    m.settle();
    assert_eq!(m.s, first);
    for _ in 0..100 { m.process([2.0]); }
    for _ in 0..STUCK { m.give_up() }
    assert_eq!(m.s, first);
}

#[test]
fn a_swept_resistor_is_a_resistor() {
    let build = |swept: bool| {
        let mut c = Circuit::default();
        let (input, a) = (c.source(), c.node());
        if swept { c.swept(input, a, 1.0); } else { c.resistor(input, a, 4700.0) }
        c.capacitor(a, GROUND, 22e-9);
        (c, input, a)
    };
    let (c, i, a) = build(false);
    let mut fixed = Module::<1, 0, 1, 0, 1>::new(&c, [In::Volts(i)], [], [Out::Volts(a, GROUND)], SR);
    let (c, i, a) = build(true);
    let mut swept = Module::<1, 1, 1, 0, 1>::new(&c, [In::Volts(i)], [], [Out::Volts(a, GROUND)], SR);
    swept.size(0, 1.0 / 4700.0);
    let mut noise = Noise::new(1);
    for _ in 0..10_000 {
        let x = [noise.next() as f64];
        assert!((fixed.process(x)[0] - swept.process(x)[0]).abs() < 1e-9);
    }
}

/// A stage with diodes that drives, through a resistor, another one with a pair and more diodes; the second loads the first.
fn stages(c: &mut Circuit, input: Node) -> Node {
    let a = c.node();
    c.resistor(input, a, 1e3);
    c.capacitor(a, GROUND, 47e-9);
    c.diode(a, GROUND, 2.5e-9, 0.045);
    c.diode(GROUND, a, 2.5e-9, 0.045);
    a
}
fn loads(c: &mut Circuit, a: Node) -> Node {
    let (b, out) = (c.node(), c.node());
    c.resistor(a, b, 680.0);
    c.capacitor(b, GROUND, 100e-9);
    c.diode(b, GROUND, 1e-8, 0.03);
    c.pair(b, GROUND, &[(b, GROUND, 0.01), (GROUND, out, 1.0)], 1e-3, 0.0517);
    c.resistor(out, GROUND, 4.7e3);
    c.capacitor(out, b, 1e-9);
    out
}

#[test]
fn linked_modules_are_the_whole_circuit() {
    let mut c = Circuit::default();
    let input = c.source();
    let a = stages(&mut c, input);
    let out = loads(&mut c, a);
    let mut whole = Module::<3, 4, 1, 0, 2>::new(&c, [In::Volts(input)], [], [Out::Volts(out, GROUND), Out::Volts(a, GROUND)], SR);

    let mut c = Circuit::default();
    let input = c.source();
    let a = stages(&mut c, input);
    let mut first = Module::<1, 2, 1, 1, 1>::new(&c, [In::Volts(input)], [In::Amps(a)], [Out::Volts(a, GROUND)], SR);
    let mut c = Circuit::default();
    let a = c.source();
    let out = loads(&mut c, a);
    let mut second = Module::<2, 2, 0, 1, 2>::new(&c, [], [In::Volts(a)], [Out::Volts(out, GROUND), Out::Amps(a)], SR);
    let mut links = Links::new([Link { from: (0, 0), to: (1, 0), gain: 1.0 }, Link { from: (1, 1), to: (0, 0), gain: -1.0 }], &[&first, &second]);

    let mut noise = Noise::new(7);
    let (mut most, mut off) = (0.0f64, 0.0f64);
    for i in 0..100_000 {
        // steps of up to 20 V, and quieter stretches
        let x = noise.next() as f64 * if i / 1000 % 2 == 0 { 20.0 } else { 0.5 };
        let w = whole.process([x]);
        first.input(0, x);
        assert!(links.run(&mut [&mut first, &mut second]), "at {i}");
        let far = (w[0] - second.output(0)).abs().max((w[1] - first.output(0)).abs());
        off = off.max(far);
        most = most.max(w[0].abs());
    }
    // what is left is how near is near enough: with 1e-7 in `Curve::near` it is 1e-12
    assert!(most > 1.0 && off < 2e-5, "off by {off} of {most}");
}

#[test]
fn what_cannot_be_solved_is_silent_and_then_plays_on() {
    let mut c = Circuit::default();
    let input = c.source();
    let a = stages(&mut c, input);
    let mut m = Module::<1, 2, 1, 0, 1>::new(&c, [In::Volts(input)], [], [Out::Volts(a, GROUND)], SR);
    m.process([1.0]);
    assert_eq!(m.process([f64::NAN]), [0.0]);
    for _ in 0..1000 { m.process([0.5]); }
    assert!((m.process([0.5])[0] - 0.5).abs() < 0.1);
}

#[test]
fn a_filter_without_bending_parts_forgets_what_is_no_number() {
    let mut c = Circuit::default();
    let (input, a) = (c.source(), c.node());
    c.resistor(input, a, 1e3);
    c.capacitor(a, GROUND, 1e-8);
    let mut m = Module::<1, 0, 1, 0, 1>::new(&c, [In::Volts(input)], [], [Out::Volts(a, GROUND)], SR);
    for bad in [f64::NAN, f64::INFINITY] {
        m.process([1.0]);
        assert_eq!(m.process([bad]), [0.0]);
        for _ in 0..1000 { m.process([1.0]); }
        assert!((m.process([1.0])[0] - 1.0).abs() < 1e-6);
    }
}

/// A pair that feeds its own base: past a gain of 1 it is a switch with a memory.
#[test]
fn a_pair_that_feeds_itself_settles() {
    for gain in [0.5, 1.5, 3.0, 10.0] {
        let mut c = Circuit::default();
        let (input, a) = (c.source(), c.node());
        c.resistor(input, a, 1e3);
        c.capacitor(a, GROUND, 100e-12);
        c.pair(a, GROUND, &[(GROUND, a, 1.0)], gain * 0.0517 / 1e3, 0.0517);
        let mut m = Module::<1, 1, 1, 0, 1>::new(&c, [In::Volts(input)], [], [Out::Volts(a, GROUND)], SR);
        let mut noise = Noise::new(9);
        let (mut missed, mut tops, mut off) = (0, 0, 0.0f64);
        for i in 0..40_000 {
            let x = 0.2 * noise.next() as f64;
            let s = m.s[0];
            let y = m.process([x])[0];
            if y == 0.0 { missed += 1; continue }
            // where it came to rest: its own equation, and the answer lasts
            let (g, volts) = (1e-3 + 2.0 * 100e-12 * SR, 0.0517);
            let left = x * 1e-3 + s + gain * volts * 1e-3 * (y / volts).tanh() - g * y;
            let lasts = g - gain * 1e-3 * (1.0 - (y / volts).tanh().powi(2));
            off = off.max((left / g / volts).abs());
            if lasts < -1e-3 * g { tops += 1 }
            // far past the switching point only one side is left
            if x.abs() > 1.1 * gain * 0.0517 && y != 0.0 { assert!(y * x > 0.0 || m.process([x])[0] * x > 0.0, "{gain}: {y} for {x} at {i}") }
        }
        println!("gain {gain}: {missed} missed, off by {off:e}, {tops} on top");
        assert!(missed == 0 && off < 1e-6 && tops == 0, "with a gain of {gain}: {missed} missed, off by {off}");
    }
}

/// Two switches with a memory, cut where the links can't hold them: some samples don't settle, and that costs little.
#[test]
fn what_does_not_settle_costs_little_and_comes_back() {
    // all hard, or every other one
    for easy in [100, 2] {
        let mut breath = Breath::default();
        let rounds: usize = (0..6400).map(|i| { let r = if i % 2 == 0 { breath.rounds() } else { breath.rounds().min(easy) }; breath.spent(r); r }).sum();
        assert!(rounds < 6400 * 17, "{rounds}");
    }
    let stage = || {
        let mut c = Circuit::default();
        let (from, a) = (c.source(), c.node());
        c.resistor(a, GROUND, 1e3);
        c.capacitor(a, GROUND, 100e-12);
        c.pair(from, GROUND, &[(GROUND, a, 1.0)], 1.5 * 0.0517 / 1e3, 0.0517);
        Module::<1, 1, 1, 1, 1>::new(&c, [In::Amps(a)], [In::Volts(from)], [Out::Volts(a, GROUND)], SR)
    };
    let (mut one, mut two) = (stage(), stage());
    let mut links = Links::new([Link { from: (0, 0), to: (1, 0), gain: 1.0 }, Link { from: (1, 0), to: (0, 0), gain: 1.0 }], &[&one, &two]);
    let mut noise = Noise::new(5);
    let settled = (0..20_000).filter(|_| {
        one.input(0, 2e-4 * noise.next() as f64);
        links.run(&mut [&mut one, &mut two])
    }).count();
    assert!(settled > 19_000 && one.output(0).is_finite(), "{settled} settled");
}

/// An op-amp that is only stable through a resistor that moves.
fn sallen_key() -> (Circuit, Node, Node) {
    let mut c = Circuit::default();
    let (input, a, plus, minus, out) = (c.source(), c.node(), c.node(), c.node(), c.node());
    c.resistor(input, a, 10e3);
    c.resistor(a, plus, 10e3);
    c.capacitor(a, out, 10e-9);
    c.capacitor(plus, GROUND, 10e-9);
    c.amplifier(plus, minus, out);
    c.resistor(minus, GROUND, 10e3);
    c.swept(out, minus, 5e3);
    c.diode(plus, GROUND, 2.5e-9, 0.045);
    (c, input, out)
}

#[test]
fn a_moving_resistor_may_be_what_holds_an_op_amp() {
    let (c, input, out) = sallen_key();
    let mut m = Module::<2, 2, 1, 0, 1>::new(&c, [In::Volts(input)], [], [Out::Volts(out, GROUND)], SR);
    let mut s = crate::steps::Steps::<1>::new(&c, &[In::Volts(input)], &[Out::Volts(out, GROUND)], SR).unwrap();
    let mut top = 0.0f64;
    for i in 0..5000 {
        let x = 0.2 * (i as f64 * 0.03).sin();
        s.input(0, 0, x);
        s.process();
        let y = m.process([x])[0];
        assert!((y - s.output(0)[0]).abs() < 1e-6);
        top = top.max(y.abs());
    }
    assert!((0.25..0.35).contains(&top) && s.missed == 0, "{top}");
}

#[test]
fn three_by_determinants_are_as_by_elimination() {
    let mut noise = crate::Noise::new(3);
    let mut next = |most: f64| noise.next() as f64 * 10f64.powf(most * noise.next() as f64);
    let mut worst = 0.0f64;
    for _ in 0..20_000 {
        // as in a circuit: columns as steep as their part is, from nothing to millions
        let steep: [f64; 3] = std::array::from_fn(|_| next(6.0).abs());
        let m: [[f64; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| (i == j) as u8 as f64 * (1.0 + steep[j]) + 0.3 * next(0.5) * steep[j]));
        let r: [f64; 3] = std::array::from_fn(|_| next(1.0));
        let (mut a, mut b, mut c) = (m, m, r);
        let mut x = r;
        assert_eq!(solve(&mut a, &mut x, &mut [[]; 3]), solve_quick(&mut b, &mut c));
        // each answer put back in, against the largest of what is summed
        for i in 0..3 {
            let sum: f64 = (0..3).map(|j| m[i][j] * c[j]).sum();
            let most = (0..3).map(|j| (m[i][j] * c[j]).abs()).fold(r[i].abs(), f64::max);
            worst = worst.max((sum - r[i]).abs() / most);
        }
    }
    println!("off by {worst:e} of what is summed");
    assert!(worst < 1e-9);
    assert_eq!(solve_quick(&mut [[1.0, 2.0, 3.0], [2.0, 4.0, 6.0], [0.0, 1.0, 1.0]], &mut [1.0; 3]), 0.0);
    assert_eq!(solve_quick(&mut [[f64::NAN; 3]; 3], &mut [1.0; 3]), 0.0);
}

/// A chopper struck far harder than any drum, by the short way and by the thorough one that links and held parts need, each sample from the same start.
#[test]
fn the_short_way_gives_what_the_thorough_one_does() {
    let mut c = Circuit::default();
    let x = c.node();
    c.capacitor(x, GROUND, 3e-9);
    let [sound, supply] = crate::chop::Chop { bias: 2e6, farads: 22e-9, source: 0.0, emitter: crate::chop::Chop::EMITTER }.wire(&mut c, x);
    c.resistor(x, GROUND, 1e6);
    let new = || Module::<3, 3, 3, 0, 1>::new(&c, [sound, supply, In::Amps(x)], [], [Out::Volts(x, GROUND)], 96e3);
    let (mut short, mut quick) = (new(), 0);
    let mut noise = crate::Noise::new(5);
    let (mut off, mut most) = (0.0f64, 0.0f64);
    for i in 0..100_000 {
        let given = [0.3 * noise.next() as f64, 15.0, 4e-4 * (-((i % 9600) as f64) / 2000.0).exp()];
        let mut thorough = short.clone();
        let mut tried = short.clone();
        tried.x = given;
        tried.begin();
        quick += tried.quick().is_some() as usize;
        let y = short.process(given)[0];
        thorough.x = given;
        thorough.begin();
        assert!((0..ROUNDS).any(|_| { thorough.tell(); thorough.hear(&[]) }), "{i}");
        thorough.end();
        (off, most) = (off.max((y - thorough.told[0]).abs() / (1.0 + y.abs())), most.max(y.abs()));
        for (a, b) in short.s.iter().zip(&thorough.s) { off = off.max((a - b).abs() / (1e-3 + a.abs())) }
    }
    println!("off by {off:e} of itself, up to {most} V; {quick} of 100000 the short way");
    assert!(quick > 90_000);
    assert!(most > 100.0 && off < 1e-9 && short.missed == 0);
}
