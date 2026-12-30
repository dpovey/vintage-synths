//! Reads the pitch of one voice from 50 to 1000 Hz: a low-pass leaves little but the fundamental, and the time between its rises is the cycle.
//! What it last read stands through noise and silence, as a held voltage would.

use std::f32::consts::TAU;

pub const LOWEST_HZ: f32 = 50.0;
pub const HIGHEST_HZ: f32 = 1000.0;
/// After a crossing the wave must have fallen this far below zero, as a share of its peak, before the next one counts.
const ARM: f32 = 0.35;
/// Quieter than this, nothing is read.
const HUSH: f32 = 2e-3;
/// The follower's time constant, in cycles, but no shorter than this.
const SETTLE_CYCLES: f32 = 1.0;
const SETTLE_S: f32 = 0.004;
/// A cycle is believed when it is within this many octaves of one of the two before.
const ALIKE: f32 = 0.12;

/// Two poles down.
#[derive(Clone, Copy, Default)]
struct TwoPole {
    s: [f32; 2],
}
impl TwoPole {
    #[inline]
    fn next(&mut self, x: f32, g: f32, k: f32) -> f32 {
        let v1 = (self.s[0] + g * (x - self.s[1])) / (1.0 + g * (g + k));
        let v2 = self.s[1] + g * v1;
        self.s = [2.0 * v1 - self.s[0], 2.0 * v2 - self.s[1]];
        v2
    }
}

#[derive(Clone)]
pub struct PitchReader {
    sr: f32,
    /// What the low-pass is set to, and its step.
    quality: f32,
    g: f32,
    poles: [TwoPole; 2],
    /// Takes away what moves slower than any voice.
    slow: f32,
    before: f32,
    peak: f32,
    armed: bool,
    /// Samples since the last rise.
    since: f32,
    /// The last two cycles, in octaves above 1 Hz.
    last: [f32; 2],
    target: f32,
    octaves: f32,
}
impl PitchReader {
    /// `hz`: what it says until it has read something.
    pub fn new(hz: f32, sr: f32) -> Self {
        let o = hz.log2();
        Self { sr, quality: 0.0, g: 0.0, poles: Default::default(), slow: 0.0, before: 0.0, peak: 0.0, armed: false, since: 0.0, last: [0.0; 2], target: o, octaves: o }
    }
    /// `quality_hz`: the low-pass, 100 to 1000 Hz. Best a little above the voice's own range: lower loses its high notes, higher lets overtones in.
    /// `voiced`: false holds the pitch.
    #[inline]
    pub fn next(&mut self, x: f32, quality_hz: f32, voiced: bool) {
        if quality_hz != self.quality {
            self.quality = quality_hz;
            self.g = (std::f32::consts::PI * quality_hz.clamp(20.0, 0.4 * self.sr) / self.sr).tan();
        }
        self.slow += (x - self.slow) * (TAU * 25.0 / self.sr).min(1.0);
        let [a, b] = &mut self.poles;
        // the two halves of a four-pole Butterworth
        let y = b.next(a.next(x - self.slow, self.g, 1.8478), self.g, 0.7654);
        self.peak = (self.peak - self.peak * 25.0 / self.sr).max(y.abs());
        self.since += 1.0;
        if y < -ARM * self.peak { self.armed = true }
        if self.armed && self.before < 0.0 && y >= 0.0 {
            self.armed = false;
            // how far into this sample it crossed
            let past = y / (y - self.before);
            let cycle = self.since - past;
            self.since = past;
            let hz = self.sr / cycle;
            if voiced && self.peak > HUSH && (LOWEST_HZ * 0.94..HIGHEST_HZ * 1.06).contains(&hz) {
                let o = hz.log2();
                if self.last.iter().any(|l| (o - l).abs() < ALIKE) { self.target = o }
                self.last = [self.last[1], o];
            } else {
                self.last = [0.0; 2];
            }
        }
        self.before = y;
        let t = (SETTLE_CYCLES / self.target.exp2()).max(SETTLE_S);
        self.octaves += (self.target - self.octaves) * (1.0 / (t * self.sr)).min(1.0);
    }
    /// In octaves above 1 Hz, as a voltage would have it.
    pub fn octaves(&self) -> f32 {
        self.octaves
    }
    /// Forgets the sound but not the pitch.
    pub fn clear(&mut self) {
        *self = Self { target: self.octaves, octaves: self.octaves, ..Self::new(1.0, self.sr) };
    }
}

#[cfg(test)]
mod tests;
