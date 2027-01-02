use super::*;
use std::f64::consts::TAU;

const RATE: f64 = 96_000.0;
/// A chip that does nothing but sample and wait.
const PURE: Chip = Chip { stages: 1024, twin: false, gain: 1.0, window: 1e3, corner: 3, lean: 0.0, spill: [0.0; 2], lag: [0.0; 2], hiss: 0.0 };

fn db(x: f64) -> f64 {
    20.0 * x.max(1e-12).log10()
}
fn play(chip: &mut Buckets<1>, clock: impl Fn(f64) -> f64, x: impl Fn(f64) -> f64, seconds: f64) -> Vec<f32> {
    (0..(seconds * RATE) as usize).map(|i| {
        let t = i as f64 / RATE;
        let y = chip.out(clock(t))[0];
        chip.put([x(t) as f32]);
        y
    }).collect()
}
fn sine(hz: f64, volts: f64) -> impl Fn(f64) -> f64 {
    move |t| volts * (TAU * (hz * t).fract()).sin()
}
/// The sine of `hz` in the last half second of `y`, whose neighbours fall by a window: its volts and its phase in turns.
fn tone(y: &[f32], hz: f64) -> (f64, f64) {
    let from = y.len() - 48_000;
    let (s, c) = y[from..].iter().enumerate().fold((0.0, 0.0), |(s, c), (i, y)| {
        let w = 0.42 - 0.5 * (TAU * i as f64 / 48e3).cos() + 0.08 * (2.0 * TAU * i as f64 / 48e3).cos();
        let (a, b) = (TAU * (hz * (from + i) as f64 / RATE).fract()).sin_cos();
        (s + w * *y as f64 * a, c + w * *y as f64 * b)
    });
    (s.hypot(c) / (0.42 * 24e3), c.atan2(s) / TAU)
}
fn sinc(x: f64) -> f64 {
    if x == 0.0 { 1.0 } else { ((PI * x).sin() / (PI * x)).abs() }
}

