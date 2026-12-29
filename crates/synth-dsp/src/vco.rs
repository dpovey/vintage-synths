//! An oscillator core with saw, triangle and pulse outputs that can be hard-synced and modulated at audio rate.
//! Every step and corner is placed at its exact time between samples and smoothed over the two samples around it,
//! which keeps aliasing down whatever moves the pitch, width or sync. Output is one sample late; run it oversampled.

use crate::unit::{Cycles, Twice};

#[derive(Clone, Default)]
pub struct Vco {
    phase: f32,
    high: bool,
    last: [f32; 3],
}

#[derive(Clone, Copy, Default)]
pub struct VcoOut {
    /// All -1..1; the pulse has its mean removed.
    pub saw: f32,
    pub tri: f32,
    pub pulse: f32,
    /// When this oscillator started a cycle during the sample: how long before the sample's end, 0..1.
    pub wrap: Option<f32>,
}

const SAW: usize = 0;
const TRI: usize = 1;
const PULSE: usize = 2;

/// Up to three waves' steps and corners in the sample that is going out and the one after it.
pub(crate) struct Smear<'a> {
    before: &'a mut [f32; 3],
    pub after: [f32; 3],
}
impl<'a> Smear<'a> {
    pub fn new(before: &'a mut [f32; 3]) -> Self {
        Self { before, after: [0.0; 3] }
    }
    /// A jump of `h`, `d` samples before the newest sample.
    #[inline]
    pub fn step(&mut self, w: usize, h: f32, d: f32) {
        self.before[w] += h * 0.5 * d * d;
        self.after[w] -= h * 0.5 * (1.0 - d) * (1.0 - d);
    }
    /// A change of slope by `m` per sample.
    #[inline]
    pub fn corner(&mut self, w: usize, m: f32, d: f32) {
        self.before[w] += m * d * d * d / 6.0;
        self.after[w] += m * (1.0 - d) * (1.0 - d) * (1.0 - d) / 6.0;
    }
}

#[inline]
fn tri(p: f32) -> f32 {
    if p < 0.5 { 4.0 * p - 1.0 } else { 3.0 - 4.0 * p }
}

impl Vco {
    pub fn at_phase(phase: f32) -> Self {
        Self { phase, ..Self::default() }
    }
    /// Where in its cycle it is, 0..1.
    pub fn phase(&self) -> f32 {
        self.phase
    }

    /// `next`, for a frequency over the oversampled rate: `hz / rate`.
    #[inline]
    pub fn run(&mut self, step: Cycles<Twice>, width: f32, sync: Option<f32>) -> VcoOut {
        self.next(step.0, width, sync)
    }
    /// `dt`: frequency over sample rate. `width`: 0.02 to 0.98. `sync`: another oscillator's `wrap`, which restarts
    /// this one's cycle.
    #[inline]
    pub fn next(&mut self, dt: f32, width: f32, sync: Option<f32>) -> VcoOut {
        let dt = dt.clamp(1e-7, 0.45);
        let w = width.clamp(0.02, 0.98);
        let mut out = self.last;
        let mut s = Smear::new(&mut out);
        let mut wrap = None;
        // the width moved past the phase since the last sample
        if (self.phase < w) != self.high {
            s.step(PULSE, if self.high { -2.0 } else { 2.0 }, 1.0);
            self.high = !self.high;
        }
        let first = 1.0 - sync.unwrap_or(0.0);
        self.advance(first, 1.0 - first, dt, w, &mut s, &mut wrap);
        if let Some(d) = sync {
            s.step(SAW, -2.0 * self.phase, d);
            s.step(TRI, -1.0 - tri(self.phase), d);
            if self.phase >= 0.5 { s.corner(TRI, 8.0 * dt, d) }
            if !self.high { s.step(PULSE, 2.0, d) }
            self.phase = 0.0;
            self.high = true;
            wrap = Some(d);
            self.advance(d, 0.0, dt, w, &mut s, &mut wrap);
        }
        let mut after = s.after;
        after[SAW] += 2.0 * self.phase - 1.0;
        after[TRI] += tri(self.phase);
        after[PULSE] += if self.high { 1.0 } else { -1.0 } - (2.0 * w - 1.0);
        self.last = after;
        VcoOut { saw: out[SAW], tri: out[TRI], pulse: out[PULSE], wrap }
    }

