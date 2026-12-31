//! Against the circuits themselves, solved outside this repository from the drawings' parts with models of their transistors and diodes.

use super::*;

const SR: f32 = 96000.0;
type Wave = Vec<f32>;

fn sine(level: f32, hz: f32, secs: f32) -> Wave {
    (0..(SR * secs) as usize).map(|i| (level as f64 * (std::f64::consts::TAU * hz as f64 * i as f64 / SR as f64).sin()) as f32).collect()
}
/// The part of `y` that goes with a sine of `hz`, and whether it is turned over.
fn part(y: &[f32], from: usize, hz: f32) -> (f32, bool) {
    let y = &y[from..];
    let (mut re, mut im) = (0.0, 0.0);
    for (i, v) in y.iter().enumerate() {
        let a = std::f64::consts::TAU * hz as f64 * (from + i) as f64 / SR as f64;
        (re, im) = (re + *v as f64 * a.sin(), im + *v as f64 * a.cos());
    }
    (2.0 * (re.hypot(im) / y.len() as f64) as f32, re < 0.0)
}
fn db(a: f32) -> f32 {
    20.0 * a.log10()
}
/// The gain at `hz` of something that takes a sample at a time, for a level of `level`, once it has settled.
fn gain(level: f32, hz: f32, mut f: impl FnMut(f32) -> f32) -> (f32, bool) {
    let y: Wave = sine(level, hz, 1.0).into_iter().map(&mut f).collect();
    let (a, over) = part(&y, 48_000, hz);
    (db(a / level), over)
}
#[track_caller]
fn near(got: f32, want: f32, slack: f32) {
    assert!((got - want).abs() <= slack, "{got} for {want}");
}

