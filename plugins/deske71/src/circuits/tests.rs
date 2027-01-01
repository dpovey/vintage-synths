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

/// Against `scripts/synthi_shapes_circuit.py`: 24 moments of a cycle, also between the table's rows, and where another oscillator holds the ramp back.
#[test]
fn the_waves_are_their_circuits() {
    let worst = |name: &str, shape: f32, y: &[f32], want: [f32; 24]| {
        let every = y.len() / 24;
        let off = want.iter().enumerate().map(|(i, w)| (y[every / 2 + every * i] - w).abs()).fold(0.0, f32::max);
        println!("{name} at {shape}: {off:.4}");
        off
    };
    for (shape, want) in [
        (-1.0, [0.1130, 0.1050, 0.0962, 0.0866, 0.0761, 0.0644, 0.0513, 0.0364, 0.0192, -0.0009, -0.0251, -0.0537, -0.0568, -0.0259, -0.0010, 0.0194, 0.0365, 0.0513, 0.0643, 0.0759, 0.0863, 0.0958, 0.1045, 0.1126]),
        (-0.97, [0.1609, 0.1525, 0.1433, 0.1332, 0.1220, 0.1095, 0.0954, 0.0792, 0.0603, 0.0377, 0.0100, -0.0240, -0.0277, 0.0091, 0.0377, 0.0605, 0.0794, 0.0954, 0.1094, 0.1218, 0.1329, 0.1429, 0.1520, 0.1605]),
        (-0.6, [0.6039, 0.5892, 0.5715, 0.5505, 0.5247, 0.4914, 0.4452, 0.3731, 0.2443, 0.0535, -0.1613, -0.4058, -0.4298, -0.1679, 0.0536, 0.2461, 0.3735, 0.4452, 0.4911, 0.5242, 0.5498, 0.5706, 0.5882, 0.6033]),
        (-0.25, [0.8673, 0.8380, 0.7972, 0.7364, 0.6312, 0.4548, 0.2421, -0.0105, -0.2936, -0.5561, -0.7695, -0.9471, -0.9625, -0.7755, -0.5562, -0.2898, -0.0063, 0.2434, 0.4546, 0.6291, 0.7339, 0.7949, 0.8358, 0.8661]),
        (0.0, [0.9875, 0.9221, 0.8035, 0.6161, 0.3976, 0.1334, -0.1521, -0.4069, -0.6197, -0.7976, -0.9062, -0.9666, -0.9717, -0.9093, -0.7983, -0.6181, -0.4050, -0.1495, 0.1339, 0.3945, 0.6109, 0.7972, 0.9167, 0.9847]),
        (0.3, [0.9427, 0.7385, 0.4991, 0.2156, -0.0628, -0.2929, -0.4936, -0.6364, -0.7164, -0.7658, -0.8003, -0.8255, -0.8279, -0.8015, -0.7663, -0.7166, -0.6365, -0.4931, -0.2942, -0.0664, 0.2087, 0.4891, 0.7263, 0.9314]),
        (0.7, [0.3557, 0.1113, -0.0996, -0.2643, -0.3582, -0.4140, -0.4520, -0.4806, -0.5033, -0.5219, -0.5376, -0.5506, -0.5519, -0.5382, -0.5221, -0.5033, -0.4807, -0.4523, -0.4147, -0.3601, -0.2689, -0.1085, 0.0976, 0.3382]),
        (0.97, [0.0040, -0.0764, -0.1265, -0.1616, -0.1885, -0.2100, -0.2280, -0.2434, -0.2568, -0.2686, -0.2790, -0.2880, -0.2889, -0.2794, -0.2687, -0.2568, -0.2434, -0.2281, -0.2103, -0.1891, -0.1628, -0.1286, -0.0805, -0.0036]),
        (1.0, [0.0029, -0.0610, -0.1035, -0.1346, -0.1589, -0.1788, -0.1956, -0.2101, -0.2227, -0.2340, -0.2440, -0.2526, -0.2535, -0.2444, -0.2341, -0.2228, -0.2101, -0.1957, -0.1791, -0.1595, -0.1356, -0.1054, -0.0645, -0.0030]),
    ] {
        let mut o = shapes::Sine::new(0.0);
        let k = shapes::Sine::top(SR);
        // 96 samples a cycle, one late
        let y: Wave = (0..960).map(|_| o.next(1000.0 / SR, shape, 0.0, k)[0]).collect();
        assert!(worst("sine", shape, &y[864..], want) < 0.015);
    }
    for (held, waves) in [(0.0, [
        (-1.0, [1.9831, 1.8174, 1.6518, 1.4862, 1.3206, 1.1550, 0.9895, 0.8241, 0.6587, 0.4934, 0.3281, 0.1629, -0.0022, -0.1672, -0.3322, -0.4970, -0.6617, -0.8263, -0.9907, -1.1548, -1.3188, -1.4825, -1.6457, -1.8085]),
        (-0.97, [2.0314, 1.8818, 1.7160, 1.5502, 1.3845, 1.2188, 1.0531, 0.8875, 0.7219, 0.5564, 0.3909, 0.2255, 0.0601, -0.1051, -0.2704, -0.4355, -0.6005, -0.7654, -0.9302, -1.0949, -1.2594, -1.4238, -1.5879, -1.7517]),
        (-0.6, [0.3468, 0.5186, 0.6898, 0.8602, 1.0290, 1.1948, 1.3511, 1.3627, 1.1961, 1.0296, 0.8631, 0.6966, 0.5301, 0.3637, 0.1973, 0.0309, -0.1354, -0.3017, -0.4679, -0.6341, -0.8002, -0.9663, -1.1323, -1.2983]),
        (-0.25, [-0.4607, -0.2883, -0.1160, 0.0559, 0.2274, 0.3984, 0.5685, 0.7372, 0.9032, 1.0614, 1.1139, 0.9473, 0.7804, 0.6136, 0.4467, 0.2800, 0.1132, -0.0535, -0.2202, -0.3868, -0.5534, -0.7200, -0.8864, -1.0529]),
        (0.0, [-0.9140, -0.7412, -0.5685, -0.3960, -0.2237, -0.0518, 0.1197, 0.2906, 0.4606, 0.6290, 0.7941, 0.9486, 0.9373, 0.7702, 0.6032, 0.4362, 0.2692, 0.1023, -0.0647, -0.2315, -0.3983, -0.5651, -0.7319, -0.8985]),
        (0.3, [-1.4652, -1.2916, -1.1181, -0.9447, -0.7715, -0.5985, -0.4256, -0.2531, -0.0810, 0.0905, 0.2613, 0.4306, 0.5973, 0.7566, 0.8216, 0.6548, 0.4875, 0.3203, 0.1530, -0.0141, -0.1813, -0.3484, -0.5154, -0.6824]),
        (0.7, [-2.3878, -2.2113, -2.0349, -1.8585, -1.6822, -1.5059, -1.3297, -1.1537, -0.9777, -0.8019, -0.6264, -0.4511, -0.2761, -0.1017, 0.0721, 0.2447, 0.4153, 0.5812, 0.7236, 0.6072, 0.4385, 0.2698, 0.1011, -0.0674]),
        (0.97, [-2.7207, -2.5408, -2.3609, -2.1810, -2.0012, -1.8213, -1.6416, -1.4619, -1.2822, -1.1026, -0.9231, -0.7437, -0.5643, -0.3851, -0.2061, -0.0272, 0.1515, 0.3299, 0.5079, 0.6855, 0.8624, 1.0382, 1.2122, 1.3823]),
        (1.0, [-2.7199, -2.5399, -2.3600, -2.1801, -2.0002, -1.8203, -1.6405, -1.4607, -1.2810, -1.1013, -0.9217, -0.7422, -0.5627, -0.3834, -0.2042, -0.0251, 0.1538, 0.3326, 0.5110, 0.6891, 0.8667, 1.0437, 1.2196, 1.3939]),
    ]), (-0.3, [
        (-1.0, [1.9583, 1.7429, 1.5276, 1.3123, 1.0971, 0.8820, 0.6670, 0.4521, 0.2372, 0.0226, -0.1920, -0.4064, -0.6205, -0.8345, -1.0481, -1.2614, -1.4743, -1.6865, -1.8978, -2.1077, -2.3149, -2.5152, -2.6621, -2.6589]),
        (-0.97, [2.0206, 1.8072, 1.5916, 1.3762, 1.1608, 0.9454, 0.7302, 0.5150, 0.2999, 0.0849, -0.1299, -0.3447, -0.5593, -0.7737, -0.9879, -1.2019, -1.4155, -1.6289, -1.8417, -2.0539, -2.2652, -2.4750, -2.6823, -2.8829]),
        (-0.6, [0.3726, 0.5957, 0.8177, 1.0374, 1.2513, 1.4116, 1.2045, 0.9880, 0.7715, 0.5551, 0.3387, 0.1224, -0.0938, -0.3100, -0.5261, -0.7421, -0.9580, -1.1738, -1.3895, -1.6051, -1.8205, -2.0358, -2.2509, -2.4657]),
        (-0.25, [-0.4349, -0.2107, 0.0130, 0.2360, 0.4581, 0.6784, 0.8950, 1.0972, 1.0224, 0.8054, 0.5885, 0.3717, 0.1549, -0.0618, -0.2785, -0.4951, -0.7116, -0.9281, -1.1444, -1.3606, -1.5767, -1.7927, -2.0085, -2.2241]),
        (0.0, [-0.8881, -0.6635, -0.4391, -0.2151, 0.0083, 0.2309, 0.4521, 0.6707, 0.8816, 0.9623, 0.7452, 0.5280, 0.3109, 0.0939, -0.1231, -0.3400, -0.5568, -0.7735, -0.9902, -1.2067, -1.4232, -1.6394, -1.8556, -2.0715]),
        (0.3, [-1.4392, -1.2135, -0.9881, -0.7628, -0.5379, -0.3135, -0.0896, 0.1333, 0.3546, 0.5725, 0.7787, 0.7468, 0.5293, 0.3119, 0.0945, -0.1228, -0.3400, -0.5572, -0.7742, -0.9912, -1.2080, -1.4247, -1.6413, -1.8577]),
        (0.7, [-2.3613, -2.1319, -1.9026, -1.6733, -1.4442, -1.2153, -0.9865, -0.7580, -0.5299, -0.3023, -0.0755, 0.1500, 0.3729, 0.5893, 0.7157, 0.4975, 0.2782, 0.0590, -0.1601, -0.3791, -0.5980, -0.8167, -1.0352, -1.2536]),
        (0.97, [-2.6937, -2.4598, -2.2260, -1.9922, -1.7584, -1.5248, -1.2912, -1.0577, -0.8244, -0.5912, -0.3583, -0.1255, 0.1068, 0.3388, 0.5702, 0.8006, 1.0295, 1.2552, 1.4716, 1.5045, 1.2846, 1.0648, 0.8451, 0.6256]),
        (1.0, [-2.6929, -2.4589, -2.2250, -1.9912, -1.7574, -1.5236, -1.2900, -1.0564, -0.8230, -0.5896, -0.3565, -0.1235, 0.1091, 0.3415, 0.5734, 0.8046, 1.0349, 1.2634, 1.4884, 1.7013, 1.6709, 1.4516, 1.2324, 1.0134]),
    ])] {
        for (shape, want) in waves {
            let mut o = synth_dsp::folded::Pair::new(&shapes::TRIANGLE, 0.0);
            let y: Wave = (0..4800).map(|_| o.next(100.0 * (1.0 - held) / SR, shape, 0.5, held)[0]).collect();
            assert!(worst("triangle", shape, &y[3840..], want) < 0.015);
        }
    }
}

