//! Phase distortion: a cosine read from a table by a phase that runs through it unevenly, fast at first and then slowly, or the other way about. One
//! number, the warp, goes from a sine to a saw, a square, a pulse and so on. `Chip` is NEC's µPD933, eight lines at 40,000 samples a second. It is written
//! after MAME's model of the chip, `src/devices/sound/upd933.cpp`: its tables, its rounding and its registers' meanings are from there, and it gives the same
//! bits but for three waves, which recordings of the chip showed to be otherwise. `Chip::pure` is ours: the same shapes without steps, at any rate.
//!
//! What follows MAME is under its licence, BSD-3-Clause:
//!
//! Copyright (c) Devin Acker
//!
//! Redistribution and use in source and binary forms, with or without
//! modification, are permitted provided that the following conditions are
//! met:
//!
//! 1. Redistributions of source code must retain the above copyright
//!    notice, this list of conditions and the following disclaimer.
//!
//! 2. Redistributions in binary form must reproduce the above copyright
//!    notice, this list of conditions and the following disclaimer in the
//!    documentation and/or other materials provided with the distribution.
//!
//! 3. Neither the name of the copyright holder nor the names of its
//!    contributors may be used to endorse or promote products derived from
//!    this software without specific prior written permission.
//!
//! THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS
//! IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED
//! TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A
//! PARTICULAR PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL THE COPYRIGHT
//! HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
//! SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED
//! TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
//! PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
//! LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
//! NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
//! SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

use std::sync::LazyLock;

/// The chip's sample rate: 4.48 MHz over 112.
pub const RATE: f64 = 40_000.0;
pub const LINES: usize = 8;
/// A semitone, in the unit of `Line::pitch`; and the number of the note at 442 Hz.
pub const SEMITONE: i32 = 1 << 9;
pub const NOTE_442: i32 = 62;

struct Tables {
    cosine: [u16; 2048],
    /// The loudness of each of the amplitude's steps: 78 dB in all, 0.15 dB apart.
    volume: [u16; 512],
    /// The step of each semitone, and what each 512th of one adds, in 1/4096.
    note: [u32; 128],
    fine: [u32; 512],
    /// A cycle, for `pure` to read between the entries.
    smooth: [f32; SMOOTH + 1],
}
const SMOOTH: usize = 2048;

static TABLES: LazyLock<Tables> = LazyLock::new(|| Tables {
    cosine: std::array::from_fn(|i| (4095.0 * (1.0 - (std::f64::consts::TAU * i as f64 / 2047.0).cos()) / 2.0) as u16),
    volume: std::array::from_fn(|i| if i == 0 { 0 } else { 8192f64.powf(i as f64 / 511.0) as u16 }),
    note: std::array::from_fn(|n| (hertz(n as f64) * CYCLE / RATE) as u32),
    fine: std::array::from_fn(|i| (4096.0 * ((i as f64 / (12.0 * SEMITONE as f64)).exp2() - 1.0)) as u32),
    smooth: std::array::from_fn(|i| ((1.0 - (std::f64::consts::TAU * i as f64 / SMOOTH as f64).cos()) / 2.0) as f32),
});

/// A position in a cycle is 31 bits; the 32nd tells the first wave from the second.
const CYCLE: f64 = (1u64 << 31) as f64;

fn hertz(note: f64) -> f64 { 442.0 * ((note - NOTE_442 as f64) / 12.0).exp2() }

/// The shapes, by the chip's own numbers. `Silent` and `DoublePulse` are not in any manual. Three differ from MAME's model, because recordings of the chip do
/// (`scripts/cz_recording.py`): the resonance goes round once less, the pulse stands in the middle of the cycle and not at its start, and the double pulse
/// goes only half way up and back.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Wave { #[default] Saw, Square, Pulse, Silent, DoubleSine, SawPulse, Resonance, DoublePulse }
impl Wave {
    pub const ALL: [Self; 8] = [Self::Saw, Self::Square, Self::Pulse, Self::Silent, Self::DoubleSine, Self::SawPulse, Self::Resonance, Self::DoublePulse];

