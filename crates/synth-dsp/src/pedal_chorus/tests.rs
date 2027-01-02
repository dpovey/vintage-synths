use super::*;
use crate::{bench, bucket::Chip};
use std::f64::consts::TAU;

/// Nothing is doubled on the way to this one but what comes before the chip, so its samples are the pedal's own.
const RATE: f64 = 96_000.0;
fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
fn most(x: &[f32]) -> f32 { x.iter().fold(0.0f32, |m, x| m.max(x.abs())) }
fn sine(sr: f64, hz: f64, loud: f64, seconds: f64) -> Vec<f32> {
    (0..(sr * seconds) as usize).map(|i| (loud * (TAU * (hz * i as f64 / sr).fract()).sin()) as f32).collect()
}
/// The same sound at both sides.
fn through(it: &mut PedalChorus, s: &Settings, x: &[f32]) -> Vec<f32> {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    for (l, r) in l.chunks_mut(512).zip(r.chunks_mut(512)) { it.process(s, l, r) }
    assert!(l == r);
    l
}
/// A tone's top in a piece with a whole number of its waves.
fn part(y: &[f32], hz: f64, sr: f64) -> f64 {
    let s = y.iter().enumerate().fold([0.0; 2], |s, (i, y)| { let (a, b) = (TAU * (hz * i as f64 / sr).fract()).sin_cos(); [s[0] + *y as f64 * a, s[1] + *y as f64 * b] });
    2.0 * s[0].hypot(s[1]) / y.len() as f64
}
/// Volts into the jack; volts after each stage, as the script's columns. The clock stands still, as DEPTH's wiper at 4.5 V has it, and the chip loses no treble, as the script's doesn't.
fn inside(sr: f64, on: bool) -> impl FnMut(f64) -> [f64; 4] {
    let mut it = PedalChorus::new(sr as f32);
    it.chip = Buckets::new(&Chip { spill: [0.0; 2], ..CHIP }, it.rate);
    it.settings = Settings { on, ..Settings::default() };
    it.begin();
    it.at = 1;
    move |volts| {
        // it never looks at the triangle
        it.at = 1;
        it.step(volts as f32, [0.0; 2]);
        it.seen.map(|x| x as f64)
    }
}
/// The chorus alone at the jack: what is there with it, less what is there without.
fn alone(sr: f64, hz: f64, volts: f64) -> [f64; 3] {
    let (mut on, mut off) = (inside(sr, true), inside(sr, false));
    bench::harmonics::<3>(sr, hz, volts, 1.0, |x| on(x)[3] - off(x)[3])
}