/// At a low rate C52's corner lies beyond half of it. The sine must neither grow nor be lost.
#[test]
fn a_sine_is_as_high_at_every_rate() {
    for host in [1234.5678, 8000.0, 9500.0, 10_000.0, 11_025.0, 12_345.678, 16_000.0, 18_500.0, 22_050.0, 48_000.0] {
        let sr = 2.0 * host;
        let (mut o, k) = (shapes::Sine::new(0.0), shapes::Sine::top(sr));
        let y: Wave = (0..8000).map(|_| o.next(20.0 / sr, 0.0, 0.0, k)[0]).collect();
        let top = y[4000..].iter().fold(0.0f32, |m, y| m.max(y.abs()));
        assert!((0.9..1.1).contains(&top), "{top} at a host's {host} Hz");
    }
}
/// What comes back from beyond half the sample rate, against the first harmonic with SHAPE in the middle. At twice the host's rate, as in the voice.
#[test]
fn little_of_the_waves_folds_back() {
    let k = shapes::Sine::top(SR);
    for (hz, most) in [(2093.0, [-200.0, -50.0]), (4187.0, [-200.0, -200.0])] {
        for shape in [-1.0, -0.7, -0.3, 0.0, 0.4, 0.8, 1.0] {
            let (mut a, mut b) = (shapes::Sine::new(0.0), synth_dsp::folded::Pair::new(&shapes::TRIANGLE, 0.0));
            let y: Vec<_> = (0..2 * SR as usize).map(|_| (a.next(hz / SR, shape, 0.0, k)[0], b.next(hz / SR, shape, 0.5, 0.0)[0])).collect();
            let (a, b): (Wave, Wave) = y.into_iter().unzip();
            for (name, y, most) in [("sine", a, most[0]), ("triangle", b, most[1])] {
                let half = (0.5 * SR / hz) as usize;
                let worst = (half + 1..2 * half).map(|n| (SR - n as f32 * hz).abs()).filter(|f| *f < 20e3).map(|f| db(part(&y, SR as usize, f).0)).fold(-200.0, f32::max);
                println!("{name} at {hz} Hz, SHAPE {shape}: {worst:.0} dB");
                assert!(worst < most + 200.0, "{name} at {hz} Hz, SHAPE {shape}: {worst} dB");
            }
        }
    }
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
    near(steady(1.0), (256.0 * std::f32::consts::FRAC_2_PI).log2(), 0.05);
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