    /// Where in the cosine to read, for a position and a warp of 0 to 0x3ff, both in the chip's steps. All of a cycle is 0x800.
    #[inline]
    fn bend(self, at: u32, warp: u32) -> u32 {
        let knee = 0x400 - warp;
        let half = at & 0x3ff;
        match self {
            Self::Saw if at < knee => at * 0x400 / knee,
            Self::Saw => 0x400 + (at - knee) * 0x400 / (0x800 - knee),
            Self::Square => if half < knee { half * 0x400 / knee | at & 0x400 } else { at & 0x400 | 0x3ff },
            Self::Pulse => (at.saturating_sub(0x400 - knee) * 0x400 / knee).min(0x7ff),
            Self::Silent => 0,
            Self::DoubleSine if at < knee => at * 0x800 / knee,
            Self::DoubleSine => (at - knee) * 0x800 / (0x800 - knee),
            Self::SawPulse if at < 0x400 => at,
            Self::SawPulse => if half < knee { 0x400 + half * 0x400 / knee } else { 0x7ff },
            Self::Resonance => (at * warp >> 6) & 0x7ff,
            Self::DoublePulse if half < knee => {
                let x = half * 0x400 / knee;
                x.min(0x3ff - x)
            }
            Self::DoublePulse => 0,
        }
    }
    /// The same without steps: a cycle is 1, and a warp of 1 would be 0x400.
    #[inline]
    fn smooth(self, at: f32, warp: f32) -> f32 {
        let knee = 0.5 - 0.5 * warp;
        let (second, half) = if at < 0.5 { (0.0, at) } else { (0.5, at - 0.5) };
        match self {
            Self::Saw if at < knee => 0.5 * at / knee,
            Self::Saw => 0.5 + 0.5 * (at - knee) / (1.0 - knee),
            Self::Square => second + if half < knee { 0.5 * half / knee } else { 0.5 },
            Self::Pulse => (0.5 * (at - 0.5 + knee) / knee).clamp(0.0, 1.0),
            Self::Silent => 0.0,
            Self::DoubleSine if at < knee => at / knee,
            Self::DoubleSine => (at - knee) / (1.0 - knee),
            Self::SawPulse if at < 0.5 => at,
            Self::SawPulse => if half < knee { 0.5 + 0.5 * half / knee } else { 1.0 },
            Self::Resonance => (at * 16.0 * warp).fract(),
            Self::DoublePulse => 0.5 * (half / knee).min(1.0 - half / knee).max(0.0),
        }
    }
}

/// What fades each cycle out, for the resonances. `Pulse` and `DoubleSaw` are not in any manual.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Window { #[default] None, Saw, Triangle, Trapezoid, Pulse, DoubleSaw }
impl Window {
    pub const ALL: [Self; 6] = [Self::None, Self::Saw, Self::Triangle, Self::Trapezoid, Self::Pulse, Self::DoubleSaw];

    /// What it takes off, out of 0x800.
    #[inline]
    fn cut(self, at: u32) -> u32 {
        let half = at & 0x3ff;
        match self {
            Self::None => 0,
            Self::Saw => at,
            Self::Triangle => if at < 0x400 { 2 * half ^ 0x7fe } else { 2 * half },
            Self::Trapezoid => if at < 0x400 { 0 } else { 2 * half },
            Self::Pulse => if at < 0x400 { 2 * at } else { 0x7ff },
            Self::DoubleSaw => 2 * (half ^ 0x3ff),
        }
    }
    #[inline]
    fn smooth(self, at: f32) -> f32 {
        let half = if at < 0.5 { at } else { at - 0.5 };
        match self {
            Self::None => 0.0,
            Self::Saw => at,
            Self::Triangle => if at < 0.5 { 1.0 - 2.0 * half } else { 2.0 * half },
            Self::Trapezoid => if at < 0.5 { 0.0 } else { 2.0 * half },
            Self::Pulse => if at < 0.5 { 2.0 * at } else { 1.0 },
            Self::DoubleSaw => 1.0 - 2.0 * half,
        }
    }
}

