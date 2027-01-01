//! Hi-hats, crash and ride: the original plays them from memory chips, 32,768 samples of 6 bits each. What is in those chips is Roland's, so the sounds here are our own: many ringing
//! tones and a little noise, placed by a rule and as loud in each third of an octave as a real cymbal of that kind. From the converter on it is the original's way: a clock that has nothing to do
//! with ours counts through the memory, six bits become a staircase, a pair of transistors makes an envelope that a third one turns the staircase down with, and two filters round it.

use synth_dsp::circuit::{Circuit, Filter, GROUND};
use std::sync::LazyLock;
use super::drawn::S;

/// How loud a sound is in thirds of an octave from 250 Hz up, in decibels, at the clock that it was shaped for; how much it has lost at its end by itself, at first quickly and then evenly.
struct Shape { len: usize, clock: f64, bands: [i8; 19], loses: (f64, f64), seed: u64 }
/// Outlines in whole decibels of what the machine gives, without its filters. They say which bands ring, not with which tones.
const SHAPES: [Shape; 4] = [
    Shape { len: 0x6000, clock: 30e3, bands: [-24, -22, -14, -13, -12, -20, -13, -19, -7, -13, -9, -10, -3, -5, -1, 0, -1, -4, -40], loses: (3.0, 13.0), seed: 83 },
    Shape { len: 0x2000, clock: 30e3, bands: [-14, -15, -15, -14, -12, -17, -15, -15, -13, -13, -12, -9, -8, -4, -1, 0, -2, -4, -40], loses: (2.0, 9.0), seed: 909 },
    Shape { len: 0x8000, clock: 28.8e3, bands: [-30, -25, -16, -17, -18, -18, -19, -18, -13, -12, -11, -3, -2, -1, -2, -2, -6, -40, -40], loses: (1.0, 5.0), seed: 1984 },
    Shape { len: 0x8000, clock: 28.8e3, bands: [-35, -24, -22, -21, -23, -24, -20, -17, -23, -14, -18, -6, -9, -3, -3, 0, -5, -40, -40], loses: (4.0, 6.0), seed: 615 },
];
/// Tones in each band.
const TONES: usize = 14;

fn make(s: &Shape) -> Vec<i8> {
    let mut seed = s.seed;
    let mut dice = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 40) as f32 / (1u64 << 24) as f32
    };
    let mut wave = vec![0.0f32; s.len];
    let mut all = 0.0;
    for (k, db) in s.bands.iter().enumerate().filter(|b| *b.1 > -40) {
        let power = 10f32.powf(*db as f32 / 10.0);
        all += power;
        for i in 0..TONES {
            let hz = 250.0 * 2f32.powf((k as f32 + (i as f32 + dice()) / TONES as f32 - 0.5) / 3.0);
            let turn = std::f32::consts::TAU * hz / s.clock as f32;
            if turn > 3.0 { continue }
            let (sin, cos) = turn.sin_cos();
            // some die sooner than others
            let keep = 0.1f32.powf((0.1 + 0.6 * dice()) / s.len as f32);
            let (mut x, mut y) = (std::f32::consts::TAU * dice()).sin_cos();
            let a = (2.0 * power / TONES as f32).sqrt();
            for w in &mut wave {
                *w += a * x;
                (x, y) = (keep * (x * cos - y * sin), keep * (x * sin + y * cos));
            }
        }
    }
    let loud = all.sqrt();
    // the stick: noise for some hundred samples
    for (i, w) in wave.iter_mut().enumerate() { *w += loud * (2.0 * dice() - 1.0) * (1.2 * (-(i as f32) / 90.0).exp() + 0.12) }
    let (fast, slow) = (s.loses.0 as f32, s.loses.1 as f32);
    for (i, w) in wave.iter_mut().enumerate() {
        let at = i as f32 / s.len as f32;
        *w *= 10f32.powf(-(fast * (1.0 - (-at * 12.0).exp()) + slow * at) / 20.0);
    }
    // the whole range of the bits, with the rare peaks cut
    let most = 3.0 * loud;
    wave.iter().map(|w| (w / most * 32.0).floor().clamp(-32.0, 31.0) as i8).collect()
}
static MEMORY: LazyLock<[Vec<i8>; 4]> = LazyLock::new(|| {
    // a browser has no threads
    if cfg!(target_family = "wasm") { return SHAPES.each_ref().map(make) }
    std::thread::scope(|s| SHAPES.each_ref().map(|shape| s.spawn(move || make(shape))).map(|t| t.join().expect("a sound is made")))
});

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Metal { Hat, Crash, Ride }

