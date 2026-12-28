//! A hundred short sounds: 47 struck, plucked, blown and bowed ones that end by themselves, 29 loops, and 24 loops that play several in turn.
//!
//! They are ours, made by adding sines and shaped noise when first asked for. Every one is `RATE` samples a second with `CYCLE` samples to a
//! cycle, so all are in tune with each other. Unpitched ones follow the keys as the others do.
use super::turn;
use crate::Noise;
use std::sync::LazyLock;

pub const RATE: f32 = 32000.0;
pub const CYCLE: usize = 128;
const HZ: f32 = RATE / CYCLE as f32;
/// How many times a sound is halved for the higher notes of the clean setting.
const HALVED: usize = 4;

pub struct Sound {
    /// Each has half the samples of the one before.
    levels: [Box<[i16]>; HALVED],
    pub looped: bool,
}

pub const NAMES: [&str; 100] = [
    "Wood Bar", "Metal Bar", "Hard Bar 1", "Hard Bar 2", "Log", "Mallet", "Skin Drum", "Thumb Tine", "Pluck", "Chink",
    "Twin Bell", "Triangle", "Bells", "Scrape", "Pick", "Low Piano", "Mid Piano", "High Piano", "Quill", "Harp",
    "Organ Click", "Steel Str", "Nylon Str", "E Guitar 1", "E Guitar 2", "Dirty Gtr", "Pick Bass", "Pop Bass", "Thump", "Upright",
    "Reed Pipe", "Breath", "Steam", "Low Flute", "High Flute", "Ridges", "Wood Flute", "Overblow", "Lips 1", "Lips 2",
    "Trumpet", "Trombones", "Bow Bass", "Bow Cello", "Bow Edge", "Bow Group", "Pizz", "Drawbar Lp", "Hi Organ Lp", "Lo Organ Lp",
    "E Piano Lp 1", "E Piano Lp 2", "Clav Lp", "Quill Lp", "E Bass Lp 1", "Upright Lp", "E Bass Lp 2", "E Bass Lp 3", "E Guitar Lp", "Cello Lp",
    "Violin Lp", "Reed Lp", "Sax Lp 1", "Sax Lp 2", "Aah Lp", "Ooh Lp", "Low Voice 1", "Spectrum 1", "Spectrum 2", "Spectrum 3",
    "Spectrum 4", "Spectrum 5", "Spectrum 6", "Spectrum 7", "Low Voice 2", "Noise Lp", "Pattern 1", "Pattern 2", "Pattern 3", "Pattern 4",
    "Pattern 5", "Pattern 6", "Pattern 7", "Pattern 8", "Pattern 9", "Pattern 10", "Pattern 11", "Pattern 12", "Pattern 13", "Pattern 14",
    "Pattern 15", "Pattern 16", "Pattern 17", "Pattern 18", "Pattern 19", "Pattern 20", "Pattern 21", "Pattern 22", "Pattern 23", "Pattern 24",
];
const FIRST_LOOP: usize = 47;
const FIRST_PATTERN: usize = 76;

/// All of them. The first call makes them, so make it before any sound is due.
pub fn all() -> &'static [Sound; 100] {
    static ALL: LazyLock<Box<[Sound; 100]>> = LazyLock::new(|| {
        let mut plain: Vec<Vec<f32>> = (0..FIRST_PATTERN).map(|i| even(if i < FIRST_LOOP { single(i) } else { from_zero(looped(i - FIRST_LOOP)) })).collect();
        for steps in &PATTERNS { let p = even(pattern(steps, &plain)); plain.push(p) }
        let sounds: Vec<Sound> = plain.into_iter().enumerate().map(|(i, y)| Sound::new(y, i >= FIRST_LOOP)).collect();
        sounds.try_into().unwrap_or_else(|_| unreachable!("a hundred names"))
    });
    &ALL
}

/// Where a voice is in a sound.
#[derive(Clone, Copy, Debug, Default)]
pub struct Play {
    at: f64,
}
impl Sound {
    fn new(y: Vec<f32>, looped: bool) -> Self {
        let mut level = y;
        Self {
            looped,
            levels: std::array::from_fn(|i| {
                if i > 0 { level = half(&level, looped) }
                level.iter().map(|x| (x * 32767.0).round() as i16).collect()
            }),
        }
    }
    /// The level to read at `rate`, in samples of the sound for each step.
    pub fn level_for(rate: f32) -> usize {
        (rate.max(1.0).log2().ceil() as usize).min(HALVED - 1)
    }
    /// It has ended by itself.
    pub fn over(&self, p: &Play) -> bool {
        !self.looped && p.at >= self.levels[0].len() as f64
    }
    /// The sample at `p`, then `rate` samples on. `smooth` uses the shorter copies and a curve through four samples; without it, a straight
    /// line between two, which adds the overtones that early digital instruments had.
    #[inline]
    pub fn next(&self, p: &mut Play, rate: f32, level: usize, smooth: bool) -> f32 {
        let level = if smooth { level } else { 0 };
        let data = &self.levels[level];
        let n = data.len();
        let at = p.at * [1.0, 0.5, 0.25, 0.125][level];
        let i = at as usize;
        let f = (at - i as f64) as f32;
        let get = |i: usize| -> f32 {
            if i < n { data[i] as f32 } else if self.looped { data[i % n] as f32 } else { 0.0 }
        };
        let (b, c) = (get(i), get(i + 1));
        let y = if smooth {
            let a = if i > 0 { get(i - 1) } else if self.looped { data[n - 1] as f32 } else { 0.0 };
            let d = get(i + 2);
            let (k1, k2, k3) = (0.5 * (c - a), a - 2.5 * b + 2.0 * c - 0.5 * d, 0.5 * (d - a) + 1.5 * (b - c));
            b + f * (k1 + f * (k2 + f * k3))
        } else {
            b + (c - b) * f
        };
        p.at += rate as f64;
        let whole = self.levels[0].len() as f64;
        if self.looped { if p.at >= whole { p.at %= whole } } else { p.at = p.at.min(whole) }
        y * (1.0 / 32768.0)
    }
}