/// A wave as the ear gets it, 0 to 1, for a picture: `at` and `warp` are 0 to under 1.
pub fn drawn(wave: Wave, window: Window, at: f32, warp: f32) -> f32 {
    let x = 0.5 - 0.5 * (std::f32::consts::TAU * wave.smooth(at, warp)).cos();
    x * (1.0 - window.smooth(at))
}

/// What the line before does to this one. Only the odd lines have it: 1 hears 0, 3 hears 2 and so on.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Modulation {
    /// Multiplied by it.
    pub ring: bool,
    pub pitch: PitchBy,
    /// Less it, which leaves only this one in the sum.
    pub mute: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PitchBy {
    #[default]
    Nothing,
    /// The line before, up to 8 semitones.
    Line,
    /// 32 semitones up or not, by chance, 5000 times a second.
    Noise,
}

/// Goes to a level in a straight line and says when it is there.
#[derive(Clone, Copy, Debug, Default)]
pub struct Envelope {
    now: u32,
    to: u32,
    rate: u32,
    down: bool,
    /// Say nothing on arrival.
    quiet: bool,
    arrived: bool,
}
impl Envelope {
    /// Rates are 0 to 127: eight to an octave, about 100 s to 1.6 ms for all of an amplitude's 0x1ff0000. A direction that is wrong for the level jumps there.
    pub fn go(&mut self, rate: u8, to: u32, down: bool, quiet: bool) {
        let rate = rate as u32 & 127;
        *self = Self { now: self.now, to, rate: (8 | rate & 7) << (rate >> 3), down, quiet, arrived: false };
    }
    pub fn now(&self) -> u32 { self.now }
    pub fn resting(&self) -> bool { self.now == self.to }
    /// Whether it has got where it was going since the last time this was asked.
    pub fn arrived(&mut self) -> bool { std::mem::take(&mut self.arrived) }
    /// At this level at once, and staying.
    pub fn rest(&mut self, at: u32) { *self = Self { now: at, to: at, quiet: true, ..Self::default() } }
    /// Where it will be a part of a sample on.
    fn ahead(&self, part: f32) -> f32 {
        let now = self.now as f32;
        if self.now == self.to { return now }
        let mut then = *self;
        then.tick();
        now + (then.now as f32 - now) * part
    }
    #[inline]
    fn tick(&mut self) {
        if self.now != self.to {
            let left = if self.down { self.now.checked_sub(self.to) } else { self.to.checked_sub(self.now) };
            self.now = match left {
                Some(left) if left > self.rate => if self.down { self.now - self.rate } else { self.now + self.rate },
                _ => self.to,
            };
        }
        if !self.quiet && self.now == self.to { (self.quiet, self.arrived) = (true, true) }
    }
}

/// The envelopes' levels for the chip's 7-bit numbers.
pub fn amp_level(l: u8) -> u32 { (l as u32 & 127) << 18 }
pub fn warp_level(l: u8) -> u32 { (l as u32 & 127) << 19 }
/// 1/16 semitone a step up to 63, and from 64 two semitones a step.
pub fn pitch_level(l: u8) -> u32 { (l as u32 & 63) << if l & 64 == 0 { 16 } else { 21 } }

#[derive(Clone, Copy, Default)]
pub struct Line {
    /// Off, it stands still and costs nothing. On the chip a line always runs.
    pub on: bool,
    pub amp: Envelope,
    pub warp: Envelope,
    pub glide: Envelope,
    /// The first and the second of two cycles.
    pub waves: [Wave; 2],
    pub window: Window,
    /// In 1/512 semitone, 442 Hz being 62; what the envelope and the modulation add comes on top.
    pitch: i32,
    modulation: Modulation,
    /// What the modulation adds to the pitch.
    shift: i32,
    at: u32,
    step: u32,
    /// The warp may not go beyond this: a high note's steep part would fall between two samples.
    limit: u32,
}

