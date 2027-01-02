use super::{circuit, *};
use crate::{bench, solver::{In, Out}, steps::Steps};
use std::f64::consts::TAU;

const DBM: f64 = 0.7746;
fn db(x: f64) -> f64 { 20.0 * x.log10() }
/// The generator's own volts for a tone of so many dBm at the attenuator, which takes `loss` dB of it.
fn volts(dbm: f64, loss: f64) -> f64 { 2.0 * DBM * 2f64.sqrt() * 10f64.powf((dbm - loss) / 20.0) }
/// A tone in whole waves at the end of `y`: as big as the sine and cosine at this multiple of `hz` find it, from 1 up to `up`.
fn parts(y: &[f64], rate: f64, hz: f64, up: usize) -> Vec<f64> {
    let y = &y[y.len() - (rate / hz * (hz / 50.0).ceil().max(4.0)).round() as usize..];
    (1..=up).map(|k| {
        let w = TAU * hz * k as f64 / rate;
        let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (w * i as f64).sin_cos(); (a + y * s, b + y * c) });
        2.0 * a.hypot(b) / y.len() as f64
    }).collect()
}
/// Its level in dBm, and its distortion in percent.
fn heard(y: &[f64], rate: f64, hz: f64) -> [f64; 2] {
    let h = parts(y, rate, hz, 7);
    [db(h[0] / 2f64.sqrt() / DBM), 100.0 * h[1..].iter().map(|h| h * h).sum::<f64>().sqrt() / h[0]]
}
/// The bare unit with both channels' AC and DC THRESHOLD there, at rest.
fn unit(rate: f64, ac: f64, dc: f64, time: usize) -> Limiter {
    let mut it = Limiter::new(rate);
    for l in 0..2 { it.turn(l, ac, dc, time) }
    it.rest([dc; 2]);
    it
}
/// What it makes of a tone for so long.
fn plays(it: &mut Limiter, rate: f64, hz: f64, volts: f64, seconds: f64) -> Vec<f64> { (0..(seconds * rate) as usize).map(|i| it.process([volts * (TAU * hz * i as f64 / rate).sin(); 2])[0]).collect() }
/// Level, distortion and mean control volts at each of some levels of a 1 kHz tone, 60 ms each, one after the other.
fn stairs(mut it: Limiter, rate: f64, levels: &[f64], loss: f64) -> Vec<[f64; 3]> {
    levels.iter().map(|level| {
        let y = plays(&mut it, rate, 1000.0, volts(*level, loss), 0.06);
        let [level, bent] = heard(&y, rate, 1000.0);
        [level, bent, -it.line[0]]
    }).collect()
}
/// Each of them on a thread of its own, two at a time.
fn many<A: Send + Copy, B: Send>(of: impl Iterator<Item = A>, f: impl Fn(A) -> B + Sync) -> Vec<B> {
    let of: Vec<A> = of.collect();
    of.chunks(2).flat_map(|c| std::thread::scope(|s| { let run: Vec<_> = c.iter().map(|a| { let (a, f) = (*a, &f); s.spawn(move || f(a)) }).collect(); run.into_iter().map(|r| r.join().unwrap()).collect::<Vec<_>>() })).collect()
}
const RATE: f64 = 96e3;

