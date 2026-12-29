//! Two pitch shifters, one for each side, each in a loop with a delay: what comes out goes in again, a little sharper or flatter each time.
//!
//! Sound goes into a memory at one speed and is read at another, so the place it is read from drifts, and has to jump back now and then.
//! How the jump is hidden is most of the sound. [`Vintage`] does it as the Eventide H910 of 1975 did, in that machine's own samples of 33.5 kHz
//! and 10 bits: see `notes/pitch-shifter.md`. [`Clean`] fades all the time between two places half a window apart, at the host's rate.
//!
//! Nothing here allocates after [`Shifter::new`].

use crate::{fx::Line, oversample::Decimate2, sinc::Sinc};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Side {
    /// How strongly the input goes in, as a factor.
    pub level: f32,
    /// How much of the sound is left after once round the loop. The clean sound doesn't end from 1 on, the old one from 1.015 (`KEPT`).
    pub feedback: f32,
    /// -1200 to 1200, each time round.
    pub cents: f32,
    /// The pitch swaps between this many cents above and below, so that a room doesn't howl.
    pub wander: f32,
    /// Added to what the shifting itself takes: about 12 ms in the clean sound, 15 to 46 in the old one.
    pub delay_s: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub on: bool,
    pub clean: bool,
    /// The right side does as the left.
    pub link: bool,
    pub sides: [Side; 2],
    pub dry: f32,
    pub wet: f32,
}
impl Settings {
    /// How long it goes on after its input, until it is 60 dB down; none if it doesn't end.
    pub fn tail_s(&self) -> Option<f32> {
        if !self.on || self.wet == 0.0 { return Some(0.0) }
        let mut longest = 0.0f32;
        for s in &self.sides[..if self.link { 1 } else { 2 }] {
            if s.feedback >= 0.99 { return None }
            let rounds = 1.0 + 0.001f32.ln() / s.feedback.max(0.001).ln();
            longest = longest.max(rounds * (s.delay_s + 2.0 * SPAN as f32 / RATE as f32));
        }
        Some(longest)
    }
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Reading {
    /// The converter clips, or has in the last tenth of a second.
    pub limit: [bool; 2],
    pub ratio: [f32; 2],
}

pub const LONGEST_S: f32 = 0.125;
/// The level at which the loop clips: 6 dB above the host's full scale, since what goes round adds up.
const FULL: f32 = 2.0;
const HUSH: f32 = 1e-6;
/// The delay moves by this much before the wander turns round.
const WANDER_S: f32 = 16.0 / RATE as f32;

/// The machine's sample rate.
const RATE: f64 = 33_500.0;
/// The read point drifts through this many samples. A splice takes as many steps of the output.
const SPAN: i64 = 1024;
const HALF: i64 = SPAN / 2;
/// Past the end by this much before it jumps back, so that a pitch that wanders about 0 doesn't jump to and fro.
const SLACK: i64 = 64;
/// 1024 levels, 0 among them.
const STEPS: f32 = 511.0;
/// The compressor stops turning up here: 40 dB.
const FLOOR: f32 = 0.01;
const DETECTOR_S: f32 = 0.01;
/// The filters before and after the converters, as Hz and Q. The two after make up for the treble that holding each sample takes off, and keep out the
/// copies of it above 16.75 kHz, which would come back as treble the next time round. Fitted so that a tone gains next to nothing once round, copies and all.
const BEFORE: (f32, f32) = (17_000.0, 0.77);
const AFTER: [(f32, f32); 2] = [(20_707.0, 0.417), (14_397.0, 1.847)];
/// What the old sound's loop keeps besides: more than makes up for what the filters still add near 11.5 kHz, at 32 and 44.1 kHz.
const KEPT: f32 = 0.985;

/// The clean sound's window.
const WINDOW_S: f32 = 0.025;
const SINC: usize = 8;
/// The nearest it can read: the kernel is twice as long an octave up.
const NEAREST: f32 = 2.0 * SINC as f32 + 1.0;

/// The pitch of one side.
#[derive(Clone, Copy)]
struct Motion {
    cents: Option<f32>,
    sign: f32,
    moved_s: f32,
}
impl Motion {
    fn new(sign: f32) -> Self {
        // starts in the middle of its first turn
        Self { cents: None, sign, moved_s: 0.5 * WANDER_S }
    }
    #[inline]
    fn ratio(&mut self, s: &Side, k: f32, sr: f32) -> f64 {
        let cents = self.cents.get_or_insert(s.cents);
        *cents += (s.cents - *cents) * k;
        if (s.cents - *cents).abs() < 1e-3 { *cents = s.cents }
        self.moved_s += s.wander * std::f32::consts::LN_2 / 1200.0 / sr;
        if self.moved_s >= WANDER_S { (self.moved_s, self.sign) = (0.0, -self.sign) }
        ((*cents + self.sign * s.wander) as f64 / 1200.0).exp2()
    }
}

/// A reader, and the one it takes over from.
struct Fading<R> {
    now: R,
    old: Option<R>,
    t: f32,
    step: f32,
}
impl<R: Copy> Fading<R> {
    fn new(r: R, sr: f32) -> Self {
        Self { now: r, old: None, t: 1.0, step: 1.0 / (0.012 * sr) }
    }
    /// Only one that is `heard` needs the fade.
    fn to(&mut self, r: R, heard: bool) {
        (self.old, self.now, self.t) = (heard.then_some(self.now), r, 0.0);
    }
    /// The weights of the old and the new one, for the next sample.
    #[inline]
    fn weights(&mut self) -> [f32; 2] {
        if self.old.is_none() { return [0.0, 1.0] }
        self.t += self.step;
        if self.t >= 1.0 { (self.old, self.t) = (None, 1.0) }
        [1.0 - self.t, self.t]
    }
}

/// A low-pass of two poles.
#[derive(Clone, Default)]
struct TwoPoles {
    b: f32,
    a: [f32; 2],
    z: [f32; 2],
}
impl TwoPoles {
    fn new((hz, q): (f32, f32), sr: f32) -> Self {
        let g = (std::f32::consts::PI * hz.min(0.45 * sr) / sr).tan();
        let n = 1.0 / (1.0 + g / q + g * g);
        Self { b: g * g * n, a: [2.0 * (g * g - 1.0) * n, (1.0 - g / q + g * g) * n], z: [0.0; 2] }
    }
    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b * x + self.z[0];
        self.z = [2.0 * self.b * x - self.a[0] * y + self.z[1], self.b * x - self.a[1] * y];
        y
    }
}

