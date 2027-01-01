//! The filter from the VCS3's parts, in `synth_dsp::matrix_filter`: EMS's drawing "Filter", board B. notes/gride71.md says what is assumed.
//!
//! RESPONSE runs from 0 to -9 V, of which half reaches the transistor. It shuts more and more over the lower two thirds of the knob, so the pass band, 21 dB above what goes
//! in at first, sinks all the way, until the filter sings from about 6.

use crate::filter_code;
use synth_dsp::{made::Made, matrix_filter::{MatrixFilter, Parts}};

static PARTS: Parts = Parts {
    minus: 9.0,
    split: [8.2e3, 2.2e3],
    back: 100e-6,
    gate: [220e3, 220e3],
    knob: [0.0, -9.0],
    fet: (4.5e-3, 3.0),
    n_channel: true,
    shut: 0.65,
    first: [15e3, 68e3, 10e3],
    carries: 0.22e-3,
    last: 200.0,
    // the level knob
    load: 5e3,
    // R288, a megohm from the input pair's emitters to earth
    past: 1e6,
    tune: Filter::TUNE,
    written: filter_code::WRITTEN,
};

#[derive(Clone)]
pub struct Filter(MatrixFilter);

impl Filter {
    /// So that it sings middle C with its dial at 5.
    pub const TUNE: f32 = 1.0 / 0.9232;
    /// What a pin's 2.7 k leaves of a row's volts at the filter's input.
    pub const PIN: f32 = 10.2 / 12.9;

