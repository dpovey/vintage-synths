use super::*;
use synth_dsp::{
    cascade::{IntegratorCascade, ceiling},
    diode::DiodeLadder,
    filter::OtaLadder,
    highpass::HighPass,
    ladder::TransistorLadder,
    overload,
    svf::StateVariable,
};

/// A low-pass. Below the cutoff, with no resonance and a small input, it passes the level unchanged; an input of 1 is as hard
/// as its synth drives it with one oscillator. Run it oversampled.
pub trait Filter: Part {
    /// `resonance`: 0..1, as on its synth.
    fn next(&mut self, x: f32, cutoff_hz: f32, resonance: f32, sample_rate: f32) -> f32;
}

struct Transistors(TransistorLadder);
impl Part for Transistors {
    fn clear(&mut self) {
        self.0.reset();
    }
}
impl Filter for Transistors {
    #[inline]
    fn next(&mut self, x: f32, cutoff_hz: f32, resonance: f32, sample_rate: f32) -> f32 {
        const IN: f32 = 0.55;
        self.0.process(IN * x, cutoff_hz, 5.0 * resonance, sample_rate) / IN
    }
}
pub fn mono70(_: &Make) -> Box<dyn Filter> {
    Box::new(Transistors(TransistorLadder::new(12.0)))
}

struct Ota {
    core: OtaLadder,
    /// The resonance at the top of the control.
    top: f32,
}
impl Part for Ota {
    fn clear(&mut self) {
        self.core.reset();
    }
}
impl Filter for Ota {
    #[inline]
    fn next(&mut self, x: f32, cutoff_hz: f32, resonance: f32, sample_rate: f32) -> f32 {
        const IN: f32 = 0.45;
        self.core.process(IN * x, cutoff_hz, self.top * resonance, sample_rate) / IN
    }
}
pub fn mono82(_: &Make) -> Box<dyn Filter> {
    Box::new(Ota { core: OtaLadder::default(), top: 1.0 })
}
pub fn poly78(_: &Make) -> Box<dyn Filter> {
    Box::new(Ota { core: OtaLadder::new(0.0), top: 1.11 })
}

#[derive(Default)]
struct Cascade {
    coupling: HighPass,
    core: IntegratorCascade,
}
impl Part for Cascade {
    fn clear(&mut self) {
        *self = Self::default();
    }
}
impl Filter for Cascade {
    #[inline]
    fn next(&mut self, x: f32, cutoff_hz: f32, resonance: f32, sample_rate: f32) -> f32 {
        const IN: f32 = 0.3;
        // it oscillates from the middle of the slider on
        let feedback = if resonance < 0.5 { 8.0 * resonance } else { 4.0 + 3.0 * (resonance - 0.5) };
        let x = self.coupling.process(IN * x, 5.0, sample_rate);
        self.core.process(x, ceiling(cutoff_hz), feedback, sample_rate) / IN
    }
}
pub fn duo78(_: &Make) -> Box<dyn Filter> {
    Box::<Cascade>::default()
}

/// Two poles, so it lets more through above the cutoff, and its resonance stops short of ringing by itself.
struct TwoPole(StateVariable);
impl TwoPole {
    const IN: f32 = 0.47;
    /// Far above what one voice of Octa-80 reaches: the chip's output has to end somewhere.
    const ROOF: f32 = 4.0;
}
impl Part for TwoPole {
    fn clear(&mut self) {
        self.0.reset();
    }
}
impl Filter for TwoPole {
    #[inline]
    fn next(&mut self, x: f32, cutoff_hz: f32, resonance: f32, sample_rate: f32) -> f32 {
        let y = self.0.process(Self::IN * x, cutoff_hz, 0.02 + 1.8 * (1.0 - resonance), sample_rate) / Self::IN;
        Self::ROOF * overload(y / Self::ROOF)
    }
}
pub fn octa80(_: &Make) -> Box<dyn Filter> {
    Box::new(TwoPole(StateVariable::new(2.7 * TwoPole::IN, 0.19)))
}

/// Diodes and the capacitors around them: thinner in the bass than the others, and its resonance stops just short of ringing.
#[derive(Default)]
struct Diodes(DiodeLadder);
impl Part for Diodes {
    fn clear(&mut self) {
        self.0.reset();
    }
}
impl Filter for Diodes {
    #[inline]
    fn next(&mut self, x: f32, cutoff_hz: f32, resonance: f32, sample_rate: f32) -> f32 {
        const IN: f32 = 0.63;
        // resonance takes the level down; the synth's amplifier gives some of it back, and so does this
        self.0.process(IN * x, cutoff_hz, 16.6 * resonance, sample_rate) / IN * (1.0 + 2.2 * resonance)
    }
}
pub fn bass81(_: &Make) -> Box<dyn Filter> {
    Box::<Diodes>::default()
}

/// Where a high-pass sits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    /// Of the low-pass filter, which it then also drives less.
    Before,
    After,
}

/// All of them are the same 6 dB per octave; where they sit differs, and what they can be set to. A slot runs one in each place, of
/// which at most one does something.
pub struct HighPassPart {
    core: HighPass,
    side: Option<Side>,
}
impl HighPassPart {
    #[inline]
    pub fn next(&mut self, side: Side, x: f32, cutoff_hz: f32, sample_rate: f32) -> f32 {
        if self.side == Some(side) { self.core.process(x, cutoff_hz, sample_rate) } else { x }
    }
}
impl Part for HighPassPart {
    fn clear(&mut self) {
        self.core = HighPass::default();
    }
}
pub fn no_high_pass(_: &Make) -> Box<HighPassPart> {
    Box::new(HighPassPart { core: HighPass::default(), side: None })
}
pub fn high_pass_before(_: &Make) -> Box<HighPassPart> {
    Box::new(HighPassPart { core: HighPass::default(), side: Some(Side::Before) })
}
pub fn high_pass_after(_: &Make) -> Box<HighPassPart> {
    Box::new(HighPassPart { core: HighPass::default(), side: Some(Side::After) })
}
