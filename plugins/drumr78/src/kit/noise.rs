//! One transistor's junction that hisses, one that amplifies it, and a trimmer for each of the four tones that want it.

/// A trimmer of 50 k: how far up its wiper is, from the supply to the hiss.
pub struct Trimmer(f64);
impl Trimmer {
    /// What its wiper has behind it.
    pub const fn ohms(&self) -> f64 { 50e3 * self.0 * (1.0 - self.0) + 400.0 }
}
/// Where page 15's levels want them, for the hiss below (F-1274).
pub const HATS: Trimmer = Trimmer(0.022);
pub const SNARE: Trimmer = Trimmer(0.2);
pub const JINGLES: Trimmer = Trimmer(0.45);
pub const SCRAPE: Trimmer = Trimmer(0.75);

/// How loud it hisses at Q525's collector, in volts for the square root of a hertz. No page says: this lets each trimmer reach its level.
const DENSITY: f64 = 2e-4;
/// C602 with R564 and the amplifier's input.
const LOWEST_HZ: f64 = 150.0;

const SEED: u32 = 78;
#[derive(Clone)]
pub struct Hiss { white: synth_dsp::Noise, size: f64, held: f64, takes: f64 }
impl Hiss {
    pub fn new(sr: f64) -> Self {
        // evenly spread from -1 to 1 it has a power of a third, over half the rate
        Self { white: synth_dsp::Noise::new(SEED), size: DENSITY * (1.5 * sr).sqrt(), held: 0.0, takes: 1.0 - (-std::f64::consts::TAU * LOWEST_HZ / sr).exp() }
    }
    pub fn renew(&mut self) { (self.white, self.held) = (synth_dsp::Noise::new(SEED), 0.0) }
    /// Volts at each trimmer's wiper: hats, snare, tambourine, guiro.
    #[inline]
    pub fn next(&mut self) -> [f64; 4] {
        let x = self.white.next() as f64 * self.size;
        self.held += (x - self.held) * self.takes;
        [HATS, SNARE, JINGLES, SCRAPE].map(|t| t.0 * (x - self.held))
    }
}
