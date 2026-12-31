//! From the filter to the OUTPUT socket: the BA662A, whose gain is a current, VOLUME, and the two transistors of the mixer.

use super::{amplifier_code, Board, VT, halves};
use synth_dsp::{
    solver::{In, Which},
    steps::Steps,
    taper::audio_taper,
};

#[derive(Clone)]
pub struct Amplifier {
    pub steps: Steps<1>,
    volume: [Which; 2],
    knob: f32,
}

impl Amplifier {
    /// It allocates.
    pub fn new(sample_rate: f64) -> Self {
        let mut b = Board::new();
        let out = b.at("ba662");
        b.r("ba662", "r127", 47e3); // R127
        b.r("r127", "bias", 22e3); // R129
        b.r("ba662", "bias", 220e3); // R128
        b.r("bias", "+5.3", 2.2e3); // R162
        b.c("bias", "gnd", 10e-6); // C40
        let buffer = b.at("buffer");
        b.c.amplifier(out, buffer, buffer);
        b.c("buffer", "vr8", 1e-6); // C38
        let volume = b.pot("vr8", "wiper", "gnd");
        b.r("vr8", "gnd", 1e10);
        b.r("wiper", "r155", 47e3); // R155
        b.c("sum", "r155", 1e-6); // C59
        b.npn("c34", "b34", "sum"); // Q34
        b.r("b34", "+5.3", 10e3); // R157
        b.c("b34", "gnd", 10e-6); // C52
        b.r("rail", "c34", 100e3); // R154
        b.r("c34", "b33", 10e3); // R158
        b.pnp("mixed", "b33", "rail"); // Q33
        b.r("mixed", "gnd", 10e3); // R160
        b.r("sum", "mixed", 100e3); // R153
        b.r("rail", "+12", 100.0); // R136
        b.c("rail", "gnd", 47e-6); // C53
        // without it nothing slows the loop of the two; the smallest that their junctions have
        b.c("c34", "gnd", 10e-12);
        b.c("mixed", "c56", 1e-6); // C56
        b.r("c56", "line", 1e3); // R161
        b.r("line", "gnd", 100e3); // R165
        let line = b.volts("line");
        let knob = 0.5;
        let sizes = halves(50e3, audio_taper(knob) as f64);
        let steps = b.rested(amplifier_code::WRITTEN, &[(In::Amps(out), 0.0)], &[line], &[(volume[0], sizes[0]), (volume[1], sizes[1])], sample_rate);
        Self { steps, volume, knob }
    }
    /// Volts at the socket, for the volts across the BA662A's inputs and the amperes into its control pin.
    #[inline]
    pub fn next(&mut self, volts: f64, amperes: f64, volume: f32) -> f64 {
        if volume != self.knob {
            for (which, x) in self.volume.into_iter().zip(halves(50e3, audio_taper(volume) as f64)) { self.steps.size(which, 0, x) }
            self.knob = volume;
        }
        self.steps.input(2, 0, amperes * (0.5 * volts / VT).tanh());
        self.steps.process();
        self.steps.output(0)[0]
    }
}
