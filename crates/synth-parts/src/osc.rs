use super::*;
use synth_dsp::{
    divider::Spikes,
    fm::pair::{IndexEnvelope, Pair, PairSet},
    osc::{Osc, Sub, divided_hz},
    resample::Resample,
    shapes::{Bent, Leaning},
    unit::{Cycles, Hz, Pitch, Twice},
    value::Position,
    vco::{Shape, Vco},
    wavetable::{CHIP, POSITIONS, Stepped, waves},
};

/// Numbered in this order in patches: only add at the end.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wave { Saw, Triangle, Square, Pulse, Shark, Wide, Narrow, SawPulse, Sine, Eight, Four, EightFour, Opens, Synced, Folds, Vowels, Choir, Bells }
impl Position for Wave {
    const ALL: &'static [Self] = &[Self::Saw, Self::Triangle, Self::Square, Self::Pulse, Self::Shark, Self::Wide, Self::Narrow, Self::SawPulse, Self::Sine,
        Self::Eight, Self::Four, Self::EightFour, Self::Opens, Self::Synced, Self::Folds, Self::Vowels, Self::Choir, Self::Bells];
}
impl Wave {
    pub fn name(self) -> &'static str {
        ["Saw", "Triangle", "Square", "Pulse", "Shark", "Wide", "Narrow", "Saw+Pulse", "Sine", "8'", "4'", "8'+4'", "Opens", "Synced", "Folds", "Vowels", "Choir", "Bells"][self as usize]
    }
}

pub struct OscillatorHas {
    pub waves: &'static [Wave],
    /// The pulse's width can be set and moved, or the place in a wavetable.
    pub width: bool,
    pub subs: &'static [Sub],
    /// Another oscillator can restart its cycle.
    pub syncs: bool,
    /// It is a pair of operators, with a ratio, an index and the rest of `Note::pair`.
    pub pair: bool,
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
            Sine => &[Triangle, Shark, Saw],
            Eight | Four | EightFour => &[Saw],
            Opens | Synced | Folds | Vowels | Choir | Bells => &[Saw],
        })
    }
    /// All its notes come from one clock, which whoever runs it keeps: `Note::clock`.
    pub fn clocked(&self) -> bool {
        matches!(self.waves[0], Wave::Eight)
    }
    pub fn sub(&self, wanted: Sub) -> Option<Sub> {
        if self.subs.contains(&wanted) { Some(wanted) } else { self.subs.first().copied() }
    }
}

/// What an oscillator is to play for one sample.
#[derive(Clone, Copy)]
pub struct Note {
    pub step: Cycles<Twice>,
    pub wave: Wave,
    /// The pulse: 0 square, 1 as narrow as the part can. A wavetable: 0 its first wave, 1 its last.
    pub width: f32,
    pub sub: Sub,
    /// The other oscillator's `wrap`, to be synced to it.
    pub sync: Option<f32>,
    pub pair: PairSet,
    /// For a part whose notes come from one clock; without it, the part counts for itself.
    pub clock: Option<Clock>,
}
/// Where a clock that all voices share stands for one key.
#[derive(Clone, Copy)]
pub struct Clock {
    /// An octave below the note, 2^32 being a whole cycle.
    pub phase: u32,
    /// How far that moves in a sample, in cycles.
    pub rate: f32,
    pub key: u8,
    /// Semitones by which this voice alone is off: a glide, or what the matrix does to it.
    pub off: f32,
    /// Voices that share a key start apart, or they would only be louder.
    pub apart: bool,
}
impl Note {
    /// For a part that is no pair.
    pub const NO_PAIR: PairSet = PairSet { ratio: 1.0, index: 0.0, feedback: 0.0, env: IndexEnvelope { attack_s: 0.001, decay_s: 1.0, sustain: 1.0 } };
}

/// What happens to a voice's key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    /// It goes down while the voice rests.
    First,
    /// It goes down while the voice still sounds.
    Again,
    Up,
}

