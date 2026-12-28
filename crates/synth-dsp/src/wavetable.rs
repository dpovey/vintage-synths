//! Wavetable oscillators in the format of the early 1980s: a cycle has 128 samples of 8 bits, of which the first half is stored and
//! the second is its mirror image upside down, and a table has 64 positions of which only some are stored and the rest are blends of
//! their neighbours. The waves are our own; `tables` computes them.
//!
//! `Stepped` reads them as that hardware did, one stored sample at a time from a fast clock, so high notes ring with frequencies that
//! are not in the wave and positions change with a jump. `Clean` reads the same waves without either.

mod tables;

pub use tables::{NAMES, TABLES};
use std::sync::LazyLock;

/// Positions in a table. The oscillators can also run on past the end, into the `UPPER` table.
pub const POSITIONS: usize = 64;
/// Stored samples of a wave.
pub const HALF: usize = 64;
const CYCLE: usize = 2 * HALF;
/// The table that lies behind every other: waves to choose from, not a sweep.
pub const UPPER: usize = TABLES - 1;
/// The last place that can be reached: a table and the upper one behind it.
pub const LAST: usize = 2 * POSITIONS - 1;

/// Half waves with fewer and fewer harmonics: 64, 32 ... 1, each with four samples to half a cycle of its highest one.
const LEVELS: usize = 7;
const FINEST: usize = 4 * HALF;
const SMOOTH: usize = 2 * FINEST - 4;

pub struct Waves {
    stored: Vec<[u8; HALF]>,
    smooth: Vec<[f32; SMOOTH]>,
}

/// Computed once, for every oscillator; call it before the sound starts.
pub fn waves() -> &'static Waves {
    static WAVES: LazyLock<Waves> = LazyLock::new(Waves::new);
    &WAVES
}

impl Waves {
    fn new() -> Self {
        let exact = tables::all();
        // sines at the middles of `n` samples to a cycle
        let sines = |n: usize| -> Vec<f32> { (0..2 * n).map(|i| (std::f64::consts::PI * i as f64 / n as f64).sin() as f32).collect() };
        let analyse = sines(CYCLE);
        let levels: Vec<Vec<f32>> = (0..LEVELS).map(|l| sines(2 * FINEST >> l)).collect();
        let smooth = exact.iter().map(|w| {
            let harmonic: Vec<f32> = (1..=HALF).map(|k| {
                let sum: f32 = w.iter().enumerate().map(|(i, x)| x * analyse[(2 * i + 1) * k % (2 * CYCLE)]).sum();
                sum * if k == HALF { 2.0 } else { 4.0 } / CYCLE as f32
            }).collect();
            let mut out = [0.0; SMOOTH];
            for (l, sine) in levels.iter().enumerate() {
                for i in 0..FINEST >> l {
                    out[offset(l) + i] = harmonic[..HALF >> l].iter().enumerate().map(|(k, a)| a * sine[(2 * i + 1) * (k + 1) % sine.len()]).sum();
                }
            }
            out
        }).collect();
        // the blends between stored waves are worked out from their bytes
        let mut stored: Vec<[u8; HALF]> = exact.iter().map(|w| w.map(byte)).collect();
        for t in 0..TABLES {
            for i in 0..POSITIONS {
                if let Some((a, b, share)) = tables::between(t, i) {
                    let (a, b) = (stored[t * POSITIONS + a], stored[t * POSITIONS + b]);
                    stored[t * POSITIONS + i] = std::array::from_fn(|n| (a[n] as f32 + (b[n] as f32 - a[n] as f32) * share).round() as u8);
                }
            }
        }
        Self { stored, smooth }
    }
    fn index(table: usize, at: usize) -> usize {
        let at = at.min(LAST);
        if at < POSITIONS { table.min(UPPER) * POSITIONS + at } else { UPPER * POSITIONS + at - POSITIONS }
    }
    /// The first half of a wave, as stored; `at` 0..=`LAST`.
    #[inline]
    pub fn stored(&self, table: usize, at: usize) -> &[u8; HALF] {
        &self.stored[Self::index(table, at)]
    }
    /// One sample of the whole cycle, -1..1.
    #[inline]
    pub fn sample(wave: &[u8; HALF], n: usize) -> f32 {
        let v = if n < HALF { wave[n] } else { 255 - wave[(CYCLE - 1 - n) & (HALF - 1)] };
        (v as f32 - 127.5) / 127.5
    }
}
fn byte(x: f32) -> u8 {
    (127.5 + 127.5 * x).round().clamp(0.0, 255.0) as u8
}
/// Where a level starts.
const fn offset(level: usize) -> usize {
    2 * FINEST - (2 * FINEST >> level)
}

/// Clock of the hardware, in samples a second: 25 MHz divided by 8 and by its 17 time slots.
pub const CHIP: f64 = 25e6 / 8.0 / 17.0;
/// A cycle, as its phase counts.
const TURN: u32 = 1 << 20;

/// Run it at `CHIP`.
#[derive(Clone, Default)]
pub struct Stepped {
    phase: u32,
}
impl Stepped {
    pub fn at_phase(cycles: f32) -> Self {
        Self { phase: (cycles.fract() * TURN as f32) as u32 }
    }
    /// The nearest frequency it has; they lie 0.18 Hz apart and end at 11.5 kHz.
    #[inline]
    pub fn step(hz: f32) -> u32 {
        (hz * (TURN as f64 / CHIP) as f32 + 0.5).clamp(0.0, 65535.0) as u32
    }
    #[inline]
    pub fn next(&mut self, step: u32, wave: &[u8; HALF]) -> f32 {
        self.phase = (self.phase + step) % TURN;
        Waves::sample(wave, (self.phase / (TURN / CYCLE as u32)) as usize)
    }
    /// If the last sample was the first of a cycle: how long ago the cycle began, 0..1 of a sample.
    #[inline]
    pub fn wrapped(&self, step: u32) -> Option<f32> {
        (self.phase < step).then(|| self.phase as f32 / step as f32)
    }
}

/// Run it oversampled twice.
#[derive(Clone, Default)]
pub struct Clean {
    phase: f32,
}
impl Clean {
    pub fn at_phase(cycles: f32) -> Self {
        Self { phase: cycles.fract() }
    }
    /// `dt`: frequency over sample rate. `at`: 0..=`LAST`, and between two waves a blend of them.
    #[inline]
    pub fn next(&mut self, waves: &Waves, dt: f32, table: usize, at: f32) -> f32 {
        self.phase += dt;
        self.phase -= self.phase.floor();
        // the most harmonics that stay below the oversampled rate's own limit
        let level = (0..LEVELS).find(|l| (HALF >> l) as f32 * dt < 0.5).unwrap_or(LEVELS - 1);
        let half = FINEST >> level;
        let x = self.phase * (2 * half) as f32 + (2 * half) as f32 - 0.5;
        let (i, t) = (x as usize, x.fract());
        // four points around it, and the curve through them
        let near: [(usize, f32); 4] = std::array::from_fn(|k| {
            let n = (i + k).wrapping_sub(1) & (2 * half - 1);
            if n < half { (n, 1.0) } else { (2 * half - 1 - n, -1.0) }
        });
        let read = |place: usize| {
            let w = &waves.smooth[Waves::index(table, place)][offset(level)..][..half];
            let [a, b, c, d] = near.map(|(n, sign)| sign * w[n]);
            b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
        };
        let at = at.clamp(0.0, LAST as f32);
        let (low, share) = (read(at as usize), at.fract());
        if share == 0.0 { low } else { low + share * (read(at as usize + 1) - low) }
    }
}

#[cfg(test)]
mod tests;