    /// Runs `len` of a sample that is followed by `rest` before the sample's end.
    #[inline]
    fn advance(&mut self, len: f32, rest: f32, dt: f32, w: f32, s: &mut Smear, wrap: &mut Option<f32>) {
        let mut left = len;
        // At most three corners fit in a sample. A length or a step that isn't a number would find another one for ever.
        for _ in 0..8 {
            let mut edge = 1.0f32;
            if self.phase < 0.5 { edge = 0.5 }
            if self.phase < w { edge = edge.min(w) }
            let t = (edge - self.phase) / dt;
            if t > left {
                self.phase += left * dt;
                return;
            }
            left -= t;
            let d = (left + rest).clamp(0.0, 1.0);
            self.phase = edge;
            if edge == w && self.high {
                s.step(PULSE, -2.0, d);
                self.high = false;
            }
            if edge == 0.5 { s.corner(TRI, -8.0 * dt, d) }
            if edge == 1.0 {
                s.step(SAW, -2.0, d);
                s.corner(TRI, 8.0 * dt, d);
                if !self.high { s.step(PULSE, 2.0, d) }
                self.phase = 0.0;
                self.high = true;
                *wrap = Some(d);
            }
        }
    }
}

/// A waveform as a mono synth of 1970 makes it from the outputs of a `Vco`, with the traces and uneven widths of a real one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Triangle,
    /// Triangle and sawtooth mixed.
    Shark,
    /// A saw upside down.
    Fall,
    Saw,
    Square,
    Wide,
    Narrow,
}

impl Shape {
    /// The share of the cycle the pulse is high. The square's and the narrow one's are measured.
    pub fn width(self) -> f32 {
        match self {
            Shape::Wide => 0.35,
            Shape::Narrow => 0.166,
            Shape::Square => 0.482,
            _ => 0.5,
        }
    }
    #[inline]
    pub fn of(self, o: &VcoOut) -> f32 {
        match self {
            // both measured: the triangle has a trace of saw
            Shape::Triangle => 0.973 * o.tri + 0.027 * o.saw,
            Shape::Shark => 0.83 * o.tri + 0.17 * o.saw,
            Shape::Fall => -o.saw,
            Shape::Saw => o.saw,
            Shape::Square | Shape::Wide | Shape::Narrow => o.pulse,
        }
    }
    /// The same shape as modulation, within -1 to 1. The triangle has no step and the square goes as far down as up.
    #[inline]
    pub fn modulation(self, o: &VcoOut) -> f32 {
        let width = self.width();
        match self {
            Shape::Triangle => o.tri,
            Shape::Square => o.pulse + 2.0 * width - 1.0,
            // an uneven pulse swings further to one side; it must not pass the range
            Shape::Wide | Shape::Narrow => o.pulse * 0.5 / width.max(1.0 - width),
            _ => self.of(o),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_a_number_is_over_in_two_samples() {
        for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            // a sync is what another oscillator gave: a share, or not a number if that was fed one
            for (dt, width, sync) in [(odd, 0.5, None), (0.01, odd, None), (0.01, 0.5, Some(f32::NAN)), (odd, odd, Some(f32::NAN))] {
                for phase in [0.0, 0.3, 0.7] {
                    let mut v = Vco::at_phase(phase);
                    v.next(0.01, 0.5, None);
                    v.next(dt, width, sync);
                    v.next(0.01, 0.5, None);
                    for _ in 0..300 {
                        let o = v.next(0.01, 0.5, None);
                        assert!([o.saw, o.tri, o.pulse].iter().all(|x| x.abs() < 1.5), "{dt} {width} {sync:?} from {phase}: {} {} {}", o.saw, o.tri, o.pulse);
                    }
                }
            }
        }
    }
    #[test]
    fn the_fastest_wave_loses_no_cycle() {
        for width in [0.02, 0.25, 0.5, 0.98] {
            let mut v = Vco::default();
            let starts = (0..10_000).filter(|_| v.next(0.45, width, None).wrap.is_some()).count();
            assert!((4499..=4501).contains(&starts), "{width}: {starts}");
        }
    }
}