    pub fn new(sample_rate: f32) -> Self {
        static MADE: Made<MatrixFilter> = Made::new();
        Self(MADE.at(sample_rate, || MatrixFilter::new(&PARTS, sample_rate)))
    }
    /// As it is after it has been left alone with these settings.
    pub fn settle(&mut self, hz: f32, knob: f32) {
        self.0.settle(hz, knob);
    }
    /// As a new one, which `settle` has to follow.
    pub fn renew(&mut self) { self.0.renew() }
    /// Volts at its input and at the top of its level knob. `knob`: RESPONSE, 0..1. Run it oversampled.
    #[inline]
    pub fn next(&mut self, x: f32, hz: f32, knob: f32) -> f32 {
        self.0.next(x, hz, knob)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;
    const SR: f32 = 96000.0;

    /// After a reset a copy is as a new one after its own, and it is as one that came to rest by itself at odd rates too.
    #[test]
    fn copies_start_anew_and_at_odd_rates() {
        let alone = |sr: f32| Filter(MatrixFilter::new(&PARTS, sr));
        let play = |f: &mut Filter| -> Vec<f32> {
            let mut noise = synth_dsp::Noise::new(7);
            f.settle(300.0, 0.6);
            (0..3000).map(|i| f.next(5.0 * noise.next(), 200.0 + i as f32, 0.6)).collect()
        };
        for sr in [2e3, 22.05e3, 96001.5, 1.536e6] {
            let (mut a, mut b) = (alone(sr), Filter::new(sr));
            assert!(play(&mut a) == play(&mut b), "{sr}");
            a.renew();
            b.renew();
            assert!(play(&mut a) == play(&mut b) && play(&mut Filter::new(sr)) == play(&mut alone(sr)), "{sr} after a reset");
        }
    }
    /// A copy is as one that came to rest by itself.
    #[test]
    fn copies_are_fresh() {
        synth_dsp::bench::copies_are_fresh(&[88.2e3, 96e3, 192e3], |sr| Filter(MatrixFilter::new(&PARTS, sr)), Filter::new, |f| {
            let mut noise = synth_dsp::Noise::new(7);
            (0..5000).map(|i| f.next(5.0 * noise.next(), 200.0 + i as f32, 0.6)).collect()
        });
    }
    /// `WRITE=1` writes it anew.
    #[test]
    fn the_code_is_the_circuits() {
        let code = format!("//! Made by `the_code_is_the_circuits` in `filter.rs`: change that instead.\nuse synth_dsp::steps::{{Written, sums::*}};\n\n{}", MatrixFilter::code(&PARTS, 96e3).0);
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/filter_code.rs");
        if std::env::var_os("WRITE").is_some() { return std::fs::write(path, code).unwrap() }
        assert!(code == std::fs::read_to_string(path).unwrap().replace('\r', ""), "run this test with WRITE=1");
        for sr in [44.1e3, 48e3, 88.2e3, 96e3, 176.4e3, 192e3] { assert!(MatrixFilter::code(&PARTS, 2.0 * sr).1, "{sr} Hz") }
    }
    /// Written code says which divisor to take next, and one that is good in the whole circuit may be next to nothing when a part is out.
    #[test]
    fn a_part_taken_out_is_solved_as_well_as_without_the_code() {
        for resistor in [8, 9, 12] {
            let (missed, off) = MatrixFilter::without(&PARTS, resistor, SR);
            assert!(missed[0] <= missed[1] && off < 1e-5, "resistor {resistor}: {missed:?} missed, off by {off} V");
        }
    }
    /// Hertz and volts of what sings, and how loud its second and third harmonics are beside it, in dB.
    fn sung(knob: f32, cutoff: f32) -> [f32; 4] {
        let mut f = Filter::new(SR);
        f.settle(cutoff / Filter::TUNE, knob);
        f.next(0.01, cutoff / Filter::TUNE, knob);
        let y: Vec<f32> = (0..(SR * 600.0 / cutoff) as usize).map(|_| f.next(0.0, cutoff / Filter::TUNE, knob)).collect();
        assert_eq!(f.0.missed(), 0);
        let y = &y[y.len() / 2..];
        let mean = y.iter().sum::<f32>() / y.len() as f32;
        let y: Vec<f32> = y.iter().map(|y| y - mean).collect();
        let ups: Vec<f32> = y.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, w)| i as f32 - w[0] / (w[1] - w[0])).collect();
        let (first, last) = (ups[0], ups[ups.len() - 1]);
        let hz = (ups.len() - 1) as f32 * SR / (last - first);
        // whole periods only
        let y = &y[first as usize..last as usize];
        let rms = (y.iter().map(|y| y * y).sum::<f32>() / y.len() as f32).sqrt();
        let part = |n: f64| {
            let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, c) = (TAU * n * hz as f64 * i as f64 / SR as f64).sin_cos(); (a + *y as f64 * s, b + *y as f64 * c) });
            a.hypot(b)
        };
        let over = |n| 20.0 * (part(n) / part(1.0)).log10() as f32;
        [hz, rms, over(2.0), over(3.0)]
    }
    fn peak_after_a_kick(knob: f32) -> f32 {
        let mut f = Filter::new(SR);
        f.settle(1000.0, knob);
        f.next(0.01, 1000.0, knob);
        let y: Vec<f32> = (0..192_000).map(|_| f.next(0.0, 1000.0, knob)).skip(182_400).collect();
        y.iter().copied().fold(f32::MIN, f32::max) - y.iter().copied().fold(f32::MAX, f32::min)
    }
    #[track_caller]
    fn near(got: f32, want: f32, slack: f32) {
        assert!((got - want).abs() <= slack, "{got} for {want}");
    }

    /// Against `scripts/vcs3_filter_circuit.py`: every 37th sample from the 7,200th of a sine from rest.
    #[test]
    fn the_filter_is_its_circuit() {
        for (knob, level, hz, cutoff, slack, want) in [
            (0.0, 0.3, 100.0, 1000.0, 0.005, [0.7817, 0.0137, -0.7478, -1.4677, -2.1144, -2.6584, -3.0716, -3.3263, -3.3957]),
            (0.0, 0.3, 1000.0, 1000.0, 0.005, [0.0197, -0.4106, 0.4505, -0.4133, 0.0769, 0.2109, -0.5333, 0.4307, -0.2270]),
            (0.3, 3.0, 500.0, 1000.0, 0.005, [2.1855, 2.3808, 0.4317, -1.5737, -1.0164, 1.6519, 2.5979, 0.8000, -1.2603]),
            (0.5, 0.3, 1000.0, 1000.0, 0.005, [0.1230, -0.4143, 0.5892, -0.3720, 0.1437, 0.3314, -0.5418, 0.5633, -0.1528]),
            // it rings for long here, and the least difference grows with it
            (0.6, 0.3, 200.0, 1000.0, 0.05, [0.5612, -0.2200, 0.3209, 0.9494, -0.1875, 0.7161, 0.5247, -0.6771, 0.1772]),
            (0.6, 3.0, 500.0, 1000.0, 0.005, [2.4776, 1.5666, -0.3443, -1.9625, -0.5088, 2.2323, 1.8826, 0.0133, -1.7938]),
            (0.6, 0.3, 100.0, 100.0, 0.005, [0.1614, 0.3650, 0.5398, 0.6723, 0.7573, 0.7960, 0.7929, 0.7542, 0.6858]),
        ] {
            let mut f = Filter::new(SR);
            f.settle(cutoff / Filter::TUNE, knob);
            let y: Vec<f32> = (0..7680).map(|i| f.next(level * (TAU * hz as f64 * i as f64 / SR as f64).sin() as f32, cutoff / Filter::TUNE, knob)).collect();
            let most = want.iter().fold(0.0f32, |m, w: &f32| m.max(w.abs()));
            for (i, w) in want.into_iter().enumerate() { near(y[7200 + 37 * i], w, slack * most) }
        }
        // how far it goes, with 8 V in
        let mut f = Filter::new(SR);
        f.settle(1000.0 / Filter::TUNE, 0.0);
        let y: Vec<f32> = (0..5760).map(|i| f.next(8.0 * (TAU * 100.0 * i as f64 / SR as f64).sin() as f32, 1000.0 / Filter::TUNE, 0.0)).skip(3840).collect();
        near(y.iter().copied().fold(0.0, f32::min), -5.94, 0.05);
        near(y.iter().copied().fold(0.0, f32::max), 7.43, 0.05);
        // from 20 to 1000 Hz in 20 ms, from 5 ms on, with nothing played: what the ladder holds comes out
        let mut f = Filter::new(SR);
        f.settle(20.0 / Filter::TUNE, 0.3);
        for _ in 0..200_000 { f.next(0.0, 20.0 / Filter::TUNE, 0.3); }
        let y: Vec<f32> = (0..5000).map(|i| f.next(0.0, 20.0 * 50f32.powf(((i as f32 / SR - 0.005) / 0.02).clamp(0.0, 1.0)) / Filter::TUNE, 0.3)).collect();
        for (i, w) in [-0.2103, -0.3475, -0.1176, -0.1152, -0.0931, -0.0792, -0.0668, -0.0557, -0.0458].into_iter().enumerate() { println!("{} {w}", y[960 + 480 * i]); near(y[960 + 480 * i], w, 0.015) }
    }
    /// Against the same script.
    #[test]
    fn it_sings_as_its_circuit() {
        for (knob, cutoff, over, volts, second, third) in [
            (0.575, 1000.0, 0.9431, 0.277, -29.5, -54.3), (0.6, 1000.0, 0.9246, 0.446, -24.5, -45.7), (0.65, 1000.0, 0.8972, 0.578, -20.8, -40.6), (0.7, 1000.0, 0.8940, 0.588, -20.6, -40.3), (1.0, 1000.0, 0.8940, 0.588, -20.6, -40.3),
            // R288 gives the ladder a little current of its own, which counts most at low notes
            (1.0, 100.0, 0.9968, 0.568, -19.9, -41.6), (1.0, 5000.0, 0.8914, 0.586, -21.1, -39.4),
        ] {
            let [hz, rms, two, three] = sung(knob, cutoff);
            println!("{knob} at {cutoff}: {rms:.3} V, {:.4}, {two:.1}, {three:.1}", hz / cutoff);
            near(hz / cutoff, over, if cutoff > 1000.0 { 0.006 } else { 0.002 });
            near(rms / volts, 1.0, 0.01);
            near(two, second, 0.7);
            near(three, third, 1.5);
        }
        assert!(peak_after_a_kick(0.56) < 1e-3, "it sings before its time");
        // high notes a little apart don't fall on the same whole sample
        near(sung(1.0, 5040.0)[0] / sung(1.0, 5000.0)[0], 1.008, 0.001);
    }
    #[test]
    fn it_settles_at_rest() {
        for (hz, knob, slack) in [(16.0, 0.3, 0.002), (33.0, 1.0, 0.002), (261.0, 0.5, 0.002), (3000.0, 0.0, 0.002), (3000.0, 0.55, 0.002)] {
            let mut f = Filter::new(SR);
            f.settle(hz, knob);
            let most = (0..960).map(|_| f.next(0.0, hz, knob).abs()).fold(0.0, f32::max);
            assert!(most < slack, "{hz} Hz, RESPONSE at {knob}: {most} V");
        }
    }
}