/// How far the compressor turns down, and the expander again up. Both listen to the sound between them, in the machine's own samples, so what one
/// does the other undoes to the last bit. An expander that heard the host's samples would be ahead inside a click, and keep it going.
#[derive(Clone, Copy)]
struct Detector {
    square: f32,
    k: f32,
}
impl Detector {
    fn new(sr: f32) -> Self {
        Self { square: 0.0, k: 1.0 - (-1.0 / (DETECTOR_S * sr)).exp() }
    }
    /// 1 for a sine at full scale.
    #[inline]
    fn gain(&self) -> f32 {
        (2.0 * self.square).sqrt().max(FLOOR)
    }
    #[inline]
    fn hear(&mut self, x: f32) {
        self.square += (x * x - self.square) * self.k;
    }
}

/// Where the machine reads. Its output holds each sample until the next, however long that is at this pitch.
#[derive(Clone, Copy)]
struct Pointer {
    /// Counts written samples, as `Vintage::written` does.
    main: i64,
    /// Where `main` was half a span ago: the copy that is heard except in a splice.
    copy: i64,
    base: i64,
    since: i64,
    /// Until the next sample, in samples.
    wait: f64,
    expand: Detector,
    held: f32,
}
impl Pointer {
    fn new(base: i64) -> Self {
        let main = -base - HALF;
        Self { main, copy: main - HALF, base, since: SPAN, wait: 1.0, expand: Detector::new(RATE as f32), held: 0.0 }
    }
    fn moved(self, base: i64) -> Self {
        let by = self.base - base;
        Self { main: self.main + by, copy: self.copy + by, base, ..self }
    }
    #[inline]
    fn step(&mut self, line: &Line, written: i64) {
        self.main += 1;
        self.copy += 1;
        self.since = (self.since + 1).min(SPAN);
        // here only `main` is heard
        if self.since == HALF { self.copy = self.main - HALF }
        let drift = written - self.main - self.base;
        if self.since == SPAN && !(0..=SPAN + SLACK).contains(&drift) {
            self.main -= if drift < 0 { SPAN } else { -SPAN };
            self.since = 0;
        } else if drift < 0 {
            // it turned round in the middle of a splice
            self.main = written - self.base;
        }
        let share = (HALF - (self.since - HALF).abs()) as f32 / HALF as f32;
        let read = |at: i64| line.read((written - at) as usize);
        let mut x = read(self.copy) * (1.0 - share);
        if share > 0.0 { x += read(self.main) * share }
        self.held = x * self.expand.gain();
        self.expand.hear(x);
    }
    /// The mean of the output over the next `length` samples.
    #[inline]
    fn over(&mut self, length: f64, line: &Line, written: i64) -> f32 {
        let (mut left, mut sum) = (length, 0.0);
        while self.wait <= left {
            sum += self.held * self.wait as f32;
            left -= self.wait;
            self.wait = 1.0;
            self.step(line, written);
        }
        self.wait -= left;
        (sum + self.held * left as f32) / length as f32
    }
}

