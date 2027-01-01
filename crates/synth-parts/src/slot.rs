use super::*;

/// What two parts running side by side can be faded between.
pub trait Blend {
    /// `t`: 0 all `self`, 1 all `to`.
    fn blend(self, to: Self, t: f32) -> Self;
}
impl Blend for f32 {
    #[inline]
    fn blend(self, to: f32, t: f32) -> f32 {
        self + (to - self) * t
    }
}
/// A value, and whether something happened in the one that takes over.
impl Blend for (f32, bool) {
    #[inline]
    fn blend(self, to: Self, t: f32) -> Self {
        (self.0.blend(to.0, t), to.1)
    }
}
impl Blend for [f32; 2] {
    #[inline]
    fn blend(self, to: Self, t: f32) -> Self {
        [self[0].blend(to[0], t), self[1].blend(to[1], t)]
    }
}

/// How long a change of part takes.
const FADE_S: f32 = 0.01;

/// Every part of one kind, of which one sounds; two while it changes.
pub struct Slot<T: ?Sized> {
    parts: Vec<Box<T>>,
    now: usize,
    was: usize,
    /// How far the change is, 0..1.
    t: f32,
    step: f32,
}

impl<T: Part + ?Sized> Slot<T> {
    /// `rate`: how often `run` will be called.
    pub fn new<Has>(list: &[Info<T, Has>], make: &Make, rate: f32) -> Self {
        Self { parts: list.iter().map(|i| (i.make)(make)).collect(), now: 0, was: 0, t: 1.0, step: 1.0 / (FADE_S * rate) }
    }
    /// As a new one, without taking memory. `make`: what it was made with.
    pub fn renew(&mut self, make: &Make) {
        self.parts.iter_mut().for_each(|p| p.renew(make));
        (self.now, self.was, self.t) = (0, 0, 1.0);
    }
    /// Takes up this part, if it isn't there yet. While a change is under way another one waits: ask again. `at_once` when nothing
    /// sounds.
    #[inline]
    pub fn choose(&mut self, part: usize, at_once: bool) {
        let part = part.min(self.parts.len() - 1);
        if part != self.now && (self.t >= 1.0 || at_once) {
            (self.was, self.now, self.t) = (self.now, part, 0.0);
            self.parts[part].clear();
        }
        if at_once { self.t = 1.0 }
    }
    /// `f` gets the part's number too, because the two may read a setting differently.
    #[inline]
    pub fn run<O: Blend>(&mut self, mut f: impl FnMut(usize, &mut T) -> O) -> O {
        let new = f(self.now, &mut self.parts[self.now]);
        if self.t >= 1.0 { return new }
        self.t += self.step;
        f(self.was, &mut self.parts[self.was]).blend(new, self.t.min(1.0))
    }
    /// Tells the parts something, without running them.
    pub fn tell(&mut self, mut f: impl FnMut(&mut T)) {
        f(&mut self.parts[self.now]);
        if self.t < 1.0 { f(&mut self.parts[self.was]) }
    }
    /// The same, and those that rest too.
    pub fn tell_all(&mut self, mut f: impl FnMut(&mut T)) {
        for p in &mut self.parts { f(p) }
    }
    pub fn part(&self) -> &T {
        &self.parts[self.now]
    }
}

/// Envelopes don't fade: the next one goes on from where the last one was.
pub struct EnvelopeSlot {
    parts: Vec<Box<dyn Envelope>>,
    now: usize,
}
impl EnvelopeSlot {
    pub fn new(make: &Make) -> Self {
        Self { parts: ENVELOPES.iter().map(|i| (i.make)(make)).collect(), now: 0 }
    }
    /// As a new one, without taking memory.
    pub fn renew(&mut self) {
        self.parts.iter_mut().for_each(|p| p.resume((0.0, synth_dsp::env::Stage::Idle)));
        self.now = 0;
    }
    #[inline]
    pub fn choose(&mut self, part: usize) {
        let part = part.min(self.parts.len() - 1);
        if part != self.now {
            let at = self.parts[self.now].stage();
            self.parts[part].resume(at);
            self.now = part;
        }
    }
    /// Stops at once.
    pub fn stop(&mut self) {
        self.parts[self.now].resume((0.0, synth_dsp::env::Stage::Idle));
    }
    pub fn trigger(&mut self) {
        self.parts[self.now].trigger();
    }
    pub fn release(&mut self) {
        self.parts[self.now].release();
    }
    pub fn active(&self) -> bool {
        self.parts[self.now].stage().1 != synth_dsp::env::Stage::Idle
    }
    #[inline]
    pub fn next(&mut self, set: &EnvelopeSet, sample_rate: f32) -> f32 {
        self.parts[self.now].next(set, sample_rate)
    }
}
