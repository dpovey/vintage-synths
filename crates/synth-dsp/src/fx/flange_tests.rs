use super::*;
use crate::bench;
use std::f64::consts::TAU;

/// What the effect runs the circuit at, from a host at 48 kHz.
const RATE: f64 = 96_000.0;
fn db(x: f64) -> f64 {
    20.0 * x.max(1e-12).log10()
}

/// `scripts/mistress_circuit.py wiring` asks for it, and compares it with its own.
#[test]
fn netlist() {
    bench::hand_over(&circuit::Path::netlist());
}
/// `scripts/fxmatch.py` plays it by this, with the clock standing still.
#[test]
fn plays() {
    bench::play(|job| {
        let (mut sound, color) = (Sound::new(job.rate), job.knob("color") as f32);
        let clock = sound.clock_for(job.knob("delay"));
        move |volts| sound.process([volts as f32; 2], clock, color)[0] as f64
    });
}
fn rms(x: &[f32]) -> f64 {
    db((x.iter().map(|x| (x * x) as f64).sum::<f64>() / x.len() as f64).sqrt())
}
fn most(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, x| m.max(x.abs()))
}
fn sine(sr: f64, hz: f64, loud: f64, seconds: f64) -> Vec<f32> {
    (0..(sr * seconds) as usize).map(|i| (loud * (TAU * (hz * i as f64 / sr).fract()).sin()) as f32).collect()
}
/// The same sound at both sides, with the knobs at `v`; what comes out at the left.
fn through(f: &mut Flange, v: [f32; 4], x: &[f32]) -> Vec<f32> {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    f.run(&v, &mut l, &mut r);
    l
}
/// Where the knobs go in a test that tries some: slow and quick, wide and narrow, with and without COLOR, moving and not.
const PLACES: [[f32; 4]; 5] = [[0.4, 0.8, 0.6, 0.0], [1.0, 1.0, 1.0, 0.0], [0.0, 0.3, 0.0, 0.0], [0.4, 0.0, 1.0, 1.0], [0.4, 1.0, 1.0, 1.0]];

