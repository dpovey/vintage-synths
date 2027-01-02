//! The sound: sixteen voices of six operators, with the scales and the control clock of the original.
//!
//! The original has a processor that works out levels, pitch and modulation about 375 times a second, and two sound chips that
//! run at 49,096 samples a second. `Control` is the first and `Sounding` the second. Numbers stay in the original's own units:
//! pitch in 1/4096 octave above A4, loudness in steps of 0.0235 dB, panel values 0 to 99. The findings say where each comes from.

mod control;

use control::Control;
use synth_dsp::around::{Pace, Turn};
use synth_dsp::fm::{ALGORITHMS, Envelope, OPERATORS, Pure, Shape, TABLES, Tables, float_convert};
use synth_dsp::notes::Allocator;
use synth_dsp::oversample::Decimate2;
use synth_dsp::resample::Resample;
use synth_dsp::unit::Cents;
use synth_plugin::{Engine, Expression};

pub const VOICES: usize = 16;
/// The sound chips' sample rate, and how often the processor looks.
const CHIP: f64 = 49096.0;
const TICKS: f64 = 375.0;
/// Phase step of A4 at the chips' rate: a cycle is 2^23.
const A4: f64 = 440.0 / CHIP * (1 << 23) as f64;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Operator {
    pub on: bool,
    pub rates: [u8; 4],
    pub levels: [u8; 4],
    /// 0 is A-1.
    pub breakpoint: u8,
    /// Left and right of it. Curves: 0 -lin, 1 -exp, 2 +exp, 3 +lin.
    pub depths: [u8; 2],
    pub curves: [u8; 2],
    pub rate_scaling: u8,
    pub amp_sens: u8,
    pub vel_sens: u8,
    pub level: u8,
    pub fixed: bool,
    pub coarse: u8,
    pub fine: u8,
    /// -7..7
    pub detune: i8,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Patch {
    /// Operator 1 first.
    pub ops: [Operator; OPERATORS],
    pub pitch_rates: [u8; 4],
    pub pitch_levels: [u8; 4],
    /// 0..31
    pub algorithm: u8,
    pub feedback: u8,
    /// Every note starts the sines at zero.
    pub sync: bool,
    pub lfo_speed: u8,
    pub lfo_delay: u8,
    pub lfo_pitch: u8,
    pub lfo_amp: u8,
    pub lfo_sync: bool,
    /// 0 triangle, 1 saw down, 2 saw up, 3 square, 4 sine, 5 sample and hold.
    pub lfo_wave: u8,
    pub pitch_sens: u8,
    /// Semitones.
    pub transpose: i8,

    pub mono: bool,
    pub bend_range: u8,
    pub bend_step: u8,
    /// Poly: notes that ring on without their keys glide along to the newest. Mono: glide between separate notes too.
    pub porta_full: bool,
    pub glissando: bool,
    pub porta_time: u8,
    /// Mod wheel, foot, breath, aftertouch.
    pub sources: [Source; 4],

    pub tune: Cents,
    pub volume: f32,
    /// Without the original's rounding, converter and sample rate.
    pub clean: bool,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Source {
    pub range: u8,
    pub pitch: bool,
    pub amp: bool,
    pub bias: bool,
}

/// Attenuation for a level of 0 to 99, 0.75 dB a step; the lowest twenty fall away faster.
fn attenuation(level: u8) -> i32 {
    const LOW: [i32; 20] = [127, 122, 118, 114, 110, 107, 104, 102, 100, 98, 96, 94, 92, 90, 88, 86, 85, 84, 82, 81];
    LOW.get(level as usize).copied().unwrap_or(99 - level.min(99) as i32)
}
/// 0..99 as 0..255.
fn scaled(v: u8) -> i32 {
    v.min(99) as i32 * 660 >> 8
}

/// How a key's distance from the breakpoint changes an operator's level: attenuation, 0.75 dB a step.
fn level_scaling(o: &Operator, key: i32) -> i32 {
    // the original's keyboard is cut into groups of three keys
    let distance = group(key) + 1 - group(o.breakpoint as i32 + 20);
    let side = (distance > 0) as usize;
    let far = distance.unsigned_abs() as usize;
    let curve = match o.curves[side] {
        0 | 3 => (8 * far).min(255),
        _ => {
            const EXP: [u8; 29] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 14, 16, 19, 23, 28, 33, 39, 47, 57, 67, 80, 95, 113, 134, 160, 190, 224, 255];
            EXP[far.min(28)] as usize
        }
    } as i32;
    let by = (curve * scaled(o.depths[side]) >> 8).min(127);
    if o.curves[side] >= 2 { -by } else { by }
}
/// The attenuation of an operator at a key, 0 to 127, 0.75 dB a step.
pub fn level_at(o: &Operator, key: i32) -> i32 {
    (attenuation(o.level) + level_scaling(o, key)).clamp(0, 127)
}
fn group(key: i32) -> i32 {
    (key - 1).max(0) / 3
}

/// What the strength of a key takes off, in steps of 0.38 dB. `velocity` is MIDI's.
fn velocity_attenuation(sens: u8, velocity: u8) -> i32 {
    // the original first turns MIDI's scale into its keyboard's, which counts the other way
    const KEYBOARD: [u8; 32] =
        [110, 100, 90, 85, 80, 75, 70, 65, 58, 54, 50, 46, 42, 38, 34, 30, 28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 6, 4, 2, 1, 0];
    const SOFTER: [u8; 28] = [0, 4, 12, 21, 30, 40, 46, 52, 58, 64, 70, 76, 82, 88, 94, 100, 103, 106, 109, 112, 114, 116, 118, 120, 122, 124, 126, 128];
    let soft = SOFTER[KEYBOARD[velocity.min(127) as usize / 4] as usize / 4] as i32;
    let sens = sens.min(7) as i32;
    (sens * 32 * soft >> 8) + 15 - 2 * sens
}

/// The pitch of a key above A4: the original's own scale, whose semitones are 340, 340 and 344 steps.
fn key_pitch(key: i32) -> i32 {
    let at = |k: i32| (k - 1).div_euclid(3) * 1024 + (k - 1).rem_euclid(3) * 340;
    at(key) - at(69)
}

/// An operator's own pitch: above the key's, or above A4 if it is fixed.
fn operator_pitch(o: &Operator) -> i32 {
    let detune = o.detune as i32 * 4;
    detune + if o.fixed {
        // 1 Hz, then a decade for each coarse step
        -35969 + (o.coarse as i32 & 3) * 13606 + o.fine as i32 * 136
    } else {
        let coarse = if o.coarse == 0 { -1024 } else { ((o.coarse as f32).log2() * 1024.0).round() as i32 };
        coarse * 4 + ((1.0 + o.fine as f32 / 100.0).log2() * 4096.0) as i32
    }
}

/// Everything about an operator that depends on the patch, the key and how hard it was struck.
fn shape(o: &Operator, key: i32, velocity: u8) -> Shape {
    let down = if o.on {
        (level_at(o, key) * 2 + velocity_attenuation(o.vel_sens, velocity)).clamp(4, 255)
    } else { 255 };
    let faster = o.rate_scaling.min(7) as i32 * (key / 3 - 7).clamp(0, 31) >> 3;
    Shape {
        rates: o.rates.map(|r| ((r.min(99) as i32 * 41 >> 6) + faster).min(63) as u8),
        levels: o.levels.map(|l| (4096 - (attenuation(l) >> 1) * 64 - down * 16).clamp(Envelope::FLOOR, Envelope::TOP)),
    }
}

/// One voice in the sound chips.
#[derive(Clone, Copy)]
struct Sounding {
    active: bool,
    note: u8,
    velocity: u8,
    shapes: [Shape; OPERATORS],
    envs: [Envelope; OPERATORS],
    /// Levels a tick ago, for `clean` to move between.
    was: [i32; OPERATORS],
    /// A cycle is 2^32.
    phases: [u32; OPERATORS],
    steps: [u32; OPERATORS],
    /// The last two outputs on the feedback path.
    fed: [i32; 2],
    fed_pure: [f32; 2],
}

impl Default for Sounding {
    fn default() -> Self {
        Self {
            active: false, note: 0xff, velocity: 0, shapes: Default::default(), envs: Default::default(), was: [Envelope::FLOOR; OPERATORS],
            phases: [0; OPERATORS], steps: [0; OPERATORS], fed: [0; 2], fed_pure: [0.0; 2],
        }
    }
}

/// Below this no carrier reaches the converter's smallest step.
const INAUDIBLE: i32 = 4096 - 14 * 256;

impl Sounding {
    fn tick(&mut self) {
        for ((e, s), was) in self.envs.iter_mut().zip(&self.shapes).zip(&mut self.was) {
            *was = e.level();
            e.tick(s);
        }
    }
    /// Every carrier has died away, or is on its way to a level that can't be heard.
    fn done(&self, carriers: u8) -> bool {
        (0..OPERATORS).all(|n| carriers >> n & 1 == 0 || (self.envs[n].stage() == 3 && self.envs[n].level().max(self.shapes[n].levels[3]) < INAUDIBLE))
    }
}

/// What all voices share while a block is made.
struct Common {
    algorithm: usize,
    /// Divides the feedback by 2^(8 - feedback); at 0 there is none.
    feedback: u8,
    /// Extra attenuation from amplitude modulation, in steps.
    amp: [i32; OPERATORS],
    /// What each of several carriers gives up, in 1/1024 of a halving.
    share: i32,
}

pub struct Fm {
    voices: [Sounding; VOICES],
    alloc: Allocator,
    control: Control,
    /// The patch the voices' shapes were made from.
    made: Option<Patch>,
    tables: &'static Tables,
    pure: Pure,
    sample_rate: f64,
    resample: Resample,
    decimate: Decimate2,
    low_pass: LowPass,
    /// How far into the next control tick, and into the next envelope tick (`clean` only).
    tick: f64,
    part: f64,
    amp: [f32; OPERATORS],
    volume: synth_dsp::Smooth<1>,
    offset: f32,
    coupling: f32,
    /// Holds the clean sound back until the original's would come, whose filter is slower at a high sample rate.
    late: Vec<f32>,
    late_at: usize,
    pace: Pace,
}

/// The filter after the converter: two poles at 16 kHz.
#[derive(Clone, Copy, Default)]
struct LowPass { b: [f32; 3], a: [f32; 2], z: [f32; 2] }
impl LowPass {
    fn new(sample_rate: f64) -> Self {
        // beyond half the rate it would grow without end
        let w = std::f64::consts::TAU * 16000f64.min(0.45 * sample_rate) / sample_rate;
        let (alpha, c) = (w.sin() * std::f64::consts::FRAC_1_SQRT_2, w.cos());
        let n = 1.0 + alpha;
        let b = ((1.0 - c) / n) as f32;
        Self { b: [b / 2.0, b, b / 2.0], a: [(-2.0 * c / n) as f32, ((1.0 - alpha) / n) as f32], z: [0.0; 2] }
    }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z = [self.b[1] * x - self.a[0] * y + self.z[1], self.b[2] * x - self.a[1] * y];
        y
    }
}

