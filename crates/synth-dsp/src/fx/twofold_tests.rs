use super::{*, circuit::{lit, LIST, RAIL}, sweep::{Drawn, LIGHT, SWEEP}};
use crate::{bench, board::{Board, END}, parts::Parts, solver::{In, Which}, steps::Steps};
use std::f64::consts::TAU;

const RATE: f64 = 48_000.0 * (1 << DOUBLINGS) as f64;
/// As in `INFO`.
const KNOBS: usize = 16;
fn starts() -> [f32; KNOBS] { std::array::from_fn(|i| INFO.knobs[i].default) }
fn with(change: &[(&str, f32)]) -> [f32; KNOBS] {
    let mut v = starts();
    for (id, x) in change { v[INFO.knobs.iter().position(|k| k.id == *id).unwrap()] = *x }
    v
}
fn db(x: f64) -> f64 { 20.0 * x.log10() }
fn rms(x: &[f32]) -> f64 { db((x.iter().map(|x| (x * x) as f64).sum::<f64>() / x.len() as f64).sqrt().max(1e-12)) }
fn most(x: &[f32]) -> f32 { x.iter().fold(0.0f32, |m, x| m.max(x.abs())) }
fn sine(sr: f64, hz: f64, loud: f64, seconds: f64) -> Vec<f32> { (0..(sr * seconds) as usize).map(|i| (loud * (TAU * hz * i as f64 / sr).sin()) as f32).collect() }
fn both(r: &mut Twofold, v: &[f32; KNOBS], x: &[f32]) -> [Vec<f32>; 2] {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    r.run(v, &mut l, &mut right);
    [l, right]
}
fn through(r: &mut Twofold, v: &[f32; KNOBS], x: &[f32]) -> Vec<f32> { both(r, v, x).into_iter().next().unwrap() }

/// A list on a board with ideal chips, and its pots, all at 0.3, its sensors and its contacts as resistors, for `scripts/biphase_circuit.py wiring`.
fn board(list: &'static str) -> Board {
    let l = Parts::read(list);
    let mut b = l.board();
    for p in l.all() {
        match (p.kind, &p.ends[..]) {
            ("op-amp", _) => l.ideal(&mut b, p.name),
            ("light-sensor", &[x, y]) => { l.take(p.name); b.r(x, y, if p.name == "PM1" { 4870.0 } else { 7e3 }) }
            ("contact", &[x, y]) => { l.take(p.name); b.r(x, y, 1.0) }
            ("pot", &[top, wiper, bottom]) if p.at.is_none() => {
                l.take(p.name);
                let share = if p.name == "R135" || p.name.starts_with("R13") { 0.3 } else { panic!("{}", p.name) };
                b.r(top, wiper, p.number() * (1.0 - share) + END);
                b.r(wiper, bottom, p.number() * share + END);
            }
            _ => {}
        }
    }
    l.place(&mut b, &[]);
    b
}
fn supplied(b: &mut Board, list: &'static str, inputs: &[&'static str]) -> String {
    let l = Parts::read(list);
    let mut ways: Vec<(In, f64)> = inputs.iter().map(|n| (In::Volts(b.at(n)), 0.0)).collect();
    for (n, volts) in l.supplies() { ways.push((In::Volts(b.at(n)), *volts)) }
    let (ways, given): (Vec<In>, Vec<f64>) = ways.into_iter().unzip();
    b.c.netlist(&ways, &[], &given)
}
#[test]
fn netlist() {
    bench::hand_over(&supplied(&mut board(LIST), LIST, &["jack", "foot-switch"]))
}
#[test]
fn netlist_of_the_light() { bench::hand_over(&supplied(&mut board(LIGHT), LIGHT, &["sweep"])) }
#[test]
fn netlist_of_the_sweep() { bench::hand_over(&supplied(&mut board(SWEEP), SWEEP, &["pedal"])) }
/// `scripts/fxmatch.py` plays it by this, with the light standing still.
#[test]
fn plays() {
    bench::play(|job| {
        let mut p = Phasor::new(job.rate);
        p.feedback(job.knob("back"));
        let (light, way) = (1.0 / job.knob("cell"), 1.0 / job.knob("way"));
        move |volts| p.process([volts; 2], light, way)[0]
    });
}