/// One side of the machine.
struct Vintage {
    before: TwoPoles,
    /// The latest of the host's samples, for reading between them.
    recent: [f32; 2 * SINC],
    /// Until the machine's next sample, in the host's.
    wait: f64,
    compress: Detector,
    line: Line,
    written: i64,
    read: Fading<Pointer>,
    halve: Decimate2,
    after: [TwoPoles; 2],
    sr: f64,
    out: f32,
}
impl Vintage {
    fn new(sr: f32) -> Self {
        Self {
            before: TwoPoles::new(BEFORE, sr), recent: [0.0; 2 * SINC], wait: 0.0, compress: Detector::new(RATE as f32),
            line: Line::new((LONGEST_S as f64 * RATE) as usize + 4 * SPAN as usize), written: 0, read: Fading::new(Pointer::new(1), sr),
            halve: Decimate2::default(), after: AFTER.map(|f| TwoPoles::new(f, 2.0 * sr)), sr: sr as f64, out: 0.0,
        }
    }
    fn base(&self, delay_s: f32) -> i64 {
        // what reading between the host's samples and leaving their rate again take
        let taken = (SINC as f64 + Decimate2::DELAY as f64) / self.sr;
        (((delay_s as f64 - taken) * RATE).round() as i64).max(1)
    }
    fn clear(&mut self) {
        self.before.z = [0.0; 2];
        self.after.iter_mut().for_each(|f| f.z = [0.0; 2]);
        (self.recent, self.wait, self.written, self.out) = ([0.0; 2 * SINC], 0.0, 0, 0.0);
        self.compress.square = 0.0;
        self.line.clear();
        self.halve.reset();
        (self.read.now, self.read.old) = (Pointer::new(self.read.now.base), None);
    }
    /// Its output, and whether the converter clipped.
    #[inline]
    fn next(&mut self, x: f32, ratio: f64, sinc: &Sinc) -> (f32, bool) {
        self.recent.copy_within(1.., 0);
        self.recent[2 * SINC - 1] = self.before.process(x);
        let mut clipped = false;
        while self.wait < 1.0 {
            let [x] = sinc.read(self.wait as f32, 1.0, |i| [self.recent[(i + SINC as isize - 1) as usize]]);
            let x = x / (FULL * self.compress.gain());
            clipped |= x.abs() > 1.0;
            // it counts up to the level, so what is between two counts takes the lower: also what lets a loop below 100 % end in silence
            let x = (x.clamp(-1.0, 1.0) * STEPS).trunc() / STEPS;
            self.compress.hear(x);
            self.line.push(x);
            self.written += 1;
            self.wait += self.sr / RATE;
        }
        self.wait -= 1.0;

        let length = ratio * RATE / (2.0 * self.sr);
        let [old, new] = self.read.weights();
        let mut two = [0.0; 2];
        for y in &mut two {
            *y = new * self.read.now.over(length, &self.line, self.written);
            if let Some(r) = &mut self.read.old { *y += old * r.over(length, &self.line, self.written) }
        }
        let two = two.map(|y| self.after.iter_mut().fold(y, |y, f| f.process(y)));
        self.out = self.halve.process(two[0], two[1]) * FULL;
        (self.out, clipped)
    }
}

/// Where the clean sound reads: at two places, half a window apart.
#[derive(Clone, Copy)]
struct Taps {
    /// 0..1 through the window.
    phase: f64,
    /// In samples.
    base: f32,
}
impl Taps {
    #[inline]
    fn next(&mut self, ratio: f64, window: f32, line: &Line, sinc: &Sinc) -> f32 {
        let y = [0.0, 0.5].map(|by| {
            let q = (self.phase + by).fract() as f32;
            let delay = self.base as f64 + q as f64 * window as f64;
            let whole = delay as isize;
            let [x] = sinc.read((1.0 - (delay - whole as f64)) as f32, (1.0 / ratio as f32).min(1.0), |i| [line.read((whole + 1 - i) as usize)]);
            x * (std::f32::consts::PI * q).sin().powi(2)
        });
        self.phase = (self.phase - (ratio - 1.0) / window as f64).rem_euclid(1.0);
        y[0] + y[1]
    }
}

