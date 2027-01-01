//! Loudspeakers that are instruments: a cone in a cabinet, a cone that shakes springs, one that drives a gong, and one whose sounding
//! board carries tuned strings. Each takes the sound that goes into it and gives what is heard, at the host's rate, and stays bounded
//! whatever goes in. Nothing here is measured on a real one: notes/findings.md says what is known of them and what is only plausible.

use crate::multimode::{Svf, Tuned};
use crate::springs::Springs;
use std::f32::consts::{FRAC_1_SQRT_2, TAU};

/// Straight at first, then bent, never past 1.
#[inline]
fn soft(x: f32) -> f32 {
    x / (1.0 + x * x).sqrt()
}

/// An ordinary loudspeaker of paper: no deep bass, a little forward in the middle, no treble. Pushed, its cone moves unevenly.
#[derive(Clone)]
pub struct Cone {
    foot: (Svf, Tuned),
    middle: (Svf, Tuned),
    edge: (Svf, Tuned),
    top: (Svf, Tuned),
}
impl Cone {
    pub fn new(sr: f32) -> Self {
        let at = |hz: f32, q: f32| (Svf::default(), Tuned::new(hz.min(0.45 * sr), q, sr));
        Self { foot: at(62.0, 0.9), middle: at(1700.0, 1.1), edge: at(3300.0, 2.6), top: at(6800.0, FRAC_1_SQRT_2) }
    }
    pub fn clear(&mut self) {
        for f in [&mut self.foot, &mut self.middle, &mut self.edge, &mut self.top] { f.0.reset() }
    }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let x = self.foot.0.next(x, &self.foot.1).high;
        // the coil leaves its magnet a little sooner on one side; the mean that this adds is too slow to be heard
        let x = 1.6 * soft((x + 0.06 * x * x / (1.0 + x * x)) / 1.6);
        let x = x + 0.35 * self.middle.0.next(x, &self.middle.1).band + 0.12 * self.edge.0.next(x, &self.edge.1).band;
        self.top.0.next(x, &self.top.1).low
    }
}

/// A loudspeaker whose cone shakes a bundle of long springs, which go on after it. Little gets into them at either end of the range.
pub struct SpringSpeaker {
    springs: [Springs; 3],
    into: (Svf, Tuned),
    level: f32,
}
impl SpringSpeaker {
    pub fn new(sr: f32) -> Self {
        // six springs of different lengths, so that their echoes don't fall together
        let springs = [([0.0331, 0.0412], 3.4), ([0.0287, 0.0466], 4.1), ([0.0373, 0.0529], 4.8)].map(|(pass, decay)| Springs::new(sr, pass, decay));
        Self { springs, into: (Svf::default(), Tuned::new(620.0, 0.6, sr)), level: 0.0 }
    }
    pub fn clear(&mut self) {
        self.springs.iter_mut().for_each(Springs::clear);
        self.into.0.reset();
        self.level = 0.0;
    }
    /// How much still moves.
    pub fn level(&self) -> f32 { self.level }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let x = soft(1.7 * self.into.0.next(x, &self.into.1).band);
        let y = 0.42 * self.springs.iter_mut().map(|s| s.next(x)).sum::<f32>();
        self.level = y.abs().max(self.level * 0.9995);
        y
    }
}

/// The ways a plate has of swinging, each on its own: a resonator that turns a little in every sample and shrinks a little.
struct Modes<const N: usize> {
    re: [f32; N],
    im: [f32; N],
    cos: [f32; N],
    sin: [f32; N],
    /// How hard it is driven, and how well it is heard.
    into: [f32; N],
    out: [f32; N],
}
impl<const N: usize> Modes<N> {
    /// `of`: pitch, seconds to fall by 60 dB, and how well it is heard.
    fn new(sr: f32, of: impl Fn(usize) -> (f32, f32, f32)) -> Self {
        let mut m = Self { re: [0.0; N], im: [0.0; N], cos: [0.0; N], sin: [0.0; N], into: [0.0; N], out: [0.0; N] };
        for i in 0..N {
            let (hz, s, out) = of(i);
            let shrink = 10f32.powf(-3.0 / (s * sr));
            let turn = TAU * hz / sr;
            (m.cos[i], m.sin[i]) = (shrink * turn.cos(), shrink * turn.sin());
            // at its own pitch every one comes to about as much, and a pitch between two still moves both
            m.into[i] = (1.0 - shrink) * 50.0;
            m.out[i] = if hz < 0.45 * sr { out } else { 0.0 };
        }
        m
    }
    fn clear(&mut self) {
        (self.re, self.im) = ([0.0; N], [0.0; N]);
    }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let mut y = [0.0; N];
        for i in 0..N {
            let re = self.re[i] * self.cos[i] - self.im[i] * self.sin[i] + self.into[i] * x;
            self.im[i] = self.re[i] * self.sin[i] + self.im[i] * self.cos[i];
            self.re[i] = re;
            y[i] = self.im[i] * self.out[i];
        }
        y.iter().sum()
    }
}

