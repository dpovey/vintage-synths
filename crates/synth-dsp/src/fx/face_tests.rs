use super::*;
use super::circuit::SILICON;
use crate::{bench, steps::Steps};
use std::f64::consts::TAU;

const NAMES: [&str; 4] = ["germanium", "unsorted", "silicon", "booster"];

/// The `_written.rs` files are the circuits' lists of sums as code, one for the three fuzzes and one for the booster. After a change to a circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp face::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current_for(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/face_written.rs"), "face_circuit.rs", std::array::from_fn::<_, BOOSTER, _>(|i| move |rate| Path::new(i, rate).steps));
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/booster_written.rs"), "face_circuit.rs", |rate| Path::new(BOOSTER, rate).steps);
}
/// Of an AC128 as one picks it, the gain the wrong way round follows from what leaks from collector to emitter with the base open.
#[test]
fn the_reverse_gain_is_that_of_the_leakage() {
    let list = super::circuit::parts(0);
    for name in ["Q1", "Q2"] {
        let q = |number| list.part(name).of_type(number);
        let reverse = (q("gain") + 1.0) / (q("leak") / q("is") - 1.0);
        assert!((q("reverse") / reverse - 1.0).abs() < 1e-12, "{name}: {reverse}");
    }
}
/// `scripts/face_circuit.py wiring` asks for them, and compares them with its own.
#[test]
fn netlist_0() { bench::hand_over(&Path::netlist(0)) }
#[test]
fn netlist_1() { bench::hand_over(&Path::netlist(1)) }
#[test]
fn netlist_2() { bench::hand_over(&Path::netlist(2)) }
#[test]
fn netlist_3() { bench::hand_over(&Path::netlist(3)) }
/// `scripts/fxmatch.py` plays it by this.
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = Path::new(job.knob("version") as usize, job.rate);
        path.turn(job.knob("fuzz"), job.knob("guitar"), job.knob("pickup"));
        move |volts| path.process([volts; 2])[0]
    });
}
#[test]
fn volts_at_rest() {
    for i in 0..4 { println!("{}: {:.3?}", NAMES[i], Path::at_rest(i)) }
}

/// What the effect runs the circuit at, from a host at 48 kHz.
const RATE: f64 = 48_000.0 * (1 << DOUBLINGS) as f64;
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
/// The same sound at both sides, with the knobs at `v`; what comes out at the left.
fn through(r: &mut Face, v: [f32; 5], x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    r.run(&v, &mut l, &mut right);
    l
}