impl Line {
    pub fn set_pitch(&mut self, pitch: i32) {
        self.pitch = pitch;
        self.retune();
    }
    pub fn modulate(&mut self, by: Modulation) {
        if by.pitch == PitchBy::Nothing { self.shift = 0 }
        self.modulation = by;
    }
    /// Back to the start of the first wave.
    pub fn restart(&mut self) { self.at = 0 }
    fn retune(&mut self) {
        let t = &*TABLES;
        let pitch = self.pitch + (self.glide.now >> 11) as i32 + self.shift;
        self.step = if (1..1 << 16).contains(&pitch) {
            let note = t.note[pitch as usize >> 9];
            note + (note >> 12) * t.fine[pitch as usize & 511]
        } else { 0 };
        self.limit = 0x400 - (self.step >> 18).min(0x400);
    }

    #[inline]
    fn next(&mut self, t: &Tables, last: i32, latch: bool, noise: &mut u32) -> i32 {
        let at = self.at >> 20 & 0x7ff;
        let warp = (self.warp.now >> 16).min(self.limit);
        let x = t.cosine[self.waves[(self.at >> 31) as usize].bend(at, warp) as usize] as i32;
        // only the resonances are cut, and by nothing at all where the window is open
        let x = x * (0x800 - self.window.cut(at) as i32) / 0x800;
        let volume = t.volume[(self.amp.now >> 16) as usize] as i32;
        let mut x = (x * volume >> 12) - volume / 2;
        if self.modulation.ring { x = x * last / 0x1000 }
        if self.modulation.mute { x -= last }
        // the chip keeps 16 bits between lines
        let x = x as i16 as i32;

        let was = (self.glide.now >> 11, self.shift);
        self.tick();
        if latch {
            self.shift = match self.modulation.pitch {
                PitchBy::Nothing => 0,
                PitchBy::Line => last,
                PitchBy::Noise => (chance(noise) & 32 << 9) as i32,
            };
        }
        if was != (self.glide.now >> 11, self.shift) { self.retune() }
        self.at = self.at.wrapping_add(self.step);
        x
    }
    #[inline]
    fn tick(&mut self) {
        self.amp.tick();
        self.warp.tick();
        self.glide.tick();
    }

    /// The same without steps, `part` of a chip's sample after the envelopes' last. In the chip's units.
    #[inline]
    fn pure(&self, t: &Tables, last: f32, warp: f32, part: f32) -> f32 {
        let at = (self.at & 0x7fff_ffff) as f32 / CYCLE as f32;
        let read = self.waves[(self.at >> 31) as usize].smooth(at, warp).clamp(0.0, 1.0) * SMOOTH as f32;
        let i = (read as usize).min(SMOOTH - 1);
        let x = t.smooth[i] + (t.smooth[i + 1] - t.smooth[i]) * (read - i as f32);
        let x = x * (1.0 - self.window.smooth(at));
        let level = self.amp.ahead(part) / 65536.0;
        // the chip's lowest step is silence
        let volume = if level < 1.0 { level } else { (level * (13.0 / 511.0)).exp2() };
        let mut x = (x - 0.5) * volume;
        if self.modulation.ring { x *= last / 4096.0 }
        if self.modulation.mute { x -= last }
        x
    }
}

/// Marsaglia's xorshift: the chip's own noise is not known.
#[inline]
fn chance(z: &mut u32) -> u32 {
    *z ^= *z << 13;
    *z ^= *z >> 17;
    *z ^= *z << 5;
    *z
}

#[derive(Clone)]
pub struct Chip {
    pub lines: [Line; LINES],
    last: i32,
    /// The same for `pure`, and how far it is into the chip's next sample.
    last_pure: f32,
    part: f64,
    count: u32,
    noise: u32,
}
impl Default for Chip {
    fn default() -> Self {
        // now rather than in the first note, which must not wait for it
        LazyLock::force(&TABLES);
        Self { lines: Default::default(), last: 0, last_pure: 0.0, part: 0.0, count: 0, noise: 1 }
    }
}