const LOW: usize = 72;
const HIGH: usize = 40;

/// A loudspeaker whose cone is a gong, driven at its middle. It is slow to start, goes on by itself, and played loudly it hands what its
/// low swings have to a crowd of high ones, which come after them as a wash.
pub struct Gong {
    low: Modes<LOW>,
    high: Modes<HIGH>,
    /// Straight from the coil: the plate moves as one a little before it rings.
    plate: (Svf, Tuned),
    /// The square of how far it bends, and how soon the high swings follow it.
    bent: f32,
    climb: f32,
    /// As much noise for each mode at any sample rate.
    wash: f32,
    /// Now, and as it began.
    dice: [crate::Noise; 2],
    level: f32,
}
impl Gong {
    pub fn new(sr: f32) -> Self {
        // a plate's swings lie evenly over the pitches, a few hertz to a side of where they should
        let mut dice = crate::Noise::new(0x6f6e);
        let off: [f32; LOW + HIGH] = std::array::from_fn(|_| dice.next());
        let low = Modes::new(sr, |i| (58.0 + 13.0 * i as f32 + 6.0 * off[i], 6.5 / (1.0 + 0.022 * i as f32), 1.0 / (1.0 + 0.011 * i as f32) * if i % 2 == 0 { 1.0 } else { -1.0 }));
        let high = Modes::new(sr, |i| {
            let hz = 1050.0 * (1.0 + 0.042 * off[LOW + i]) * 1.043f32.powi(i as i32);
            (hz, 3.4 * (1050.0 / hz).powf(0.6), if i % 3 == 0 { -1.0 } else { 1.0 })
        });
        let at = |hz: f32, q: f32| (Svf::default(), Tuned::new(hz, q, sr));
        Self { low, high, plate: at(540.0, 0.7), bent: 0.0, climb: 1.0 - (-1.0 / (0.18 * sr)).exp(), wash: (sr / 48000.0).sqrt(), dice: [dice.clone(), dice], level: 0.0 }
    }
    pub fn clear(&mut self) {
        self.low.clear();
        self.high.clear();
        self.plate.0.reset();
        self.bent = 0.0;
        self.dice[0] = self.dice[1].clone();
        self.level = 0.0;
    }
    pub fn level(&self) -> f32 { self.level }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let x = 1.5 * soft(x / 1.5);
        let low = 1.2 * soft(self.low.next(x) / 1.2);
        // a plate bent far enough swings without order, and the energy climbs from mode to mode: here it is noise, by the square of how far
        // it bends, a moment later
        self.bent += (low * low - self.bent) * self.climb;
        let push = self.wash * self.dice[0].next() * self.bent;
        let high = 1.2 * soft(self.high.next(0.9 * push + 0.03 * x) / 1.2);
        let y = 0.75 * low + 0.6 * high + 0.1 * self.plate.0.next(x, &self.plate.1).band;
        self.level = y.abs().max(self.level * 0.9997);
        y
    }
}

/// Strings to a side of the palme, a semitone apart, and the lowest: the B below middle C.
pub const STRINGS: usize = 12;
const LOWEST: f32 = 59.0;

/// One face of it: strings that sound when their own pitch or one of its overtones is played, and go on for some seconds.
struct Face {
    line: Vec<f32>,
    /// Where each string's part of the line starts, how long it is, and where it is now.
    parts: [(usize, usize); STRINGS],
    at: [usize; STRINGS],
    between: [f32; STRINGS],
    keep: [f32; STRINGS],
    dull: [f32; STRINGS],
    soft_k: f32,
}
impl Face {
    fn new(sr: f32, cents: f32) -> Self {
        let mut parts = [(0, 0); STRINGS];
        let (mut between, mut keep) = ([0.0; STRINGS], [0.0; STRINGS]);
        let soft_k = 1.0 - (-TAU * 7000.0 / sr).exp();
        let mut from = 0;
        for i in 0..STRINGS {
            let hz = crate::note_hz(LOWEST + i as f32 + cents * [1.0, -0.6, 0.4, -1.0][i % 4] / 100.0);
            // the filter for the loss is late by this much, and reading between two samples by the rest
            let late = (1.0 - soft_k) / soft_k;
            let whole = sr / hz - late;
            parts[i] = (from, whole as usize);
            between[i] = whole.fract();
            keep[i] = 10f32.powf(-3.0 / (hz * (6.5 - 0.15 * i as f32)));
            from += parts[i].1 + 1;
        }
        Self { line: vec![0.0; from], parts, at: [0; STRINGS], between, keep, dull: [0.0; STRINGS], soft_k }
    }
    fn clear(&mut self) {
        self.line.fill(0.0);
        self.dull = [0.0; STRINGS];
    }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let mut sum = 0.0;
        for i in 0..STRINGS {
            let (from, n) = self.parts[i];
            let line = &mut self.line[from..=from + n];
            let at = self.at[i];
            // the oldest sample but one, and the oldest
            let (new, old) = (line[if at == n { 0 } else { at + 1 }], line[at]);
            let y = new + (old - new) * self.between[i];
            self.dull[i] += (y - self.dull[i]) * self.soft_k;
            line[at] = self.keep[i] * self.dull[i] + (1.0 - self.keep[i]) * 5.0 * x;
            self.at[i] = if at == n { 0 } else { at + 1 };
            sum += y;
        }
        sum
    }
}