/// The numbers are those that `scripts/face_circuit.py tested` prints.
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    let mut far = 0;
    // circuit; FUZZ, the share that the guitar's pot lets through, and whether there is a pickup; dB
    for (i, fuzz, guitar, pickup, theirs) in GAINS {
        for (hz, theirs) in [30.0, 100.0, 300.0, 1000.0, 2000.0, 3000.0, 4000.0, 5000.0, 8000.0].into_iter().zip(theirs) {
            let mut path = Path::new(i, RATE);
            path.turn(fuzz, guitar, pickup);
            let [first] = bench::harmonics(RATE, hz, 1e-6, 0.6, |x| path.process([x; 2])[0]);
            let ours = db(first * 1e6);
            println!("{}, {fuzz} {guitar} {pickup}, {hz} Hz: {ours:.2} dB, ngspice {theirs}", NAMES[i]);
            // a step's straight line puts the treble a little lower, which shows where the pickup's resonance makes the curve steep
            far += ((ours - theirs).abs() > if hz > 4.5e3 { 0.15 } else { 0.05 }) as usize;
        }
    }
    // the same, hertz and volts in; volts of the first harmonic, and the second to the fifth below it
    for (i, fuzz, guitar, pickup, hz, volts, theirs) in TONES {
        let mut path = Path::new(i, RATE);
        path.turn(fuzz, guitar, pickup);
        let y: [f64; 5] = bench::harmonics(RATE, hz, volts, 0.5, |x| path.process([x; 2])[0]);
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        let off = ours.iter().zip(&theirs[1..]).filter(|x| *x.1 > -50.0).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        // one that all but cancels is far off in dB and still next to nothing: so by what share of the first it is off, too
        let share = ours.iter().zip(&theirs[1..]).fold(0.0f64, |m, (a, b)| m.max((10f64.powf(a / 20.0) - 10f64.powf(b / 20.0)).abs()));
        println!("{}, {fuzz} {guitar} {pickup}, {hz} Hz, {volts} V: {:.4} {ours:.1?}, ngspice {theirs:?}, off {:.2} %, {off:.2} dB, {:.2} % of the first, {:?}", NAMES[i], y[0], 100.0 * (y[0] / theirs[0] - 1.0), 100.0 * share, path.troubles());
        assert_eq!(path.troubles()[1], 0);
        // the steepest edges of all: at this rate, and at twice it, the 77th harmonic folds back onto the tone itself, but not at four times
        let edges = i == SILICON && hz == 5000.0 && pickup == 0.0;
        far += ((y[0] / theirs[0] - 1.0).abs() > 0.01 || (off > 0.5 && share > if edges { 0.015 } else { 0.01 })) as usize;
        if edges {
            let mut path = Path::new(i, 4.0 * RATE);
            path.turn(fuzz, guitar, pickup);
            let y: [f64; 5] = bench::harmonics(4.0 * RATE, hz, volts, 0.5, |x| path.process([x; 2])[0]);
            let finer = (1..5).fold(0.0f64, |m, k| m.max((y[k] / y[0] - 10f64.powf(theirs[k] / 20.0)).abs()));
            println!("  at four times the rate: {:.4}, {:.2} % of the first", y[0], 100.0 * finer);
            far += (finer > 0.004) as usize;
        }
    }
    assert_eq!(far, 0);
}
/// The guitar's sound is what its jack gives with nothing in it, so nothing may happen to it there.
#[test]
fn an_open_jack_gives_back_what_came_in() {
    for hz in [30.0, 1000.0, 3000.0, 4000.0, 5000.0, 8000.0, 12_000.0] {
        let [first] = bench::harmonics(RATE, hz, 1.0, 0.1, guitar::open_jack(1.0, None, RATE));
        println!("{hz} Hz: {:+.4} dB", db(first));
        assert!(db(first).abs() < 0.01);
    }
}
/// VOLUME and GUITAR are audio pots, an eighth at half. The booster's input hardly loads the guitar at so low a note.
#[test]
fn half_way_up_an_audio_pot_is_an_eighth() {
    let level = |volume: f32, guitar: f32| { let y = through(&mut Face::new(48e3), [volume, 1.0, guitar, 0.0, 3.0], &sine(48e3, 50.0, 0.001, 1.0)); rms(&y[24_000..]) };
    let (volume, guitar) = (level(0.5, 1.0) - level(1.0, 1.0), level(1.0, 0.5) - level(1.0, 1.0));
    println!("VOLUME at half {volume:.2} dB, GUITAR at half {guitar:.2}");
    assert!((volume + 18.06).abs() < 0.02 && (guitar + 18.06).abs() < 0.7);
}
/// What keeps FUZZ from thumping changes nothing else: with the knobs still, a tone that clips comes out as from the circuit as drawn.
#[test]
fn the_fuzz_knob_is_only_quieter() {
    let x = |i: usize| 0.1 * (TAU * 220.0 * i as f64 / RATE).sin();
    for i in 0..BOOSTER {
        for fuzz in [0.0, 0.3, 1.0] {
            let play = |mut path: Path| { path.turn(fuzz, 1.0, 1.0); (0..RATE as usize).map(|i| path.process([x(i); 2])[0]).collect::<Vec<_>>() };
            let (ours, drawn) = (play(Path::new(i, RATE)), play(Path::drawn(i, RATE)));
            let late = RATE as usize * 9 / 10;
            let off = ours[late..].iter().zip(&drawn[late..]).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
            println!("{}, fuzz {fuzz}: {off:.1e} V apart", NAMES[i]);
            assert!(off < 1e-3);
        }
        let thump = |mut path: Path| { path.turn(0.0, 1.0, 1.0); for _ in 0..4800 { path.process([0.0; 2]); } path.turn(1.0, 1.0, 1.0); (0..9600).fold(0.0f64, |m, _| m.max(path.process([0.0; 2])[0].abs())) };
        let (ours, drawn) = (thump(Path::new(i, RATE)), thump(Path::drawn(i, RATE)));
        println!("{}: turned all the way at once, {ours:.1e} V, as drawn {drawn:.3}", NAMES[i]);
        assert!(ours < 1e-6 && drawn > 0.01);
    }
}
/// The code and the lists say the same to the last bit, and opening a junction at once changes no more than the rounds leave open.
#[test]
fn code_lists_and_short_cuts_agree() {
    let play = |which: usize, change: fn(&mut Steps<2>)| {
        let mut path = Path::new(which, RATE);
        change(&mut path.steps);
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..48_000).map(|i| {
            let t = i as f64 / 48e3;
            if i % 4800 == 0 { path.turn(t, 1.0 - 0.5 * t, (i / 4800 % 2) as f64) }
            path.process([(TAU * 147.0 * i as f64 / RATE).sin(), 0.3 * noise.next() as f64])
        }).collect();
        (y, path.troubles()[1])
    };
    let far = |a: &[[f64; 2]], b: &[[f64; 2]]| a.iter().flatten().zip(b.iter().flatten()).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    for i in 0..4 {
        let (code, missed) = play(i, |_| ());
        assert!(missed == 0 && code == play(i, |s| s.by_lists()).0);
        let other = far(&code, &play(i, |s| s.opens_at(2e-4)).0);
        println!("{}: opened elsewhere {other:.1e} V", NAMES[i]);
        assert!(other < 1e-3);
    }
}
#[test]
fn a_microvolt_is_not_heard() {
    for i in 0..4 {
        for fuzz in [0.0, 0.5, 1.0] {
            let play = |nudge: f64| {
                let mut path = Path::new(i, RATE);
                path.turn(fuzz, 1.0, 0.0);
                (0..96_000).map(|i| path.process([0.3 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
            };
            let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
            println!("{}, fuzz {fuzz}: {most:.1e} V", NAMES[i]);
            assert!(most < 1e-3);
        }
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs and the circuit jumping, and the loudest samples that are let in: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut r = Face::new(48_000.0);
    let mut noise = crate::Noise::new(3);
    for i in 0..200 {
        let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
        // half of the time the circuit changes as it would by hand, and half of the time all jumps
        if i % 40 < 20 { r.hands = None }
        let [a, b, c, d] = std::array::from_fn(|_| 0.5 + 0.5 * noise.next());
        r.run(&[a, b, c, d.round(), ((i / 3) % 4) as f32], &mut x, &mut y);
        assert!(x.iter().chain(&y).all(|x| x.abs() < 12.0));
    }
    let troubles: Vec<_> = r.paths.iter().map(|p| p.troubles()).collect();
    println!("strayed and missed: {troubles:?}");
    assert!(troubles.iter().all(|t| t[1] == 0));
    r.clear();
    for i in 0..4 {
        let rest = most(&through(&mut r, [1.0, 1.0, 1.0, 1.0, i as f32], &[0.0; 9600]));
        println!("at rest {rest:.1e}");
        assert!(rest < 1e-6);
    }
}
/// A knob by itself makes no sound, and a host's coarse steps add little to what a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    let turn = |x: &[f32], which: usize, block: usize, circuit: f32| {
        let mut r = Face::new(48e3);
        let mut out = vec![];
        for (i, x) in x.chunks(block).enumerate() {
            let mut v = [0.7, 0.5, 1.0, 1.0, circuit];
            v[which] = 0.5 - 0.5 * (TAU as f32 * 2.0 * (i * block) as f32 / 48e3).cos();
            if which == 3 { v[3] = v[3].round() }
            out.extend(through(&mut r, v, x));
        }
        out
    };
    for circuit in [0.0, 2.0, 3.0] {
        for which in 0..4 {
            let silent = most(&turn(&[0.0; 48_000], which, 480, circuit));
            let tone = sine(48e3, 440.0, 0.03, 1.0);
            let (stepped, smooth) = (turn(&tone, which, 512, circuit), turn(&tone, which, 1, circuit));
            let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
            println!("circuit {circuit}, knob {which}: silence {silent:.1e}; a tone bends {:.4} against {:.4}", quick(&stepped[4800..]), quick(&smooth[4800..]));
            assert!(silent < 1e-5 && quick(&stepped[4800..]) < 1.15 * quick(&smooth[4800..]));
        }
    }
}
/// From any circuit to any other, in silence and in the middle of a tone that clips: no corner sharper than the two sounds have by themselves, and afterwards it is
/// the one that was asked for.
#[test]
fn another_circuit_comes_without_a_click() {
    let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
    let tone = sine(48e3, 220.0, 0.1, 1.5);
    let v = |i: usize| [1.0, 0.5, 1.0, 1.0, i as f32];
    let alone: Vec<Vec<f32>> = (0..4).map(|i| through(&mut Face::new(48e3), v(i), &tone)).collect();
    for from in 0..4 {
        for to in 0..4 {
            if from == to { continue }
            let mut r = Face::new(48e3);
            let at = 24_000 + 37 * from + 11 * to;
            let mut y = through(&mut r, v(from), &tone[..at]);
            y.extend(through(&mut r, v(to), &tone[at..]));
            let corners = [quick(&alone[from][4800..]), quick(&alone[to][4800..])];
            let ends: Vec<f32> = y[60_000..].iter().zip(&alone[to][60_000..]).map(|(a, b)| a - b).collect();
            let mut silent = Face::new(48e3);
            let mut z = through(&mut silent, v(from), &[0.0; 4800]);
            z.extend(through(&mut silent, v(to), &[0.0; 9600]));
            println!("{} to {}: corner {:.4}, by themselves {corners:.4?}; at the end {:.1} dB from it; in silence {:.1e}", NAMES[from], NAMES[to], quick(&y[4800..]), rms(&ends) - rms(&alone[to][60_000..]), most(&z));
            assert!(quick(&y[4800..]) < 1.05 * corners[0].max(corners[1]) && most(&z) < 1e-6 && r.now == to);
            assert!(rms(&ends) - rms(&alone[to][60_000..]) < -30.0);
        }
    }
}
/// A knob that moves while nothing plays is there when the next note comes, and so is another circuit.
#[test]
fn it_moves_in_silence() {
    let first = |before: [f32; 5]| {
        let mut slot = Slot::new(&INFO, 48e3);
        let mut play = |v: [f32; 5], mut x: Vec<f32>| { let mut r = x.clone(); slot.process(true, &v, &mut x, &mut r); x };
        play(before, sine(48e3, 440.0, 0.1, 0.5));
        play(before, vec![0.0; 240_000]);
        play([0.5, 0.9, 0.8, 1.0, 2.0], vec![0.0; 24_000]);
        rms(&play([0.5, 0.9, 0.8, 1.0, 2.0], sine(48e3, 440.0, 0.1, 0.02)))
    };
    let there = first([0.5, 0.9, 0.8, 1.0, 2.0]);
    for before in [[1.0, 0.0, 1.0, 0.0, 2.0], [1.0, 0.0, 1.0, 1.0, 0.0]] {
        let moved = first(before);
        println!("moved in silence {moved:.3} dB, there all the time {there:.3}");
        assert!((moved - there).abs() < 0.2);
    }
}
/// At the usual rates a tone comes out as loud as at 48 kHz. By itself, as more of its harmonics fit under a higher rate.
#[test]
fn other_rates_agree() {
    for (hz, loud, v) in [(110.0, 0.1, [1.0, 0.5, 1.0, 1.0, 0.0]), (1000.0, 0.1, [1.0, 1.0, 1.0, 0.0, 1.0]), (5000.0, 0.3, [1.0, 1.0, 1.0, 0.0, 2.0]), (3000.0, 0.01, [1.0, 1.0, 1.0, 1.0, 3.0])] {
        let play = |sr: f64| { let y = through(&mut Face::new(sr as f32), v, &sine(sr, hz, loud, 1.0));
            let half = y.len() / 2;
            let (a, b) = y[half..].iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let (s, c) = (TAU * hz * i as f64 / sr).sin_cos(); (a + *x as f64 * s, b + *x as f64 * c) });
            db(a.hypot(b) / half as f64 * 2.0)
        };
        let at_48 = play(48e3);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let level = play(sr);
            println!("{hz} Hz, {v:?} at {sr}: {level:.2} dB, {at_48:.2} at 48 kHz");
            assert!((level - at_48).abs() < 0.1);
        }
    }
}
/// The worst that it can be asked for: FUZZ all the way up, and no coil that takes the treble away.
#[test]
fn clipping_folds_little_back() {
    let sr = 48e3;
    let mut far = false;
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    // at LINE and at PICKUP, for each of the four tones the louder of the two
    let limits = [(0, [[-58.0, -45.0, -25.0, -28.0], [-68.0, -58.0, -50.0, -45.0]]), (2, [[-40.0, -33.0, -24.0, -21.0], [-49.0, -42.0, -35.0, -24.0]]), (3, [[-90.0, -64.0, -42.0, -35.0], [-90.0, -79.0, -72.0, -69.0]])];
    for (circuit, limits) in limits {
        for (pickup, limits) in [0.0, 1.0].into_iter().zip(limits) {
            for (hz, limit) in [441.7, 1102.0, 3110.0, 5002.0].into_iter().zip(limits) {
                for loud in [0.1, 1.0] {
                    let y = through(&mut Face::finer(sr as f32, finer), [1.0, 1.0, 1.0, pickup, circuit as f32], &sine(sr, hz, loud, 1.5));
                    let y = &y[24_000..72_000];
                    let level = |f: f64| {
                        let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let w = 0.5 - 0.5 * (TAU * i as f64 / 48e3).cos(); let (s, c) = (TAU * f * i as f64 / sr).sin_cos(); (a + *x as f64 * w * s, b + *x as f64 * w * c) });
                        db(a.hypot(b).max(1e-9))
                    };
                    // where the harmonics up to the second image of the circuit's own rate would land
                    let folded = (1..(800e3 / hz) as usize).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 20.0 && *x < 20e3 && (x % hz).min(hz - x % hz) > 20.0);
                    let (first, folded) = (level(hz), folded.map(|f| (level(f), f)).fold((f64::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a }));
                    println!("{}, pickup {pickup}, {hz} Hz at {loud}: folded {:.1} dB at {:.0} Hz", NAMES[circuit], folded.0 - first, folded.1);
                    far |= folded.0 - first > limit;
                }
            }
        }
    }
    assert!(!far);
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for i in 0..4 {
        for (loud, fuzz) in [(1.0, 0.0), (3.0, 1.0)] {
            let mut r = Face::new(48e3);
            let v = [1.0, fuzz, 1.0, 1.0, i as f32];
            through(&mut r, v, &sine(48e3, 110.0, loud, 1.0));
            let y = through(&mut r, v, &vec![0.0; (TAIL_S * 48e3) as usize]);
            let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
            println!("{}, {loud}, fuzz {fuzz}: {}", NAMES[i], (1..=TAIL_S as usize).map(|s| format!("{:.1e} ", left(s as f32))).collect::<String>());
            assert!(left(TAIL_S) < 1e-4);
        }
    }
}
/// What a host's meters show, at a few settings.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..48_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    for i in 0..4 {
        for fuzz in [0.0, 0.5, 1.0] {
            for (guitar, loud) in [(1.0, 0.1), (1.0, 1.0), (0.5, 1.0)] {
                let x: Vec<f32> = x.iter().map(|x| loud * x).collect();
                let y = through(&mut Face::new(48e3), [INFO.knobs[0].default, fuzz, guitar, 1.0, i as f32], &x);
                println!("{}: pink noise at {:.1} dB, fuzz {fuzz}, guitar {guitar}: {:+.1} dB, peak {:.2}", NAMES[i], rms(&x), rms(&y) - rms(&x), most(&y));
            }
        }
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let chord = |i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / 48000.0).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..48_000).map(|_| noise.next()).collect();
    for (name, loud) in [("chord", 0.0), ("chord", 0.1), ("chord", 1.0), ("noise", 0.1), ("noise", 1.0)] {
        for (circuit, fuzz, moving) in [(0, 1.0, false), (0, 0.5, false), (2, 1.0, false), (3, 1.0, false), (0, 1.0, true)] {
            let mut r = Face::finer(48e3, finer);
            let mut turn = 0.0f32;
            let x: Vec<f32> = (0..48_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); turn += if moving { 0.05 } else { 0.0 }; std::hint::black_box(through(&mut r, [0.7, fuzz - 0.4 * turn.sin().abs(), 1.0, 1.0, circuit as f32], x)); t.elapsed().as_secs_f64() * 48e3 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{name} {loud}, {}, fuzz {fuzz}, moving {moving}: {:.1} % of a core at a quarter of the blocks, {:.1} at half, {:.1} at 99 of 100, {:.1} the slowest", NAMES[circuit], 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2], 100.0 * times[times.len() * 99 / 100], 100.0 * times[times.len() - 1]);
        }
    }
    let start = std::time::Instant::now();
    let r = Face::new(48e3);
    println!("made in {:?}; sums {:?}", start.elapsed(), r.paths[0].steps.count());
}
/// circuit; FUZZ, the guitar's share and the pickup; dB at 30, 100, 300, 1000, 2000, 3000, 4000, 5000 and 8000 Hz
const GAINS: [(usize, f64, f64, f64, [f64; 9]); 16] = [
    (0, 1.000, 1.000, 1.000, [25.08, 37.57, 42.63, 40.95, 30.75, 20.5, 11.8, 13.75, 18.19]),
    (0, 0.000, 1.000, 0.000, [21.84, 33.69, 38.15, 38.93, 38.62, 38.06, 37.38, 36.63, 34.36]),
    (0, 0.500, 0.125, 1.000, [-13.63, -8.95, -8.35, -8.69, -10.22, -13.42, -16.71, -10.31, 3.59]),
    (1, 1.000, 1.000, 1.000, [17.06, 24.81, 24.76, 18.54, 11.35, 4.25, -2.2, 1.4, 8.93]),
    (2, 1.000, 1.000, 1.000, [22.52, 35.73, 43.11, 45.46, 44.43, 41.6, 38.64, 45.11, 54.88]),
    (2, 0.000, 1.000, 0.000, [19.29, 31.56, 36.87, 38.12, 38.22, 38.24, 38.25, 38.25, 38.25]),
    (2, 0.500, 0.125, 1.000, [-16.14, -11.39, -10.78, -11.09, -12.52, -15.58, -18.67, -12.02, 2.81]),
    (3, 0.000, 1.000, 1.000, [-2.93, 8.65, 18.51, 30.82, 28.48, 19.9, 12.76, 15.99, 22.97]),
    (3, 0.000, 0.125, 0.000, [-21.0, -9.5, -0.38, 6.48, 7.86, 8.05, 7.98, 7.79, 6.94]),
    (0, 1.000, 0.125, 1.000, [-5.6, 7.37, 16.39, 18.43, 12.7, 6.41, 0.89, 5.61, 16.24]),
    (0, 1.000, 0.008, 1.000, [-10.51, 3.6, 6.83, 5.54, 1.33, -4.23, -9.37, -4.36, 7.27]),
    (1, 1.000, 0.125, 1.000, [-13.33, -5.17, -3.73, -3.98, -5.56, -8.86, -12.28, -6.03, 7.41]),
    (2, 1.000, 0.125, 1.000, [-8.17, 4.89, 14.73, 24.7, 28.81, 28.49, 26.85, 34.2, 49.03]),
    (2, 1.000, 0.008, 1.000, [-13.44, 2.39, 11.31, 15.44, 14.61, 11.67, 8.62, 15.32, 30.54]),
    (3, 0.000, 0.125, 1.000, [-21.0, -9.51, -0.41, 6.08, 6.03, 3.19, 0.05, 6.55, 20.6]),
    (3, 0.000, 0.008, 1.000, [-44.87, -33.32, -23.78, -14.47, -11.74, -13.23, -15.58, -8.48, 7.44]),
];
/// circuit; FUZZ, the guitar's share and the pickup; hertz and volts in; volts of the first harmonic, and the second to the fifth below it in dB
const TONES: [(usize, f64, f64, f64, f64, f64, [f64; 5]); 34] = [
    (0, 1.00, 1.00, 1.00, 262.0, 0.01, [0.2518, -5.8, -32.4, -12.9, -14.4]),
    (0, 1.00, 1.00, 1.00, 262.0, 0.1, [0.2868, -16.9, -10.2, -17.3, -16.3]),
    (0, 1.00, 1.00, 1.00, 262.0, 1.0, [0.2622, -8.5, -16.6, -11.3, -22.7]),
    (0, 0.00, 1.00, 1.00, 262.0, 0.3, [0.2569, -14.7, -11.1, -16.1, -19.0]),
    (0, 0.50, 1.00, 0.00, 1000.0, 0.1, [0.2338, -5.4, -26.3, -12.8, -13.0]),
    (0, 1.00, 1.00, 0.00, 5000.0, 0.03, [0.2883, -24.2, -10.1, -24.7, -15.6]),
    (0, 1.00, 1.00, 1.00, 5000.0, 0.3, [0.2561, -6.6, -37.6, -13.8, -17.3]),
    (1, 1.00, 1.00, 1.00, 262.0, 0.01, [0.1340, -3.2, -9.0, -19.5, -26.9]),
    (1, 1.00, 1.00, 1.00, 262.0, 0.1, [0.2766, -10.5, -13.4, -12.2, -38.2]),
    (1, 1.00, 1.00, 1.00, 262.0, 1.0, [0.2658, -9.6, -14.4, -11.7, -33.2]),
    (1, 0.00, 1.00, 1.00, 262.0, 0.3, [0.2555, -23.1, -10.1, -24.9, -15.5]),
    (1, 0.50, 1.00, 0.00, 1000.0, 0.1, [0.2060, -3.6, -12.2, -21.2, -12.5]),
    (1, 1.00, 1.00, 0.00, 5000.0, 0.03, [0.2774, -13.3, -11.9, -14.9, -22.5]),
    (1, 1.00, 1.00, 1.00, 5000.0, 0.3, [0.1783, -3.7, -10.5, -21.5, -24.8]),
    (2, 1.00, 1.00, 1.00, 262.0, 0.01, [0.1936, -10.1, -13.8, -12.0, -49.3]),
    (2, 1.00, 1.00, 1.00, 262.0, 0.1, [0.1940, -10.8, -12.9, -12.4, -31.8]),
    (2, 1.00, 1.00, 1.00, 262.0, 1.0, [0.1750, -6.2, -35.2, -11.8, -14.4]),
    (2, 0.00, 1.00, 1.00, 262.0, 0.3, [0.1708, -7.1, -23.3, -12.1, -17.8]),
    (2, 0.50, 1.00, 0.00, 1000.0, 0.1, [0.1128, -1.7, -5.0, -11.2, -33.5]),
    (2, 1.00, 1.00, 0.00, 5000.0, 0.03, [0.1559, -4.0, -13.9, -18.2, -12.2]),
    (2, 1.00, 1.00, 1.00, 5000.0, 0.3, [0.2023, -15.7, -10.6, -16.2, -17.3]),
    (3, 1.00, 1.00, 1.00, 262.0, 0.01, [0.0731, -52.9, -92.5, -127.0, -134.5]),
    (3, 1.00, 1.00, 1.00, 262.0, 0.1, [0.7273, -32.7, -52.2, -72.3, -93.1]),
    (3, 1.00, 1.00, 1.00, 262.0, 1.0, [4.0534, -6.9, -22.3, -17.5, -21.3]),
    (3, 1.00, 1.00, 0.00, 5000.0, 0.03, [1.6664, -15.6, -36.5, -55.2, -72.0]),
    (3, 1.00, 1.00, 1.00, 5000.0, 0.3, [1.8138, -20.0, -37.0, -54.2, -65.4]),
    (0, 1.00, 0.02, 1.00, 262.0, 0.3, [0.2470, -5.6, -26.7, -14.0, -14.9]),
    (2, 1.00, 0.02, 1.00, 262.0, 0.3, [0.1915, -9.4, -14.9, -11.7, -29.7]),
    (0, 1.00, 0.125, 1.00, 262.0, 0.1, [0.2362, -5.1, -19.3, -16.7, -15.7]),
    (0, 1.00, 0.125, 1.00, 3000.0, 0.1, [0.1666, -13.0, -35.7, -42.4, -50.8]),
    (2, 1.00, 0.125, 1.00, 262.0, 0.1, [0.1923, -9.7, -14.5, -11.8, -33.1]),
    (2, 1.00, 0.125, 1.00, 3000.0, 0.1, [0.1917, -9.2, -15.5, -11.8, -27.2]),
    (3, 1.00, 0.125, 1.00, 262.0, 0.1, [0.0846, -52.0, -92.5, -120.3, -122.6]),
    (3, 1.00, 0.125, 1.00, 3000.0, 0.1, [0.1443, -43.6, -84.7, -113.9, -115.8]),
];