/// One side of the clean sound.
struct Clean {
    line: Line,
    read: Fading<Taps>,
    window: f32,
    sr: f32,
    out: f32,
}
impl Clean {
    const START: Taps = Taps { phase: 0.0, base: NEAREST };
    fn new(sr: f32) -> Self {
        let window = WINDOW_S * sr;
        Self { line: Line::new((LONGEST_S * sr + window + 3.0 * NEAREST) as usize), read: Fading::new(Self::START, sr), window, sr, out: 0.0 }
    }
    fn base(&self, delay_s: f32) -> f32 {
        (delay_s * self.sr).max(NEAREST)
    }
    fn clear(&mut self) {
        self.line.clear();
        (self.read.now, self.read.old, self.out) = (Taps { phase: 0.0, ..self.read.now }, None, 0.0);
    }
    /// Its output, and whether the loop clipped.
    #[inline]
    fn next(&mut self, x: f32, feedback: f32, ratio: f64, sinc: &Sinc) -> (f32, bool) {
        let [old, new] = self.read.weights();
        let mut y = new * self.read.now.next(ratio, self.window, &self.line, sinc);
        if let Some(r) = &mut self.read.old { y += old * r.next(ratio, self.window, &self.line, sinc) }
        let x = x + feedback * y;
        self.line.push(clip(x));
        self.out = y;
        (y, x.abs() > FULL)
    }
}
/// Straight to within a thousandth up to half of `FULL`, which it never passes.
#[inline]
fn clip(x: f32) -> f32 {
    let x2 = (x / FULL) * (x / FULL);
    let x8 = (x2 * x2) * (x2 * x2);
    x / (1.0 + x8).sqrt().sqrt().sqrt()
}

pub struct Shifter {
    vintage: [Vintage; 2],
    clean: [Clean; 2],
    motion: [Motion; 2],
    sinc: Sinc,
    /// Level and feedback of each side, then dry and wet.
    knobs: Option<[f32; 6]>,
    /// How far it is switched on, and how far to the clean sound.
    on: f32,
    modern: f32,
    linked: bool,
    k: f32,
    step: f32,
    sr: f32,
    /// For how many samples nothing went in or came out.
    quiet: usize,
    /// Nothing has gone through since it was made or cleared: it starts as it is set, without a fade.
    fresh: bool,
    limit: [usize; 2],
    ratio: [f32; 2],
}

