use super::*;
use std::f64::consts::TAU;
use synth_dsp::bench;

const RATE: f64 = 96_000.0;
fn db(x: f64) -> f64 { 20.0 * x.log10() }

/// A loud chord through each: played from its tangent it is as solved whole. At these levels the organ plays 30 V or so on its line.
#[test]
fn they_are_as_the_solver() {
    let compare = |name: &str, size: f64, a: &mut dyn FnMut(f64) -> f64, b: &mut dyn FnMut(f64) -> f64| {
        let (mut off, mut all) = (0.0, 0.0);
        for i in 0..96_000 {
            let t = i as f64 / RATE;
            let x = size * [82.4, 164.8, 247.1, 1415.3].iter().map(|f| (TAU * f * t).sin()).sum::<f64>();
            let (y, z) = (a(x), b(x));
            (off, all) = (off + (y - z).powi(2), all + z * z);
        }
        let far = db((off / all).sqrt());
        println!("{name}: {far:.1} dB below the sound");
        let took = |f: &mut dyn FnMut(f64) -> f64| {
            let (start, mut sum) = (std::time::Instant::now(), 0.0);
            for i in 0..19_200 { sum += f(size * (TAU * 220.0 * i as f64 / RATE).sin()) }
            (start.elapsed().as_secs_f64() * 500.0, sum)
        };
        println!("{name}: {:.1} % of a core by the solver, {:.1} % from its tangent", took(b).0, took(a).0);
        assert!(far < -85.0, "{name}");
    };
    // the load that the circuits are drawn with, so that the solver rests in the same place
    let load = Load { bars: 1e-3, pedals: 0.0, lifted: false };
    let (mut a, mut b) = (mixer::Mixer::new(RATE), mixer::Mixer::whole(RATE, load));
    a.slide(load);
    compare("mixer", 5e-6, &mut |x| a.process(x, 0.1 * x, 1e4 * x, 0.0)[0], &mut |x| { for (i, x) in [1.1 * x, -x, 1e4 * x].into_iter().enumerate() { b.input(i + 2, 0, x) } b.process(); b.output(0)[0] });
    let (mut a, mut b) = (output::Output::new(RATE), output::Output::whole(RATE));
    a.slide(0.82, false);
    a.press(1.0);
    compare("output", 2.0, &mut |x| a.process([x, 0.0]), &mut |x| { b.input(3, 0, x); b.process(); b.output(0)[0] / output::TURNS });
    let (mut a, mut b) = (vibrato::Driver::new(RATE), vibrato::Driver::whole(RATE, load));
    a.slide(load);
    compare("vibrato's driver", 1e-5, &mut |x| a.process(x, 0.0), &mut |x| { b.input(3, 0, x); b.input(4, 0, -x); b.process(); b.output(0)[0] });
    let (mut a, mut b) = (percussion::Percussion::new(RATE), percussion::Percussion::whole(RATE));
    a.slide(false);
    // both start where the charge is halfway gone
    let gone = 21.0 - 27.9;
    for _ in 0..200_000 { a.pair.process([gone; 2]); for i in [2, 3] { b.input(i, 0, 21.0) } b.process() }
    compare("percussion's pair", 1.0, &mut |x| a.pair.process([gone + x, gone - x])[0], &mut |x| { b.input(2, 0, 21.0 + x); b.input(3, 0, 21.0 - x); b.process(); b.output(0)[0] });
}
#[test]
#[ignore = "prints how long each takes"]
fn what_they_cost() {
    let run = |name: &str, f: &mut dyn FnMut(f64) -> f64| {
        let mut sum = 0.0;
        let start = std::time::Instant::now();
        for i in 0..192_000 { let t = i as f64 / RATE; sum += f([82.4, 164.8, 247.1, 415.3].iter().map(|f| (TAU * f * t).sin()).sum::<f64>()) }
        println!("{name}: {:.2} % of a core ({sum:.1e})", 50.0 * start.elapsed().as_secs_f64());
    };
    let (mut m, mut o, mut v, mut p, mut l) = (mixer::Mixer::new(RATE), output::Output::new(RATE), vibrato::Driver::new(RATE), percussion::Percussion::new(RATE), vibrato::Line::new(RATE));
    run("mixer", &mut |x| m.process(1e-8 * x, 0.0, 0.0, 0.0)[0]);
    run("output", &mut |x| o.process([2.0 * x, 0.5 * x]));
    run("vibrato's driver", &mut |x| v.process(1e-8 * x, 0.0));
    run("line", &mut |x| { l.process(x); l.scan(2, 0.3) });
    run("percussion", &mut |x| p.process(1e-3 * x, false, false));
    println!("missed {} {} {} {} {}", m.solved.missed, o.solved.missed, v.solved.missed, p.strike.missed, p.pair.missed);
}
/// What they give for small tones, before anything is compared: amperes or volts in, volts out.
#[test]
fn small_tones() {
    for hz in [32.0, 64.0, 130.0, 500.0, 1000.0, 3000.0, 6000.0] {
        let (mut m, mut o, mut v, mut l) = (mixer::Mixer::new(RATE), output::Output::new(RATE), vibrato::Driver::new(RATE), vibrato::Line::new(RATE));
        m.slide(Load::default());
        v.slide(Load::default());
        o.slide(0.82, false);
        let a: [f64; 1] = bench::harmonics(RATE, hz, 1e-8, 0.3, |x| m.process(x, 0.0, 0.0, 0.0)[0]);
        let b: [f64; 1] = bench::harmonics(RATE, hz, 1.0, 0.3, |x| o.process([x, 0.0]));
        let c: [f64; 1] = bench::harmonics(RATE, hz, 1e-8, 0.3, |x| v.process(x, 0.0));
        let d: [f64; 1] = bench::harmonics(RATE, hz, 1.0, 0.3, |x| { l.process(x); l.plate(2, 8) });
        let (mut m, mut p) = (mixer::Mixer::new(RATE), percussion::Percussion::new(RATE));
        m.slide(Load::default());
        let e: [f64; 1] = bench::harmonics(RATE, hz, 1.0, 0.3, |x| m.process(0.0, 0.0, x, 0.0)[0]);
        let f: [f64; 1] = bench::harmonics(RATE, hz, 1e-3, 0.3, |x| p.process(x, false, false));
        println!("{hz} Hz: mixer {:.2} V, output {:.2}, driver {:.2} V, end of the line {:.2} dB, scanner's way {:.2}, percussion {:.3} V", a[0], b[0], c[0], db(d[0]), e[0], f[0]);
    }
}

