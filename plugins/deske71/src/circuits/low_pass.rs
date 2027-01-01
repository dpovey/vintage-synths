//! Filters 1 to 4 from their parts, in `synth_dsp::matrix_filter`. Their sheet, 32/00/1, is missing: the parts are those of the board's layout, 33/00, connected
//! as in the VCS3's filter. notes/deske71.md says what is assumed.
//!
//! RESPONSE runs from -12 V to +12 V and only a positive voltage shuts the transistor, so the lower half of the knob does little: there the gate conducts, and the
//! transistor takes a bit more of the feedback away. From the middle on the pass band sinks, and a little past the middle the filter sings.

use super::low_pass_code;
use synth_dsp::{made::Made, matrix_filter::{MatrixFilter, Parts}};

static PARTS: Parts = Parts {
    minus: 12.0,
    split: [8.2e3, 220.0],
    back: 80e-6,
    gate: [220e3, 47e3],
    knob: [-12.0, 12.0],
    fet: (4.5e-3, 3.0),
    n_channel: false,
    shut: 0.5,
    // the last is trimmer PR12, where singing is as pure as the specification says
    first: [10e3, 47e3, 2e3],
    carries: 0.35e-3,
    last: 400.0,
    // the trimmer of the level's modulator
    load: 10e3,
    past: 0.0,
    // a semitone below where singing begins
    tune: LowPass::TUNE,
    written: low_pass_code::WRITTEN,
};

#[derive(Clone)]
pub struct LowPass(MatrixFilter);

impl LowPass {
    /// The pass band where RESPONSE begins to matter, a little before its middle, which is brought to 1: it goes from 2.9 at 0 to 1.6 in the middle.
    pub const PASS: f32 = 1.995;
    pub const TUNE: f32 = 1.0 / 0.9389;

    pub fn new(sample_rate: f32) -> Self {
        static MADE: Made<MatrixFilter> = Made::new();
        Self(MADE.at(sample_rate, || MatrixFilter::new(&PARTS, sample_rate)))
    }
    pub fn settle(&mut self, hz: f32, knob: f32) {
        self.0.settle(hz, knob);
    }
    /// As a new one, which `settle` has to follow.
    pub fn renew(&mut self) { self.0.renew() }
    #[inline]
    pub fn next(&mut self, x: f32, hz: f32, knob: f32) -> f32 {
        self.0.next(x, hz, knob) / Self::PASS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// After a reset a copy is as a new one after its own, and it is as one that came to rest by itself at odd rates too.
    #[test]
    fn copies_start_anew_and_at_odd_rates() {
        let alone = |sr: f32| LowPass(MatrixFilter::new(&PARTS, sr));
        let play = |f: &mut LowPass| -> Vec<f32> {
            let mut noise = synth_dsp::Noise::new(7);
            f.settle(300.0, 0.6);
            (0..3000).map(|i| f.next(5.0 * noise.next(), 200.0 + i as f32, 0.6)).collect()
        };
        for sr in [2e3, 22.05e3, 96001.5, 1.536e6] {
            let (mut a, mut b) = (alone(sr), LowPass::new(sr));
            assert!(play(&mut a) == play(&mut b), "{sr}");
            a.renew();
            b.renew();
            assert!(play(&mut a) == play(&mut b) && play(&mut LowPass::new(sr)) == play(&mut alone(sr)), "{sr} after a reset");
        }
    }
    /// A copy is as one that came to rest by itself.
    #[test]
    fn copies_are_fresh() {
        synth_dsp::bench::copies_are_fresh(&[88.2e3, 96e3, 192e3], |sr| LowPass(MatrixFilter::new(&PARTS, sr)), LowPass::new, |f| {
            let mut noise = synth_dsp::Noise::new(7);
            (0..5000).map(|i| f.next(5.0 * noise.next(), 200.0 + i as f32, 0.6)).collect()
        });
    }
    /// `WRITE=1` writes it anew.
    #[test]
    fn the_code_is_the_circuits() {
        let code = format!("//! Made by `the_code_is_the_circuits` in `low_pass.rs`: change that instead.\nuse synth_dsp::steps::{{Written, sums::*}};\n\n{}", MatrixFilter::code(&PARTS, 96e3).0);
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/circuits/low_pass_code.rs");
        if std::env::var_os("WRITE").is_some() { return std::fs::write(path, code).unwrap() }
        assert!(code == std::fs::read_to_string(path).unwrap().replace('\r', ""), "run this test with WRITE=1");
        for sr in [44.1e3, 48e3, 88.2e3, 96e3, 176.4e3, 192e3] { assert!(MatrixFilter::code(&PARTS, 2.0 * sr).1, "{sr} Hz") }
    }
    /// Written code says which divisor to take next, and one that is good in the whole circuit may be next to nothing when a part is out.
    #[test]
    fn a_part_taken_out_is_solved_as_well_as_without_the_code() {
        for resistor in [8, 9, 12] {
            let (missed, off) = MatrixFilter::without(&PARTS, resistor, 96e3);
            assert!(missed[0] <= missed[1] && off < 1e-5, "resistor {resistor}: {missed:?} missed, off by {off} V");
        }
    }
    /// It starts where it stays.
    #[test]
    fn it_settles_at_rest() {
        for sr in [88.2e3, 96e3, 192e3] {
            let mut f = LowPass::new(sr);
            for (hz, knob) in [(1.0, 0.0), (5.0, 0.3), (30.0, 0.5), (1000.0, 0.3), (5000.0, 0.3), (20e3, 0.3), (20e3, 0.0)] {
                f.settle(hz, knob);
                let most = (0..2000).fold(0.0f32, |m, _| m.max(f.next(0.0, hz, knob).abs()));
                assert!(most < 0.02, "{sr} {hz} {knob}: {most} V");
            }
        }
    }
    /// Whatever the knobs do, every sample is solved.
    #[test]
    fn nothing_is_missed() {
        for sr in [88.2e3, 96e3, 384e3] {
            let (mut f, mut noise) = (LowPass::new(sr), synth_dsp::Noise::new(5));
            let mut most = 0.0f32;
            for i in 0..200_000 {
                let slow = |every: usize| (i / every) as f32 * 0.618 % 1.0;
                // jumps at once, which the synth's slews don't let through, and up to the matrix's 15 V
                let y = f.next(15.0 * slow(9000) * noise.next(), 20_171f32.powf(slow(1700)), slow(2300));
                most = most.max(y.abs());
            }
            assert!(f.0.missed() == 0 && most > 1.0 && most < 12.0, "{} missed, {most} V", f.0.missed());
        }
    }
}
