//! Building blocks shared by every synth. Nothing here allocates after construction or knows about a plug-in host.
pub mod env;
pub mod filter;
pub mod lfo;
pub mod notes;
pub mod osc;
pub mod oversample;

/// White noise in -1..1 (xorshift32).
#[derive(Clone)]
pub struct Noise(u32);
impl Noise {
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

#[inline]
pub fn note_hz(note: f32) -> f32 {
    440.0 * ((note - 69.0) / 12.0).exp2()
}