fn hertz(y: &[f32]) -> f32 {
    let ups: Vec<f32> = y.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, w)| i as f32 - w[0] / (w[1] - w[0])).collect();
    (ups.len() - 1) as f32 * SR / (ups[ups.len() - 1] - ups[0])
}
/// Every 37th sample from the 7,200th of a sine from rest, and how it sings: volts, hertz of the cutoff, the second and third harmonic. From ngspice, with every
/// diode of both columns and whole transistors.
#[test]
fn the_low_pass_filter_is_its_circuit() {
    for (knob, level, hz, cutoff, want) in [
        (0.0, 0.3, 100.0, 1000.0, [0.0429, -0.1738, -0.3790, -0.5608, -0.7091, -0.8158, -0.8756, -0.8855, -0.8453]),
        (0.0, 0.3, 1000.0, 1000.0, [-0.0006, -0.3014, 0.4501, -0.3788, 0.1188, 0.1997, -0.4221, 0.4314, -0.2276]),
        (0.3, 3.0, 500.0, 1000.0, [7.2207, 3.2969, -3.9419, -6.8075, -0.6650, 6.7302, 4.5524, -2.6259, -7.0711]),
        (0.5, 0.3, 1000.0, 1000.0, [0.0218, -0.4863, 0.7042, -0.5772, 0.1640, 0.3306, -0.6659, 0.6662, -0.3344]),
        (0.54, 0.3, 200.0, 1000.0, [-0.0447, 0.1403, 0.2925, 0.3773, 0.3756, 0.2875, 0.1330, -0.0526, -0.2267]),
        (0.55, 3.0, 500.0, 1000.0, [1.7400, -3.3231, -4.5145, 0.1508, 5.0437, 2.7262, -2.5127, -4.7874, -0.9995]),
        (0.55, 0.3, 100.0, 100.0, [-0.0923, 0.1894, 0.4602, 0.7026, 0.9009, 1.0429, 1.1206, 1.1308, 1.0746]),
    ] {
        let mut f = LowPass::new(SR);
        f.settle(cutoff / LowPass::TUNE, knob);
        let y: Wave = sine(level, hz, 0.08).into_iter().map(|x| LowPass::PASS * f.next(x, cutoff / LowPass::TUNE, knob)).collect();
        let most = want.iter().fold(0.0f32, |m, w: &f32| m.max(w.abs()));
        for (i, w) in want.into_iter().enumerate() { near(y[7200 + 37 * i], w, 0.01 * most) }
    }
    for (knob, hz, volts, over, second, third, slack) in [
        (0.575, 1000.0, 1.133, 0.9781, -40.6, -46.4, 0.002), (0.6, 1000.0, 1.701, 0.9592, -34.9, -37.9, 0.002), (0.7, 1000.0, 2.000, 0.9389, -32.6, -32.8, 0.002),
        (1.0, 1000.0, 2.000, 0.9389, -32.6, -32.8, 0.002), (1.0, 100.0, 1.864, 0.9631, -30.4, -32.3, 0.001), (1.0, 5000.0, 2.009, 0.9373, -33.3, -32.8, 0.015),
    ] {
        let y = sung(knob, hz / LowPass::TUNE);
        let mean = y.iter().sum::<f32>() / y.len() as f32;
        let y: Wave = y.iter().map(|y| (y - mean) * LowPass::PASS).collect();
        let (rms, heard) = ((y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32).sqrt(), hertz(&y));
        let whole = part(&y, 0, heard).0;
        let harmonic = |n: f32| db(part(&y, 0, n * heard).0 / whole);
        println!("{knob} at {hz}: {rms:.3} V, {:.4}, {:.1}, {:.1}", heard / hz, harmonic(2.0), harmonic(3.0));
        near(rms / volts, 1.0, 0.03);
        near(heard / hz, over, slack);
        near(harmonic(2.0), second, 1.5);
        near(harmonic(3.0), third, 1.5);
    }
    // from 20 to 1000 Hz in 20 ms, from 5 ms on, with nothing played: what the ladder holds comes out
    let mut f = LowPass::new(SR);
    f.settle(20.0 / LowPass::TUNE, 0.3);
    for _ in 0..200_000 { f.next(0.0, 20.0 / LowPass::TUNE, 0.3); }
    let y: Wave = (0..5000).map(|i| LowPass::PASS * f.next(0.0, 20.0 * 50f32.powf(((i as f32 / SR - 0.005) / 0.02).clamp(0.0, 1.0)) / LowPass::TUNE, 0.3)).collect();
    for (i, w) in [-0.4932, -0.6700, -0.1952, -0.0564, -0.0327, -0.0227, -0.0148, -0.0088, -0.0042].into_iter().enumerate() { near(y[960 + 480 * i], w, 0.015) }
    assert!(sung(0.55, 1000.0).iter().all(|y| y.abs() < 0.01), "it sings before its time");
    // the pair switches over between two samples: high notes a little apart don't fall on the same one
    let [a, b] = [5000.0, 5040.0].map(|hz| hertz(&sung(1.0, hz)));
    near(b / a, 1.008, 0.001);
}
/// Half a second of it by itself, once it sings steadily.
fn sung(knob: f32, hz: f32) -> Wave {
    let (mut f, mut hiss) = (LowPass::new(SR), synth_dsp::Noise::new(1));
    (0..240_000).map(|_| f.next(2e-5 * hiss.next(), hz, knob)).skip(192_000).collect()
}

