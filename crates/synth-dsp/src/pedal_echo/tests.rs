use super::*;
use crate::{bench, bucket::Chip};
use std::f64::consts::TAU;

/// Nothing is doubled on the way to this one, so its samples are the pedal's own.
const RATE: f64 = 96_000.0;
fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
fn level(x: &[f32]) -> f64 { (x.iter().map(|x| (x * x) as f64).sum::<f64>() / x.len().max(1) as f64).sqrt() }
fn most(x: &[f32]) -> f32 { x.iter().fold(0.0f32, |m, x| m.max(x.abs())) }
fn sine(sr: f64, hz: f64, loud: f64, seconds: f64) -> Vec<f32> {
    (0..(sr * seconds) as usize).map(|i| (loud * (TAU * (hz * i as f64 / sr).fract()).sin()) as f32).collect()
}
/// The same sound at both sides.
fn through(it: &mut PedalEcho, s: &Settings, x: &[f32]) -> Vec<f32> {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    for (l, r) in l.chunks_mut(512).zip(r.chunks_mut(512)) { it.process(s, l, r) }
    assert!(l == r);
    l
}
const SHORT: f64 = 0.02;
/// Volts into the jack; volts after each stage, as the script's columns. Its chip loses no treble, as the script's doesn't.
fn inside(s: Settings) -> impl FnMut(f64) -> [f64; 7] {
    let mut it = PedalEcho::new(RATE as f32);
    it.chip = Buckets::new(&Chip { lag: [0.0; 2], ..CHIP }, RATE);
    it.settings = s;
    it.begin();
    let (ohms, pots) = it.goal();
    move |volts| { it.step(volts as f32, ohms, pots, 0.1); it.seen.map(|x| x as f64) }
}
/// A tone's top in a piece with a whole number of its waves.
fn part(y: &[f32], hz: f64, sr: f64) -> f64 {
    let s = y.iter().enumerate().fold([0.0; 2], |s, (i, y)| { let (a, b) = (TAU * (hz * i as f64 / sr).fract()).sin_cos(); [s[0] + *y as f64 * a, s[1] + *y as f64 * b] });
    2.0 * s[0].hypot(s[1]) / y.len() as f64
}