/// One full carrier is about half the converter's range; this leaves room for a chord.
const OUTPUT: f32 = 0.5;

/// The corner of the output's coupling, in Hz. Feedback and equal ratios make a steady offset, which must not reach the host.
const COUPLING: f32 = 5.0;

impl Fm {
    fn retune(&mut self, p: &Patch, v: usize) {
        let (voice, mods) = (self.control.pitch(v), self.control.pitch_mod);
        let tune = p.tune.0 as f64 / 1200.0;
        for (o, step) in p.ops.iter().zip(&mut self.voices[v].steps) {
            // a fixed operator hears neither the keys, the bend nor the LFO
            let (own, bent) = if o.fixed { (operator_pitch(o), 0) } else { (operator_pitch(o) + voice, mods) };
            *step = if p.clean {
                let hz = 440.0 * ((own as f64 / 4096.0) + bent as f64 / 16384.0 + tune).exp2();
                (hz / (2.0 * self.sample_rate) * (1u64 << 32) as f64).min((1u32 << 31) as f64) as u32
            } else {
                let pitch = (own * 4 + bent + (tune * 16384.0) as i32) >> 4;
                self.tables.step(pitch, A4).min(1 << 22) << 9
            };
        }
    }

    fn reshape(&mut self, p: &Patch, v: usize) {
        let voice = &mut self.voices[v];
        let key = control::key(voice.note, p);
        voice.shapes = std::array::from_fn(|n| shape(&p.ops[n], key, voice.velocity));
    }