/// Half as many clock periods as stages, to a fraction of a sample, at clocks slower and faster than the host.
#[test]
fn a_sound_takes_half_as_many_periods_as_there_are_stages() {
    for (chip, clock) in [(Chip::SAD1024, 35_123.0), (Chip::SAD1024, 1.5e6), (Chip::MN3007, 13_300.0), (Chip::MN3007, 96_000.0), (Chip::MN3005, 10_100.0), (Chip::MN3204, 200_300.0), (Chip::MN3010, 34_800.0), (Chip::MN3010, 1.3e6)] {
        for hz in [200.0, 1410.0, 3500.0] {
            let mut b = Buckets::new(&Chip { spill: [0.0; 2], ..chip }, RATE);
            let due = b.delay_at(clock);
            let y = play(&mut b, |_| clock, sine(hz, 0.1), due + 0.6);
            // two rows in turns hold each sample for two ticks, which is half a tick later on average
            let due = due + if chip.twin { 0.5 / clock } else { 0.0 };
            let off = (-tone(&y, hz).1 - due * hz + 0.5).rem_euclid(1.0) - 0.5;
            println!("{} stages, {clock} Hz: {:.3} ms, {hz} Hz off by {:.1e} s", chip.stages, 1e3 * due, off / hz);
            assert!((off / hz).abs() < 1e-7);
        }
    }
}
/// The hold of a clock period, and what stages leave behind: together the curve of the data sheets, which for the MN3007 falls 4 to 5 dB at half its clock.
#[test]
fn the_treble_falls_with_the_clock() {
    for (chip, clock) in [(PURE, 20e3), (Chip::MN3007, 10e3), (Chip::MN3007, 40e3), (Chip::SAD1024, 35e3), (Chip::SAD1024, 1e6), (Chip::MN3005, 20e3)] {
        let lost = chip.spill[0] as f64 + chip.spill[1] as f64 * clock * 1e-6;
        for part in [0.02, 0.1, 0.25, 0.4, 0.48] {
            let hz = part * clock;
            if hz > 20e3 { continue }
            let mut b = Buckets::new(&chip, RATE);
            let y = play(&mut b, |_| clock, sine(hz, 0.01), 0.8);
            let (ours, due) = (db(tone(&y, hz).0 / 0.01 / chip.gain as f64), db(sinc(part) * (-lost * (1.0 - (TAU * part).cos())).exp()));
            println!("{} stages, clock {clock}, {hz:.0} Hz: {ours:.2} dB, theory {due:.2}", chip.stages);
            assert!((ours - due).abs() < 0.05);
        }
    }
}
/// Two rows that take turns: together as treble as one row by itself at half the clock, without that one's folds. Panasonic's curves of the MN3010, in dB by kilohertz and a row's clock.
#[test]
fn two_rows_are_one_without_its_folds() {
    for (row, points) in [(10e3, [(1.0, 0.0), (3.0, -1.1), (4.0, -2.6)]), (40e3, [(3.0, 0.0), (10.0, -0.9), (17.0, -3.3)]), (100e3, [(10.0, -0.2), (20.0, -0.9), (30.0, -2.0)])] {
        for (khz, sheet) in points {
            let mut b = Buckets::new(&Chip::MN3010, 4.0 * RATE);
            // `play` counts at a quarter of this one's rate
            let (clock, hz) = (2.0 * row / 4.0, khz * 250.0);
            let y = play(&mut b, |_| 4.0 * clock, sine(hz, 0.01), 0.8);
            let (ours, part) = (db(tone(&y, hz).0 / 0.01 / 0.88), khz * 1e3 / row);
            let due = db(sinc(part) * (-0.04 * (1.0 - (TAU * part).cos())).exp());
            println!("rows at {row}, {khz} kHz: {ours:.2} dB, theory {due:.2}, sheet {sheet}");
            assert!((ours - due).abs() < 0.05 && (ours - sheet).abs() < 0.9);
        }
    }
    // 14 kHz with rows at 20 kHz each: one row gives back 6 kHz as loud as the tone, two hardly any of it
    let image = |chip: Chip, clock: f64| { let mut b = Buckets::new(&Chip { spill: [0.0; 2], ..chip }, RATE); let y = play(&mut b, |_| clock, sine(14e3, 0.01), 0.8); db(tone(&y, 6e3).0 / 0.01) };
    let (one, two) = (image(Chip::MN3204, 20e3), image(Chip::MN3010, 40e3));
    println!("14 kHz comes back at 6 kHz with {one:.1} dB from one row, {two:.1} from two");
    assert!(one > -2.0 && two < -60.0);
}
/// The MN3205 loses its treble in a shelf that begins at a thirtieth of the clock: both curves of its sheet, in dB by kilohertz.
#[test]
fn the_mn3205_loses_treble_early() {
    let mut worst = 0.0f64;
    for (clock, curve) in [
        (10e3, &[(0.3, 0.87), (0.5, 0.53), (0.75, 0.0), (1.0, -0.5), (1.3, -1.0), (2.0, -2.0), (3.0, -3.1), (4.0, -4.15), (4.8, -4.95)][..]),
        (40e3, &[(1.0, 0.78), (2.0, 0.27), (2.7, 0.0), (4.0, -0.6), (5.0, -1.05), (7.5, -2.0), (10.0, -3.0), (14.0, -4.0), (19.0, -5.2)]),
    ] {
        for (khz, sheet) in curve {
            let mut b = Buckets::new(&Chip::MN3205, RATE);
            let ours = db(tone(&play(&mut b, |_| clock, sine(1e3 * khz, 0.01), 0.8), 1e3 * khz).0 / 0.01);
            println!("clock {clock}, {khz} kHz: {ours:.2} dB, data sheet {sheet}");
            worst = worst.max((ours - sheet).abs());
        }
    }
    println!("at most {worst:.2} dB off");
    assert!(worst < 0.65);
}
/// What the chip's own sampling makes: a sine above half the clock comes back below it, each image as loud as the hold leaves it. And nothing else: the host's rate adds no fold of its own.
#[test]
fn it_folds_at_its_own_clock_and_nowhere_else() {
    let mut worst = f64::MIN;
    for (clock, hz) in [(20e3, 7e3), (20e3, 15e3), (20e3, 19e3), (31.3e3, 1e3), (70e3, 10e3), (101.3e3, 1e3), (250e3, 5e3), (333.3e3, 15e3), (1.1e6, 12e3)] {
        let mut b = Buckets::new(&PURE, RATE);
        let y = play(&mut b, |_| clock, sine(hz, 1.0), 0.8);
        let mut lines = vec![hz];
        for k in 1..40 { lines.extend([k as f64 * clock - hz, k as f64 * clock + hz]) }
        for at in lines.iter().filter(|x| **x < 20e3) {
            let (ours, due) = (db(tone(&y, *at).0), db(sinc(at / clock)));
            println!("clock {clock}, {hz} Hz in, {at} Hz out: {ours:.2} dB, theory {due:.2}");
            assert!((ours - due).abs() < 0.05);
        }
        // every 50 Hz that is none of them
        let other = (1..400).map(|n| 50.0 * n as f64).filter(|f| lines.iter().all(|l| (l - f).abs() > 45.0)).map(|f| (db(tone(&y, f).0), f)).fold((f64::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a });
        println!("clock {clock}, {hz} Hz in: at most {:.1} dB elsewhere, at {} Hz", other.0, other.1);
        worst = worst.max(other.0);
    }
    assert!(worst < -80.0);
}
/// A clock that moves: what comes out now went in when the clock had ticked half as often as there are stages less. For a clock of a + bt that is a square root.
#[test]
fn a_clock_that_moves_bends_the_pitch() {
    let (a, b, hz) = (60e3, 80e3, 1000.0);
    let mut chip = Buckets::new(&PURE, RATE);
    let y = play(&mut chip, |t| a + b * t, sine(hz, 1.0), 1.0);
    let ticks = |t: f64| a * t + 0.5 * b * t * t;
    // the clock is followed by the six samples later that the filter at the output takes
    let late = 6.0 / RATE;
    let mut off = 0.0f64;
    for i in 20_000..96_000 {
        let t = i as f64 / RATE - late;
        let then = ((a * a + 2.0 * b * (ticks(t) - 512.0)).sqrt() - a) / b;
        off = off.max((y[i] as f64 / sinc(hz / (a + b * t)) - (TAU * hz * (then + late)).sin()).abs());
    }
    println!("off by {:.1} dB", db(off));
    assert!(off < 0.03);
}
/// Total harmonic distortion, in percent at volts rms, as read off the makers' curves. Those are lines on a logarithmic scale, so a fifth is about what can be read.
#[test]
fn it_distorts_as_the_data_sheets_say() {
    for (name, chip, points) in [
        ("MN3007", Chip::MN3007, [(0.6, 0.25), (1.0, 0.47), (1.5, 1.2), (1.9, 3.3)]),
        ("MN3005", Chip::MN3005, [(0.44, 0.175), (0.775, 0.28), (1.0, 0.35), (1.4, 0.62)]),
        ("MN3207", Chip::MN3207, [(0.3, 0.4), (0.4, 0.8), (0.45, 1.35), (0.5, 2.1)]),
        ("MN3204", Chip::MN3204, [(0.3, 0.3), (0.5, 0.65), (0.7, 1.9), (0.83, 4.0)]),
        ("MN3205", Chip::MN3205, [(0.25, 0.8), (0.35, 1.32), (0.45, 2.25), (0.6, 5.2)]),
        ("MN3010", Chip::MN3010, [(0.7, 0.45), (1.0, 0.36), (2.0, 0.95), (2.2, 2.0)]),
        ("SAD1024", Chip::SAD1024, [(0.354, 0.45), (0.53, 1.4), (0.636, 2.25), (0.707, 2.75)]),
    ] {
        for (volts, sheet) in points {
            let mut b = Buckets::new(&chip, RATE);
            let y = play(&mut b, |_| 100e3, sine(1000.0, volts * 2f64.sqrt()), 0.6);
            let over = (2..8).map(|n| tone(&y, 1000.0 * n as f64).0.powi(2)).sum::<f64>().sqrt();
            let ours = 100.0 * over / tone(&y, 1000.0).0;
            println!("{name} at {volts} V: {ours:.2} %, data sheet {sheet}");
            assert!((0.7..1.4).contains(&(ours / sheet)));
        }
    }
}
/// The noise is the chip's in volts, white up to half the clock: a faster clock leaves less of it to hear. Without it silence stays silent, off the best bias too.
#[test]
fn it_hisses_only_when_asked() {
    let loud = |clock: f64, on: bool| {
        let mut b = Buckets::new(&Chip::MN3007, RATE);
        b.hiss(on);
        b.bias(0.7);
        let y = play(&mut b, |_| clock, |_| 0.0, 1.0);
        let mut low = [0.0f64; 2];
        let k = 1.0 - (-TAU * 5000.0 / RATE).exp();
        (y[24_000..].iter().map(|y| { low[0] += k * (*y as f64 - low[0]); low[1] += k * (low[0] - low[1]); low[1] * low[1] }).sum::<f64>() / 72e3).sqrt()
    };
    let (slow, fast) = (loud(40e3, true), loud(160e3, true));
    println!("below 5 kHz: {:.3} mV at 40 kHz, {:.3} at 160", 1e3 * slow, 1e3 * fast);
    assert!((db(slow / fast) - 6.0).abs() < 1.0 && loud(40e3, false) == 0.0);
}
/// Two outputs out of balance give a square wave of the clock.
#[test]
fn its_clock_leaks_when_asked() {
    let mut b = Buckets::new(&PURE, RATE);
    b.leak(0.01);
    let y = play(&mut b, |_| 9e3, |_| 0.0, 1.0);
    let first = tone(&y, 9e3).0;
    println!("{first:.5} V at the clock, a square wave has {:.5}", 0.04 / PI);
    assert!((first / (0.04 / PI) - 1.0).abs() < 0.01 && tone(&y, 18e3).0 < 1e-5);
}
/// Off its best bias it clips one side first, which the second harmonic shows.
#[test]
fn a_wrong_bias_leans() {
    let second = |bias: f32| {
        let mut b = Buckets::new(&Chip { lean: 0.0, ..Chip::MN3007 }, RATE);
        b.bias(bias);
        let y = play(&mut b, |_| 50e3, sine(500.0, 2.0), 0.8);
        db(tone(&y, 1000.0).0 / tone(&y, 500.0).0)
    };
    println!("{:.1} dB, {:.1} at a volt off", second(0.0), second(1.0));
    assert!(second(0.0) < -90.0 && second(1.0) > -30.0);
}
/// Whatever the clock does, no more comes out than the window lets in, and after `clear` nothing. Both sides of a stereo pair are what one chip alone would be.
#[test]
fn a_clock_that_jumps_does_no_harm() {
    let mut noise = Noise::new(9);
    let (mut two, mut one) = (Buckets::<2>::new(&Chip::SAD1024, RATE), Buckets::<1>::new(&Chip::SAD1024, RATE));
    let mut most = 0.0f32;
    let mut clock = 1e5;
    for i in 0..400_000 {
        if i % 50 == 0 { clock = [0.0, 300.0, 2e4, 4e5, 1.5e6, 1e9, f64::NAN][((noise.next() + 1.0) * 3.49) as usize] }
        let (y, z) = (two.out(clock), one.out(clock));
        assert!(y[1] == z[0]);
        most = most.max(y[0].abs()).max(y[1].abs());
        let x = [30.0 * noise.next(), 5.0 * noise.next()];
        two.put(x);
        one.put([x[1]]);
    }
    println!("at most {most} V");
    assert!((1.0..3.5).contains(&most));
    two.clear();
    for _ in 0..10_000 { assert_eq!(two.out(1e5), [0.0; 2]); two.put([0.0; 2]); }
}
/// What is no number doesn't get in, also where the output is fed back.
#[test]
fn what_is_no_number_goes_in_as_silence() {
    let play = |odd: f32| {
        let mut b = Buckets::<1>::new(&Chip::MN3007, RATE);
        let mut y = 0.0;
        (0..20_000).map(|i| { y = b.out(1e5)[0]; b.put([if i % 5000 == 100 { odd } else { 0.3 * (i as f32 * 0.05).sin() + 0.5 * y }]); y }).collect::<Vec<f32>>()
    };
    for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] { assert!(play(odd) == play(0.0)) }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    for (name, chip, clocks) in [("SAD1024", Chip::SAD1024, [35e3, 200e3, 1.5e6]), ("MN3007", Chip::MN3007, [20e3, 100e3, 200e3]), ("MN3005", Chip::MN3005, [10e3, 50e3, 100e3])] {
        for clock in clocks {
            let mut noise = Noise::new(3);
            let x: Vec<f32> = (0..256).map(|_| noise.next()).collect();
            let mut b = Buckets::<2>::new(&chip, RATE);
            let mut times: Vec<f64> = (0..2000).map(|_| {
                let t = std::time::Instant::now();
                for x in &x { std::hint::black_box(b.out(clock)); b.put([*x; 2]) }
                t.elapsed().as_secs_f64() * RATE / 256.0
            }).collect();
            times.sort_by(f64::total_cmp);
            println!("{name}, two at {RATE} Hz, clock {clock}: {:.2} % of a core", 100.0 * times[times.len() / 4]);
        }
    }
}

