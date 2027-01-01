use super::*;
use crate::bench;
use std::f64::consts::TAU;

/// What the effect runs the circuit at, from a host at 48 kHz.
const RATE: f64 = 384_000.0;
/// ENHANCE, HARMONICS, and the delay held where a knob's place has it.
fn knobs(manual: f32, enhance: f32, odd: f32) -> [f32; 6] { [1.0, manual, 0.0, 1.0, enhance, odd] }
fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
fn rms(x: &[f32]) -> f64 { db((x.iter().map(|x| (x * x) as f64).sum::<f64>() / x.len() as f64).sqrt()) }
fn most(x: &[f32]) -> f32 { x.iter().fold(0.0f32, |m, x| m.max(x.abs())) }
fn sine(sr: f64, hz: f64, loud: f64, seconds: f64) -> Vec<f32> {
    (0..(sr * seconds) as usize).map(|i| (loud * (TAU * hz * i as f64 / sr).sin()) as f32).collect()
}
fn through(p: &mut Widest, v: [f32; 6], x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    p.run(&v, &mut l, &mut right);
    l
}

/// The `_written.rs` files are the circuits' lists of sums as code. After a change to a circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp widest::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_sound() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/widest_written.rs"), "widest_circuit.rs", |rate| Path::new(rate).steps);
}
#[test]
fn the_code_is_that_of_the_gate() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/widest_gate_written.rs"), "widest_circuit.rs", |rate| Gate::new(rate).steps);
}
/// `scripts/ada_circuit.py wiring` asks for these, and compares them with its own.
#[test]
fn netlist_of_the_sound() { bench::hand_over(&circuit::netlists()[0]) }
#[test]
fn netlist_of_the_gate() { bench::hand_over(&circuit::netlists()[1]) }

/// The sound path with the way open for the delayed sound, round a line that only waits, as in ngspice: one side.
fn with_a_line(enhance: f64, odd: f64, delay: f64, rate: f64) -> impl FnMut(f64) -> f64 {
    let mut path = Path::new(rate);
    path.turn(enhance, 1.0 - odd);
    path.gate([0.6; 2]);
    let (mut line, mut at) = (vec![0.0; (delay * rate).round() as usize], 0);
    move |volts| {
        let [out, into, _] = path.process([volts; 2], [line[at] * Chip::MN3010.gain as f64; 2]);
        line[at] = into[0];
        at = (at + 1) % line.len();
        assert_eq!(path.steps.missed, 0);
        out[0]
    }
}
/// `scripts/fxmatch.py` plays it by this.
#[test]
fn plays() {
    bench::play(|job| with_a_line(job.knob("enhance"), job.knob("odd"), 2e-3, job.rate));
}