    /// Brings everything that follows the panel up to date.
    fn prepare(&mut self, p: &Patch) {
        if self.made == Some(*p) { return }
        if let Some(was) = self.made {
            if was.mono != p.mono { self.let_go() }
            if was.clean != p.clean {
                self.resample.reset();
                self.decimate.reset();
                self.low_pass = LowPass::new(if p.clean { 2.0 * self.sample_rate } else { CHIP });
            }
        } else {
            self.low_pass = LowPass::new(if p.clean { 2.0 * self.sample_rate } else { CHIP });
        }
        self.made = Some(*p);
        self.control.set(p);
        for v in 0..VOICES {
            if self.voices[v].active {
                self.reshape(p, v);
                self.retune(p, v);
            }
        }
    }

    fn let_go(&mut self) {
        self.alloc.clear();
        self.control.clear();
        for v in &mut self.voices { v.envs.iter_mut().for_each(|e| e.key(false)) }
    }

    fn start(&mut self, p: &Patch, v: usize, note: u8, velocity: u8) {
        let fresh = !self.voices[v].active;
        let voice = &mut self.voices[v];
        (voice.active, voice.note, voice.velocity) = (true, note, velocity);
        self.reshape(p, v);
        let voice = &mut self.voices[v];
        for (e, s) in voice.envs.iter_mut().zip(&voice.shapes) {
            if fresh { e.rest(s) }
            e.key(true);
        }
        if p.sync {
            voice.phases = [0; OPERATORS];
        }
        if fresh { (voice.fed, voice.fed_pure) = ([0; 2], [0.0; 2]) }
        self.retune(p, v);
    }

