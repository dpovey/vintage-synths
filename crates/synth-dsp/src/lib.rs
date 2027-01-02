//! Building blocks shared by every synth. Nothing here allocates after construction or knows about a plug-in host.
pub mod arp;
pub mod around;
pub mod bass_filter;
pub mod bench;
pub mod board;
pub mod breadboard;
pub mod bucket;
pub mod cascade;
pub mod chip_echo;
pub mod chorus;
pub mod chop;
pub mod circuit;
pub mod clocked;
pub mod companded;
pub mod compander;
pub mod copies;
pub mod diode;
pub mod divider;
pub mod door;
pub mod ensemble;
pub mod env;
pub mod external;
pub mod filter;
pub mod fm;
pub mod folded;
pub mod follower;
pub mod foot_switch;
pub mod freq_shift;
pub mod fx;
pub mod glow;
pub mod highpass;
pub mod hybrid;
pub mod jet_filter;
pub mod ladder;
pub mod lamp;
pub mod led_cell;
pub mod lfo;
pub mod iron;
pub mod made;
pub mod matrix_filter;
pub mod matrix_ring;
pub mod matrix_tone;
pub mod notes;
pub mod measure;
pub mod modal;
pub mod multimode;
pub mod osc;
pub mod oversample;
pub mod partials;
pub mod parts;
pub mod pattern;
pub mod pedal_chorus;
pub mod pedal_echo;
pub mod phase_distortion;
pub mod pitch_reader;
pub mod rhythm;
pub mod recorder;
pub mod resample;
pub mod rested;
pub mod ring;
pub mod rotary;
pub mod rotor;
pub mod sallen_key;
pub mod sample_hold;
pub mod schematic;
pub mod shapes;
pub mod shifter;
pub mod sinc;
pub mod smoothed;
pub mod solver;
pub mod stepped;
pub mod state_filter;
pub mod steps;
pub mod speakers;
pub mod stairs;
pub mod springs;
pub mod stages;
pub mod svf;
pub mod tangent;
pub mod tape;
pub mod tape_echo;
pub mod tape_loop;
pub mod taper;
pub mod transconductance;
pub mod trapezoid;
pub mod unit;
pub mod value;
pub mod vco;
pub mod vocoder;
pub mod vu;
pub mod wavetable;

/// White noise in -1..1 (xorshift32).
#[derive(Clone)]
pub struct Noise(u32);
impl Noise {
    /// How much of it goes to a filter whatever the knobs say, against a source at full level. A filter needs a trace to start ringing on its own.
    pub const TRACE: f32 = 1e-4;

    pub fn new(seed: u32) -> Self {
        Self(seed | 1)
    }
    #[inline]
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as i32 as f32 / 2_147_483_648.0
    }
}

/// White noise in, pink noise out: -3 dB per octave to within about 0.5 dB over the audio band (Paul Kellet's filter).
#[derive(Clone, Default)]
pub struct Pink([f32; 3]);
impl Pink {
    #[inline]
    pub fn next(&mut self, white: f32) -> f32 {
        let b = &mut self.0;
        b[0] = 0.99765 * b[0] + white * 0.0990460;
        b[1] = 0.96300 * b[1] + white * 0.2965164;
        b[2] = 0.57000 * b[2] + white * 1.0526913;
        0.25 * (b[0] + b[1] + b[2] + white * 0.1848)
    }
}

/// Smooths panel controls, so a CC's 128 steps don't zip. Starts at the first goal it is given.
#[derive(Clone)]
pub struct Smooth<const N: usize> {
    z: Option<[f32; N]>,
    k: f32,
}
impl<const N: usize> Smooth<N> {
    pub fn new(sample_rate: f32) -> Self {
        Self { z: None, k: 1.0 - (-1.0 / (0.006 * sample_rate)).exp() }
    }
    #[inline]
    pub fn next(&mut self, goal: &[f32; N]) -> [f32; N] {
        let z = self.z.get_or_insert(*goal);
        for (z, g) in z.iter_mut().zip(goal) {
            *z += (g - *z) * self.k;
        }
        *z
    }
}

#[inline]
pub fn note_hz(note: f32) -> f32 {
    440.0 * ((note - 69.0) / 12.0).exp2()
}

/// An amplifier that is clean up to a point, then clips at 1.
#[inline]
pub fn overload(x: f32) -> f32 {
    x / (1.0 + x * x * x * x).sqrt().sqrt()
}
