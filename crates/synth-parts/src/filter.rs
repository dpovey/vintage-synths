use super::*;
use synth_dsp::{
    cascade::{IntegratorCascade, ceiling},
    diode::{DiodeLadder, EvenLadder, even_feedback},
    filter::OtaLadder,
    highpass::HighPass,
    ladder::TransistorLadder,
    multimode::{Svf, Tuned},
    overload,
    sallen_key::SallenKey,
    state_filter::StateFilter,
    svf::StateVariable,
    unit::{Hz, Rate, Twice},
};

/// A low-pass that can take any other's place. Below the cutoff, with no resonance and a small input, it passes the level unchanged; an input
/// of 1 is as hard as its synth drives it with one oscillator.
pub trait Filter: Part {
    /// `resonance`: 0..1, as on its synth.
    fn next(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32;
    /// The same for a filter with a high-pass of its own in front; `next` leaves that out. The others have none and ignore `high`.
    #[inline]
    fn next_pair(&mut self, x: f32, _high: HighHalf, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        self.next(x, cutoff, resonance, rate)
    }
}
/// What the list makes a part with.
pub fn made<F: Filter + Default + 'static>(_: &Make) -> Box<dyn Filter> {
    Box::<F>::default()
}
/// The high-pass of a filter that is a pair.
#[derive(Clone, Copy, Debug)]
pub struct HighHalf {
    /// Its cutoff in Hz, as a power of two: only a filter that has one works it out.
    pub log_hz: f32,
    /// 0..1.
    pub resonance: f32,
}

/// Mono-M70's transistor ladder. It starts to oscillate at 8 on the dial, later at low cutoffs. Two or three oscillators push it into its bend.
pub struct MonoM70(TransistorLadder);
impl MonoM70 {
    /// What one oscillator at full level is inside, which is how hard it drives the filter.
    const DRIVE: f32 = 0.55;
    /// Loop gain with the emphasis at 10.
    const FEEDBACK: f32 = 5.0;
    /// Where the feedback stops passing the low end.
    const LOW_CUT: f32 = 12.0;
    /// For the synth itself, at the level it has inside: `DRIVE` times that of `next`.
    #[inline]
    pub fn run(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        self.0.process(Self::DRIVE * x, cutoff.0, resonance * Self::FEEDBACK, rate.hz())
    }
}
impl Default for MonoM70 {
    fn default() -> Self {
        Self(TransistorLadder::new(Self::LOW_CUT))
    }
}
impl Part for MonoM70 {
    fn clear(&mut self) {
        self.0.reset();
    }
}
impl Filter for MonoM70 {
    #[inline]
    fn next(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        self.run(x, cutoff, resonance, rate) / Self::DRIVE
    }
}

#[derive(Default)]
pub struct MonoR82(OtaLadder);
impl Part for MonoR82 {
    fn clear(&mut self) {
        self.0.reset();
    }
}
impl Filter for MonoR82 {
    #[inline]
    fn next(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        const IN: f32 = 0.45;
        self.0.process(IN * x, cutoff.0, resonance, rate.hz()) / IN
    }
}

/// Poly-S78's filter chip, which does not make up for the bass that resonance takes out.
pub struct PolyS78(OtaLadder);
impl PolyS78 {
    /// What one oscillator at full level is inside, which is how hard it drives the filter.
    const DRIVE: f32 = 0.45;
    /// Resonance as the ladder takes it at full travel. The service manual has every filter oscillating between 7 and 9.5 on the dial; this
    /// starts at 8.2.
    const TOP: f32 = 1.11;
    /// For the synth itself, at the level it has inside: `DRIVE` times that of `next`.
    #[inline]
    pub fn run(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        self.0.process(Self::DRIVE * x, cutoff.0, resonance * Self::TOP, rate.hz())
    }
}
impl Default for PolyS78 {
    fn default() -> Self {
        Self(OtaLadder::new(0.0))
    }
}
impl Part for PolyS78 {
    fn clear(&mut self) {
        self.0.reset();
    }
}
impl Filter for PolyS78 {
    #[inline]
    fn next(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        self.run(x, cutoff, resonance, rate) / Self::DRIVE
    }
}