#[derive(Clone, Copy, Default)]
pub struct Sound {
    /// At the level it has in its synth, where a plain saw or pulse is about -1 to 1.
    pub wave: f32,
    pub sub: f32,
    /// For the mixer's ring modulator, -1 to 1: its pulse whatever its wave, with its mean left in, or its wave if it has no pulse.
    pub pulse: f32,
    /// When a cycle started during the sample: how long before the sample's end, 0..1.
    pub wrap: Option<f32>,
}
impl Blend for Sound {
    fn blend(self, to: Self, t: f32) -> Self {
        Self { wave: self.wave.blend(to.wave, t), sub: self.sub.blend(to.sub, t), pulse: self.pulse.blend(to.pulse, t), wrap: to.wrap }
    }
}

pub trait Oscillator: Part {
    /// Its frequency for a note.
    fn hz(&self, note: Pitch) -> Hz {
        note.hz()
    }
    /// For a part with an envelope of its own. It hears of the keys even while another part is chosen.
    fn key(&mut self, _: Key) {}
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
impl Part for Single {
    fn renew(&mut self, m: &Make) {
        self.core = Osc::at_phase(phase(m));
    }
}
impl Oscillator for Single {
    fn hz(&self, note: Pitch) -> Hz {
        if self.divided { Hz(divided_hz(note.0)) } else { note.hz() }
    }
    #[inline]
    fn next(&mut self, n: &Note) -> Sound {
        let high = if n.wave == Wave::Square { 0.5 } else { (self.high)(n.width) };
        let o = self.core.next(n.step.0, high, n.sub);
        let (saw, pulse) = (self.level[0] * o.saw, self.level[1] * o.pulse);
        let wave = match n.wave { Wave::Saw => saw, Wave::SawPulse => saw + pulse, _ => pulse };
        Sound { wave, sub: self.level[2] * o.sub, pulse: o.pulse + 2.0 * high - 1.0, wrap: o.wrap }
    }
}
pub fn monor82(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Single { core: Osc::at_phase(phase(m)), high: |w| 0.5 + 0.45 * w, level: [1.0; 3], divided: false })
}
pub fn polyr82(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Single { core: Osc::at_phase(phase(m)), high: |w| 0.5 - 0.45 * w, level: [1.06, 1.0, 0.94], divided: true })
}
pub fn quadr78(m: &Make) -> Box<dyn Oscillator> {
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
impl Part for Synced {
    fn renew(&mut self, m: &Make) {
        self.core = Vco::at_phase(phase(m));
    }
}
impl Oscillator for Synced {
    #[inline]
    fn next(&mut self, n: &Note) -> Sound {
        let high = 0.5 - self.narrow * n.width;
        let o = self.core.run(n.step, high, n.sync);
        let wave = match n.wave { Wave::Saw => o.saw, Wave::Triangle => o.tri, Wave::SawPulse => o.saw + o.pulse, _ => o.pulse };
        Sound { wave, sub: 0.0, pulse: o.pulse + 2.0 * high - 1.0, wrap: o.wrap }
    }
}
pub fn polys78(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Synced { core: Vco::at_phase(phase(m)), narrow: 0.48 })
}
pub fn duoa78(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Synced { core: Vco::at_phase(phase(m)), narrow: 0.45 })
}

/// Fixed shapes.
struct Shapes(Vco);
impl Part for Shapes {
    fn renew(&mut self, m: &Make) {
        self.0 = Vco::at_phase(phase(m));
    }
}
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
        let o = self.0.run(n.step, shape.width(), None);
        Sound { wave: shape.of(&o), sub: 0.0, pulse: o.pulse + 2.0 * shape.width() - 1.0, wrap: o.wrap }
    }
}
pub fn monom70(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Shapes(Vco::at_phase(phase(m))))
}

