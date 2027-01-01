use super::{circuit::OLDER, *};
use crate::{bench, steps::Steps};
use std::f64::consts::TAU;

/// `octave_written.rs` is the circuit's list of sums as code. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp octave::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/octave_written.rs"), "octave_circuit.rs", |rate| Path::new(0, rate).steps);
}
#[test]
fn the_code_is_that_of_the_older_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/traced_written.rs"), "octave_circuit.rs", |rate| Path::new(OLDER, rate).steps);
}
/// `scripts/octave_circuit.py wiring` asks for them, and compares them with its own.
#[test]
fn netlist() { bench::hand_over(&Path::netlist(0)) }
#[test]
fn netlist_of_the_older() { bench::hand_over(&Path::netlist(OLDER)) }
/// `scripts/fxmatch.py` plays it by this.
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = Path::new(job.knob("circuit") as usize, job.rate);
        path.turn(job.knob("boost"), job.knob("guitar"), job.knob("tone"), job.knob("octave"));
        move |volts| path.process([volts; 2])[0]
    });
}
/// At four places the maker wrote what he measured, -4.1, -2.8, -2.2 and -1.6 V, and a meter and his transistors are in those. The first is there because the first transistor is
/// the wrong way round, as he drew it: it amplifies little then, and takes more current from the resistors at its base than they can give without going lower.
#[test]
fn it_rests_where_the_makers_did() {
    let v = Path::at_rest(0);
    println!("collector, base and emitter of each: {v:.3?}");
    for (ours, theirs) in [(v[1], -4.1), (v[2], -2.8), (v[5], -2.2), (v[8], -1.6)] { assert!((ours - theirs as f64).abs() < 0.15) }
}