/// The supply of the logic, which the envelope's current is measured from.
const HIGH: f64 = 5.0;
const VT: f64 = 0.02585;
/// The memory's address clock for the hats: IC72's oscillator halved.
const HAT_HZ: f64 = 30e3;
/// What the ladder of RM0621 leaves over 22 ohms, from the lowest code to the highest.
const LADDER: f64 = 5.0 * 22.0 / 5022.0;
/// What the levels' amplifiers make of it with LEVEL open: 50k over 22k.
const LEVEL: f64 = 50.0 / 22.0;

/// The knobs. `tune` is crash's and ride's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knobs { pub tune: f32, pub open: f32, pub closed: f32 }

pub struct Cymbal {
    kind: Metal,
    dt: f64,
    /// Which sound of `MEMORY`, where in it, and what share of this address has passed. At its end it stops.
    sound: usize,
    at: usize,
    part: f64,
    shut: bool,
    /// Volts of the capacitor that times the hats' envelope.
    decay: f64,
    /// What the accent makes of the envelope's current.
    accent: f64,
    filter: Filter<1, 1>,
}
impl Clone for Cymbal {
    fn clone(&self) -> Self {
        Self { filter: self.filter.clone(), ..*self }
    }
}

/// Two low-passes with followers, and the capacitor before LEVEL. Hats: R480, R475, C148, C149, Q80, R477, R479, C150, C151, Q81, C134, R444; crash and ride have the same with 10 uF at the end.
fn filter(sr: f64, last: f64) -> Filter<1, 1> {
    let mut c = Circuit::default();
    let input = c.source();
    let mut from = input;
    for (back, down) in [(1200e-12, 1000e-12), (2700e-12, 390e-12)] {
        let (a, b, o) = (c.node(), c.node(), c.node());
        c.resistor(from, a, 5.6e3);
        c.resistor(a, b, 5.6e3);
        c.capacitor(b, GROUND, down);
        c.amplifier(b, o, o);
        c.capacitor(a, o, back);
        from = o;
    }
    let out = c.node();
    c.capacitor(from, out, last);
    c.resistor(out, GROUND, 22e3);
    c.build([input], [out], sr)
}