/// Against `scripts/synthi_highpass_circuit.py`.
#[test]
fn the_high_pass_filter_is_its_circuit() {
    for (knob, level, hz, cutoff, want) in [
        (0.0, 0.3, 1000.0, 1000.0, [-0.2030, 0.1468, 0.0021, -0.1302, 0.2135, -0.1709, 0.0634, 0.0954, -0.1870]),
        (0.0, 3.0, 300.0, 1000.0, [0.1852, -0.0498, -0.2562, -0.3301, -0.2350, -0.0188, 0.2104, 0.3367, 0.2953]),
        (0.45, 1.0, 1000.0, 1000.0, [-0.7811, 0.5452, -0.0042, -0.5310, 0.8081, -0.6547, 0.2109, 0.3487, -0.7337]),
        (0.5, 1.0, 1000.0, 1000.0, [-1.1981, 0.5109, -0.0206, -1.5075, 2.5747, -1.0453, -0.5121, 0.8052, -1.2661]),
        (0.48, 5.0, 700.0, 1000.0, [3.5306, -2.3486, -4.8555, 5.4828, 0.5315, -2.8842, -4.5774, 9.9633, -1.0531]),
        (0.3, 1.0, 4000.0, 5000.0, [-0.5395, 0.5570, -0.4239, 0.3736, -0.1868, 0.0981, 0.1083, -0.1957, 0.3822]),
        (0.5, 0.3, 100.0, 100.0, [0.7177, 0.8510, 0.9095, 0.7564, 0.5606, 0.3663, 0.1871, 0.0286, -0.1068]),
    ] {
        let mut f = HighPass::new(SR);
        let y: Wave = sine(level, hz, 0.08).into_iter().map(|x| HighPass::PASS * f.next(x, cutoff / HighPass::TUNE, knob)).collect();
        let most = want.iter().fold(0.0f32, |m, w: &f32| m.max(w.abs()));
        let slack = if cutoff > 1000.0 { 0.01 } else { 0.002 };
        for (i, w) in want.into_iter().enumerate() { near(y[7200 + 37 * i], w, slack * most) }
    }
    for (knob, hz, volts, over, second, third) in [
        (0.52, 1000.0, 0.146, 0.9239, -30.8, -34.1),
        (0.6, 1000.0, 0.678, 0.9234, -30.6, -33.2),
        (0.8, 1000.0, 1.967, 0.9209, -30.7, -32.9),
        (1.0, 1000.0, 3.240, 0.9163, -30.9, -32.8),
        (0.6, 100.0, 0.677, 0.9237, -31.3, -33.8),
        (0.6, 5000.0, 0.680, 0.9220, -28.1, -31.0),
        (1.0, 5000.0, 3.303, 0.9146, -28.4, -30.6),
        (0.6, 10000.0, 0.680, 0.9203, -25.9, -29.1),
        (1.0, 10000.0, 3.374, 0.9124, -26.2, -28.9),
        (0.52, 10000.0, 0.113, 0.9211, -26.4, -30.6),
        (1.0, 15000.0, 3.442, 0.9102, -26.0, -30.9),
    ] {
        let mut f = HighPass::new(SR);
        f.sing(knob);
        let y: Wave = (0..96_000).map(|_| HighPass::PASS * f.next(0.0, hz / HighPass::TUNE, knob)).skip(48_000).collect();
        // whole cycles, or the first harmonic leaks into the others
        let cycle = SR / hertz(&y);
        let y = &y[..((y.len() as f32 / cycle - 1.0).floor() * cycle).round() as usize];
        let mean = y.iter().sum::<f32>() / y.len() as f32;
        let y: Wave = y.iter().map(|y| y - mean).collect();
        let (rms, heard) = ((y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32).sqrt(), hertz(&y));
        let whole = part(&y, 0, heard).0;
        let harmonic = |n: f32| db(part(&y, 0, n * heard).0 / whole);
        near(rms / volts, 1.0, 0.015);
        near(heard / hz, over, if hz > 10e3 { 0.005 } else { 0.0015 });
        println!("high {knob} at {hz}: {rms:.3} V, {:.4}, {:.1}, {:.1}", heard / hz, harmonic(2.0), harmonic(3.0));
        // above 10 kHz they are far beyond hearing, and near half the sample rate
        if hz > 10e3 { continue }
        near(harmonic(2.0), second, 1.5);
        near(harmonic(3.0), third, 2.0);
    }
    // the open pass band loses nothing at the top
    for (hz, want) in [(10e3, -0.009), (15e3, -0.027), (20e3, -0.051)] {
        let mut f = HighPass::new(SR);
        let (gain, _) = gain(0.3, hz, |x| f.next(x, 100.0, 0.0));
        println!("high, {hz} Hz: {gain:.3} dB");
        near(gain, want, 0.05);
    }
}

