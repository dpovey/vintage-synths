//! Hi-hats, crash and ride: the original plays them from memory chips, 32,768 samples of 6 bits each. What is in those chips is Roland's, so the sounds here are our own: many ringing
//! tones and a little noise, placed by a rule and as loud in each third of an octave as a real cymbal of that kind. From the converter on it is the original's way: a clock that has nothing to do
//! with ours counts through the memory, six bits become a staircase, a pair of transistors makes an envelope that a third one turns the staircase down with, and two filters round it.

use synth_dsp::{board::Board, circuit::Filter, parts::Parts};
use std::sync::LazyLock;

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
/// What a converter, a chain of resistors (RM0621), has between its volts and its output.
const LADDER: f64 = 5e3;

/// What a cymbal's sums take from its parts.
#[derive(Clone, Copy)]
struct Law {
    /// What the staircase has over R482, from the lowest code to the highest.
    stairs: f64,
    /// Siemens at the pair's first base: through R481 and the converter to the accent, and all of them with R489 and R488.
    accent: f64,
    all: f64,
    /// Volts of the envelope, or of the address's staircase, for an ampere: R453 or R432.
    envelope: f64,
    /// Q85's gains, and R483.
    forth: f64,
    back: f64,
    turned: f64,
    /// What LEVEL's amplifier makes of it with LEVEL open.
    level: f64,
    moves: Moves,
}
#[derive(Clone, Copy)]
enum Moves {
    /// C135, and what fills it: R452 and VR23 always, R451 and VR21 when it is closed.
    Hats { farads: f64, open: [f64; 2], closed: [f64; 2] },
    /// R443 and VR25, and C131.
    Clock { ohms: [f64; 2], farads: f64 },
}
impl Law {
    /// `names`: R482, R481, R489, R488, R453, Q85, R483, VR22 and R444, or what they are in the other list.
    fn of(list: &Parts, names: [&str; 9], moves: Moves) -> Self {
        let of = |name: &str| list.part(name).number();
        let [stairs, accent, hold, run, envelope, q, turned, level, before] = names;
        let (accent, q) = (1.0 / (LADDER + of(accent)), list.part(q));
        Self {
            stairs: HIGH * of(stairs) / (LADDER + of(stairs)), accent, all: 1.0 / of(hold) + accent + 1.0 / of(run), envelope: of(envelope),
            forth: 1.0 / q.of_type("gain"), back: 1.0 / q.of_type("reverse"), turned: of(turned), level: of(level) / of(before), moves,
        }
    }
}
fn hats() -> Parts {
    Parts::read(include_str!("../../../../circuits/drumr83/hats.txt"))
}
fn cymbals(ride: bool) -> Parts {
    Parts::version(include_str!("../../../../circuits/drumr83/cymbals.txt"), if ride { "ride" } else { "crash" })
}

/// The knobs. `tune` is crash's and ride's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knobs { pub tune: f32, pub open: f32, pub closed: f32 }

pub struct Cymbal {
    kind: Metal,
    dt: f64,
    /// The sound, where in it, and what share of this address has passed. At its end it stops.
    memory: &'static [i8],
    at: usize,
    part: f64,
    shut: bool,
    /// Volts of the capacitor that times the hats' envelope.
    decay: f64,
    /// What the accent makes of the envelope's current.
    accent: f64,
    law: Law,
    filter: Filter<1, 1>,
}
impl Clone for Cymbal {
    fn clone(&self) -> Self {
        Self { filter: self.filter.clone(), ..*self }
    }
}

/// Two low-passes with followers, and the capacitor before LEVEL: what is left of a list when `left_out` is gone.
fn filter(sr: f64, list: Parts, followers: [&str; 2], [before, load]: [&str; 2], left_out: &[(&'static str, &'static str)]) -> Filter<1, 1> {
    // nothing here hangs on a supply
    let mut b = Board::new(&[]);
    let input = b.source("turned");
    for q in followers { list.ideal_follower(&mut b, q) }
    let r = list.take(load);
    let out = list.part(before).other(list.part(followers[1]).ends[2]);
    b.r(out, "gnd", r.number());
    assert!(r.other("sum") == out, "{load} goes from {before} to the amplifier's input, which stays at ground");
    list.place(&mut b, left_out);
    let out = b.at(out);
    b.c.build([input], [out], sr)
}