/// What every row below was taken at, and how ngspice did it: `scripts/tonewheel_circuit.py tested`, whose circuits are whole and were typed from the drawing.
const HERTZ: [f64; 7] = [34.0, 66.0, 130.0, 500.0, 1000.0, 3000.0, 6000.0];
#[derive(Clone, Copy, Debug)]
enum From { Bars, Scan { setting: usize, plate: usize, chorus: bool }, Drum }
/// Everything between the drawbars and the line, as the engine joins it. `pedal`, `tone`, and whether VOLUME is at SOFT.
fn whole(from: From, pedal: f64, tone: f64, soft: bool) -> impl FnMut(f64) -> f64 { joined(from, pedal, tone, soft, false) }
/// `lifted`: percussion is on, and not SOFT.
fn joined(from: From, pedal: f64, tone: f64, soft: bool, lifted: bool) -> impl FnMut(f64) -> f64 {
    let (mut m, mut o, mut v, mut l) = (mixer::Mixer::new(RATE), output::Output::new(RATE), vibrato::Driver::new(RATE), vibrato::Line::new(RATE));
    m.slide(Load { lifted, ..Load::default() });
    v.slide(Load::default());
    o.slide(tone, soft);
    o.press(output::share(pedal));
    l.open(matches!(from, From::Scan { chorus: true, .. }));
    move |x| {
        let y = match from {
            From::Bars => m.process(x, 0.0, 0.0, 0.0),
            From::Scan { setting, plate, .. } => {
                l.process(v.process(x, 0.0));
                m.process(0.0, 0.0, l.plate(setting, plate), 0.0)
            }
            From::Drum => m.process(0.0, 0.0, 0.0, x),
        };
        o.process(y)
    }
}
#[test]
fn small_tones_are_ngspices() {
    let scan = |plate, chorus| From::Scan { setting: 2, plate, chorus };
    let rows = [
        ("without vibrato, the pedal down", From::Bars, 1.0, 0.82, false, [138.06, 139.29, 139.29, 135.48, 131.12, 124.24, 119.46]),
        ("half down", From::Bars, 0.5, 0.82, false, [135.01, 134.07, 133.02, 129.23, 124.88, 118.01, 113.62]),
        ("up", From::Bars, 0.0, 0.82, false, [133.21, 129.43, 121.91, 107.87, 103.38, 101.65, 103.61]),
        ("SOFT", From::Bars, 1.0, 0.82, true, [133.39, 134.3, 133.28, 125.54, 120.52, 116.04, 113.88]),
        ("tone at 0", From::Bars, 1.0, 0.0, false, [138.05, 139.21, 138.97, 132.4, 124.84, 114.27, 108.76]),
        ("with vibrato, at place 0", scan(0, false), 1.0, 0.82, false, [137.57, 139.2, 139.58, 139.26, 138.59, 136.88, 133.56]),
        ("at place 18", scan(8, false), 1.0, 0.82, false, [136.53, 138.32, 139.12, 139.77, 138.79, 135.51, 126.08]),
        ("chorus, at place 18", scan(8, true), 1.0, 0.82, false, [139.9, 141.15, 141.31, 137.3, 139.34, 134.71, 132.45]),
        ("percussion", From::Drum, 1.0, 0.82, false, [16.57, 17.58, 17.8, 17.31, 16.88, 15.8, 13.64]),
    ];
    for (name, from, pedal, tone, soft, want) in rows {
        let size = if matches!(from, From::Drum) { 1e-3 } else { 1e-9 };
        let got = HERTZ.map(|hz| {
            db(bench::harmonics::<1>(RATE, hz, size, 0.5, whole(from, pedal, tone, soft))[0] / size)
        });
        let off: [f64; 7] = std::array::from_fn(|i| got[i] - want[i]);
        println!("{name}: {off:.2?} dB from ngspice");
        // the cathodes that are held still here move a little in the whole circuit, most at the lowest tones; and what the pedal's capacitor takes from the ladder is right for half way
        let most = if pedal == 0.0 { [0.5, 0.3, 0.4, 0.35, 0.35, 0.55, 0.9] } else { [0.6, 0.25, 0.2, 0.25, 0.2, 0.4, 0.45] };
        for (i, off) in off.into_iter().enumerate() { assert!(off.abs() < most[i], "{name}, {} Hz: {off:.2}", HERTZ[i]) }
    }
}
/// Percussion on NORMAL: R1 and what lies across it are in.
#[test]
fn the_drop_with_percussion_is_ngspices() {
    let want = [125.26, 130.65, 134.38, 133.45, 129.32, 122.5, 117.72];
    let off: [f64; 7] = std::array::from_fn(|i| db(bench::harmonics::<1>(RATE, HERTZ[i], 1e-9, 0.5, joined(From::Bars, 1.0, 0.82, false, true))[0] / 1e-9) - want[i]);
    println!("{off:.2?} dB from ngspice");
    for (off, most) in off.iter().zip([0.6, 0.25, 0.2, 0.2, 0.2, 0.2, 0.2]) { assert!(off.abs() < most) }
}
/// Below all tones, where only the coupling capacitors decide; ngspice had its cathodes held as they are here.
#[test]
fn the_lowest_end_is_ngspices() {
    for (name, from, size, want) in [("drawbars", From::Bars, 1e-9, [79.72, 122.3, 138.73]), ("percussion", From::Drum, 1e-3, [-43.07, 0.23, 16.79])] {
        for (hz, want) in [3.0, 10.0, 34.0].into_iter().zip(want) {
            let off = db(bench::harmonics::<1>(RATE, hz, size, 3.0, whole(from, 1.0, 0.82, false))[0] / size) - want;
            println!("{name}, {hz} Hz: {off:.2} dB from ngspice");
            assert!(off.abs() < 0.3);
        }
    }
}
/// What the charge does while nothing is heard is what it does while something is, also down from FAST to SLOW.
#[test]
fn the_charge_rests_as_it_plays() {
    for (held, fast, from) in [(false, false, 31.4), (false, true, 15.0), (false, false, 15.0), (true, true, 31.4), (true, false, 27.9)] {
        let (mut a, mut b) = (percussion::Percussion::new(RATE), percussion::Percussion::new(RATE));
        (a.charge, b.charge) = (from, from);
        for _ in 0..9600 { a.process(0.0, held, fast); }
        b.rest(9600.0, held, fast);
        println!("held {held}, fast {fast}, from {from} V: {:.4} and {:.4}", a.charge, b.charge);
        assert!((a.charge - b.charge).abs() < 1e-3 && (a.charge - from).abs() > 0.1);
    }
}
#[test]
fn loud_tones_are_ngspices() {
    let near = |name: &str, y: [f64; 5], want: [f64; 5]| {
        let d = std::array::from_fn::<f64, 5, _>(|i| if i == 0 { db(y[0] / want[0]) } else { db(y[i] / y[0]) - want[i] });
        println!("{name}: {:.4} V, harmonics {:.1?}; {d:.2?} dB from ngspice", y[0], [1, 2, 3, 4].map(|i| db(y[i] / y[0])));
        assert!(d[0].abs() < 0.2);
        // what is lower is ngspice's own noise
        for i in 1..5 { if want[i] > -75.0 { assert!(d[i].abs() < 2.5, "{name}, harmonic {}", i + 1) } }
    };
    for (hz, x, want) in [(500.0, 1e-8, [0.059443, -76.7, -108.6, -108.5, -108.5]), (500.0, 1e-7, [0.59431, -56.7, -89.8, -89.7, -89.8]), (500.0, 4e-7, [2.3754, -44.5, -72.0, -86.6, -88.9]), (100.0, 4e-7, [3.7149, -38.7, -61.3, -87.7, -87.3])] {
        near(&format!("no vibrato, {x:.0e} A at {hz} Hz"), bench::harmonics(RATE, hz, x, 0.5, whole(From::Bars, 1.0, 0.82, false)), want);
    }
    for (x, want) in [(1e-7, [0.87446, -72.1, -84.4, -84.4, -84.4]), (1e-6, [8.7387, -50.5, -77.0, -90.3, -90.6])] {
        let mut v = vibrato::Driver::new(RATE);
        v.slide(Load::default());
        near(&format!("the vibrato's driver, {x:.0e} A"), bench::harmonics(RATE, 500.0, x, 0.5, |x| v.process(x, 0.0)), want);
    }
    // ten keys give half of the second. Three times as much would draw current into V7's grids, which weighs on V5 and is left out here
    for (x, want) in [(1e-3, [2.5686, -83.8, -83.5, -86.1, -86.1]), (1e-2, [26.012, -74.2, -53.1, -87.0, -80.7])] {
        let mut p = percussion::Percussion::new(RATE);
        near(&format!("percussion, {x:.0e} V"), bench::harmonics(RATE, 500.0, x, 0.5, |x| p.process(x, false, false)), want);
    }
}
#[test]
fn the_line_is_ngspices() {
    let rows = [
        (false, 0, [-2.9, -2.9, -2.9, -2.9, -2.9, -2.9, -2.9]), (false, 1, [-3.0, -3.0, -2.97, -3.35, -3.37, -4.12, -4.34]), (false, 3, [-2.17, -2.14, -2.05, -3.08, -2.55, -2.29, -3.77]),
        (false, 6, [-1.3, -1.24, -1.05, -2.41, -0.97, -2.28, -4.99]), (false, 12, [-2.48, -2.39, -2.04, -2.01, -3.93, -5.16, -8.84]), (false, 18, [-3.87, -3.76, -3.36, -2.41, -2.7, -4.28, -10.42]),
        (true, 0, [-0.97, -0.95, -0.88, -0.73, -0.75, -0.79, -0.77]), (true, 1, [-1.0, -0.98, -0.91, -0.8, -0.82, -0.99, -1.29]), (true, 3, [-0.75, -0.74, -0.7, -0.82, -1.09, -4.42, -1.35]),
        (true, 6, [-0.47, -0.47, -0.47, -1.14, -2.38, -2.16, -1.94]), (true, 12, [-0.86, -0.87, -0.92, -3.0, -5.55, -5.05, -3.27]), (true, 18, [-1.28, -1.31, -1.45, -4.9, -2.18, -5.2, -4.16]),
    ];
    for (chorus, place, want) in rows {
        let d = HERTZ.map(|hz| {
            let mut l = vibrato::Line::new(RATE);
            l.open(chorus);
            db(bench::harmonics::<1>(RATE, hz, 1.0, 0.5, |x| { l.process(x); l.at(place) })[0])
        });
        println!("chorus {chorus}, place {place}: {:.2?} dB from ngspice", std::array::from_fn::<f64, 7, _>(|i| d[i] - want[i]));
        // the steps make the highest tones a little late, which moves their hills and valleys along the line
        for i in 0..7 { assert!((d[i] - want[i]).abs() < if i == 6 { 1.0 } else { 0.25 }, "{} Hz", HERTZ[i]) }
    }
}
/// How loud 500 Hz is with the charge held at each of these volts.
#[test]
fn percussion_dies_away_as_ngspices() {
    for (charge, want) in [(31.4, 70.42), (27.9, 68.19), (25.0, 61.49), (21.0, 44.23), (18.0, 29.19)] {
        let mut p = percussion::Percussion::new(RATE);
        let y = db(bench::harmonics::<1>(RATE, 500.0, 1e-4, 0.5, |x| { p.charge = charge; p.process(x, true, false) })[0] / 1e-4);
        println!("{charge} V: {y:.2} dB, ngspice {want}");
        assert!((y - want).abs() < 0.1);
    }
    for (soft, want) in [(false, [47.26, 57.52, 64.28, 68.19, 65.48, 58.84, 55.9]), (true, [42.78, 52.16, 58.65, 62.66, 60.02, 53.43, 50.5])] {
        let d = HERTZ.map(|hz| {
            let mut p = percussion::Percussion::new(RATE);
            p.slide(soft);
            db(bench::harmonics::<1>(RATE, hz, 1e-4, 0.5, |x| p.process(x, false, false))[0] / 1e-4)
        });
        println!("soft {soft}: {:.2?} dB from ngspice", std::array::from_fn::<f64, 7, _>(|i| d[i] - want[i]));
        for i in 0..7 { assert!((d[i] - want[i]).abs() < 0.3) }
    }
}
/// The same gain for a thousandth of what the softest drawbar gives as for a usual tone.
#[test]
fn next_to_nothing_comes_through() {
    let gains = |small: f64| -> [f64; 2] {
        let mut chain = whole(From::Bars, 1.0, 0.82, false);
        let mut p = percussion::Percussion::new(RATE);
        let a: [f64; 1] = bench::harmonics(RATE, 500.0, 1e-8 * small, 0.3, &mut chain);
        let b: [f64; 1] = bench::harmonics(RATE, 500.0, 1e-3 * small, 0.3, |x| p.process(x, false, false));
        [a[0] / small, b[0] / small]
    };
    let (usual, least) = (gains(1.0), gains(1e-5));
    for (a, b) in usual.iter().zip(least) { println!("{a:.5} and {b:.5}"); assert!(db(b / a).abs() < 0.02) }
}
/// Noise a hundred times too loud while every tablet and knob jumps: nothing is missed or runs away, and a second later a tone is what it was. Without a sound they are silent.
#[test]
fn far_too_loud_with_jumping_knobs() {
    let (mut m, mut o, mut v, mut l, mut p) = (mixer::Mixer::new(RATE), output::Output::new(RATE), vibrato::Driver::new(RATE), vibrato::Line::new(RATE), percussion::Percussion::new(RATE));
    let (mut n, mut most) = (synth_dsp::Noise::new(5), 0.0f64);
    let set = |m: &mut mixer::Mixer, o: &mut output::Output, v: &mut vibrato::Driver, l: &mut vibrato::Line, p: &mut percussion::Percussion, k: usize| {
        let load = Load { bars: if k & 1 == 0 { 0.0 } else { 0.5 }, pedals: if k & 2 == 0 { 0.0 } else { 0.2 }, lifted: k & 4 != 0 };
        m.slide(load);
        v.slide(load);
        l.open(k & 8 != 0);
        p.slide(k & 1 != 0);
        o.slide((k % 7) as f64 / 6.0, k & 2 != 0);
        o.press(output::share((k % 5) as f64 / 4.0));
    };
    let step = |m: &mut mixer::Mixer, o: &mut output::Output, v: &mut vibrato::Driver, l: &mut vibrato::Line, p: &mut percussion::Percussion, x: [f64; 4], k: usize| {
        l.process(v.process(x[0], x[1]));
        let drum = p.process(x[2], k & 4 != 0, k & 8 != 0);
        let scan = l.scan(k % 3, (k % 16) as f64 / 16.0);
        o.process(m.process(x[3], x[1], scan, drum))
    };
    for k in 0..400 {
        set(&mut m, &mut o, &mut v, &mut l, &mut p, k);
        for _ in 0..240 {
            let x = [1e-4, 1e-4, 1.0, 1e-4].map(|most| most * n.next() as f64);
            let y = step(&mut m, &mut o, &mut v, &mut l, &mut p, x, k);
            assert!(y.is_finite(), "{k}");
            most = most.max(y.abs());
        }
    }
    println!("at most {most:.0} V; missed {} {} {} {} {}", m.solved.missed, o.solved.missed, v.solved.missed, p.strike.missed, p.pair.missed);
    assert!(most < 300.0 && m.solved.missed + o.solved.missed + v.solved.missed + p.strike.missed + p.pair.missed == 0);
    // all as at the start, and time to come to rest
    set(&mut m, &mut o, &mut v, &mut l, &mut p, 0);
    let mut last = 0.0f64;
    for i in 0..(4.0 * RATE) as usize { let y = step(&mut m, &mut o, &mut v, &mut l, &mut p, [0.0; 4], 0); if i as f64 > 3.9 * RATE { last = last.max(y.abs()) } }
    println!("{last:.1e} V four seconds later");
    assert!(last < 1e-3);
}
#[test]
fn netlist_of_the_mixer() { bench::hand_over(&mixer::Mixer::netlist(Load::default())) }
#[test]
fn netlist_of_the_output() { bench::hand_over(&output::Output::netlist()) }
#[test]
fn netlist_of_the_vibrato() { bench::hand_over(&vibrato::Driver::netlist()) }
#[test]
fn netlist_of_the_strike() { bench::hand_over(&percussion::Percussion::netlist("strike")) }
#[test]
fn netlist_of_the_percussion() { bench::hand_over(&percussion::Percussion::netlist("pair")) }