/// The sound path by the solver, from the same list, with chips that are ideal, or else fast and stop at `RAIL`; and the sensors, which move.
struct Solved { steps: Steps<1>, sensors: Vec<Which>, lets: Which }
impl Solved {
    fn new(rate: f64, back: f64, stops: bool) -> Self {
        let l = Parts::read(LIST);
        let mut b = l.board();
        b.source("jack");
        let (mut sensors, mut lets) = (vec![], 0);
        for p in l.all() {
            match (p.kind, &p.ends[..]) {
                ("op-amp", _) if !stops => l.ideal(&mut b, p.name),
                ("op-amp", &[plus, minus, out]) => { l.take(p.name); let [x, y, z] = [plus, minus, out].map(|n| b.at(n)); b.c.op_amp(x, y, z, 30e6, 40e6, RAIL); }
                ("light-sensor", &[x, y]) => { l.take(p.name); let w = b.moving(x, y); if p.name == "PM1" { lets = w } else { sensors.push(w) } }
                _ => {}
            }
        }
        let ([top, rest], ohms) = l.divider(&mut b, "R133", "A");
        l.place(&mut b, &[("R30 PM1-lamp", "the switch's light is given"), ("R32 C16", "the next jack loads them by 1 M"), ("C2", "with R2 it is a pole at 1.4 MHz, which ours leaves out")]);
        b.c.resize(top, 1.0 / (ohms * (1.0 - back) + END));
        b.c.resize(rest, 1.0 / (ohms * back + END));
        for w in &sensors { b.c.resize(*w, 1.0 / 7e3) }
        b.c.resize(lets, lit());
        let (x, y) = (In::Volts(b.at("jack")), b.volts("loud"));
        let steps = Steps::new(&b.c, &[x], &[y], rate).expect("every node has a way through fixed parts");
        Self { steps, sensors, lets }
    }
    fn process(&mut self, x: f64, light: f64, through: f64) -> f64 {
        for w in &self.sensors { self.steps.size(*w, 0, light) }
        self.steps.size(self.lets, 0, through);
        self.steps.input(0, 0, x);
        self.steps.process();
        self.steps.output(0)[0]
    }
}
/// The sums that were done by hand give what the solver finds with every part of the list, while the light moves, soft and so loud that chips stop.
#[test]
fn by_hand_is_what_the_solver_finds() {
    let (rate, lit) = (4.0 * RATE, lit());
    for (volts, back) in [(0.1, 0.0), (0.1, 0.5), (1.0, 1.0), (8.0, 1.0), (14.0, 0.3)] {
        let (mut ours, mut theirs) = (Phasor::new(rate), Solved::new(rate, back, volts > 1.0));
        ours.feedback(back);
        let (mut off, mut loud, mut sum) = (0.0f64, 0.0f64, 0.0f64);
        let n = (0.1 * rate) as usize;
        for i in 0..n {
            let t = i as f64 / rate;
            let light = 1e-6 * 2000f64.powf(0.5 - 0.5 * (TAU * 15.0 * t).cos());
            let x = volts * (0.7 * (TAU * 147.0 * t).sin() + 0.3 * (TAU * 1330.0 * t).sin()) * (t * 200.0).min(1.0);
            let [y, other] = ours.process([x, -x], light, lit);
            assert!((y + other).abs() < 1e-9);
            let z = theirs.process(x, light, lit);
            off = off.max((y - z).abs());
            sum += (y - z).powi(2);
            loud = loud.max(z.abs());
        }
        println!("{volts} V, FEEDBACK {back}: at most {off:.1e} V apart, {:.1} dB in the mean below the loudest {loud:.2} V; searched {}, the solver missed {}", db((sum / n as f64).sqrt() / loud), ours.searched, theirs.steps.missed);
        assert!(db((sum / n as f64).sqrt() / loud) < if volts > 1.0 { -40.0 } else { -100.0 });
    }
}
/// The numbers are those that `scripts/biphase_circuit.py tested` prints.
#[test]
fn the_sound_path_is_the_one_that_ngspice_has() {
    let mut far = 0;
    let make = |cell: f64, back: f64, way: f64| {
        let mut p = Phasor::new(RATE);
        p.feedback(back);
        move |x: f64| (p.process([x; 2], 1.0 / cell, 1.0 / way)[0], p.searched)
    };
    for (cell, back, way, theirs) in SMALL {
        let mut p = make(cell, back, way);
        let y = bench::answers(RATE, [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0], 1e-3, 0.5, |x| p(x).0);
        let ours = y.map(|y| db(y * 1e3));
        let off = ours.iter().zip(theirs).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("{cell} {back} {way}: {ours:.2?}, ngspice {theirs:?}; off {off:.2} dB");
        far += (off > 0.2) as usize;
    }
    for (hz, volts, cell, back, theirs) in LOUD {
        let mut p = make(cell, back, 4870.0);
        let y: [f64; 5] = bench::harmonics(RATE, hz, volts, 0.3, |x| p(x).0);
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        let off = ours.iter().zip(&theirs[1..]).filter(|x| *x.1 > -60.0).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("{hz} Hz, {volts} V, {cell} {back}: {:.4} {ours:.1?}, ngspice {theirs:?}; off {:.2} dB and {off:.2}; searched {}", y[0], db(y[0] / theirs[0]), p(0.0).1);
        far += (db(y[0] / theirs[0]).abs() > 0.2 || off > 0.5) as usize;
    }
    assert_eq!(far, 0);
}
/// Ohms of the six sensors, FEEDBACK's wiper, ohms of the sensor that lets the turned sound through; dB at the six frequencies.
const SMALL: [(f64, f64, f64, [f64; 6]); 6] = [
    (7000.0, 0.0, 4870.0, [-2.11, -2.15, -0.38, -25.29, -9.09, -4.67]),
    (7000.0, 1.0, 4870.0, [-2.1, -3.49, 0.37, -12.65, -11.44, -9.1]),
    (2000.0, 0.5, 4870.0, [-2.18, -3.32, 1.48, -1.05, -17.52, -3.52]),
    (30000.0, 0.5, 4870.0, [-1.98, -0.15, -15.85, -13.46, -16.54, -0.87]),
    (10000000.0, 1.0, 4870.0, [-1.14, -3.36, -6.48, -7.91, 5.64, 3.7]),
    (7000.0, 0.2, 10000000.0, [-0.36, -0.04, -0.01, -0.03, -0.07, -0.35]),
];
/// Hertz and volts in, ohms of the six sensors, FEEDBACK's wiper; volts of the first harmonic, and dB of the second to the fifth below it.
const LOUD: [(f64, f64, f64, f64, [f64; 5]); 7] = [
    (110.0, 1.0, 7000.0, 0.5, [0.8353, -128.1, -131.6, -134.1, -136.0]),
    (1000.0, 4.0, 7000.0, 0.5, [0.5336, -137.6, -141.1, -143.6, -145.6]),
    (440.0, 6.0, 3000.0, 1.0, [8.5858, -125.4, -34.1, -132.5, -39.4]),
    (200.0, 11.0, 3000.0, 1.0, [11.0176, -117.3, -18.4, -126.7, -33.0]),
    (1000.0, 9.0, 2000.0, 0.8, [7.2771, -153.3, -156.8, -159.3, -161.2]),
    (440.0, 15.0, 7000.0, 0.5, [10.6720, -144.2, -26.6, -129.3, -43.1]),
    (3000.0, 8.0, 2000.0, 1.0, [1.8572, -159.8, -163.3, -165.8, -167.7]),
];
/// The same script's: the LED's milliamperes, and turns a second of both generators, and the lowest and highest volts at both drivers.
#[test]
fn the_sweep_is_the_one_that_ngspice_has() {
    let d = Drawn::get();
    let mut far = 0;
    for (i, theirs) in LAMPS.into_iter().enumerate() {
        let volts = i as f64 - 5.5;
        let ours = 1e3 * d.amperes(volts) as f64;
        println!("{volts} V: {ours:.3} mA, ngspice {theirs}");
        far += ((ours - theirs).abs() > 0.02 + 0.01 * theirs) as usize;
    }
    for (square, depth, a_by_foot, b_by, reversed, foot, rate_by_foot, theirs) in SWEPT {
        let s = Switches { rate_by_foot, square, a_by_foot, b_by, reversed };
        let h = Hands { hertz: [theirs[0], theirs[1]], depth: [depth; 2], foot };
        if rate_by_foot {
            let ours = d.hertz_by_foot(foot);
            println!("by the pedal at {foot}: {ours:.3} Hz, ngspice {}", theirs[0]);
            far += ((ours / theirs[0] - 1.0).abs() > 0.03) as usize;
        }
        let mut m = Sweep::new(6000.0);
        let y: Vec<[f64; 2]> = (0..60_000).map(|_| m.driven(&s, &h)).skip(30_000).collect();
        let ours = [0, 1].map(|k| y.iter().fold([f64::MAX, f64::MIN], |[a, b], y| [a.min(y[k]), b.max(y[k])])).concat();
        let off = ours.iter().zip(&theirs[2..]).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("{square:?} {depth} {a_by_foot} {b_by} {reversed} {foot}: {ours:.3?}, ngspice {:?}; off {off:.3} V", &theirs[2..]);
        far += (off > 0.1) as usize;
    }
    assert_eq!(far, 0);
}
/// At the driver -5.5, -4.5 and so on to 5.5 V.
const LAMPS: [f64; 12] = [0.0, 0.082, 0.501, 0.936, 1.437, 2.163, 3.332, 4.947, 6.858, 8.944, 11.139, 13.407];
type Row = ([bool; 2], f64, bool, usize, bool, f64, bool, [f64; 6]);
/// Each generator's SHAPE at square, DEPTH, whether the pedal sweeps A, what sweeps B, SYNC at REV, the pedal, and whether it sets the rate.
const SWEPT: [Row; 7] = [
    ([false, false], 1.0, false, 1, false, 0.0, false, [9.713, 8.538, -5.072, 5.072, -4.99, 5.036]),
    ([false, false], 0.5, false, 0, true, 0.0, false, [9.714, 8.538, -2.523, 2.559, -2.379, 2.379]),
    ([true, true], 1.0, false, 1, false, 0.0, false, [1.158, 1.951, -4.329, 4.329, -4.078, 4.148]),
    ([true, true], 0.7, false, 1, true, 0.0, false, [21.869, 19.707, -1.632, 1.657, -2.27, 2.271]),
    ([false, false], 1.0, false, 0, false, 0.6, true, [6.295, 8.538, -5.071, 5.071, -5.069, 5.069]),
    ([false, false], 1.0, true, 2, false, 0.5, false, [9.713, 19.707, 5.204, 5.204, 5.202, 5.202]),
    ([false, false], 0.6, true, 2, true, 1.0, false, [9.713, 19.707, 6.182, 6.182, -5.792, -5.792]),
];
/// The first of the generators by its own RATE pot, as ngspice has it: what the knobs go from and to.
#[test]
fn the_rates_are_those_of_the_pots() {
    for (ours, theirs) in RATES.iter().zip(ENDS) { for (a, b) in ours.iter().zip(theirs) { println!("{a} {b}"); assert!((a / b - 1.0).abs() < 0.02) } }
}
/// `scripts/biphase_circuit.py turns`
const ENDS: [[f32; 2]; 2] = [[0.0996, 21.8694], [0.1018, 19.7076]];

