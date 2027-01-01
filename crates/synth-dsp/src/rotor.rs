//! A chorus and tremolo that imitates a rotating speaker: a bucket-brigade delay with two taps, each of which an oscillator
//! fades up on one side while it goes down on the other. One turns fast, one at a ninth of its speed.

use std::f32::consts::TAU;

const SIZE: usize = 2048;
/// The first tap, in seconds; the second is twice as far. The slow oscillator moves both by this share at full depth.
const NEAR_S: f32 = 0.0025;
const SWAY: f32 = 0.28;
/// Levels with the effect on: the dry sound drops.
const DRY: f32 = 0.4;
const TAPS: [f32; 2] = [0.65, 0.58];
/// Turns of the fast oscillator to one of the slow.
const GEAR: f32 = 9.0;
/// Bandwidth of the delayed sound.
const TONE_HZ: f32 = 8000.0;

#[derive(Clone)]
pub struct Rotor {
    line: Box<[f32; SIZE]>,
    at: usize,
    sr: f32,
    /// Of the slow oscillator; the fast one runs in step with it.
    phase: f32,
    on: f32,
    depth: f32,
    k: f32,
    tone: [f32; 2],
    tone_k: f32,
}

impl Rotor {
    /// How long it goes on sounding after its input stops.
    pub const TAIL_S: f32 = 0.05;

    /// Up to 192 kHz.
    pub fn new(sr: f32) -> Self {
        let k = |s: f32| 1.0 - (-1.0 / (s * sr)).exp();
        Self { line: Box::new([0.0; SIZE]), at: 0, sr, phase: 0.0, on: 0.0, depth: 0.0, k: k(0.01), tone: [0.0; 2], tone_k: k(1.0 / (TAU * TONE_HZ)) }
    }
    pub fn clear(&mut self) {
        self.line.fill(0.0);
        self.tone = [0.0; 2];
    }
    /// Clears it, to begin again with the dry sound alone.
    pub fn stop(&mut self) {
        self.clear();
        self.on = 0.0;
    }
    /// As a new one, without taking memory.
    pub fn renew(&mut self) {
        self.stop();
        (self.at, self.phase, self.depth) = (0, 0.0, 0.0);
    }
    fn tap(&self, delay_s: f32) -> f32 {
        let d = (delay_s * self.sr).clamp(1.0, SIZE as f32 - 2.0);
        let (n, t) = (d as usize, d.fract());
        let back = |k: usize| self.line[(self.at + SIZE - k) % SIZE];
        back(n) + (back(n + 1) - back(n)) * t
    }
    /// Left and right. Off, the sound passes unchanged. `hz` is the fast oscillator's; `depth` 0..1.
    #[inline]
    pub fn next(&mut self, x: f32, on: bool, hz: f32, depth: f32) -> (f32, f32) {
        self.on += (on as u8 as f32 - self.on) * self.k;
        self.depth += (depth - self.depth) * self.k;
        self.phase = (self.phase + hz / (GEAR * self.sr)).fract();
        self.at = (self.at + 1) % SIZE;
        self.line[self.at] = x;
        if self.on < 1e-5 && !on { return (x, x) }
        let (slow, fast) = ((TAU * self.phase).sin(), (TAU * GEAR * self.phase).sin());
        let near = NEAR_S * (1.0 + SWAY * self.depth * slow);
        let wet = [near, 2.0 * near].map(|d| self.tap(d));
        for (t, w) in self.tone.iter_mut().zip(wet) { *t += (w - *t) * self.tone_k }
        let side = |s: f32| {
            let fade = [fast, slow].map(|v| 1.0 + s * self.depth * v);
            let y = DRY * x + TAPS[0] * fade[0] * self.tone[0] + TAPS[1] * fade[1] * self.tone[1];
            x + (y - x) * self.on
        };
        (side(1.0), side(-1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(on: bool, hz: f32, depth: f32) -> Vec<(f32, f32)> {
        let mut r = Rotor::new(48000.0);
        (0..96000).map(|i| r.next((TAU * 1000.0 * i as f32 / 48000.0).sin(), on, hz, depth)).collect()
    }
    /// How far the level of 10 ms stretches goes up and down, as a ratio.
    fn swing(x: &[f32]) -> f32 {
        let e: Vec<f32> = x[24000..].chunks(480).map(|c| c.iter().map(|v| v * v).sum::<f32>().sqrt()).collect();
        e.iter().fold(0.0f32, |a, b| a.max(*b)) / e.iter().fold(f32::MAX, |a, b| a.min(*b))
    }

    #[test]
    fn off_it_does_nothing() {
        assert!(run(false, 6.0, 1.0).iter().enumerate().all(|(i, (l, r))| l == r && *l == (TAU * 1000.0 * i as f32 / 48000.0).sin()));
    }

    #[test]
    fn depth_makes_the_level_turn_and_the_sides_differ() {
        let left = |v: Vec<(f32, f32)>| v.into_iter().map(|x| x.0).collect::<Vec<_>>();
        assert!(swing(&left(run(true, 6.0, 0.0))) < 1.02);
        assert!(swing(&left(run(true, 6.0, 1.0))) > 2.0);
        let apart = |d| run(true, 6.0, d)[48000..].iter().map(|(l, r)| (l - r).abs()).fold(0.0, f32::max);
        assert!(apart(0.0) < 1e-3 && apart(1.0) > 0.3);
    }
}
