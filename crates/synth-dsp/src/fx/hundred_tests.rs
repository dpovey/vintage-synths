use super::*;
use crate::{bench, oversample::Raised, circuit::GROUND, parts::Parts, solver::{In, Out, Which}, steps::Steps};
use std::f64::consts::TAU;

/// What the effect runs the circuit at, from a host at 48 kHz.
const RATE: f64 = 192_000.0;
fn db(x: f64) -> f64 {
    20.0 * x.log10()
}
fn rms(x: &[f32]) -> f64 {
    db((x.iter().map(|x| (x * x) as f64).sum::<f64>() / x.len() as f64).sqrt().max(1e-12))
}
fn most(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, x| m.max(x.abs()))
}
fn sine(sr: f64, hz: f64, loud: f64, seconds: f64) -> Vec<f32> {
    (0..(sr * seconds) as usize).map(|i| (loud * (TAU * hz * i as f64 / sr).sin()) as f32).collect()
}
fn through(p: &mut Hundred, v: [f32; 2], x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    p.run(&v, &mut l, &mut right);
    l
}
/// The sound path with its sensors at so many ohms.
fn held(ohms: f64, back: f64, rate: f64) -> Path {
    let mut p = Path::new(rate);
    p.light(1.0 / ohms);
    p.back(back);
    p
}
/// The circuit solver with the same list: no formula here, only the parts and where they are joined.
struct Solved { circuit: crate::circuit::Circuit, inputs: [In; 3], out: Out, sensors: Vec<Which>, back: Which }
const GIVEN: [f64; 3] = [4.5, 9.0, 4.5];
fn solved() -> Solved {
    let list = Parts::read(include_str!("../../../../circuits/phasemx76/sound.txt"));
    let mut b = list.board();
    let input = b.source(list.edge("IN"));
    for name in list.all().iter().filter(|p| p.kind == "chip").map(|p| p.name) {
        let ic = list.take(name);
        let [plus, minus, out, supply] = [0, 1, 2, 3].map(|i| b.at(ic.ends[i]));
        let (inside, charge, slew) = (b.c.node(), 30e-12, ic.of_type("rising"));
        b.c.capacitor(inside, GROUND, charge);
        b.c.pair(plus, minus, &[(GROUND, inside, 1.0)], slew * charge, slew / (TAU * ic.of_type("hertz")));
        b.c.limited_between(inside, ic.of_type("bottom"), 9.0 - ic.of_type("top"), (supply, 9.0), slew * charge);
        b.c.amplifier(inside, out, out);
    }
    let sensors: Vec<Which> = list.all().iter().filter(|p| p.kind == "light-sensor").map(|p| p.name).map(|n| { let p = list.take(n); let (x, y) = (b.at(p.ends[0]), b.at(p.ends[1])); b.c.swept(x, y, 1e4) }).collect();
    let contact = list.take("SW2b");
    let back = b.moving(contact.ends[0], contact.ends[1]);
    // without the switch nothing holds its node
    b.r(contact.ends[1], "gnd", 1e12);
    b.r("output", "gnd", 1e6);
    let inputs = [In::Volts(input), In::Volts(b.at("supply")), In::Volts(b.at("half-supply"))];
    let out = b.volts("output");
    list.place(&mut b, &[]);
    Solved { circuit: b.c, inputs, out, sensors, back }
}
fn netlist(back: bool) -> String {
    let mut s = solved();
    for which in s.sensors { s.circuit.resize(which, 1e-4) }
    s.circuit.resize(s.back, if back { 1.0 } else { 1e-12 });
    s.circuit.netlist(&s.inputs, &[s.out], &[0.0, 9.0, 4.5])
}
/// `scripts/phase100_circuit.py wiring` asks for these, and compares them with its own.
#[test]
fn netlist_without_feedback() {
    bench::hand_over(&netlist(false));
}
#[test]
fn netlist_with_feedback() {
    bench::hand_over(&netlist(true));
}
/// `scripts/fxmatch.py` plays it by this.
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = held(job.knob("ohms"), job.knob("back"), job.rate);
        move |volts| path.process([volts; 2])[0]
    });
}

