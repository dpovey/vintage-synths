use super::*;
use synth_dsp::{
    Noise, Pink,
    env::{Adsr, Ar, Env, Stage},
    lfo::{self, IntegratorLfo, LfoShape},
    sample_hold::SampleHold,
    value::Position,
};

#[derive(Clone, Copy, Debug)]
pub struct EnvelopeSet {
    pub adsr: Adsr,
    /// Mono-M70's switch: the note dies away with the decay's time; otherwise it stops.
    pub tail: bool,
}

/// 0 to about 1.
pub trait Envelope: Part {
    fn trigger(&mut self);
    fn release(&mut self);
    fn next(&mut self, set: &EnvelopeSet, sample_rate: f32) -> f32;
    fn stage(&self) -> (f32, Stage);
    /// Goes on from where another one was.
    fn resume(&mut self, at: (f32, Stage));
}

struct Four {
    core: Env,
    /// It has no release of its own.
    three: bool,
}
impl Part for Four {}
impl Envelope for Four {
    fn trigger(&mut self) {
        self.core.trigger();
    }
    fn release(&mut self) {
        self.core.release();
    }
    #[inline]
    fn next(&mut self, set: &EnvelopeSet, sample_rate: f32) -> f32 {
        let release_s = if !self.three { set.adsr.release_s } else if set.tail { set.adsr.decay_s } else { 0.012 };
        self.core.next(&Adsr { release_s, ..set.adsr }, sample_rate)
    }
    fn stage(&self) -> (f32, Stage) {
        self.core.stage()
    }
    fn resume(&mut self, at: (f32, Stage)) {
        self.core.resume(at);
    }
}
pub fn monor82_env(_: &Make) -> Box<dyn Envelope> {
    Box::new(Four { core: Env::default(), three: false })
}
pub fn monom70_env(_: &Make) -> Box<dyn Envelope> {
    Box::new(Four { core: Env::building_up(0.08), three: true })
}
pub fn polyr82_env(_: &Make) -> Box<dyn Envelope> {
    Box::new(Four { core: Env::with_target(1.58), three: false })
}

struct Two {
    core: Ar,
    stage: Stage,
}
impl Part for Two {}
impl Envelope for Two {
    fn trigger(&mut self) {
        self.stage = Stage::Attack;
    }
    fn release(&mut self) {
        if self.stage != Stage::Idle { self.stage = Stage::Release }
    }
    #[inline]
    fn next(&mut self, set: &EnvelopeSet, sample_rate: f32) -> f32 {
        if self.stage == Stage::Idle { return 0.0 }
        let gate = self.stage != Stage::Release;
        let v = self.core.next(gate, set.adsr.attack_s, set.adsr.release_s, sample_rate);
        if !gate && v < 1e-5 { (self.core, self.stage) = (Ar::default(), Stage::Idle) }
        v
    }
    fn stage(&self) -> (f32, Stage) {
        (self.core.level(), self.stage)
    }
    fn resume(&mut self, (v, stage): (f32, Stage)) {
        (self.core, self.stage) = (Ar::at(v), stage);
    }
}
pub fn duoa78_env(_: &Make) -> Box<dyn Envelope> {
    Box::new(Two { core: Ar::default(), stage: Stage::Idle })
}

/// Numbered in this order in patches: only add at the end.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LfoWave { Triangle, Square, Random, Noise, Sine, Saw, Fall }
impl Position for LfoWave {
    const ALL: &'static [Self] = &[Self::Triangle, Self::Square, Self::Random, Self::Noise, Self::Sine, Self::Saw, Self::Fall];
}
impl LfoWave {
    pub fn name(self) -> &'static str {
        ["Triangle", "Square", "Random", "Noise", "Sine", "Saw", "Fall"][self as usize]
    }
    fn shape(self) -> LfoShape {
        [LfoShape::Triangle, LfoShape::Square, LfoShape::Random, LfoShape::Noise, LfoShape::Sine, LfoShape::Saw, LfoShape::Fall][self as usize]
    }
}

pub struct LfoHas {
    pub waves: &'static [LfoWave],
    /// For one with a delay: how far it has come in, 0..1, this many seconds after a phrase began, with its slider at 0..1.
    pub delay: Option<fn(f32, f32) -> f32>,
}
impl LfoHas {
    /// The wave that comes when this one is asked for.
    pub fn wave(&self, wanted: LfoWave) -> LfoWave {
        use LfoWave::*;
        nearest(self.waves, wanted, match wanted {
            Triangle | Saw | Fall => &[Triangle, Sine],
            Sine => &[Triangle],
            Square => &[Saw, Triangle],
            Random | Noise => &[Square, Triangle],
        })
    }
}

pub trait Lfo: Part {
    /// The value, within -1 to 1, and whether a new cycle started on this sample. `wave` must be one it has.
    fn next(&mut self, hz: f32, wave: LfoWave, sample_rate: f32) -> (f32, bool);
    /// A key went down.
    fn key(&mut self) {}
}

