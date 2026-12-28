//! Our own wavetables, by calculation. Nothing here comes from the original's memory chips. Every table ends on the same four plain
//! waves, as the original's do.

use super::{HALF, POSITIONS};
use std::f32::consts::{PI, TAU};

pub const TABLES: usize = 31;
/// The first sample is the first of the cycle; the second half of it follows from the first.
type Half = [f32; HALF];

/// Computes a wave at a place 0..1 in the sweep.
type Make = fn(f32) -> Half;
/// A sweep: its name, how many positions there are to a stored wave, and the waves.
struct Table(&'static str, usize, Make);

/// Where the four plain waves begin.
const PLAIN: usize = POSITIONS - 4;

const LIST: [Table; TABLES - 1] = [
    // a filter opens
    Table("Saw Opens", 4, |t| sines(|k| closing(k, sweep(t, 1.0, 50.0), 0.0) / k)),
    Table("Saw Rings", 3, |t| sines(|k| closing(k, sweep(t, 1.5, 36.0), 3.5) / k)),
    Table("Square Opens", 4, |t| sines(|k| odd(k) * closing(k, sweep(t, 1.0, 50.0), 0.0) / k)),
    Table("Square Rings", 3, |t| sines(|k| odd(k) * closing(k, sweep(t, 1.5, 36.0), 4.0) / k)),
    // the shape changes
    Table("Sync Saw", 2, |t| half(|x| { let y = 0.5 * x * sweep(t, 1.0, 7.0); 1.0 - 2.0 * y.fract() })),
    Table("Sync Sine", 2, |t| half(|x| (PI * (x * sweep(t, 1.0, 8.0)).fract()).sin() * (1.0 - 0.4 * x))),
    Table("Narrowing", 2, |t| half(|x| if x < 1.0 - 0.97 * t { 1.0 } else { 0.0 })),
    Table("Folding", 3, |t| half(|x| (sweep(t, 0.5, 11.0) * (PI * x).sin()).sin())),
    Table("Leaning Sine", 3, |t| half(|x| { let bend = 0.5 * (1.0 - t) + 0.008; (PI * if x < bend { 0.5 * x / bend } else { 0.5 + 0.5 * (x - bend) / (1.0 - bend) }).sin() })),
    // harmonics come and go
    Table("One by One", 1, |t| sines(|k| if k <= 1.0 + (t * 23.0).floor() { k.powf(-0.7) } else { 0.0 })),
    Table("Single File", 4, |t| sines(|k| if k == 1.0 + (t * 14.8).floor() { 1.0 } else if k == 1.0 { 0.25 } else { 0.0 })),
    Table("Drawbars", 5, |t| {
        const PULLED: [[u8; 9]; 13] = [
            [8, 0, 0, 0, 0, 0, 0, 0, 0], [8, 0, 6, 0, 0, 0, 0, 0, 0], [8, 8, 8, 0, 0, 0, 0, 0, 0], [8, 8, 8, 4, 0, 0, 0, 0, 0], [6, 8, 8, 6, 0, 0, 0, 0, 0],
            [0, 0, 8, 8, 4, 2, 0, 0, 0], [8, 0, 8, 0, 0, 0, 8, 0, 0], [4, 0, 8, 0, 8, 0, 8, 0, 6], [8, 6, 4, 2, 2, 2, 4, 6, 8], [8, 8, 8, 0, 0, 0, 0, 0, 8],
            [6, 8, 8, 8, 6, 5, 4, 3, 2], [0, 8, 8, 8, 8, 8, 8, 8, 8], [8, 8, 8, 8, 8, 8, 8, 8, 8],
        ];
        const HARMONIC: [f32; 9] = [1.0, 3.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 16.0];
        let set = PULLED[(12.0 * t).round() as usize];
        sines(|k| HARMONIC.iter().zip(set).filter(|(h, _)| **h == k).map(|(_, d)| if d == 0 { 0.0 } else { 0.71f32.powi(8 - d as i32) }).sum())
    }),
    Table("Comb", 2, |t| sines(|k| (PI * k * (0.02 + 0.48 * t)).cos().abs() / k)),
    Table("Plucked", 4, |t| sines(|k| (PI * k * (0.5 - 0.44 * t)).sin() / k.powf(1.6 - 0.9 * t))),
    Table("Hollow", 4, |t| sines(|k| if odd(k) > 0.0 { 1.0 / k } else { (t * t) / k } * closing(k, 10.0 + 30.0 * t, 0.0))),
    Table("Fifths", 5, |t| sines(|k| [(2.0, 1.0), (3.0, 0.9), (4.0, 0.7), (6.0, 0.6), (8.0, 0.45), (9.0, 0.4), (12.0, 0.4), (16.0, 0.3), (18.0, 0.3), (24.0, 0.25)]
        .iter().enumerate().filter(|(_, h)| h.0 == k).map(|(i, h)| h.1 * (10.0 * t + 1.5 - i as f32).clamp(0.0, 1.0)).sum())),
    // voices: hills that stay where they are while the note does
    Table("Vowels", 3, |t| {
        // their hills in Hz over a note of 130 Hz: oo oh ah eh ee
        const HILLS: [[f32; 3]; 5] = [[300.0, 870.0, 2240.0], [570.0, 840.0, 2410.0], [730.0, 1090.0, 2440.0], [530.0, 1840.0, 2480.0], [270.0, 2290.0, 3010.0]];
        let (i, share) = (((4.0 * t) as usize).min(3), 4.0 * t - ((4.0 * t) as usize).min(3) as f32);
        let hill: [f32; 3] = std::array::from_fn(|n| HILLS[i][n] * (HILLS[i + 1][n] / HILLS[i][n]).powf(share));
        sines(|k| (0..3).map(|n| [1.0, 0.6, 0.3][n] * bell(k * 130.0, hill[n], 90.0 + 60.0 * n as f32)).sum::<f32>() + 0.02 / k)
    }),
    Table("Choir", 6, |t| sines(|k| (bell(k, 2.0 + 3.0 * t, 1.6) + 0.5 * bell(k, 6.5 + 2.0 * t, 1.5) + (0.12 + 0.25 * t) * bell(k, 19.0, 3.5)) * phase(k))),
    Table("Whistler", 2, |t| sines(|k| bell(k, sweep(t, 1.0, 34.0), 1.3) + 0.35 / k.powi(2))),
    Table("Two Ways", 2, |t| sines(|k| bell(k, 2.0 + 26.0 * t, 1.5) + 0.7 * bell(k, 28.0 - 26.0 * t, 1.5) + 0.3 * bell(k, 1.0, 0.5))),
    // one sine bends another
    Table("Bent 1:1", 3, |t| half(|x| (PI * x + 7.0 * t * (PI * x).sin()).sin())),
    Table("Bent 1:2", 3, |t| half(|x| (PI * x + 5.0 * t * (TAU * x).sin()).sin())),
    Table("Bent 1:7", 3, |t| half(|x| (PI * x + 2.6 * t * t * (7.0 * PI * x).sin()).sin())),
    // bells and glass: few harmonics, far apart
    Table("Bells", 3, |t| sines(|k| if k % 3.0 == 1.0 { (-(k - 1.0) * (0.5 - 0.45 * t)).exp() * phase(k) } else { 0.0 })),
    Table("Glass", 4, |t| sines(|k| [(1.0, 1.0), (5.0, 0.7), (11.0, 0.6), (19.0, 0.5), (31.0, 0.45), (47.0, 0.4)]
        .iter().enumerate().filter(|(_, h)| h.0 == k).map(|(i, h)| h.1 * (6.0 * t + 0.6 - i as f32).clamp(0.0, 1.0)).sum())),
    // no two neighbours alike
    Table("Shards", 1, |t| {
        let n = (59.0 * t).round() as u32;
        let first = 1.0 + (hash(n) * 6.0).floor();
        sines(|k| if k == first || hash(n * 97 + k as u32) > 0.8 { 0.3 + hash(n * 31 + 7 * k as u32) } else { 0.0 } * k.powf(-0.4))
    }),
    Table("Staircase", 2, |t| { let n = sweep(t, 32.0, 1.0).round(); half(|x| ((1.0 - x) * n).ceil() / n) }),
    // a sweep through it plays a rhythm: loud and bright, dull, or nothing
    Table("Clockwork", 1, |t| {
        const STEPS: [u8; 15] = [3, 0, 1, 0, 2, 0, 1, 1, 3, 0, 2, 0, 1, 0, 2];
        let kind = STEPS[((59.0 * t).round() / 4.0) as usize];
        let top = [0.0, 3.0, 9.0, 30.0][kind as usize];
        if top == 0.0 { [0.0; HALF] } else { sines(|k| closing(k, top, 1.5) / k).map(|x| x * [0.0, 0.6, 0.8, 1.0][kind as usize]) }
    }),
    Table("Brass", 5, |t| sines(|k| (1.0 + 0.8 * bell(k, 5.0, 3.0)) * (-(k - 1.0) * (1.1 - 1.04 * t.powf(0.6))).exp() / k.powf(0.35))),
    Table("Bowed", 3, |t| sines(|k| (0.25 + 0.75 * (0.5 + 0.5 * (TAU * (k * 0.137 + t * (1.0 + (k * 0.37).fract()))).cos())) / k)),
];

/// What each is called; the last is the upper table.
pub const NAMES: [&str; TABLES] = {
    let mut n = ["Upper Waves"; TABLES];
    let mut i = 0;
    while i < TABLES - 1 {
        n[i] = LIST[i].0;
        i += 1;
    }
    n
};

/// For a position that is not stored: the stored ones on either side, and how far it is from the first to the second.
pub fn between(table: usize, at: usize) -> Option<(usize, usize, f32)> {
    if table >= LIST.len() || at >= PLAIN { return None }
    let every = LIST[table].1;
    let a = at / every * every;
    let b = (a + every).min(PLAIN - 1);
    (a != at && b != at).then(|| (a, b, (at - a) as f32 / (b - a) as f32))
}

/// Every position of every table, blends included.
pub fn all() -> Vec<Half> {
    let mut out: Vec<Half> = Vec::with_capacity(TABLES * POSITIONS);
    let place = |i: usize| i as f32 / (PLAIN - 1) as f32;
    for (t, table) in LIST.iter().enumerate() {
        let start = out.len();
        out.extend((0..PLAIN).map(|i| if between(t, i).is_some() { [0.0; HALF] } else { (table.2)(place(i)) }));
        for i in 0..PLAIN {
            if let Some((a, b, share)) = between(t, i) {
                let (a, b) = (out[start + a], out[start + b]);
                out[start + i] = std::array::from_fn(|n| a[n] + (b[n] - a[n]) * share);
            }
        }
        out.extend(plain());
    }
    // two waves from each table, side by side, to choose from
    out.extend((0..PLAIN).map(|i| { let (t, second) = (i / 2, i % 2); out[t * POSITIONS + if second == 0 { 18 } else { 44 }] }).collect::<Vec<_>>());
    out.extend(plain());
    out
}

fn plain() -> [Half; 4] {
    [
        half(|x| 1.0 - (2.0 * x - 1.0).abs()),
        half(|x| if x < 0.25 { 1.0 } else { 0.0 }),
        half(|_| 1.0),
        half(|x| 1.0 - x),
    ]
}

/// From a curve over the first half of the cycle, 0..1.
fn half(f: impl Fn(f32) -> f32) -> Half {
    level(std::array::from_fn(|n| f((n as f32 + 0.5) / HALF as f32)))
}
/// From the level of each harmonic, 1 to 63.
fn sines(level_of: impl Fn(f32) -> f32) -> Half {
    let harmonics: Vec<f32> = (1..HALF).map(|k| level_of(k as f32)).collect();
    level(std::array::from_fn(|n| harmonics.iter().enumerate().map(|(k, a)| a * (PI * (k + 1) as f32 * (n as f32 + 0.5) / HALF as f32).sin()).sum()))
}
/// As loud as 8 bits allow.
fn level(w: Half) -> Half {
    let top = w.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    if top < 1e-6 { [0.0; HALF] } else { w.map(|x| x / top) }
}

/// From one value to another in equal ratios.
fn sweep(t: f32, from: f32, to: f32) -> f32 {
    from * (to / from).powf(t)
}
/// A four-pole low-pass that closes at harmonic `at`, with a hill there.
fn closing(k: f32, at: f32, hill: f32) -> f32 {
    1.0 / (1.0 + (k / at).powi(4)) * (1.0 + hill * bell(k, at, 0.18 * at + 0.4))
}
fn bell(k: f32, at: f32, wide: f32) -> f32 {
    (-0.5 * ((k - at) / wide).powi(2)).exp()
}
fn odd(k: f32) -> f32 {
    k % 2.0
}
/// Up or down, by no pattern one hears: many harmonics in step make a spike.
fn phase(k: f32) -> f32 {
    if hash(k as u32 + 400) > 0.5 { 1.0 } else { -1.0 }
}
/// 0..1, always the same for a number.
fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    x = x.wrapping_mul(0xc2b2_ae35);
    (x >> 8) as f32 / 16_777_216.0
}