/// Every second sample, after what they can't hold is taken off.
fn half(y: &[f32], looped: bool) -> Vec<f32> {
    const M: isize = 24;
    let taps: Vec<f32> = (-M..=M).map(|k| {
        let window = 0.5 + 0.5 * (std::f32::consts::PI * k as f32 / (M + 1) as f32).cos();
        let x = 0.46 * k as f32 * std::f32::consts::PI;
        window * 0.46 * if k == 0 { 1.0 } else { x.sin() / x }
    }).collect();
    let n = y.len() as isize;
    (0..n / 2).map(|i| (-M..=M).zip(&taps).map(|(k, t)| {
        let j = 2 * i + k;
        if looped { t * y[j.rem_euclid(n) as usize] } else if (0..n).contains(&j) { t * y[j as usize] } else { 0.0 }
    }).sum()).collect()
}
/// No offset, and the highest peak at 0.9.
fn even(mut y: Vec<f32>) -> Vec<f32> {
    let mean = y.iter().sum::<f32>() / y.len() as f32;
    // a sound that ends by itself starts and ends at 0, so its offset is left if it is slight
    if mean.abs() > 0.01 { y.iter_mut().for_each(|x| *x -= mean) }
    let peak = y.iter().fold(1e-9f32, |a, x| a.max(x.abs()));
    y.iter_mut().for_each(|x| *x *= 0.9 / peak);
    y
}

// ---- how they are made ----

/// Sines at `ratio(n)` times the note, `n` from 1 to `count`, each as loud as `level(n, t)`. `bend(t)` moves them all.
fn sines(seconds: f32, count: usize, ratio: impl Fn(f32) -> f32, level: impl Fn(f32, f32) -> f32, bend: impl Fn(f32) -> f32) -> Vec<f32> {
    const TICK: usize = 32;
    let len = (seconds * RATE) as usize / 8 * 8;
    let mut y = vec![0.0f32; len];
    for n in 1..=count {
        let n = n as f32;
        let step = ratio(n) / CYCLE as f32;
        if step > 0.47 { continue }
        let mut phase = 0.0f32;
        for (tick, chunk) in y.chunks_mut(TICK).enumerate() {
            let t = (tick * TICK) as f32 / RATE;
            let (a, b, step) = (level(n, t), level(n, t + TICK as f32 / RATE), step * bend(t));
            for (i, y) in chunk.iter_mut().enumerate() {
                *y += (a + (b - a) * i as f32 / TICK as f32) * turn(phase);
                phase = (phase + step).fract();
            }
        }
    }
    y
}
/// Noise around `hz`, `width` 0 (whistling) to 1 (wide), as loud as `level(t)`.
fn hiss(seconds: f32, hz: f32, width: f32, seed: u32, level: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut noise = Noise::new(seed);
    let g = (std::f32::consts::PI * (hz / RATE).min(0.45)).tan();
    let k = 0.05 + 1.9 * width;
    let (mut a, mut b) = (0.0f32, 0.0f32);
    let norm = (k / g.min(1.0)).sqrt();
    (0..(seconds * RATE) as usize / 8 * 8).map(|i| {
        let x = noise.next();
        let high = (x - (k + g) * a - b) / (1.0 + g * (g + k));
        let band = g * high + a;
        let low = g * band + b;
        (a, b) = (2.0 * band - a, 2.0 * low - b);
        band * norm * level(i as f32 / RATE)
    }).collect()
}
fn add(mut y: Vec<f32>, more: Vec<f32>, gain: f32) -> Vec<f32> {
    let peak = y.iter().fold(1e-9f32, |a, x| a.max(x.abs()));
    let other = more.iter().fold(1e-9f32, |a, x| a.max(x.abs()));
    if more.len() > y.len() { y.resize(more.len(), 0.0) }
    y.iter_mut().zip(more).for_each(|(y, m)| *y += m * gain * peak / other);
    y
}
/// Down to nothing over the last fifth.
fn end(mut y: Vec<f32>) -> Vec<f32> {
    let n = y.len();
    let from = n * 4 / 5;
    for (i, y) in y.iter_mut().enumerate().skip(from) { *y *= 0.5 + 0.5 * (std::f32::consts::PI * (i - from) as f32 / (n - 1 - from) as f32).cos() }
    y
}
fn drive(mut y: Vec<f32>, by: f32) -> Vec<f32> {
    let peak = y.iter().fold(1e-9f32, |a, x| a.max(x.abs()));
    // what is bent more on one side gets an offset, which a slow highpass takes off
    let mut slow = 0.0;
    y.iter_mut().for_each(|x| {
        let bent = (*x * by / peak).tanh();
        slow += (bent - slow) * 0.004;
        *x = bent - slow;
    });
    y
}
fn flat(_: f32) -> f32 { 1.0 }
fn whole(n: f32) -> f32 { n }
fn fall(t: f32, seconds: f32) -> f32 { (-t / seconds).exp() }
/// Up from nothing.
fn rise(t: f32, seconds: f32) -> f32 { 1.0 - (-t / seconds).exp() }

