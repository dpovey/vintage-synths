use super::*;
use synth_dsp::{
    chorus::{self, Sweep, WET},
    ensemble::{Ensemble, Sweeps},
    fx::sweeps::SWEEPS,
    overload,
};

/// What all voices go through together. Run it oversampled.
pub trait Amplifier: Part {
    /// `drive`: 0..1; at a half a quiet sound passes unchanged.
    fn next(&mut self, x: [f32; 2], drive: f32) -> [f32; 2];
}
struct Clean;
impl Part for Clean {}
impl Amplifier for Clean {
    #[inline]
    fn next(&mut self, x: [f32; 2], _: f32) -> [f32; 2] {
        x
    }
}
pub fn clean(_: &Make) -> Box<dyn Amplifier> {
    Box::new(Clean)
}
struct Overloads;
impl Part for Overloads {}
impl Amplifier for Overloads {
    #[inline]
    fn next(&mut self, x: [f32; 2], drive: f32) -> [f32; 2] {
        // one oscillator at full level and the drive at 1 is where its synth has it at the top of the slider
        const IN: f32 = 0.64;
        x.map(|x| overload(IN * drive * x) * 2.0 / IN)
    }
}
pub fn quad78_amp(_: &Make) -> Box<dyn Amplifier> {
    Box::new(Overloads)
}

/// Keeps the loudness of what goes in, about. Not to be oversampled.
pub trait Chorus: Part {
    /// `setting`: for one that has several.
    fn next(&mut self, x: [f32; 2], setting: usize) -> [f32; 2];
}
struct Dry;
impl Part for Dry {}
impl Chorus for Dry {
    #[inline]
    fn next(&mut self, x: [f32; 2], _: usize) -> [f32; 2] {
        x
    }
}
pub fn dry(_: &Make) -> Box<dyn Chorus> {
    Box::new(Dry)
}
struct Delays {
    core: chorus::Chorus,
    sweeps: &'static [Sweep],
    wet: f32,
}
impl Part for Delays {
    fn clear(&mut self) {
        self.core.clear();
    }
}
impl Chorus for Delays {
    #[inline]
    fn next(&mut self, x: [f32; 2], setting: usize) -> [f32; 2] {
        let (a, b) = self.core.delayed(x[0], x[1], Some(&self.sweeps[setting.min(self.sweeps.len() - 1)]));
        let level = 1.0 / (1.0 + self.wet * self.wet).sqrt();
        [level * (x[0] + self.wet * a), level * (x[1] + self.wet * b)]
    }
}
pub fn poly82_chorus(m: &Make) -> Box<dyn Chorus> {
    Box::new(Delays { core: chorus::Chorus::new(m.sample_rate), sweeps: &SWEEPS, wet: WET })
}
pub fn quad78_chorus(m: &Make) -> Box<dyn Chorus> {
    Box::new(Delays { core: chorus::Chorus::new(m.sample_rate), sweeps: &[Sweep::DEEP], wet: 0.9 })
}
/// It has one input, and no dry sound except at first: its delays start empty, and what comes out of them would start with a step.
struct ThreeLines {
    core: Ensemble,
    /// How much of the lines is heard; below 0 while they fill.
    wet: f32,
    step: f32,
}
impl ThreeLines {
    const FILL_S: f32 = 0.004;
    const FADE_S: f32 = 0.01;
    const EMPTY: f32 = -Self::FILL_S / Self::FADE_S;
}
impl Part for ThreeLines {
    fn clear(&mut self) {
        self.core.clear();
        self.wet = Self::EMPTY;
    }
}
impl Chorus for ThreeLines {
    #[inline]
    fn next(&mut self, x: [f32; 2], _: usize) -> [f32; 2] {
        // each side is one line and half of another
        const LEVEL: f32 = 0.894;
        let (a, b) = self.core.next(0.5 * (x[0] + x[1]), &Sweeps::CLASSIC);
        self.wet = (self.wet + self.step).min(1.0);
        x.blend([LEVEL * a, LEVEL * b], self.wet.max(0.0))
    }
}
pub fn string74_ensemble(m: &Make) -> Box<dyn Chorus> {
    Box::new(ThreeLines { core: Ensemble::new(m.sample_rate), wet: ThreeLines::EMPTY, step: 1.0 / (ThreeLines::FADE_S * m.sample_rate) })
}