/// ENHANCE, HARMONICS at odd, and dB at 30, 100, 300, 1000, 3000, 8000 and 16000 Hz, with a delay of 2 ms. `scripts/ada_circuit.py tested` prints these.
const CURVES: [(f64, f64, [f64; 7]); 6] = [
    (0.0, 0.0, [-1.4, 1.49, -9.59, -0.4, -0.29, 1.04, -0.85]),
    (0.0, 1.0, [-5.34, -5.91, 1.66, -17.11, -14.09, -6.22, -2.71]),
    (0.5, 0.0, [-1.35, 4.91, -12.76, 4.62, -0.04, -0.09, -0.94]),
    (0.5, 1.0, [-5.63, -8.61, 5.88, -20.43, -15.72, -4.94, -2.63]),
    (1.0, 0.0, [-1.54, 7.85, -15.16, 9.64, -1.43, -1.08, -1.04]),
    (1.0, 1.0, [-6.11, -10.74, 8.64, -22.86, -17.73, -3.43, -2.55]),
];
/// Hertz, volts in, ENHANCE, HARMONICS at odd; volts of the first harmonic, and the second to the fifth below it. `scripts/ada_circuit.py loud` prints these.
const TONES: [(f64, f64, f64, f64, [f64; 5]); 11] = [
    (200.0, 0.1, 0.0, 0.0, [0.0602, -98.5, -84.8, -98.5, -98.7]),
    (200.0, 1.0, 0.0, 0.0, [0.4810, -92.1, -17.7, -97.4, -66.7]),
    (1000.0, 0.3, 0.0, 1.0, [0.0414, -80.7, -50.8, -80.7, -62.7]),
    (1000.0, 1.0, 0.0, 0.0, [0.6024, -84.5, -21.9, -84.4, -37.5]),
    (1000.0, 1.0, 0.5, 1.0, [0.0547, -103.1, -16.3, -101.8, -23.1]),
    (3000.0, 1.0, 0.0, 0.0, [0.3347, -51.2, -16.1, -62.9, -25.7]),
    (200.0, 1.0, 0.8, 0.0, [0.2857, -98.2, -12.9, -110.2, -22.0]),
    (5000.0, 1.0, 0.0, 0.0, [0.2735, -31.6, -15.1, -37.4, -24.9]),
    (8000.0, 1.0, 0.0, 0.0, [0.2295, -31.4, -16.4, -37.5, -25.9]),
    (8000.0, 0.3, 0.5, 0.0, [0.1657, -79.0, -18.9, -79.0, -33.5]),
    (12000.0, 1.0, 0.0, 0.0, [0.1876, -34.4, -18.2, -41.6, -28.3]),
];
#[test]
fn a_small_sound_is_as_loud_as_in_ngspice() {
    let mut worst = 0.0f64;
    for (enhance, odd, theirs) in CURVES {
        let ours = bench::answers(RATE, [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0, 16000.0], 1e-3, 2.0, with_a_line(enhance, odd, 2e-3, RATE)).map(|y| db(y * 1e3));
        println!("enhance {enhance}, odd {odd}: {ours:.2?}, ngspice {theirs:?}");
        for (ours, theirs) in ours.iter().zip(theirs) { worst = worst.max((10f64.powf(ours / 20.0) - 10f64.powf(theirs / 20.0)).abs()) }
    }
    println!("at most {worst:.3} of what went in");
    assert!(worst < 0.03);
}
#[test]
fn loud_tones_bend_as_in_ngspice() {
    let mut off = vec![];
    // in the steps that it has from a host at 48 kHz, and nearly those from one at 44.1, where 2 ms are no whole number of them: a line of 706 is 2 % off at 12 kHz by that alone
    for rate in [353_000.0, RATE] { for (hz, volts, enhance, odd, theirs) in TONES {
        let y: [f64; 5] = bench::harmonics(rate, hz, volts, 1.0, with_a_line(enhance, odd, 2e-3, rate));
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        println!("{rate}: {hz} Hz, {volts} V, enhance {enhance}, odd {odd}: {:.4} {ours:.1?}, ngspice {theirs:?}", y[0]);
        if (y[0] - theirs[0]).abs() > 0.01 * theirs[0].max(0.3 * volts) { off.push(format!("{rate}: {hz} Hz, {volts} V: {:.4} for {}", y[0], theirs[0])) }
        for (ours, theirs) in ours.iter().zip(&theirs[1..]) { if if *theirs > -42.0 { (ours - theirs).abs() > 1.0 } else { *ours > -45.0 } { off.push(format!("{rate}: {hz} Hz, {volts} V: {ours:.1} for {theirs}")) } }
    } }
    assert!(off.is_empty(), "{off:#?}");
}

/// THRESHOLD, hertz and volts of a tone that lasts 0.3 s; volts at the transistor's gate after 0.05, 0.1, 0.2, 0.3, 0.35, 0.4, 0.5 and 0.7 s. `scripts/ada_circuit.py gated` prints these.
const GATED: [(f64, f64, f64, [f64; 8]); 6] = [
    (0.0, 200.0, 0.001, [7.5, 7.5, 7.5, 7.5, 7.5, 7.5, 7.5, 7.5]),
    (0.0, 200.0, 0.01, [7.21, 7.08, 7.0, 6.99, 7.2, 7.32, 7.44, 7.49]),
    (0.0, 200.0, 0.1, [4.35, 3.16, 2.54, 2.45, 4.49, 5.7, 6.86, 7.42]),
    (1.0, 200.0, 0.0001, [7.34, 7.27, 7.22, 7.21, 7.33, 7.4, 7.46, 7.5]),
    (1.0, 200.0, 0.001, [4.94, 3.92, 3.35, 3.26, 4.93, 5.97, 6.95, 7.43]),
    (1.0, 1000.0, 0.01, [4.67, 3.59, 3.01, 2.91, 4.69, 5.83, 6.9, 7.42]),
];
#[test]
fn the_threshold_opens_and_shuts_as_in_ngspice() {
    for rate in [48e3, 192e3] { for (threshold, hz, volts, theirs) in GATED {
        let mut gate = Gate::new(rate);
        gate.turn(threshold);
        let y: Vec<f64> = (0..(0.71 * rate) as usize).map(|i| { let t = i as f64 / rate; gate.process([if t < 0.3 { volts * (TAU * hz * t).sin() } else { 0.0 }; 2])[0] }).collect();
        let ours = [0.05, 0.1, 0.2, 0.3, 0.35, 0.4, 0.5, 0.7].map(|t: f64| y[(t * rate) as usize]);
        println!("threshold {threshold}, {hz} Hz, {volts} V at {rate}: {ours:.2?}, ngspice {theirs:?}");
        for (ours, theirs) in ours.iter().zip(theirs) { assert!((ours - theirs).abs() < 0.15) }
        assert_eq!(gate.steps.missed, 0);
    } }
}