#[test]
fn a_band_is_two_filters_and_every_other_one_is_turned_over() {
    let mut b = Bank::new(SR);
    for i in 0..8 {
        let hz = 62.5 * (1 << i) as f32;
        let mut at = |hz: f32| { b.reset(); gain(0.5, hz, |x| b.band(i, x)) };
        let (middle, over) = at(hz);
        near(middle, 0.0, 1.2);
        assert_eq!(over, i % 2 == 1, "band {i}");
        // 16 dB down an octave away and 12 dB more for each one after
        near(at(0.5 * hz).0, -16.0, 1.6);
        near(at(0.125 * hz).0 - at(0.25 * hz).0, -12.6, 0.6);
    }
}

/// Against `scripts/synthi_ring_circuit.py`.
#[test]
fn a_ring_modulator_is_its_circuit() {
    for (a, ha, b, hb, want) in [
        (0.2, 1000.0, 0.2, 300.0, [0.0001, 0.1346, -0.2976, 0.2039, -0.0180, 0.0648, -0.2590, 0.2629, -0.0659]),
        (1.0, 1000.0, 1.0, 300.0, [-0.0005, 2.7423, -4.7155, 3.7237, -0.4261, 1.4671, -4.3919, 4.4150, -1.4797]),
        (3.0, 1000.0, 3.0, 300.0, [0.0630, 6.3902, -5.4594, 6.4769, -2.9916, 5.9555, -5.4664, 3.1550, -5.4688]),
        (8.0, 1000.0, 8.0, 300.0, [-0.7095, 7.1067, -4.8506, 7.1129, -4.8623, -1.8636, -4.8550, -4.8441, -4.8332]),
        (1.0, 100.0, 2.0, 5000.0, [-0.0030, -1.9490, -3.7037, -4.5345, -5.0091, -5.2343, -3.8683, 0.6578, 4.5360]),
        (0.0, 1000.0, 2.0, 300.0, [0.0009, -0.0060, -0.0072, -0.0071, -0.0016, 0.0055, -0.0024, -0.0000, 0.0046]),
        (2.0, 1000.0, 0.0, 300.0, [-0.0002, 0.0046, -0.0030, 0.0063, -0.0026, -0.0037, 0.0058, -0.0028, 0.0051]),
    ] {
        let mut r = Ring::new(SR);
        let y: Wave = sine(a, ha, 0.08).iter().zip(sine(b, hb, 0.08)).map(|(a, b)| r.next([*a, b]) / Ring::LOUD).collect();
        let most = want.iter().fold(0.0f32, |m, w: &f32| m.max(w.abs()));
        for (i, w) in want.into_iter().enumerate() { near(y[7200 + 37 * i], w, 0.0005 + 0.0015 * most) }
    }
    // the sum in volts, and in decibels below it: A, B, 3A + B and A + 3B
    for (a, b, sum, below) in [
        (0.05, 0.05, 0.0095, [-30.6, -30.5, -70.5, -88.5]),
        (0.4, 0.4, 0.5745, [-48.7, -49.0, -34.8, -51.6]),
        (1.0, 1.0, 2.6830, [-57.4, -58.1, -20.9, -30.6]),
        (3.0, 3.0, 4.1769, [-18.2, -15.3, -11.2, -8.4]),
        (0.05, 3.0, 0.2189, [-18.1, 9.5, -57.5, -8.7]),
        (3.0, 0.05, 0.1943, [-30.6, -60.9, -11.7, -88.2]),
        (5.0, 5.0, 2.9770, [-2.7, -0.5, -10.1, -3.9]),
    ] {
        let mut r = Ring::new(SR);
        let y: Wave = sine(a, 1000.0, 0.3).iter().zip(sine(b, 300.0, 0.3)).map(|(a, b)| r.next([*a, b]) / Ring::LOUD).skip(28_800 - 9600).collect();
        let whole = part(&y, 0, 1300.0).0;
        near(whole / sum, 1.0, 0.01);
        for (hz, want) in [1000.0, 300.0, 3300.0, 1900.0].into_iter().zip(below) {
            let got = db(part(&y, 0, hz).0 / whole);
            println!("A {a}, B {b}: {hz} Hz {got:.1} dB for {want}");
            if want > -65.0 { near(got, want, 0.5) } else { assert!(got < -65.0) }
        }
    }
    // a steady voltage at B doesn't pass: only what the trimmers leave of A, and its octave
    let mut r = Ring::new(SR);
    let last = sine(0.5, 1000.0, 2.0).iter().map(|x| r.next([*x, 1.0])).skip(180_000).fold(0f32, |m, y| m.max(y.abs()));
    assert!(last < 2e-3, "{last}");
}