impl Cymbal {
    pub fn new(sr: f64, kind: Metal) -> Self {
        LazyLock::force(&MEMORY);
        let (law, filter) = if kind == Metal::Hat {
            let list = hats();
            let of = |name: &str| list.part(name).number();
            let moves = Moves::Hats { farads: of("C135"), open: [of("R452"), of("VR23")], closed: [of("R451"), of("VR21")] };
            let law = Law::of(&list, ["R482", "R481", "R489", "R488", "R453", "Q85", "R483", "VR22", "R444"], moves);
            (law, filter(sr, list, ["Q80", "Q81"], ["C134", "R444"], &[
                ("IC72c IC72d R492 R493 C160", "the clock is typed, as `HAT_HZ`: by these it would be a third faster than the notes' text says (F-1714)"),
                ("R482 Q85 R483", "the staircase and what turns it down are sums: `next`"),
                ("C157 R485 IC67b", "no sum has them: C157 only cuts below 3 Hz, a current is the same behind R485, and the op-amp is ideal"),
                ("C135 R452 VR23 R451 VR21 R453 R489 R481 R488", "the envelope is a sum: `hit` and `next`"),
                ("R454 R455 Q74 R447 R448 Q72 R449 R450 Q73", "no sum has them: they are switches, which `hit` turns"),
                ("IC67a C156 R484 Q84a Q84b R490", "no sum has them: the pair goes by its law alone, and next to no current flows in R490"),
                ("R476 R478", "they load followers, whose outputs are ideal"), ("IC65b VR22", "LEVEL is a number"),
            ]))
        } else {
            let list = cymbals(kind == Metal::Ride);
            let of = |name: &str| list.part(name).number();
            let moves = Moves::Clock { ohms: [of("R443"), of("VR25")], farads: of("C131") };
            let law = Law::of(&list, ["R431", "R426", "R428", "R427", "R432", "Q71", "R425", "VR24", "R445"], moves);
            (law, filter(sr, list, ["Q75", "Q76"], ["C132", "R445"], &[
                ("VR25 R443 C131", "the clock goes by its law: `next`"),
                ("R442 IC59c IC59b", "the clock's law has no number of theirs: gates turn at half their supply, and next to no current flows in R442"),
                ("R431 Q71 R425", "the staircase and what turns it down are sums: `next`"),
                ("C127 IC51b", "no sum has them: C127 only cuts below 3 Hz, and the op-amp is ideal"),
                ("R432 R428 R426 R427", "the envelope is a sum: `hit` and `next`"),
                ("IC52b C126 R430 Q70a Q70b R429", "no sum has them: the pair goes by its law alone, and next to no current flows in R429"),
                ("R458 R460", "they load followers, whose outputs are ideal"), ("IC65a VR24", "LEVEL is a number"),
            ]))
        };
        Self { kind, dt: 1.0 / sr, memory: &MEMORY[0], at: usize::MAX, part: 0.0, shut: false, decay: 0.0, accent: 0.0, law, filter }
    }
    /// `accent` in volts from its converter; `shut`: the hi-hat is closed, which ends an open one as both are one voice.
    pub fn hit(&mut self, accent: f64, shut: bool) {
        self.shut = shut;
        self.memory = &MEMORY[match self.kind { Metal::Hat => shut as usize, Metal::Crash => 2, Metal::Ride => 3 }];
        (self.at, self.part, self.decay) = (0, 0.0, 0.0);
        // the pair's first base: the accent, 5 V through R489 or R428, and through R488 or R427 while it runs. The second is at 5 V
        let off = (HIGH - accent) * self.law.accent / self.law.all;
        self.accent = (-off / VT).exp();
    }
    /// Volts at the output with LEVEL open.
    #[inline]
    pub fn next(&mut self, k: Knobs) -> f64 {
        let (memory, law) = (self.memory, &self.law);
        if self.at >= memory.len() { return self.filter.process([0.0])[0] as f64 * law.level }
        let clock = match law.moves {
            Moves::Hats { .. } => HAT_HZ,
            // halved
            Moves::Clock { ohms: [least, more], farads } => 1.0 / (2.2 * (least + more * (1.0 - k.tune as f64)) * farads) / 2.0,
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
        let volts = law.stairs / 64.0 * sum / whole;
        let current = match law.moves {
            Moves::Hats { farads, open, closed } => {
                let through = 1.0 / (open[0] + open[1] * k.open as f64) + if self.shut { 1.0 / (closed[0] + closed[1] * k.closed as f64) } else { 0.0 };
                self.decay += (HIGH - self.decay) * (through + 1.0 / law.envelope) * self.dt / farads;
                (HIGH - self.decay) / law.envelope
            }
            // the address's upper six bits are a falling staircase
            Moves::Clock { .. } => HIGH * (1.0 - (self.at >> 9).min(63) as f64 / 64.0) / law.envelope,
        } * self.accent;
        // Q85: with its emitter at an amplifier's input and so much into its base, Ebers and Moll's equations have this answer
        let q = (-volts / VT).exp();
        let into = current * (1.0 + law.forth - q) / (law.forth + law.back * q);
        // IC67b turns it over, and so does LEVEL's amplifier
        self.filter.process([(law.turned * into) as f32])[0] as f64 * law.level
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
    /// From the memory to the output, against what ngspice makes of the notes' printed values (`scripts/drumr83_circuits.py metal`, typed on its own), with the same dice in place of our sounds.
    #[test]
    fn they_are_their_drawings_in_ngspice() {
        let mut seed = 1u64;
        let memory: &'static [i8] = Vec::leak((0..0x2000).map(|_| {
            seed = (seed * 1103515245 + 12345) % (1 << 31);
            (seed >> 16 & 63) as i8 - 32
        }).collect());
        // so fine that how a step falls between two samples doesn't count
        let (each, mut expected, mut wrong) = (768, EXPECTED.iter(), vec![]);
        for line in include_str!("metal/ngspice.txt").lines() {
            let (head, volts) = line.split_once(": ").unwrap();
            let want: Vec<f64> = volts.split(' ').map(|x| x.parse().unwrap()).collect();
            let knob = |n: &str| head.split(' ').find_map(|w| w.strip_prefix(n)?.strip_prefix('=')).map(|x| x.parse::<f64>().unwrap());
            let kind = match &head[..3] { "hat" => Metal::Hat, "cra" => Metal::Crash, _ => Metal::Ride };
            let mut c = Cymbal::new(each as f64 / 0.49e-3, kind);
            c.hit(knob("accent").unwrap(), knob("closed").is_some());
            c.memory = memory;
            let k = Knobs { tune: knob("tune").unwrap_or(0.0) as f32, open: knob("open").unwrap_or(0.0) as f32, closed: knob("closed").unwrap_or(0.0) as f32 };
            let y: Vec<f64> = (0..want.len() * each).map(|_| c.next(k)).collect();
            // a sample is the mean of its span, so a moment between two spans is the mean of both
            let got: Vec<f64> = (0..want.len()).map(|i| if i == 0 { 0.0 } else { (y[i * each - 1] + y[i * each]) / 2.0 }).collect();
            let sum = |x: &mut dyn Iterator<Item = f64>| x.sum::<f64>();
            let [all, both] = [&want, &got].map(|x| sum(&mut x.iter().zip(&want).map(|(a, b)| a * b)));
            // how many times louder, and what differs when that is taken out
            let times = both / all;
            let (loud, far) = (20.0 * times.abs().log10(), 10.0 * (sum(&mut got.iter().zip(&want).map(|(a, b)| (a / times - b).powi(2))) / all).log10());
            println!("{head}: {loud:.2} dB louder, and what differs then is {far:.1} dB");
            let (more, most) = expected.next().unwrap();
            if far > *most || (loud - more).abs() > 0.1 || times < 0.0 { wrong.push(head) }
        }
        assert!(wrong.is_empty() && expected.next().is_none(), "{wrong:?}");
    }
    /// For each stroke, in decibels: how much louder ours is, and what may differ besides, which is just more than what does. Louder it is mostly for two things that the sums leave out (F-1699):
    /// what the third transistor takes loads the 22 ohms at the converter, and the converter of crash's and ride's envelope has 5k of its own. 0.1 to 0.2 of it isn't explained.
    const EXPECTED: [(f64, f64); 9] = [(0.48, -36.0), (0.43, -35.5), (0.50, -36.0), (0.28, -37.0), (0.36, -34.0), (0.16, -39.5), (0.20, -35.5), (0.68, -30.0), (0.29, -35.5)];
}
