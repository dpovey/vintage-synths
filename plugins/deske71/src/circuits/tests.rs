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

/// Half a second of the low-pass filter by itself, once it sings steadily.
fn sung(knob: f32, hz: f32) -> Wave {
    let (mut f, mut hiss) = (LowPass::default(), synth_dsp::Noise::new(1));
    (0..240_000).map(|_| f.next(2e-5 * hiss.next(), hz, LowPass::feedback(knob), LowPass::holds(SR), SR)).skip(192_000).collect()
}
fn hertz(y: &[f32]) -> f32 {
    let ups: Vec<f32> = y.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, w)| i as f32 - w[0] / (w[1] - w[0])).collect();
    (ups.len() - 1) as f32 * SR / (ups[ups.len() - 1] - ups[0])
}
#[test]
fn the_low_pass_filter_does_as_its_circuit() {
    let holds = LowPass::holds(SR);
    let cutoff = 1000.0;
    // knob, volts in, hertz in, decibels out: the pass band and the skirt, the lower half of the knob doing nothing, the pass band sinking, and loud sounds
    for (knob, level, hz, want) in [
        (0.0, 0.3, 50.0, 6.0), (0.0, 0.3, 500.0, 10.0), (0.0, 0.3, 1000.0, 6.8), (0.0, 0.3, 2000.0, -12.0), (0.0, 0.3, 4000.0, -30.4),
        (0.3, 0.3, 500.0, 9.9), (0.3, 0.3, 1000.0, 6.8), (0.5, 0.3, 50.0, 4.4), (0.5, 0.3, 1000.0, 8.6), (0.525, 0.3, 50.0, 3.0), (0.525, 0.3, 1000.0, 10.8),
        (0.54, 0.3, 50.0, 2.0), (0.54, 0.3, 1000.0, 12.5), (0.55, 0.3, 50.0, 1.2), (0.55, 0.3, 1000.0, 13.8), (0.55, 0.3, 4000.0, -30.4),
        (0.2, 1.0, 1000.0, 4.2), (0.2, 2.0, 1000.0, 0.7), (0.2, 4.0, 1000.0, -4.1), (0.2, 4.0, 500.0, 5.7), (0.54, 3.0, 500.0, 5.4),
    ] {
        let mut f = LowPass::default();
        let got = gain(level, hz, |x| f.next(x, cutoff / LowPass::TUNE, LowPass::feedback(knob), holds, SR)).0 + db(LowPass::PASS);
        near(got, want, 0.4);
    }
    // where the amplifier gives out, on either side: the sheet's circuit reaches these volts
    let mut f = LowPass::default();
    let y: Wave = sine(5.0, 100.0, 2.0).into_iter().map(|x| LowPass::PASS * f.next(x, cutoff / LowPass::TUNE, LowPass::feedback(0.0), holds, SR)).skip(144_000).collect();
    near(y.iter().copied().fold(0.0, f32::min), -10.15, 0.4);
    near(y.iter().copied().fold(0.0, f32::max), 8.74, 0.4);
    // it begins to sing between 5.5 and 5.6, louder and lower up to 6.5, and from there on nothing changes: volts, hertz of the cutoff, the harmonics
    for (knob, hz, volts, over, second, third, slack) in [
        (0.575, 1000.0, 1.324, 0.978, -40.6, -43.9, 0.005), (0.6, 1000.0, 1.821, 0.960, -35.9, -37.3, 0.005), (0.7, 1000.0, 2.094, 0.942, -33.9, -32.6, 0.005),
        (1.0, 1000.0, 2.094, 0.942, -33.9, -32.6, 0.005), (1.0, 100.0, 2.094, 0.942, -33.9, -32.6, 0.001), (1.0, 5000.0, 2.094, 0.942, -33.9, -32.6, 0.02),
    ] {
        let y = sung(knob, hz / LowPass::TUNE);
        let rms = (y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32).sqrt() * LowPass::PASS;
        let heard = hertz(&y);
        let whole = part(&y, 0, heard).0;
        near(rms / volts, 1.0, 0.03);
        near(heard / hz, over, slack);
        near(db(part(&y, 0, 2.0 * heard).0 / whole), second, 2.0);
        near(db(part(&y, 0, 3.0 * heard).0 / whole), third, 2.5);
    }
    assert!(sung(0.55, 1000.0).iter().all(|y| y.abs() < 0.01), "it sings before its time");
    // the pair switches over between two samples: high notes a little apart don't fall on the same one
    let [a, b] = [5000.0, 5040.0].map(|hz| hertz(&sung(1.0, hz)));
    near(b / a, 1.008, 0.001);
}

#[test]
fn the_high_pass_filter_does_as_its_circuit() {
    let through = |knob: f32, level: f32, hz: f32| { let mut f = HighPass::default(); gain(level, hz, |x| f.next(x, 1000.0, knob, SR)) };
    // 12 dB an octave, and no third pole
    near(through(0.0, 0.3, 250.0).0, -24.4, 0.2);
    near(through(0.0, 0.3, 125.0).0, -36.2, 0.3);
    let (open, over) = through(0.0, 0.3, 8000.0);
    near(open, 0.0, 0.3);
    assert!(over, "the pass band is turned over");
    // hardly a peak until the knob is all but in its middle, and there the quiet is lifted more than the loud
    for (knob, level, want) in [(0.0, 0.3, -4.9), (0.25, 0.3, -4.7), (0.4, 0.3, -4.3), (0.45, 1.0, -3.6), (0.48, 0.3, -1.7), (0.48, 1.0, 1.4), (0.5, 0.3, 5.8), (0.5, 1.0, 4.1), (0.52, 0.3, 8.3), (0.52, 1.0, 5.1)] {
        near(through(knob, level, 1000.0).0, want, 0.7);
    }
    // and then it sings, louder the further it is turned
    for (knob, hz, volts) in [(0.52, 1000.0, 0.137), (0.6, 1000.0, 0.62), (0.8, 1000.0, 1.795), (1.0, 1000.0, 2.96), (0.6, 100.0, 0.62), (0.6, 5000.0, 0.62)] {
        let mut f = HighPass::default();
        f.sing(knob);
        let y: Wave = (0..96_000).map(|_| f.next(0.0, hz, knob, SR)).skip(48_000).collect();
        let rms = (y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32).sqrt();
        near(rms / volts, 1.0, 0.05);
        let ups = y.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f32 * 2.0;
        near(ups / hz, 1.0, 0.025);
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

#[test]
fn a_ring_modulator_is_clean_for_longer_at_b_and_passes_nothing_steady() {
    let k = Ring::poles(SR);
    let level = |a: f32, b: f32| {
        let mut r = Ring::default();
        let y: Wave = sine(a, 1000.0, 1.0).iter().zip(sine(b, 300.0, 1.0)).map(|(a, b)| r.next([*a, b], &k).1).collect();
        part(&y, 48_000, 1300.0).0
    };
    let few = level(0.05, 0.05);
    // 1 V already takes 2.4 dB off A and 0.6 dB off B
    near(db(level(1.0, 0.05) / few / 20.0), -2.4, 0.4);
    near(db(level(0.05, 1.0) / few / 20.0), -0.6, 0.2);
    near(db(level(0.05, 2.0) / few / 40.0), -4.2, 0.3);
    near(db(level(0.05, 3.0) / few / 60.0), -7.5, 0.3);
    let mut r = Ring::default();
    let last = sine(0.5, 1000.0, 1.0).iter().map(|x| r.next([*x, 1.0], &k).1).skip(90_000).fold(0f32, |m, y| m.max(y.abs()));
    assert!(last < 1e-3, "{last}");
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
