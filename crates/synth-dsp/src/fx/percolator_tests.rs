use super::*;
use crate::{bench, steps::Steps};
use std::f64::consts::TAU;

const USUAL: usize = 1;
/// The two files are the circuit's list of sums as code, for each set of values. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp percolator::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/percolator_written.rs"), "percolator_circuit.rs", |rate| Path::new(0, rate).steps);
}
#[test]
fn the_code_is_that_of_the_usual_values() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/percolator_usual_written.rs"), "percolator_circuit.rs", |rate| Path::new(USUAL, rate).steps);
}
/// `scripts/percolator_circuit.py wiring` asks for them, and compares them with its own.
#[test]
fn netlist() { bench::hand_over(&Path::netlist(0)) }
#[test]
fn netlist_of_the_usual() { bench::hand_over(&Path::netlist(USUAL)) }
/// A clone's maker measured a copy with each set of values, at 9.42 V with a diode in the supply that takes about 0.2. His meter's 10 megohms pull at the bases, so that the second one
/// reads lower than its emitter. Both transistors are fitted to these ten volts.
#[test]
fn it_rests_where_copies_do() {
    for (c, theirs) in [(0, [3.7, 3.77, 3.9, 5.41, 3.8, 3.9]), (USUAL, [1.37, 1.89, 2.01, 2.91, 2.58, 2.01])] {
        let (v, alone) = (Path::at_rest(c, 9.23, |c, n| c.resistor(n, crate::circuit::GROUND, 10e6)), Path::at_rest(c, 9.23, |_, _| ()));
        println!("circuit {c}: collector, base and emitter of each: {v:.2?}, told {theirs:?}; without the meter {alone:.2?}");
        assert!(v.iter().zip(theirs).all(|(a, b)| (a - b).abs() < 0.05));
        // without it, each base is where a transistor that conducts has it
        assert!(alone[2] > alone[1] && alone[4] > alone[5] + 0.4);
    }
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
/// The same sound at both sides, with the knobs at `v` and the circuit `c`; what comes out at the left.
fn through(r: &mut Percolator, c: usize, v: Hands, x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    r.run(&with(v, c), &mut l, &mut right);
    l
}
fn with([a, b, c, d]: Hands, circuit: usize) -> [f32; 5] {
    [a, b, c, d, circuit as f32]
}
const ALL_UP: Hands = [1.0; 4];

/// The numbers are those that `scripts/percolator_circuit.py tested` prints.
#[test]
fn a_small_sound_is_as_loud_as_ngspice_has_it() {
    let mut far = 0;
    for (c, harmonics, diodes, pickup, theirs) in GAINS {
        for (hz, theirs) in [30.0, 100.0, 300.0, 1000.0, 2000.0, 3000.0, 4000.0, 5000.0, 8000.0].into_iter().zip(theirs) {
            let mut path = Path::new(c, RATE);
            path.turn(harmonics, diodes, pickup);
            let [first] = bench::harmonics(RATE, hz, 1e-6, 0.6, |x| path.process([x; 2])[0]);
            let ours = db(first * 1e6);
            println!("{c}: {harmonics} {diodes} {pickup}, {hz} Hz: {ours:.2} dB, ngspice {theirs}");
            far += ((ours - theirs).abs() > if hz > 4.5e3 { 0.15 } else { 0.05 }) as usize;
        }
    }
    assert_eq!(far, 0);
}
/// The first six harmonics of eight waves after 0.6 s of a tone, which is when ngspice's are taken: a loud sound goes on moving the capacitors for many seconds.
fn from_silence(path: &mut Path, rate: f64, hz: f64, volts: f64) -> [f64; 6] {
    let (from, count) = ((0.6 * rate) as usize, (8.0 / hz * rate).round() as usize);
    let mut sums = [[0.0f64; 2]; 6];
    for i in 0..from + count {
        let turn = TAU * (hz * i as f64 / rate).fract();
        let y = path.process([volts * turn.sin(); 2])[0];
        if i < from { continue }
        for (n, sum) in sums.iter_mut().enumerate() {
            let (s, c) = ((n + 1) as f64 * turn).sin_cos();
            *sum = [sum[0] + y * s, sum[1] + y * c];
        }
    }
    sums.map(|[a, b]| 2.0 * a.hypot(b) / count as f64)
}
#[test]
fn it_bends_a_tone_as_ngspice_does() {
    let mut far = 0;
    for (c, harmonics, diodes, pickup, hz, volts, loudest, theirs) in TONES {
        // what folds back at the effect's own rate is too much of so high a tone to compare by
        let rate = if hz > 4e3 { 4.0 * RATE } else { RATE };
        let mut path = Path::new(c, rate);
        path.turn(harmonics, diodes, pickup);
        let y = from_silence(&mut path, rate, hz, volts);
        let most = y.iter().fold(0.0f64, |m, x| m.max(*x));
        let ours: Vec<f64> = y.iter().map(|x| db(x / most)).collect();
        // one that all but cancels is far off in dB and still next to nothing: so by what share of the strongest it is off, too
        let off = ours.iter().zip(&theirs).filter(|x| *x.1 > -50.0).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        let share = ours.iter().zip(&theirs).fold(0.0f64, |m, (a, b)| m.max((10f64.powf(a / 20.0) - 10f64.powf(b / 20.0)).abs()));
        println!("{c}: {harmonics} {diodes} {pickup}, {hz} Hz, {volts} V: {most:.4} {ours:.1?}, ngspice {loudest} {theirs:?}, off {:.2} %, {off:.2} dB, {:.2} % of the strongest, {:?}", 100.0 * (most / loudest - 1.0), 100.0 * share, path.troubles());
        far += (path.troubles()[1] > 0 || (most / loudest - 1.0).abs() > 0.01 || (off > 0.5 && share > 0.01)) as usize;
    }
    assert_eq!(far, 0);
}
/// What is said of the pedal, that it gives even harmonics and keeps odd ones down, is half true: even ones lead in all but soft notes, and the odd ones are always there. It is the
/// transistors that make the even ones, as they are there without the diodes.
#[test]
fn even_harmonics_lead_but_in_soft_notes() {
    for c in 0..CIRCUITS {
        for (diodes, hz, volts, leads) in [(1.0, 330.0, 0.001, false), (1.0, 330.0, 0.03, true), (1.0, 330.0, 0.1, true), (1.0, 110.0, 0.1, true), (0.0, 330.0, 0.1, true)] {
            let mut path = Path::new(c, RATE);
            path.turn(1.0, diodes, 1.0);
            let y: [f64; 9] = bench::harmonics(RATE, hz, volts, 0.6, |x| path.process([x; 2])[0]);
            let all = |from: usize| db(y[from..].iter().step_by(2).map(|x| x * x).sum::<f64>().sqrt() / y[0]);
            println!("circuit {c}, diodes {diodes}, {hz} Hz, {volts} V: even {:.1} dB, odd {:.1}", all(1), all(2));
            assert!(if leads { all(1) > all(2) + 3.0 } else { all(1) < all(2) - 3.0 });
            assert!(diodes == 0.0 || all(2) > -25.0);
        }
    }
}
/// HARMONICS and BALANCE are audio pots, an eighth at half.
#[test]
fn half_way_up_an_audio_pot_is_an_eighth() {
    for c in 0..CIRCUITS {
        let level = |v| { let y = through(&mut Percolator::new(48e3), c, v, &sine(48e3, 200.0, 0.1, 1.0)); rms(&y[24_000..]) };
        let balance = level([1.0, 0.5, 1.0, 1.0]) - level(ALL_UP);
        // so small that nothing bends, the circuit gets an eighth, and a little less treble
        let small = |h: f64| { let mut p = Path::new(c, RATE); p.turn(audio(h), 1.0, 0.0); let [y] = bench::harmonics(RATE, 200.0, 1e-6, 0.6, |x| p.process([x; 2])[0]); db(y) };
        let harmonics = small(0.5) - small(1.0);
        println!("circuit {c}: BALANCE at half {balance:.2} dB, HARMONICS at half {harmonics:.2}");
        assert!((balance + 18.06).abs() < 0.02 && harmonics < -18.0 && harmonics > -24.0);
    }
}
/// The code and the lists say the same to the last bit, and opening a junction at once changes no more than the rounds leave open.
#[test]
fn code_lists_and_short_cuts_agree() {
    for c in 0..CIRCUITS {
        let play = |change: fn(&mut Steps<2>)| {
            let mut path = Path::new(c, RATE);
            change(&mut path.steps);
            let mut noise = crate::Noise::new(5);
            let y: Vec<_> = (0..48_000).map(|i| {
                let t = i as f64 / 48e3;
                if i % 4800 == 0 { path.turn(t, (i / 4800 % 2) as f64, (i / 9600 % 2) as f64) }
                path.process([(TAU * 147.0 * i as f64 / RATE).sin(), 0.3 * noise.next() as f64])
            }).collect();
            (y, path.troubles()[1])
        };
        let (code, missed) = play(|_| ());
        assert!(missed == 0 && code == play(|s| s.by_lists()).0);
        let other = code.iter().flatten().zip(play(|s| s.opens_at(1e-5)).0.iter().flatten()).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("circuit {c}: opened elsewhere {other:.1e} V");
        assert!(other < 1e-3);
    }
}
#[test]
fn a_microvolt_is_not_heard() {
    for c in 0..CIRCUITS {
        for harmonics in [0.1, 0.5, 1.0] {
            let play = |nudge: f64| {
                let mut path = Path::new(c, RATE);
                path.turn(harmonics, 1.0, 1.0);
                (0..96_000).map(|i| path.process([0.3 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
            };
            let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
            println!("circuit {c}, harmonics {harmonics}: {most:.1e} V");
            assert!(most < 5e-3);
        }
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs jumping, and the loudest samples that are let in: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    for c in 0..CIRCUITS {
        let mut r = Percolator::new(48_000.0);
        let mut noise = crate::Noise::new(3);
        for i in 0..200 {
            let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
            let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
            if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
            // half of the time the knobs turn as they would by hand, and half of the time all jump
            if i % 40 < 20 { r.hands = None }
            let v: Hands = std::array::from_fn(|_| 0.5 + 0.5 * noise.next());
            r.run(&with(v, c), &mut x, &mut y);
            assert!(x.iter().chain(&y).all(|x| x.abs() < 12.0));
        }
        println!("circuit {c}: strayed and missed: {:?}", r.paths.paths[way(c, true)].path.troubles());
        for p in &r.paths.paths { assert_eq!(p.path.troubles()[1], 0) }
        r.clear();
        let rest = most(&through(&mut r, c, ALL_UP, &[0.0; 9600]));
        println!("at rest {rest:.1e}");
        assert!(rest < 1e-6);
    }
}
/// A knob by itself makes no sound, and a host's coarse steps add little to what a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    for c in 0..CIRCUITS {
        let turn = |x: &[f32], which: usize, block: usize| {
            let mut r = Percolator::new(48e3);
            let mut out = vec![];
            for (i, x) in x.chunks(block).enumerate() {
                let mut v = [0.5, 0.7, 1.0, 1.0];
                v[which] = 0.5 - 0.5 * (TAU as f32 * 2.0 * (i * block) as f32 / 48e3).cos();
                out.extend(through(&mut r, c, v, x));
            }
            out
        };
        for which in 0..4 {
            let silent = most(&turn(&[0.0; 48_000], which, 480));
            let tone = sine(48e3, 440.0, 0.03, 1.0);
            let (stepped, smooth) = (turn(&tone, which, 512), turn(&tone, which, 1));
            let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
            println!("circuit {c}, knob {which}: silence {silent:.1e}; a tone bends {:.4} against {:.4}", quick(&stepped[4800..]), quick(&smooth[4800..]));
            assert!(silent < 1e-5 && quick(&stepped[4800..]) < 1.15 * quick(&smooth[4800..]));
        }
    }
}
/// DIODES and PICKUP in the middle of a note: what comes on the way is hardly louder than the louder end. Nothing is turned up or down with PICKUP, so its 2 dB are the circuit's.
#[test]
fn a_switch_makes_no_burst() {
    let mut far = 0;
    for (c, which) in [(0, 2), (USUAL, 2), (0, 3), (USUAL, 3)] {
        for (hz, loud) in [(110.0, 0.03), (330.0, 0.003), (330.0, 0.03), (330.0, 1.0), (1000.0, 0.03), (1000.0, 0.1)] {
            let (mut r, tone) = (Percolator::new(48e3), sine(48e3, hz, loud, 4.0));
            let peaks: Vec<[f32; 2]> = tone.chunks(48_000).enumerate().map(|(i, x)| {
                let mut v = ALL_UP;
                v[which] = (i % 2) as f32;
                let y = through(&mut r, c, v, x);
                [most(&y[..14_400]), most(&y[33_600..])]
            }).collect();
            for (w, way) in peaks.windows(2).zip(["on", "off", "on"]) {
                let over = db((w[1][0] / w[0][1].max(w[1][1])) as f64);
                println!("circuit {c}, switch {which} {way}, {hz} Hz at {loud}: {over:+.1} dB over the louder end");
                far += (over > if which == 2 { 1.0 } else { 2.5 }) as usize;
            }
        }
    }
    assert_eq!(far, 0);
}
/// A knob that moves while nothing plays is there when the next note comes, and so is the other circuit.
#[test]
fn it_moves_in_silence() {
    let there = [0.8, 0.5, 1.0, 1.0, 1.0];
    let first = |before: [f32; 5]| {
        let mut slot = Slot::new(&INFO, 48e3);
        let mut play = |v: [f32; 5], mut x: Vec<f32>| { let mut r = x.clone(); slot.process(true, &v, &mut x, &mut r); x };
        play(before, sine(48e3, 440.0, 0.1, 0.5));
        play(before, vec![0.0; 240_000]);
        play(there, vec![0.0; 24_000]);
        rms(&play(there, sine(48e3, 440.0, 0.1, 0.02)))
    };
    let (moved, there) = (first([0.2, 1.0, 0.0, 0.0, 0.0]), first(there));
    println!("moved in silence {moved:.3} dB, there all the time {there:.3}");
    assert!((moved - there).abs() < 0.2);
}
/// A loud sound moves the second base's volts for seconds. Rests don't stop that: a note after one is as from a pedal that ran all the time, on the circuit itself.
#[test]
fn a_rest_is_as_long_as_it_is() {
    for c in 0..CIRCUITS {
        let note = sine(48e3, 330.0, 0.05, 0.2);
        for rest in [0.5, 2.0, 5.0, 15.0, 40.0] {
            let (mut slot, mut path) = (Slot::new(&INFO, 48e3), Percolator::new(48e3));
            let v = ALL_UP;
            let whole = [sine(48e3, 110.0, 1.0, 1.0), vec![0.0; (rest * 48e3) as usize], note.clone()];
            let [mut a, mut b] = [vec![], vec![]];
            for x in &whole {
                let (mut l, mut r) = (x.clone(), x.clone());
                slot.process(true, &with(v, c), &mut l, &mut r);
                (a, b) = (l, through(&mut path, c, v, x));
            }
            let off: Vec<f32> = a.iter().zip(&b).map(|(a, b)| a - b).collect();
            println!("circuit {c}: {rest} s of silence: {:.1} dB off", rms(&off) - rms(&b));
            assert!(rms(&off) - rms(&b) < -20.0);
        }
    }
}
/// At the usual rates a tone comes out as loud as at 48 kHz. By itself, as more of its harmonics fit under a higher rate.
#[test]
fn other_rates_agree() {
    for c in 0..CIRCUITS {
        for (hz, loud, v) in [(110.0, 0.1, ALL_UP), (1000.0, 0.1, [0.5, 1.0, 1.0, 0.0]), (3000.0, 0.1, ALL_UP), (1000.0, 0.03, [1.0, 1.0, 0.0, 1.0])] {
            let play = |sr: f64| { let y = through(&mut Percolator::new(sr as f32), c, v, &sine(sr, hz, loud, 1.0));
                let half = y.len() / 2;
                let (a, b) = y[half..].iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let (s, c) = (TAU * hz * i as f64 / sr).sin_cos(); (a + *x as f64 * s, b + *x as f64 * c) });
                db(a.hypot(b) / half as f64 * 2.0)
            };
            let at_48 = play(48e3);
            for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
                let level = play(sr);
                println!("circuit {c}: {hz} Hz, {v:?} at {sr}: {level:.2} dB, {at_48:.2} at 48 kHz");
                assert!((level - at_48).abs() < 0.1);
            }
        }
    }
}
/// From one to the other and back, in silence and in the middle of a tone: no corner sharper than the two sounds have by themselves, no howl, and afterwards only the one that
/// was asked for runs, and sounds as if it had been switched on when it was asked for.
#[test]
fn the_other_circuit_comes_without_a_click() {
    let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
    for harmonics in [0.4, 1.0] {
        for loud in [0.01, 0.1, 1.0] {
            let v = [harmonics, 1.0, 1.0, 1.0];
            let tone = sine(48e3, 220.0, loud, 3.0);
            let alone = [0, 1].map(|c| through(&mut Percolator::new(48e3), c, v, &tone));
            for (from, to) in [(0, 1), (1, 0)] {
                let mut r = Percolator::new(48e3);
                let at = 24_000 + 37 * from;
                let mut y = through(&mut r, from, v, &tone[..at]);
                y.extend(through(&mut r, to, v, &tone[at..]));
                let (corners, peaks) = ([0, 1].map(|c| quick(&alone[c][4800..])), [0, 1].map(|c| most(&alone[c])));
                // one that begins where the switch was turned, which is what comes in
                let fresh = through(&mut Percolator::new(48e3), to, v, &tone[at..]);
                let ends: Vec<f32> = y[at..].iter().zip(&fresh).skip(24_000).map(|(a, b)| a - b).collect();
                let mut silent = Percolator::new(48e3);
                let mut z = through(&mut silent, from, v, &[0.0; 4800]);
                z.extend(through(&mut silent, to, v, &[0.0; 9600]));
                println!("harmonics {harmonics}, {loud} V, {from} to {to}: corner {:.4}, by themselves {corners:.4?}; peak {:.3}, by themselves {peaks:.3?}; half a second on {:.1} dB from one that began then; in silence {:.1e}", quick(&y[4800..]), most(&y), rms(&ends) - rms(&fresh[24_000..]), most(&z));
                assert!(quick(&y[4800..]) < 1.05 * corners[0].max(corners[1]) && most(&y) < 1.05 * peaks[0].max(peaks[1]) && most(&z) < 1e-6);
                assert!(r.paths.now == way(to, true) && r.paths.next.is_none() && rms(&ends) - rms(&fresh[24_000..]) < -60.0);
            }
        }
    }
}
/// How far `x` is from `y` from 0.3 s on, in dB of `y`. By then the filters that both circuits share have forgotten what was before: they do so by 30 dB and more in each tenth of a second.
fn apart(x: &[f32], y: &[f32]) -> f64 {
    let off: Vec<f32> = x.iter().zip(y).skip(14400).map(|(a, b)| a - b).collect();
    rms(&off) - rms(&y[14400..])
}
/// There, back and there again, and there again after a rest: it always comes from rest, however loud it was played the last time.
#[test]
fn the_other_circuit_forgets_the_last_time() {
    let (v, loud, soft) = (ALL_UP, sine(48e3, 110.0, 1.0, 0.5), sine(48e3, 330.0, 0.05, 0.5));
    for c in 0..CIRCUITS {
        let other = 1 - c;
        let fresh = through(&mut Percolator::new(48e3), c, v, &soft);
        for wakes in [false, true] {
            let mut r = Percolator::new(48e3);
            for at in [other, c, other] { through(&mut r, at, v, &loud); }
            if wakes { r.wake() }
            let off = apart(&through(&mut r, c, v, &soft), &fresh);
            println!("circuit {c}, after a rest {wakes}: {off:.1} dB from a fresh one");
            assert!(off < -60.0 && r.paths.now == way(c, true));
        }
    }
}
/// HARMONICS that turns as the switches do: until the other circuit has run in, the one that played is heard as if nothing came, to the bit, and the other follows the knob too.
#[test]
fn a_knob_may_turn_through_the_change() {
    let tone = sine(48e3, 330.0, 0.1, 1.0);
    // a short way is at its end before the change is, and then nothing would put right what was missed
    for (from, to) in [(0.7, 0.7), (0.7, 0.75), (0.4, 0.9)] {
        // the set of values and DIODES, before and after
        for ((c, d), (next, e)) in [((0, 1.0), (1, 1.0)), ((1, 1.0), (0, 1.0)), ((0, 1.0), (0, 0.0)), ((1, 0.0), (1, 1.0)), ((0, 1.0), (1, 0.0))] {
            let begun = |c, d| { let mut r = Percolator::new(48e3); through(&mut r, c, [from, 1.0, d, 1.0], &[0.0]); r };
            let (mut r, mut stays, mut alone) = (begun(c, d), begun(c, d), begun(next, e));
            let y = through(&mut r, next, [to, 1.0, e, 1.0], &tone);
            let (stays, alone) = (through(&mut stays, c, [to, 1.0, d, 1.0], &tone), through(&mut alone, next, [to, 1.0, e, 1.0], &tone));
            let along = (switched::ALONG_S * 48e3) as usize;
            println!("circuit {c}, diodes {d} to {next}, {e}, harmonics {from} to {to}: {:.1} dB from one that played alone", apart(&y, &alone));
            assert!(y[..along] == stays[..along] && y[..4800] != stays[..4800] && apart(&y, &alone) < -60.0);
        }
    }
}
/// After a short rest it is where it was, to the bit, and after a long one it is as new.
#[test]
fn only_a_long_rest_brings_it_to_rest() {
    let note = sine(48e3, 330.0, 0.05, 0.5);
    for c in 0..CIRCUITS {
        let after = |seconds: f32| {
            let mut r = Percolator::new(48e3);
            through(&mut r, c, ALL_UP, &sine(48e3, 440.0, 1.0, 1.0));
            if seconds > 0.0 { r.rest(&[], (seconds * 48e3) as usize); r.wake() }
            through(&mut r, c, ALL_UP, &note)
        };
        let fresh = through(&mut Percolator::new(48e3), c, ALL_UP, &note);
        let (at_once, short, long) = (after(0.0), after(20.0), after(40.0));
        println!("circuit {c}: from a fresh one, {:.1} dB after 20 s and {:.1} after 40", apart(&short, &fresh), apart(&long, &fresh));
        assert!(short == at_once && apart(&short, &fresh) > -50.0 && apart(&long, &fresh) < -60.0);
    }
}
/// The switch jumps about with the knobs and noise far too loud, also before a change is done: it always finds an answer, and ends at the one asked for.
#[test]
fn the_switch_may_be_flicked() {
    let (mut r, mut noise) = (Percolator::new(48e3), crate::Noise::new(11));
    for i in 0..300 {
        let x: Vec<f32> = (0..97 + i * 7 % 900).map(|_| 10.0 * noise.next()).collect();
        let v: Hands = std::array::from_fn(|_| 0.5 + 0.5 * noise.next());
        assert!(most(&through(&mut r, (noise.next() > 0.0) as usize, v, &x)) < 12.0);
    }
    through(&mut r, USUAL, ALL_UP, &[0.0; 9600]);
    assert!(r.paths.now == way(USUAL, true) && r.paths.next.is_none() && r.paths.paths.iter().all(|p| p.path.troubles()[1] == 0));
}
#[test]
fn a_copy_is_as_one_by_itself() {
    for c in 0..CIRCUITS {
        let play = |p: &mut Path| { p.turn(0.9, 1.0, 1.0); (0..9600).map(|i| p.process([0.3 * (TAU * 220.0 * i as f64 / RATE).sin(); 2])[0] as f32).collect::<Vec<f32>>() };
        bench::copies_are_fresh(&[RATE as f32, 4.0 * 44.1e3], |rate| Path::new(c, rate as f64), |rate| Path::at(c, rate as f64), play);
    }
}
/// The worst that it can be asked for: HARMONICS all the way up, and no pickup to take the treble off.
#[test]
fn clipping_folds_little_back() {
    for c in 0..CIRCUITS {
        let sr = 48e3;
        let mut far = false;
        let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
        for (hz, limit) in [(441.7, LIMITS[c][0]), (1102.0, LIMITS[c][1]), (3110.0, LIMITS[c][2]), (5002.0, LIMITS[c][3])] {
            for loud in [0.1, 1.0] {
                let y = through(&mut Percolator::finer(sr as f32, finer), c, [1.0, 1.0, 1.0, 0.0], &sine(sr, hz, loud, 1.5));
                let y = &y[24_000..72_000];
                let level = |f: f64| {
                    let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let w = 0.5 - 0.5 * (TAU * i as f64 / 48e3).cos(); let (s, c) = (TAU * f * i as f64 / sr).sin_cos(); (a + *x as f64 * w * s, b + *x as f64 * w * c) });
                    db(a.hypot(b).max(1e-9))
                };
                // where the harmonics up to the second image of the circuit's own rate would land
                let folded = (1..(800e3 / hz) as usize).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 20.0 && *x < 20e3 && (x % hz).min(hz - x % hz) > 20.0);
                let (loudest, folded) = (level(hz).max(level(2.0 * hz)), folded.map(|f| (level(f), f)).fold((f64::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a }));
                println!("circuit {c}: {hz} Hz at {loud}: folded {:.1} dB at {:.0} Hz", folded.0 - loudest, folded.1);
                far |= folded.0 - loudest > limit;
            }
        }
        assert!(!far);
    }
}
/// For each set of values.
const LIMITS: [[f64; 4]; CIRCUITS] = [[-65.0, -41.0, -23.0, -22.0], [-62.0, -39.0, -19.0, -19.0]];
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for c in 0..CIRCUITS {
        for (loud, diodes) in [(1.0, 1.0), (3.0, 1.0), (1.0, 0.0)] {
            let mut r = Percolator::new(48e3);
            let v = [1.0, 1.0, diodes, 1.0];
            through(&mut r, c, v, &sine(48e3, 110.0, loud, 1.0));
            let y = through(&mut r, c, v, &vec![0.0; (TAIL_S * 48e3) as usize]);
            let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
            println!("circuit {c}: {loud}, diodes {diodes}: {}", (1..=TAIL_S as usize).map(|s| format!("{:.1e} ", left(s as f32))).collect::<String>());
            assert!(left(TAIL_S) < 1e-4);
        }
    }
}
/// The slowest and the fastest that hosts offer: loud noise and then a tone, and every sample is solved.
#[test]
fn it_runs_at_the_rates_that_hosts_have() {
    for c in 0..CIRCUITS {
        for sr in [8e3, 11.025e3, 48e3, 384e3] {
            let (mut r, mut noise) = (Percolator::new(sr as f32), crate::Noise::new(5));
            let x: Vec<f32> = (0..(0.3 * sr) as usize).map(|_| noise.next()).collect();
            for v in [ALL_UP, [1.0, 1.0, 1.0, 0.0], [1.0, 1.0, 0.0, 1.0]] { assert!(through(&mut r, c, v, &x).iter().all(|y| y.abs() < 10.0)) }
            let y = through(&mut r, c, ALL_UP, &sine(sr, 220.0, 0.1, 2.0));
            let level = rms(&y[y.len() / 2..]);
            println!("circuit {c} at {sr}: {level:.2} dB, {:?}", r.paths.paths[way(c, true)].path.troubles());
            assert!(r.paths.paths[way(c, true)].path.troubles()[1] == 0 && (-20.0..0.0).contains(&level));
        }
    }
}
/// After a loud sound the output can pass through nothing on its way back. Once it has been silent for as long as `gap_s` says, it has nothing more to say.
#[test]
fn once_silent_it_stays_so() {
    for c in 0..CIRCUITS {
        for (hz, loud, harmonics, diodes) in [(110.0, 0.1, 1.0, 1.0), (110.0, 1.0, 1.0, 1.0), (440.0, 3.0, 1.0, 1.0), (440.0, 1.0, 1.0, 0.0), (110.0, 1.0, 0.5, 1.0), (440.0, 1.4, 1.0, 1.0), (440.0, 10.0, 1.0, 1.0), (440.0, 10.0, 1.0, 0.0)] {
            let mut r = Percolator::new(48e3);
            let v = [harmonics, 1.0, diodes, 1.0];
            through(&mut r, c, v, &sine(48e3, hz, loud, 0.5));
            let y = through(&mut r, c, v, &vec![0.0; 25 * 48_000]);
            let (mut quiet, mut longest) = (0, 0);
            for x in &y { if x.abs() < HUSH { quiet += 1 } else { (longest, quiet) = (longest.max(quiet), 0) } }
            println!("circuit {c}: {hz} Hz at {loud}, harmonics {harmonics}, diodes {diodes}: silent for good after {:.1} s, before that for {:.2} s at most", 25.0 - quiet as f32 / 48e3, longest as f32 / 48e3);
            assert!((longest as f32) < 0.5 * r.gap_s(&[]) * 48e3);
        }
    }
}
/// What a host's meters show, at a few settings: with a track as loud as they come it stays under full scale where BALANCE starts.
#[test]
fn how_loud_it_is() {
    for c in 0..CIRCUITS {
        let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
        let x: Vec<f32> = (0..48_000).map(|_| 0.3 * pink.next(noise.next())).collect();
        for (harmonics, diodes) in [(0.3, 1.0), (1.0, 1.0), (1.0, 0.0)] {
            for (volume, loud) in [(INFO.knobs[1].default, 0.1), (INFO.knobs[1].default, 1.0), (1.0, 1.0), (1.0, 10.0)] {
                let x: Vec<f32> = x.iter().map(|x| loud * x).collect();
                let y = through(&mut Percolator::new(48e3), c, [harmonics, volume, diodes, 1.0], &x);
                println!("circuit {c}: pink noise at {:.1} dB, harmonics {harmonics}, diodes {diodes}, balance {volume}: {:+.1} dB, peak {:.2}", rms(&x), rms(&y) - rms(&x), most(&y));
                assert!(volume == 1.0 || most(&y) < 0.9);
            }
        }
    }
}
fn guitar() -> Vec<f32> {
    let file = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../demo/guitar-lead.wav")).unwrap();
    let from = file.windows(4).position(|w| w == b"data").unwrap() + 8;
    file[from..].chunks_exact(2).map(|x| i16::from_le_bytes([x[0], x[1]]) as f32 / 32768.0).collect()
}
/// Where BALANCE starts, a guitar stays under full scale, with the diodes and without.
#[test]
fn a_guitar_stays_under_full_scale() {
    for c in 0..CIRCUITS {
        let x = guitar();
        for diodes in [1.0, 0.0] {
            let y = through(&mut Percolator::new(48e3), c, [1.0, INFO.knobs[1].default, diodes, 1.0], &x);
            println!("circuit {c}, diodes {diodes}: a guitar of {:.2} V at {:.1} dB comes out at {:.2} and {:.1} dB", most(&x), rms(&x), most(&y), rms(&y));
            assert!(most(&y) < 0.95);
        }
    }
}
/// Of one core, in blocks of 256, for the guitar that the demos have and for white noise at full scale, with the diodes and without.
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs_at_each_rate() {
    for c in 0..CIRCUITS {
        let lead = guitar();
        for times in [1, 2, 4] {
            let sr = 48e3 * times as f32;
            let mut noise = crate::Noise::new(3);
            let between = |i: usize| { let (n, part) = (i / times, (i % times) as f32 / times as f32); lead[n] + (lead[n + 1] - lead[n]) * part };
            let sounds: [(&str, Vec<f32>); 2] = [("guitar", (0..2 * sr as usize).map(between).collect()), ("noise", (0..2 * sr as usize).map(|_| noise.next()).collect())];
            for (name, x) in &sounds {
                for diodes in [1.0, 0.0] {
                    // a busy Mac breaks into some blocks: so the same five times over, and of each block the fastest
                    let mut taken = vec![f64::MAX; x.len().div_ceil(256)];
                    for _ in 0..5 {
                        let mut r = Percolator::new(sr);
                        for (x, best) in x.chunks(256).zip(&mut taken) {
                            let t = std::time::Instant::now();
                            std::hint::black_box(through(&mut r, c, [1.0, 0.7, diodes, 1.0], x));
                            *best = best.min(100.0 * t.elapsed().as_secs_f64() * sr as f64 / x.len() as f64);
                        }
                    }
                    let mean = taken.iter().sum::<f64>() / taken.len() as f64;
                    taken.sort_by(f64::total_cmp);
                    println!("circuit {c}: {sr} Hz, {name}, diodes {diodes}: mean {mean:.1} % of a core, half of the blocks under {:.1}, 99 of 100 under {:.1}", taken[taken.len() / 2], taken[taken.len() * 99 / 100]);
                }
            }
        }
    }
}
/// The set of values, the share that HARMONICS lets through, diodes and pickup; dB at 30, 100, 300, 1000, 2000, 3000, 4000, 5000 and 8000 Hz
const GAINS: [(usize, f64, f64, f64, [f64; 9]); 8] = [
    (0, 1.0, 1.0, 1.0, [22.89, 34.08, 43.91, 39.72, 31.75, 24.71, 18.54, 22.54, 31.64]),
    (0, 0.125, 1.0, 1.0, [4.75, 15.18, 21.32, 22.93, 21.96, 18.83, 14.19, 17.62, 22.15]),
    (0, 1.0, 0.0, 1.0, [25.75, 36.79, 46.55, 42.38, 34.43, 27.4, 21.23, 25.23, 34.33]),
    (0, 1.0, 1.0, 0.0, [23.37, 34.44, 43.99, 53.94, 58.27, 59.27, 58.96, 58.17, 55.41]),
    (1, 1.0, 1.0, 1.0, [32.94, 46.17, 52.69, 48.89, 41.93, 35.05, 28.87, 32.79, 41.46]),
    (1, 0.125, 1.0, 1.0, [14.85, 26.94, 30.98, 31.51, 30.47, 27.4, 22.79, 26.19, 30.65]),
    (1, 1.0, 0.0, 1.0, [35.27, 47.76, 54.15, 50.55, 43.67, 36.8, 30.62, 34.55, 43.2]),
    (1, 0.01, 1.0, 0.0, [-6.63, 6.7, 14.53, 17.88, 18.24, 18.27, 18.23, 18.16, 17.84]),
];
/// The same; hertz and volts in; volts of the strongest harmonic, and the first to the sixth below it in dB
const TONES: [(usize, f64, f64, f64, f64, f64, f64, [f64; 6]); 20] = [
    (0, 1.0, 1.0, 1.0, 110.0, 0.1, 0.28792, [0.0, -6.9, -27.2, -14.3, -18.4, -34.7]),
    (0, 1.0, 1.0, 1.0, 330.0, 0.003, 0.20044, [0.0, -26.8, -16.3, -27.1, -26.0, -30.1]),
    (0, 1.0, 1.0, 1.0, 330.0, 0.03, 0.28979, [0.0, -7.2, -29.8, -14.4, -18.9, -34.6]),
    (0, 1.0, 1.0, 1.0, 330.0, 0.3, 0.32211, [0.0, -12.9, -11.9, -14.7, -21.3, -16.8]),
    (0, 1.0, 1.0, 1.0, 1000.0, 0.1, 0.29851, [0.0, -7.8, -21.2, -13.0, -21.1, -23.0]),
    (0, 1.0, 1.0, 0.0, 5000.0, 0.1, 0.27723, [0.0, -4.5, -16.7, -15.9, -12.7, -18.1]),
    (0, 0.125, 1.0, 1.0, 330.0, 0.1, 0.26585, [0.0, -15.9, -16.5, -19.4, -34.5, -23.9]),
    (0, 1.0, 0.0, 1.0, 330.0, 0.003, 0.66102, [0.0, -18.8, -44.1, -86.1, -93.8, -114.9]),
    (0, 1.0, 0.0, 1.0, 330.0, 0.1, 1.71098, [0.0, -7.8, -24.5, -15.5, -25.3, -28.4]),
    (0, 1.0, 0.0, 0.0, 1000.0, 0.3, 1.66045, [0.0, -4.4, -16.2, -16.4, -13.1, -18.3]),
    (1, 1.0, 1.0, 1.0, 110.0, 0.1, 0.24465, [0.0, -3.0, -9.8, -27.6, -13.8, -12.6]),
    (1, 1.0, 1.0, 1.0, 330.0, 0.003, 0.34200, [0.0, -20.2, -15.8, -21.5, -29.6, -24.8]),
    (1, 1.0, 1.0, 1.0, 330.0, 0.03, 0.27553, [0.0, -2.6, -8.1, -21.0, -18.4, -14.8]),
    (1, 1.0, 1.0, 1.0, 330.0, 0.3, 0.33195, [0.0, -4.8, -18.8, -15.1, -13.5, -23.2]),
    (1, 1.0, 1.0, 1.0, 1000.0, 0.1, 0.31885, [0.0, -3.3, -11.1, -26.1, -13.8, -14.6]),
    (1, 1.0, 1.0, 0.0, 5000.0, 0.1, 0.25302, [0.0, -1.7, -5.2, -11.7, -34.8, -15.9]),
    (1, 0.125, 1.0, 1.0, 330.0, 0.1, 0.36601, [0.0, -8.1, -28.0, -16.2, -22.2, -31.9]),
    (1, 1.0, 0.0, 1.0, 330.0, 0.003, 1.22242, [0.0, -26.0, -20.0, -28.9, -50.9, -36.4]),
    (1, 1.0, 0.0, 1.0, 330.0, 0.1, 2.19735, [0.0, -5.0, -21.0, -14.1, -13.2, -22.5]),
    (1, 1.0, 0.0, 0.0, 1000.0, 0.3, 1.65357, [0.0, -1.5, -4.4, -9.5, -21.2, -19.9]),
];