fn finer() -> usize { std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap()) }
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let chord = |i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / 48000.0).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..48_000).map(|_| noise.next()).collect();
    for (name, loud) in [("chord", 0.0), ("chord", 0.1), ("chord", 1.0), ("noise", 1.0), ("noise", 10.0)] {
        for v in [starts(), with(&[("feedback_a", 1.0), ("feedback_b", 1.0)])] {
            let mut r = Twofold::finer(48e3, finer());
            let x: Vec<f32> = (0..48_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); std::hint::black_box(through(&mut r, &v, x)); t.elapsed().as_secs_f64() * 48e3 / x.len() as f64 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{name} {loud}, FEEDBACK {}: {:.1} % of a core at a quarter of the blocks, {:.1} at half; searched {}", v[6], 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2], r.a.searched + r.b.searched);
        }
    }
}
#[test]
fn a_microvolt_is_not_heard() {
    let lit = lit();
    for (cell, back) in [(7e3, 0.0), (7e3, 1.0), (1e7, 1.0), (1.6e3, 1.0)] {
        for volts in [0.3, 9.0] {
            let play = |nudge: f64| {
                let mut p = Phasor::new(RATE);
                p.feedback(back);
                (0..96_000).map(|i| p.process([volts * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2], 1.0 / cell, lit)[0]).collect::<Vec<f64>>()
            };
            let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
            println!("{cell:.0e} ohms, {back}, {volts} V: {most:.1e} V");
            assert!(most < 1e-5);
        }
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, all knobs jumping, and the loudest samples that are let in: it stays within its supplies, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    for sr in [8e3, 48e3, 384e3] {
        let mut r = Twofold::new(sr);
        let mut noise = crate::Noise::new(3);
        for i in 0..300 {
            let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
            let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
            if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
            let v: [f32; KNOBS] = std::array::from_fn(|k| { let knob = &INFO.knobs[k]; let x = knob.min + (knob.max - knob.min) * (0.5 + 0.5 * noise.next()); if knob.unit == Unit::Step { x.round() } else { x } });
            r.run(&v, &mut x, &mut y);
            assert!(x.iter().chain(&y).all(|x| x.abs() < 30.0), "{} in block {i}", most(&x).max(most(&y)));
        }
        println!("{sr} Hz: searched {}", r.a.searched + r.b.searched);
        r.clear();
        assert!(most(&through(&mut r, &starts(), &[0.0; 48_000])) < 1e-15);
    }
}
/// Something loud, and then silence or a trace of hiss, with FEEDBACK up, wherever the light is: nothing goes on sounding.
fn nothing_howls_at(sr: f64) {
    let mut worst = (0.0f32, String::new());
    for (kind, name) in ["a full-scale click", "a burst of 5 V", "noise at 3 times full scale"].into_iter().enumerate() {
        for back in [0.5, 1.0] {
            // all the ways that the light can stand still, by the pedal, and moving as fast as it goes
            for (depth, pedal, by, rate) in [(0.0, 0.0, 2.0, 0.1), (0.3, 1.0, 2.0, 0.1), (0.6, 1.0, 2.0, 0.1), (1.0, 1.0, 2.0, 0.1), (1.0, 0.0, 0.0, 22.1)] {
                for input in [0.0, 1.0] {
                    for sync in [0.0, 1.0] {
                        for hiss in [0.0, 3e-5] {
                            let v = with(&[("feedback_a", back), ("feedback_b", back), ("depth_a", depth), ("depth_b", depth), ("pedal", pedal), ("sweep_a", (by == 2.0) as u8 as f32), ("sweep_b", by), ("rate_1", rate), ("shape_1", (by == 0.0) as u8 as f32), ("input_b", input), ("sync", sync)]);
                            let mut noise = crate::Noise::new(9);
                            let (loud, end) = ((0.05 * sr) as usize, (0.35 * sr) as usize);
                            let x: Vec<f32> = (0..end).map(|i| {
                                let t = i as f64 / sr;
                                hiss * noise.next() + if i >= loud { 0.0 } else { match kind { 0 => (i == loud - 1) as u8 as f32, 1 => if t % 250e-6 < 100e-6 { 5.0 } else { 0.0 }, _ => 3.0 * noise.next() } }
                            }).collect();
                            let [l, r] = both(&mut Twofold::new(sr as f32), &v, &x);
                            // what the input's capacitor holds dies away slowly, and is no howl
                            let quick = |y: &[f32]| most(&y[end - (0.04 * sr) as usize..].windows(1 + (sr / 2e3) as usize).map(|w| w[w.len() - 1] - w[0]).collect::<Vec<_>>());
                            let left = quick(&l).max(quick(&r));
                            if left > worst.0 { worst = (left, format!("{name}, FEEDBACK {back}, DEPTH {depth}, pedal {pedal}, sweep {by}, input {input}, sync {sync}, hiss {hiss:.0e}")) }
                        }
                    }
                }
            }
        }
    }
    println!("{sr} Hz: the loudest left is {:.1e}, after {}", worst.0, worst.1);
    assert!(worst.0 < 2e-3);
}
#[test]
fn nothing_loud_starts_a_howl_at_44100() { nothing_howls_at(44.1e3) }
#[test]
fn nothing_loud_starts_a_howl_at_48000() { nothing_howls_at(48e3) }
#[test]
fn nothing_loud_starts_a_howl_at_88200() { nothing_howls_at(88.2e3) }
#[test]
fn nothing_loud_starts_a_howl_at_96000() { nothing_howls_at(96e3) }
#[test]
fn nothing_loud_starts_a_howl_at_192000() { nothing_howls_at(192e3) }
/// At the usual rates it does the same, by the envelope of what it lets through.
#[test]
fn other_rates_agree() {
    let play = |sr: f64, v: &[f32; KNOBS]| {
        let x: Vec<f32> = (0..(1.5 * sr) as usize).map(|i| { let t = i as f64 / sr; ((1..=20).map(|n| (TAU * 110.0 * n as f64 * t).sin() / n as f64).sum::<f64>() * 0.1) as f32 }).collect();
        through(&mut Twofold::new(sr as f32), v, &x).chunks((sr / 20.0) as usize).take(29).map(rms).collect::<Vec<f64>>()
    };
    for v in [starts(), with(&[("feedback_a", 1.0), ("feedback_b", 1.0)]), with(&[("shape_1", 1.0), ("rate_1", 3.0), ("depth_a", 1.0), ("depth_b", 1.0)]), with(&[("rate_by", 1.0), ("pedal", 0.7), ("sync", 1.0)])] {
        let at_48 = play(48e3, &v);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let off = play(sr, &v).iter().zip(&at_48).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
            println!("{sr}: at most {off:.2} dB off 48 kHz's in a twentieth of a second");
            assert!(off < 0.6);
        }
    }
}
/// Moving a knob makes no sound of its own, and a host's coarse steps add no corners to what a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    let turn = |x: &[f32], which: usize, block: usize| {
        let (mut r, mut out) = (Twofold::new(48e3), vec![]);
        for (i, x) in x.chunks(block).enumerate() {
            let knob = &INFO.knobs[which];
            let at = knob.min + (knob.max - knob.min) * (0.5 - 0.5 * (TAU as f32 * 2.0 * (i * block) as f32 / 48e3).cos());
            let mut v = starts();
            v[which] = if knob.unit == Unit::Step { at.round() } else { at };
            out.extend(through(&mut r, &v, x));
        }
        out
    };
    let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
    let tone = sine(48e3, 440.0, 0.3, 1.0);
    for which in 0..KNOBS {
        let silent = most(&turn(&[0.0; 48_000], which, 480));
        let (stepped, smooth) = (turn(&tone, which, 512), turn(&tone, which, 1));
        println!("{}: silence {silent:.1e}; bends {:.5} against {:.5}", INFO.knobs[which].id, quick(&stepped[4800..]), quick(&smooth[4800..]));
        // a switch goes over at another moment of the tone
        let more = if matches!(INFO.knobs[which].unit, Unit::Step) { 1.5 } else { 1.3 };
        assert!(silent < 1e-15 && quick(&stepped[4800..]) < more * quick(&smooth[4800..]));
    }
}
/// What it bends folds back.
#[test]
fn bending_folds_little_back() {
    let sr = 48e3;
    let mut far = false;
    for hz in [441.7, 1102.0, 3110.0] {
        for loud in [1.0, 5.0, 10.0] {
            let limit = if loud > 9.0 { -25.0 } else { -60.0 };
            let v = with(&[("feedback_a", 0.7), ("feedback_b", 0.7), ("depth_a", 0.3), ("depth_b", 0.3), ("sweep_a", 1.0), ("sweep_b", 2.0), ("pedal", 0.5)]);
            let y = through(&mut Twofold::finer(sr as f32, finer()), &v, &sine(sr, hz, loud, 1.5));
            let bands = |hz: &[f64]| bench::heard(&y[24_000..72_000], sr, hz);
            let folds: Vec<f64> = (1..(400e3 / hz) as usize).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 20.0 && *x < 20e3 && (x % hz).min(hz - x % hz) > 20.0).collect();
            let whole = bands(&(1..=(20e3 / hz) as usize).map(|n| hz * n as f64).collect::<Vec<_>>()).into_iter().fold(0.0, f64::max);
            let folded = bands(&folds).into_iter().fold(0.0, f64::max);
            println!("{hz} Hz at {loud}: folded {:.1} dB", db(folded / whole));
            far |= db(folded / whole) > limit;
        }
    }
    assert!(!far);
}
/// The sweep is worked out some thousand times a second: eight times as often changes next to nothing.
#[test]
fn the_sweep_is_worked_out_often_enough() {
    for (shape, rate, sync) in [(0.0, 0.3, 0.0), (0.0, 1.5, 0.0), (0.0, 22.1, 1.0), (1.0, 3.0, 0.0), (1.0, 22.1, 1.0)] {
        let v = with(&[("rate_1", rate), ("shape_1", shape), ("depth_a", 1.0), ("depth_b", 1.0), ("sync", sync)]);
        let pitch = |hz: f64| {
            let mut m = Sweep::new(hz);
            let h = Hands { hertz: hertz(&v), depth: [1.0; 2], foot: 0.0 };
            let every = (hz / 6000.0) as usize;
            let s = switches(&v);
            m.clear(&s, &h);
            (0..(2.0 * hz) as usize).map(|_| m.step(&s, &h)).skip(every - 1).step_by(every).map(|g| g.map(|g| (g + 1.0 / 220e3).log2())).collect::<Vec<_>>()
        };
        let ours = pitch(6000.0);
        let far = [f64::min, f64::max].map(|f| ours[6000..].iter().map(|x| x[0]).reduce(f).unwrap());
        let cents = ours.iter().zip(pitch(48_000.0)).fold(0.0f64, |m, (a, b)| m.max(1200.0 * (a[0] - b[0]).abs().max((a[1] - b[1]).abs())));
        println!("square {shape}, {rate} Hz, REV {sync}: notches at most {cents:.0} cents apart; they go {:.1} octaves", far[1] - far[0]);
        assert!(cents < 60.0);
    }
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for back in [0.0, 1.0] {
        for loud in [0.3, 10.0] {
            let v = with(&[("feedback_a", back), ("feedback_b", back)]);
            let mut r = Twofold::new(48e3);
            through(&mut r, &v, &sine(48e3, 110.0, loud, 0.5));
            let y = through(&mut r, &v, &vec![0.0; (TAIL_S * 48e3) as usize]);
            let left = most(&y[y.len() - 480..]);
            println!("{loud}, {back}: {left:.1e} after {TAIL_S} s");
            assert!(left < 1e-4);
        }
    }
}
/// What goes where: in a row, both sides carry both phasors; side by side each has its own; and a foot switch lets its phasor's sound through as it came.
#[test]
fn the_phasors_are_joined_as_the_switch_says() {
    let x = sine(48e3, 997.0, 0.1, 1.0);
    let sides = |v: &[f32; KNOBS], l: f32, r: f32| {
        let (mut a, mut b): (Vec<f32>, Vec<f32>) = x.iter().map(|x| (x * l, x * r)).unzip();
        Twofold::new(48e3).run(v, &mut a, &mut b);
        (a, b)
    };
    let off = |v: &[(&str, f32)]| { let mut all = vec![("on_a", 0.0), ("on_b", 0.0)]; all.extend(v); with(&all) };
    // off, each lets all but a little through
    for input in 0..3 {
        let (l, r) = sides(&off(&[("input_b", input as f32)]), 1.0, if input == 0 { 1.0 } else { 0.0 });
        println!("input {input}, both off, left only: {:.2} {:.2} dB", rms(&l[9600..]) - rms(&x), rms(&r[9600..]) - rms(&x));
        assert!((rms(&l[9600..]) - rms(&x)).abs() < 1.0);
        assert!(if input == 0 { (rms(&r[9600..]) - rms(&x)).abs() < 1.0 } else { most(&r) < 1e-9 });
    }
    // each foot switch is its own phasor's: side by side, the left is as with both off when A is off, and the right as with both on
    let side_by_side = |a: f32, b: f32| sides(&with(&[("input_b", 0.0), ("on_a", a), ("on_b", b)]), 1.0, 1.0);
    let (on, off, a, b) = (side_by_side(1.0, 1.0), side_by_side(0.0, 0.0), side_by_side(1.0, 0.0), side_by_side(0.0, 1.0));
    assert!(on.0 != off.0 && on.1 != off.1);
    assert!(a.0 == on.0 && a.1 == off.1 && b.0 == off.0 && b.1 == on.1);
    // and both sides of a stereo sound go into both
    let [l, r] = [(1.0, 0.0), (0.0, 1.0)].map(|(l, r)| sides(&with(&[("input_b", 0.0)]), l, r));
    assert!(l == r && most(&l.0) > 0.01 && most(&l.1) > 0.01);
    // side by side: what A does isn't heard on the right, nor what B does on the left
    for (knob, side) in [("depth_a", 1), ("depth_b", 0)] {
        let [p, q] = [0.2, 1.0].map(|x| sides(&with(&[("input_b", 0.0), (knob, x)]), 1.0, 1.0));
        let (same, other) = if side == 1 { (p.1 == q.1, p.0 != q.0) } else { (p.0 == q.0, p.1 != q.1) };
        assert!(same && other, "{knob}");
        // in a row it is heard on both
        let [p, q] = [0.2, 1.0].map(|x| sides(&with(&[("input_b", 1.0), (knob, x)]), 1.0, 1.0));
        assert!(p.0 != q.0 && p.1 != q.1, "{knob}");
        assert!(p.0 == p.1, "the two sides of a sound in the middle stay alike in a row");
    }
}
/// The switch before phasor B glides: no step from one sample to the next is a large part of all that it changes.
#[test]
fn the_switch_before_b_glides() {
    let x = sine(48e3, 82.0, 0.3, 0.6);
    for (from, to) in [(0.0, 1.0), (1.0, 0.0), (1.0, 2.0), (2.0, 1.0), (0.0, 2.0), (2.0, 0.0)] {
        let play = |to: f32| {
            let (mut r, mut all) = (Twofold::new(48e3), [vec![], vec![]]);
            for (x, input) in [(&x[..14_500], from), (&x[14_500..], to)] {
                let (mut a, mut b) = (x.to_vec(), x.iter().map(|x| 0.3 * x).collect::<Vec<_>>());
                r.run(&with(&[("input_b", input), ("depth_a", 0.3)]), &mut a, &mut b);
                all[0].extend(a);
                all[1].extend(b);
            }
            all
        };
        let (turned, still) = (play(to), play(from));
        for side in 0..2 {
            let by: Vec<f32> = turned[side].iter().zip(&still[side]).map(|(a, b)| a - b).collect();
            let step = most(&by.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>()) / most(&by);
            println!("INPUT B {from} to {to}, side {side}: changes {:.3}, by at most {:.1} % of that in a sample", most(&by), 100.0 * step);
            assert!(step < 0.05);
        }
    }
}
/// What the knobs should mean for what moves the light: typed here again, not read from `twofold`.
struct Means { s: Switches, h: Hands, on: [bool; 2] }
fn means(rate_by_foot: bool, square: bool, a_by_foot: bool, b_by: usize, reversed: bool, depth: [f64; 2], foot: f64, on: [bool; 2]) -> Means {
    Means { s: Switches { rate_by_foot, square: [square, false], a_by_foot, b_by, reversed }, h: Hands { hertz: [3.0, 1.1], depth, foot }, on }
}
/// The sensors follow the knobs as a sum of its own has them, worked out with every sample: hands that glide at 16 Hz, the volts at the drivers, the LED's current and each sensor's own way there.
#[test]
fn the_light_goes_where_the_knobs_send_it() {
    let still = [0.5, 0.7];
    let both = [true; 2];
    let knobs: [[f32; 10]; 8] = [
        // rate_by, shape_1, sweep_a, sweep_b, sync, depth_a, depth_b, pedal, on_a, on_b
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.7, 0.0, 1.0, 1.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0],
        [0.0, 1.0, 0.0, 1.0, 1.0, 0.5, 0.7, 0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0, 0.0, 1.0, 0.5, 0.7, 1.0, 1.0, 0.0],
        [0.0, 0.0, 1.0, 2.0, 0.0, 0.5, 0.7, 0.1, 0.0, 0.0],
        [0.0, 0.0, 1.0, 2.0, 1.0, 0.5, 0.7, 0.9, 1.0, 1.0],
        [1.0, 0.0, 0.0, 1.0, 0.0, 0.5, 0.7, 0.9, 1.0, 1.0],
        [1.0, 1.0, 0.0, 0.0, 1.0, 0.5, 0.7, 0.3, 1.0, 1.0],
    ];
    let meant = [
        means(false, false, false, 0, false, still, 0.0, both),
        means(false, false, false, 0, false, [1.0, 0.0], 0.0, both),
        means(false, true, false, 1, true, still, 0.0, [false, true]),
        means(false, false, true, 0, true, still, 1.0, [true, false]),
        means(false, false, true, 2, false, still, 0.1, [false; 2]),
        means(false, false, true, 2, true, still, 0.9, both),
        means(true, false, false, 1, false, still, 0.9, both),
        means(true, true, false, 0, true, still, 0.3, both),
    ];
    let d = Drawn::get();
    let (mut r, mut sweep) = (Twofold::new(48e3), Sweep::new(48e3));
    let mut h = meant[0].h;
    let mut cells = sweep.clone().driven(&meant[0].s, &h).map(|v| Coupled::steady(d.amperes(v)));
    // the foot switch's LED by ngspice's sort of sum: 15 V less 1.763 over 2.7 k
    let foot = |on: bool| if on { 4.903e-3 } else { 0.0 };
    let mut feet = meant[0].on.map(|on| Coupled::steady(foot(on)));
    let (glide, mut far) = (1.0 - (-TAU * 16.0 / 48e3).exp(), false);
    for (row, (k, m)) in knobs.iter().zip(&meant).enumerate() {
        let names = ["rate_by", "shape_1", "sweep_a", "sweep_b", "sync", "depth_a", "depth_b", "pedal", "on_a", "on_b"];
        let mut v: Vec<(&str, f32)> = names.into_iter().zip(*k).collect();
        v.extend([("rate_1", 3.0), ("rate_2", 1.1)]);
        let v = with(&v);
        let mut off = [0.0f64; 4];
        for _ in 0..4000 {
            both_sides_of_nothing(&mut r, &v);
            for _ in 0..8 {
                for (x, to) in h.depth.iter_mut().zip(m.h.depth) { *x += (to - *x) * glide }
                h.foot += (m.h.foot - h.foot) * glide;
                let volts = sweep.driven(&m.s, &h);
                for (c, v) in cells.iter_mut().zip(volts) { c.step(d.amperes(v), 1.0 / 48e3) }
                for (c, on) in feet.iter_mut().zip(m.on) { c.step(foot(on), 1.0 / 48e3) }
            }
            for (i, c) in cells.iter().chain(&feet).enumerate() {
                let way = |siemens: f64| 1200.0 * (siemens + 1.0 / 220e3).log2();
                off[i] = off[i].max((way(r.light[i]) - way(1.0 / c.ohms() as f64)).abs());
            }
        }
        println!("row {row}: at most {off:.0?} cents apart");
        // at the edges of a quick square, ours takes larger steps
        far |= off.iter().any(|x| *x > if row == 7 { 100.0 } else { 30.0 });
    }
    assert!(!far);
}
fn both_sides_of_nothing(r: &mut Twofold, v: &[f32; KNOBS]) { r.run(v, &mut [0.0; 8], &mut [0.0; 8]) }
/// While nothing sounds, the sweep goes on.
#[test]
fn the_sweep_goes_on_in_silence() {
    let v = with(&[("rate_1", 1.3), ("sweep_b", 1.0), ("rate_2", 0.7)]);
    for seconds in [0.1, 0.77, 1.7, 3.1] {
        let after = |rests: bool| {
            let mut r = Twofold::new(48e3);
            through(&mut r, &v, &sine(48e3, 440.0, 0.3, 0.5));
            let n = (seconds * 48e3) as usize;
            if rests { r.rest(&v, n); r.wake() } else { through(&mut r, &v, &vec![0.0; n]); }
            through(&mut r, &v, &sine(48e3, 440.0, 0.3, 0.02));
            r.light
        };
        let (a, b) = (after(false), after(true));
        let off = a.iter().zip(b).fold(0.0f64, |m, (a, b)| m.max(1200.0 * (a / b).log2().abs()));
        println!("{seconds} s of silence: the sensors at most {off:.1} cents from where they are without a rest");
        assert!(off < 30.0);
    }
}
/// What a host's meters show.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..240_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    for (name, v) in [("as it starts", starts()), ("no feedback", with(&[("feedback_a", 0.0), ("feedback_b", 0.0)])), ("full feedback", with(&[("feedback_a", 1.0), ("feedback_b", 1.0)])), ("side by side", with(&[("input_b", 0.0)]))] {
        let [l, r] = both(&mut Twofold::new(48e3), &v, &x);
        println!("{name}: {:+.1} and {:+.1} dB, peak {:.2} for {:.2}", rms(&l) - rms(&x), rms(&r) - rms(&x), most(&l), most(&x));
        assert!((rms(&l) - rms(&x)).abs() < 8.0);
    }
}