/// A loudspeaker that shakes the bridges of a hollow body with twelve tuned strings on either face. Whatever is played leaves some of them
/// sounding. The two faces move against each other, and what is played is heard through the body only faintly.
pub struct Palme {
    faces: [Face; 2],
    body: [(Svf, Tuned); 3],
    foot: (Svf, Tuned),
    level: f32,
}
impl Palme {
    pub fn new(sr: f32) -> Self {
        let at = |hz: f32, q: f32| (Svf::default(), Tuned::new(hz, q, sr));
        Self { faces: [Face::new(sr, 1.5), Face::new(sr, -2.5)], body: [at(205.0, 3.0), at(415.0, 2.2), at(1150.0, 1.0)], foot: at(120.0, FRAC_1_SQRT_2), level: 0.0 }
    }
    pub fn clear(&mut self) {
        self.faces.iter_mut().for_each(Face::clear);
        self.body.iter_mut().for_each(|b| b.0.reset());
        self.foot.0.reset();
        self.level = 0.0;
    }
    pub fn level(&self) -> f32 { self.level }
    /// Left and right of it.
    #[inline]
    pub fn next(&mut self, x: f32) -> [f32; 2] {
        let x = 1.5 * soft(self.foot.0.next(x, &self.foot.1).high / 1.5);
        let body = self.body.iter_mut().map(|(f, t)| f.next(x, t).band).sum::<f32>();
        let [front, back] = &mut self.faces;
        let (front, back) = (front.next(x), back.next(-x));
        let near = 0.16 * body;
        let y = [0.5 * (front - 0.35 * back) + near, 0.5 * (0.35 * front - back) + near];
        self.level = y[0].abs().max(y[1].abs()).max(self.level * 0.9997);
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::note_hz;

    const SR: f32 = 48000.0;
    fn sine(hz: f32, level: f32, on: f32, all: f32) -> impl Iterator<Item = f32> {
        (0..(all * SR) as usize).map(move |i| {
            let s = i as f32 / SR;
            let edge = (s / 0.01).min((on - s) / 0.01).clamp(0.0, 1.0);
            level * edge * (TAU * hz * s).sin()
        })
    }
    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }
    fn part(x: &[f32], from: f32, to: f32) -> &[f32] {
        &x[(from * SR) as usize..(to * SR) as usize]
    }

    /// Everything that could make one run away: far too loud a sound, noise, a step, a spike that isn't a number's worth, and its own pitches.
    #[test]
    fn stay_bounded_whatever_goes_in() {
        for sr in [44100.0, 96000.0] {
            let (mut c, mut s, mut g, mut p) = (Cone::new(sr), SpringSpeaker::new(sr), Gong::new(sr), Palme::new(sr));
            let mut dice = crate::Noise::new(3);
            let mut most = [0.0f32; 4];
            for i in 0..(12.0 * sr) as usize {
                let t = i as f32 / sr;
                let x = match (t * 0.5) as usize {
                    0 => 20.0 * dice.next(),
                    1 => if (note_hz(LOWEST) * t).fract() < 0.5 { 20.0 } else { -20.0 },
                    2 => 20.0,
                    3 => 1000.0 * (TAU * (30.0 + 3000.0 * (t - 6.0)) * t).sin(),
                    4 => 0.0,
                    _ => 5.0 * (TAU * 113.0 * t).sin(),
                };
                let y = p.next(x);
                for (m, y) in most.iter_mut().zip([c.next(x), s.next(x), g.next(x), y[0].abs().max(y[1].abs())]) { *m = m.max(y.abs()) }
            }
            println!("most {most:.2?} at {sr}");
            assert!(most.iter().all(|m| m.is_finite() && *m < 9.0), "{most:?}");
        }
    }