/// Something struck: (times the note, level, seconds to fall to a third), and a knock of noise (Hz, seconds, level).
fn struck(seconds: f32, modes: &[(f32, f32, f32)], knock: (f32, f32, f32), seed: u32) -> Vec<f32> {
    let of = |n: f32| modes[n as usize - 1];
    let y = sines(seconds, modes.len(), |n| of(n).0, |n, t| of(n).1 * fall(t, of(n).2), flat);
    end(add(y, hiss(seconds, knock.0, 0.7, seed, |t| fall(t, knock.1)), knock.2))
}
/// A string plucked at `place` of its length. `bright`: how slowly the level falls with the harmonics; `stiff` spreads them.
fn string(seconds: f32, place: f32, bright: f32, stiff: f32, ring: f32, dull: f32) -> Vec<f32> {
    end(sines(
        seconds, 56, |n| n * (1.0 + stiff * n * n).sqrt(),
        |n, t| turn(0.5 * n * place) / n.powf(1.0 / bright) * fall(t, ring / (1.0 + dull * n)), flat,
    ))
}
/// A wind instrument that begins to speak: the higher harmonics come later, and `air` is how much noise goes with it.
fn blown(seconds: f32, slope: f32, odd: f32, come: f32, air: (f32, f32), seed: u32) -> Vec<f32> {
    let y = sines(
        seconds, 24, whole,
        |n, t| if n as u32 % 2 == 0 { odd } else { 1.0 } * n.powf(-slope) * rise(t, come * (1.0 + 0.25 * n)) * fall(t, seconds * 0.6),
        |t| 1.0 - 0.03 * fall(t, 0.02),
    );
    end(add(y, hiss(seconds, air.0, 0.35, seed, |t| rise(t, 0.004) * fall(t, seconds * 0.35)), air.1))
}
/// Brass: a push of the lips opens the harmonics, then they fall back.
fn lips(seconds: f32, open: f32, come: f32, scoop: f32) -> Vec<f32> {
    end(sines(
        seconds, 32, whole,
        |n, t| { let push = rise(t, come) * (0.55 + 0.45 * fall(t, 0.09)); push.powf(1.0 + 0.34 * n / open) * n.powf(-0.55) },
        |t| 1.0 - scoop * fall(t, 0.025),
    ))
}
/// A bow that catches a string.
fn bowed(seconds: f32, slope: f32, grip: f32, scratch: f32, players: usize, seed: u32) -> Vec<f32> {
    let mut noise = Noise::new(seed);
    let mut y = Vec::new();
    for _ in 0..players {
        let off = if players > 1 { 1.0 + 0.006 * noise.next() } else { 1.0 };
        let late = if players > 1 { 0.03 * (0.5 + 0.5 * noise.next()) } else { 0.0 };
        let one = sines(seconds, 40, |n| n * off, |n, t| {
            let t = (t - late).max(0.0);
            n.powf(-slope) * body(n * HZ) * rise(t, grip * (1.0 + 0.05 * n)) * (0.6 + 0.4 * fall(t, 0.08))
        }, |t| 1.0 - 0.02 * fall(t, 0.03));
        y = if y.is_empty() { one } else { add(y, one, 0.8) };
    }
    end(add(y, hiss(seconds, 3400.0, 0.8, seed + 1, |t| rise(t, 0.003) * fall(t, 0.05)), scratch))
}
/// A wooden box's few broad resonances.
fn body(hz: f32) -> f32 {
    0.5 + bump(hz, 480.0, 160.0) + 0.8 * bump(hz, 1150.0, 300.0) + 0.9 * bump(hz, 2700.0, 900.0)
}
fn bump(hz: f32, at: f32, width: f32) -> f32 {
    1.0 / (1.0 + ((hz - at) / width).powi(2))
}