impl Chip {
    /// The loudest that one line gets, and the sum of all: 13 bits and 16.
    pub const LINE: f32 = 4096.0;

    /// The next sample: all lines, 16 bits.
    #[inline]
    pub fn next(&mut self) -> i32 {
        let t = &*TABLES;
        let latch = self.count & 7 == 0;
        self.count = self.count.wrapping_add(1);
        let mut sum = 0;
        for line in &mut self.lines {
            self.last = if line.on { line.next(t, self.last, latch, &mut self.noise) } else { 0 };
            sum += self.last;
        }
        sum.clamp(-32768, 32767)
    }

    /// The next sample at `rate`, a sum in the same units: shapes, loudness and pitch without steps. The envelopes and the modulation keep the chip's time.
    #[inline]
    pub fn pure(&mut self, rate: f64) -> f32 {
        let t = &*TABLES;
        self.part += RATE / rate;
        let ticks = self.part as u32;
        self.part -= ticks as f64;
        let part = self.part as f32;
        let mut latch = false;
        for _ in 0..ticks {
            latch |= self.count & 7 == 0;
            self.count = self.count.wrapping_add(1);
        }
        let mut sum = 0.0;
        for line in &mut self.lines {
            if !line.on {
                self.last_pure = 0.0;
                continue;
            }
            for _ in 0..ticks { line.tick() }
            if latch {
                line.shift = match line.modulation.pitch {
                    PitchBy::Nothing => 0,
                    PitchBy::Line => self.last_pure as i32,
                    PitchBy::Noise => (chance(&mut self.noise) & 32 << 9) as i32,
                };
            }
            let pitch = line.pitch as f32 + line.glide.ahead(part) / 2048.0 + line.shift as f32;
            let step = if (0.0..65536.0).contains(&pitch) { 442.0 / RATE as f32 * ((pitch / SEMITONE as f32 - NOTE_442 as f32) / 12.0).exp2() } else { 0.0 };
            // as `limit`: a cycle's steps, a quarter of its length
            let limit = 1.0 - (step * 8.0).min(1.0);
            let warp = (line.warp.ahead(part) / 67_108_864.0).min(limit);
            self.last_pure = line.pure(t, self.last_pure, warp, part);
            sum += self.last_pure;
            line.at = line.at.wrapping_add((step as f64 * RATE / rate * CYCLE) as u32);
        }
        sum
    }

    /// Lines at rest and nothing left over.
    pub fn reset(&mut self) { *self = Self::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers thrown at every register at random times, and the same at MAME's model of the chip (Devin Acker's, BSD-3-Clause), built on its own with
    /// those three waves changed: a digest of 200 stretches of up to 1000 samples each. The last four have the modulations.
    #[test]
    fn the_same_bits_as_mames_model_with_three_waves_changed() {
        const WANT: [u64; 8] = [
            0x4ec578b81d12c627, 0xec1f43627bd3d094, 0x2348ae6d91cd6924, 0x250c4b59cf6a5a1b,
            0xccd97ef8dcdf69b7, 0x0327ed11d307e079, 0xc7c865c6b1027c0b, 0x59ff2fe7eba4493b,
        ];
        for (case, want) in WANT.into_iter().enumerate() {
            let mut z = case as u32 + 1;
            let mut r = || {
                z = z.wrapping_mul(1664525).wrapping_add(1013904223);
                z >> 16
            };
            let mut c = Chip::default();
            c.lines.iter_mut().for_each(|l| l.on = true);
            let (mut digest, mut peak) = (0xcbf29ce484222325u64, 0);
            for _ in 0..200 {
                for _ in 0..1 + r() % 8 {
                    let (s, what, x) = (r() as usize % 8, r() % 8, r());
                    let (rate, down, level, quiet) = ((x >> 8) as u8 & 127, x >> 15 == 1, x as u8 & 127, x >> 7 & 1 == 1);
                    let line = &mut c.lines[s];
                    match what {
                        0 | 1 => line.amp.go(rate, amp_level(level), down, quiet),
                        2 => line.glide.go(rate, pitch_level(level), down, quiet),
                        3 | 4 => line.warp.go(rate, warp_level(level), down, quiet),
                        5 => {
                            let note = (20 + x % 90) << 9;
                            line.set_pitch((note | r() & 511) as i32)
                        }
                        6 => {
                            let first = Wave::ALL[x as usize >> 13 & 7];
                            line.waves = [first, if x >> 9 & 1 == 1 { Wave::ALL[x as usize >> 10 & 7] } else { first }];
                            line.window = Window::ALL[(x as usize >> 6 & 7).min(5)];
                        }
                        _ => {
                            let x = if case < 4 { 0 } else { x };
                            let pitch = match x >> 3 & 3 { 2 => PitchBy::Line, 3 => PitchBy::Noise, _ => PitchBy::Nothing };
                            c.lines[s | 1].modulate(Modulation { ring: x >> 5 & 1 == 1, pitch, mute: x >> 2 & 1 == 1 });
                        }
                    }
                }
                if r() % 8 == 0 { c.lines[r() as usize % 8].restart() }
                for _ in 0..1 + r() % 1000 {
                    let x = c.next();
                    peak = peak.max(x.abs());
                    digest = (digest ^ x as u32 as u64).wrapping_mul(0x100000001b3);
                }
            }
            println!("case {case}: {digest:#018x}, peak {peak}");
            assert_eq!(digest, want, "case {case}");
        }
    }