/// The formulas and the solver say the same, with the light moving, the feedback going on and off, and sounds from small to far too loud.
#[test]
fn the_formulas_are_the_circuit() {
    for (loud, limit) in [(0.01, 1e-5), (0.3, 1e-3), (1.0, 0.05), (3.0, 0.15)] {
        let s = solved();
        let mut steps = Steps::<1>::new(&s.circuit, &s.inputs, &[s.out], RATE).unwrap();
        for (i, x) in GIVEN.into_iter().enumerate() { steps.input(i, 0, x) }
        for w in &s.sensors { steps.size(*w, 0, 1e-4) }
        steps.size(s.back, 0, 1e-9);
        // its supplies have to fill the capacitors first; the input rests at half the supply here, which the one behind it keeps out
        for _ in 0..800_000 { steps.process() }
        let (rest, mut path, mut noise) = (steps.output(0)[0], held(1e4, 0.0, RATE), crate::Noise::new(3));
        let (mut far, mut peak, mut low) = (0.0f64, 0.0f64, 0.0);
        for i in 0..96_000 {
            let light = 1e-4 * (1.0 + 0.9 * (TAU * i as f64 / 60e3).sin());
            let back = i / 24_000 % 2 == 1;
            for w in &s.sensors { steps.size(*w, 0, light) }
            steps.size(s.back, 0, if back { 1.0 } else { 1e-9 });
            path.light(light);
            path.back(back as u8 as f64 * 15e3 / 15_001.0);
            low += 0.3 * (noise.next() as f64 - low);
            let x = loud * (0.7 * (TAU * 147.0 * i as f64 / RATE).sin() + 0.3 * low);
            steps.input(0, 0, GIVEN[0] + x);
            steps.process();
            let (theirs, ours) = (steps.output(0)[0] - rest, path.process([x; 2])[0]);
            (far, peak) = (far.max((ours - theirs).abs()), peak.max(theirs.abs()));
        }
        println!("{loud} V: {far:.1e} V apart of {peak:.3}, missed {} and {}", steps.missed, path.missed);
        assert!(far < limit * peak.max(0.01) && steps.missed + path.missed == 0);
    }
}

