//! From the filter to the OUTPUT socket: the BA662A, whose gain is a current, VOLUME, and the two transistors of the mixer.

use super::{amplifier_code, amplifier_s, VT, halves};
use synth_dsp::{
    solver::{In, Which},
    steps::Steps,
    taper::audio_taper,
};

#[derive(Clone)]
pub struct Amplifier {
    pub steps: Steps<1>,
    volume: [Which; 2],
    /// VOLUME's track, in ohms.
    ohms: f64,
    knob: f32,
}

impl Amplifier {
    /// It allocates.
    pub fn new(sample_rate: f64) -> Self {
        let [_, list] = amplifier_s();
        let mut b = list.board();
        let chip = list.take("IC15b").ends.clone();
        let [out, buffer] = [chip[0], chip[1]].map(|n| b.at(n));
        b.c.amplifier(out, buffer, buffer);
        let (volume, ohms) = list.divider(&mut b, "VR8", "A");
        b.leak("vr8", "gnd", 1e10);
        // without it nothing slows the loop of the two; the smallest that their junctions have
        b.stray("c34", "gnd", 10e-12);
        let line = b.volts(list.edge("LINE"));
        list.place(&mut b, &[]);
        let knob = 0.5;
        let sizes = halves(ohms, audio_taper(knob) as f64);
        let steps = b.rested(amplifier_code::WRITTEN, &[(In::Amps(out), 0.0)], &[line], &[(volume[0], sizes[0]), (volume[1], sizes[1])], sample_rate);
        Self { steps, volume, ohms, knob }
    }
    /// Volts at the socket, for the volts across the BA662A's inputs and the amperes into its control pin.
    #[inline]
    pub fn next(&mut self, volts: f64, amperes: f64, volume: f32) -> f64 {
        if volume != self.knob {
            for (which, x) in self.volume.into_iter().zip(halves(self.ohms, audio_taper(volume) as f64)) { self.steps.size(which, 0, x) }
            self.knob = volume;
        }
        self.steps.input(2, 0, amperes * (0.5 * volts / VT).tanh());
        self.steps.process();
        self.steps.output(0)[0]
    }
}
