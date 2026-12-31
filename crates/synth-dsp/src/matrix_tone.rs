//! The tone network of EMS's matrix synths: the noise generators' and the output channels' of the Synthi 100 (32/07 and 32/13) and of the VCS3 ("Noise generator", "Output
//! channel amplifiers"), all of the same parts.

/// Three resistors of 2.7 k, two capacitors of 47 nF and a potentiometer of 10 k
/// that shorts its bass half to earth at one end and its treble half at the other. Even in its middle, 12 dB an octave towards the left.
#[derive(Clone)]
pub struct Tone {
    s: [f32; 2],
    knob: f32,
    a: f32,
    b: f32,
    o: f32,
}
/// How a tone network is made up: its capacitors for this rate, what loads it, and what brings its middle to 1.
#[derive(Clone, Copy)]
pub struct ToneParts {
    cap: f32,
    load: f32,
    gain: f32,
}
impl ToneParts {
    const OHMS: f32 = 2.7e3;
    /// `load`: ohms at its output. `gain`: at 1 kHz in the middle.
    pub fn new(sr: f32, load: f32, gain: f32) -> Self {
        Self { cap: 2.0 * 47e-9 * sr * Self::OHMS, load: Self::OHMS / load, gain }
    }
}
impl Default for Tone {
    fn default() -> Self {
        Self { s: [0.0; 2], knob: f32::NAN, a: 0.0, b: 0.0, o: 0.0 }
    }
}
impl Tone {
    #[inline]
    pub fn next(&mut self, x: f32, knob: f32, p: &ToneParts) -> f32 {
        let c = p.cap;
        if knob != self.knob {
            // the potentiometer's last few ohms
            let part = |k: f32| ToneParts::OHMS / (10e3 * k.max(0.0) + 30.0);
            self.knob = knob;
            self.a = 1.0 / (2.0 + part(1.0 - knob) + c);
            self.b = 1.0 / (1.0 + part(knob) + c);
            self.o = 1.0 / (1.0 + c + p.load - self.a - c * c * self.b);
        }
        let [s, t] = self.s;
        let o = ((x + s) * self.a + c * (x + t) * self.b - t) * self.o;
        let (a, b) = ((x + s + o) * self.a, (x + t + c * o) * self.b);
        self.s = [2.0 * c * a - s, 2.0 * c * (b - o) - t];
        o * p.gain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Decibels against ngspice's (`scripts/vcs3_noise_circuit.py`), where 10 k loads it.
    #[test]
    fn it_is_the_vcs3s_network() {
        const SR: f32 = 192e3;
        for (knob, want) in [
            (0.0, [-5.56, -9.87, -19.97, -37.61]), (0.25, [-6.06, -8.23, -9.78, -10.32]), (0.5, [-6.93, -7.02, -7.77, -8.64]), (0.75, [-9.13, -6.91, -6.97, -7.92]),
            (1.0, [-25.89, -10.08, -8.26, -8.01]),
        ] {
            for (hz, want) in [100.0f32, 1000.0, 3000.0, 8000.0].into_iter().zip(want) {
                let (mut tone, parts) = (Tone::default(), ToneParts::new(SR, 10e3, 1.0));
                let (mut re, mut im) = (0.0f64, 0.0f64);
                for i in 0..2 * SR as usize {
                    let (s, c) = (std::f64::consts::TAU * (i as f64 * hz as f64 / SR as f64).fract()).sin_cos();
                    let y = tone.next(s as f32, knob, &parts) as f64;
                    if i >= SR as usize { re += y * s; im += y * c }
                }
                let got = 20.0 * (2.0 * re.hypot(im) / SR as f64).log10();
                assert!((got - want).abs() < 0.3, "{got:.2} for {want} dB at {hz} Hz, COLOUR {knob}");
            }
        }
    }
}