/// Feedback, a sensor's ohms, and dB at 30, 100, 300, 1000, 3000 and 8000 Hz. `scripts/phase100_circuit.py tested` prints these.
const CURVES: [(f64, f64, [f64; 6]); 6] = [
    (0.0, 1e+03, [-0.52, 1.35, -36.95, -0.45, 3.04, 1.37]),
    (0.0, 1e+04, [-0.68, -0.86, 0.91, 2.22, -2.31, -24.5]),
    (0.0, 1e+05, [-2.77, -0.64, 2.67, -11.2, -24.96, 2.01]),
    (1.0, 1e+03, [-2.42, -0.19, -9.87, 4.11, 1.61, -0.04]),
    (1.0, 1e+04, [-2.49, -1.17, 0.49, 1.27, -2.72, 0.4]),
    (1.0, 1e+05, [-3.15, 7.58, 3.58, -6.98, -6.23, 2.43]),
];
/// The same, hertz and volts in; volts of the first harmonic, and the second to the fifth below it.
const TONES: [(f64, f64, f64, f64, [f64; 5]); 18] = [
    (0.0, 1e+03, 200.0, 1.0, [0.6881, -133.4, -136.9, -139.4, -141.4]),
    (0.0, 1e+03, 1000.0, 1.0, [0.9492, -126.0, -119.0, -126.0, -126.0]),
    (0.0, 1e+03, 1000.0, 2.0, [1.7021, -93.8, -23.6, -98.9, -30.5]),
    (0.0, 1e+04, 200.0, 1.0, [0.1394, -119.4, -122.4, -125.1, -126.8]),
    (0.0, 1e+04, 1000.0, 1.0, [1.2922, -127.3, -126.8, -127.3, -127.3]),
    (0.0, 1e+04, 1000.0, 2.0, [2.2665, -95.2, -27.6, -96.7, -32.1]),
    (0.0, 1e+05, 200.0, 1.0, [0.4964, -120.6, -120.8, -120.9, -121.0]),
    (0.0, 1e+05, 1000.0, 1.0, [0.2766, -128.3, -122.9, -128.4, -128.4]),
    (0.0, 1e+05, 1000.0, 2.0, [0.5003, -78.6, -16.0, -80.3, -20.3]),
    (1.0, 1e+03, 200.0, 1.0, [0.7093, -121.9, -121.9, -122.0, -122.0]),
    (1.0, 1e+03, 1000.0, 1.0, [1.6051, -112.0, -112.3, -112.0, -112.0]),
    (1.0, 1e+03, 1000.0, 2.0, [2.0056, -91.0, -23.1, -98.8, -25.5]),
    (1.0, 1e+04, 200.0, 1.0, [0.2389, -127.8, -131.3, -133.7, -135.6]),
    (1.0, 1e+04, 1000.0, 1.0, [1.1574, -168.4, -152.3, -174.6, -176.6]),
    (1.0, 1e+04, 1000.0, 2.0, [2.0888, -91.9, -28.6, -88.7, -17.2]),
    (1.0, 1e+05, 200.0, 1.0, [0.3054, -114.2, -114.2, -114.3, -114.3]),
    (1.0, 1e+05, 1000.0, 1.0, [0.4466, -123.7, -126.1, -123.7, -123.7]),
    (1.0, 1e+05, 1000.0, 2.0, [0.2963, -73.2, -6.0, -78.6, -14.1]),
];
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    for (back, ohms, theirs) in CURVES {
        // at the rate that the effect has, and where steps are too short to matter
        // (each step lowers a pitch near the top a little, by half a percent at 8 kHz). ngspice has the ohms of what makes half the supply too, which are left out here
        for (rate, most) in [(2.0 * RATE, 0.012), (RATE, 0.05)] {
            let mut path = held(ohms, back, rate);
            let ours = bench::answers(rate, [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0], 1e-4, 1.5, |x| path.process([x; 2])[0]).map(|y| db(y * 1e4));
            println!("feedback {back}, {ohms} ohms at {rate}: {ours:.2?}, ngspice {theirs:?}");
            for (ours, theirs) in ours.iter().zip(theirs) { assert!((10f64.powf(ours / 20.0) - 10f64.powf(theirs / 20.0)).abs() < most * (10f64.powf(theirs / 20.0)).max(0.3), "{ours} dB, {theirs}") }
        }
    }
    let mut off = vec![];
    for (back, ohms, hz, volts, theirs) in TONES {
        let mut path = held(ohms, back, 2.0 * RATE);
        let y: [f64; 5] = bench::harmonics(2.0 * RATE, hz, volts, 0.5, |x| path.process([x; 2])[0]);
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        println!("feedback {back}, {ohms} ohms, {hz} Hz, {volts} V: {:.4} {ours:.1?}, ngspice {theirs:?}, missed {}", y[0], path.missed);
        // where an op-amp is at its end the 100 ohms of its output count, which the formulas leave out
        // in a notch little comes out, so the least that is allowed goes by what went in
        let (level, others) = if volts > 1.5 { (0.05, 3.0) } else { (0.01, 0.5) };
        if (y[0] - theirs[0]).abs() > level * theirs[0].max(0.35 * volts) || path.missed != 0 { off.push(format!("{hz} Hz, {volts} V, {back}, {ohms}: level")) }
        for (ours, theirs) in ours.iter().zip(&theirs[1..]) { if if *theirs > -35.0 { (ours - theirs).abs() > others } else { *ours > -60.0 } { off.push(format!("{hz} Hz, {volts} V, {back}, {ohms}: {ours} for {theirs}")) } }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// One turn once it is settled: how many a second, and milliamperes at eight moments from where the oscillator's capacitor is lowest.
fn turn(rate: f64, ohms: f64, narrow: bool, about: f64) -> (f64, [f64; 8]) {
    let mut s = Sweep::new(rate as f32);
    for _ in 0..(1.6 / about * rate) as usize { s.step_at(ohms, narrow); }
    let (mut ma, mut volts) = (vec![], vec![]);
    for _ in 0..(2.3 / about * rate) as usize { ma.push(s.step_at(ohms, narrow) as f64); volts.push(s.charged()) }
    let near = (0.3 / about * rate) as usize;
    let low: Vec<usize> = (near..volts.len() - 1).filter(|i| volts[*i] < volts[i - 1] && volts[*i] <= volts[i + 1] && volts[i - near..*i].iter().all(|v| *v >= volts[*i])).collect();
    // the capacitor turns round at once, so the lowest step is within half a step of it
    let (a, b) = (low[0] as f64, low[1] as f64);
    assert_eq!(s.missed(), 0, "every step is solved");
    (rate / (b - a), std::array::from_fn(|i| { let at = a + (b - a) * (i as f64 + 0.5) / 8.0; ma[at as usize] + at.fract() * (ma[at as usize + 1] - ma[at as usize]) }))
}
/// `scripts/phase100_circuit.py swept` prints these: the pot's ohms, whether the switch has the narrow sweep, turns a second, and milliamperes.
#[test]
fn the_sweep_is_the_one_that_ngspice_has() {
    let mut off = (0.0f64, 0.0f64);
    for (ohms, narrow, hz, theirs) in [
        (1.0, false, 8.1620, [0.33, 0.61, 0.956, 1.328, 1.19, 0.698, 0.432, 0.285]),
        (20000.0, false, 1.8186, [0.363, 0.612, 0.911, 1.232, 1.106, 0.697, 0.457, 0.315]),
        (500000.0, false, 0.0947, [0.374, 0.604, 0.876, 1.166, 1.125, 0.719, 0.476, 0.33]),
        (1.0, true, 8.1618, [0.659, 0.84, 1.012, 1.169, 1.113, 0.888, 0.732, 0.623]),
        (20000.0, true, 1.8175, [0.684, 0.841, 0.991, 1.13, 1.077, 0.887, 0.749, 0.647]),
        (500000.0, true, 0.0947, [0.692, 0.837, 0.976, 1.103, 1.086, 0.898, 0.761, 0.659]),
    ] {
        for rate in [2750.0, 3000.0] {
            let (got, ours) = turn(rate, ohms, narrow, hz);
            let apart = ours.iter().zip(theirs).fold(0.0f64, |m, (a, b)| m.max((a / b - 1.0).abs()));
            println!("{apart:.3} {ohms} ohms, narrow {narrow}, {rate} steps: {got:.4} Hz, {ours:.3?} mA; ngspice {hz}, {theirs:?}");
            off = (off.0.max((got / hz - 1.0).abs()), off.1.max(apart));
        }
    }
    assert!(off.0 < 0.01 && off.1 < 0.02, "{off:?}");
}
/// Prints `TURNS`, and holds it to the circuit: the knob gives the speed that it says.
#[test]
fn how_fast_it_turns() {
    let turns = sweep::TURNS.map(|(ohms, hz)| (ohms, hz, turn(3000.0, ohms as f64, false, hz as f64).0));
    println!("{}", turns.map(|(ohms, _, got)| format!("({ohms:.1}, {got:.4}), ")).concat());
    for (ohms, hz, got) in turns { assert!((got / hz as f64 - 1.0).abs() < 0.005, "{got} at {ohms} ohms, and the table has {hz}") }
    for hz in [super::SPEED[0], 0.3, 0.5, 1.0, 3.0, 5.0, super::SPEED[1]] {
        let (got, _) = turn(3000.0, sweep::pot(hz), false, hz as f64);
        println!("{hz} Hz: {got:.3}");
        assert!((got / hz as f64 - 1.0).abs() < 0.01);
    }
}
/// How far the sweep moves the stages: hertz at which one has turned by a quarter, at the slowest and the fastest, with each width.
#[test]
fn how_far_it_goes() {
    let mut ratios = vec![];
    for narrow in [0.0, 2.0] { for hz in [super::SPEED[0], 1.0, super::SPEED[1]] {
        let mut p = Hundred::new(48e3);
        let corner = |p: &Hundred| (p.siemens + 1e-5) / (TAU as f32 * 0.01e-6);
        for _ in 0..1000 { p.rest(&[hz, narrow], 48) }
        let (low, high) = (0..(1100.0 / hz) as usize).fold((f32::MAX, 0.0f32), |(a, b), _| { p.rest(&[hz, narrow], 48); (a.min(corner(&p)), b.max(corner(&p))) });
        println!("{hz} Hz, place {narrow}: {low:.0} to {high:.0} Hz, {:.2} times", high / low);
        ratios.push(high / low);
    } }
    // at the fastest the oscillator's capacitor overshoots, and the sensors follow nearly at once
    assert!((ratios[0] - 4.5).abs() < 0.2 && ratios[2] > ratios[0] && ratios[3] < 0.5 * ratios[0]);
}

#[test]
fn a_microvolt_is_not_heard() {
    for back in [0.0, 1.0] {
        let play = |nudge: f64| {
            let mut path = held(1e4, back, RATE);
            (0..96_000).map(|i| path.process([2.5 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
        };
        let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("feedback {back}: {most:.1e} V");
        assert!(most < 2e-5);
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs jumping, and the loudest samples that are let in: it always finds an answer, and is as new after `clear`.
#[test]
fn nothing_throws_it_off() {
    for sr in [8e3, 48e3, 384e3] {
        let mut p = Hundred::new(sr);
        let mut noise = crate::Noise::new(3);
        for i in 0..600 {
            let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
            let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
            if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
            p.run(&[if noise.next() > 0.0 { super::SPEED[1] } else { super::SPEED[0] }, (i / 3 % 4) as f32], &mut x, &mut y);
            assert!(x.iter().chain(&y).all(|x| x.abs() < 10.0));
        }
        assert_eq!(p.path.missed, 0);
        p.clear();
        let silence = [0.0; 4800];
        let left = most(&through(&mut p, [1.0, 1.0], &silence));
        assert!(left < 1e-12, "{left:e} after `clear` at {sr}");
        let x = sine(sr as f64, 440.0, 0.3, 0.3);
        p.clear();
        assert!(through(&mut p, [1.0, 1.0], &x) == through(&mut Hundred::new(sr), [1.0, 1.0], &x), "as new at {sr}");
    }
}
/// Each plug-in gets a copy of one sweep that has settled.
#[test]
fn copies_are_fresh() {
    bench::copies_are_fresh(&[48e3, 96e3], Hundred::new, Hundred::new, |p| through(p, [2.0, 1.0], &sine(48e3, 440.0, 0.3, 1.0)));
}
/// The switch goes over under a tone: no step between two samples that the tone itself hasn't got.
#[test]
fn the_switch_does_not_click() {
    let x = sine(48e3, 220.0, 0.5, 2.0);
    let step = |y: &[f32]| y.windows(3).fold(0.0f32, |m, w| m.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let still = (0..4).map(|k| step(&through(&mut Hundred::new(48e3), [1.0, k as f32], &x)[4800..])).fold(0.0, f32::max);
    let mut p = Hundred::new(48e3);
    let y: Vec<f32> = x.chunks(4800).enumerate().flat_map(|(i, x)| through(&mut p, [1.0, [0.0, 3.0, 2.0, 1.0][i % 4]], x)).collect();
    println!("bends by {still:.1e} in one place, {:.1e} with the switch going", step(&y[4800..]));
    assert!(step(&y[4800..]) < 2.0 * still);
}
/// In a rest the sweep goes on, and the sound path has nothing in it: what comes after is what would have come without the rest.
#[test]
fn sound_comes_back_without_a_thump() {
    for v in [[0.3, 0.0], [5.0, 3.0]] {
        let mut slot = Slot::new(&INFO, 48e3);
        let mut play = |x: Vec<f32>| { let (mut l, mut r) = (x.clone(), x); slot.process(true, &v, &mut l, &mut r); l };
        let (x, silence) = (sine(48e3, 440.0, 0.3, 0.5), vec![0.0; 48_000 * 5]);
        play(x.clone());
        let quiet = play(silence.clone());
        let y = play(x.clone());
        let mut p = Hundred::new(48e3);
        through(&mut p, v, &x);
        through(&mut p, v, &silence);
        let whole = through(&mut p, v, &x);
        let far = y.iter().zip(&whole).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("{v:?}: {far:.1e}, the last of the silence {:.1e}", most(&quiet[48_000 * 4..]));
        assert!(far < 2e-4 && most(&quiet[48_000 * 4..]) == 0.0);
    }
}
/// Each side has its own sound, as if it were alone.
#[test]
fn left_and_right_are_two_pedals() {
    let (a, b) = (sine(48e3, 440.0, 0.3, 0.5), sine(48e3, 1310.0, 1.0, 0.5));
    for sr in [48e3, 96e3] { for place in 0..4 {
        let v = [2.0, place as f32];
        let (mut l, mut r) = (a.clone(), b.clone());
        Hundred::new(sr).run(&v, &mut l, &mut r);
        assert!(l == through(&mut Hundred::new(sr), v, &a) && r == through(&mut Hundred::new(sr), v, &b) && l != r);
    } }
}
/// At the usual rates it is as loud as at 48 kHz.
#[test]
fn other_rates_agree() {
    for (hz, loud, v) in [(110.0, 0.1, [0.6, 0.0]), (1000.0, 1.0, [0.6, 1.0]), (5000.0, 0.3, [3.0, 2.0]), (3000.0, 0.01, [3.0, 3.0])] {
        let play = |sr: f64| { let y = through(&mut Hundred::new(sr as f32), v, &sine(sr, hz, loud, 4.0)); rms(&y[y.len() / 2..]) };
        let at_48 = play(48e3);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let level = play(sr);
            println!("{hz} Hz, {v:?} at {sr}: {level:.2} dB, {at_48:.2} at 48 kHz");
            assert!((level - at_48).abs() < 0.15);
        }
    }
}
/// The light held, so that all else is at multiples of the tone or folded. It bends nothing until an op-amp is at its end, above full scale without feedback and a little below with it.
#[test]
fn bending_folds_little_back() {
    for sr in [48e3, 96e3] { for hz in [1102.0, 3110.0, 5002.0] {
        for (back, loud, limit) in [(0.0, 1.0, -90.0), (1.0, 0.25, -90.0), (1.0, 0.5, -55.0), (1.0, 1.0, -45.0), (0.0, 2.0, -45.0)] {
            let mut worst = (f64::MIN, 0.0);
            for ohms in [5e3, 1e4, 3e4, 1e5] {
                let (mut path, mut rate) = (held(ohms, back, 192e3), Raised::new(sr as f32, 2));
                let y: Vec<f32> = sine(sr, hz, loud, 1.5).into_iter().map(|x| rate.through([x; 2], |x| path.process(x.map(f64::from)).map(|y| y as f32))[0]).collect();
                let y = &y[sr as usize / 2..3 * sr as usize / 2];
                let level = |f: f64| {
                    let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let w = 0.5 - 0.5 * (TAU * i as f64 / sr).cos(); let (s, c) = (TAU * f * i as f64 / sr).sin_cos(); (a + *x as f64 * w * s, b + *x as f64 * w * c) });
                    db(4.0 * a.hypot(b) / sr).max(-160.0)
                };
                // against the tone that went in: in a notch little of it comes out
                let folded = (1..(200e3 / hz) as usize).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 20.0 && *x < 20e3 && (x % hz).min(hz - x % hz) > 20.0);
                worst = folded.map(|f| (level(f) - db(loud), ohms)).fold(worst, |a, b| if b.0 > a.0 { b } else { a });
            }
            println!("{hz} Hz at {loud}, feedback {back}, host at {sr}: folded {:.1} dB at {} ohms", worst.0, worst.1);
            assert!(worst.0 < limit);
        }
    } }
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for (loud, place) in [(1.0, 0.0), (1.0, 1.0), (5.0, 3.0)] {
        let mut p = Hundred::new(48e3);
        through(&mut p, [0.6, place], &sine(48e3, 110.0, loud, 1.0));
        let y = through(&mut p, [0.6, place], &vec![0.0; (TAIL_S * 48e3) as usize]);
        let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
        println!("{loud}, place {place}: {}", (1..=(4.0 * TAIL_S) as usize).map(|s| format!("{:.1e} ", left(0.25 * s as f32))).collect::<String>());
        assert!(left(TAIL_S) < 1e-5 * loud as f32);
    }
}
/// What a host's meters show.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..480_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    for place in 0..4 {
        let y = through(&mut Hundred::new(48e3), [1.0, place as f32], &x);
        println!("pink noise at {:.1} dB, place {place}: {:+.1} dB, peaks {:.2} and {:.2}", rms(&x), rms(&y) - rms(&x), most(&x), most(&y));
        assert!((rms(&y) - rms(&x)).abs() < 3.0);
    }
}
/// How loud a tone may be before an op-amp comes to its end, wherever the sweep is: 97 places from 12 to 160 k. Below that all is straight lines, so a quiet tone tells.
#[test]
fn how_loud_a_tone_may_be() {
    const LOUD: f64 = 0.01;
    for (back, hz, least) in [(0.0, 200.0, 1.69), (0.0, 1000.0, 1.67), (0.0, 3000.0, 1.67), (1.0, 200.0, 0.55), (1.0, 1000.0, 0.42), (1.0, 2000.0, 0.35), (1.0, 3000.0, 0.35), (1.0, 4000.0, 0.35)] {
        let furthest = |ohms: f64, loud: f64| {
            let mut path = held(ohms, back, RATE);
            (0..38_400).fold(0.0f64, |m, i| { path.process([loud * (TAU * hz * i as f64 / RATE).sin(); 2]); if i < 19_200 { 0.0 } else { m.max(path.furthest()) } })
        };
        let (most, ohms) = (0..97).map(|i| 12e3 * (160.0f64 / 12.0).powf(i as f64 / 96.0)).map(|ohms| (furthest(ohms, LOUD), ohms)).fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a });
        let got = LOUD / most;
        let mut path = held(ohms, back, RATE);
        let [a, others @ ..]: [f64; 5] = bench::harmonics(RATE, hz, 1.0, 0.3, |x| path.process([x; 2])[0]);
        println!("feedback {back}, {hz} Hz: an op-amp is at its end from {got:.3} V, with a sensor at {ohms:.0} ohms; harmonics at 1 V {:.1} dB", db(others.iter().map(|x| x * x).sum::<f64>().sqrt() / a));
        assert!((got / least - 1.0).abs() < 0.03 && furthest(ohms, 0.97 * got) < 0.99 && furthest(ohms, 1.02 * got) > 0.999);
    }
}
/// Some builds sing by themselves with feedback. This one never does, wherever its sensors are: what goes round comes back weaker.
#[test]
fn it_never_sings() {
    for i in 0..25 {
        let mut path = held(1e3 * 10f64.powf(i as f64 / 8.0), 1.0, RATE);
        for i in 0..1920 { path.process([if i < 192 { 1.0 } else { 0.0 }; 2]); }
        let early = (0..9600).fold(0.0f64, |m, _| { path.process([0.0; 2]); m.max(path.furthest()) });
        for _ in 0..96_000 { path.process([0.0; 2]); }
        let late = (0..9600).fold(0.0f64, |m, _| { path.process([0.0; 2]); m.max(path.furthest()) });
        assert!(late < 1e-3 * early, "{late} after {early}, place {i}");
    }
}
/// The whole effect's sweep, as the host's samples go by: it takes the time that SPEED says, and the light moves a little with every sample, not in steps.
#[test]
fn the_sweep_keeps_time_and_is_smooth() {
    for sr in [8e3, 44.1e3, 48e3, 96e3, 192e3] { for hz in [1.0, super::SPEED[1]] {
        let mut p = Hundred::new(sr);
        let v = [hz, 0.0];
        for _ in 0..(2.0 * sr) as usize { p.turn(&v, 1); }
        let light: Vec<f64> = (0..(5.5 / hz * sr) as usize).map(|_| { p.turn(&v, 1); p.siemens as f64 }).collect();
        let (low, high) = light.iter().fold((f64::MAX, 0.0f64), |(a, b), x| (a.min(*x), b.max(*x)));
        let middle = 0.5 * (low + high);
        let ups: Vec<f64> = (1..light.len()).filter(|i| light[i - 1] < middle && light[*i] >= middle).map(|i| i as f64 - (light[i] - middle) / (light[i] - light[i - 1])).collect();
        let got = sr as f64 * (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]);
        // what one sample adds, against what each of those within the sweep's step adds on average
        let n = p.every;
        let step = light.windows(2).fold(0.0f64, |m, w| m.max((w[1] - w[0]).abs()));
        let usual = light.windows(n + 1).fold(0.0f64, |m, w| m.max((w[n] - w[0]).abs())) / n as f64;
        println!("{sr} a second, {hz} Hz: {got:.4}; a sample moves the light by at most {:.2} times its share", step / usual);
        assert!((got / hz as f64 - 1.0).abs() < 0.005 && step < 1.1 * usual);
    } }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let chord = |sr: f64, i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / sr).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    for sr in [48e3, 96e3, 192e3, 384e3] { for (name, loud) in [("chord", 0.0), ("chord", 0.4), ("noise", 1.0), ("noise", 4.0)] {
        for place in [0.0, 3.0] {
            let mut p = Hundred::new(sr as f32);
            let x: Vec<f32> = (0..96_000).map(|i| loud * if name == "chord" { chord(sr, i) } else { noise[i] }).collect();
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); std::hint::black_box(through(&mut p, [1.0, place], x)); t.elapsed().as_secs_f64() * sr / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{sr}: {name} {loud}, place {place}: {:.2} % of a core at a quarter of the blocks, {:.2} at half", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2]);
        }
    } }
    for _ in 0..2 { let start = std::time::Instant::now(); Hundred::new(44.1e3); println!("made in {:?}", start.elapsed()); }
}
