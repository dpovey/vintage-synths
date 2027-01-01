use super::*;
use synth_dsp::env::{Adsr, Env};

/// Multiplies what all voices play together by a tone of its own. Run it oversampled.
pub trait RingMod: Part {
    /// A key went down while none was held. It hears of this even while another part is chosen.
    fn key(&mut self) {}
    fn next(&mut self, x: [f32; 2], set: &RingSet) -> [f32; 2];
}
#[derive(Clone, Copy, Debug)]
pub struct RingSet {
    /// How much of the product replaces the sound, 0..1.
    pub mix: f32,
    /// The tone's frequency in Hz, as a power of two.
    pub log_hz: f32,
    /// How far its envelope raises it, 0..1.
    pub depth: f32,
    pub attack_s: f32,
    pub decay_s: f32,
}

struct Through;
impl Part for Through {}
impl RingMod for Through {
    #[inline]
    fn next(&mut self, x: [f32; 2], _: &RingSet) -> [f32; 2] {
        x
    }
}
pub fn none(_: &Make) -> Box<dyn RingMod> {
    Box::new(Through)
}

/// A sine, whose envelope rises and falls once for each phrase.
struct Swept {
    env: Env,
    /// Slow tones have steps too small to add up in single precision.
    phase: f64,
    sample_rate: f32,
}
impl Swept {
    /// Octaves.
    const DEPTH: f32 = 5.5;
}
impl Part for Swept {
    /// Not the envelope: a key that came just before the part was chosen is to be heard.
    fn clear(&mut self) {
        self.phase = 0.0;
    }
    fn renew(&mut self, _: &Make) {
        (self.env, self.phase) = (Env::default(), 0.0);
    }
}
impl RingMod for Swept {
    fn key(&mut self) {
        self.env.trigger();
    }
    #[inline]
    fn next(&mut self, x: [f32; 2], set: &RingSet) -> [f32; 2] {
        let up = self.env.next(&Adsr { attack_s: set.attack_s, decay_s: set.decay_s, sustain: 0.0, release_s: 1.0 }, self.sample_rate);
        self.phase = (self.phase + ((set.log_hz + Self::DEPTH * set.depth * up).exp2() / self.sample_rate) as f64).fract();
        let tone = (std::f32::consts::TAU * self.phase as f32).sin();
        x.map(|x| x + set.mix * (synth_dsp::ring::ring(x, tone) - x))
    }
}
pub fn twiny77(m: &Make) -> Box<dyn RingMod> {
    Box::new(Swept { env: Env::default(), phase: 0.0, sample_rate: 2.0 * m.sample_rate })
}