/// Of two rows, one sum serves two ticks. A chip that loses next to nothing more by its clock works every one out anew: the same bits, also after `clear` and `renew`.
#[test]
fn a_row_is_the_same_a_tick_later() {
    for leak in [0.0, 0.01] {
        let play = |by_clock: f32| {
            let (mut b, mut noise) = (Buckets::<2>::new(&Chip { spill: [Chip::MN3010.spill[0], by_clock], ..Chip::MN3010 }, 96e3), crate::Noise::new(11));
            b.leak(leak);
            (0..60_000).map(|i| {
                if i == 20_000 { b.clear() }
                if i == 40_000 { b.renew() }
                let y = b.out(20e3 * 80f64.powf(0.5 - 0.5 * (i as f64 * 7e-4).cos()));
                b.put([noise.next(), if i % 9000 < 3000 { 0.0 } else { 0.3 * noise.next() }]);
                y
            }).collect::<Vec<_>>()
        };
        assert!(play(0.0) == play(1e-30));
    }
}
/// After a rest the clock stands where it would have without one, and `clear` leaves nothing of before.
#[test]
fn the_clock_goes_on_in_a_rest() {
    let clock = |i: usize| 20e3 * 80f64.powf(0.5 - 0.5 * (i as f64 * 7e-4).cos());
    let play = |rests: std::ops::Range<usize>| {
        let (mut b, mut noise) = (Buckets::<1>::new(&Chip::MN3010, 96e3), crate::Noise::new(11));
        (0..60_000).map(|i| {
            if rests.contains(&i) { b.idle(clock(i)); return [0.0] }
            if i == 30_000 { b.clear() }
            let y = b.out(clock(i));
            b.put([if (10_000..30_000).contains(&i) { 0.0 } else { noise.next() }]);
            y
        }).collect::<Vec<_>>()
    };
    let whole = play(0..0);
    for from in [12_345, 29_999] { assert!(play(from..30_000)[30_000..] == whole[30_000..]) }
}