/// Ohms of SPEED, turns a second, the triangle's lowest and highest. `scripts/ada_circuit.py swept` prints these.
#[test]
fn the_triangle_is_the_one_that_ngspice_has() {
    for (ohms, hz, [low, high]) in [(1000.0, 9.4256, [2.432, 12.371]), (3000.0, 4.8467, [2.451, 12.353]), (10000.0, 1.8028, [2.483, 12.320]), (30000.0, 0.6467, [2.507, 12.296]), (100000.0, 0.1995, [2.520, 12.282])] {
        for rate in [8e3, 48e3, 384e3] {
            let (got, [a, b]) = turning(rate, hz, |s| { s.step_at(ohms, 0.0, 1.0); });
            println!("{ohms} ohms at {rate}: {got:.4} Hz, {a:.3} to {b:.3} V; ngspice {hz}, {low} to {high}");
            assert!((got / hz - 1.0).abs() < 0.01 && (a - low).abs() < 0.05 && (b - high).abs() < 0.05);
        }
    }
}
/// Turns a second of the triangle, and its ends.
fn turning(rate: f64, about: f64, step: impl Fn(&mut Sweep)) -> (f64, [f64; 2]) {
    let mut s = Sweep::new(rate);
    for _ in 0..(rate / about) as usize { step(&mut s) }
    let (mut ups, mut ends, mut was) = (vec![], [f64::MAX, f64::MIN], s.triangle());
    for i in 0..(2.3 * rate / about) as usize {
        step(&mut s);
        let y = s.triangle();
        ends = [ends[0].min(y), ends[1].max(y)];
        if was <= 7.4 && y > 7.4 { ups.push(i as f64 + (7.4 - was) / (y - was)) }
        was = y;
    }
    (rate / (ups[1] - ups[0]), ends)
}
#[test]
fn the_speed_is_what_the_knob_says() {
    for hz in [0.1, 0.3, 1.0, 3.0, SPEED[1] as f64] {
        let (got, _) = turning(48e3, hz, |s| { s.step(hz, 0.0, 1.0); });
        println!("{hz} Hz: {got:.4}");
        assert!((got / hz - 1.0).abs() < 0.01);
    }
}
/// MANUAL, RANGE and the triangle's volts; volts at the transistor that the clock charges through. `scripts/ada_circuit.py mixed` prints these.
const MIXED: [(f64, f64, f64, f64); 20] = [
    (0.0, 0.0, 7.4, 9.139), (0.0, 0.25, 7.4, 8.375), (0.0, 0.5, 7.4, 7.775), (0.0, 0.75, 7.4, 7.224), (0.0, 1.0, 7.4, 6.628),
    (0.5, 0.0, 3.0, 6.671), (0.5, 0.25, 3.0, 7.181), (0.5, 0.5, 3.0, 7.652), (0.5, 0.75, 3.0, 8.166), (0.5, 1.0, 3.0, 8.821),
    (0.5, 0.0, 12.0, 6.671), (0.5, 0.25, 12.0, 6.154), (0.5, 0.5, 12.0, 5.653), (0.5, 0.75, 12.0, 5.084), (0.5, 1.0, 12.0, 4.334),
    (1.0, 0.0, 3.0, 4.188), (1.0, 0.25, 3.0, 5.475), (1.0, 0.5, 3.0, 6.546), (1.0, 0.75, 3.0, 7.598), (1.0, 1.0, 3.0, 8.821),
];
/// RANGE, with the triangle at 7.4 V; the same volts 1, 2, 5, 10, 20 and 40 ms after MANUAL jumps from a quarter to three quarters. `scripts/ada_circuit.py moved` prints these.
const MOVED: [(f64, [f64; 6]); 2] = [
    (0.0, [7.465, 7.104, 6.362, 5.783, 5.485, 5.437]),
    (0.5, [7.029, 6.868, 6.537, 6.279, 6.146, 6.125]),
];
#[test]
fn the_control_volts_are_those_of_ngspice() {
    let mut worst = 0.0f64;
    for (manual, range, triangle, theirs) in MIXED {
        let ours = Sweep::new(48e3).volts(triangle, manual, range);
        worst = worst.max((ours - theirs).abs());
    }
    println!("still: {worst:.3} V apart");
    assert!(worst < 0.03);
    for rate in [8e3, 48e3, 384e3] { for (range, theirs) in MOVED {
        let mut s = Sweep::new(rate);
        s.volts(7.4, 0.25, range);
        let y: Vec<f64> = (0..(0.041 * rate) as usize).map(|_| s.volts(7.4, 0.75, range)).collect();
        let ours = [1e-3, 2e-3, 5e-3, 10e-3, 20e-3, 40e-3].map(|t: f64| y[(t * rate) as usize - 1]);
        println!("after a jump, RANGE {range}, at {rate}: {ours:.3?}, ngspice {theirs:?}");
        for (ours, theirs) in ours.iter().zip(theirs) { assert!((ours - theirs).abs() < 0.03) }
    } }
}
/// ENHANCE's knob through the whole effect is the one in `CURVES`: 1 kHz with a delay of 2 ms, where the sounds add up, in dB.
#[test]
fn enhance_gives_what_it_gives_in_ngspice() {
    let [mut low, mut high] = [0.0, 1.0];
    for _ in 0..40 { let mid = 0.5 * (low + high); if Sweep::new(48e3).step(1.0, mid, 0.0) < 256e3 { low = mid } else { high = mid } }
    for (enhance, odd, theirs) in CURVES {
        let x = sine(48e3, 1000.0, 1e-2, 2.0);
        let y = through(&mut Widest::new(48e3), knobs(low as f32, enhance as f32, odd as f32), &x);
        // the chip loses 0.6 dB more at this clock than the line in ngspice, which the way round multiplies
        let ours = rms(&y[72_000..]) - rms(&x[72_000..]);
        println!("enhance {enhance}, odd {odd}: {ours:.2} dB, ngspice {}", theirs[3]);
        if odd == 0.0 { assert!((-1.0 - enhance..0.2).contains(&(ours - theirs[3]))) }
    }
}
/// The maker's calibration: MANUAL goes from 34.8 kHz to 1.3 MHz at the test point, and so does the triangle with RANGE all the way up. The manual has that as 14 to 0.4 ms.
#[test]
fn it_goes_as_far_as_its_maker_says() {
    let at = |manual: f64| Sweep::new(48e3).step(1.0, manual, 0.0);
    let (slow, fast) = (at(0.0), at(1.0));
    let ms = |hz: f64| 512e3 / hz;
    println!("MANUAL: {slow:.0} to {fast:.0} Hz, {:.2} to {:.3} ms; along it {:.2?}", ms(slow), ms(fast), std::array::from_fn::<f64, 9, _>(|i| ms(at(i as f64 / 8.0))));
    assert!((slow / 34.8e3 - 1.0).abs() < 0.01 && (fast / 1.3e6 - 1.0).abs() < 0.01);
    for hz in [0.1, 1.0, SPEED[1] as f64] {
        let mut s = Sweep::new(48e3);
        for _ in 0..(48e3 / hz) as usize { s.step(hz, 0.5, 1.0); }
        let (low, high) = (0..(1.1 * 48e3 / hz) as usize).map(|_| s.step(hz, 0.5, 1.0)).fold((f64::MAX, 0.0f64), |(a, b), x| (a.min(x), b.max(x)));
        println!("RANGE all the way, {hz} Hz: {low:.0} to {high:.0} Hz, {:.1} times", high / low);
        assert!(hz > 5.0 || (low / 34.8e3 - 1.0).abs() < 0.05 && (high / 1.3e6 - 1.0).abs() < 0.05);
    }
}
/// Every part of the clock that the table stands for, as `scripts/ada_circuit.py` has typed it: after a change, make the table anew.
#[test]
fn the_table_is_of_these_parts() {
    let list = crate::parts::Parts::read(include_str!("../../../../circuits/flangean79/sweep.txt"));
    assert_eq!(["R68", "R69", "C29"].map(|n| list.part(n).number()), [47.0, 1e6, 51e-12]);
    assert_eq!(["opens", "amperes"].map(|n| list.part("IC5").of_type(n)), [1.5, 0.4e-3]);
    assert_eq!(["high", "up", "down"].map(|n| list.part("IC6").of_type(n)), [15.0, 7.5, 7.5]);
    // and no number mistyped: each is where its four neighbours put it, within 3 %
    let at: Vec<f64> = (0..93).map(|i| sweep::clock(1.0 + 0.125 * i as f64).ln()).collect();
    for a in at.windows(5) { assert!((a[2] - (4.0 * (a[1] + a[3]) - a[0] - a[4]) / 6.0).abs() < 0.03, "{a:?}") }
}
/// With a short delay a low note comes back nearly as it went in: EVEN adds it, ODD takes it away.
#[test]
fn even_adds_and_odd_takes_away() {
    let x = sine(48e3, 100.0, 0.1, 1.0);
    let [even, odd] = [0.0, 1.0].map(|odd| { let y = through(&mut Widest::new(48e3), knobs(1.0, 0.0, odd), &x); rms(&y[24_000..]) - rms(&x[24_000..]) });
    println!("100 Hz at 0.4 ms: {even:+.1} dB at EVEN, {odd:+.1} at ODD");
    assert!(even - odd > 3.0);
}

