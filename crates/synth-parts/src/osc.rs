use super::*;
use synth_dsp::{
    note_hz,
    osc::{Osc, Sub, divided_hz},
    vco::{Shape, Vco},
};

/// Numbered in this order in patches: only add at the end.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wave { Saw, Triangle, Square, Pulse, Shark, Wide, Narrow, SawPulse }
impl Wave {
    pub const ALL: [Self; 8] = [Self::Saw, Self::Triangle, Self::Square, Self::Pulse, Self::Shark, Self::Wide, Self::Narrow, Self::SawPulse];
    pub fn name(self) -> &'static str {
        ["Saw", "Triangle", "Square", "Pulse", "Shark", "Wide", "Narrow", "Saw+Pulse"][self as usize]
    }
}

pub struct OscillatorHas {
    pub waves: &'static [Wave],
    /// The pulse's width can be set and moved.
    pub width: bool,
    pub subs: &'static [Sub],
    /// Another oscillator can restart its cycle.
    pub syncs: bool,
}
impl OscillatorHas {
    /// The wave that sounds when this one is asked for.
    pub fn wave(&self, wanted: Wave) -> Wave {
        use Wave::*;
        nearest(self.waves, wanted, match wanted {
            Saw | SawPulse => &[Saw],
            Triangle => &[Shark, Saw],
            Shark => &[Triangle, Saw],
            Square => &[Pulse],
            Pulse => &[Square],
            Wide => &[Pulse, Square],
            Narrow => &[Pulse, Square],
        })
    }
    pub fn sub(&self, wanted: Sub) -> Option<Sub> {
        if self.subs.contains(&wanted) { Some(wanted) } else { self.subs.first().copied() }
    }
}

/// What an oscillator is to play for one sample.
#[derive(Clone, Copy)]
pub struct Note {
    /// Frequency over sample rate.
    pub dt: f32,
    pub wave: Wave,
    /// The pulse: 0 square, 1 as narrow as the part can.
    pub width: f32,
    pub sub: Sub,
    /// The other oscillator's `wrap`, to be synced to it.
    pub sync: Option<f32>,
}

#[derive(Clone, Copy, Default)]
pub struct Sound {
    /// At the level it has in its synth, where a plain saw or pulse is about -1 to 1.
    pub wave: f32,
    pub sub: f32,
    /// Its pulse whatever its wave, -1 to 1 with its mean left in: for a ring modulator.
    pub pulse: f32,
    /// When a cycle started during the sample: how long before the sample's end, 0..1.
    pub wrap: Option<f32>,
}
impl Blend for Sound {
    fn blend(self, to: Self, t: f32) -> Self {
        Self { wave: self.wave.blend(to.wave, t), sub: self.sub.blend(to.sub, t), pulse: self.pulse.blend(to.pulse, t), wrap: to.wrap }
    }
}

/// Run it oversampled.
pub trait Oscillator: Part {
    /// Its frequency for a note.
    fn hz(&self, note: f32) -> f32 {
        note_hz(note)
    }
    /// `n.wave` and `n.sub` must be ones it has.
    fn next(&mut self, n: &Note) -> Sound;
}

/// So that voices, and two oscillators at one pitch, don't start in step.
fn phase(m: &Make) -> f32 {
    0.618 * (m.voice + 1) as f32 % 1.0
}

/// One core with saw, pulse and sub.
struct Single {
    core: Osc,
    /// The share of the cycle the pulse is high.
    high: fn(f32) -> f32,
    /// Levels of saw, pulse and sub.
    level: [f32; 3],
    divided: bool,
}
impl Part for Single {}
impl Oscillator for Single {
    fn hz(&self, note: f32) -> f32 {
        if self.divided { divided_hz(note) } else { note_hz(note) }
    }
    #[inline]
    fn next(&mut self, n: &Note) -> Sound {
        let high = if n.wave == Wave::Square { 0.5 } else { (self.high)(n.width) };
        let o = self.core.next(n.dt, high, n.sub);
        let (saw, pulse) = (self.level[0] * o.saw, self.level[1] * o.pulse);
        let wave = match n.wave { Wave::Saw => saw, Wave::SawPulse => saw + pulse, _ => pulse };
        Sound { wave, sub: self.level[2] * o.sub, pulse: o.pulse + 2.0 * high - 1.0, wrap: o.wrap }
    }
}
pub fn mono82(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Single { core: Osc::at_phase(phase(m)), high: |w| 0.5 + 0.45 * w, level: [1.0; 3], divided: false })
}
pub fn poly82(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Single { core: Osc::at_phase(phase(m)), high: |w| 0.5 - 0.45 * w, level: [1.06, 1.0, 0.94], divided: true })
}
pub fn quad78(m: &Make) -> Box<dyn Oscillator> {
    // the four widths on its switch, and what lies between them
    fn high(w: f32) -> f32 {
        const AT: [f32; 4] = [0.5, 0.4, 0.2, 0.1];
        let x = 3.0 * w.clamp(0.0, 1.0);
        let i = (x as usize).min(2);
        AT[i] + (AT[i + 1] - AT[i]) * (x - i as f32)
    }
    Box::new(Single { core: Osc::at_phase(phase(m)), high, level: [1.0, 0.8, 0.8], divided: false })
}

/// A core that can be synced.
struct Synced {
    core: Vco,
    /// How far from square the pulse goes.
    narrow: f32,
}
impl Part for Synced {}
impl Oscillator for Synced {
    #[inline]
    fn next(&mut self, n: &Note) -> Sound {
        let high = 0.5 - self.narrow * n.width;
        let o = self.core.next(n.dt, high, n.sync);
        let wave = match n.wave { Wave::Saw => o.saw, Wave::Triangle => o.tri, Wave::SawPulse => o.saw + o.pulse, _ => o.pulse };
        Sound { wave, sub: 0.0, pulse: o.pulse + 2.0 * high - 1.0, wrap: o.wrap }
    }
}
pub fn poly78(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Synced { core: Vco::at_phase(phase(m)), narrow: 0.48 })
}
pub fn duo78(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Synced { core: Vco::at_phase(phase(m)), narrow: 0.45 })
}

/// Fixed shapes.
struct Shapes(Vco);
impl Part for Shapes {}
impl Oscillator for Shapes {
    #[inline]
    fn next(&mut self, n: &Note) -> Sound {
        let shape = match n.wave {
            Wave::Triangle => Shape::Triangle,
            Wave::Shark => Shape::Shark,
            Wave::Square => Shape::Square,
            Wave::Wide => Shape::Wide,
            Wave::Narrow => Shape::Narrow,
            _ => Shape::Saw,
        };
        let o = self.0.next(n.dt, shape.width(), None);
        Sound { wave: shape.of(&o), sub: 0.0, pulse: o.pulse + 2.0 * shape.width() - 1.0, wrap: o.wrap }
    }
}
pub fn mono70(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Shapes(Vco::at_phase(phase(m))))
}