/// The sounds that end by themselves.
fn single(i: usize) -> Vec<f32> {
    match i {
        // bars: the first overtone of a tuned one is two octaves up
        0 => struck(0.6, &[(1.0, 1.0, 0.16), (3.98, 0.45, 0.045), (9.9, 0.22, 0.016), (17.2, 0.08, 0.008)], (900.0, 0.004, 0.35), 1),
        1 => struck(0.9, &[(1.0, 1.0, 0.7), (4.0, 0.38, 0.25), (10.1, 0.24, 0.07), (18.4, 0.1, 0.03)], (3500.0, 0.003, 0.15), 2),
        2 => struck(0.4, &[(1.0, 0.8, 0.09), (3.0, 0.7, 0.06), (6.1, 0.4, 0.03), (10.4, 0.3, 0.018), (16.0, 0.15, 0.01)], (3000.0, 0.003, 0.4), 3),
        3 => struck(0.35, &[(2.0, 0.8, 0.07), (6.0, 0.6, 0.045), (12.3, 0.4, 0.02), (20.0, 0.25, 0.01)], (5000.0, 0.003, 0.5), 4),
        4 => struck(0.4, &[(1.0, 1.0, 0.08), (1.62, 0.55, 0.06), (2.71, 0.4, 0.035), (4.9, 0.2, 0.015)], (650.0, 0.012, 0.6), 5),
        5 => struck(0.3, &[(1.0, 0.8, 0.06), (2.3, 0.5, 0.035), (5.4, 0.45, 0.018), (8.9, 0.35, 0.012), (14.1, 0.2, 0.007)], (1800.0, 0.007, 0.8), 6),
        6 => {
            let y = sines(0.5, 5, |n| [1.0, 1.59, 2.14, 2.65, 3.5][n as usize - 1], |n, t| fall(t, 0.13 / n) / n, |t| 1.0 + 0.45 * fall(t, 0.025));
            end(add(y, hiss(0.5, 1500.0, 0.9, 7, |t| fall(t, 0.012)), 0.6))
        }
        7 => struck(0.7, &[(1.0, 1.0, 0.25), (5.4, 0.5, 0.05), (14.7, 0.25, 0.015), (2.0, 0.12, 0.12)], (2500.0, 0.004, 0.3), 8),
        8 => string(0.5, 0.13, 1.1, 1e-4, 0.35, 0.22),
        9 => struck(0.35, &[(3.1, 0.5, 0.06), (7.3, 0.6, 0.05), (11.9, 0.6, 0.04), (17.7, 0.5, 0.03), (26.3, 0.4, 0.02), (35.0, 0.3, 0.012)], (7000.0, 0.012, 0.5), 9),
        10 => struck(0.5, &[(2.0, 1.0, 0.14), (5.13, 0.8, 0.11), (8.4, 0.5, 0.06), (11.7, 0.35, 0.04), (17.1, 0.25, 0.02)], (4000.0, 0.003, 0.35), 10),
        11 => struck(1.0, &[(5.0, 0.35, 0.8), (12.6, 0.8, 0.6), (17.9, 0.7, 0.55), (23.4, 0.7, 0.4), (31.2, 0.6, 0.3), (41.7, 0.5, 0.2), (52.0, 0.3, 0.12)], (9000.0, 0.003, 0.3), 11),
        // a bell's partials: hum, prime, tierce, quint, nominal and up
        12 => struck(1.1, &[
            (1.0, 0.5, 1.0), (2.0, 0.7, 0.7), (2.4, 0.6, 0.55), (3.0, 0.3, 0.45), (4.0, 0.8, 0.5), (5.43, 0.5, 0.3), (6.8, 0.45, 0.22), (8.2, 0.4, 0.18),
            (10.9, 0.35, 0.12), (13.3, 0.25, 0.08), (4.02, 0.4, 0.45), (1.005, 0.3, 0.9),
        ], (5000.0, 0.004, 0.2), 12),
        13 => { let y = hiss(0.4, 3200.0, 0.25, 13, |t| rise(t, 0.02) * fall(t, 0.16) * (0.55 + 0.45 * turn(47.0 * t))); end(add(y, hiss(0.4, 7000.0, 0.4, 14, |t| rise(t, 0.05) * fall(t, 0.12)), 0.7)) }
        14 => struck(0.12, &[(6.3, 0.5, 0.008), (11.0, 0.5, 0.006), (19.0, 0.5, 0.005)], (4200.0, 0.008, 1.2), 15),
        15 => piano(0.8, 30, 1.25, 4e-4, 0.5, 700.0, 16),
        16 => piano(0.7, 24, 1.05, 5e-4, 0.4, 1200.0, 17),
        17 => piano(0.5, 14, 1.0, 9e-4, 0.25, 2200.0, 18),
        18 => add(string(0.6, 0.09, 2.2, 5e-5, 0.5, 0.06), hiss(0.6, 5200.0, 0.5, 19, |t| fall(t, 0.005)), 0.5),
        19 => string(0.8, 0.4, 0.62, 2e-5, 0.6, 0.12),
        20 => struck(0.25, &[(1.0, 0.25, 0.05), (2.0, 0.6, 0.06), (3.0, 0.8, 0.06), (4.0, 0.2, 0.03), (6.0, 0.35, 0.02), (8.0, 0.3, 0.01)], (2600.0, 0.002, 0.7), 20),
        21 => add(string(0.7, 0.18, 1.7, 8e-5, 0.6, 0.09), hiss(0.7, 4500.0, 0.6, 21, |t| fall(t, 0.004)), 0.35),
        22 => add(string(0.6, 0.28, 0.75, 2e-5, 0.4, 0.2), hiss(0.6, 1400.0, 0.6, 22, |t| fall(t, 0.006)), 0.25),
        23 => string(0.6, 0.12, 1.2, 6e-5, 0.6, 0.12),
        24 => string(0.5, 0.06, 2.0, 1e-4, 0.35, 0.12),
        25 => end(drive(string(0.6, 0.15, 1.3, 6e-5, 1.2, 0.03), 7.0)),
        26 => add(string(0.6, 0.08, 1.5, 1.2e-4, 0.45, 0.14), hiss(0.6, 2800.0, 0.6, 23, |t| fall(t, 0.005)), 0.5),
        // a string that hits the frets
        27 => end(add(drive(string(0.5, 0.05, 3.0, 2e-4, 0.4, 0.1), 2.2), hiss(0.5, 3600.0, 0.5, 24, |t| fall(t, 0.009)), 0.7)),
        28 => { let y = sines(0.3, 2, whole, |n, t| fall(t, 0.06) / n, |t| 1.0 + 0.5 * fall(t, 0.02)); end(add(y, hiss(0.3, 700.0, 0.9, 25, |t| fall(t, 0.02)), 0.7)) }
        29 => add(string(0.7, 0.21, 0.95, 5e-5, 0.3, 0.24), hiss(0.7, 500.0, 0.8, 26, |t| fall(t, 0.012)), 0.4),
        30 => blown(0.5, 0.9, 0.12, 0.012, (2200.0, 0.12), 27),
        31 => end(hiss(0.8, 2300.0, 0.45, 28, |t| rise(t, 0.05) * fall(t, 0.3))),
        32 => end(add(hiss(0.9, 5200.0, 0.8, 29, |t| rise(t, 0.012) * fall(t, 0.35)), hiss(0.9, 9000.0, 0.6, 30, |t| rise(t, 0.004) * fall(t, 0.1)), 0.7)),
        33 => blown(0.6, 2.0, 0.9, 0.022, (900.0, 0.5), 31),
        34 => blown(0.5, 2.3, 0.7, 0.014, (2600.0, 0.4), 32),
        35 => { let y = hiss(0.45, 3000.0, 0.3, 33, |t| { let x = (t * (26.0 + 30.0 * t)).fract(); fall(x, 0.16) * rise(t, 0.03) }); end(y) }
        36 => { let y = blown(0.7, 1.7, 0.8, 0.018, (1500.0, 0.7), 34); add(y, hiss(0.7, 500.0, 0.05, 35, |t| fall(t, 0.03)), 0.5) }
        // breath first, then the pipe jumps up a twelfth and back
        37 => { let y = sines(0.6, 6, |n| 3.0 * n, |n, t| n.powf(-2.0) * rise(t, 0.02) * fall(t, 0.14), flat); end(add(y, hiss(0.6, 3000.0, 0.3, 36, |t| rise(t, 0.006) * fall(t, 0.16)), 0.8)) }
        38 => lips(0.4, 1.0, 0.018, 0.10),
        39 => lips(0.45, 0.55, 0.035, 0.05),
        40 => lips(0.5, 1.6, 0.014, 0.02),
        41 => { let y = lips(0.6, 0.8, 0.026, 0.03); let late: Vec<f32> = std::iter::repeat_n(0.0, 400).chain(lips(0.5875, 0.7, 0.03, 0.05)).collect(); end(add(y, late, 0.8)) }
        42 => bowed(0.7, 1.0, 0.035, 0.45, 1, 40),
        43 => bowed(0.6, 0.85, 0.025, 0.35, 1, 42),
        44 => bowed(0.4, 0.6, 0.012, 0.9, 1, 44),
        45 => bowed(0.7, 0.75, 0.03, 0.3, 4, 46),
        _ => {
            let mut y = string(0.45, 0.33, 0.95, 4e-5, 0.13, 0.16);
            for (off, late) in [(1.004f32, 130usize), (0.9965, 260)] {
                let one = end(sines(0.44, 30, |n| n * off, |n, t| turn(0.165 * n) / n.powf(1.05) * fall(t, 0.13 / (1.0 + 0.16 * n)), flat));
                y = add(y, std::iter::repeat_n(0.0, late).chain(one).collect(), 0.7);
            }
            y.truncate((0.45 * RATE) as usize / 8 * 8);
            end(add(y, hiss(0.45, 1800.0, 0.7, 50, |t| fall(t, 0.006)), 0.3))
        }
    }
}
/// Two strings to a key, a little apart, and a felt hammer.
fn piano(seconds: f32, count: usize, slope: f32, stiff: f32, ring: f32, thud_hz: f32, seed: u32) -> Vec<f32> {
    let one = |off: f32| sines(
        seconds, count, |n| off * n * (1.0 + stiff * n * n).sqrt(),
        // the hammer rests on a point where the eighth harmonic doesn't move
        |n, t| (0.15 + turn(n / 16.0).abs()) * n.powf(-slope) * (0.6 * fall(t, ring / (1.0 + 0.2 * n)) + 0.4 * fall(t, 3.0 * ring / (1.0 + 0.1 * n))) * rise(t, 0.0008),
        flat,
    );
    end(add(add(one(1.0), one(1.0012), 0.8), hiss(seconds, thud_hz, 0.9, seed, |t| fall(t, 0.01)), 0.3))
}