impl Cymbal {
    pub fn new(sr: f64, kind: Metal) -> Self {
        LazyLock::force(&MEMORY);
        // C134 is 0.01 uF from serial number 415300 on
        let last = if kind == Metal::Hat { 0.01e-6 } else { 10e-6 };
        Self { kind, dt: 1.0 / sr, sound: 0, at: usize::MAX, part: 0.0, shut: false, decay: 0.0, accent: 0.0, filter: filter(sr, last) }
    }
    /// `accent` in volts from its converter; `shut`: the hi-hat is closed, which ends an open one as both are one voice.
    pub fn hit(&mut self, accent: f64, shut: bool) {
        self.shut = shut;
        self.sound = match self.kind { Metal::Hat => shut as usize, Metal::Crash => 2, Metal::Ride => 3 };
        (self.at, self.part, self.decay) = (0, 0.0, 0.0);
        // the pair's first base: the accent through the ladder's own 5k and R481, 5 V through R489 or R428, and through R488 while it runs. The second is at 5 V
        let hold = if self.kind == Metal::Hat { 150.0 } else { 220.0 };
        let off = (HIGH - accent) / 9.7e3 / (1.0 / hold + 1.0 / 9.7e3 + 1.0 / 2.2e3);
        self.accent = (-off / VT).exp();
    }
    /// Volts at the output with LEVEL open.
    #[inline]
    pub fn next(&mut self, k: Knobs) -> f64 {
        let memory = &MEMORY[self.sound];
        if self.at >= memory.len() { return self.filter.process([0.0])[0] as f64 * LEVEL }
        let clock = match self.kind {
            Metal::Hat => HAT_HZ,
            // R443 and VR25, C131, halved
            _ => 1.0 / (2.2 * (6.8e3 + 10e3 * (1.0 - k.tune as f64)) * 470e-12) / 2.0,
        };
        // the staircase's mean over this sample
        let (mut left, mut sum) = (clock * self.dt, 0.0);
        let whole = left;
        while left > 0.0 && self.at < memory.len() {
            let part = left.min(1.0 - self.part);
            sum += part * memory[self.at] as f64;
            self.part += part;
            left -= part;
            if self.part >= 1.0 - 1e-9 { (self.part, self.at) = (0.0, self.at + 1) }
        }
        let volts = LADDER / 64.0 * sum / whole;
        let current = match self.kind {
            Metal::Hat => {
                // R452 and VR23 always charge C135, R451 and VR21 when it is closed, and R453, whose current is the envelope
                let through = 1.0 / (100e3 + 1e6 * k.open as f64) + if self.shut { 1.0 / (10e3 + 100e3 * k.closed as f64) } else { 0.0 };
                self.decay += (HIGH - self.decay) * (through + 1.0 / 220e3) * self.dt / 1e-6;
                (HIGH - self.decay) / 220e3
            }
            // the address's upper six bits are a falling staircase
            kind => HIGH * (1.0 - (self.at >> 9).min(63) as f64 / 64.0) / if kind == Metal::Crash { 270e3 } else { 470e3 },
        } * self.accent;
        // Q85: with its emitter at an amplifier's input and so much into its base, Ebers and Moll's equations have this answer
        const FORTH: f64 = 1.0 / 300.0;
        const BACK: f64 = 1.0 / S;
        let q = (-volts / VT).exp();
        let into = current * (1.0 + FORTH - q) / (FORTH + BACK * q);
        // IC67b turns it over, and so does LEVEL's amplifier
        self.filter.process([(47e3 * into) as f32])[0] as f64 * LEVEL
    }
    pub fn settle(&mut self) {
        self.at = usize::MAX;
        self.filter.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They use their six bits, and last as long as they are.
    #[test]
    fn the_memory_is_full() {
        for (m, s) in MEMORY.iter().zip(&SHAPES) {
            assert_eq!(m.len(), s.len);
            let (low, high) = (*m.iter().min().unwrap(), *m.iter().max().unwrap());
            let rms = |x: &[i8]| (x.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt();
            let [first, last] = [&m[..2000], &m[m.len() - 2000..]].map(rms);
            println!("{low} to {high}, {first:.1} at first and {last:.1} at the end");
            assert!(low < -28 && high > 24 && first > 7.0 && last > 0.8);
        }
    }
    /// TUNE sets how fast the memory is read: 28.8 to 71 kHz.
    #[test]
    fn tune_is_the_clock() {
        let sr = 96e3;
        for (tune, hz) in [(0.0, 28.8e3), (1.0, 71.1e3)] {
            let mut c = Cymbal::new(sr, Metal::Crash);
            c.hit(5.0, false);
            let k = Knobs { tune, open: 0.5, closed: 0.5 };
            let n = (0..).take_while(|_| { c.next(k); c.at < 0x8000 }).count();
            let got = 32768.0 / (n as f64 / sr);
            println!("{got:.0} Hz");
            assert!((got / hz - 1.0).abs() < 0.005);
        }
    }
}