/// The delayed sound takes as long as the clock says, and comes once: a click, and when it comes back.
#[test]
fn a_click_comes_back_when_the_clock_says() {
    for (manual, ms) in [(0.0, 14.71), (0.5, 7.86), (1.0, 0.39)] {
        // something has to open the way
        let open = sine(48e3, 200.0, 0.1, 1.0);
        let click = |odd: f32| {
            let [with, without] = [0.3, 0.0].map(|loud| {
                let mut p = Widest::new(48e3);
                through(&mut p, knobs(manual, 0.0, odd), &open);
                let mut x = vec![0.0; 4800];
                x[2400] = loud;
                through(&mut p, knobs(manual, 0.0, odd), &x)
            });
            with.iter().zip(without).map(|(a, b)| a - b).collect::<Vec<f32>>()
        };
        // the switch turns only the delayed one over: half the sum is the one that comes at once, and half the difference the other
        let (even, odd) = (click(0.0), click(1.0));
        let top = |sign: f32| (2400..4800).max_by(|a, b| (even[*a] + sign * odd[*a]).abs().total_cmp(&(even[*b] + sign * odd[*b]).abs())).unwrap();
        let (first, second) = (top(1.0), top(-1.0));
        println!("MANUAL {manual}: {:.2} ms, for {ms}", (second - first) as f64 / 48.0);
        assert!(((second - first) as f64 / 48.0 - ms).abs() < 0.12);
    }
}
/// ENHANCE all the way up stays short of singing, wherever the sweep is, and lets a click ring for long.
#[test]
fn it_rings_and_does_not_sing() {
    let mut longest = 0.0f64;
    for odd in [0.0, 1.0] { for manual in [0.0, 0.25, 0.5, 0.75, 0.9, 1.0] {
        let mut p = Widest::new(48e3);
        p.path.turn(1.0, 1.0 - odd as f64);
        // the way held open, which silence would shut
        let clock = (0..4800).map(|_| p.sweep.step(1.0, manual, 0.0)).last().unwrap();
        let (mut y, mut low) = (vec![], 0.0);
        p.path.gate([0.6; 2]);
        for i in 0..(5.0 * RATE) as usize {
            let wet = p.chip.out(clock).map(|y| (y * passes(clock)) as f64);
            let [out, into, _] = p.path.process([if i < 400 { 0.5 } else { 0.0 }; 2], wet);
            p.chip.put(into.map(|x| x as f32));
            low = f64::max(low, out[0].abs());
            if i % 15_360 == 15_359 { y.push(low); low = 0.0 }
        }
        let lasts = y.iter().rposition(|x| *x > 1e-3 * y[1]).unwrap() as f64 * 0.04;
        println!("MANUAL {manual}, odd {odd}: 60 dB down after {lasts:.2} s, {:.1} dB after 5 s", db(y[y.len() - 1] / y[1]));
        assert!(y[y.len() - 1] < 1e-2 * y[1]);
        longest = longest.max(lasts);
    } }
    assert!(longest > 1.0);
}