#[derive(Default)]
pub struct DuoA78 {
    coupling: HighPass,
    core: IntegratorCascade,
}
impl Part for DuoA78 {
    fn clear(&mut self) {
        *self = Self::default();
    }
}
impl Filter for DuoA78 {
    #[inline]
    fn next(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        const IN: f32 = 0.3;
        // it oscillates from the middle of the slider on
        let feedback = if resonance < 0.5 { 8.0 * resonance } else { 4.0 + 3.0 * (resonance - 0.5) };
        let x = self.coupling.process(IN * x, 5.0, rate.hz());
        self.core.process(x, ceiling(cutoff.0), feedback, rate.hz()) / IN
    }
}

/// Two poles, so it lets more through above the cutoff, and its resonance stops short of ringing by itself.
struct TwoPole(StateVariable);
impl TwoPole {
    const IN: f32 = 0.47;
    /// Far above what one voice of Octa-Ob80 reaches: the chip's output has to end somewhere.
    const ROOF: f32 = 4.0;
}
impl Part for TwoPole {
    fn clear(&mut self) {
        self.0.reset();
    }
}
impl Filter for TwoPole {
    #[inline]
    fn next(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        let y = self.0.process(Self::IN * x, cutoff.0, 0.02 + 1.8 * (1.0 - resonance), rate.hz()) / Self::IN;
        Self::ROOF * overload(y / Self::ROOF)
    }
}
pub fn octaob80(_: &Make) -> Box<dyn Filter> {
    Box::new(TwoPole(StateVariable::new(2.7 * TwoPole::IN, 0.19)))
}

/// Diodes and the capacitors around them: thinner in the bass than the others, and its resonance stops just short of ringing.
#[derive(Default)]
pub struct BassR81(DiodeLadder);
impl Part for BassR81 {
    fn clear(&mut self) {
        self.0.reset();
    }
}
impl Filter for BassR81 {
    #[inline]
    fn next(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        const IN: f32 = 0.63;
        // resonance takes the level down; the synth's amplifier gives some of it back, and so does this
        self.0.process(IN * x, cutoff.0, 16.6 * resonance, rate.hz()) / IN * (1.0 + 2.2 * resonance)
    }
}

/// Diodes with nothing in the loop but themselves: it rings by itself from the middle of the control on, down to the lowest notes.
#[derive(Default)]
pub struct GridE71(EvenLadder);
impl GridE71 {
    const IN: f32 = 1.2;
    /// Its ringing grows with the feedback until the amplifier after it holds it, here somewhat sooner than in its synth.
    const ROOF: f32 = 2.5;
}
impl Part for GridE71 {
    fn clear(&mut self) {
        self.0.reset();
    }
}
impl Filter for GridE71 {
    #[inline]
    fn next(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        // what it passes far below the cutoff, for its feedback
        let k = even_feedback(resonance);
        let low = 3.0 * k / (1.0 + 3.0 * k);
        let y = self.0.process(Self::IN * x, cutoff.0, k, rate.hz()) / (Self::IN * low);
        // the others lose bass as their resonance rises; this one doesn't, so all of it gets softer
        (1.0 - 0.5 * resonance) * Self::ROOF * overload(y / Self::ROOF)
    }
}

/// Two poles that ring by themselves, in one of the circuit's two builds. `limit`: how many oscillators reach its diodes.
struct Rings {
    core: SallenKey,
    limit: f32,
    trim: f32,
}
impl Rings {
    /// The early one oscillates a little below its cutoff.
    fn early() -> Self {
        Self { core: SallenKey::early(), limit: 2.4, trim: 1.04 }
    }
    fn late() -> Self {
        Self { core: SallenKey::late(), limit: 1.9, trim: 1.0 }
    }
    #[inline]
    fn high(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        self.limit * self.core.high(x / self.limit, self.trim * cutoff.0, resonance, rate.hz())
    }
}
impl Part for Rings {
    fn clear(&mut self) {
        self.core.reset();
    }
}
impl Filter for Rings {
    #[inline]
    fn next(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        self.limit * self.core.low(x / self.limit, self.trim * cutoff.0, resonance, rate.hz())
    }
}
pub fn monok78(_: &Make) -> Box<dyn Filter> {
    Box::new(Rings::early())
}
pub fn monok78_late(_: &Make) -> Box<dyn Filter> {
    Box::new(Rings::late())
}