/// Every resistor and capacitor of our lists has the value that ngspice's netlist has, which was typed from the drawing by itself. Not compared: what is a knob's track, what the script has as a figure of
/// its own or makes small so that it settles sooner, and what hangs on TIME CONSTANT, which stands on other lines there.
#[test]
fn the_lists_are_as_the_netlist() {
    let script = include_str!("../../../../scripts/variable_mu_circuit.py");
    let apart = ["R101", "R102", "R105a", "R105b", "R105c", "R105d", "R113a", "R113b", "R115a", "R115b", "R117", "C307", "C308"];
    let value = |s: &str| -> Option<f64> {
        let s = s.replace("meg", "M");
        let n = s.trim_end_matches(|c: char| c.is_alphabetic());
        Some(n.parse::<f64>().ok()? * match &s[n.len()..] { "" => 1.0, "k" => 1e3, "M" => 1e6, "u" => 1e-6, "p" => 1e-12, _ => return None })
    };
    let mut compared = 0;
    for list in [circuit::stage_list(), circuit::control_list()] {
        for p in list.all().iter().filter(|p| ["resistor", "capacitor", "pot"].contains(&p.kind) && !apart.contains(&p.name)) {
            let line = script.split(['\n', '}', '"']).flat_map(|l| l.split("\\n")).find(|l| l.split(' ').next() == Some(p.name) && l.split(' ').count() == 4).unwrap_or_else(|| panic!("{} isn't in the netlist", p.name));
            let theirs = value(line.split(' ').nth(3).unwrap()).unwrap_or_else(|| panic!("{line}"));
            assert!((p.number() / theirs - 1.0).abs() < 1e-9, "{} is {}, and there {line}", p.name, p.number());
            compared += 1;
        }
    }
    println!("{compared} parts");
    assert!(compared >= 45);
}
/// The line goes up when the input does, so that it can be mixed with the dry sound.
#[test]
fn it_is_the_right_way_up() {
    for (ac, hz) in [(0.0, 1000.0), (1.0, 1000.0), (0.0, 200.0)] {
        let mut it = unit(RATE, ac, 0.5, 0);
        let y = (0..4800).map(|i| { let x = (TAU * hz * i as f64 / RATE).sin(); x * it.process([x; 2])[0] }).sum::<f64>();
        assert!(y > 0.0, "{hz} Hz: {y}");
    }
}
/// Plate and grid volts, and the milliamperes of General Electric's chart for one half of a 6386: four triodes side by side, as `circuits/types.txt` has them. `scripts/variable_mu_valves.py` has the same.
#[test]
fn the_valve_is_as_on_its_sheet() {
    let list = circuit::stage_list();
    let all = circuit::within(list.take("V101a"));
    for (plate, grid, sheet) in [(230.0, -10.0, 15.06), (230.0, -14.0, 9.59), (230.0, -20.0, 5.97), (230.0, -30.0, 2.95), (230.0, -40.0, 1.25), (300.0, -40.0, 4.03), (300.0, -50.0, 2.21)] {
        let mut c = crate::circuit::Circuit::default();
        let (g, a, k) = (c.source(), c.source(), c.node());
        c.resistor(k, crate::circuit::GROUND, 1.0);
        c.triodes(g, a, k, &all, 1.0);
        let mut steps = Steps::<1>::at_rest(None, &c, &[In::Volts(g), In::Volts(a)], &[Out::Volts(k, crate::circuit::GROUND)], 96e3, &[grid, plate]).unwrap();
        steps.process();
        let ours = 1e3 * steps.output(0)[0];
        println!("{plate} V, {grid} V: {ours:.2} mA, the sheet {sheet}");
        assert!((ours - sheet).abs() < 0.06 * sheet + 0.05);
    }
}
/// `variable_written` has the circuits' sums as code. After a change to them or to `steps`: `scripts/written.py synth-dsp`.
#[test]
fn the_code_is_that_of_the_stage() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/variable_written/stage.rs"), "variable_circuit.rs", |rate| circuit::bare(rate).0);
}
#[test]
fn the_code_is_that_of_the_control_amplifier() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/variable_written/control.rs"), "variable_circuit.rs", |rate| circuit::bare(rate).1);
}