/// The numbers are those that `scripts/mistress_circuit.py tested` prints, where a delay without the chip's loss of treble stands for it.
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    // COLOR, seconds of delay, and the gain in dB at the tones of HZ
    const HZ: [f64; 8] = [50.0, 100.0, 205.0, 410.0, 1000.0, 3000.0, 8000.0, 15_000.0];
    let gains: [(f64, f64, [f64; 8]); 5] = [
        (0.0, 0.00244, [-2.27, -2.25, -31.1, 1.79, -12.98, -3.85, -23.38, -12.62]),
        (0.5, 0.00244, [-1.86, -1.14, -31.15, 5.17, -12.85, -3.44, -23.26, -11.86]),
        (1.0, 0.00244, [-1.51, 0.1, -31.21, 8.53, -12.77, -3.51, -23.14, -11.03]),
        (1.0, 0.00016, [-1.26, 1.93, 5.09, 11.19, 7.97, -22.59, -4.7, -13.83]),
        (0.6, 0.0073, [-10.21, -2.93, -34.68, 5.81, -1.36, 6.89, -10.4, -39.82]),
    ];
    // COLOR, seconds, hertz and volts in; volts of the first harmonic, and the second to the fifth in dB below it
    let harmonics: [(f64, f64, f64, f64, [f64; 5]); 10] = [
        (0.0, 0.00244, 110.0, 0.3, [0.2166, -81.4, -57.7, -92.8, -168.2]),
        (0.0, 0.00244, 110.0, 1.0, [0.7030, -105.0, -36.6, -101.6, -97.7]),
        (0.0, 0.00244, 410.0, 1.0, [1.1804, -115.3, -40.2, -112.5, -110.1]),
        (0.0, 0.00244, 1000.0, 0.3, [0.0669, -66.2, -43.7, -79.1, -146.3]),
        (0.0, 0.00244, 1000.0, 1.0, [0.2180, -99.1, -22.5, -94.7, -104.6]),
        (1.0, 0.001, 110.0, 0.3, [0.4083, -74.7, -53.3, -90.9, -104.3]),
        (1.0, 0.001, 110.0, 1.0, [1.2802, -110.5, -32.2, -105.7, -62.0]),
        (1.0, 0.001, 410.0, 1.0, [0.3699, -117.4, -21.8, -100.8, -40.3]),
        (1.0, 0.001, 1000.0, 0.3, [1.3433, -94.4, -24.5, -101.9, -42.3]),
        (1.0, 0.001, 1000.0, 1.0, [2.2589, -88.8, -20.2, -93.0, -29.4]),
    ];
    let play = |color: f64, delay: f64, hz: f64, volts: f64| -> [f64; 5] {
        let mut sound = Sound::new(RATE);
        let clock = sound.clock_for(delay);
        bench::harmonics(RATE, hz, volts, 1.2, |x| sound.process([x as f32; 2], clock, color as f32)[0] as f64)
    };
    for (color, delay, theirs) in gains {
        for (hz, theirs) in HZ.iter().zip(theirs) {
            let ours = db(play(color, delay, *hz, 0.01)[0] / 0.01);
            println!("COLOR {color}, {:.2} ms, {hz} Hz: {ours:.2} dB, ngspice {theirs}, off by {:.2}", 1e3 * delay, ours - theirs);
            // the chip's own loss of treble, which ngspice's line lacks, grows as its clock slows down: 105 kHz at 2.44 ms, 35 at 7.3
            let limit = if *hz <= 1000.0 { 0.01 } else if delay < 5e-3 { 0.025 } else { 0.12 };
            assert!((10f64.powf(ours / 20.0) - 10f64.powf(theirs / 20.0)).abs() < limit);
        }
    }
    for (color, delay, hz, volts, theirs) in harmonics {
        let ours = play(color, delay, hz, volts);
        let below: Vec<f64> = ours[1..].iter().map(|x| db(x / ours[0])).collect();
        println!("COLOR {color}, {:.2} ms, {hz} Hz at {volts} V: {:.4} V {below:.1?}; ngspice {theirs:?}", 1e3 * delay, ours[0]);
        assert!((ours[0] / theirs[0] - 1.0).abs() < 0.02 && (below[1] - theirs[2]).abs() < 0.2);
        // the curve is the same both ways, so there are no even ones
        assert!(below[0] < -100.0 && below[2] < -100.0 && (theirs[4] < -90.0 || (below[3] - theirs[4]).abs() < 0.3));
    }
}
/// Volts and seconds that `scripts/mistress_circuit.py sweep` prints, whose amplifiers bend a little before they stop.
#[test]
fn the_clock_is_moved_as_in_ngspice() {
    for (rate, range, [low, high], hertz) in [(1e6, 1.0, [1.226, 9.438], 0.0450), (1e5, 1.0, [1.407, 9.254], 0.4348), (0.0, 1.0, [4.630, 6.051], 11.58)] {
        let mut m = Modulator::new(48e3);
        let turn = (48e3 / hertz) as usize;
        let v: Vec<f64> = (0..turn.max(48_000) + 3 * turn).map(|_| m.step(rate, range, false)).skip(turn.max(48_000)).collect();
        let (a, b) = v.iter().fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        let ups: Vec<usize> = (1..v.len()).filter(|i| v[i - 1] < 0.5 * (a + b) && v[*i] >= 0.5 * (a + b)).collect();
        let turns = (ups.len() - 1) as f64 * 48e3 / (ups[ups.len() - 1] - ups[0]) as f64;
        println!("RATE {rate} ohms: {a:.3} to {b:.3} V at {turns:.4} Hz; ngspice {low} to {high} at {hertz}");
        assert!((a - low).abs() < 0.03 && (b - high).abs() < 0.03 && (turns / hertz - 1.0).abs() < 0.01);
    }
    for (range, volts) in [(0.0, 1.658), (0.5, 5.427), (1.0, 9.196)] {
        let mut m = Modulator::new(48e3);
        let v = (0..96_000).map(|_| m.step(1e6, range, true)).last().unwrap();
        println!("FILTER MATRIX, RANGE {range}: {v:.3} V, ngspice {volts}");
        assert!((v - volts).abs() < 0.01);
    }
}
/// The oscillator in ngspice, by its control volts, and one that Ralf Metzger measured.
#[test]
fn the_delay_follows_the_volts() {
    for (volts, ours, real) in [(1.23, 0.156, 0.0), (1.4, 0.293, 0.0), (1.7, 0.548, 0.55), (2.5, 1.25, 1.27), (4.0, 2.59, 2.6), (5.5, 3.944, 3.95), (7.0, 5.306, 5.3), (9.196, 7.319, 0.0)] {
        let ms = 1e3 * delay(volts);
        println!("{volts} V: {ms:.3} ms, ngspice {ours}, measured {real}");
        assert!((ms / ours - 1.0).abs() < 0.005 && (real == 0.0 || (ms / real - 1.0).abs() < 0.025));
    }
}
#[test]
fn a_microvolt_is_not_heard() {
    for v in PLACES {
        let play = |nudge: f32| {
            let mut f = Flange::new(48e3);
            let x: Vec<f32> = sine(48e3, 110.0, 0.3, 2.0).iter().enumerate().map(|(i, x)| x + if i % 2 == 0 { nudge } else { 0.0 }).collect();
            through(&mut f, v, &x)
        };
        let far = play(0.0).iter().zip(play(1e-6)).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("{v:?}: {far:.1e} V");
        assert!(far < 3e-5);
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs jumping, and what is no number: it stays within bounds, and `clear` puts it to rest.
#[test]
fn nothing_throws_it_off() {
    for sr in [22_050.0, 48_000.0, 192_000.0] {
        let mut f = Flange::new(sr);
        let mut noise = crate::Noise::new(3);
        let mut top = 0.0f32;
        for i in 0..2000 {
            let mut x: Vec<f32> = (0..64).map(|_| 30.0 * noise.next()).collect();
            let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
            if i % 10 == 0 { (x[7], y[9]) = (f32::NAN, f32::INFINITY) }
            f.run(&std::array::from_fn::<_, 4, _>(|_| 0.5 + 0.5 * noise.next()), &mut x, &mut y);
            assert!(x.iter().chain(&y).all(|x| x.is_finite()));
            top = top.max(most(&x)).max(most(&y));
        }
        println!("{sr} Hz: at most {top:.1} V");
        assert!(top < 25.0);
        f.clear();
        assert!(most(&through(&mut f, PLACES[1], &vec![0.0; 48_000])) < 1e-9);
    }
}
/// A knob by itself makes no sound, and a host's coarse steps click no more than a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    let turn = |x: &[f32], which: usize, block: usize| {
        let mut f = Flange::new(48e3);
        let mut out = vec![];
        for (i, x) in x.chunks(block).enumerate() {
            let mut v = [0.4, 0.5, 0.5, 0.0];
            v[which] = 0.5 - 0.5 * (TAU as f32 * 2.0 * (i * block) as f32 / 48e3).cos();
            out.extend(through(&mut f, v, x));
        }
        out
    };
    for which in 0..4 {
        let silent = most(&turn(&[0.0; 48_000], which, 480));
        let tone = sine(48e3, 440.0, 0.1, 1.0);
        let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
        let (stepped, smooth) = (quick(&turn(&tone, which, 512)[4800..]), quick(&turn(&tone, which, 1)[4800..]));
        println!("knob {which}: silence {silent:.1e}, a tone bends {stepped:.5} against {smooth:.5}");
        assert!(silent < 1e-6 && stepped < 1.5 * smooth);
    }
}
/// Knobs that move while nothing plays are there when the next note comes.
#[test]
fn it_moves_in_silence() {
    let first = |before: [f32; 4]| {
        let to = [0.2, 0.9, 0.9, 1.0];
        let mut slot = Slot::new(&INFO, 48e3);
        let mut play = |v: [f32; 4], mut x: Vec<f32>| { let mut r = x.clone(); slot.process(true, &v, &mut x, &mut r); x };
        play(before, sine(48e3, 440.0, 0.1, 0.5));
        play(before, vec![0.0; 480_000]);
        play(to, vec![0.0; 24_000]);
        play(to, sine(48e3, 440.0, 0.1, 0.05))
    };
    let (moved, there) = (first([1.0, 0.1, 0.0, 0.0]), first([0.2, 0.9, 0.9, 1.0]));
    let off: Vec<f32> = moved.iter().zip(&there).map(|(a, b)| a - b).collect();
    println!("{:.1} dB off", rms(&off) - rms(&there));
    assert!(rms(&off) - rms(&there) < -40.0);
}
/// At the usual rates it is as loud as at 48 kHz, also where the chip's shortest delay is.
#[test]
fn other_rates_agree() {
    for (hz, v) in [(110.0, [0.4, 0.5, 1.0, 1.0]), (1000.0, [0.4, 0.8, 0.5, 1.0]), (5000.0, [0.4, 0.0, 1.0, 1.0]), (3000.0, [0.4, 1.0, 0.0, 1.0])] {
        let play = |sr: f64| { let y = through(&mut Flange::new(sr as f32), v, &sine(sr, hz, 0.1, 2.0)); rms(&y[y.len() / 2..]) };
        let at_48 = play(48e3);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let level = play(sr);
            println!("{hz} Hz, {v:?} at {sr}: {level:.2} dB, {at_48:.2} at 48 kHz");
            assert!((level - at_48).abs() < 0.2);
        }
    }
}
/// What comes back below hearing's end that isn't the chip's own doing. At a clock of 100 kHz and more the chip has nothing to fold but what its curve adds.
#[test]
fn little_folds_back() {
    let sr = 48e3;
    for hz in [1102.0, 5002.0, 9001.0, 15_001.0] {
        for (loud, limit) in [(0.1, -80.0), (1.0, -55.0)] {
            let y = through(&mut Flange::new(sr as f32), [0.4, 0.0, 0.0, 1.0], &sine(sr, hz, loud, 2.0));
            let y = &y[48_000..];
            let level = |f: f64| {
                let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| { let t = TAU * i as f64 / 48e3; let w = 0.42 - 0.5 * t.cos() + 0.08 * (2.0 * t).cos(); let (s, c) = (TAU * (f * i as f64 / sr).fract()).sin_cos(); (a + *x as f64 * w * s, b + *x as f64 * w * c) });
                db(a.hypot(b))
            };
            let other = (1..190).map(|n| 100.0 * n as f64 + 50.0).chain((1..40).map(|n| (hz * n as f64 - sr * (hz * n as f64 / sr).round()).abs())).filter(|f| *f > 20.0 && *f < 20e3 && (f % hz).min(hz - f % hz) > 20.0);
            let worst = other.map(|f| (level(f) - level(hz), f)).fold((f64::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a });
            println!("{hz} Hz at {loud}: {:.1} dB at {:.0} Hz", worst.0, worst.1);
            assert!(worst.0 < limit);
        }
    }
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for v in PLACES {
        let mut f = Flange::new(48e3);
        through(&mut f, v, &sine(48e3, 110.0, 1.0, 1.0));
        let y = through(&mut f, v, &vec![0.0; (4.0 * TAIL_S * 48e3) as usize]);
        let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
        println!("{v:?}: {}", (1..=4 * TAIL_S as usize).map(|s| format!("{:.1e} ", left(s as f32))).collect::<String>());
        assert!(left(TAIL_S) < 1e-4 && left(4.0 * TAIL_S) < HUSH);
    }
}
/// What a host's meters show, at a few settings.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..480_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    for v in PLACES {
        let y = through(&mut Flange::new(48e3), v, &x);
        println!("{v:?}: {:+.1} dB, peak {:.2} from {:.2}", rms(&y) - rms(&x), most(&y), most(&x));
        assert!((rms(&y) - rms(&x)).abs() < 6.0);
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    let chord: Vec<f32> = (0..96_000).map(|i| [110.0, 164.8, 220.0, 277.2].iter().map(|hz| (hz * i as f32 / 48e3).fract() * 0.5 - 0.25).sum::<f32>()).collect();
    for sr in [48e3, 96e3] {
        for (name, x, loud) in [("silence", &noise, 0.0), ("chord", &chord, 0.4), ("noise", &noise, 1.0)] {
            for v in PLACES {
                let mut f = Flange::new(sr);
                // the Mac does other work too, so each block's own time, sorted
                let mut times: Vec<f64> = x.chunks(256).map(|x| { let (mut l, mut r) = ([0.0; 256], [0.0; 256]); for (i, x) in x.iter().enumerate() { (l[i], r[i]) = (loud * x, loud * x) } let t = std::time::Instant::now(); f.run(&v, &mut l, &mut r); std::hint::black_box(l); t.elapsed().as_secs_f64() * sr as f64 / 256.0 }).collect();
                times.sort_by(f64::total_cmp);
                println!("{sr} Hz, {name}, {v:?}: {:.1} % of a core at a quarter of the blocks, {:.1} at half", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2]);
            }
        }
    }
}