/// On the tracing of the older pedal stand more: -4.3 V at the first base, -4.8 behind its emitter, and -5.3 at the last collector. Three more are written over, and can be read as
/// -2.6 or -3.6, as -3.0 or something else, and as -1.3 or -2.3. Only the lower ones fit the resistors beside them, and with an ordinary first transistor and nothing else amiss the
/// first base doesn't. One that amplifies little is what we took; a leaky one or an aged resistor would fit as well: `notes/fuzz-ty75.md` has what each would sound like.
#[test]
fn the_older_one_rests_where_its_tracing_says() {
    let v = Path::at_rest(OLDER);
    println!("collector, base and emitter of each: {v:.3?}");
    for (ours, theirs) in [(v[1], -4.3), (v[2], -4.8), (v[0], -2.6), (v[8], -1.3), (v[6], -5.3)] { assert!((ours - theirs as f64).abs() < 0.15) }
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
fn through(r: &mut Octave, c: usize, v: [f32; 5], x: &[f32]) -> Vec<f32> {
    let v = with(v, c);
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    r.run(&v, &mut l, &mut right);
    l
}
/// The rows of the one and of the other, each with its circuit.
fn both<T, const N: usize>(one: [T; N], older: [T; N]) -> impl Iterator<Item = (usize, T)> {
    one.into_iter().map(|x| (0, x)).chain(older.into_iter().map(|x| (OLDER, x)))
}
fn with([a, b, c, d, e]: [f32; 5], circuit: usize) -> [f32; 6] {
    [a, b, c, d, e, circuit as f32]
}

/// The numbers are those that `scripts/octave_circuit.py tested` prints.
#[test]
fn a_small_sound_is_as_loud_as_ngspice_has_it() {
    let mut far = 0;
    for (c, (boost, guitar, tone, theirs)) in both(GAINS, OLDER_GAINS) {
        for (hz, theirs) in [30.0, 100.0, 300.0, 1000.0, 2000.0, 3000.0, 4000.0, 5000.0, 8000.0].into_iter().zip(theirs) {
            let mut path = Path::before_the_transformer(c, RATE);
            path.turn(boost, guitar, tone, 1.0);
            let [first] = bench::harmonics(RATE, hz, 1e-6, 0.6, |x| path.process([x; 2])[0]);
            let ours = db(first * 1e6);
            println!("{c}: {boost} {guitar} {tone}, {hz} Hz: {ours:.2} dB, ngspice {theirs}");
            // a step's straight line puts the treble a little lower, which shows where the pickup's resonance makes the curve steep
            far += ((ours - theirs).abs() > if hz > 4.5e3 { 0.15 } else { 0.05 }) as usize;
        }
    }
    assert_eq!(far, 0);
}
/// The first six harmonics of eight waves after 0.4 s of a tone, which is when ngspice's are taken: a loud sound goes on moving the capacitors for many seconds.
fn from_silence(path: &mut Path, rate: f64, hz: f64, volts: f64) -> [f64; 6] {
    let (from, count) = ((0.4 * rate) as usize, (8.0 / hz * rate).round() as usize);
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
fn it_folds_a_tone_as_ngspice_does() {
    let mut far = 0;
    for (c, (boost, guitar, tone, octave, hz, volts, loudest, theirs)) in both(TONES, OLDER_TONES) {
        // what folds back at the effect's own rate is too much of so high a tone to compare by
        let rate = if hz > 4e3 { 4.0 * RATE } else { RATE };
        let mut path = Path::new(c, rate);
        path.turn(boost, guitar, tone, octave);
        let y = from_silence(&mut path, rate, hz, volts);
        let most = y.iter().fold(0.0f64, |m, x| m.max(*x));
        let ours: Vec<f64> = y.iter().map(|x| db(x / most)).collect();
        // one that all but cancels is far off in dB and still next to nothing: so by what share of the strongest it is off, too
        let off = ours.iter().zip(&theirs).filter(|x| *x.1 > -50.0).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        let share = ours.iter().zip(&theirs).fold(0.0f64, |m, (a, b)| m.max((10f64.powf(a / 20.0) - 10f64.powf(b / 20.0)).abs()));
        println!("{c}: {boost} {guitar} {tone} {octave}, {hz} Hz, {volts} V: {most:.4} {ours:.1?}, ngspice {loudest} {theirs:?}, off {:.2} %, {off:.2} dB, {:.2} % of the strongest, {:?}", 100.0 * (most / loudest - 1.0), 100.0 * share, path.troubles());
        far += (path.troubles()[1] > 0 || (most / loudest - 1.0).abs() > 0.01 || (off > 0.5 && share > 0.01)) as usize;
    }
    assert_eq!(far, 0);
}
/// What it is for: an octave up is the loudest of what comes out, and not without the second diode.
#[test]
fn the_octave_is_loudest() {
    for c in 0..CIRCUITS {
        for (octave, hz) in [(1.0, 196.0), (1.0, 330.0), (1.0, 660.0), (1.0, 1320.0), (0.0, 330.0)] {
            let mut path = Path::new(c, RATE);
            path.turn(0.0, 1.0, 1.0, octave);
            let y: [f64; 4] = bench::harmonics(RATE, hz, 0.1, 0.5, |x| path.process([x; 2])[0]);
            println!("circuit {c}, octave {octave}, {hz} Hz: {:.1} dB over the note", db(y[1] / y[0]));
            assert!(if octave == 1.0 { y[1] > 2.0 * y[0] } else { y[1] < y[0] });
        }
    }
}
/// The guitar's sound is what its jack gives with nothing in it, so nothing may happen to it there with both its pots all the way up.
#[test]
fn an_open_jack_gives_back_what_came_in() {
    for hz in [30.0, 300.0, 1000.0, 3000.0, 4000.0, 5000.0, 8000.0, 12_000.0] {
        let [first] = bench::harmonics(RATE, hz, 1.0, 0.1, guitar::open_jack(1.0, Some(1.0), RATE));
        println!("{hz} Hz: {:+.4} dB", db(first));
        assert!(db(first).abs() < 0.01);
    }
}
/// VOLUME and GUITAR are audio pots, an eighth at half.
#[test]
fn half_way_up_an_audio_pot_is_an_eighth() {
    for c in 0..CIRCUITS {
        let level = |v| { let y = through(&mut Octave::new(48e3), c, v, &sine(48e3, 200.0, 0.1, 1.0)); rms(&y[24_000..]) };
        let volume = level([0.5, 0.5, 1.0, 1.0, 1.0]) - level([1.0, 0.5, 1.0, 1.0, 1.0]);
        // a tone at an eighth of the volts with the guitar's pot all the way up, against that pot at half
        let mut path = [Path::before_the_transformer(c, RATE), Path::before_the_transformer(c, RATE)];
        path[0].turn(0.5, audio(0.5), 1.0, 1.0);
        path[1].turn(0.5, 1.0, 1.0, 1.0);
        let [half, full] = path.map(|mut p| { let [y] = bench::harmonics(RATE, 200.0, 1e-5, 0.6, |x| p.process([x; 2])[0]); db(y) });
        println!("circuit {c}: VOLUME at half {volume:.2} dB, GUITAR at half {:.2}", half - full);
        assert!((volume + 18.06).abs() < 0.02 && (half - full + 18.06).abs() < 1.0);
    }
}
/// BOOST is a reverse audio pot: half way it has an eighth of its ohms in, and the octave of a tone is as loud as ngspice has it there.
#[test]
fn half_way_up_the_boost_is_nearly_all() {
    for c in 0..CIRCUITS {
        let y = through(&mut Octave::new(48e3), c, [1.0, 0.5, 1.0, 1.0, 1.0], &sine(48e3, 1000.0, 0.03, 0.5));
        let (a, b) = y[19_200..].iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let (s, c) = (TAU * 2000.0 * i as f64 / 48e3).sin_cos(); (a + *x as f64 * s, b + *x as f64 * c) });
        let ours = 2.0 * a.hypot(b) / (y.len() - 19_200) as f64;
        let theirs = [TONES, OLDER_TONES][c].iter().find(|t| (t.0, t.4, t.5) == (0.875, 1000.0, 0.03)).unwrap().6 * DOWN;
        println!("circuit {c}: {ours:.5}, ngspice {theirs:.5}");
        assert!((ours / theirs - 1.0).abs() < 0.02);
    }
}
/// What the diodes let through stands to one side of zero, and what comes out doesn't.
#[test]
fn no_steady_voltage_comes_out() {
    for c in 0..CIRCUITS {
        let x = sine(48e3, 330.0, 0.1, 1.0);
        let mean = |y: &[f64]| y.iter().sum::<f64>() / y.len() as f64;
        let mut path = Path::new(c, RATE);
        path.turn(audio(1.0), 1.0, 1.0, 1.0);
        let before: Vec<f64> = sine(RATE, 330.0, 0.1, 1.0).into_iter().map(|x| path.process([x as f64; 2])[0]).collect();
        let y: Vec<f64> = through(&mut Octave::new(48e3), c, [1.0; 5], &x).into_iter().map(f64::from).collect();
        let (before, after) = (mean(&before[before.len() / 2..]) * DOWN, mean(&y[24_000..]));
        println!("circuit {c}: before {before:.5}, after {after:.5}");
        assert!(before.abs() > 0.02 && after.abs() < 0.01 * before.abs());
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
                if i % 4800 == 0 { path.turn(t, 1.0 - 0.5 * t, 1.0 - 0.9 * t, (i / 4800 % 2) as f64) }
                path.process([(TAU * 147.0 * i as f64 / RATE).sin(), 0.3 * noise.next() as f64])
            }).collect();
            (y, path.troubles()[1])
        };
        let (code, missed) = play(|_| ());
        assert!(missed == 0 && code == play(|s| s.by_lists()).0);
        let other = code.iter().flatten().zip(play(|s| s.opens_at(1e-6)).0.iter().flatten()).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("circuit {c}: opened elsewhere {other:.1e} V");
        assert!(other < 1e-3);
    }
}
#[test]
fn a_microvolt_is_not_heard() {
    for c in 0..CIRCUITS {
        for boost in [0.0, 0.5, 1.0] {
            let play = |nudge: f64| {
                let mut path = Path::new(c, RATE);
                path.turn(boost, 1.0, 1.0, 1.0);
                (0..96_000).map(|i| path.process([0.3 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
            };
            let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
            println!("circuit {c}, boost {boost}: {most:.1e} V");
            assert!(most < 5e-3);
        }
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs jumping, and the loudest samples that are let in: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    for c in 0..CIRCUITS {
        let mut r = Octave::new(48_000.0);
        let mut noise = crate::Noise::new(3);
        for i in 0..200 {
            let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
            let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
            if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
            // half of the time the knobs turn as they would by hand, and half of the time all jump
            if i % 40 < 20 { r.hands = None }
            let v: [f32; 5] = std::array::from_fn(|_| 0.5 + 0.5 * noise.next());
            r.run(&with([v[0], v[1], v[2], v[3], v[4].round()], c), &mut x, &mut y);
            assert!(x.iter().chain(&y).all(|x| x.abs() < 12.0));
        }
        println!("circuit {c}: strayed and missed: {:?}", r.paths.paths[c].troubles());
        assert_eq!(r.paths.paths[c].troubles()[1], 0);
        r.clear();
        let rest = most(&through(&mut r, c, [1.0; 5], &[0.0; 9600]));
        println!("at rest {rest:.1e}");
        assert!(rest < 1e-6);
    }
}
/// A knob by itself makes no sound, and a host's coarse steps add little to what a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    for c in 0..CIRCUITS {
        let turn = |x: &[f32], which: usize, block: usize| {
            let mut r = Octave::new(48e3);
            let mut out = vec![];
            for (i, x) in x.chunks(block).enumerate() {
                let mut v = [0.7, 0.5, 1.0, 1.0, 1.0];
                v[which] = 0.5 - 0.5 * (TAU as f32 * 2.0 * (i * block) as f32 / 48e3).cos();
                out.extend(through(&mut r, c, v, x));
            }
            out
        };
        for which in 0..5 {
            let silent = most(&turn(&[0.0; 48_000], which, 480));
            let tone = sine(48e3, 440.0, 0.03, 1.0);
            let (stepped, smooth) = (turn(&tone, which, 512), turn(&tone, which, 1));
            let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
            println!("circuit {c}, knob {which}: silence {silent:.1e}; a tone bends {:.4} against {:.4}", quick(&stepped[4800..]), quick(&smooth[4800..]));
            assert!(silent < 1e-5 && quick(&stepped[4800..]) < 1.15 * quick(&smooth[4800..]));
        }
    }
}
/// A knob that moves while nothing plays is there when the next note comes, and so is the other circuit.
#[test]
fn it_moves_in_silence() {
    let there = [0.5, 0.9, 0.8, 0.6, 1.0, 1.0];
    let first = |before: [f32; 6]| {
        let mut slot = Slot::new(&INFO, 48e3);
        let mut play = |v: [f32; 6], mut x: Vec<f32>| { let mut r = x.clone(); slot.process(true, &v, &mut x, &mut r); x };
        play(before, sine(48e3, 440.0, 0.1, 0.5));
        play(before, vec![0.0; 240_000]);
        play(there, vec![0.0; 24_000]);
        rms(&play(there, sine(48e3, 440.0, 0.1, 0.02)))
    };
    let (moved, there) = (first([1.0, 0.0, 1.0, 0.1, 0.0, 0.0]), first(there));
    println!("moved in silence {moved:.3} dB, there all the time {there:.3}");
    assert!((moved - there).abs() < 0.2);
}
/// A loud sound moves the first base's volts for seconds. Rests don't stop that: a note after one is as from a pedal that ran all the time, on the circuit itself.
#[test]
fn a_rest_is_as_long_as_it_is() {
    for c in 0..CIRCUITS {
        let note = sine(48e3, 330.0, 0.05, 0.2);
        for rest in [0.5, 2.0, 5.0, 8.0, 15.0] {
            let (mut slot, mut path) = (Slot::new(&INFO, 48e3), Octave::new(48e3));
            let v = [1.0, 0.3, 1.0, 1.0, 1.0];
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
/// At the usual rates the octave comes out as loud as at 48 kHz. By itself, as more of its harmonics fit under a higher rate.
#[test]
fn other_rates_agree() {
    for c in 0..CIRCUITS {
        for (hz, loud, v) in [(110.0, 0.1, [1.0, 0.5, 1.0, 1.0, 1.0]), (1000.0, 0.1, [1.0, 1.0, 1.0, 0.0, 1.0]), (3000.0, 0.1, [1.0, 0.0, 1.0, 1.0, 1.0]), (1000.0, 0.03, [1.0, 0.0, 1.0, 1.0, 0.0])] {
            let play = |sr: f64| { let y = through(&mut Octave::new(sr as f32), c, v, &sine(sr, hz, loud, 1.0));
                let half = y.len() / 2;
                let (a, b) = y[half..].iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let (s, c) = (TAU * 2.0 * hz * i as f64 / sr).sin_cos(); (a + *x as f64 * s, b + *x as f64 * c) });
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
    for boost in [0.2, 1.0] {
        for loud in [0.01, 0.1, 1.0] {
            let v = [1.0, boost, 1.0, 1.0, 1.0];
            let tone = sine(48e3, 220.0, loud, 3.0);
            let alone = [0, 1].map(|c| through(&mut Octave::new(48e3), c, v, &tone));
            for (from, to) in [(0, 1), (1, 0)] {
                let mut r = Octave::new(48e3);
                let at = 24_000 + 37 * from;
                let mut y = through(&mut r, from, v, &tone[..at]);
                y.extend(through(&mut r, to, v, &tone[at..]));
                let (corners, peaks) = ([0, 1].map(|c| quick(&alone[c][4800..])), [0, 1].map(|c| most(&alone[c])));
                // one that begins where the switch was turned, which is what comes in
                let fresh = through(&mut Octave::new(48e3), to, v, &tone[at..]);
                let ends: Vec<f32> = y[at..].iter().zip(&fresh).skip(24_000).map(|(a, b)| a - b).collect();
                let mut silent = Octave::new(48e3);
                let mut z = through(&mut silent, from, v, &[0.0; 4800]);
                z.extend(through(&mut silent, to, v, &[0.0; 9600]));
                println!("boost {boost}, {loud} V, {from} to {to}: corner {:.4}, by themselves {corners:.4?}; peak {:.3}, by themselves {peaks:.3?}; half a second on {:.1} dB from one that began then; in silence {:.1e}", quick(&y[4800..]), most(&y), rms(&ends) - rms(&fresh[24_000..]), most(&z));
                assert!(quick(&y[4800..]) < 1.05 * corners[0].max(corners[1]) && most(&y) < 1.05 * peaks[0].max(peaks[1]) && most(&z) < 1e-6);
                assert!(r.paths.now == to && r.paths.next.is_none() && rms(&ends) - rms(&fresh[24_000..]) < -60.0);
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
    let (v, loud, soft) = ([1.0, 0.2, 1.0, 1.0, 1.0], sine(48e3, 110.0, 1.0, 0.5), sine(48e3, 330.0, 0.05, 0.5));
    for c in 0..CIRCUITS {
        let other = 1 - c;
        let fresh = through(&mut Octave::new(48e3), c, v, &soft);
        for wakes in [false, true] {
            let mut r = Octave::new(48e3);
            for at in [other, c, other] { through(&mut r, at, v, &loud); }
            if wakes { r.wake() }
            let off = apart(&through(&mut r, c, v, &soft), &fresh);
            println!("circuit {c}, after a rest {wakes}: {off:.1} dB from a fresh one");
            assert!(off < -60.0 && r.paths.now == c);
        }
    }
}
/// A knob that turns as the switch does: until the other circuit has run in, the one that played is heard as if nothing came, to the bit, and the other follows the knob too.
#[test]
fn a_knob_may_turn_through_the_change() {
    let tone = sine(48e3, 330.0, 0.1, 1.0);
    // a short way is at its end before the change is, and then nothing would put right what was missed
    for (from, to) in [(0.5, 0.5), (0.5, 0.55), (0.2, 0.8)] {
        for c in 0..CIRCUITS {
            let [a, b] = [from, to].map(|boost| [1.0, boost, 1.0, 1.0, 1.0]);
            let [mut r, mut stays, mut alone] = [1 - c, 1 - c, c].map(|c| { let mut r = Octave::new(48e3); through(&mut r, c, a, &[0.0]); r });
            let (y, stays, alone) = (through(&mut r, c, b, &tone), through(&mut stays, 1 - c, b, &tone), through(&mut alone, c, b, &tone));
            let along = (switched::ALONG_S * 48e3) as usize;
            // each 10 ms of the first 100
            let level = |x: &[f32]| -> Vec<f64> { x[..4800].chunks(480).map(rms).collect() };
            let over = level(&y).iter().zip(level(&stays)).zip(level(&alone)).fold(f64::MIN, |m, ((y, a), b)| m.max(y - a.max(b)));
            println!("to circuit {c}, boost {from} to {to}: {:.1} dB from one that played alone; in the first 100 ms at most {over:+.1} dB over the louder of the two", apart(&y, &alone));
            assert!(y[..along] == stays[..along] && y[..4800] != stays[..4800] && over < 1.0 && apart(&y, &alone) < -60.0);
        }
    }
}
/// A rest drops a change that is under way: what the switch says then is heard at once.
#[test]
fn a_rest_ends_a_change() {
    let (v, tone, short) = ([1.0, 0.2, 1.0, 1.0, 1.0], sine(48e3, 330.0, 0.1, 0.5), sine(48e3, 330.0, 0.1, 0.02));
    for c in 0..CIRCUITS {
        // turned back during the rest: as if it had never been turned. Otherwise the other one, from rest
        let [mut back, mut never, mut on] = [1 - c, c, 1 - c].map(|next| {
            let mut r = Octave::new(48e3);
            through(&mut r, c, v, &tone);
            through(&mut r, next, v, &short);
            assert!(r.paths.now == c && r.paths.next.is_some() == (next != c));
            r.wake();
            r
        });
        assert!(through(&mut back, c, v, &tone) == through(&mut never, c, v, &tone));
        let first = through(&mut on, 1 - c, v, &tone[..1]);
        assert!(on.paths.now == 1 - c && on.paths.next.is_none() && first[0].is_finite());
        let (y, fresh) = (through(&mut on, 1 - c, v, &tone[1..]), through(&mut Octave::new(48e3), 1 - c, v, &tone));
        println!("from circuit {c}: {:.1} dB from a fresh one", apart(&y, &fresh[1..]));
        assert!(apart(&y, &fresh[1..]) < -60.0);
    }
}
/// The switch jumps about with the knobs and noise far too loud, also before a change is done: it always finds an answer, and ends at the one asked for.
#[test]
fn the_switch_may_be_flicked() {
    let (mut r, mut noise) = (Octave::new(48e3), crate::Noise::new(11));
    for i in 0..300 {
        let x: Vec<f32> = (0..97 + i * 7 % 900).map(|_| 10.0 * noise.next()).collect();
        let v: [f32; 5] = std::array::from_fn(|_| 0.5 + 0.5 * noise.next());
        assert!(most(&through(&mut r, (noise.next() > 0.0) as usize, v, &x)) < 12.0);
    }
    through(&mut r, OLDER, [1.0; 5], &[0.0; 9600]);
    assert!(r.paths.now == OLDER && r.paths.next.is_none() && r.paths.paths.iter().all(|p| p.troubles()[1] == 0));
}
/// What came before the switch sounds as it did, to the bit: this is all that the effect was then, for its one circuit.
#[test]
fn the_first_position_is_what_there_was() {
    let sr = 48e3f32;
    let (rate, x) = (Raised::new(sr, DOUBLINGS), guitar());
    for v in [[0.7, 0.2, 1.0, 1.0, 1.0], [1.0, 1.0, 0.6, 0.3, 0.0]] {
        let (mut rate, mut path) = (rate.clone(), Path::new(0, rate.hertz()));
        let [volume, boost, guitar, tone, octave] = v.map(|x: f32| x as f64);
        path.turn(1.0 - audio(1.0 - boost), audio(guitar), audio(tone), octave);
        let (mut steady, block) = ([0.0f32; 2], pole(BLOCK_HZ, sr));
        let was: Vec<f32> = x.iter().map(|x| {
            let mut y = rate.through([*x; 2], |x| path.process(x.map(|x| (x * FULL_V) as f64)).map(|y| (y * DOWN) as f32));
            for (y, steady) in y.iter_mut().zip(&mut steady) { *steady += (*y - *steady) * block; *y -= *steady }
            y[0] * audio(volume) as f32 / FULL_V
        }).collect();
        // a project from then has no value for the switch, and so gets what it starts with
        let (mut left, mut right) = (x.clone(), x.clone());
        let knobs = [v[0], v[1], v[2], v[3], v[4], INFO.knobs[5].default];
        Octave::new(sr).run(&knobs, &mut left, &mut right);
        assert!(most(&was) > 0.05 && was == left);
    }
}
#[test]
fn a_copy_is_as_one_by_itself() {
    for c in 0..CIRCUITS {
        let play = |p: &mut Path| { p.turn(0.9, 1.0, 1.0, 1.0); (0..9600).map(|i| p.process([0.3 * (TAU * 220.0 * i as f64 / RATE).sin(); 2])[0] as f32).collect::<Vec<f32>>() };
        bench::copies_are_fresh(&[RATE as f32, 4.0 * 44.1e3], |rate| Path::new(c, rate as f64), |rate| Path::at(c, rate as f64), play);
    }
}
/// The worst that it can be asked for: BOOST all the way up.
#[test]
fn clipping_folds_little_back() {
    for c in 0..CIRCUITS {
        let sr = 48e3;
        let mut far = false;
        let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
        for (hz, limit) in [(441.7, LIMITS[c][0]), (1102.0, LIMITS[c][1]), (3110.0, LIMITS[c][2]), (5002.0, LIMITS[c][3])] {
            for loud in [0.1, 1.0] {
                let y = through(&mut Octave::finer(sr as f32, finer), c, [1.0; 5], &sine(sr, hz, loud, 1.5));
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
/// For Tycobrahe's own and the older one.
const LIMITS: [[f64; 4]; CIRCUITS] = [[-55.0, -44.0, -29.0, -22.0], [-55.0, -42.0, -29.0, -22.0]];
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for c in 0..CIRCUITS {
        for (loud, boost) in [(1.0, 0.0), (3.0, 1.0)] {
            let mut r = Octave::new(48e3);
            let v = [1.0, boost, 1.0, 1.0, 1.0];
            through(&mut r, c, v, &sine(48e3, 110.0, loud, 1.0));
            let y = through(&mut r, c, v, &vec![0.0; (TAIL_S * 48e3) as usize]);
            let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
            println!("circuit {c}: {loud}, boost {boost}: {}", (1..=TAIL_S as usize).map(|s| format!("{:.1e} ", left(s as f32))).collect::<String>());
            assert!(left(TAIL_S) < 1e-4);
        }
    }
}
/// What a host's meters show, at a few settings: with a track as loud as they come it stays under full scale where VOLUME starts.
#[test]
fn how_loud_it_is() {
    for c in 0..CIRCUITS {
        let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
        let x: Vec<f32> = (0..48_000).map(|_| 0.3 * pink.next(noise.next())).collect();
        for boost in [0.0, 0.5, 1.0] {
            for (volume, loud) in [(INFO.knobs[0].default, 0.1), (INFO.knobs[0].default, 1.0), (1.0, 1.0), (1.0, 10.0)] {
                let x: Vec<f32> = x.iter().map(|x| loud * x).collect();
                let y = through(&mut Octave::new(48e3), c, [volume, boost, 1.0, 1.0, 1.0], &x);
                println!("circuit {c}: pink noise at {:.1} dB, boost {boost}, volume {volume}: {:+.1} dB, peak {:.2}", rms(&x), rms(&y) - rms(&x), most(&y));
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
/// The coil is an ideal one, and so the circuit gives more volts than its battery has. Where the knobs start, a guitar still stays under full scale.
#[test]
fn a_guitar_stays_under_full_scale() {
    for c in 0..CIRCUITS {
        let x = guitar();
        for boost in [INFO.knobs[1].default, 1.0] {
            let mut path = Path::new(c, RATE);
            path.turn(1.0 - audio(1.0 - boost as f64), 1.0, 1.0, 1.0);
            let volts = x.windows(2).flat_map(|w| [0.0, 0.25, 0.5, 0.75].map(|p| w[0] + (w[1] - w[0]) * p)).fold(0.0f64, |m, x| m.max(path.process([x as f64; 2])[0].abs()));
            let heard = most(&through(&mut Octave::new(48e3), c, [INFO.knobs[0].default, boost, 1.0, 1.0, 1.0], &x));
            println!("circuit {c}: a guitar of {:.2} V, boost {boost}: the circuit gives {volts:.1} V at its peak, and {heard:.2} of full scale comes out", most(&x));
            assert!(heard < 0.95);
        }
    }
}
/// Of one core, in blocks of 256, for the guitar that the demos have and for white noise at full scale, with the knobs where they start and all the way up.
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
                for boost in [INFO.knobs[1].default, 1.0] {
                    // a busy Mac breaks into some blocks: so the same five times over, and of each block the fastest
                    let mut taken = vec![f64::MAX; x.len().div_ceil(256)];
                    for _ in 0..5 {
                        let mut r = Octave::new(sr);
                        for (x, best) in x.chunks(256).zip(&mut taken) {
                            let t = std::time::Instant::now();
                            std::hint::black_box(through(&mut r, c, [0.7, boost, 1.0, 1.0, 1.0], x));
                            *best = best.min(100.0 * t.elapsed().as_secs_f64() * sr as f64 / x.len() as f64);
                        }
                    }
                    let mean = taken.iter().sum::<f64>() / taken.len() as f64;
                    taken.sort_by(f64::total_cmp);
                    println!("circuit {c}: {sr} Hz, {name}, boost {boost}: mean {mean:.1} % of a core, half of the blocks under {:.1}, 99 of 100 under {:.1}", taken[taken.len() / 2], taken[taken.len() * 99 / 100]);
                }
            }
        }
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let c = 0;
    let chord = |i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / 48000.0).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let finer = std::env::var("DOUBLINGS").map_or(DOUBLINGS, |x| x.parse().unwrap());
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..48_000).map(|_| noise.next()).collect();
    for (name, loud) in [("chord", 0.0), ("chord", 0.1), ("chord", 1.0), ("noise", 0.1), ("noise", 1.0)] {
        for (boost, moving) in [(0.5, false), (1.0, false), (1.0, true)] {
            let mut r = Octave::finer(48e3, finer);
            let mut turn = 0.0f32;
            let x: Vec<f32> = (0..48_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); turn += if moving { 0.05 } else { 0.0 }; std::hint::black_box(through(&mut r, c, [0.7, boost - 0.4 * turn.sin().abs(), 1.0, 1.0, 1.0], x)); t.elapsed().as_secs_f64() * 48e3 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{name} {loud}, boost {boost}, moving {moving}: {:.1} % of a core at a quarter of the blocks, {:.1} at half, {:.1} at 99 of 100, {:.1} the slowest", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2], 100.0 * times[times.len() * 99 / 100], 100.0 * times[times.len() - 1]);
        }
    }
    let start = std::time::Instant::now();
    let r = Octave::new(48e3);
    println!("made in {:?}; sums {:?}", start.elapsed(), r.paths.paths[c].steps.count());
}
/// The boost pot's share that is out of the way, the guitar's volume and its tone; dB before the transformer at 30, 100, 300, 1000, 2000, 3000, 4000, 5000 and 8000 Hz
const GAINS: [(f64, f64, f64, [f64; 9]); 7] = [
    (1.0, 1.0, 1.0, [47.55, 62.06, 70.52, 71.35, 64.0, 56.36, 50.85, 50.35, 51.56]),
    (0.0, 1.0, 1.0, [36.76, 34.08, 33.44, 33.43, 33.59, 33.09, 30.5, 29.66, 30.51]),
    (0.875, 1.0, 1.0, [47.84, 51.6, 50.73, 50.78, 51.09, 49.6, 45.03, 43.88, 44.89]),
    (0.875, 0.125, 1.0, [27.65, 32.68, 31.88, 31.33, 29.76, 27.23, 25.91, 28.84, 36.38]),
    (0.875, 1.0, 0.125, [47.91, 51.65, 50.35, 48.97, 45.63, 40.81, 37.19, 38.07, 42.12]),
    (0.875, 1.0, 0.0001, [47.94, 51.92, 52.23, 46.84, 31.03, 21.27, 15.17, 14.65, 16.82]),
    (0.5, 0.125, 0.0001, [23.03, 21.71, 22.22, 17.14, 0.97, -9.03, -15.4, -16.22, -15.07]),
];
/// The same three and the octave; hertz and volts in; volts of the strongest harmonic, and the first to the sixth below it in dB
const TONES: [(f64, f64, f64, f64, f64, f64, f64, [f64; 6]); 14] = [
    (1.0, 1.0, 1.0, 1.0, 330.0, 0.01, 1.8187, [0.0, -1.6, -11.0, -7.4, -12.3, -11.6]),
    (1.0, 1.0, 1.0, 1.0, 330.0, 0.1, 2.6597, [0.0, -11.2, -8.3, -22.2, -13.9, -15.9]),
    (1.0, 1.0, 1.0, 1.0, 330.0, 1.0, 2.7890, [0.0, -8.7, -13.8, -14.2, -16.2, -19.3]),
    (0.0, 1.0, 1.0, 1.0, 330.0, 0.1, 2.0334, [-17.8, 0.0, -11.5, -10.0, -19.8, -28.1]),
    (0.0, 1.0, 1.0, 1.0, 330.0, 1.0, 2.7232, [0.0, -10.8, -11.7, -13.7, -19.8, -17.6]),
    (0.875, 1.0, 1.0, 1.0, 110.0, 0.1, 2.9067, [0.0, -6.9, -4.1, -13.8, -8.7, -12.1]),
    (0.875, 1.0, 1.0, 1.0, 1000.0, 0.03, 0.9881, [-3.0, 0.0, -15.6, -2.6, -10.1, -5.7]),
    (1.0, 1.0, 1.0, 1.0, 1000.0, 0.3, 2.1695, [0.0, -5.2, -13.3, -16.8, -13.3, -15.6]),
    (1.0, 1.0, 1.0, 1.0, 5000.0, 0.03, 1.4256, [-13.7, 0.0, -28.3, -3.5, -15.6, -7.9]),
    (0.0, 1.0, 1.0, 1.0, 5000.0, 0.3, 1.2547, [-3.1, 0.0, -8.2, -4.2, -6.2, -13.6]),
    (0.875, 0.125, 1.0, 1.0, 330.0, 0.3, 1.7075, [-2.6, 0.0, -14.2, -4.1, -12.4, -8.4]),
    (0.875, 1.0, 0.0001, 1.0, 660.0, 0.1, 2.0609, [0.0, -6.8, -11.6, -16.3, -12.0, -17.1]),
    (0.875, 1.0, 1.0, 0.0, 330.0, 0.1, 3.4018, [0.0, -7.9, -18.2, -11.3, -19.6, -18.9]),
    (1.0, 1.0, 1.0, 0.0, 1000.0, 0.1, 3.7698, [0.0, -6.7, -26.3, -11.6, -15.5, -26.6]),
];
/// The same for the older pedal, by `traced_tested`.
const OLDER_GAINS: [(f64, f64, f64, [f64; 9]); 7] = [
    (1.0, 1.0, 1.0, [45.0, 61.81, 70.04, 69.62, 61.7, 53.85, 48.34, 47.95, 49.65]),
    (0.0, 1.0, 1.0, [28.81, 26.87, 26.08, 26.04, 26.16, 25.67, 23.31, 22.56, 23.41]),
    (0.875, 1.0, 1.0, [40.85, 39.43, 38.46, 38.44, 38.64, 38.0, 34.92, 33.97, 34.9]),
    (0.875, 0.125, 1.0, [20.96, 20.8, 19.78, 19.25, 17.84, 15.53, 14.48, 17.7, 26.02]),
    (0.875, 1.0, 0.125, [40.93, 39.47, 38.08, 36.69, 33.45, 28.93, 25.66, 26.89, 31.72]),
    (0.875, 1.0, 0.0001, [40.95, 39.75, 39.98, 34.62, 18.81, 9.11, 3.09, 2.69, 5.29]),
    (0.5, 0.125, 0.0001, [13.28, 11.92, 12.32, 7.24, -8.91, -18.87, -25.19, -25.97, -24.65]),
];
const OLDER_TONES: [(f64, f64, f64, f64, f64, f64, f64, [f64; 6]); 14] = [
    (1.0, 1.0, 1.0, 1.0, 330.0, 0.01, 2.0729, [0.0, -3.4, -9.4, -10.1, -10.3, -17.7]),
    (1.0, 1.0, 1.0, 1.0, 330.0, 0.1, 2.7950, [0.0, -12.0, -8.5, -19.9, -14.9, -15.4]),
    (1.0, 1.0, 1.0, 1.0, 330.0, 1.0, 2.7469, [0.0, -8.4, -13.7, -14.4, -16.0, -18.8]),
    (0.0, 1.0, 1.0, 1.0, 330.0, 0.1, 1.2401, [-54.5, 0.0, -49.5, -14.2, -60.0, -21.8]),
    (0.0, 1.0, 1.0, 1.0, 330.0, 1.0, 2.4228, [0.0, -10.3, -8.7, -18.3, -15.0, -12.7]),
    (0.875, 1.0, 1.0, 1.0, 110.0, 0.1, 1.9947, [0.0, -0.6, -4.2, -7.2, -7.8, -19.7]),
    (0.875, 1.0, 1.0, 1.0, 1000.0, 0.03, 1.5308, [-29.0, 0.0, -31.9, -13.5, -41.7, -21.3]),
    (1.0, 1.0, 1.0, 1.0, 1000.0, 0.3, 2.2940, [0.0, -5.1, -13.0, -17.2, -13.3, -15.2]),
    (1.0, 1.0, 1.0, 1.0, 5000.0, 0.03, 1.7178, [-10.2, 0.0, -14.9, -5.6, -9.1, -16.8]),
    (0.0, 1.0, 1.0, 1.0, 5000.0, 0.3, 2.2576, [-21.3, 0.0, -17.7, -11.0, -27.8, -20.2]),
    (0.875, 0.125, 1.0, 1.0, 330.0, 0.3, 1.7675, [-33.6, 0.0, -28.7, -13.9, -36.1, -20.9]),
    (0.875, 1.0, 0.0001, 1.0, 660.0, 0.1, 1.3993, [-1.4, 0.0, -10.4, -4.7, -5.9, -13.6]),
    (0.875, 1.0, 1.0, 0.0, 330.0, 0.1, 3.3040, [0.0, -8.1, -17.4, -11.5, -20.9, -18.5]),
    (1.0, 1.0, 1.0, 0.0, 1000.0, 0.1, 3.8501, [0.0, -6.3, -33.1, -11.8, -14.5, -34.1]),
];
