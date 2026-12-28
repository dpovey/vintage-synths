//! Phase modulation ("FM") with six sine operators: which one modulates which, two ways to make the sines, and the
//! envelope that goes with them.
//!
//! Units: a pitch or a phase is in cycles or fractions of an octave, a loudness is an attenuation in steps of 1/256 of a
//! halving (0.0235 dB), and a time is counted in samples of whatever clock the caller runs at.

use std::f64::consts::TAU;
use std::sync::LazyLock;

pub mod pair;
#[cfg(test)]
mod tests;

pub const OPERATORS: usize = 6;

/// A way to connect the operators. Bit n stands for operator n, counted from 0. An operator is modulated only by ones with
/// a higher number, so they are worked out from the last to the first; the feedback path may go anywhere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Algorithm {
    /// Which operators modulate each one, feedback apart.
    pub inputs: [u8; OPERATORS],
    /// Those that are heard.
    pub carriers: u8,
    /// The feedback path: from this operator to that one.
    pub feedback: (usize, usize),
}

const fn algorithm(inputs: [u8; OPERATORS], carriers: u8, from: usize, to: usize) -> Algorithm {
    Algorithm { inputs, carriers, feedback: (from, to) }
}

/// The 32 algorithms of the six-operator synths of the 1980s, in their order.
pub static ALGORITHMS: [Algorithm; 32] = [
    algorithm([0b000010, 0, 0b001000, 0b010000, 0b100000, 0], 0b000101, 5, 5), // 1
    algorithm([0b000010, 0, 0b001000, 0b010000, 0b100000, 0], 0b000101, 1, 1), // 2
    algorithm([0b000010, 0b000100, 0, 0b010000, 0b100000, 0], 0b001001, 5, 5), // 3
    algorithm([0b000010, 0b000100, 0, 0b010000, 0b100000, 0], 0b001001, 3, 5), // 4
    algorithm([0b000010, 0, 0b001000, 0, 0b100000, 0], 0b010101, 5, 5), // 5
    algorithm([0b000010, 0, 0b001000, 0, 0b100000, 0], 0b010101, 4, 5), // 6
    algorithm([0b000010, 0, 0b011000, 0, 0b100000, 0], 0b000101, 5, 5), // 7
    algorithm([0b000010, 0, 0b011000, 0, 0b100000, 0], 0b000101, 3, 3), // 8
    algorithm([0b000010, 0, 0b011000, 0, 0b100000, 0], 0b000101, 1, 1), // 9
    algorithm([0b000010, 0b000100, 0, 0b110000, 0, 0], 0b001001, 2, 2), // 10
    algorithm([0b000010, 0b000100, 0, 0b110000, 0, 0], 0b001001, 5, 5), // 11
    algorithm([0b000010, 0, 0b111000, 0, 0, 0], 0b000101, 1, 1), // 12
    algorithm([0b000010, 0, 0b111000, 0, 0, 0], 0b000101, 5, 5), // 13
    algorithm([0b000010, 0, 0b001000, 0b110000, 0, 0], 0b000101, 5, 5), // 14
    algorithm([0b000010, 0, 0b001000, 0b110000, 0, 0], 0b000101, 1, 1), // 15
    algorithm([0b010110, 0, 0b001000, 0, 0b100000, 0], 0b000001, 5, 5), // 16
    algorithm([0b010110, 0, 0b001000, 0, 0b100000, 0], 0b000001, 1, 1), // 17
    algorithm([0b001110, 0, 0, 0b010000, 0b100000, 0], 0b000001, 2, 2), // 18
    algorithm([0b000010, 0b000100, 0, 0b100000, 0b100000, 0], 0b011001, 5, 5), // 19
    algorithm([0b000100, 0b000100, 0, 0b110000, 0, 0], 0b001011, 2, 2), // 20
    algorithm([0b000100, 0b000100, 0, 0b100000, 0b100000, 0], 0b011011, 2, 2), // 21
    algorithm([0b000010, 0, 0b100000, 0b100000, 0b100000, 0], 0b011101, 5, 5), // 22
    algorithm([0, 0b000100, 0, 0b100000, 0b100000, 0], 0b011011, 5, 5), // 23
    algorithm([0, 0, 0b100000, 0b100000, 0b100000, 0], 0b011111, 5, 5), // 24
    algorithm([0, 0, 0, 0b100000, 0b100000, 0], 0b011111, 5, 5), // 25
    algorithm([0, 0b000100, 0, 0b110000, 0, 0], 0b001011, 5, 5), // 26
    algorithm([0, 0b000100, 0, 0b110000, 0, 0], 0b001011, 2, 2), // 27
    algorithm([0b000010, 0, 0b001000, 0b010000, 0, 0], 0b100101, 4, 4), // 28
    algorithm([0, 0, 0b001000, 0, 0b100000, 0], 0b010111, 5, 5), // 29
    algorithm([0, 0, 0b001000, 0b010000, 0, 0], 0b100111, 4, 4), // 30
    algorithm([0, 0, 0, 0, 0b100000, 0], 0b011111, 5, 5), // 31
    algorithm([0, 0, 0, 0, 0, 0], 0b111111, 5, 5), // 32
];