/// Two poles solved from their circuit. The resonance never rings by itself, and is held back by diodes before the chips bend.
struct MonoOb74(StateFilter);
impl MonoOb74 {
    /// Volts of one oscillator at the mixer.
    const VOLTS: f32 = 4.86;
    /// Its amplifier's input: what is louder than this many oscillators it rounds off.
    const ROOF: f32 = 3.0;
}
impl Part for MonoOb74 {
    fn clear(&mut self) {
        self.0.reset();
    }
}
impl Filter for MonoOb74 {
    #[inline]
    fn next(&mut self, x: f32, cutoff: Hz, resonance: f32, _: Rate<Twice>) -> f32 {
        let y = self.0.next(Self::VOLTS * x, cutoff.0, resonance).low / (Self::VOLTS * StateFilter::PASS);
        Self::ROOF * overload(y / Self::ROOF)
    }
}
pub fn monoob74(m: &Make) -> Box<dyn Filter> {
    Box::new(MonoOb74(StateFilter::new(2.0 * m.sample_rate)))
}

/// Twin-Y77's high-pass and low-pass, 12 dB per octave each. Linear, and its resonance never rings by itself.
#[derive(Default)]
pub struct TwinY77 {
    high: Svf,
    low: Svf,
}
impl TwinY77 {
    /// Two peaks on one harmonic would go far beyond what the mixer lets through.
    const ROOF: f32 = 3.0;
    /// The others give a loud input back a little softer; this one doesn't, so it gets 1 dB less at any level.
    const LEVEL: f32 = 0.9;
    fn q(resonance: f32) -> f32 {
        0.5 * 10f32.powf(resonance)
    }
    fn low(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        let y = self.low.next(x, &Tuned::new(cutoff.0, Self::q(resonance), rate.hz())).low;
        Self::LEVEL * Self::ROOF * overload(y / Self::ROOF)
    }
}
impl Part for TwinY77 {
    fn clear(&mut self) {
        *self = Self::default();
    }
}
impl Filter for TwinY77 {
    #[inline]
    fn next(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        self.low(x, cutoff, resonance, rate)
    }
    #[inline]
    fn next_pair(&mut self, x: f32, high: HighHalf, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        let x = self.high.next(x, &Tuned::new(high.log_hz.exp2(), Self::q(high.resonance), rate.hz())).high;
        self.low(x, cutoff, resonance, rate)
    }
}

/// Where a high-pass sits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    /// Of the low-pass filter, which it then also drives less.
    Before,
    After,
}

enum HighCore {
    Plain(HighPass),
    Rings(Rings),
}
/// All of them fall by 6 dB per octave. Where they sit differs, and what they can be set to; only Mono-K78's two have a resonance. A
/// slot runs one in each place, of which at most one does something.
pub struct HighPassPart {
    core: HighCore,
    side: Option<Side>,
}
impl HighPassPart {
    pub fn side(&self) -> Option<Side> {
        self.side
    }
    #[inline]
    pub fn next(&mut self, side: Side, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
        if self.side != Some(side) { return x }
        match &mut self.core {
            HighCore::Plain(f) => f.process(x, cutoff.0, rate.hz()),
            HighCore::Rings(f) => f.high(x, cutoff, resonance, rate),
        }
    }
}
impl Part for HighPassPart {
    fn clear(&mut self) {
        match &mut self.core {
            HighCore::Plain(f) => *f = HighPass::default(),
            HighCore::Rings(f) => f.clear(),
        }
    }
}
pub fn no_high_pass(_: &Make) -> Box<HighPassPart> {
    Box::new(HighPassPart { core: HighCore::Plain(HighPass::default()), side: None })
}
pub fn high_pass_before(_: &Make) -> Box<HighPassPart> {
    Box::new(HighPassPart { core: HighCore::Plain(HighPass::default()), side: Some(Side::Before) })
}
pub fn high_pass_after(_: &Make) -> Box<HighPassPart> {
    Box::new(HighPassPart { core: HighCore::Plain(HighPass::default()), side: Some(Side::After) })
}
pub fn monok78_high_pass(_: &Make) -> Box<HighPassPart> {
    Box::new(HighPassPart { core: HighCore::Rings(Rings::early()), side: Some(Side::Before) })
}
pub fn monok78_late_high_pass(_: &Make) -> Box<HighPassPart> {
    Box::new(HighPassPart { core: HighCore::Rings(Rings::late()), side: Some(Side::Before) })
}