    fn stop(&mut self, v: usize) {
        self.voices[v].envs.iter_mut().for_each(|e| e.key(false));
        self.control.release(v);
    }

    /// Runs the processor when its time has come. `rate` is the caller's sample rate.
    #[inline]
    fn clock(&mut self, p: &Patch, rate: f64) {
        self.tick += TICKS / rate;
        if self.tick < 1.0 { return }
        self.tick -= 1.0;
        self.control.tick(p);
        for v in 0..VOICES {
            if self.voices[v].active { self.retune(p, v) }
        }
    }

    fn common(&self, p: &Patch) -> Common {
        let algorithm = p.algorithm.min(31) as usize;
        let carriers = ALGORITHMS[algorithm].carriers.count_ones();
        Common {
            algorithm,
            feedback: p.feedback.min(7),
            // sensitivity 3 takes all of it; the parts for 1 and 2 are not known
            amp: std::array::from_fn(|n| match p.ops[n].amp_sens { 0 => 0, s => self.control.amp_mod * 8 >> (3 - s.min(3)) }),
            // in sixteenths, as the chip has it
            share: ((carriers as f32).log2() * 16.0).round() as i32 * 64,
        }
    }

    /// One sample as the chips make it.
    #[inline]
    fn chip_sample(&mut self, p: &Patch) -> f32 {
        self.clock(p, CHIP);
        let c = self.common(p);
        let algorithm = &ALGORITHMS[c.algorithm];
        let t = self.tables;
        let mut sum = 0;
        for v in self.voices.iter_mut().filter(|v| v.active) {
            v.tick();
            let fed = if c.feedback == 0 { 0 } else { (v.fed[0] + v.fed[1]) >> (9 - c.feedback) };
            let (envs, phases, steps) = (&v.envs, &mut v.phases, &v.steps);
            let (out, back) = algorithm.run(fed, |n, m| {
                phases[n] = phases[n].wrapping_add(steps[n]);
                let share = if algorithm.carriers >> n & 1 == 1 { c.share } else { 0 };
                t.sine((phases[n] >> 20) as i32 + m, (4096 - envs[n].level() + c.amp[n]) * 4 + share)
            });
            v.fed = [v.fed[1], back];
            sum += float_convert(out);
        }
        self.low_pass.next(sum as f32 / 16384.0)
    }