impl Algorithm {
    /// Works out one sample. `op(n, modulation)` gives operator n's output; `fed` is what the feedback path carries. Returns
    /// the sum of the carriers, and the output of the operator that the feedback comes from.
    #[inline(always)]
    pub fn run<T: Copy + Default + std::ops::Add<Output = T>>(&self, fed: T, mut op: impl FnMut(usize, T) -> T) -> (T, T) {
        let mut out = [T::default(); OPERATORS];
        let mut sum = T::default();
        for n in (0..OPERATORS).rev() {
            let mut m = if n == self.feedback.1 { fed } else { T::default() };
            let mut from = self.inputs[n];
            while from != 0 {
                m = m + out[from.trailing_zeros() as usize];
                from &= from - 1;
            }
            out[n] = op(n, m);
            if self.carriers >> n & 1 == 1 { sum = sum + out[n] }
        }
        (sum, out[self.feedback.0])
    }
}

/// Steps of loudness in a halving.
pub const STEPS: i32 = 256;

/// Sines the way 1980s hardware made them, without a multiplier: the sine is looked up as a logarithm, the attenuation is
/// added, and a second table turns the sum back. The rounding of both tables is part of the sound.
pub struct Tables {
    /// A quarter wave: 1024 times the number of halvings below full.
    sine: [u16; 1024],
    /// 2048 times the fractional powers of two, 1 to 2.
    power: [u16; 1024],
}

pub static TABLES: LazyLock<Tables> = LazyLock::new(|| Tables {
    sine: std::array::from_fn(|i| (-((i as f64 + 0.5) / 1024.0 * TAU / 4.0).sin().log2() * 1024.0).round() as u16),
    power: std::array::from_fn(|i| (2048.0 * (i as f64 / 1024.0).exp2()).round() as u16),
});

impl Tables {
    /// Phase in 1/4096 of a cycle (it wraps), attenuation in 1/1024 of a halving, not negative. Full scale is +-16383.
    #[inline(always)]
    pub fn sine(&self, phase: i32, attenuation: i32) -> i32 {
        let quarter = if phase & 1024 == 0 { phase & 1023 } else { !phase & 1023 };
        let total = self.sine[quarter as usize] as i32 + attenuation;
        let shift = total >> 10;
        let out = if shift > 14 { 0 } else { ((self.power[(!total & 1023) as usize] as i32) << 2) >> shift };
        if phase & 2048 == 0 { out } else { -out }
    }

    /// The phase step that raises a pitch by `pitch` 1/1024 octaves, from `unit` for none; 12 significant bits.
    #[inline]
    pub fn step(&self, pitch: i32, unit: f64) -> u32 {
        let octave = pitch.div_euclid(1024);
        let mantissa = self.power[pitch.rem_euclid(1024) as usize] as f64 / 2048.0;
        (unit * mantissa * (octave as f64).exp2()).round().clamp(0.0, (1u32 << 31) as f64) as u32
    }
}

/// A converter with 12 bits and a scale that shifts by up to three: a 15-bit number keeps its size but loses its lowest
/// bits when it is loud, so the noise follows the sound.
#[inline]
pub fn float_convert(v: i32) -> i32 {
    let v = v.clamp(-16384, 16383);
    let size = if v < 0 { !v } else { v };
    let shift = match size { 0..1024 => 0, 1024..2048 => 1, 2048..4096 => 2, _ => 3 };
    v >> shift << shift
}