#[test]
fn the_tone_networks_are_even_in_the_middle_and_take_one_half_at_each_end() {
    let (channel, noise, lift) = (ToneParts::new(SR, 1e9, 1.70), ToneParts::new(SR, 10e3, 2.24), Lift::pole(SR));
    let out = |knob: f32, hz: f32| { let (mut t, mut l) = (Tone::default(), Lift::default()); gain(0.5, hz, |x| l.next(t.next(x, knob, &channel), lift)).0 };
    for hz in [31.0, 100.0, 300.0, 1000.0, 4000.0, 8000.0] { near(out(0.5, hz), 0.0, 0.9) }
    // decibels of the network and its amplifier at the drawing's values, against 9.2 in the middle
    for (knob, hz, want) in [(0.0, 100.0, 11.6), (0.0, 1000.0, 6.2), (0.0, 4000.0, -7.3), (0.25, 100.0, 11.0), (0.25, 4000.0, 7.3), (0.75, 100.0, 7.5), (0.75, 4000.0, 10.3), (1.0, 100.0, -10.0), (1.0, 1000.0, 5.9), (1.0, 4000.0, 9.3)] {
        near(out(knob, hz), want - 9.2, 1.1);
    }
    let hiss = |knob: f32, hz: f32| { let mut t = Tone::default(); gain(0.5, hz, |x| t.next(x, knob, &noise)).0 };
    for (knob, hz, want) in [(0.5, 100.0, -6.9), (0.5, 8000.0, -8.6), (0.0, 100.0, -5.6), (0.0, 4000.0, -24.0), (1.0, 300.0, -17.1)] { near(hiss(knob, hz), want + 7.0, 0.6) }
}

#[test]
fn a_follower_takes_the_logarithm_first() {
    let steady = |level: f32| { let mut f = Follower::new(48_000.0); sine(level, 2000.0, 1.0).into_iter().map(|x| f.next(x)).last().unwrap() };
    assert_eq!(steady(0.0), 0.0);
    near(steady(1.0) - steady(0.5), 1.0, 0.02);
    near(steady(1.0), (256.0 * 2.0 / PI).log2(), 0.05);
    // half the time full and half the time at a hundredth: the mean of the decibels, which is far below the mean of the level
    let mut f = Follower::new(48_000.0);
    let y: Wave = sine(1.0, 4000.0, 2.0).into_iter().enumerate().map(|(i, x)| f.next(if i / 48 % 2 == 0 { x } else { 0.02 * x })).collect();
    let mean = y[96_000..].iter().sum::<f32>() / 96_000.0;
    near(mean, steady(1.0) - 0.5 * 50f32.log2(), 0.3);
}

#[test]
fn a_channel_in_the_middle_gives_each_side_three_quarters() {
    near(pan(0.0), 0.0, 1e-6);
    near(pan(0.5), 0.75, 1e-6);
    near(pan(1.0), 1.0, 1e-6);
}