    /// One of the two samples that make one of the host's.
    #[inline]
    fn pure_sample(&mut self, p: &Patch) -> f32 {
        let rate = 2.0 * self.sample_rate;
        self.clock(p, rate);
        self.part += CHIP / rate;
        let ticks = self.part as u32;
        self.part -= ticks as f64;
        let part = self.part as f32;
        let c = self.common(p);
        for (a, to) in self.amp.iter_mut().zip(c.amp) { *a += (to as f32 - *a) * 0.01 }
        let algorithm = &ALGORITHMS[c.algorithm];
        let share = c.share as f32 / 4.0;
        let (pure, amp) = (&self.pure, &self.amp);
        let mut sum = 0.0;
        for v in self.voices.iter_mut().filter(|v| v.active) {
            (0..ticks).for_each(|_| v.tick());
            let fed = if c.feedback == 0 { 0.0 } else { (v.fed_pure[0] + v.fed_pure[1]) / (1 << (9 - c.feedback)) as f32 };
            let (envs, was, phases, steps) = (&v.envs, &v.was, &mut v.phases, &v.steps);
            // outputs are in cycles here: full scale is four
            let (out, back) = algorithm.run(fed, |n, m| {
                phases[n] = phases[n].wrapping_add(steps[n]);
                let level = was[n] as f32 + (envs[n].level() - was[n]) as f32 * part;
                let share = if algorithm.carriers >> n & 1 == 1 { share } else { 0.0 };
                4.0 * pure.sine(phases[n] as f32 / 4294967296.0 + m, 4096.0 - level + amp[n] + share)
            });
            v.fed_pure = [v.fed_pure[1], back];
            sum += out / 4.0;
        }
        self.low_pass.next(sum)
    }
}

impl Engine for Fm {
    type Patch = Patch;

    fn new(sample_rate: f32) -> Self {
        Self {
            pace: Pace::default(),
            voices: Default::default(),
            alloc: Allocator::new(VOICES),
            control: Control::default(),
            made: None,
            tables: &TABLES,
            pure: Pure::default(),
            sample_rate: sample_rate as f64,
            resample: Resample::new(CHIP, sample_rate as f64),
            decimate: Decimate2::default(),
            low_pass: LowPass::default(),
            tick: 0.0,
            part: 0.0,
            amp: [0.0; OPERATORS],
            volume: synth_dsp::Smooth::new(sample_rate),
            offset: 0.0,
            late: vec![0.0; (Resample::DELAY * sample_rate / CHIP as f32 - Decimate2::DELAY).round().max(0.0) as usize],
            late_at: 0,
            coupling: 1.0 - (-std::f32::consts::TAU * COUPLING / sample_rate).exp(),
        }
    }

    fn note_on(&mut self, note: u8, velocity: f32, p: &Patch) {
        self.prepare(p);
        let velocity = (velocity * 127.0).round().clamp(1.0, 127.0) as u8;
        if p.mono {
            if self.control.mono_on(note, p) { self.start(p, 0, note, velocity) }
            self.retune(p, 0);
        } else {
            let v = self.alloc.on(note);
            self.control.on(v, note, p);
            self.start(p, v, note, velocity);
        }
    }