    #[test]
    fn go_on_after_the_sound_and_then_end() {
        let x: Vec<f32> = sine(note_hz(69.0), 0.5, 1.0, 25.0).collect();
        let (mut s, mut g, mut p, mut c) = (SpringSpeaker::new(SR), Gong::new(SR), Palme::new(SR), Cone::new(SR));
        let all: [Vec<f32>; 4] = [x.iter().map(|x| s.next(*x)).collect(), x.iter().map(|x| g.next(*x)).collect(), x.iter().map(|x| p.next(*x)[0]).collect(), x.iter().map(|x| c.next(*x)).collect()];
        let tail = |y: &[f32]| 20.0 * (rms(part(y, 1.5, 1.7)) / rms(part(y, 0.6, 0.9))).log10();
        let got = [0, 1, 2, 3].map(|i| tail(&all[i]));
        println!("half a second later {got:.1?} dB; levels {:.3?}", all.each_ref().map(|y| rms(part(y, 0.6, 0.9))));
        assert!(got[..3].iter().all(|d| (-35.0..-0.5).contains(d)) && got[3] < -90.0, "{got:?}");
        for y in &all { assert!(rms(part(y, 24.5, 25.0)) < 2e-4, "{}", rms(part(y, 24.5, 25.0))) }
    }

    /// A string answers its own pitch, its octaves and little else.
    #[test]
    fn the_palme_answers_its_strings() {
        let after = |note: f32| {
            let mut p = Palme::new(SR);
            let y: Vec<f32> = sine(note_hz(note), 0.5, 1.5, 2.5).map(|x| p.next(x)[0]).collect();
            rms(part(&y, 1.8, 2.3))
        };
        let (own, octave, between, below) = (after(64.0), after(76.0), after(64.5), after(40.0));
        println!("own {own:.4} octave {octave:.4} between {between:.4} two octaves below {below:.4}");
        assert!(own > 6.0 * between && octave > 3.0 * between && own > 6.0 * below);
    }

    /// Slow to start, and louder playing brings a wash of high notes that softer playing lacks.
    #[test]
    fn the_gong_starts_slowly_and_blooms_when_it_is_loud() {
        let high = |level: f32| {
            let mut g = Gong::new(SR);
            let mut f = (Svf::default(), Tuned::new(2000.0, 0.7, SR));
            let y: Vec<f32> = sine(195.0, level, 3.0, 3.0).map(|x| g.next(x)).collect();
            let h: Vec<f32> = y.iter().map(|y| f.0.next(*y, &f.1).high).collect();
            (rms(part(&y, 0.0, 0.05)) / rms(part(&y, 2.0, 3.0)), rms(part(&h, 2.0, 3.0)) / rms(part(&y, 2.0, 3.0)))
        };
        let ((slow, soft), (_, loud)) = (high(0.03), high(1.0));
        println!("after 50 ms {slow:.3} of its level; high part {soft:.4} soft, {loud:.4} loud");
        assert!(slow < 0.6 && loud > 3.0 * soft);
    }

    #[test]
    fn are_silent_once_cleared() {
        let (mut c, mut s, mut g, mut p) = (Cone::new(SR), SpringSpeaker::new(SR), Gong::new(SR), Palme::new(SR));
        for x in sine(300.0, 1.0, 0.2, 0.2) { c.next(x); s.next(x); g.next(x); p.next(x); }
        (c.clear(), s.clear(), g.clear(), p.clear());
        assert!((0..9000).all(|_| c.next(0.0) == 0.0 && s.next(0.0) == 0.0 && g.next(0.0) == 0.0 && p.next(0.0) == [0.0; 2]));
        assert_eq!([s.level(), g.level(), p.level()], [0.0; 3]);
    }

    #[test]
    #[ignore = "a measurement"]
    fn cost() {
        let x: Vec<f32> = sine(300.0, 0.5, 20.0, 20.0).collect();
        let time = |name: &str, f: &mut dyn FnMut(f32) -> f32| {
            let t = std::time::Instant::now();
            let sum: f32 = x.iter().map(|x| f(*x)).sum();
            println!("{name}: {:.2} % of a core ({sum:.1})", t.elapsed().as_secs_f32() / 20.0 * 100.0);
        };
        let (mut c, mut s, mut g, mut p) = (Cone::new(SR), SpringSpeaker::new(SR), Gong::new(SR), Palme::new(SR));
        time("cone", &mut |x| c.next(x));
        time("springs", &mut |x| s.next(x));
        time("gong", &mut |x| g.next(x));
        time("palme", &mut |x| p.next(x)[0]);
    }
}