struct Operators {
    core: Pair,
    phase: f32,
}
impl Part for Operators {
    fn renew(&mut self, m: &Make) {
        self.core = Pair::new(self.phase, 2.0 * m.sample_rate);
    }
}
impl Oscillator for Operators {
    fn key(&mut self, k: Key) {
        match k {
            Key::First => self.core.start(self.phase),
            Key::Again => self.core.key(true),
            Key::Up => self.core.key(false),
        }
    }
    #[inline]
    fn next(&mut self, n: &Note) -> Sound {
        let o = self.core.next(n.step.0, &n.pair);
        Sound { wave: o.wave, sub: 0.0, pulse: o.wave, wrap: o.wrap }
    }
}
pub fn digiy83(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Operators { core: Pair::new(phase(m), 2.0 * m.sample_rate), phase: phase(m) })
}

/// One key of a divide-down machine. The clock's phase is that of the note an octave lower, so doubling it gives the note and doubling
/// again its octave. As long as the voice adds nothing of its own, octaves stay in step across all keys.
struct Divided {
    spikes: &'static Spikes,
    /// What this voice has added to the clock's phase, and the clock's phase and key last time.
    own: u32,
    last: Option<(u8, u32)>,
    start: u32,
    fresh: bool,
    /// A key has struck the voice while it sounds: it goes back in step with the clock. What it adds until then fades out against
    /// what it adds after, `t` from 0 to 1.
    again: bool,
    old: u32,
    t: f32,
    fade: f32,
    rate: f32,
    bands: [Option<usize>; 3],
}
impl Divided {
    const LEVEL: f32 = 2.6;
    /// How far the gate closes at the end of the control.
    const SHUT: f32 = 0.95;
    fn new(m: &Make) -> Self {
        let start = (phase(m) as f64 * 2f64.powi(32)) as u32;
        Self { spikes: Spikes::shared(), own: start, last: None, start, fresh: true, again: false, old: 0, t: 1.0, fade: 100.0 / (2.0 * m.sample_rate), rate: 0.0, bands: [None; 3] }
    }
}
impl Part for Divided {
    fn clear(&mut self) {
        self.fresh = true;
    }
    fn renew(&mut self, m: &Make) {
        *self = Self::new(m);
    }
}
impl Oscillator for Divided {
    fn key(&mut self, k: Key) {
        match k {
            Key::First => self.fresh = true,
            Key::Again => self.again = true,
            Key::Up => {}
        }
    }
    #[inline]
    fn next(&mut self, n: &Note) -> Sound {
        let cycles = |x: f32| (x as f64 * 2f64.powi(32)) as i64 as u32;
        let (key, clock, rate, own) = match n.clock {
            Some(c) => {
                let more = if c.off == 0.0 { 0.0 } else { c.rate * ((c.off / 12.0).exp2() - 1.0) };
                (c.key, c.phase, c.rate + more, more)
            }
            None => (0, 0, 0.5 * n.step.0, 0.5 * n.step.0),
        };
        if std::mem::take(&mut self.fresh) {
            self.own = if n.clock.is_some_and(|c| !c.apart) { 0 } else { self.start };
            (self.again, self.t) = (false, 1.0);
        } else if let Some((was, at)) = self.last && was != key {
            // a voice that still sounds takes another key: its wave goes on from where it is
            let on = at.wrapping_sub(clock);
            (self.own, self.old) = (self.own.wrapping_add(on), self.old.wrapping_add(on));
        }
        if self.again && self.t >= 1.0 {
            self.again = false;
            if self.own != 0 && n.clock.is_some_and(|c| !c.apart) { (self.old, self.own, self.t) = (self.own, 0, 0.0) }
        }
        self.last = Some((key, clock));
        (self.own, self.old) = (self.own.wrapping_add(cycles(own)), self.old.wrapping_add(cycles(own)));
        let low = clock.wrapping_add(self.own);

        if rate != self.rate {
            self.rate = rate;
            self.bands = [1.0, 2.0, 4.0].map(|k| Spikes::band_quickly(k * rate));
        }
        let gate = 1.0 - Self::SHUT * n.width;
        // the closing gate also takes the level down, by about this much
        let level = gate.powf(-0.45);
        let at = |low: u32| {
            let read = |octave: usize| level * self.bands[octave].map_or(0.0, |b| self.spikes.at(b, low << octave, gate));
            [match n.wave { Wave::Four => read(2), Wave::EightFour => 0.7 * (read(1) + read(2)), _ => read(1) }, read(0)]
        };
        let mut now = at(low);
        if self.t < 1.0 {
            now = at(clock.wrapping_add(self.old)).blend(now, self.t);
            self.t += self.fade;
        }
        let [wave, sub] = now;
        // both registers together peak higher
        let pulse = if n.wave == Wave::EightFour { 0.75 } else { 1.05 } * wave;
        let phase = (low << 1) as f32 / 2f32.powi(32);
        let step = (2.0 * rate).max(1e-9);
        Sound { wave: Self::LEVEL * wave, sub: Self::LEVEL * sub, pulse, wrap: (phase < step).then(|| phase / step) }
    }
}
pub fn stringa74(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Divided::new(m))
}