impl Shifter {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate;
        Self {
            vintage: [0, 1].map(|_| Vintage::new(sr)), clean: [0, 1].map(|_| Clean::new(sr)), motion: [Motion::new(1.0), Motion::new(-1.0)],
            sinc: Sinc::new(SINC, 8.0), knobs: None, on: 0.0, modern: 0.0, linked: false, k: 1.0 - (-1.0 / (0.01 * sr)).exp(),
            step: 1.0 / (0.02 * sr), sr, quiet: 0, fresh: true, limit: [0; 2], ratio: [1.0; 2],
        }
    }
    /// For a new start.
    pub fn clear(&mut self) {
        self.empty();
        (self.fresh, self.limit, self.knobs) = (true, [0; 2], None);
    }
    fn empty(&mut self) {
        self.vintage.iter_mut().for_each(Vintage::clear);
        self.clean.iter_mut().for_each(Clean::clear);
        self.motion = [Motion::new(1.0), Motion::new(if self.linked { 1.0 } else { -1.0 })];
        self.quiet = 0;
    }
    pub fn reading(&self) -> Reading {
        Reading { limit: self.limit.map(|n| n > 0), ratio: self.ratio }
    }

    pub fn process(&mut self, s: &Settings, left: &mut [f32], right: &mut [f32]) {
        let sides = if s.link { [s.sides[0]; 2] } else { s.sides };
        let goals = [sides[0].level, sides[0].feedback, sides[1].level, sides[1].feedback, s.dry, s.wet];
        let (on, modern) = (s.on as u8 as f32, s.clean as u8 as f32);
        if std::mem::take(&mut self.fresh) {
            (self.on, self.modern) = (on, modern);
            self.start(&sides, s.link);
        }
        let rest = (0.3 * self.sr) as usize;
        for (l, r) in left.iter_mut().zip(right) {
            // one that isn't a number would stay in the loop
            for x in [&mut *l, &mut *r] { if !x.is_finite() { *x = 0.0 } }
            for (now, goal) in [(&mut self.on, on), (&mut self.modern, modern)] {
                *now = if *now < goal { (*now + self.step).min(goal) } else { (*now - self.step).max(goal) };
            }
            self.limit = self.limit.map(|n| n.saturating_sub(1));
            let silent = l.abs().max(r.abs()) < HUSH;
            if self.on == 0.0 || (silent && self.quiet > rest) {
                // off, or nothing to hear: it forgets what is left, once
                if self.quiet != usize::MAX {
                    self.empty();
                    self.quiet = usize::MAX;
                    self.start(&sides, s.link);
                }
                self.knobs = Some(goals);
                self.modern = modern;
                self.ratio = sides.map(|s| (s.cents / 1200.0).exp2());
                if self.on > 0.0 { (*l, *r) = (*l * s.dry, *r * s.dry) }
                continue;
            }
            if self.quiet == usize::MAX { self.quiet = 0 }
            self.follow(&sides, s.link);
            let knobs = self.knobs.get_or_insert(goals);
            for (now, goal) in knobs.iter_mut().zip(goals) { *now += (goal - *now) * self.k }
            let [.., dry, wet] = *knobs;
            let knobs = *knobs;
            let mut loudest = 0.0f32;
            for (i, x) in [&mut *l, &mut *r].into_iter().enumerate() {
                let (level, feedback) = (knobs[2 * i], knobs[2 * i + 1]);
                let ratio = self.motion[i].ratio(&sides[i], self.k, self.sr);
                self.ratio[i] = ratio as f32;
                let mut y = 0.0;
                let mut clipped = false;
                // what isn't heard yet is let in as it is let out
                let send = *x * level * self.on;
                if self.modern < 1.0 {
                    let v = &mut self.vintage[i];
                    let (out, c) = v.next(send * (1.0 - self.modern) + KEPT * feedback * v.out, ratio, &self.sinc);
                    y += (1.0 - self.modern) * out;
                    clipped |= c;
                }
                if self.modern > 0.0 {
                    let (out, c) = self.clean[i].next(send * self.modern, feedback, ratio, &self.sinc);
                    y += self.modern * out;
                    clipped |= c;
                }
                if clipped { self.limit[i] = (0.1 * self.sr) as usize }
                loudest = loudest.max(y.abs());
                *x = *x * (1.0 + (dry - 1.0) * self.on) + wet * self.on * y;
            }
            // a sound that has faded out starts empty the next time
            if self.modern == 1.0 && !self.vintage[0].line.is_empty() { self.vintage.iter_mut().for_each(Vintage::clear) }
            if self.modern == 0.0 && !self.clean[0].line.is_empty() { self.clean.iter_mut().for_each(Clean::clear) }
            self.quiet = if silent && loudest < HUSH { self.quiet + 1 } else { 0 };
        }
    }

    /// The delays as they are set, without a fade.
    fn start(&mut self, sides: &[Side; 2], link: bool) {
        self.linked = link;
        if link { self.motion[1] = self.motion[0] }
        for (i, s) in sides.iter().enumerate() {
            let (v, c) = (&mut self.vintage[i], &mut self.clean[i]);
            v.read.now = Pointer::new(v.base(s.delay_s));
            c.read.now = Taps { base: c.base(s.delay_s), ..Clean::START };
        }
    }
    /// Fades to other places in the memory when a delay or LINK has changed.
    #[inline]
    fn follow(&mut self, sides: &[Side; 2], link: bool) {
        let (old, new) = (self.modern < 1.0, self.modern > 0.0);
        let [v0, v1] = &mut self.vintage;
        let [c0, c1] = &mut self.clean;
        if link != self.linked && v1.read.old.is_none() && c1.read.old.is_none() {
            self.linked = link;
            if link {
                // from here on both do the same, so that nothing moves between them
                self.motion[1] = self.motion[0];
                v1.read.to(v0.read.now, old);
                c1.read.to(c0.read.now, new);
            } else {
                self.motion[1].sign = -self.motion[0].sign;
            }
        }
        for (v, s) in [v0, v1].into_iter().zip(sides) {
            let base = v.base(s.delay_s);
            if v.read.old.is_none() && base != v.read.now.base { v.read.to(v.read.now.moved(base), old) }
        }
        for (c, s) in [c0, c1].into_iter().zip(sides) {
            let base = c.base(s.delay_s);
            if c.read.old.is_none() && base != c.read.now.base { c.read.to(Taps { base, ..c.read.now }, new) }
        }
    }
}

#[cfg(test)]
mod tests;