/// One cycle from its harmonics: `level(n)`, and phases that keep the peaks low.
fn cycle(level: impl Fn(f32) -> f32) -> Vec<f32> {
    (0..CYCLE).map(|i| (1..=54).map(|n| level(n as f32) * turn(((n * i) % CYCLE) as f32 / CYCLE as f32 + 0.37 * (n * n % 11) as f32 / 11.0)).sum()).collect()
}
/// Many voices on one note: each harmonic is a cluster of close sines, wider the higher it is. `cycles` long.
fn crowd(cycles: usize, spread: f32, seed: u32, level: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut noise = Noise::new(seed);
    let len = cycles * CYCLE;
    let mut y = vec![0.0; len];
    for n in 1..=44 {
        let loud = level(n as f32);
        if loud < 1e-3 { continue }
        let around = ((n as f32 * spread * cycles as f32).round() as isize).clamp(1, 7);
        for k in -around..=around {
            let bin = (n * cycles) as isize + k;
            let g = loud * (-2.0 * (k as f32 / around as f32).powi(2)).exp() / (around as f32).sqrt();
            let start = noise.next();
            for (i, y) in y.iter_mut().enumerate() { *y += g * turn((bin as usize * i % len) as f32 / len as f32 + start) }
        }
    }
    y
}
fn voice(n: f32, formants: &[(f32, f32, f32)]) -> f32 {
    let hz = n * HZ;
    n.powf(-0.9) * (0.02 + formants.iter().map(|(at, width, loud)| loud * bump(hz, *at, *width)).sum::<f32>())
}
/// A loop from where it crosses 0 on its way up, so that it starts without a click.
fn from_zero(mut y: Vec<f32>) -> Vec<f32> {
    let mean = y.iter().sum::<f32>() / y.len() as f32;
    let at = (1..y.len()).filter(|i| y[i - 1] < mean && y[*i] >= mean).min_by(|a, b| (y[*a] - mean).total_cmp(&(y[*b] - mean)));
    y.rotate_left(at.unwrap_or(0));
    y
}
fn looped(i: usize) -> Vec<f32> {
    let some = |of: &'static [(u32, f32)]| move |n: f32| of.iter().find(|(h, _)| *h == n as u32).map_or(0.0, |(_, l)| *l);
    match i {
        0 => cycle(some(&[(1, 0.8), (2, 1.0), (3, 0.8), (4, 0.7), (6, 0.35), (8, 0.4), (10, 0.15), (12, 0.12), (16, 0.2)])),
        1 => cycle(some(&[(2, 0.6), (4, 1.0), (8, 0.8), (12, 0.4), (16, 0.5), (24, 0.25), (32, 0.2)])),
        2 => cycle(some(&[(1, 1.0), (2, 0.7), (3, 0.5), (4, 0.15), (6, 0.08)])),
        3 => cycle(some(&[(1, 1.0), (2, 0.1), (3, 0.12), (4, 0.03), (14, 0.12)])),
        4 => cycle(some(&[(1, 1.0), (2, 0.55), (3, 0.35), (4, 0.2), (5, 0.12), (6, 0.08), (7, 0.05), (9, 0.03)])),
        5 => cycle(|n| turn(n * 0.09).abs() * n.powf(-0.55) * fall(n, 14.0)),
        6 => cycle(|n| turn(n * 0.055).abs() * n.powf(-0.3) * fall(n, 24.0)),
        7 => cycle(|n| n.powf(-1.2) * fall(n, 9.0) * (0.3 + turn(n * 0.12).abs())),
        8 => cycle(some(&[(1, 1.0), (2, 0.6), (3, 0.4), (4, 0.12), (5, 0.12), (6, 0.05), (8, 0.03)])),
        9 => cycle(|n| n.powf(-0.7) * fall(n, 7.0) * (0.3 + turn(n * 0.07).abs())),
        10 => cycle(|n| n.powf(-0.5) * fall(n, 12.0) * turn(n * 0.04 + 0.02).abs()),
        11 => cycle(|n| n.powf(-0.8) * fall(n, 10.0) * (0.2 + turn(n * 0.1).abs())),
        12 => crowd(32, 0.0, 60, |n| n.powf(-0.9) * body(n * HZ * 0.6)),
        13 => crowd(32, 0.0, 61, |n| n.powf(-0.75) * body(n * HZ)),
        14 => cycle(|n| if n as u32 % 2 == 1 { 1.0 } else { 0.18 } * n.powf(-0.8) * fall(n, 14.0)),
        15 => cycle(|n| n.powf(-0.5) * (0.15 + bump(n * HZ, 800.0, 350.0) + 0.6 * bump(n * HZ, 2300.0, 600.0))),
        16 => cycle(|n| n.powf(-0.7) * (0.15 + bump(n * HZ, 550.0, 300.0) + 0.5 * bump(n * HZ, 1500.0, 400.0))),
        17 => crowd(128, 0.0055, 62, |n| voice(n, &[(780.0, 130.0, 1.0), (1180.0, 140.0, 0.7), (2750.0, 220.0, 0.35), (3500.0, 300.0, 0.2)])),
        18 => crowd(128, 0.0055, 63, |n| voice(n, &[(340.0, 110.0, 1.0), (760.0, 120.0, 0.35), (2600.0, 250.0, 0.06)])),
        19 => crowd(128, 0.004, 64, |n| voice(n, &[(520.0, 120.0, 1.0), (900.0, 130.0, 0.6), (2450.0, 200.0, 0.25)])),
        // seven spectra that no instrument has
        20 => cycle(|n| { let b = n.log2(); if (b - b.round()).abs() < 1e-3 { n.powf(-0.25) } else { 0.0 } }),
        21 => cycle(|n| if [1, 5, 9, 13, 17, 21, 25, 29].contains(&(n as u32)) { n.powf(-0.3) } else { 0.0 }),
        22 => cycle(|n| (0.03 + bump(n, 7.0, 1.0) + 0.8 * bump(n, 15.0, 1.4)) * n.powf(-0.1)),
        23 => cycle(|n| if n < 2.0 { 1.0 } else if n > 11.0 { 0.55 * fall(n - 11.0, 14.0) } else { 0.0 }),
        24 => cycle(some(&[(2, 0.7), (3, 1.0), (7, 0.7), (11, 0.7), (13, 0.6), (19, 0.5), (23, 0.4), (31, 0.3), (37, 0.2)])),
        25 => crowd(64, 0.012, 65, |n| if n as u32 % 3 == 1 { n.powf(-0.35) } else { 0.0 }),
        26 => cycle(|n| (0.5 + 0.5 * turn(n / 6.0)) * fall(n, 30.0)),
        27 => crowd(128, 0.004, 66, |n| voice(n, &[(430.0, 100.0, 1.0), (1900.0, 160.0, 0.45), (2600.0, 200.0, 0.3)])),
        _ => {
            // the end runs into the start, so that the seam can't be heard
            let (len, seam) = (16384, 1024);
            let y = hiss((len + seam) as f32 / RATE + 0.001, 5000.0, 1.0, 67, flat);
            (0..len).map(|i| if i < seam { let x = 0.25 * i as f32 / seam as f32; y[i] * turn(x) + y[len + i] * turn(x + 0.25) } else { y[i] }).collect()
        }
    }
}