/// Silence for a while shuts the delayed sound out, which a sound opens again: by what the switch does to a pitch whose two paths cancel.
#[test]
fn the_threshold_quiets_the_delayed_sound() {
    let heard = |threshold: f32, loud: f64| {
        let v = |odd: f32| { let mut v = knobs(0.5, 0.0, odd); v[0] = threshold; v };
        let x = sine(48e3, 200.0, loud, 2.0);
        // with the delayed sound in it, even and odd differ; without, they are the same
        let [a, b] = [0.0, 1.0].map(|odd| through(&mut Widest::new(48e3), v(odd), &x));
        let apart: Vec<f32> = a.iter().zip(&b).map(|(a, b)| 0.5 * (a - b)).collect();
        rms(&apart[72_000..]) - rms(&x[72_000..])
    };
    for (threshold, loud) in [(0.0, 0.1), (0.0, 0.003), (1.0, 0.003), (1.0, 2e-5)] { println!("THRESHOLD {threshold}, {loud}: the delayed sound at {:.1} dB", heard(threshold, loud)) }
    assert!(heard(0.0, 0.1) > -8.0 && heard(0.0, 0.003) < -35.0 && heard(1.0, 0.003) > -8.0 && heard(1.0, 2e-5) < -35.0);
}

#[test]
fn a_microvolt_is_not_heard() {
    for (enhance, odd) in [(0.0, 0.0), (0.9, 0.0), (0.9, 1.0)] {
        let play = |nudge: f64| {
            let mut next = with_a_line(enhance, odd, 2e-3, RATE);
            (0..192_000).map(|i| next(2.0 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 })).collect::<Vec<f64>>()
        };
        let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("enhance {enhance}, odd {odd}: {most:.1e} V");
        assert!(most < 5e-5);
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs jumping, and the loudest samples that are let in: it always finds an answer, and is as new after `clear`.
#[test]
fn nothing_throws_it_off() {
    for sr in [8e3, 48e3, 384e3] {
        let mut p = Widest::new(sr);
        let mut noise = crate::Noise::new(3);
        for i in 0..(if sr > 1e5 { 150 } else { 400 }) {
            let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
            let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
            if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
            let mut jump = || if noise.next() > 0.0 { 1.0 } else { 0.0 };
            p.run(&[jump(), jump(), jump(), SPEED[jump() as usize], jump(), jump()], &mut x, &mut y);
            assert!(x.iter().chain(&y).all(|x| x.abs() < 10.0));
        }
        println!("{sr}: missed {} and {}", p.path.steps.missed, p.gate.steps.missed);
        assert_eq!((p.path.steps.missed, p.gate.steps.missed), (0, 0));
        p.clear();
        let left = most(&through(&mut p, INFO.knobs.iter().map(|k| k.default).collect::<Vec<_>>().try_into().unwrap(), &[0.0; 4800]));
        assert!(left < 1e-5, "{left:e} after `clear` at {sr}");
        let x = sine(sr as f64, 440.0, 0.3, 0.3);
        p.clear();
        assert!(through(&mut p, knobs(0.5, 1.0, 0.0), &x) == through(&mut Widest::new(sr), knobs(0.5, 1.0, 0.0), &x), "as new at {sr}");
    }
}
/// The switch goes over under a tone: no step between two samples that the tone itself hasn't got.
#[test]
fn the_switch_does_not_click() {
    let x = sine(48e3, 220.0, 0.3, 2.0);
    let step = |y: &[f32]| y.windows(3).fold(0.0f32, |m, w| m.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let still = (0..2).map(|k| step(&through(&mut Widest::new(48e3), knobs(0.3, 0.3, k as f32), &x)[24_000..])).fold(0.0, f32::max);
    let mut p = Widest::new(48e3);
    let y: Vec<f32> = x.chunks(4800).enumerate().flat_map(|(i, x)| through(&mut p, knobs(0.3, 0.3, (i % 2) as f32), x)).collect();
    println!("bends by {still:.1e} held, {:.1e} with the switch going", step(&y[24_000..]));
    assert!(step(&y[24_000..]) < 2.0 * still);
}
/// In a rest the sweep goes on, and the sound path has nothing in it: what comes after is what would have come without the rest.
#[test]
fn sound_comes_back_without_a_thump() {
    for v in [[1.0, 0.5, 1.0, 0.3, 0.5, 0.0], [0.5, 0.2, 0.3, 3.0, 1.0, 1.0]] {
        let mut slot = Slot::new(&INFO, 48e3);
        let mut play = |x: Vec<f32>| { let (mut l, mut r) = (x.clone(), x); slot.process(true, &v, &mut l, &mut r); l };
        let (x, silence) = (sine(48e3, 440.0, 0.3, 0.5), vec![0.0; 48_000 * 9]);
        play(x.clone());
        let quiet = play(silence.clone());
        let y = play(x.clone());
        let mut p = Widest::new(48e3);
        through(&mut p, v, &x);
        through(&mut p, v, &silence);
        let whole = through(&mut p, v, &x);
        let far = y.iter().zip(&whole).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("{v:?}: {far:.1e}, the last of the silence {:.1e}", most(&quiet[48_000 * 8..]));
        assert!(far < 2e-3 && most(&quiet[48_000 * 8..]) == 0.0);
    }
}
/// A rest begins and ends at the host's blocks. The sound after it doesn't depend on them: a tone again and again, with pauses that are long, and one in which it rests in small blocks and plays on in big ones.
#[test]
fn a_pause_sounds_the_same_in_any_blocks() {
    let mut apart = 0;
    for sr in [48e3, 96e3] { for v in [[1.0, 0.5, 1.0, 0.3, 0.5, 0.0], [0.5, 0.3, 0.5, 3.0, 1.0, 1.0], [1.0, 0.2, 0.3, 1.0, 1.0, 0.0]] {
        let go = |slot: &mut Slot, x: &[f32], size: usize| { let (mut l, mut r) = (x.to_vec(), x.to_vec()); for (l, r) in l.chunks_mut(size).zip(r.chunks_mut(size)) { slot.process(true, &v, l, r) } l };
        let tone = sine(sr, 1500.0, 0.3, 0.3);
        // how long it takes until it rests, when it is asked at every sample; in big blocks it then plays on for a while
        let (mut slot, mut soon) = (Slot::new(&INFO, sr as f32), 0);
        go(&mut slot, &tone, 1);
        while slot.sounding() { go(&mut slot, &[0.0], 1); soon += 1 }
        let x = [soon + 3, (3.0141 * sr) as usize, (5.2718 * sr) as usize].iter().flat_map(|pause| [tone.clone(), vec![0.0; *pause]].concat()).chain(tone.clone()).collect::<Vec<f32>>();
        let (mut late, one) = (Slot::new(&INFO, sr as f32), go(&mut Slot::new(&INFO, sr as f32), &x, 1));
        go(&mut late, &x[..tone.len() + soon + 2], 4096);
        apart += late.sounding() as usize;
        let far = [37, 64, 100, 512, 4096].map(|size| go(&mut Slot::new(&INFO, sr as f32), &x, size).iter().zip(&one).fold(0.0f32, |m, (a, b)| m.max((a - b).abs())));
        println!("{sr} Hz, {v:?}, rests after {:.3} s: {:.0?} dB", soon as f64 / sr, far.map(|x| db(x as f64)));
        assert!(far.iter().all(|x| *x < 1e-5));
    } }
    assert!(apart >= 3, "the first pause is to end while the one rests and the other plays");
}
/// Each side has its own sound and its own threshold, as if it were alone.
#[test]
fn left_and_right_are_two_pedals() {
    let (a, b) = (sine(48e3, 440.0, 0.3, 0.5), sine(48e3, 1310.0, 1.0, 0.5));
    for sr in [48e3, 96e3] {
        let v = [1.0, 0.5, 0.8, 2.0, 0.7, 1.0];
        let (mut l, mut r) = (a.clone(), b.clone());
        Widest::new(sr).run(&v, &mut l, &mut r);
        assert!(l == through(&mut Widest::new(sr), v, &a) && r == through(&mut Widest::new(sr), v, &b) && l != r);
    }
}
/// At the usual rates it is as loud as at 48 kHz, with the delay held.
#[test]
fn other_rates_agree() {
    for (hz, loud, v) in [(110.0, 0.1, knobs(0.4, 0.5, 0.0)), (1000.0, 1.0, knobs(0.8, 0.5, 1.0)), (3000.0, 0.03, knobs(1.0, 0.0, 0.0))] {
        let play = |sr: f64| { let y = through(&mut Widest::new(sr as f32), v, &sine(sr, hz, loud, 2.0)); rms(&y[y.len() / 2..]) };
        let at_48 = play(48e3);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let level = play(sr);
            println!("{hz} Hz, {v:?} at {sr}: {level:.2} dB, {at_48:.2} at 48 kHz");
            assert!((level - at_48).abs() < 0.25);
        }
    }
}
/// What bends folds little back: a loud tone with the delay at its shortest, where the chip's own clock is far above everything. All that isn't a multiple of it is folded.
#[test]
fn bending_folds_little_back() {
    for (hz, loud, enhance) in [(1000.0, 1.0, 0.0), (5000.0, 1.0, 0.0), (5000.0, 1.0, 0.5), (5000.0, 0.3, 0.5)] {
        let hz = (hz * 1.0f64 / 7.0).round() * 7.0 + 1.0;
        let y = through(&mut Widest::new(48e3), knobs(1.0, enhance, 0.0), &sine(48e3, hz, loud, 3.0));
        let y = &y[96_000..];
        let bins: Vec<f64> = (1..400).filter_map(|n| { let f = (n as f64 * hz).rem_euclid(RATE); let f = f.min(RATE - f); if n as f64 * hz < 0.5 * RATE { None } else { Some(f) } }).filter(|f| *f < 20e3).collect();
        let tone = |f: f64| { let (s, c) = y.iter().enumerate().fold((0.0, 0.0), |(s, c), (i, y)| { let (a, b) = (TAU * f * i as f64 / 48e3).sin_cos(); (s + *y as f64 * a, c + *y as f64 * b) }); s.hypot(c) / 24e3 };
        let (own, folded) = (tone(hz), bins.iter().map(|f| tone(*f)).fold(0.0, f64::max));
        println!("{hz} Hz at {loud}, enhance {enhance}: the loudest fold {:.1} dB below it", db(folded / own));
        assert!(folded < 1e-3 * own);
    }
}
/// The same over the whole of the sweep, where the chip folds too: that is the original's, and is there at eight times the host's rate as well. What isn't there then is ours. A tone of 8 kHz, which the
/// first op-amp makes ten times as loud: at full scale it clips there, and that is heard.
#[test]
fn a_high_tone_folds_back_by_how_loud_it_is() {
    const HZ: f64 = 7993.0;
    let folds: Vec<f64> = (1..200).map(|n| { let f = (n as f64 * HZ).rem_euclid(RATE); f.min(RATE - f) }).filter(|f| *f < 20e3 && f.rem_euclid(HZ) > 20.0).collect();
    for (loud, most) in [(1.0, -30.0), (0.3, -95.0), (0.1, -120.0)] {
        let far = [0.0, 0.2, 0.4, 0.6, 0.8, 0.9, 1.0].map(|manual| {
            let tones = |times: f64| {
                let sr = 48e3 * times;
                let y = through(&mut Widest::new(sr as f32), knobs(manual, 0.5, 0.0), &sine(sr, HZ, loud, 0.7));
                let y = &y[(0.2 * sr) as usize..];
                let window = |i: usize| { let t = TAU * i as f64 / y.len() as f64; (0.42 - 0.5 * t.cos() + 0.08 * (2.0 * t).cos()) / 0.21 / y.len() as f64 };
                let seen: Vec<f64> = y.iter().enumerate().map(|(i, y)| *y as f64 * window(i)).collect();
                folds.iter().chain(&[HZ]).map(|f| { let (s, c) = seen.iter().enumerate().fold((0.0, 0.0), |(s, c), (i, y)| { let (a, b) = (TAU * f * i as f64 / sr).sin_cos(); (s + y * a, c + y * b) }); s.hypot(c) }).collect::<Vec<f64>>()
            };
            let (ours, fine) = (tones(1.0), tones(8.0));
            let own = ours[folds.len()];
            db(ours[..folds.len()].iter().zip(&fine).map(|(a, b)| if *a > 2.0 * b { *a } else { 0.0 }).fold(0.0, f64::max) / own)
        });
        println!("8 kHz at {loud}, MANUAL from 0 to 1: folds at {far:.0?} dB of it");
        assert!(far.iter().all(|x| *x < most));
    }
}
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..48_000 * 7).map(|_| 0.3 * pink.next(noise.next())).collect();
    for (enhance, odd) in [(0.0, 0.0), (0.0, 1.0), (0.5, 0.0), (0.5, 1.0), (1.0, 0.0), (1.0, 1.0)] {
        let y = through(&mut Widest::new(48e3), [1.0, 0.5, 1.0, 0.15, enhance, odd], &x);
        println!("pink noise at {:.1} dB, enhance {enhance}, odd {odd}: {:+.1} dB, peak {:.2}", rms(&x), rms(&y) - rms(&x), most(&y));
        assert!((rms(&y) - rms(&x)).abs() < if enhance < 1.0 { 4.0 } else { 9.0 });
    }
    // and the loudest of low notes, which the manual gives as so many times full scale
    for (enhance, times) in [(0.0, 1.0), (0.5, 2.0), (1.0, 3.0)] {
        let mut top = (0.0f32, 0.0, 0.0, 0.0);
        for hz in [55.0, 82.4, 110.0, 164.8, 220.0] { for odd in [0.0, 1.0] { for manual in [0.0, 0.25, 0.5, 1.0] {
            let y = most(&through(&mut Widest::new(48e3), knobs(manual, enhance, odd), &sine(48e3, hz, 1.0, 1.5))[48_000..]);
            if y > top.0 { top = (y, hz, odd, manual) }
        } } }
        println!("full scale, enhance {enhance}: {:.2} times at {} Hz, odd {}, MANUAL {}", top.0, top.1, top.2, top.3);
        assert!((top.0 - times).abs() < 0.1);
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let mut noise = crate::Noise::new(3);
    let rates = std::env::var("RATES").map_or(vec![48e3], |x| x.split(',').map(|x| x.parse().unwrap()).collect());
    for sr in rates { for (name, v) in [("a whole sweep", [1.0, 0.5, 1.0, 1.0, 0.5, 0.0]), ("at its shortest", knobs(1.0, 0.5, 0.0)), ("at its longest", knobs(0.0, 0.5, 0.0))] {
        for (sound, loud) in [("chord", 0.3), ("noise", 1.0)] {
            let mut p = Widest::new(sr);
            let x: Vec<f32> = (0..sr as usize).map(|i| loud * if sound == "chord" { [110.0, 164.8, 220.0, 277.2].iter().map(|hz| ((hz * i as f32 / sr).fract() - 0.5) * 0.5).sum::<f32>() } else { noise.next() }).collect();
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); std::hint::black_box(through(&mut p, v, x)); t.elapsed().as_secs_f64() * sr as f64 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{sr} Hz, {name}, {sound}: {:.1} % of a core at a quarter of the blocks, {:.1} at half, {:.1} at 99 of 100", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2], 100.0 * times[times.len() * 99 / 100]);
        }
    } }
    println!("sums {:?} and {:?}", Path::new(RATE).steps.count(), Gate::new(48e3).steps.count());
}