struct Phase {
    core: lfo::Lfo,
    seed: u32,
    /// All but its triangle go only upwards from 0.
    upwards: bool,
}
impl Part for Phase {
    fn renew(&mut self, _: &Make) {
        self.core = lfo::Lfo::new(self.seed);
    }
}
impl Lfo for Phase {
    #[inline]
    fn next(&mut self, hz: f32, wave: LfoWave, sample_rate: f32) -> (f32, bool) {
        let (v, wrapped) = self.core.next(hz, wave.shape(), sample_rate);
        (if self.upwards && wave != LfoWave::Triangle { 0.5 + 0.5 * v } else { v }, wrapped)
    }
}
pub fn phase_lfo(_: &Make) -> Box<dyn Lfo> {
    Box::new(Phase { core: lfo::Lfo::new(0x9e37_79b9), seed: 0x9e37_79b9, upwards: false })
}
pub fn polys78_lfo(_: &Make) -> Box<dyn Lfo> {
    Box::new(Phase { core: lfo::Lfo::new(1), seed: 1, upwards: true })
}

#[derive(Default)]
struct Integrator(IntegratorLfo);
impl Part for Integrator {
    fn renew(&mut self, _: &Make) {
        *self = Self::default();
    }
}
impl Lfo for Integrator {
    #[inline]
    fn next(&mut self, hz: f32, wave: LfoWave, sample_rate: f32) -> (f32, bool) {
        let (tri, high, rose) = self.0.next(hz, sample_rate);
        // diodes round the triangle's corners; the square goes only upwards
        (if wave == LfoWave::Square { high as u8 as f32 } else { (std::f32::consts::FRAC_PI_2 * tri).sin() }, rose)
    }
    fn key(&mut self) {
        self.0.restart_triangle();
    }
}
pub fn duoa78_lfo(_: &Make) -> Box<dyn Lfo> {
    Box::<Integrator>::default()
}
pub fn polyr82_delay(since_s: f32, v: f32) -> f32 {
    let (wait, rise) = lfo::stepped_delay(v);
    ((since_s - wait) / rise.max(1e-3)).clamp(0.0, 1.0)
}
pub fn quadr78_delay(since_s: f32, v: f32) -> f32 {
    lfo::swell(since_s, 10.0 * v * v)
}

/// What a sample-and-hold samples. Numbered in this order in patches: only add at the end.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source { Noise, Osc1, Osc2 }
impl Position for Source {
    const ALL: &'static [Self] = &[Self::Noise, Self::Osc1, Self::Osc2];
}

pub struct SamplerHas {
    /// It has a clock of its own, whose rate can be set; otherwise the LFO or the keys make it sample.
    pub clock: bool,
}

/// What a sample-and-hold hears.
#[derive(Clone, Copy)]
pub struct Sample {
    pub source: Source,
    /// The oscillators, -1 to 1.
    pub osc: [f32; 2],
    /// The LFO started a cycle; a key went down.
    pub cycle: bool,
    pub key: bool,
    pub by_key: bool,
    pub rate_hz: f32,
    pub lag_s: f32,
}

/// Steps within about -1 to 1. Each voice has one, and it must always run, so that those with a clock of their own keep together.
pub trait Sampler: Part {
    fn next(&mut self, s: &Sample, sample_rate: f32) -> f32;
}

struct Any {
    core: SampleHold,
    noise: Noise,
    pink: Pink,
}
impl Any {
    fn new(m: &Make) -> Self {
        Self { core: SampleHold::default(), noise: Noise::new(0x3c6e_f372 ^ (m.voice as u32 * 0x9e37)), pink: Pink::default() }
    }
}
impl Part for Any {
    fn renew(&mut self, m: &Make) {
        *self = Self::new(m);
    }
}
impl Sampler for Any {
    #[inline]
    fn next(&mut self, s: &Sample, sample_rate: f32) -> f32 {
        let pink = 2.0 * self.pink.next(self.noise.next());
        let x = match s.source { Source::Noise => pink, Source::Osc1 => s.osc[0], Source::Osc2 => s.osc[1] };
        self.core.next(x, if s.by_key { s.key } else { s.cycle }, s.lag_s, sample_rate)
    }
}
pub fn duoa78_sampler(m: &Make) -> Box<dyn Sampler> {
    Box::new(Any::new(m))
}

struct Clocked {
    core: SampleHold,
    noise: Noise,
    clock: f32,
}
impl Clocked {
    fn new() -> Self {
        // the same noise in every voice, because its synth has one for all
        Self { core: SampleHold::default(), noise: Noise::new(0x2545_f491), clock: 0.0 }
    }
}
impl Part for Clocked {
    fn renew(&mut self, _: &Make) {
        *self = Self::new();
    }
}
impl Sampler for Clocked {
    #[inline]
    fn next(&mut self, s: &Sample, sample_rate: f32) -> f32 {
        self.clock += s.rate_hz / sample_rate;
        let tick = self.clock >= 1.0;
        if tick { self.clock -= 1.0 }
        // noise through a filter: near the middle more often than at the ends
        let soft = (self.noise.next() + self.noise.next() + self.noise.next()) / 3.0;
        self.core.next(soft, tick, 0.0005, sample_rate)
    }
}
pub fn quadr78_sampler(_: &Make) -> Box<dyn Sampler> {
    Box::new(Clocked::new())
}