/// The same operator without the tables' rounding.
pub struct Pure {
    sine: Box<[f32; 4097]>,
    gain: Box<[f32; 4097]>,
}

impl Default for Pure {
    fn default() -> Self {
        Self {
            sine: Box::new(std::array::from_fn(|i| (i as f64 / 4096.0 * TAU).sin() as f32)),
            gain: Box::new(std::array::from_fn(|i| if i >= 4080 { 0.0 } else { (-(i as f64) / STEPS as f64).exp2() as f32 })),
        }
    }
}

impl Pure {
    /// Phase in cycles (it wraps), attenuation in `STEPS` a halving. Full scale is +-1.
    #[inline(always)]
    pub fn sine(&self, phase: f32, attenuation: f32) -> f32 {
        let p = (phase - phase.floor()) * 4096.0;
        let a = attenuation.clamp(0.0, 4095.0);
        between(&self.sine, p) * between(&self.gain, a)
    }
}
#[inline(always)]
fn between(t: &[f32; 4097], x: f32) -> f32 {
    let i = (x as usize).min(4095);
    t[i] + (t[i + 1] - t[i]) * (x - i as f32)
}

/// Where an envelope goes and how fast.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shape {
    /// 0 to 63 each: four more is twice as fast. At 0 it moves one step in 4096 ticks.
    pub rates: [u8; 4],
    /// Heights above silence in steps, `FLOOR` to `TOP`. It goes to the first, the second and the third, stays there while the
    /// key is held, and then goes to the fourth, where it also starts.
    pub levels: [i32; 4],
}

/// Four rates and four levels, in the steps of a loudness that is counted logarithmically. It falls in a straight line of
/// decibels; it rises fast at first and slower near the top.
#[derive(Clone, Copy)]
pub struct Envelope {
    level: i32,
    stage: usize,
    clock: u32,
}

impl Envelope {
    pub const TOP: i32 = 4095;
    pub const FLOOR: i32 = 16;
    /// Rising from below this starts here: the first part of the way takes no time.
    const JUMP: i32 = 1716;

    pub fn new() -> Self {
        Self { level: Self::FLOOR, stage: 3, clock: 0 }
    }
    /// The key goes down or comes up; it goes on from where it is.
    pub fn key(&mut self, down: bool) {
        self.stage = if down { 0 } else { 3 };
    }
    pub fn level(&self) -> i32 {
        self.level
    }
    /// Which of the four levels it is heading for or holding.
    pub fn stage(&self) -> usize {
        self.stage
    }
    /// Straight to the last level, as if it had been let go long ago.
    pub fn rest(&mut self, s: &Shape) {
        (self.stage, self.level) = (3, s.levels[3]);
    }

    /// One tick: how many steps of the plain fall it covers now.
    #[inline(always)]
    fn steps(&self, rate: u8) -> i32 {
        // 4, 5, 6 or 7 ticks in every eight count
        const PATTERN: [u8; 4] = [0b1010_1010, 0b1110_1010, 0b1110_1110, 0b1111_1110];
        let (octave, part) = (rate as u32 / 4, rate as usize & 3);
        let every = 11u32.saturating_sub(octave);
        if self.clock & ((1 << every) - 1) != 0 { return 0 }
        let hit = PATTERN[part] >> (self.clock >> every & 7) & 1;
        (hit as i32) << octave.saturating_sub(11)
    }

    #[inline(always)]
    pub fn tick(&mut self, s: &Shape) -> i32 {
        self.clock = self.clock.wrapping_add(1);
        let to = s.levels[self.stage];
        if self.level != to {
            let by = self.steps(s.rates[self.stage].min(63));
            if self.level > to {
                self.level = (self.level - by).max(to);
            } else {
                if self.level < Self::JUMP { self.level = Self::JUMP.min(to) }
                self.level = (self.level + by * ((17 * 256 - self.level) >> 8)).min(to);
            }
        }
        if self.level == to && self.stage < 2 { self.stage += 1 }
        self.level
    }
}

impl Default for Envelope {
    fn default() -> Self {
        Self::new()
    }
}