/// What `scripts/pedal_echo_circuit.py small` prints, for 50 mV: the first amplifier, the NE570's pin 7, the chip's input, the expander's, and its output.
#[test]
fn it_passes_what_the_circuit_does() {
    let mut good = true;
    for (hz, theirs) in SMALL {
        let ours: [f64; 5] = std::array::from_fn(|i| { let mut play = inside(Settings { intensity: 0.0, echo: 1.0, time: SHORT, on: true }); bench::harmonics::<1>(RATE, hz, 0.05, 1.0, |x| play(x)[i])[0] });
        let off: [f64; 5] = std::array::from_fn(|i| db(ours[i] / theirs[i]));
        println!("{hz} Hz: {ours:.4?} V, off by {off:+.2?} dB");
        good &= off.iter().all(|o| o.abs() < if hz < 4000.0 { 0.15 } else { 0.7 });
    }
    assert!(good);
}
/// And `tones`: the expander's volts, and its second and third harmonic below them in dB.
#[test]
fn it_bends_as_the_circuit_does() {
    let mut good = true;
    for (volts, hz, theirs) in TONES {
        let mut play = inside(Settings { intensity: 0.0, echo: 1.0, time: SHORT, on: true });
        let h = bench::harmonics::<3>(RATE, hz, volts, 1.0, |x| play(x)[4]);
        let ours = [h[0], db(h[1] / h[0]), db(h[2] / h[0])];
        println!("{volts} V at {hz} Hz: {:.5} V, {:.1}, {:.1}; ngspice {theirs:?}, off by {:+.2} dB", ours[0], ours[1], ours[2], db(ours[0] / theirs[0]));
        // its second harmonic is a few dozen microvolts for the softest at 120 Hz, and hangs on how the two cells' lie to each other where it is far down
        good &= db(ours[0] / theirs[0]).abs() < 0.1 && (volts < 0.01 && hz < 200.0 || (1..3).all(|i| theirs[i] < -50.0 || (ours[i] - theirs[i]).abs() < if theirs[i] < -36.0 { 4.0 } else { 1.0 }));
    }
    assert!(good);
}
/// And `dry`: the jack with ECHO down.
#[test]
fn the_dry_sound_is_the_circuits() {
    let mut good = true;
    for (volts, hz, theirs) in DRY {
        let mut play = inside(Settings { intensity: 0.0, echo: 0.0, time: SHORT, on: false });
        let h = bench::harmonics::<3>(RATE, hz, volts, 1.0, |x| play(x)[6]);
        let ours = [h[0], db(h[1] / h[0]), db(h[2] / h[0])];
        println!("{volts} V at {hz} Hz: {:.5} V, {:.1}, {:.1}; ngspice {theirs:?}, off by {:+.2} dB", ours[0], ours[1], ours[2], db(ours[0] / theirs[0]));
        // from 1 V at 2 kHz on the first amplifier cuts the tops off; the corner where that begins is softer here than there
        let (cut, begins) = (volts * hz > 1999.0, (volts, hz) == (1.0, 2000.0));
        good &= db(ours[0] / theirs[0]).abs() < if cut { 0.3 } else { 0.1 } && (begins || (1..3).all(|i| theirs[i] < if cut { -40.0 } else { -60.0 } || (ours[i] - theirs[i]).abs() < 1.0));
    }
    assert!(good);
}
/// And `knobs`: what both wipers give, for 50 mV at 400 Hz. The echo at the jack is what is there beside the dry sound, whose resistor the script takes out.
#[test]
fn its_knobs_load_each_other_as_in_the_circuit() {
    let mut good = true;
    for (intensity, echo, theirs) in KNOBS {
        // the echo alone in the same ratio to the expander's volts, as what goes back would make it louder
        let ours = {
            let mut it = PedalEcho::new(RATE as f32);
            (it.settings, it.share) = (Settings { intensity, echo, time: SHORT, on: true }, 0.0);
            it.chip = Buckets::new(&Chip { lag: [0.0; 2], ..CHIP }, RATE);
            it.begin();
            let (ohms, pots) = it.goal();
            let mut step = |x: f64| { it.step(x as f32, ohms, pots, 0.1); it.seen.map(|x| x as f64) };
            for i in 0..96_000 { step(0.05 * (TAU * (400.0 * i as f64 / RATE).fract()).sin()); }
            // as complex numbers over 80 waves, so that the dry sound can be taken away
            let mut sums = [[0.0f64; 2]; 3];
            for i in 0..19_200 {
                let (a, b) = (TAU * (400.0 * i as f64 / RATE).fract()).sin_cos();
                let y = step(0.05 * a);
                for (s, k) in sums.iter_mut().zip([0, 5, 6]) { s[0] += y[k] * a / 9600.0; s[1] += y[k] * b / 9600.0 }
            }
            sums
        };
        // without the echo, the jack gives this much of the first amplifier
        let none = { let mut play = inside(Settings { intensity: 0.0, echo: 0.0, time: SHORT, on: false }); let mut s = [[0.0f64; 2]; 2];
            for i in 0..115_200 { let (a, b) = (TAU * (400.0 * i as f64 / RATE).fract()).sin_cos(); let y = play(0.05 * a); if i >= 96_000 { for (s, k) in s.iter_mut().zip([0, 6]) { s[0] += y[k] * a / 9600.0; s[1] += y[k] * b / 9600.0 } } } s };
        let echo_only = (ours[2][0] - none[1][0]).hypot(ours[2][1] - none[1][1]);
        let got = [ours[1][0].hypot(ours[1][1]), echo_only];
        println!("INTENSITY {intensity}, ECHO {echo}: {got:.5?} V; ngspice {theirs:?}");
        good &= got.iter().zip(theirs).all(|(o, t)| (o - t).abs() < 0.02 * t + 3e-4);
    }
    assert!(good);
}
/// How loud a piece is, without what is slower than the sound: the cubic through it, as the script takes it away.
fn quick(y: &[f32]) -> f64 {
    let at = |i: usize| 2.0 * (i as f64 + 0.5) / y.len() as f64 - 1.0;
    let shapes: [fn(f64) -> f64; 4] = [|_| 1.0, |x| x, |x| 1.5 * x * x - 0.5, |x| 2.5 * x * x * x - 1.5 * x];
    let of: [f64; 4] = std::array::from_fn(|k| (2 * k + 1) as f64 * y.iter().enumerate().map(|(i, y)| *y as f64 * shapes[k](at(i))).sum::<f64>() / y.len() as f64);
    (y.iter().enumerate().map(|(i, y)| (*y as f64 - (0..4).map(|k| of[k] * shapes[k](at(i))).sum::<f64>()).powi(2)).sum::<f64>() / y.len() as f64).sqrt()
}
/// And `repeats`: 20 ms of 400 Hz, 60 ms between echoes, INTENSITY at four places; volts rms of the first eight at the expander.
#[test]
fn its_repeats_are_the_circuits() {
    let mut good = true;
    for (intensity, theirs) in REPEATS {
        let mut play = inside(Settings { intensity, time: 0.06, ..Settings::default() });
        let y: Vec<f32> = (0..(0.56 * RATE) as usize).map(|i| { let t = i as f64 / RATE; play(if t < 0.02 { 0.2 * (TAU * 400.0 * t).sin() } else { 0.0 })[4] as f32 }).collect();
        let ours: [f64; 8] = std::array::from_fn(|k| quick(&y[((k + 1) as f64 * 0.06 * RATE) as usize..][..(0.06 * RATE) as usize]));
        let off: [f64; 8] = std::array::from_fn(|k| db(ours[k] / theirs[k]));
        println!("{intensity}: {ours:.4?} V, off by {off:+.1?} dB");
        good &= off.iter().zip(theirs).all(|(o, v)| v < 1e-3 || o.abs() < 1.7);
    }
    assert!(good);
}
/// And `foot`: how many milliseconds after the press the echo of a steady 1 kHz is 1, 6 and 20 dB down, and 20, 6 and 1 dB below what it will be.
#[test]
fn the_foot_switch_is_as_slow_as_the_circuits() {
    let mut good = true;
    for (on, theirs) in [(false, [29.0, 33.5, 36.1]), (true, [30.2, 33.3, 38.4])] {
        let mut it = PedalEcho::new(RATE as f32);
        // nothing goes round
        (it.settings, it.share) = (Settings { intensity: 1.0, echo: 0.0, time: SHORT, on: !on }, 0.0);
        it.begin();
        let (ohms, pots) = it.goal();
        let y: Vec<f32> = (0..(0.9 * RATE) as usize).map(|i| {
            if i == (0.6 * RATE) as usize { (it.settings.on, it.still) = (on, false) }
            it.step((0.05 * (TAU * (1000.0 * i as f64 / RATE).fract()).sin()) as f32, ohms, pots, 0.1);
            it.seen[5]
        }).collect();
        let loud = |ms: f64| part(&y[((0.6 + 1e-3 * (ms - 0.5)) * RATE) as usize..][..96], 1000.0, RATE);
        let full = loud(if on { 250.0 } else { -50.0 });
        let ours = (if on { [20.0, 6.0, 1.0] } else { [1.0, 6.0, 20.0] }).map(|d| (0..2000).map(|i| 0.1 * i as f64).find(|ms| (loud(*ms) >= full * 10f64.powf(-d / 20.0)) == on).unwrap());
        println!("{}: {ours:.1?} ms; ngspice {theirs:?}", if on { "on" } else { "off" });
        good &= ours.iter().zip(theirs).all(|(o, t)| (o - t).abs() < 2.0);
    }
    assert!(good);
}
/// A sound comes back after the time that REPEAT RATE says.
#[test]
fn it_repeats_on_time() {
    let (mut noise, mut good) = (crate::Noise::new(7), true);
    for time in [0.018, 0.05, 0.123, 0.25, 0.298] {
        let s = Settings { time, echo: 1.0, intensity: 0.3, on: true };
        let x: Vec<f32> = (0..72_000).map(|_| 0.1 * noise.next()).collect();
        let y = through(&mut PedalEcho::new(48e3), &s, &x);
        let about = (time * 48e3) as usize;
        // the dry sound is as alike as can be at no delay, and is far from here
        let alike = |by: usize| (24_000..48_000).map(|i| x[i] * y[i + by]).sum::<f32>().abs();
        let late = (about * 9 / 10..about * 11 / 10 + 60).max_by(|a, b| alike(*a).total_cmp(&alike(*b))).unwrap() as f64 / 48e3;
        println!("{time} s: {:.2} ms", 1e3 * late);
        // the filters take some 0.3 ms
        good &= (-0.1e-3..0.6e-3).contains(&(late - time));
    }
    assert!(good);
}
/// The dry sound comes the same way up as it went in, half a decibel softer; neither ECHO down nor the foot switch off changes it, and off nothing else is heard.
#[test]
fn the_dry_sound_is_as_it_came() {
    let mut x = sine(48e3, 300.0, 0.25, 0.25);
    x.resize(24_000, 0.0);
    for s in [Settings { echo: 0.0, intensity: 0.0, ..Settings::default() }, Settings { on: false, echo: 1.0, intensity: 1.0, ..Settings::default() }] {
        let y = through(&mut PedalEcho::new(48e3), &s, &x);
        let along = y[..12_000].iter().zip(&x).map(|(y, x)| y * x).sum::<f32>() / x.iter().map(|x| x * x).sum::<f32>();
        // after the tone only the capacitors give anything
        println!("{s:?}: {along:.3}, then {:.1e}", part(&y[14_400..19_200], 300.0, 48e3));
        assert!((along - 0.95).abs() < 0.03 && part(&y[14_400..19_200], 300.0, 48e3) < 1e-4);
    }
}
/// It has one input: a sound on one side alone goes in half as loud, whichever side that is, and both sides get the same.
#[test]
fn both_sides_go_in() {
    let (x, none, s) = (sine(48e3, 300.0, 0.2, 0.3), vec![0.0; 14_400], Settings { echo: 0.0, ..Settings::default() });
    let [left, right, both] = [(&x, &none), (&none, &x), (&x, &x)].map(|(l, r)| { let (mut l, mut r) = (l.clone(), r.clone()); PedalEcho::new(48e3).process(&s, &mut l, &mut r); assert!(l == r); l });
    println!("{:.4}, {:.4} and {:.4}", level(&left), level(&right), level(&both));
    assert!(left == right && (level(&left) / level(&both) - 0.5).abs() < 1e-3);
}
/// What goes round for a hundred rounds after three rounds full of a tone: how loud the 50th and the 100th are, and the highest top.
fn rounds(time: f64, intensity: f32, hz: f64, volts: f64, chip: &Chip) -> (f64, f64, f32) {
    let round = (time * 48e3) as usize;
    let mut x = sine(48e3, hz, volts, 3.0 * time);
    x.resize(103 * round, 0.0);
    let new = PedalEcho::new(48e3);
    let y = through(&mut PedalEcho { chip: Buckets::new(chip, new.rate), ..new }, &Settings { intensity, time, echo: 1.0, on: true }, &x);
    let at = |k: usize| level(&y[(k + 2) * round..(k + 3) * round]);
    (at(50), at(100), most(&y))
}
/// Between which two turns of INTENSITY the echo begins to go on by itself, judged from the 50th round to the 100th, as after ten a dying one may still grow.
fn edge(time: f64, hz: f64, volts: f64, chip: &Chip) -> [f32; 2] {
    let [mut dies, mut lives] = [0.1f32, 1.0];
    for _ in 0..6 {
        let turn = 0.5 * (dies + lives);
        let (half, end, _) = rounds(time, turn, hz, volts, chip);
        if end > 0.95 * half && end > 1e-4 { lives = turn } else { dies = turn }
    }
    [dies, lives]
}
/// From where on it goes on by itself, and how loud it gets all the way up. By soft and loud tones of the pitches that go first; 400 Hz and 2 kHz took more.
fn runs_away_at(time: f64) {
    let lowest = [(1000.0, 0.1), (1400.0, 0.1), (1700.0, 0.1), (1400.0, 0.7), (1700.0, 0.7)].map(|(hz, volts)| {
        let [dies, lives] = edge(time, hz, volts, &CHIP);
        let (_, loud, top) = rounds(time, 1.0, hz, volts, &CHIP);
        println!("{time} s, {volts} V at {hz} Hz: from {dies:.3} to {lives:.3} of the turn, {:.3} to {:.3} sent; all the way up it settles at {:.1} dBFS rms and {:.1} at its tops", sent(dies), sent(lives), db(loud), db(top as f64));
        assert!(loud > 0.1 && top < 4.0);
        dies
    }).into_iter().fold(1.0, f32::min);
    println!("{time} s: from {lowest:.3}, {:.3} sent; the host is told {:.3}", sent(lowest), onset(time));
    assert!((0.97..1.3).contains(&(sent(lowest) / onset(time))));
}
/// A bought chip may be 4 dB louder or softer than the sheet's typical one, and the sheet's two curves of the treble at a slow clock disagree by more than a decibel at 1 kHz.
#[test]
#[ignore = "prints what another chip makes of INTENSITY"]
fn what_another_chip_does() {
    for (name, chip) in [("ours", CHIP), ("4 dB softer", Chip { gain: CHIP.gain * 0.631, ..CHIP }), ("4 dB louder", Chip { gain: CHIP.gain * 1.585, ..CHIP }), ("no treble lost", Chip { lag: [0.0; 2], ..CHIP })] {
        for time in [0.05, 0.12, 0.298] {
            let [dies, lives] = [1000.0, 1400.0, 1700.0].map(|hz| edge(time, hz, 0.3, &chip)).into_iter().fold([1.0; 2], |a: [f32; 2], b| if b[0] < a[0] { b } else { a });
            println!("{name}, {time} s: from {dies:.3} to {lives:.3} of the turn");
        }
    }
}
#[test]
fn it_runs_away_where_it_says_at_18_ms() { runs_away_at(0.018) }
#[test]
fn it_runs_away_where_it_says_at_35_ms() { runs_away_at(0.035) }
#[test]
fn it_runs_away_where_it_says_at_60_ms() { runs_away_at(0.06) }
#[test]
fn it_runs_away_where_it_says_at_120_ms() { runs_away_at(0.12) }
#[test]
fn it_runs_away_where_it_says_at_200_ms() { runs_away_at(0.2) }
#[test]
fn it_runs_away_where_it_says_at_298_ms() { runs_away_at(0.298) }
/// INTENSITY as it comes lets every echo die, wherever REPEAT RATE is, and the host is told when.
#[test]
fn as_it_comes_it_always_dies() {
    for time in [0.018, 0.025, 0.035, 0.05, 0.06, 0.09, 0.12, 0.2, 0.298] {
        for (hz, volts) in [(1000.0, 0.7), (1400.0, 0.1), (1700.0, 0.7)] {
            let (half, end, _) = rounds(time, Settings::default().intensity, hz, volts, &CHIP);
            println!("{time} s, {volts} V at {hz} Hz: {:.0} and {:.0} dBFS after 50 and 100 rounds", db(half), db(end));
            assert!(end < 1e-5);
        }
        assert!(PedalEcho { settings: Settings { time, ..Settings::default() }, ..PedalEcho::new(48e3) }.tail_s().is_some_and(|t| t < 10.0));
    }
}
/// INTENSITY all the way up, in silence: nothing comes, new, after a clear, once it rests, or when the knob is turned up meanwhile. Soft noise makes it run away by itself; louder
/// noise at a long delay holds the compander's gain down, and then it takes a note.
#[test]
fn silence_stays_silent_and_a_sound_starts_it() {
    let up = |time| Settings { time, intensity: 1.0, echo: 1.0, on: true };
    let silence = vec![0.0; 15 * 48_000];
    for time in [0.018, 0.05, 0.12, 0.298] {
        let mut it = PedalEcho::new(48e3);
        let new = most(&through(&mut it, &up(time), &silence));
        through(&mut it, &up(time), &sine(48e3, 1000.0, 0.3, 0.3));
        it.clear();
        let cleared = most(&through(&mut it, &up(time), &silence));
        through(&mut it, &Settings { intensity: 0.0, ..up(time) }, &sine(48e3, 1000.0, 0.3, 0.3));
        through(&mut it, &Settings { intensity: 0.0, ..up(time) }, &silence);
        assert!(it.resting);
        let rested = most(&through(&mut it, &up(time), &silence));
        assert_eq!([new, cleared, rested], [0.0; 3], "{time} s");
    }
    let mut good = true;
    for (noise, time, starts) in [(1e-4, 0.018, true), (1e-4, 0.05, true), (1e-4, 0.12, true), (1e-4, 0.25, true), (1e-2, 0.25, false)] {
        let mut from = crate::Noise::new(5);
        let x: Vec<f32> = (0..20 * 48_000).map(|_| noise * from.next()).collect();
        let y = through(&mut PedalEcho::new(48e3), &up(time), &x);
        let by = y.iter().position(|y| y.abs() > 0.1).map(|i| i as f64 / 48e3);
        println!("noise of {noise} at {time} s: past -20 dBFS after {by:.1?} s, {:.1} dBFS in the end", db(level(&y[19 * 48_000..])));
        good &= by.is_some() == starts;
    }
    assert!(good);
}
/// Its volts at rest are the circuit's own: whatever wakes it starts nothing but itself.
#[test]
fn it_rests_where_it_comes_to_rest() {
    let mut it = PedalEcho::new(48e3);
    it.resting = false;
    it.begin();
    let ohms = it.ohms;
    let top = (0..480_000).fold(0.0f32, |m, _| m.max(it.step(0.0, ohms, [0.5, 1.0], 1.0).abs()));
    println!("{top:.1e}, the compressor at {:.2e} V", it.rests[2]);
    assert!(top < 1e-7 && (it.rests[2] + 31.3e-6).abs() < 1e-6);
}
/// INTENSITY and ECHO all the way up: how high it gets, in dB over full scale, for the figures in `notes/echo-bo81.md`. The manual's are up to 1 dB higher, from low notes that are held longer. Of ten delays, six pitches from 60 Hz to 1 kHz and notes of 50 and 300 ms,
/// square and sine, these were the loudest.
#[test]
fn it_gets_as_loud_as_the_manual_says() {
    let square = |hz: f64, volts: f32, seconds: f64| -> Vec<f32> { sine(48e3, hz, 1.0, seconds).iter().map(|x| volts * x.signum()).chain(std::iter::repeat_n(0.0, 43_200)).collect() };
    let up = |time| Settings { time, intensity: 1.0, echo: 1.0, on: true };
    let mut good = true;
    for (volts, hz, time, seconds, says) in [(0.25, 110.0, 0.018, 0.3, 5.3), (0.5, 200.0, 0.05, 0.3, 6.8), (1.0, 60.0, 0.05, 0.3, 9.4), (4.0, 60.0, 0.05, 0.3, 11.1), (30.0, 60.0, 0.05, 0.3, 11.1)] {
        let top = db(most(&through(&mut PedalEcho::new(48e3), &up(time), &square(hz, volts, seconds))) as f64);
        println!("a square of {hz} Hz at {volts} times full scale, {time} s: {top:+.1} dBFS, for {says:+.1}");
        good &= (top - says).abs() < 0.3;
    }
    // while it runs away by itself, REPEAT RATE goes to and fro
    let mut it = PedalEcho::new(48e3);
    through(&mut it, &up(0.018), &square(200.0, 0.5, 0.05));
    let top = db((0..8).map(|i| most(&through(&mut it, &up([0.298, 0.018][i % 2]), &vec![0.0; 24_000]))).fold(0.0, f32::max) as f64);
    println!("REPEAT RATE to and fro: {top:+.1} dBFS, for +6.4");
    assert!(good && (top - 6.4).abs() < 0.3);
}
/// The same at every rate: it stays within bounds, however long it goes on, and as loud as at 48 kHz.
#[test]
fn it_stays_bounded_at_every_rate() {
    let mut louds = vec![];
    for sr in [8e3, 11.025e3, 22.05e3, 44.1e3, 48e3, 96e3, 192e3, 384e3] {
        let mut it = PedalEcho::new(sr as f32);
        let s = Settings { intensity: 1.0, echo: 1.0, time: 0.05, on: true };
        through(&mut it, &s, &sine(sr, 1000.0, 0.3, 0.2));
        let y = through(&mut it, &s, &vec![0.0; (3.0 * sr) as usize]);
        let (loud, top) = (level(&y[y.len() / 2..]), most(&y));
        println!("{sr} Hz: {:.1} dBFS rms, {:.1} at its tops", db(loud), db(top as f64));
        assert!(y.iter().all(|y| y.is_finite()) && top < 4.0 && loud > 0.1);
        louds.push(db(loud));
    }
    assert!(louds.iter().all(|l| (l - louds[4]).abs() < 2.0));
}
/// The host is told when nothing more comes, and then the pedal rests.
#[test]
fn it_ends_when_it_says() {
    for (intensity, time, on) in [(0.0, 0.25, true), (0.1, 0.298, true), (0.3, 0.1, true), (0.3, 0.298, true), (0.4, 0.05, true), (0.5, 0.018, true), (1.0, 0.298, false)] {
        let s = Settings { intensity, time, echo: 1.0, on };
        let mut it = PedalEcho::new(48e3);
        through(&mut it, &s, &sine(48e3, 1700.0, 0.3, 1.5));
        let Some(tail) = it.tail_s() else { println!("{intensity}: may go on"); continue };
        let y = through(&mut it, &s, &vec![0.0; ((tail + 1.0) * 48e3) as usize]);
        let loud = most(&y[..2400]);
        // when it is 60 dB down, as a share of the tail
        let gone = y.iter().rposition(|y| y.abs() > 1e-3 * loud).unwrap_or(0) as f32 / 48e3 / tail;
        let left = most(&y[(tail * 48e3) as usize..]) / loud;
        println!("{intensity} at {time} s, on {on}: a tail of {tail:.1} s, 60 dB down after {gone:.2} of it; {:.0} dB left", db(left as f64));
        // and it isn't said too early: of what is off, the tail is the foot switch's time
        assert!(left < 3e-4 && if on { gone > 0.2 } else { tail > 0.3 });
    }
    assert!(PedalEcho { settings: Settings { intensity: 1.0, ..Settings::default() }, ..PedalEcho::new(48e3) }.tail_s().is_none());
}
/// The sound itself goes on its way at once, soft ones too, and an echo comes back out of complete silence: it doesn't rest before the last one can have come.
#[test]
fn it_waits_for_a_soft_late_echo() {
    for volts in [1e-4, 0.1] {
        let mut x = sine(48e3, 1000.0, volts, 0.02);
        x.resize(48_000, 0.0);
        let y = through(&mut PedalEcho::new(48e3), &Settings { time: 0.298, intensity: 0.0, echo: 1.0, on: true }, &x);
        let [dry, between, echo] = [0..960, 4800..13_000, 14_304..15_264].map(|r| most(&y[r]) as f64 / volts);
        println!("{volts} V: {dry:.2} at once, {between:.1e} between, {echo:.2} of it 298 ms later");
        assert!((0.85..1.1).contains(&dry) && between < 0.05 && echo > 0.3);
    }
}
/// REPEAT RATE turned under a sound: what comes back then is late by the new time.
#[test]
fn a_turn_while_it_sounds_changes_the_time() {
    for (from, to) in [(0.25, 0.06), (0.06, 0.25)] {
        let s = |time| Settings { time, intensity: 0.0, echo: 1.0, on: true };
        let mut it = PedalEcho::new(48e3);
        through(&mut it, &s(from), &sine(48e3, 300.0, 0.1, 1.0));
        through(&mut it, &s(to), &vec![1e-5; 33_600]);
        let mut x = sine(48e3, 1000.0, 0.3, 0.02);
        x.resize(24_000, 1e-5);
        let y = through(&mut it, &s(to), &x);
        let late = y[1440..].iter().position(|y| y.abs() > 0.05).map(|i| (i + 1440) as f64 / 48e3);
        println!("{from} s turned to {to}: back after {late:.3?} s");
        assert!(late.is_some_and(|l| (l - to).abs() < 0.006));
    }
}
/// The chip on 9 V as its sheet draws it: 3 dB down at 11.2 kHz with a clock of 40, and about 2.5 % of distortion where 1 V rms goes in.
#[test]
fn the_chip_on_a_battery_is_its_sheets() {
    let play = |hz: f64, volts: f64, clock: f64| -> Vec<f32> {
        let mut b = Buckets::<1>::new(&CHIP, 192e3);
        sine(192e3, hz, volts, 0.5).iter().map(|x| { let [y] = b.out(clock); b.put([*x]); y }).collect::<Vec<_>>()[57_600..].to_vec()
    };
    let down = db(part(&play(11_200.0, 0.1, 40e3), 11_200.0, 192e3) / part(&play(200.0, 0.1, 40e3), 200.0, 192e3));
    let y = play(1000.0, std::f64::consts::SQRT_2, 40e3);
    let bent = 100.0 * (2..6).map(|k| part(&y, 1000.0 * k as f64, 192e3).powi(2)).sum::<f64>().sqrt() / part(&y, 1000.0, 192e3);
    println!("{down:.2} dB at 11.2 kHz, {bent:.1} % at 1 V rms");
    assert!((down + 3.0).abs() < 0.3 && (1.5..5.0).contains(&bent));
}
/// After a clear it is as a new one to the bit, whatever was played; after a long silence too; and the blocks' size doesn't matter.
#[test]
fn it_starts_again_as_a_new_one() {
    let (x, s) = (sine(48e3, 440.0, 0.4, 0.6), Settings::default());
    let new = through(&mut PedalEcho::new(48e3), &s, &x);
    let mut it = PedalEcho::new(48e3);
    through(&mut it, &Settings { intensity: 1.0, echo: 1.0, time: 0.03, on: true }, &x);
    it.clear();
    assert!(through(&mut it, &s, &x) == new);
    through(&mut it, &Settings { intensity: 0.2, echo: 1.0, time: 0.05, on: true }, &x);
    through(&mut it, &Settings { intensity: 0.2, echo: 1.0, time: 0.05, on: true }, &vec![0.0; 10 * 48_000]);
    assert!(it.resting);
    assert!(through(&mut it, &s, &x) == new);

    let (mut l, mut r) = (x.clone(), x.clone());
    let mut it = PedalEcho::new(48e3);
    for (l, r) in l.chunks_mut(37).zip(r.chunks_mut(37)) { it.process(&s, l, r) }
    assert!(l == new);
}
/// It rests and wakes at the same sample however long the host's blocks are: bursts of noise with pauses between them, in which it goes to rest and its knobs and its switch are moved.
#[test]
fn pauses_sound_the_same_in_any_blocks() {
    for sr in [48e3, 96e3, 192e3] {
        let mut noise = crate::Noise::new(3);
        // the pauses end beside every block's border
        let x: Vec<f32> = [0.0107, 1.3141, 1.4718].iter().flat_map(|s| { let n = (sr * s) as usize; (0..n + (0.1 * sr) as usize).map(|i| if i < n { 0.0 } else { 0.3 * noise.next() }).collect::<Vec<_>>() }).collect();
        let sets = [Settings { time: 0.05, intensity: 0.1, ..Settings::default() }, Settings { time: 0.02, intensity: 0.0, echo: 1.0, on: false }, Settings { time: 0.08, intensity: 0.1, echo: 0.3, on: true }];
        // the second and the third come 11 ms before the burst
        let n = |s: f64| (sr * s) as usize;
        let second = n(0.0107) + n(0.1) + n(1.3141) - n(0.0113);
        let moved = [second, second + n(0.0113) + n(0.1) + n(1.4718) - n(0.0113)];
        let play = |size: usize| {
            let (mut it, mut l, mut r, mut rests, mut at) = (PedalEcho::new(sr as f32), x.clone(), x.clone(), 0, 0);
            while at < x.len() {
                let k = moved.iter().filter(|m| **m <= at).count();
                let end = (at + size).min(x.len()).min(*moved.get(k).unwrap_or(&usize::MAX));
                let was = it.resting;
                it.process(&sets[k], &mut l[at..end], &mut r[at..end]);
                rests += (it.resting && !was) as usize;
                at = end;
            }
            ([l, r], rests)
        };
        let (one, rests) = play(1);
        assert_eq!(rests, 2);
        for size in [37, 64, 512, 4096] {
            let far = play(size).0.iter().flatten().zip(one.iter().flatten()).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
            println!("{sr} Hz, blocks of {size}: {far:.1e}");
            assert!(far == 0.0);
        }
    }
}
#[test]
fn a_microvolt_is_not_heard() {
    for intensity in [0.0, 0.4] {
        let play = |nudge: f32| {
            let x: Vec<f32> = sine(48e3, 110.0, 0.3, 2.0).iter().enumerate().map(|(i, x)| x + if i % 2 == 0 { nudge } else { 0.0 }).collect();
            through(&mut PedalEcho::new(48e3), &Settings { intensity, time: 0.1, ..Settings::default() }, &x)
        };
        let far = play(0.0).iter().zip(play(1e-6)).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("{intensity}: {far:.1e}");
        assert!(far < 3e-5);
    }
}
/// Noise far too loud, alike at both sides or not, every knob jumping, the loudest samples that are let in, at every rate: it stays within bounds, and `clear` puts it to rest.
#[test]
fn nothing_throws_it_off() {
    for (sr, loud) in [(8_000.0, 30.0), (22_050.0, 30.0), (48_000.0, 30.0), (48_000.0, 1e3), (192_000.0, 30.0), (384_000.0, 30.0)] {
        let mut it = PedalEcho::new(sr);
        let mut noise = crate::Noise::new(3);
        let mut top = 0.0f32;
        for i in 0..1500 {
            let mut x: Vec<f32> = (0..64).map(|_| loud * noise.next()).collect();
            let mut y: Vec<f32> = if i % 200 < 100 { x.clone() } else { (0..64).map(|_| loud * noise.next()).collect() };
            if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
            let mut any = || 0.5 + 0.5 * noise.next();
            let s = Settings { echo: any(), intensity: any(), time: 0.35 * any() as f64, on: any() > 0.2 };
            it.process(&s, &mut x, &mut y);
            assert!(x.iter().chain(&y).all(|x| x.is_finite()));
            top = top.max(most(&x)).max(most(&y));
        }
        println!("{sr} Hz, {loud:.0e}: at most {top:.1} times full scale; samples missed {:?}", it.missed());
        assert_eq!(it.missed(), [0; 4]);
        // the amplifiers stop at 3.5 times full scale, and the filters on the way down add a little: 12 dB over full scale, as the manual says
        assert!(top < 4.2);
        it.clear();
        assert!(most(&through(&mut it, &Settings::default(), &vec![0.0; 48_000])) < 2e-5);
    }
}
/// Knobs and the switch are silent by themselves, and under a tone they bend its wave not much more sharply than it is bent anyway.
#[test]
fn the_knobs_do_not_click() {
    let sharp = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
    type Turn = fn(usize, &mut Settings);
    let turns: [(&str, Turn); 5] = [
        ("ECHO", |i, s| s.echo = [0.5, 1.0, 0.0][i % 3]), ("INTENSITY", |i, s| s.intensity = [0.4, 0.55, 0.0][i % 3]), ("REPEAT RATE", |i, s| s.time = [0.1, 0.13, 0.08][i % 3]),
        ("foot switch", |i, s| s.on = i % 2 == 0), ("nothing", |_, _| ()),
    ];
    let mut good = true;
    for (hz, least) in [(110.0, 9.0), (440.0, 3.5), (2000.0, 3.0)] {
        for (name, turn) in turns {
            let play = |x: &[f32], turned: bool| {
                let (mut it, mut out) = (PedalEcho::new(48e3), vec![]);
                for (i, x) in x.chunks(4800).enumerate() {
                    let mut s = Settings { time: 0.1, intensity: 0.4, ..Settings::default() };
                    if turned { turn(i, &mut s) }
                    out.extend(through(&mut it, &s, x));
                }
                out
            };
            let silent = most(&play(&[0.0; 48_000], true));
            let tone = sine(48e3, hz, 0.1, 2.0);
            // a knob that makes it louder bends it more: that is the yardstick
            let (still, moved) = (play(&tone, false), play(&tone, true));
            let louder = (most(&moved[9600..]) / most(&still[9600..])).max(1.0);
            let times = sharp(&moved[9600..]) / sharp(&still[9600..]) / louder;
            println!("{hz} Hz, {name}: {times:.1} times, {louder:.1} times louder; silence {silent:.1e}");
            good &= silent < 2e-5 && times < least;
        }
    }
    assert!(good);
}
/// Overtones above half the rate come back somewhere else: a loud, high tone, dry and with the echo; the loudest of them that can be heard and is no harmonic.
#[test]
fn bending_folds_little_back() {
    let mut good = true;
    for (hz, volts) in [(2010.0, 0.25), (3010.0, 1.0), (5010.0, 1.0), (5010.0, 3.0)] {
        let mut tone = 0.0;
        for (name, echo) in [("dry", 0.0), ("echo", 1.0)] {
            let s = Settings { echo, intensity: 0.0, time: 0.04, on: true };
            let y: Vec<f64> = through(&mut PedalEcho::new(48e3), &s, &sine(48e3, hz, volts, 1.5))[24_000..].iter().map(|y| *y as f64).collect();
            let at = |f: f64| { let s = y.iter().enumerate().fold([0.0; 2], |s, (i, y)| { let (a, b) = (TAU * (f * i as f64 / 48e3).fract()).sin_cos(); [s[0] + y * a, s[1] + y * b] }); 2.0 * s[0].hypot(s[1]) / 48e3 };
            // every tenth hertz: all harmonics and their mirrors lie on it
            if echo == 0.0 { tone = at(hz) }
            let worst = (10..2000).map(|k| 10.0 * k as f64).filter(|f| (f / hz).fract() > 1e-6).map(|f| (f, at(f))).fold((0.0, 0.0), |m, x| if x.1 > m.1 { x } else { m });
            println!("{hz} Hz, {volts} V, {name}: the loudest is {:.0} Hz, {:.1} dB below the tone", worst.0, -db(worst.1 / tone));
            good &= worst.1 / tone < if volts > 0.5 { 0.01 } else { 0.002 };
        }
    }
    assert!(good);
}
/// At the usual rates the dry sound and the first echo of a tone are as loud as at 48 kHz. Each by itself: where both are heard, a few microseconds more or less decide what they add up to.
#[test]
fn other_rates_agree() {
    for hz in [110.0, 1000.0, 2500.0] {
        let play = |sr: f64| {
            let mut x = sine(sr, hz, 0.1, 0.25);
            x.resize(sr as usize, 0.0);
            let y = through(&mut PedalEcho::new(sr as f32), &Settings { time: 0.28, echo: 1.0, intensity: 0.0, on: true }, &x);
            [0.1, 0.38].map(|from| db(part(&y[(from * sr) as usize..][..(0.1 * sr) as usize], hz, sr)))
        };
        let at_48 = play(48e3);
        for sr in [8e3, 44.1e3, 88.2e3, 96e3, 192e3, 384e3] {
            let [dry, echo] = std::array::from_fn(|i| play(sr)[i] - at_48[i]);
            println!("{hz} Hz at {sr}: {dry:+.2} and {echo:+.2} dB from 48 kHz");
            assert!(dry.abs() < 0.2 && echo.abs() < 0.5);
        }
    }
}
/// A pedal is a copy of one that came to rest before: it plays as one that did so by itself.
#[test]
fn a_copy_is_as_good_as_a_new_one() {
    let x = sine(48e3, 440.0, 0.3, 0.1);
    for fine in [1, 2] {
        bench::copies_are_fresh(&[96e3, 176.4e3], |r| Circuits::new(r as f64, fine), |r| Circuits::at(r as f64, fine), |c| x.iter().flat_map(|x| {
            let x = *x as f64;
            c.input.input(0, 0, x);
            c.before.input(0, 0, AMPLIFIER + x);
            for i in 0..2 { c.after.input(i, 0, LATE + x) }
            c.output.input(0, 0, AMPLIFIER + x);
            [&mut c.input, &mut c.before, &mut c.after, &mut c.output].map(|s| { s.process(); s.output(0)[0] as f32 })
        }).collect());
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    let chord: Vec<f32> = (0..96_000).map(|i| [110.0, 164.8, 220.0, 277.2].iter().map(|hz| (hz * i as f32 / 48e3).fract() * 0.5 - 0.25).sum::<f32>()).collect();
    for sr in [48e3, 96e3, 192e3] {
        for (name, x, loud, time) in [("silence", &noise, 0.0, 0.25), ("chord", &chord, 0.4, 0.25), ("chord, shortest", &chord, 0.4, 0.018), ("noise", &noise, 1.0, 0.25), ("far too loud", &noise, 30.0, 0.25)] {
            let (mut it, s) = (PedalEcho::new(sr), Settings { time, ..Settings::default() });
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let (mut l, mut r) = ([0.0; 256], [0.0; 256]); for (i, x) in x.iter().enumerate() { (l[i], r[i]) = (loud * x, loud * x) } let t = std::time::Instant::now(); it.process(&s, &mut l, &mut r); std::hint::black_box(l); t.elapsed().as_secs_f64() * sr as f64 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{sr} Hz, {name}: {:.1} % of a core at a quarter of the blocks, {:.1} at half", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2]);
        }
    }
}
include!("numbers.rs");