    /// A note held with this wave, warp and window.
    fn note(waves: [Wave; 2], window: Window, warp: u8, pitch: i32) -> Chip {
        let mut c = Chip::default();
        let l = &mut c.lines[0];
        l.on = true;
        l.amp.rest(amp_level(127));
        l.warp.rest(warp_level(warp));
        (l.waves, l.window) = (waves, window);
        l.set_pitch(pitch * SEMITONE);
        c
    }

    /// Without its steps it is the same sound: every wave and window, a note of 110 Hz, compared where both have the same harmonics.
    #[test]
    fn the_pure_one_has_the_same_harmonics() {
        for wave in Wave::ALL {
            for window in Window::ALL {
                for warp in [0, 60, 127] {
                    let level = |pure: bool| -> Vec<f64> {
                        let mut c = note([wave; 2], window, warp, 38);
                        let x: Vec<f64> = (0..40_000).map(|_| if pure { c.pure(RATE) as f64 } else { c.next() as f64 }).collect();
                        let hz = hertz(38.0);
                        (1..24).map(|h| {
                            let (mut a, mut b) = (0.0, 0.0);
                            for (i, x) in x.iter().enumerate() {
                                let (s, k) = (std::f64::consts::TAU * hz * h as f64 * i as f64 / RATE).sin_cos();
                                let w = 1.0 - (std::f64::consts::TAU * i as f64 / 40_000.0).cos();
                                (a, b) = (a + x * s * w, b + x * k * w);
                            }
                            a.hypot(b) / 20_000.0
                        }).collect()
                    };
                    for (h, (a, b)) in level(false).into_iter().zip(level(true)).enumerate() {
                        assert!((a - b).abs() < 12.0 + 0.04 * a, "{wave:?} {window:?} {warp}, harmonic {}: {a:.1} and {b:.1} of 4096", h + 1);
                    }
                }
            }
        }
    }

    #[test]
    fn an_envelope_takes_the_time_its_rate_says() {
        for (rate, samples) in [(127, 68), (99, 743), (64, 16256)] {
            let mut e = Envelope::default();
            e.go(rate, amp_level(127), false, false);
            let n = (1..).find(|_| { e.tick(); e.arrived() }).unwrap();
            println!("rate {rate}: {n} samples, {:.2} ms", n as f64 / 40.0);
            assert!((n as i32 - samples).abs() <= samples / 8 + 1, "rate {rate}: {n}");
            assert!(!e.arrived() && e.resting());
        }
    }
}