/// The unit as one circuit in ngspice, `scripts/variable_mu_circuit.py curves`: a curve of the maker's chart, AC and DC THRESHOLD for it, and then for each level in, those out, the control volts
/// and the distortion in percent. Without the iron, which that has not.
type Curve = (f64, f64, &'static [[f64; 4]]);
const CURVES: [Curve; 4] = [
    (0.363, 1.0, &[[0.0, -2.39, 7.1, 0.03], [5.0, 1.83, 13.0, 0.03], [10.0, 5.88, 23.6, 0.04], [15.0, 8.89, 37.3, 0.11], [20.0, 11.26, 51.6, 0.22], [25.0, 12.64, 62.0, 1.25]]),
    (1.0, 0.598, &[[5.0, 2.72, 6.7, 0.09], [10.0, 4.36, 34.5, 0.09], [15.0, 5.29, 55.2, 0.23], [20.0, 5.62, 64.8, 1.1], [25.0, 5.45, 72.6, 8.62]]),
    (1.0, 0.918, &[[-5.0, -7.86, 10.0, 0.02], [0.0, -4.82, 29.3, 0.06], [5.0, -2.79, 46.7, 0.11], [10.0, -1.58, 59.9, 0.38], [15.0, -1.05, 66.7, 0.85], [20.0, -0.81, 72.2, 3.89], [25.0, -0.89, 79.1, 14.65]]),
    (1.0, 0.121, &[[10.0, 9.02, 1.9, 0.09], [15.0, 10.01, 30.5, 0.07], [20.0, 10.62, 54.1, 0.23], [25.0, 10.69, 65.5, 2.85]]),
];
#[test]
fn it_limits_as_ngspice_says() {
    let y = many(CURVES.into_iter(), |(ac, dc, want)| stairs(unit(RATE, ac, dc, 0).without_iron(), RATE, &want.iter().map(|w| w[0]).collect::<Vec<_>>(), 12.1));
    for ((ac, dc, want), y) in CURVES.iter().zip(&y) {
        println!("AC {ac}, DC {dc}: {y:.2?}");
        for (y, [level, out, control, bent]) in y.iter().zip(*want) {
            assert!((y[0] - out).abs() < 0.1 && (y[2] - control).abs() < 0.6 && (y[1] - bent).abs() < 0.06 + 0.25 * bent, "{level} dBm in: {y:?} for {out} dBm, {control} V and {bent} %");
        }
    }
    let gain = stairs(unit(RATE, 0.0, 0.5, 0).without_iron(), RATE, &[-10.0], 0.0)[0][0] + 10.0;
    println!("{gain:.3} dB without limiting");
    assert!((gain - 11.65).abs() < 0.02);
}
/// To 63 % of what 10 dB of limiting takes, and from there to 1 dB. ngspice's: `times`. The maker's book has 0.2 and 0.4 ms: see the note.
#[test]
fn it_is_as_fast_as_ngspice_says() {
    for (time, want, volts_there) in [(0, 1.22, 55.9), (2, 1.73, 56.3)] {
        let mut it = unit(RATE, 1.0, 0.598, time).without_iron();
        plays(&mut it, RATE, 1e4, volts(-10.0, 12.1), 0.1);
        let y: Vec<f64> = (0..(0.02 * RATE) as usize).map(|i| { it.process([volts(15.2, 12.1) * (TAU * 1e4 * i as f64 / RATE).sin(); 2]); -it.line[0] }).collect();
        let end = y[y.len() - 96..].iter().sum::<f64>() / 96.0;
        let took = 1e3 * y.iter().position(|v| *v > 0.63 * end).unwrap() as f64 / RATE;
        println!("TIME CONSTANT {}: {took:.2} ms to 63 % of {end:.1} V, in ngspice {want} and {volts_there}", time + 1);
        assert!((took / want - 1.0).abs() < 0.05 && (end - volts_there).abs() < 1.0);
    }
    let y = many([(0, 5.0, 0.29), (1, 5.0, 0.84), (2, 10.0, 2.48), (3, 20.0, 4.97), (4, 0.02, 4.44), (5, 0.02, 0.67)].into_iter(), |(time, held, want)| {
        let mut it = unit(RATE, 1.0, 0.598, time).without_iron();
        plays(&mut it, RATE, 1000.0, volts(15.2, 12.1), held);
        let from = -it.line[0];
        let took = (0..(30.0 * RATE) as usize).take_while(|_| { it.process([0.0; 2]); it.line[0] < -3.4 }).count() as f64 / RATE;
        (time, held, want, from, took)
    });
    for (time, held, want, from, took) in y {
        println!("TIME CONSTANT {}, after {held} s: from {from:.1} V to 3.4 in {took:.2} s, in ngspice {want}", time + 1);
        // a short peak doesn't bring it up quite as ngspice's ideal source does
        assert!((took / want - 1.0).abs() < if held < 1.0 { 0.25 } else { 0.03 });
    }
}
/// Low tones, which the control volts follow in part: level, control volts and the second to fifth harmonics in dB below the tone. ngspice's: `low`. Without the iron.
#[test]
fn low_tones_bend_as_ngspice_says() {
    for (hz, dbm, ac, want, control, bent) in [(40.0, 15.0, 1.0, 5.40, 53.08, [-23.9, -30.4, -34.6, -38.3]), (40.0, 20.0, 0.0, 19.49, 0.0, [-94.6, -42.3, -102.6, -58.0]), (100.0, 15.0, 1.0, 5.20, 54.96, [-29.2, -35.0, -38.6, -41.6])] {
        let mut it = unit(RATE, ac, 0.598, 0).without_iron();
        let mut held = vec![];
        let y: Vec<f64> = (0..(0.4 * RATE) as usize).map(|i| { let y = it.process([volts(dbm, 12.1) * (TAU * hz * i as f64 / RATE).sin(); 2])[0]; held.push(-it.line[0]); y }).collect();
        let held = held[held.len() - 9600..].iter().sum::<f64>() / 9600.0;
        let h = parts(&y, RATE, hz, 5);
        let (out, off) = (db(h[0] / 2f64.sqrt() / DBM), h[1..].iter().map(|x| db(x / h[0])).collect::<Vec<_>>());
        println!("{hz} Hz at {dbm} dBm, AC {ac}: {out:.2} dBm for {want}, {held:.2} V for {control}, harmonics {off:.1?} for {bent:?}");
        assert!((out - want).abs() < 0.1 && (held - control).abs() < 0.6);
        // what is fainter than -70 dB only has to stay so
        for (y, x) in off.iter().zip(bent) { assert!(if x < -70.0 { *y < -70.0 } else { (y - x).abs() < 1.0 }, "{y} for {x}") }
    }
}
/// The maker's book: within 1 dB from 40 Hz to 15 kHz; and under 1 % of distortion up to +18 dBm without limiting, and at +12 dBm with 10 dB of it. With the iron, whose values are assumed.
#[test]
fn it_keeps_what_the_book_promises() {
    let free = |hz: f64, out: f64| heard(&plays(&mut unit(RATE, 0.0, 0.5, 0), RATE, hz, volts(out - 11.66, 0.0), 0.5), RATE, hz);
    for hz in [40.0, 100.0, 1000.0, 15e3] {
        let y = free(hz, 0.0);
        println!("{hz} Hz: {y:.3?}");
        assert!(y[0].abs() < 1.0);
    }
    for hz in [40.0, 100.0, 1000.0, 5e3] {
        let y = free(hz, 18.0);
        println!("{hz} Hz: {y:.3?}");
        assert!(y[1] < 1.0);
        // ours, and no source's: without the iron it is 0.42, and with its sign or its flux wrong 0.57 and 0.39
        if hz == 40.0 { assert!((y[1] - 0.295).abs() < 0.02) }
    }
    // 10 dB of limiting at +12 dBm
    let y = stairs(unit(RATE, 1.0, 0.0, 0), RATE, &[10.4 + 12.1], 12.1);
    println!("limited: {y:.3?}");
    assert!(y[0][1] < 1.0 && (y[0][0] - 12.0).abs() < 1.0 && (22.05 - y[0][0] - 10.0).abs() < 1.5);
}
/// The maker's printed curves 2 to 5, dBm in against dBm out, and how far ours with its iron may be from them: what the note says. 1 dB is a pass there, and curve 2 isn't one. AC or DC THRESHOLD
/// is set for the level at 10 dBm in, and the other stands where the chart's words have it.
const CHART: [(usize, f64, &[(f64, f64)]); 4] = [
    (2, 1.9, &[(0.0, -1.2), (5.0, 2.5), (10.0, 5.9), (15.0, 8.4), (20.0, 10.0), (25.0, 10.9)]), (3, 1.0, &[(5.0, 3.1), (10.0, 4.4), (15.0, 5.2), (20.0, 5.9), (25.0, 6.0)]),
    (4, 1.0, &[(-5.0, -8.2), (0.0, -5.45), (5.0, -3.3), (10.0, -1.6), (15.0, -0.5), (20.0, 0.0), (25.0, 0.0)]), (5, 1.0, &[(10.0, 9.0), (15.0, 9.8), (20.0, 10.0), (25.0, 10.0)]),
];
#[test]
fn it_is_near_the_makers_chart() {
    let straight = stairs(unit(RATE, 0.0, 0.5, 0), RATE, &[0.0, 5.0, 10.0, 15.0, 18.0, 20.0], 12.1);
    for (y, x) in straight.iter().zip([0.0, 5.0, 10.0, 15.0, 18.0, 20.0]) { assert!((y[0] - x - straight[0][0]).abs() < 0.3) }
    let knobs = many(CHART.into_iter(), |(curve, most, chart)| {
        let at = |knob: f64| if curve == 2 { (knob, 1.0) } else { (1.0, knob) };
        let of = |knob: f64, levels: &[f64]| { let (ac, dc) = at(knob); stairs(unit(RATE, ac, dc, 0), RATE, levels, 12.1) };
        let want = chart.iter().find(|p| p.0 == 10.0).unwrap().1;
        let (mut a, mut b) = (0.0, 1.0);
        for _ in 0..8 { let m = 0.5 * (a + b); if of(m, &[0.0, 10.0])[1][0] > want { a = m } else { b = m } }
        let y = of(0.5 * (a + b), &chart.iter().map(|p| p.0).collect::<Vec<_>>());
        let off: Vec<f64> = y.iter().zip(chart).map(|(y, p)| y[0] - p.1).collect();
        println!("curve {curve}, knob at {:.3}: off {off:.2?}", 0.5 * (a + b));
        assert!(off.iter().all(|x| x.abs() < most));
        0.5 * (a + b)
    });
    // the chart's words: for curve 4 DC THRESHOLD is a little down, for 5 a little up
    assert!(knobs[2] > 0.9 && knobs[3] < 0.15 && (0.5..0.7).contains(&knobs[1]));
}

/// dBm at the socket, as digital samples.
fn tone(sr: f64, hz: f64, dbm: f64, seconds: f64) -> Vec<f32> {
    (0..(sr * seconds) as usize).map(|i| (DBM * 2f64.sqrt() * 10f64.powf(dbm / 20.0) / FULL_V * (TAU * hz * i as f64 / sr).sin()) as f32).collect()
}
fn opens() -> Vec<f32> { INFO.knobs.iter().map(|k| k.default).collect() }
fn with(changes: &[(usize, f32)]) -> Vec<f32> {
    let mut v = opens();
    for (i, x) in changes { v[*i] = *x }
    v
}
/// Plays one sound in both sides, and gives the left.
fn through(it: &mut Variable, v: &[f32], x: &[f32]) -> Vec<f32> {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    it.run(v, &mut l, &mut r);
    l
}
fn level(y: &[f32], sr: f64, hz: f64) -> f64 { heard(&y.iter().map(|y| *y as f64 * FULL_V).collect::<Vec<_>>(), sr, hz)[0] }
fn most(x: &[f32]) -> f32 { x.iter().fold(0.0f32, |m, x| m.max(x.abs())) }
fn jumping(noise: &mut crate::Noise) -> Vec<f32> { INFO.knobs.iter().map(|n| { let x = n.min + (n.max - n.min) * (0.5 + 0.5 * noise.next()); if n.unit == Unit::Step { x.round() } else { x } }).collect() }

/// The same to the last bit, however the host cuts it up.
#[test]
fn blocks_change_nothing() {
    let mut noise = crate::Noise::new(5);
    let x: Vec<f32> = (0..9600).map(|_| 0.5 * noise.next()).collect();
    let play = |n: usize| { let mut it = Variable::new(48e3); x.chunks(n).flat_map(|x| through(&mut it, &opens(), x)).collect::<Vec<f32>>() };
    let whole = play(9600);
    for n in [1, 32, 441, 1024] { assert!(play(n) == whole, "in blocks of {n}") }
}
/// Through a slot too: with a pause in it that is long enough to rest, knobs that are turned in the pause, and a fade and hiss that are fainter than what a slot calls a sound. And after the pause
/// it plays as a new one.
#[test]
fn a_pause_changes_nothing() {
    for sr in [44.1e3f32, 96e3] {
        let at = |s: f32| (s * sr) as usize;
        let sound = tone(sr as f64, 1000.0, 10.0, 0.3);
        let back = at(2.5) + 13;
        for faint in [false, true] {
            let mut noise = crate::Noise::new(9);
            let mut x: Vec<f32> = (0..back + sound.len()).map(|i| if faint && i > at(1.0) { 3e-7 * noise.next() } else { 0.0 }).collect();
            for (i, s) in sound.iter().enumerate() {
                x[5 + i] += s;
                x[back + i] += s * if faint { 10f32.powf(-8.0 * (1.0 - i as f32 / at(0.2) as f32).max(0.0)) } else { 1.0 };
            }
            // INPUT GAIN and DC THRESHOLD while it sounds, and in the pause too
            let turns = [(at(0.1) + 7, with(&[(INPUT, 12.0), (TIME, 2.0)])), (at(0.2) + 57, with(&[(THRESHOLD, 0.8)])), (at(1.9) + 3, with(&[(THRESHOLD, 0.8), (DC, 0.9), (TIME, 1.0)]))];
            let play = |block: usize| {
                let mut slot = Slot::new(&INFO, sr);
                let (mut v, mut l, mut r, mut from) = (opens(), x.clone(), x.clone(), 0);
                for (to, next) in turns.iter().cloned().chain([(x.len(), vec![])]) {
                    while from < to { let end = to.min(from + block); slot.process(true, &v, &mut l[from..end], &mut r[from..end]); from = end }
                    v = next;
                }
                l
            };
            let blocks = [x.len(), 1, 7, 33, 441];
            let y = many(blocks.into_iter(), play);
            let first = back + x[back..].iter().position(|x| x.abs() >= HUSH).unwrap();
            for (n, other) in blocks.iter().zip(&y).skip(1) {
                let same = |range: std::ops::Range<usize>| other[range.clone()].iter().zip(&y[0][range]).all(|(a, b)| a.to_bits() == b.to_bits());
                assert!(same(0..at(1.0)) && same(first..x.len()), "{sr}, faint {faint}: in blocks of {n}");
                assert!(other[at(1.0)..first].iter().chain(&y[0][at(1.0)..first]).all(|x| x.abs() < 1e-4));
            }
            if !faint {
                let new = through(&mut Variable::new(sr), &turns[2].1, &sound);
                assert!(new == y[0][back..], "{sr}: not as a new one");
            }
            assert!(most(&y[0][first..]) > 0.05);
        }
    }
}
/// A new one stands where it comes to rest by itself, wherever DC THRESHOLD is.
#[test]
fn it_stands_where_it_comes_to_rest() {
    let after = tone(48e3, 1000.0, 10.0, 0.1);
    for (dc, time) in [(0.0, 1.0), (0.333, 2.0), (0.6, 1.0), (1.0, 1.0)] {
        let v = with(&[(DC, dc), (TIME, time), (THRESHOLD, 1.0)]);
        let (mut it, mut new) = (Variable::new(48e3), Variable::new(48e3));
        through(&mut it, &with(&[(DC, 0.8)]), &after);
        through(&mut it, &v, &vec![0.0; 5 * 48_000]);
        let (a, b) = (through(&mut it, &v, &after), through(&mut new, &v, &after));
        let apart = a.iter().zip(&b).fold(0.0f32, |m, (a, b)| m.max((a - b).abs())) / most(&b);
        println!("DC THRESHOLD {dc}: {:.1} dB apart", db(apart as f64));
        assert!(apart < 1e-3);
    }
}
/// A microvolt more or less isn't heard, with the loop at its tightest: so nothing in it howls.
#[test]
fn a_microvolt_is_not_heard() {
    for (threshold, dc) in [(0.5, 0.6), (1.0, 0.0), (1.0, 1.0)] {
        let v = with(&[(INPUT, 20.0), (THRESHOLD, threshold), (DC, dc)]);
        let mut noise = crate::Noise::new(6);
        let x: Vec<f32> = (0..24_000).map(|_| 0.2 * noise.next()).collect();
        let near: Vec<f32> = x.iter().enumerate().map(|(i, x)| x + if i == 100 { 1e-7 } else { 0.0 }).collect();
        let (a, b) = (through(&mut Variable::new(48e3), &v, &x), through(&mut Variable::new(48e3), &v, &near));
        let far: Vec<f32> = a.iter().zip(&b).map(|(a, b)| a - b).collect();
        println!("{threshold}, {dc}: at most {:.1} dB, at the end {:.1}", db(most(&far) as f64), db(most(&far[20_000..]) as f64));
        assert!(most(&far) < 1e-5);
    }
}
/// Noise far too loud while every knob jumps: each sample is solved, and afterwards it is as it was at the start.
#[test]
fn nothing_throws_it_off() {
    let seeds = std::env::var("SEEDS").map_or(1, |n| n.parse().unwrap());
    let missed = many([44.1e3f32, 48e3, 96e3, 192e3].into_iter().flat_map(|rate| (0..seeds).map(move |seed| (rate, seed))), |(rate, seed)| {
        let mut noise = crate::Noise::new(7 + 2 * seed);
        let mut it = Variable::new(rate);
        for k in 0..60 {
            let v = jumping(&mut noise);
            let loud = [0.0, 0.1, 1.0, 10.0][k % 4];
            let x: Vec<f32> = (0..1024).map(|i| if k % 7 == 3 { if i / 50 % 2 == 0 { loud } else { -loud } } else { loud * noise.next() }).collect();
            let y = through(&mut it, &v, &x);
            assert!(y.iter().all(|y| y.is_finite() && y.abs() < 60.0), "{}", most(&y));
            for held in it.limiter.line { assert!((-200.0..20.0).contains(&held), "{held}") }
        }
        let troubles = it.limiter.troubles();
        println!("{rate}, {seed}: strayed and missed in the sound path, then the control amplifier {troubles:?}");
        through(&mut it, &opens(), &vec![0.0; (4.0 * rate) as usize]);
        let (x, v) = (tone(rate as f64, 1000.0, -20.0, 0.3), opens());
        let (y, want) = (level(&through(&mut it, &v, &x), rate as f64, 1000.0), level(&through(&mut Variable::new(rate), &v, &x), rate as f64, 1000.0));
        assert!((y - want).abs() < 0.05, "{y} for {want}");
        troubles[1] + troubles[3]
    });
    assert!(missed.iter().all(|m| *m == 0), "{missed:?}");
}
/// Nothing in, nothing out, whatever the knobs do.
#[test]
fn silence_stays_silent() {
    let mut noise = crate::Noise::new(8);
    let mut it = Variable::new(48e3);
    through(&mut it, &opens(), &std::array::from_fn::<f32, 4800, _>(|i| if i == 0 { 1.1 * HUSH } else { 0.0 }));
    let loudest = (0..40).fold(0.0f32, |m, _| m.max(most(&through(&mut it, &jumping(&mut noise), &[0.0; 2400]))));
    println!("at most {:.1} dB", db(loudest as f64));
    assert!(loudest < 1e-5);
}
#[test]
fn every_rate_sounds_the_same() {
    for (threshold, hz) in [(0.0, 1000.0), (1.0, 1000.0), (1.0, 100.0)] {
        let y = many([8e3, 32e3, 44.1e3, 48e3, 96e3, 192e3, 384e3].into_iter(), |sr: f64| level(&through(&mut Variable::new(sr as f32), &with(&[(THRESHOLD, threshold)]), &tone(sr, hz, 10.0, 0.4)), sr, hz));
        println!("{threshold}, {hz} Hz: {y:.2?}");
        for x in &y { assert!((x - y[3]).abs() < 0.25) }
    }
}
/// What folds back of tones that are limited, and that clip, at the rate where it is worst. The most is from about 11 kHz: the rectifiers' eighth harmonic comes back as a beat of 120 Hz, which the
/// control line follows.
#[test]
fn little_folds_back() {
    const TONES: [f64; 11] = [1010.0, 3010.0, 5390.0, 7010.0, 9010.0, 11_010.0, 12_010.0, 13_010.0, 15_010.0, 17_010.0, 19_010.0];
    let sr = 44.1e3;
    for (name, v, dbm, limit) in [("limited", with(&[(THRESHOLD, 1.0)]), 10.0, -35.0), ("limited far", with(&[(THRESHOLD, 1.0), (INPUT, 16.0)]), 10.0, -27.0), ("clips", with(&[(THRESHOLD, 0.0), (INPUT, 20.0)]), 14.0, -30.0)] {
        let y = many(TONES.into_iter(), |hz| {
            let y = through(&mut Variable::new(sr as f32), &v, &tone(sr, hz, dbm, 0.5));
            let y = &y[y.len() - 4410..];
            let part = |hz: f64| { let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (TAU * hz * i as f64 / sr).sin_cos(); (a + *y as f64 * s, b + *y as f64 * c) }); a.hypot(b) };
            // every 10 Hz but the tone and its harmonics
            db((2..2200).map(|i| 10.0 * i as f64).filter(|f| f % hz != 0.0).map(|f| part(f).powi(2)).sum::<f64>().sqrt() / part(hz))
        });
        println!("{name}: {y:.1?}");
        for (hz, y) in TONES.iter().zip(&y) { assert!(*y < limit, "{name}, {hz} Hz: {y}") }
    }
}
/// A step of any knob in a steady tone makes no jump between two samples that the tone itself doesn't.
#[test]
fn the_knobs_do_not_click() {
    let x = tone(48e3, 200.0, 4.0, 0.6);
    for i in 0..INFO.knobs.len() {
        let v = with(&[(GANG, if i == GANG { 1.0 } else { 0.0 })]);
        let mut it = Variable::new(48e3);
        through(&mut it, &v, &x);
        let mut to = v.clone();
        let k = &INFO.knobs[i];
        to[i] = if v[i] > 0.5 * (k.min + k.max) { k.min } else { k.max };
        let y = through(&mut it, &to, &x[..9600]);
        let jump = y.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).fold(0.0f32, f32::max);
        println!("{}: {:.1} dB", k.name, db((jump / most(&y)) as f64));
        assert!(jump < 0.03 * most(&y).max(0.01), "{}", k.name);
    }
}
/// As it opens, a sound of the usual level comes out about as loud as it goes in, with the needle off its rest.
#[test]
fn it_opens_as_loud_as_it_is() {
    for dbfs in [-30.0, -24.0, -18.0, -12.0, -6.0, 0.0] {
        let dbm = dbfs + db(FULL_V / DBM / 2f64.sqrt());
        let mut it = Variable::new(48e3);
        let y = level(&through(&mut it, &opens(), &tone(48e3, 1000.0, dbm, 3.0)), 48e3, 1000.0) - dbm;
        println!("{dbfs} dB: {y:.1} dB louder, needle {:.2}, {:.1} V", it.needle(), it.limiter.line[0]);
        if dbfs == -18.0 { assert!(y.abs() < 1.0 && (0.7..0.95).contains(&it.needle())) }
    }
}
/// Left and right each have a limiter of their own, and with GANG in only the left one's knobs count. As lateral and vertical, one loud side pulls both down alike, and the picture stays. With
/// another tone on the other side: two that are alike would be one sound somewhere between the sides, whose place does move.
#[test]
fn it_is_two_limiters() {
    let (loud, soft) = (tone(48e3, 1000.0, 12.0, 1.0), tone(48e3, 1500.0, -14.0, 1.0));
    let play = |v: &[f32]| {
        let (mut l, mut r) = (loud.clone(), soft.clone());
        Variable::new(48e3).run(v, &mut l, &mut r);
        [level(&l, 48e3, 1000.0), level(&r, 48e3, 1500.0)]
    };
    let v = |mode: f32, threshold: f32| with(&[(MODE, mode), (THRESHOLD, threshold), (THRESHOLD + 1, 0.0)]);
    let [free, apart, together] = [play(&v(0.0, 0.0)), play(&v(0.0, 1.0)), play(&v(1.0, 1.0))];
    println!("free {free:.2?}, left and right {apart:.2?}, lateral and vertical {together:.2?}");
    assert!(free[0] - apart[0] > 3.0 && (free[1] - apart[1]).abs() < 0.1);
    assert!(free[0] - together[0] > 2.0 && ((free[0] - together[0]) - (free[1] - together[1])).abs() < 0.5);
    // the matrix by itself changes nothing
    let plain = play(&v(1.0, 0.0));
    assert!((plain[0] - free[0]).abs() < 0.05 && (plain[1] - free[1]).abs() < 0.3, "{plain:?}");
    let mut alone = v(0.0, 1.0);
    alone[GANG] = 0.0;
    alone[INPUT + 1] = 14.0;
    assert!((play(&alone)[1] - free[1] - 4.0).abs() < 0.1);
    // and the right one's THRESHOLD is its own then, and not with GANG in
    for (gang, less) in [(0.0, 0.0), (1.0, free[0] - apart[0])] {
        let (mut l, mut r) = (loud.clone(), loud.clone());
        Variable::new(48e3).run(&with(&[(GANG, gang), (THRESHOLD, 1.0), (THRESHOLD + 1, 0.0)]), &mut l, &mut r);
        let y = [level(&l, 48e3, 1000.0), level(&r, 48e3, 1000.0)];
        assert!((y[0] - apart[0]).abs() < 0.1 && (free[0] - less - y[1]).abs() < 0.1, "{y:?}");
    }
}
/// Opened again it is a copy, and plays what one plays that was made by itself.
#[test]
fn copies_are_fresh() {
    let x = tone(48e3, 1000.0, 10.0, 0.1);
    bench::copies_are_fresh(&[44.1e3, 48e3], |sr| Box::new(Variable::new(sr)) as Box<dyn Effect>, INFO.make, |it| { let (mut l, mut r) = (x.clone(), x.clone()); it.run(&opens(), &mut l, &mut r); l });
}
/// `cargo test --release -p synth-dsp --lib what_variable_costs -- --ignored --nocapture`: shares of a core in blocks of 64, and of the slowest block.
#[test]
#[ignore = "prints what each circuit takes of it"]
fn what_each_circuit_costs() {
    let rate = 96e3;
    let n = 48_000;
    for (name, ac) in [("nothing in", 0.9), ("a tone, not limited", 0.0), ("a tone, limited", 0.9)] {
        let mut it = unit(rate, ac, 0.6, 0);
        let volts = if name == "nothing in" { 0.0 } else { 8.0 };
        let (mut stage, mut control) = (it.stage.clone(), it.control.clone());
        let mut kept: Vec<[[[f64; 2]; 5]; 2]> = vec![];
        for i in 0..n {
            let x = volts * (TAU * 220.0 * i as f64 / rate).sin();
            let (line, was, common, takes) = it.stands();
            it.process([x, 0.9 * x]);
            let w = [it.stage.output(1), it.stage.output(2)];
            kept.push([[[x, 0.9 * x], std::array::from_fn(|l| 2.0 * line[l] - was[l]), common, takes[0], takes[1]], [w[0], w[1], [0.0; 2], [0.0; 2], [0.0; 2]]]);
        }
        let mut best = [f64::MAX; 3];
        for _ in 0..5 {
            let mut all = unit(rate, ac, 0.6, 0);
            let t = std::time::Instant::now();
            for k in &kept { std::hint::black_box(all.process(k[0][0])); }
            best[0] = best[0].min(t.elapsed().as_secs_f64());
            let t = std::time::Instant::now();
            for k in &kept { for (i, x) in k[0].iter().enumerate() { for l in 0..2 { stage.input(i, l, x[l]) } } stage.process(); }
            best[1] = best[1].min(t.elapsed().as_secs_f64());
            let t = std::time::Instant::now();
            for k in &kept { for (i, x) in k[1].iter().take(2).enumerate() { for l in 0..2 { control.input(i, l, x[l]) } } control.process(); }
            best[2] = best[2].min(t.elapsed().as_secs_f64());
        }
        println!("{name}: {:.1} % of a core in all, sound path {:.1}, control amplifier {:.1}", best[0] * 200.0, best[1] * 200.0, best[2] * 200.0);
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_variable_costs() {
    for sr in [48e3f32, 96e3] {
        let mut noise = crate::Noise::new(3);
        let mut sound = |f: &mut dyn FnMut(f32, f32) -> f32| (0..sr as usize).map(|i| f(i as f32 / sr, noise.next())).collect::<Vec<f32>>();
        let sounds = [
            ("before the first sound", sound(&mut |_, _| 0.0)),
            ("silence after a sound", sound(&mut |t, _| if t == 0.0 { 1.1 * HUSH } else { 0.0 })),
            ("a chord", sound(&mut |t, _| 0.1 * (-(t % 0.5) * 6.0).exp() * [110.0, 220.3, 277.1, 329.9, 659.0].iter().map(|f| (6.2832 * f * t).sin()).sum::<f32>())),
            ("drums", sound(&mut |t, n| { let at = t % 0.25; if t % 0.5 < 0.25 { 0.6 * (-at * 14.0).exp() * (6.2832 * 60.0 * at).sin() } else { 0.35 * (-at * 22.0).exp() * (n + (1194.0 * at).sin()) } })),
            ("noise", sound(&mut |_, n| 2.0 * n)),
        ];
        for (name, v) in [("as it opens", opens()), ("limits hard", with(&[(THRESHOLD, 1.0), (INPUT, 14.0)]))] {
            for ((sound, x), wide) in sounds.iter().flat_map(|s| [(s, false), (s, true)]).filter(|(s, wide)| !wide || ["drums", "noise"].contains(&s.0)) {
                // the best of five of each block, so that other work on the computer counts little
                let mut best = vec![f64::MAX; x.len() / 64];
                for _ in 0..5 {
                    let mut it = Variable::new(sr);
                    for (b, x) in best.iter_mut().zip(x.chunks_exact(64)) { 
                        // the same in both sides, or a little softer in one
                        let (mut l, mut r) = (x.to_vec(), x.iter().map(|x| if wide { 0.9 * x } else { *x }).collect::<Vec<_>>());
                        let t = std::time::Instant::now();
                        it.run(&v, std::hint::black_box(&mut l), std::hint::black_box(&mut r));
                        *b = b.min(t.elapsed().as_secs_f64());
                    }
                }
                let share = 100.0 * sr as f64 / 64.0;
                let two = best.chunks_exact(2).map(|b| 50.0 * (b[0] + b[1]) * sr as f64 / 64.0).fold(0.0, f64::max);
                println!("{} kHz, {name}, {sound}{}: {:.1} %, slowest 64 samples {:.1}, slowest 128 {two:.1}", sr / 1e3, if wide { ", sides apart" } else { "" }, best.iter().sum::<f64>() / best.len() as f64 * share, best.iter().fold(0.0f64, |m, x| m.max(*x)) * share);
            }
        }
    }
}