/// Samples in a step, and what each step plays: a place in `NAMES` from 1 (0 is a rest) and how many semitones up.
struct Steps(usize, &'static [(u8, i8)]);
const PATTERNS: [Steps; 24] = [
    Steps(2800, &[(7, 0), (0, 0), (15, 5), (10, 0), (6, 0), (0, 0), (15, 0), (36, 7)]),
    Steps(2400, &[(1, 0), (1, 7), (8, 12), (1, 3), (5, 0), (8, 7), (1, 10), (8, 0)]),
    Steps(3200, &[(32, 0), (13, 12), (33, 0), (12, 0), (32, 5), (13, 7)]),
    Steps(2000, &[(28, 0), (0, 0), (28, 12), (15, 0), (28, 0), (28, 10), (0, 0), (28, 7)]),
    Steps(4000, &[(11, 0), (7, -5), (11, 5), (7, 0)]),
    Steps(1600, &[(14, 0), (15, 0), (14, 5), (10, 0), (15, 7), (14, -5), (10, 5), (15, 0)]),
    Steps(2600, &[(39, 0), (29, 0), (40, 0), (6, 0), (39, 7), (29, 0)]),
    Steps(3000, &[(2, 0), (2, 4), (2, 7), (2, 12), (2, 7), (2, 4)]),
    Steps(1400, &[(29, 0), (15, 0), (7, 0), (15, 5), (6, 0), (15, 0), (7, 5), (15, 7)]),
    Steps(3600, &[(33, 0), (10, 0), (32, 7), (36, 0)]),
    Steps(2200, &[(47, 0), (47, 0), (47, 7), (0, 0), (47, 5), (47, 12), (0, 0), (47, 7)]),
    Steps(5000, &[(13, 0), (13, 7), (12, -7), (13, 5)]),
    Steps(1800, &[(21, 0), (21, 12), (5, 0), (21, 7), (21, 0), (5, 5), (21, 12), (5, 7)]),
    Steps(2700, &[(27, 0), (15, 0), (27, 0), (29, 7), (27, 10), (15, 0), (27, 7), (29, 12)]),
    Steps(2000, &[(45, 0), (14, 0), (45, 7), (14, 7), (45, 0), (10, 0)]),
    Steps(3400, &[(37, 0), (38, 0), (37, 5), (32, 0), (37, 3), (38, 7)]),
    Steps(1200, &[(3, 0), (3, 12), (4, 0), (3, 7), (4, 5), (3, 0), (4, 12), (3, 5), (4, 0), (3, 12)]),
    Steps(4400, &[(7, -7), (33, 0), (6, -5), (10, 7)]),
    Steps(2500, &[(30, 0), (15, 7), (30, 7), (7, 5), (30, 5), (15, 0), (30, 3), (7, 0)]),
    Steps(1000, &[(15, 0), (15, 3), (15, 7), (15, 12), (10, 0), (10, 5), (10, 7), (10, 12)]),
    Steps(3000, &[(26, 0), (6, 0), (26, 0), (29, 0), (26, 7), (6, 0), (26, 5), (29, 5)]),
    Steps(2300, &[(8, 0), (8, 5), (0, 0), (8, 12), (8, 7), (0, 0), (8, 3), (8, 10)]),
    Steps(3800, &[(41, 0), (7, 0), (0, 0), (6, 0), (41, 5), (7, 7)]),
    Steps(1500, &[(36, 0), (5, 0), (11, 0), (5, 7), (14, 0), (5, 5), (11, 7), (1, 12)]),
];
fn pattern(Steps(step, plays): &Steps, sounds: &[Vec<f32>]) -> Vec<f32> {
    let len = step * plays.len();
    let mut y = vec![0.0f32; len / 8 * 8];
    for (i, &(sound, up)) in plays.iter().enumerate().filter(|(_, p)| p.0 > 0) {
        let from = &sounds[sound as usize - 1];
        let rate = (up as f32 / 12.0).exp2();
        // each ends as the next begins
        for (k, y) in y[i * step..].iter_mut().take(*step).enumerate() {
            let at = k as f32 * rate;
            let j = at as usize;
            if j + 1 >= from.len() { break }
            let left = (step - k) as f32 / 240.0;
            *y += (from[j] + (from[j + 1] - from[j]) * at.fract()) * left.min(1.0);
        }
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_are_there_at_a_good_level_and_small() {
        let all = all();
        let mut bytes = 0;
        for (name, s) in NAMES.iter().zip(all) {
            let y = &s.levels[0];
            assert!(y.len() % 8 == 0 && !y.is_empty(), "{name}: {}", y.len());
            assert!(y.iter().map(|x| x.unsigned_abs()).max().unwrap() > 28000, "{name}");
            let mean = y.iter().map(|x| *x as f32).sum::<f32>() / y.len() as f32 / 32768.0;
            assert!(mean.abs() < 0.012, "{name} has an offset of {mean}");
            bytes += s.levels.iter().map(|l| l.len() * 2).sum::<usize>();
            if !s.looped { assert!(y[y.len() - 1].abs() < 40 && y[0].abs() < 9000, "{name}: {} {}", y[0], y[y.len() - 1]) }
        }
        assert!(bytes < 6_000_000, "{bytes}");
        assert!(NAMES.iter().all(|n| n.len() <= 12));
        assert_eq!(NAMES.iter().collect::<std::collections::HashSet<_>>().len(), 100);
    }

    #[test]
    fn no_two_are_alike() {
        let all = all();
        for i in 0..100 {
            for j in 0..i {
                let (a, b) = (&all[i].levels[0], &all[j].levels[0]);
                let n = a.len().min(b.len());
                let (mut ab, mut aa, mut bb) = (0.0f64, 1.0f64, 1.0f64);
                for k in 0..n { let (x, y) = (a[k] as f64, b[k] as f64); ab += x * y; aa += x * x; bb += y * y }
                assert!(ab / (aa * bb).sqrt() < 0.97, "{} and {}", NAMES[i], NAMES[j]);
            }
        }
    }

    #[test]
    fn loops_have_no_seam() {
        for (name, s) in NAMES.iter().zip(all()).take(FIRST_PATTERN).skip(FIRST_LOOP) {
            let y = &s.levels[0];
            let steps: Vec<f32> = (0..y.len()).map(|i| (y[(i + 1) % y.len()] as f32 - y[i] as f32).abs()).collect();
            let most = steps[..y.len() - 1].iter().fold(0.0f32, |a, x| a.max(*x));
            assert!(steps[y.len() - 1] <= most * 1.25, "{name}: {} against {most}", steps[y.len() - 1]);
        }
    }

    #[test]
    fn a_loop_goes_round_and_a_single_ends() {
        let all = all();
        let mut p = Play::default();
        let organ = &all[47];
        let y: Vec<f32> = (0..1280).map(|_| organ.next(&mut p, 1.0, 0, false)).collect();
        assert!(y[..128].iter().zip(&y[1152..]).all(|(a, b)| a == b) && !organ.over(&p));
        let mut p = Play::default();
        for _ in 0..4000 { all[14].next(&mut p, 1.0, 0, true); }
        assert!(all[14].over(&p));
        assert_eq!(all[14].next(&mut p, 1.0, 0, true), 0.0);
    }

    #[test]
    fn the_shorter_copies_sound_like_the_first() {
        // the organ loop's own note, read at 1, 2, 4 and 8 times the speed from the copy that goes with it
        let organ = &all()[47];
        let mut heard = Vec::new();
        for (rate, level) in [(1.0, 0), (2.0, 1), (4.0, 2), (8.0, 3)] {
            assert_eq!(Sound::level_for(rate), level);
            let mut p = Play::default();
            let n = 128 * 8 / rate as usize;
            let (mut a, mut b) = (0.0f32, 0.0f32);
            for i in 0..n {
                let y = organ.next(&mut p, rate, level, true);
                a += y * turn((i as f32 * rate / 128.0).fract());
                b += y * turn((i as f32 * rate / 128.0 + 0.25).fract());
            }
            let first = (a * a + b * b).sqrt() / n as f32;
            heard.push(first);
        }
        assert!(heard[0] > 0.04 && heard.iter().all(|x| (x / heard[0] - 1.0).abs() < 0.03), "{heard:?}");
    }

    /// `HYBRID_SOUNDS=<folder> cargo test -p synth-dsp write_them -- --ignored` writes them all as WAV files, to listen to.
    #[test]
    #[ignore]
    fn write_them() {
        let Ok(to) = std::env::var("HYBRID_SOUNDS") else { return };
        for (i, (name, s)) in NAMES.iter().zip(all()).enumerate() {
            let y: Vec<u8> = s.levels[0].iter().cycle().take(if s.looped { 32000 } else { s.levels[0].len() }).flat_map(|x| x.to_le_bytes()).collect();
            let mut out = b"RIFF".to_vec();
            out.extend((36 + y.len() as u32).to_le_bytes());
            out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
            out.extend(32000u32.to_le_bytes());
            out.extend(64000u32.to_le_bytes());
            out.extend(b"\x02\0\x10\0data");
            out.extend((y.len() as u32).to_le_bytes());
            out.extend(y);
            std::fs::write(format!("{to}/{:03} {name}.wav", i + 1), out).unwrap();
        }
    }
}