/// What `scripts/pedal_chorus_circuit.py small` prints, for 50 mV.
#[test]
fn it_passes_what_the_circuit_does() {
    let mut good = true;
    for (hz, theirs) in SMALL {
        let mut ours: [f64; 4] = std::array::from_fn(|i| if i == 3 { 0.0 } else { let mut play = inside(RATE, true); bench::harmonics::<1>(RATE, hz, 0.05, 1.0, |x| play(x)[i])[0] });
        ours[3] = alone(RATE, hz, 0.05)[0];
        let off: [f64; 4] = std::array::from_fn(|i| db(ours[i] / theirs[i]));
        println!("{hz} Hz: {ours:.4?} V, off by {off:+.2?} dB");
        good &= off.iter().all(|o| o.abs() < if hz < 5000.0 { 0.15 } else { 0.7 });
    }
    assert!(good);
}
/// And `both`: where the chorus and the dry sound add and where they cancel, so they come as late to each other as in the circuit. At two rates, as one doubles what comes before the chip.
#[test]
fn it_adds_up_as_in_the_circuit() {
    let mut good = true;
    for (hz, theirs) in BOTH {
        let ours = [96e3, 192e3].map(|sr| { let mut play = inside(sr, true); bench::harmonics::<1>(sr, hz, 0.05, 1.0, |x| play(x)[3])[0] });
        println!("{hz} Hz: {ours:.5?} V, ngspice {theirs}; off by {:+.5?}", ours.map(|o| o - theirs));
        good &= ours.iter().all(|o| (o - theirs).abs() < 0.0025);
    }
    assert!(good);
}
/// And `tones`.
#[test]
fn it_bends_as_the_circuit_does() {
    let mut good = true;
    for (volts, hz, theirs) in TONES {
        let h = alone(RATE, hz, volts);
        let ours = [h[0], db(h[1] / h[0]), db(h[2] / h[0])];
        println!("{volts} V at {hz} Hz: {:.5} V, {:.1}, {:.1}; ngspice {theirs:?}, off by {:+.2} dB", ours[0], ours[1], ours[2], db(ours[0] / theirs[0]));
        good &= db(ours[0] / theirs[0]).abs() < 0.15 && (1..3).all(|i| theirs[i] < -55.0 || (ours[i] - theirs[i]).abs() < 1.5);
    }
    assert!(good);
}
/// And `dry`: the jack with the foot switch off.
#[test]
fn the_dry_sound_is_the_circuits() {
    let mut good = true;
    for (volts, hz, theirs) in DRY {
        let mut play = inside(RATE, false);
        let h = bench::harmonics::<3>(RATE, hz, volts, 1.0, |x| play(x)[3]);
        let ours = [h[0], db(h[1] / h[0]), db(h[2] / h[0])];
        println!("{volts} V at {hz} Hz: {:.5} V, {:.1}, {:.1}; ngspice {theirs:?}, off by {:+.2} dB", ours[0], ours[1], ours[2], db(ours[0] / theirs[0]));
        // from 1 V at 2 kHz on the first amplifier cuts the tops off; the corner where that begins is softer here than there
        let (cut, begins) = (volts * hz > 1999.0, (volts, hz) == (1.0, 2000.0));
        good &= db(ours[0] / theirs[0]).abs() < if cut { 0.3 } else { 0.1 } && (begins || (1..3).all(|i| theirs[i] < if cut { -40.0 } else { -60.0 } || (ours[i] - theirs[i]).abs() < 1.0));
    }
    assert!(good);
}
/// And `sweep`: the triangle's hertz and its ends, and those of DEPTH's wiper.
#[test]
fn the_triangle_is_the_circuits() {
    let mut good = true;
    for (rate, depth, theirs) in SWEEP {
        let (mut t, seconds) = (Triangle::new(), KNOT as f64 / RATE);
        let hz = hertz(rate);
        for _ in 0..(6.0 / seconds) as usize { t.step(rate, depth, seconds) }
        let (mut ends, mut ups, mut was) = ([f64::MAX, f64::MIN], vec![], t.volts);
        for i in 0..(6.0 / hz / seconds) as usize {
            t.step(rate, depth, seconds);
            ends = [ends[0].min(t.volts), ends[1].max(t.volts)];
            if was < 4.5 && t.volts >= 4.5 { ups.push((i as f64 + (4.5 - was) / (t.volts - was)) * seconds) }
            was = t.volts;
        }
        let ran = (ups.len() - 1) as f64 / (ups[ups.len() - 1] - ups[0]);
        println!("{rate}, {depth}: {ran:.4} Hz, {ends:.3?} V; ngspice {theirs:?}; the knob says {hz:.3}");
        // R35 and C21 round its tips, more so the steeper it is
        let tip = depth * 4.9 * hz * 2.0 * 2.5e-3 * std::f64::consts::LN_2;
        good &= (ran / theirs[0] - 1.0).abs() < 0.01 && (hz / theirs[0] - 1.0).abs() < 0.025 && (ends[0] - tip - theirs[3]).abs() < 0.025 && (ends[1] + tip - theirs[4]).abs() < 0.025;
    }
    assert!(good);
}
/// And `clock`: how late the chorus comes with DEPTH's wiper at each of its volts. By how much later a tone comes out than with it at 4.5 V, where `both` holds the delay.
#[test]
fn it_comes_as_late_as_the_clock_says() {
    const HZ: f64 = 300.0;
    let turned = |volts: f64| {
        let mut it = PedalChorus::new(RATE as f32);
        it.begin();
        it.period = [period(volts), 0.0];
        let y: Vec<f64> = (0..28_800).map(|i| { it.at = 1; it.step((0.05 * (TAU * (HZ * i as f64 / RATE).fract()).sin()) as f32, [0.0; 2]); it.seen[2] as f64 }).skip(19_200).collect();
        let s = y.iter().enumerate().fold([0.0; 2], |s, (i, y)| { let (a, b) = (TAU * (HZ * i as f64 / RATE).fract()).sin_cos(); [s[0] + y * a, s[1] + y * b] });
        -s[1].atan2(s[0]) / TAU
    };
    let (middle, mut good) = (turned(4.5), true);
    for (volts, micros) in CLOCK {
        let later = turned(volts) - middle;
        let ours = 512.0 * 1e3 * period(4.5) + 1e3 * (later - later.round()) / HZ;
        println!("{volts} V: {ours:.3} ms; 512 of ngspice's periods are {:.3}", 0.512 * micros);
        good &= (ours - 0.512 * micros).abs() < 0.005;
    }
    assert!(good);
}
/// The clock against a real pedal's, measured at its delay chip: about 110 kHz with DEPTH down, and 100 to 128 with it at noon.
#[test]
fn the_clock_goes_as_far_as_a_measured_one() {
    let swings = |rate: f64, depth: f64| {
        let (mut t, seconds) = (Triangle::new(), KNOT as f64 / RATE);
        let khz: Vec<f64> = (0..(12.0 / seconds) as usize).map(|_| { t.step(rate, depth, seconds); 1e-3 / period(t.volts) }).skip((6.0 / seconds) as usize).collect();
        [khz.iter().copied().fold(f64::MAX, f64::min), khz.iter().copied().fold(0.0, f64::max)]
    };
    let [down, noon, up] = [0.0, 0.5, 1.0].map(|d| swings(0.5, d));
    println!("DEPTH down {down:.1?} kHz, at noon {noon:.1?}, up {up:.1?}; down with the slowest RATE {:.1?}", swings(0.0, 0.0));
    assert!(down.iter().all(|k| (k - 110.0).abs() < 2.0) && (noon[0] - 100.0).abs() < 2.0 && (118.0..130.0).contains(&noon[1]));
    assert!((86.0..96.0).contains(&up[0]) && (136.0..150.0).contains(&up[1]));
}
/// And `foot`: how many milliseconds after the press the chorus of a steady 1 kHz is 1, 6 and 20 dB down, and 20, 6 and 1 dB below what it will be.
#[test]
fn the_foot_switch_is_as_slow_as_the_circuits() {
    let mut good = true;
    for (on, theirs) in [(false, [38.9, 40.6, 41.6]), (true, [26.4, 26.9, 28.1])] {
        let [with, without] = [true, false].map(|heard| {
            let mut it = PedalChorus::new(RATE as f32);
            it.settings.on = if heard { !on } else { false };
            it.begin();
            (0..(0.9 * RATE) as usize).map(|i| {
                it.at = 1;
                if heard && i == (0.6 * RATE) as usize { (it.settings.on, it.still) = (on, false) }
                it.step((0.05 * (TAU * (1000.0 * i as f64 / RATE).fract()).sin()) as f32, [0.0; 2])
            }).collect::<Vec<f32>>()
        });
        let y: Vec<f32> = with.iter().zip(&without).map(|(a, b)| a - b).collect();
        let loud = |ms: f64| part(&y[((0.6 + 1e-3 * (ms - 0.5)) * RATE) as usize..][..96], 1000.0, RATE);
        let full = loud(if on { 250.0 } else { -50.0 });
        let ours = (if on { [20.0, 6.0, 1.0] } else { [1.0, 6.0, 20.0] }).map(|d| (0..2000).map(|i| 0.1 * i as f64).find(|ms| (loud(*ms) >= full * 10f64.powf(-d / 20.0)) == on).unwrap_or(f64::NAN));
        println!("{}: {ours:.1?} ms; ngspice {theirs:?}", if on { "on" } else { "off" });
        good &= ours.iter().zip(theirs).all(|(o, t)| (o - t).abs() < 2.5);
    }
    assert!(good);
}
/// A steady tone's pitch goes up and down as the delay gets shorter and longer: as often as RATE says, and further with DEPTH. The chorus alone, by the turns of its phase.
#[test]
fn the_pitch_moves_as_the_knobs_say() {
    let mut good = true;
    for (rate, depth) in [(0.3, 0.5), (0.7, 0.5), (1.0, 1.0), (0.7, 0.0)] {
        let s = Settings { rate, depth, on: true };
        let (hz, x) = (600.0, sine(48e3, 600.0, 0.05, 6.0));
        let (on, off) = (through(&mut PedalChorus::new(48e3), &s, &x), through(&mut PedalChorus::new(48e3), &Settings { on: false, ..s }, &x));
        // milliseconds of delay, every 10 ms
        let mut last = 0.0;
        let late: Vec<f64> = (100..599).map(|k| {
            let s = (k * 480..(k + 1) * 480).fold([0.0; 2], |s, i| { let (a, b) = (TAU * (hz * i as f64 / 48e3).fract()).sin_cos(); let y = (on[i] - off[i]) as f64; [s[0] + y * a, s[1] + y * b] });
            let now = -s[1].atan2(s[0]) / TAU;
            last += (now - last) - (now - last).round();
            1e3 * last / hz
        }).collect();
        let mean = late.iter().sum::<f64>() / late.len() as f64;
        let [low, high] = [late.iter().copied().fold(f64::MAX, f64::min), late.iter().copied().fold(f64::MIN, f64::max)];
        // hundredths of a second of each way up through the middle, where it stays up
        let ups: Vec<usize> = (1..late.len()).filter(|i| late[i - 1] < mean && late[*i] >= mean).collect();
        let ran = (ups.len() - 1) as f64 / (0.01 * (ups[ups.len() - 1] - ups[0]) as f64);
        println!("RATE {rate}, DEPTH {depth}: {:.2} ms from end to end, {ran:.2} times a second for {:.2}", high - low, hertz(rate as f64));
        good &= (ran / hertz(rate as f64) - 1.0).abs() < 0.03;
        good &= match depth { 0.0 => (0.02..0.15).contains(&(high - low)), 0.5 => (0.8..1.05).contains(&(high - low)), _ => (1.7..2.1).contains(&(high - low)) };
    }
    assert!(good);
}
/// RATE's knob says hertz, and takes them.
#[test]
fn the_knob_goes_by_hertz() {
    println!("{:.3} to {:.3} Hz", hertz(0.0), hertz(1.0));
    for hz in [0.33, 0.5, 1.0, 2.0, 3.5] { assert!((hertz(turn(hz)) - hz).abs() < 1e-6) }
    assert!(turn(0.1) == 0.0 && turn(20.0) > 0.999_999 && hertz(0.0) < 0.33 && hertz(1.0) > 3.5);
}
/// The dry sound comes the same way up as it went in, a third of a decibel softer, and off nothing else is heard.
#[test]
fn the_dry_sound_is_as_it_came() {
    let mut x = sine(48e3, 300.0, 0.25, 0.25);
    x.resize(24_000, 0.0);
    let y = through(&mut PedalChorus::new(48e3), &Settings { on: false, ..Settings::default() }, &x);
    let along = y[..12_000].iter().zip(&x).map(|(y, x)| y * x).sum::<f32>() / x.iter().map(|x| x * x).sum::<f32>();
    println!("{along:.3}, then {:.1e}", part(&y[14_400..19_200], 300.0, 48e3));
    // the filters turn its phase a little, which takes some of this
    assert!((0.94..0.97).contains(&along) && part(&y[14_400..19_200], 300.0, 48e3) < 1e-4);
}
/// It has one input: a sound on one side alone goes in half as loud, whichever side that is, and both sides get the same.
#[test]
fn both_sides_go_in() {
    let (x, none, s) = (sine(48e3, 300.0, 0.2, 0.3), vec![0.0; 14_400], Settings::default());
    let [left, right, both] = [(&x, &none), (&none, &x), (&x, &x)].map(|(l, r)| { let (mut l, mut r) = (l.clone(), r.clone()); PedalChorus::new(48e3).process(&s, &mut l, &mut r); assert!(l == r); part(&l[4800..], 300.0, 48e3) });
    println!("{left:.4}, {right:.4} and {both:.4}");
    assert!(left == right && (left / both - 0.5).abs() < 1e-3);
}
/// The triangle swings on while nothing sounds, and doesn't mind how long the host's blocks are: a note after a silence is the same as if something inaudible had kept the pedal awake.
#[test]
fn it_swings_on_in_silence() {
    for sr in [44.1e3, 96e3] {
        let s = Settings { rate: 0.8, depth: 1.0, on: true };
        let (silent, note) = (vec![0.0; (1.37 * sr) as usize], sine(sr, 440.0, 0.2, 0.3));
        let (mut rested, mut awake) = (PedalChorus::new(sr as f32), PedalChorus::new(sr as f32));
        awake.resting = false;
        awake.begin();
        through(&mut rested, &s, &silent);
        for x in silent.chunks(37) { awake.quiet = 0; through(&mut awake, &s, x); }
        assert!(rested.resting && !awake.resting && rested.triangle.volts == awake.triangle.volts && rested.at == awake.at);
        // the chip's clock has other ticks, so it isn't the same to the bit
        let far = through(&mut rested, &s, &note).iter().zip(through(&mut awake, &s, &note)).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("{sr} Hz: {far:.1e}");
        assert!(far < 2e-3);
    }
}
/// In silence nothing is heard, whatever the knobs do; and after a sound it is over when the host is told, and then the pedal rests.
#[test]
fn it_ends_when_it_says() {
    for s in [Settings::default(), Settings { rate: 1.0, depth: 1.0, on: true }, Settings { on: false, ..Settings::default() }] {
        let mut it = PedalChorus::new(48e3);
        assert!(most(&through(&mut it, &s, &[0.0; 48_000])) == 0.0);
        through(&mut it, &s, &sine(48e3, 90.0, 1.0, 0.5));
        let y = through(&mut it, &s, &[0.0; 96_000]);
        let left = most(&y[(TAIL_S * 48e3) as usize..]);
        println!("{s:?}: {left:.1e} after the tail, {:.1e} at a tenth of it", most(&y[(0.1 * TAIL_S * 48e3) as usize..]));
        assert!(left < 1e-4);
        through(&mut it, &s, &vec![0.0; 192_000]);
        assert!(it.resting);
    }
}
/// The softest sounds that wake it have died away before the chorus brings them back: it waits for that.
#[test]
fn it_waits_for_a_soft_late_chorus() {
    let mut x = sine(48e3, 3000.0, 5e-6, 1e-3);
    x.resize(4800, 0.0);
    let y = through(&mut PedalChorus::new(48e3), &Settings { rate: 0.0, depth: 0.0, on: true }, &x);
    let [dry, between, late] = [0..60, 130..200, 210..330].map(|r| most(&y[r]) / 5e-6);
    println!("{dry:.2} at once, {between:.2} between, {late:.2} after 4.7 ms");
    assert!(dry > 0.5 && between < 0.1 && late > 0.3);
}
/// Its volts at rest are the circuit's own: the sweep by itself makes no sound.
#[test]
fn it_rests_where_it_comes_to_rest() {
    let mut it = PedalChorus::new(48e3);
    it.begin();
    let top = (0..480_000).fold(0.0f32, |m, _| m.max(it.step(0.0, [1.0; 2]).abs()));
    println!("{top:.1e}");
    assert!(top < 1e-6);
}
/// It rests and wakes at the same sample however long the host's blocks are: bursts of noise with pauses between them, in which it goes to rest and its knobs and its switch are moved.
#[test]
fn pauses_sound_the_same_in_any_blocks() {
    for sr in [48e3, 96e3, 192e3] {
        let mut noise = crate::Noise::new(3);
        // the pauses end beside every block's border
        let x: Vec<f32> = [0.0107, 0.9141, 0.8718].iter().flat_map(|s| { let n = (sr * s) as usize; (0..n + (0.1 * sr) as usize).map(|i| if i < n { 0.0 } else { 0.3 * noise.next() }).collect::<Vec<_>>() }).collect();
        let sets = [Settings { rate: 0.8, depth: 1.0, on: true }, Settings { rate: 0.2, depth: 0.4, on: false }, Settings { rate: 1.0, depth: 0.7, on: true }];
        // the second and the third come 11 ms before the burst
        let n = |s: f64| (sr * s) as usize;
        let second = n(0.0107) + n(0.1) + n(0.9141) - n(0.0113);
        let moved = [second, second + n(0.0113) + n(0.1) + n(0.8718) - n(0.0113)];
        let play = |size: usize| {
            let (mut it, mut l, mut r, mut rests, mut at) = (PedalChorus::new(sr as f32), x.clone(), x.clone(), 0, 0);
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
/// After a clear it is as a new one to the bit, whatever was played; and the blocks' size doesn't matter.
#[test]
fn it_starts_again_as_a_new_one() {
    let (x, s) = (sine(48e3, 440.0, 0.4, 0.6), Settings::default());
    let new = through(&mut PedalChorus::new(48e3), &s, &x);
    let mut it = PedalChorus::new(48e3);
    through(&mut it, &Settings { rate: 1.0, depth: 1.0, on: false }, &x[..20_011]);
    it.clear();
    assert!(through(&mut it, &s, &x) == new);
    let (mut l, mut r) = (x.clone(), x.clone());
    let mut it = PedalChorus::new(48e3);
    for (l, r) in l.chunks_mut(37).zip(r.chunks_mut(37)) { it.process(&s, l, r) }
    assert!(l == new);
}
/// Noise far too loud, alike at both sides or not, every knob jumping, the loudest samples that are let in, at every rate: it stays within bounds, and `clear` puts it to rest.
#[test]
fn nothing_throws_it_off() {
    for (sr, loud) in [(8_000.0, 30.0), (22_050.0, 30.0), (48_000.0, 30.0), (48_000.0, 1e3), (192_000.0, 30.0), (384_000.0, 30.0)] {
        let mut it = PedalChorus::new(sr);
        let mut noise = crate::Noise::new(3);
        let mut top = 0.0f32;
        for i in 0..1500 {
            let mut x: Vec<f32> = (0..64).map(|_| loud * noise.next()).collect();
            let mut y: Vec<f32> = if i % 200 < 100 { x.clone() } else { (0..64).map(|_| loud * noise.next()).collect() };
            if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
            let mut any = || 0.5 + 0.5 * noise.next();
            it.process(&Settings { rate: any(), depth: any(), on: any() > 0.2 }, &mut x, &mut y);
            assert!(x.iter().chain(&y).all(|x| x.is_finite()));
            top = top.max(most(&x)).max(most(&y));
        }
        println!("{sr} Hz, {loud:.0e}: at most {top:.1} times full scale; samples missed {:?}", it.missed());
        assert_eq!(it.missed(), [0; 4]);
        // the last amplifier stops at 3.5 times full scale, and the filters on the way down add a little, most at a low rate
        assert!(top < 4.5);
        it.clear();
        assert!(most(&through(&mut it, &Settings::default(), &vec![0.0; 48_000])) < 2e-5);
    }
}
/// Knobs and the switch are silent by themselves, and under a tone they bend its wave not much more sharply than it is bent anyway.
#[test]
fn the_knobs_do_not_click() {
    let sharp = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
    // the switch's transistor opens within 2 ms, in the circuit too (`foot`), which is sharp beside a slow wave
    type Turn = fn(usize, &mut Settings);
    let turns: [(&str, Turn); 4] = [("RATE", |i, s| s.rate = [0.0, 1.0, 0.5][i % 3]), ("DEPTH", |i, s| s.depth = [0.0, 1.0, 0.5][i % 3]), ("foot switch", |i, s| s.on = i % 2 == 0), ("nothing", |_, _| ())];
    let mut good = true;
    for (hz, least) in [(110.0, 1.5), (440.0, 1.5), (2000.0, 1.5)] {
        for (name, turn) in turns {
            let play = |x: &[f32], turned: bool| {
                let (mut it, mut out) = (PedalChorus::new(48e3), vec![]);
                for (i, x) in x.chunks(4800).enumerate() {
                    let mut s = Settings::default();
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
            good &= silent == 0.0 && times < if name == "foot switch" { [40.0, 2.5][(hz > 200.0) as usize] } else { least };
        }
    }
    assert!(good);
}
/// Overtones above half the rate come back somewhere else: a loud, high tone with the clock standing still; the loudest of them that can be heard and is no harmonic.
#[test]
fn bending_folds_little_back() {
    let mut good = true;
    for (sr, hz, volts, least) in [(48e3, 2010.0, 0.25, 54.0), (48e3, 3010.0, 1.0, 70.0), (48e3, 5010.0, 1.0, 57.0), (48e3, 5010.0, 3.0, 40.0), (48e3, 10010.0, 1.0, 45.0), (44.1e3, 3010.0, 1.0, 65.0), (44.1e3, 5010.0, 1.0, 52.0), (44.1e3, 10010.0, 1.0, 41.0)] {
        for on in [false, true] {
            let mut it = PedalChorus::new(sr as f32);
            it.settings.on = on;
            // the host's rate, the clock standing still
            let x = sine(sr, hz, volts, 1.5);
            let mut levels = std::mem::take(&mut it.levels);
            it.begin();
            let y: Vec<f64> = x.iter().map(|x| raised(&mut levels, *x, &mut |x| { it.at = 1; it.step(x, [0.0; 2]) }) as f64).collect::<Vec<_>>()[(0.5 * sr) as usize..].to_vec();
            let at = |f: f64| { let s = y.iter().enumerate().fold([0.0; 2], |s, (i, y)| { let (a, b) = (TAU * (f * i as f64 / sr).fract()).sin_cos(); [s[0] + y * a, s[1] + y * b] }); 2.0 * s[0].hypot(s[1]) / sr };
            let tone = at(hz);
            // every tenth hertz: all harmonics and their mirrors lie on it. What folds at the chip's own clock, 109 793 Hz, lies elsewhere and is the original's
            let worst = (10..2000).map(|k| 10.0 * k as f64).filter(|f| (f / hz).fract() > 1e-6).map(|f| (f, at(f))).fold((0.0, 0.0), |m, x| if x.1 > m.1 { x } else { m });
            println!("at {sr}, {hz} Hz, {volts} V, {}: the loudest is {:.0} Hz, {:.1} dB below the tone", if on { "on" } else { "off" }, worst.0, -db(worst.1 / tone));
            good &= -db(worst.1 / tone) > least;
        }
    }
    assert!(good);
}
/// At the usual rates it is as loud as at 48 kHz, with the chorus and without, and where the two cancel.
#[test]
fn other_rates_agree() {
    for (hz, on) in [(110.0, false), (1000.0, false), (2500.0, false), (210.0, true), (740.0, true), (1000.0, true), (2500.0, true)] {
        let play = |sr: f64| {
            let y = through(&mut PedalChorus::new(sr as f32), &Settings { rate: 0.5, depth: 0.0, on }, &sine(sr, hz, 0.1, 0.5));
            part(&y[(0.3 * sr) as usize..][..(0.1 * sr) as usize], hz, sr) / 0.1
        };
        let at_48 = play(48e3);
        for sr in [8e3, 44.1e3, 88.2e3, 96e3, 192e3, 384e3] {
            // a host's 8 kHz has nothing left for the filters at 2.5
            if sr < 10e3 && hz > 2000.0 { continue }
            let off = play(sr) - at_48;
            println!("{hz} Hz, {on}, at {sr}: {off:+.4} from 48 kHz's {at_48:.4}");
            assert!(off.abs() < if on { 0.05 } else { 0.01 });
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
            c.before.input(0, 0, 4.5 + x);
            c.after.input(0, 0, LATE + x);
            c.mix(x, x);
            c.all().map(|s| { s.process(); s.output(0)[0] as f32 })
        }).collect());
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    for sr in [48e3, 96e3, 192e3] {
        for (name, loud) in [("silence", 0.0), ("noise", 0.3), ("far too loud", 30.0)] {
            let (mut it, s) = (PedalChorus::new(sr), Settings::default());
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = noise.chunks(256).map(|x| { let (mut l, mut r) = ([0.0; 256], [0.0; 256]); for (i, x) in x.iter().enumerate() { (l[i], r[i]) = (loud * x, loud * x) } let t = std::time::Instant::now(); it.process(&s, &mut l, &mut r); std::hint::black_box(l); t.elapsed().as_secs_f64() * sr as f64 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{sr} Hz, {name}: {:.1} % of a core at a quarter of the blocks, {:.1} at half", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2]);
        }
    }
}
include!("numbers.rs");