    fn note_off(&mut self, note: u8, p: &Patch) {
        self.prepare(p);
        if p.mono {
            if self.control.mono_off(note, p) { self.stop(0) }
        } else {
            let gone = self.alloc.off(note);
            for v in 0..VOICES { if self.voices[v].note == note { self.control.up(v) } }
            for v in 0..VOICES { if gone >> v & 1 == 1 { self.stop(v) } }
        }
    }

    fn pedal(&mut self, on: bool, p: &Patch) {
        self.prepare(p);
        if self.control.mono_pedal(on) { self.stop(0) }
        let gone = self.alloc.pedal(on);
        for v in 0..VOICES { if gone >> v & 1 == 1 { self.stop(v) } }
    }

    fn bend(&mut self, v: f32) {
        self.control.bend = v;
    }
    fn wheel(&mut self, v: f32) {
        self.control.inputs[0] = v;
    }
    fn express(&mut self, w: Expression, v: f32) {
        match w {
            Expression::Foot => self.control.inputs[1] = v,
            Expression::Breath => self.control.inputs[2] = v,
            Expression::Pressure => self.control.inputs[3] = v,
            Expression::Portamento => self.control.porta_pedal = v >= 0.5,
            Expression::Pedal => {}
        }
    }

    fn all_off(&mut self) {
        self.let_go();
        self.voices.iter_mut().for_each(|v| v.active = false);
        self.resample.reset();
        self.decimate.reset();
        self.low_pass.z = [0.0; 2];
        self.offset = 0.0;
        self.late.fill(0.0);
    }
    fn reset(&mut self) {
        self.pace = Pace::default();
        self.alloc.clear();
        self.control.renew();
        (self.voices, self.made, self.tick, self.part, self.amp) = (Default::default(), None, 0.0, 0.0, [0.0; OPERATORS]);
        self.resample.renew();
        (self.decimate, self.volume, self.offset) = (Decimate2::default(), synth_dsp::Smooth::new(self.sample_rate as f32), 0.0);
        self.late.fill(0.0);
        self.late_at = 0;
    }

    fn latency(&self, _: &Self::Patch) -> f32 {
        Decimate2::DELAY + self.late.len() as f32
    }

    fn render(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        for t in self.pace.turns(left.len()) { self.stretch(p, t, &mut left[t.at()], &mut right[t.at()]) }
    }

    fn sounding(&self) -> u128 {
        let mono = self.made.is_some_and(|p| p.mono);
        let key = |v: &Sounding| if mono { self.control.current() } else { v.note };
        self.voices.iter().filter(|v| v.active && v.envs[0].stage() != 3).fold(0, |k, v| k | 1 << key(v).min(127))
    }
    fn silent(&self) -> bool {
        self.voices.iter().all(|v| !v.active)
    }
}

impl Fm {
    fn stretch(&mut self, p: &Patch, t: Turn, left: &mut [f32], right: &mut [f32]) {
        self.prepare(p);
        for (l, r) in left.iter_mut().zip(right) {
            let x = if p.clean {
                let (a, b) = (self.pure_sample(p), self.pure_sample(p));
                let x = self.decimate.process(a, b);
                if self.late.is_empty() { x } else {
                    self.late_at = (self.late_at + 1) % self.late.len();
                    std::mem::replace(&mut self.late[self.late_at], x)
                }
            } else {
                for _ in 0..self.resample.wants() {
                    let x = self.chip_sample(p);
                    self.resample.push(x);
                }
                self.resample.read()
            };
            self.offset += (x - self.offset) * self.coupling;
            *l = (x - self.offset) * self.volume.next(&[p.volume.powi(3) * OUTPUT * 1.953])[0];
            *r = *l;
        }
        let carriers = ALGORITHMS[p.algorithm.min(31) as usize].carriers;
        if t.whole() { for v in &mut self.voices { if v.active && v.done(carriers) { v.active = false } } }
    }
}

#[cfg(test)]
mod tests;