/// Some of the wavetables, read as in the original's sound.
struct Table {
    core: Stepped,
    out: Resample,
    rate: f32,
}
impl Part for Table {
    fn clear(&mut self) {
        self.out.reset();
    }
    fn renew(&mut self, m: &Make) {
        self.core = Stepped::at_phase(phase(m));
        self.out.renew();
    }
}
impl Oscillator for Table {
    #[inline]
    fn next(&mut self, n: &Note) -> Sound {
        let table = match n.wave { Wave::Synced => 4, Wave::Folds => 7, Wave::Vowels => 16, Wave::Choir => 17, Wave::Bells => 23, _ => 0 };
        let wave = waves().stored(table, (n.width.clamp(0.0, 1.0) * (POSITIONS - 1) as f32 + 0.5) as usize);
        let step = Stepped::step(n.step.0 * self.rate);
        let wants = self.out.wants();
        let mut wrap = None;
        for i in 0..wants {
            self.out.push(self.core.next(step, wave));
            if let Some(ago) = self.core.wrapped(step) { wrap = Some(((wants - 1 - i) as f32 + ago) / wants as f32) }
        }
        // waves with a peak are quiet for their height, so a little more than their own level
        let wave = 1.2 * self.out.read();
        Sound { wave, sub: 0.0, pulse: wave, wrap }
    }
}
pub fn tablep82(m: &Make) -> Box<dyn Oscillator> {
    waves();
    let rate = 2.0 * m.sample_rate;
    Box::new(Table { core: Stepped::at_phase(phase(m)), out: Resample::new(CHIP, rate as f64), rate })
}

/// Shapes on a knob: the sine bends into a row of arches, the triangle leans until it is a saw, and the pulse is as wide as its rise.
struct Shaped {
    bent: Bent,
    leaning: Leaning,
    /// Theirs, which they keep to themselves.
    phase: f32,
    /// The width that `mean` is for.
    width: f32,
    mean: f32,
}
impl Shaped {
    fn new(m: &Make) -> Self {
        let phase = phase(m);
        Self { bent: Bent::at_phase(phase), leaning: Leaning::at_phase(phase), phase, width: 0.0, mean: 0.0 }
    }
}
impl Part for Shaped {
    fn renew(&mut self, m: &Make) {
        *self = Self::new(m);
    }
}
impl Oscillator for Shaped {
    #[inline]
    fn next(&mut self, n: &Note) -> Sound {
        if n.width != self.width { (self.width, self.mean) = (n.width, Bent::mean(n.width)) }
        let high = 0.5 + 0.49 * n.width;
        // both, so that a change of wave goes on in the same place
        let ([sine, saw], [tri, pulse]) = (self.bent.next(n.step.0, n.width), self.leaning.next(n.step.0, high));
        self.phase += n.step.0;
        let wrap = (self.phase >= 1.0).then(|| {
            self.phase -= 1.0;
            self.phase / n.step.0
        });
        let wave = match n.wave { Wave::Sine => sine - self.mean, Wave::Triangle => tri, Wave::Pulse => pulse - 2.0 * high + 1.0, _ => saw };
        Sound { wave, sub: 0.0, pulse, wrap }
    }
}
pub fn gride71(m: &Make) -> Box<dyn Oscillator> {
    Box::new(Shaped::new(m))
}
