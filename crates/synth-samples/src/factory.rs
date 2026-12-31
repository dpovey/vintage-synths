//! The sounds the synth comes with. All are calculated here, from sines, noise and strings of our own; none is a recording, or measured from one.
//! `make` takes a few milliseconds.

use super::*;
use std::f32::consts::TAU;
use synth_dsp::Noise;

/// Their names, in the order they are listed.
pub const NAMES: &[&str] = &[
    "VOICE AH", "VOICE OOH", "BREATH", "HEY", "BOWED", "STRINGS", "BRASS", "ORCH STAB", "BRASS STAB", "PIPE", "PAN PIPE", "GLASS", "BELL", "MALLET", "PLUCK", "PIZZ",
    "MUTED", "SLAP BASS", "PIANO", "ORGAN", "SWEEP", "SAW", "PULSE", "SINE", "KICK", "SNARE", "GATED SNARE", "TOM", "HAT", "OPEN HAT", "CLAP", "ANVIL", "BOTTLE", "SHAKER", "MOTOR", "SLAM",
];

/// First segment and length of the loop that suits it, for those that go on.
pub fn looped(name: &str) -> Option<(usize, usize)> {
    match name {
        "VOICE AH" | "VOICE OOH" | "BREATH" | "BOWED" | "STRINGS" | "BRASS" | "PIPE" | "PAN PIPE" | "GLASS" | "ORGAN" => Some((STEADY, SEGMENTS - STEADY)),
        "SAW" | "PULSE" | "SINE" => Some((0, 1)),
        "MOTOR" => Some((32, 96)),
        _ => None,
    }
}
/// Where steady sounds begin to repeat. From here on they go round in 96 segments.
const STEADY: usize = 32;

/// Writes a sound from its value at each sample; the loudest is full scale.
fn from(name: &str, cycles: u8, mut f: impl FnMut(usize) -> f32) -> Sound {
    let mut x: Vec<f32> = (0..LENGTH).map(&mut f).collect();
    // no thump: what is below hearing goes
    let mean = x.iter().sum::<f32>() / LENGTH as f32;
    x.iter_mut().for_each(|x| *x -= mean);
    let peak = x.iter().fold(1e-9, |m: f32, x| m.max(x.abs()));
    let mut s = Sound { name: name.into(), cycles, ..Sound::default() };
    for (to, x) in s.wave.iter_mut().zip(&x) { *to = code(x / peak) }
    s
}

/// A steady sound of harmonics that wander, as several players do, yet come round after 96 segments. `level(harmonic, segment)`: how loud each is.
fn choir(name: &str, cycles: u8, seed: u32, wander: f32, level: impl Fn(f32, f32) -> f32) -> Sound {
    let mut n = Noise::new(seed);
    let top = 63 / cycles as usize;
    // each harmonic's own slow path: whole turns in a round, so that the end meets the start
    let paths: Vec<[f32; 6]> = (0..top).map(|_| std::array::from_fn(|_| n.next())).collect();
    let around = |p: &[f32; 6], a: f32| [(a + p[0] * 3.0).sin() + 0.6 * (2.0 * a + p[1] * 3.0).sin() + 0.4 * (3.0 * a + p[2] * 3.0).sin(), (a + p[3] * 3.0).sin() + 0.6 * (3.0 * a + p[4] * 3.0).sin() + 0.4 * (5.0 * a + p[5] * 3.0).sin()];
    let mut out = vec![0.0; LENGTH];
    for (h, p) in paths.iter().enumerate() {
        let k = h as f32 + 1.0;
        for (i, o) in out.iter_mut().enumerate() {
            let seg = i as f32 / SEGMENT as f32;
            let [a, b] = around(p, TAU * seg / (SEGMENTS - STEADY) as f32);
            let phase = TAU * (i * cycles as usize * (h + 1) % SEGMENT) as f32 / SEGMENT as f32;
            *o += level(k, seg) * (1.0 + 0.35 * wander.min(1.0) * a) * (phase + wander * b * k.sqrt() * 0.6 + p[0] * 3.0 * wander.min(1.0)).sin();
        }
    }
    from(name, cycles, |i| out[i])
}
/// A bump at `f`, both in harmonics.
fn bump(k: f32, f: f32, width: f32) -> f32 {
    (-((k - f) / width).powi(2)).exp()
}
/// From nothing to 1 in so many segments.
fn rise(seg: f32, by: f32) -> f32 {
    (seg / by).min(1.0)
}
/// Noise that repeats with the steady part.
fn round_noise(seed: u32) -> Vec<f32> {
    let mut n = Noise::new(seed);
    let len = (SEGMENTS - STEADY) * SEGMENT;
    let one: Vec<f32> = (0..len).map(|_| n.next()).collect();
    (0..LENGTH).map(|i| one[(i + len - STEADY * SEGMENT % len) % len]).collect()
}
/// A band of it, two poles wide, gone round once first so that it meets itself.
fn band(x: &[f32], f: f32, q: f32) -> Vec<f32> {
    let (mut lo, mut mid) = (0.0, 0.0);
    let w = 2.0 * (std::f32::consts::PI * f).sin();
    let mut out = vec![0.0; x.len()];
    for round in 0..2 {
        // the state at the end of the steady part is the one at its start
        let from = if round == 0 { STEADY * SEGMENT } else { 0 };
        for i in from..x.len() {
            lo += w * mid;
            mid += w * (x[i] - lo - mid / q);
            out[i] = mid;
        }
    }
    out
}
/// A string or a bar that dies away: harmonics with their own times. `partials`: (ratio, level, segments to fall by 60 dB).
fn struck(name: &str, cycles: u8, partials: &[(f32, f32, f32)], mut more: impl FnMut(f32) -> f32) -> Sound {
    from(name, cycles, |i| {
        let seg = i as f32 / SEGMENT as f32;
        let x: f32 = partials.iter().filter(|p| p.0 * (cycles as f32) < 60.0).map(|(r, a, t)| a * (-6.9 * seg / t).exp() * (TAU * r * cycles as f32 * seg).sin()).sum();
        (x * rise(seg, 0.05) + more(seg)) * rise(SEGMENTS as f32 - seg, 8.0)
    })
}
/// A plucked string: noise goes round a line that loses its highs.
fn plucked(name: &str, cycles: u8, bright: f32, ring: f32, place: f32) -> Sound {
    let len = SEGMENT / cycles as usize;
    // eight times finer, so that the corners of a short line are smooth
    let fine = 8;
    let mut n = Noise::new(11);
    let mut low = 0.0;
    let mut line: Vec<f32> = (0..len * fine).map(|_| { low += bright * (n.next() - low); low }).collect();
    let gap = ((len * fine) as f32 * place) as usize;
    let was = line.clone();
    for i in 0..line.len() { line[i] = was[i] - was[(i + gap) % was.len()] }
    let mut last = 0.0;
    let mut at = 0;
    from(name, cycles, |i| {
        let mut out = 0.0;
        for _ in 0..fine {
            out = line[at];
            // a filter of half a sample; the line is long enough that this hardly bends the pitch
            line[at] = ring * 0.5 * (out + last);
            last = out;
            at = (at + 1) % line.len();
        }
        out * rise((LENGTH - i) as f32, 1000.0)
    })
}
/// Something struck without a note: `f(seconds, noise)` at 24 kHz, which is what the key C4 plays when a segment has one and a half cycles; so drums have their own time.
const DRUM: f32 = 33488.0;
fn drum(name: &str, mut f: impl FnMut(f32, f32) -> f32) -> Sound {
    let mut n = Noise::new(name.len() as u32 * 31 + name.as_bytes()[0] as u32);
    from(name, 1, |i| f(i as f32 / DRUM, n.next()) * rise((LENGTH - i) as f32, 600.0))
}
/// A high-pass of one pole for noise.
fn high() -> impl FnMut(f32, f32) -> f32 {
    let mut low = 0.0;
    move |x, f| { low += f * (x - low); x - low }
}

/// Vowels: formants around these frequencies when the sound is at C4.
fn vowel(k: f32, formants: [(f32, f32); 3]) -> f32 {
    let f = 261.6 * k;
    k.powf(-0.7) * (0.06 + formants.iter().map(|(at, a)| a * bump(f, *at, 90.0 + at * 0.12)).sum::<f32>())
}

/// The same, but made only once.
pub fn get(name: &str) -> Option<Sound> {
    static MADE: [std::sync::OnceLock<Option<Sound>>; NAMES.len()] = [const { std::sync::OnceLock::new() }; NAMES.len()];
    MADE[NAMES.iter().position(|n| *n == name)?].get_or_init(|| make(name)).clone()
}

pub fn make(name: &str) -> Option<Sound> {
    let name = *NAMES.iter().find(|n| **n == name)?;
    Some(match name {
        "VOICE AH" => choir(name, 4, 3, 0.8, |k, seg| vowel(k, [(730.0, 1.0), (1150.0, 0.6), (2700.0, 0.3)]) * rise(seg, 6.0 + k * 0.4)),
        "VOICE OOH" => choir(name, 4, 9, 0.7, |k, seg| vowel(k, [(350.0, 1.0), (750.0, 0.25), (2400.0, 0.04)]) * rise(seg, 8.0)),
        "BREATH" => {
            let tone = choir("", 4, 5, 0.9, |k, _| vowel(k, [(600.0, 0.8), (1200.0, 0.5), (2600.0, 0.3)]));
            let air = band(&round_noise(21), 0.17, 1.2);
            from(name, 4, |i| {
                let seg = i as f32 / SEGMENT as f32;
                level(tone.wave[i]) * 0.5 * rise(seg, 14.0) + air[i] * (0.35 + 1.3 * (-seg / 5.0).exp()) * rise(seg, 1.0)
            })
        }
        "HEY" => {
            let mut n = Noise::new(4);
            let (mut a, mut b) = (0.0, 0.0);
            // the vowel moves from "eh" to "ee"; the pitch falls at the end
            from(name, 4, |i| {
                let seg = i as f32 / SEGMENT as f32;
                let to = (seg / 60.0).min(1.0);
                let x: f32 = (1..16).map(|k| {
                    let k = k as f32;
                    vowel(k, [(560.0 - 240.0 * to, 1.0), (1700.0 + 500.0 * to, 0.8), (2700.0, 0.4)]) * (TAU * 4.0 * k * (seg + 1.2 * (-seg / 6.0).exp()) + k * k).sin()
                }).sum();
                a += 0.5 * (n.next() - a);
                b += 0.2 * (a - b);
                (x + (a - b) * 1.6 * (-seg / 3.0).exp()) * rise(seg, 2.0) * (-(seg / 55.0).powi(2)).exp()
            })
        }
        "BOWED" => {
            let air = band(&round_noise(8), 0.15, 1.0);
            let tone = choir("", 2, 12, 0.22, |k, seg| {
                let f = 130.8 * k;
                // a body: a few broad resonances over the string's saw
                let body = 0.35 + bump(f, 290.0, 60.0) + 0.9 * bump(f, 480.0, 90.0) + 0.7 * bump(f, 1200.0, 300.0) + 0.5 * bump(f, 2300.0, 500.0);
                body / k * rise(seg, 2.0 + k * 0.5)
            });
            from(name, 2, |i| { let seg = i as f32 / SEGMENT as f32; level(tone.wave[i]) + air[i] * (0.05 + 0.35 * (-seg / 3.0).exp()) * rise(seg, 0.5) })
        }
        "STRINGS" => choir(name, 4, 17, 1.6, |k, seg| (0.5 + bump(k, 2.0, 1.5) + 0.6 * bump(k, 9.0, 3.0)) / k * rise(seg, 10.0)),
        "BRASS" => choir(name, 2, 23, 0.18, |k, seg| {
            // the louder, the brighter: high harmonics come late
            let blow = rise(seg, 9.0) * (1.0 - 0.18 * rise((seg - 9.0).max(0.0), 16.0));
            blow.powf(0.6 + k * 0.32) * (1.0 + bump(k, 4.0, 3.0)) / k.powf(0.75)
        }),
        "ORCH STAB" => {
            // two octaves of strings, brass with the third and fifth, a drum's skin and a cymbal's hiss, all dying at once
            let mut n = Noise::new(99);
            let mut hiss = high();
            let voices: Vec<(f32, f32, f32)> = [(1.0, 1.0), (2.0, 1.0), (4.0, 0.7), (1.5, 0.6), (3.0, 0.6), (2.4, 0.45), (4.8, 0.3), (0.5, 0.8)].iter()
                .flat_map(|(r, a)| [-0.004, 0.0, 0.0053].map(|d| (r * (1.0 + d), *a, r * 7.7 + d * 900.0))).collect();
            from(name, 1, |i| {
                let seg = i as f32 / SEGMENT as f32;
                let noise = n.next();
                let tone: f32 = voices.iter().map(|(r, a, p)| {
                    let bright = 1.0 + 11.0 * (-seg / 22.0).exp();
                    let x = TAU * (r * seg + p);
                    a * (1..=((56.0 / r) as usize).min(14)).map(|k| (x * k as f32).sin() / k as f32 / (1.0 + (k as f32 * r / bright).powi(2) * 0.1)).sum::<f32>()
                }).sum();
                let skin = 5.0 * (TAU * 0.5 * (seg + 1.5 * (1.0 - (-seg / 2.0).exp()))).sin() * (-seg / 12.0).exp();
                (tone * (-seg / 38.0).exp() + skin + hiss(noise, 0.4) * 2.5 * (-seg / 9.0).exp()) * rise(seg, 0.6) * rise(SEGMENTS as f32 - seg, 20.0)
            })
        }
        "BRASS STAB" => from(name, 2, |i| {
            let seg = i as f32 / SEGMENT as f32;
            let x: f32 = [(1.0, 0.0), (1.0035, 1.0), (1.5, 2.0), (2.006, 3.0)].iter().map(|(r, p)| (1..=(28.0 / r) as usize).map(|k| {
                let k = k as f32;
                (TAU * (2.0 * r * k * seg + p * k * 0.21)).sin() / k.powf(0.8) * (-seg * k / 160.0).exp()
            }).sum::<f32>()).sum();
            x * rise(seg, 1.5) * (-(seg / 60.0).powi(2)).exp()
        }),
        "PIPE" => {
            let air = band(&round_noise(33), 0.12, 3.0);
            let tone = choir("", 4, 31, 0.12, |k, seg| [1.0, 0.22, 0.12, 0.03, 0.02].get(k as usize - 1).copied().unwrap_or(0.0) * rise(seg, 5.0));
            from(name, 4, |i| { let seg = i as f32 / SEGMENT as f32; level(tone.wave[i]) + air[i] * (0.10 + 0.8 * (-seg / 2.5).exp()) * rise(seg, 0.4) })
        }
        "PAN PIPE" => {
            // the bottle is blown first and sings after: air at its pitch and at three times that
            let air = round_noise(41);
            let (one, three) = (band(&air, 4.0 / 128.0, 9.0), band(&air, 12.0 / 128.0, 6.0));
            let tone = choir("", 4, 43, 0.3, |k, seg| [1.0, 0.05, 0.16, 0.02, 0.05].get(k as usize - 1).copied().unwrap_or(0.0) * rise(seg, 7.0));
            from(name, 4, |i| {
                let seg = i as f32 / SEGMENT as f32;
                let puff = 0.35 + 3.0 * (-seg / 3.5).exp();
                level(tone.wave[i]) * 0.8 + (one[i] * 0.12 + three[i] * 0.3) * puff * rise(seg, 0.7)
            })
        }
        "GLASS" => choir(name, 4, 51, 0.5, |k, seg| match k as u32 { 1 => 1.0, 2 => 0.1, 3 => 0.35, 6 => 0.2, 7 => 0.16, 11 => 0.12, 13 => 0.05, _ => 0.0 } * rise(seg, 4.0) * (1.0 + (-seg / 8.0).exp() * k * 0.4)),
        "BELL" => struck(name, 2, &[(1.0, 1.0, 230.0), (2.0, 0.7, 190.0), (2.4, 0.6, 150.0), (3.0, 0.4, 120.0), (4.05, 0.5, 100.0), (5.43, 0.35, 70.0), (6.8, 0.3, 50.0), (8.21, 0.25, 35.0), (11.3, 0.2, 20.0)], |_| 0.0),
        "MALLET" => { let mut n = Noise::new(6); struck(name, 4, &[(1.0, 1.0, 70.0), (3.93, 0.45, 22.0), (9.6, 0.2, 8.0)], move |seg| n.next() * 0.5 * (-seg / 0.6).exp()) }
        "PLUCK" => plucked(name, 4, 0.35, 0.9995, 0.13),
        "PIZZ" => plucked(name, 4, 0.12, 0.985, 0.3),
        "MUTED" => plucked(name, 4, 0.6, 0.992, 0.1),
        "SLAP BASS" => {
            let mut n = Noise::new(8);
            let all: Vec<_> = (1..30).map(|k| (k as f32 * (1.0 + 0.0002 * (k * k) as f32), (k as f32 * 0.47).sin().abs() / (k as f32).powf(0.55), 210.0 / (1.0 + 0.28 * k as f32))).collect();
            struck(name, 2, &all, move |seg| n.next() * 0.7 * (-seg / 0.8).exp())
        }
        "PIANO" => {
            let mut n = Noise::new(2);
            // two strings a hair apart, and stiff ones: high partials are sharp
            let all: Vec<_> = (1..16).flat_map(|k| {
                let k = k as f32;
                let r = k * (1.0 + 0.0004 * k * k).sqrt();
                let a = (k * 0.392).sin().abs() / k.powf(0.9);
                [(r, a, 260.0 / (1.0 + 0.3 * k)), (r * 1.0011, a * 0.6, 380.0 / (1.0 + 0.3 * k))]
            }).collect();
            struck(name, 4, &all, move |seg| n.next() * 0.25 * (-seg / 1.0).exp())
        }
        "ORGAN" => choir(name, 4, 61, 0.05, |k, _| match k as u32 { 1 => 1.0, 2 => 0.8, 3 => 0.55, 4 => 0.45, 6 => 0.25, 8 => 0.3, 10 => 0.1, 12 => 0.12, _ => 0.0 }),
        "SWEEP" => {
            // a hump of harmonics that climbs and comes down again, made as the harmonics page would
            let mut s = Sound { name: name.into(), ..Sound::default() };
            for (t, row) in s.harmonics.iter_mut().enumerate() {
                let at = 1.0 + 25.0 * (std::f32::consts::PI * t as f32 / 31.0).sin().powi(2);
                for (h, v) in row.iter_mut().enumerate() { *v = make::drawn((bump(h as f32 + 1.0, at, 2.2) + if h == 0 { 0.6 } else { 0.0 }).min(1.0) * 0.99) }
            }
            make::compute(&mut s);
            s
        }
        "SAW" | "PULSE" | "SINE" => {
            let shape = match name { "SAW" => make::Shape::Ramp, "PULSE" => make::Shape::Pulse(0.25), _ => make::Shape::Sine };
            let mut s = Sound { name: name.into(), ..Sound::default() };
            make::apply(&mut s, make::Tool::Shape(shape), 0..SEGMENTS);
            make::analyse(&mut s);
            s
        }
        "KICK" => drum(name, |t, n| (TAU * (46.0 * t + 3.1 * (1.0 - (-t / 0.022).exp()))).sin() * (-t / 0.13).exp() + n * 0.35 * (-t / 0.004).exp()),
        "SNARE" => { let mut h = high(); drum(name, move |t, n| ((TAU * 186.0 * t).sin() * 0.8 + (TAU * 331.0 * t).sin() * 0.5) * (-t / 0.05).exp() + h(n, 0.25) * 0.8 * (-t / 0.085).exp()) }
        "GATED SNARE" => {
            // a snare in a large room whose sound is cut off
            let mut h = high();
            drum(name, move |t, n| {
                let room = 0.62 * (1.0 - (-t / 0.01).exp()) * if t < 0.27 { 1.0 - t } else { (1.0 - (t - 0.27) / 0.03).max(0.0) * 0.73 };
                ((TAU * 172.0 * t).sin() + 0.5 * (TAU * 290.0 * t).sin()) * 0.9 * (-t / 0.06).exp() + h(n, 0.12) * (0.5 * (-t / 0.03).exp() + room)
            })
        }
        "TOM" => drum(name, |t, n| (TAU * (98.0 * t + 1.6 * (1.0 - (-t / 0.06).exp()))).sin() * (-t / 0.17).exp() + 0.35 * (TAU * 171.0 * t).sin() * (-t / 0.07).exp() + n * 0.3 * (-t / 0.008).exp()),
        "HAT" | "OPEN HAT" => {
            let mut h = high();
            let fall = if name == "HAT" { 0.022 } else { 0.14 };
            drum(name, move |t, n| {
                let metal: f32 = [3170.0, 4230.0, 5410.0, 6790.0, 8010.0, 9340.0].iter().map(|f| (TAU * f * t).sin().signum()).sum();
                h(metal * 0.12 + n * 0.6, 0.7) * (-t / fall).exp()
            })
        }
        "CLAP" => { let mut h = high(); let mut l = 0.0; drum(name, move |t, n| {
            l += 0.35 * (n - l);
            let hands: f32 = [0.0, 0.011, 0.023].iter().filter(|s| t >= **s).map(|s| (-(t - s) / 0.004).exp()).sum::<f32>() + if t > 0.032 { 0.9 * (-(t - 0.032) / 0.06).exp() } else { 0.0 };
            h(l, 0.12) * hands
        }) }
        "ANVIL" => drum(name, |t, n| [(1043.0, 1.0, 0.22), (1721.0, 0.8, 0.16), (2477.0, 0.7, 0.12), (3390.0, 0.6, 0.09), (4731.0, 0.5, 0.06), (6120.0, 0.4, 0.03)].iter().map(|(f, a, d)| a * (TAU * f * t).sin() * (-t / d).exp()).sum::<f32>() + n * (-t / 0.003).exp()),
        "BOTTLE" => { let mut l = 0.0; drum(name, move |t, n| { l += 0.3 * (n - l); (TAU * (412.0 * t + 0.4 * (1.0 - (-t / 0.02).exp()))).sin() * (-t / 0.09).exp() + 0.2 * (TAU * 2310.0 * t).sin() * (-t / 0.02).exp() + l * 0.5 * (-t / 0.012).exp() }) }
        "SHAKER" => { let mut h = high(); drum(name, move |t, n| h(n, 0.6) * ((-((t - 0.035) / 0.016).powi(2)).exp() + 0.7 * (-((t - 0.12) / 0.022).powi(2)).exp())) }
        "MOTOR" => {
            // firing strokes, uneven from one to the next, round and round
            let mut n = Noise::new(77);
            let rough = round_noise(70);
            let kicks: Vec<f32> = (0..64).map(|_| 0.75 + 0.25 * n.next()).collect();
            let mut l = 0.0;
            from(name, 1, |i| {
                let seg = i as f32 / SEGMENT as f32;
                // starting up over the first 32 segments: slower strokes
                let turn = if seg < 32.0 { seg * seg / 64.0 + seg * 0.5 } else { seg };
                let x = turn.fract();
                l += 0.22 * (rough[i] - l);
                kicks[(turn as usize) % 32] * ((TAU * 3.0 * x).sin() * (-x * 5.0).exp() + (l * 2.2) * (-x * 3.0).exp()) + l * 0.35
            })
        }
        "SLAM" => { let (mut l, mut m) = (0.0, 0.0); drum(name, move |t, n| {
            l += 0.10 * (n - l);
            m += 0.5 * (n - m);
            // the door meets the frame, then the latch falls
            let latch = if t > 0.07 { (-(t - 0.07) / 0.006).exp() } else { 0.0 };
            (TAU * (71.0 * t + 0.8 * (1.0 - (-t / 0.015).exp()))).sin() * (-t / 0.09).exp() + l * 3.2 * (-t / 0.07).exp() + m * (0.7 * (-t / 0.004).exp() + 0.55 * latch)
        }) }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_a_sound() {
        for n in NAMES {
            let s = make(n).unwrap();
            let rms = (s.wave.iter().map(|x| level(*x).powi(2)).sum::<f32>() / LENGTH as f32).sqrt();
            println!("{n:12} {:2} cycles, rms {:5.1} dB", s.cycles, 20.0 * rms.log10());
            assert!(s.name == *n && tidy_name(n) == *n && n.len() <= NAME);
            assert!(s.wave.iter().any(|x| *x <= 2 || *x >= 254), "{n} isn't full scale");
            assert!(rms > 0.02, "{n}");
        }
        assert_eq!(make("ORCH5"), None);
    }

    #[cfg(unix)]
    #[test]
    fn a_sound_is_made_in_a_moment() {
        for n in NAMES {
            let ms = 1000.0 * crate::processor_time(|| make(n).unwrap());
            println!("{n:12} {ms:.1} ms");
            assert!(ms < 60.0, "{n}: {ms:.1} ms");
        }
    }

    /// The join of each loop is no rougher than the wave around it.
    #[test]
    fn their_loops_are_smooth() {
        for n in NAMES {
            let (s, Some((at, len))) = (make(n).unwrap(), looped(n)) else { continue };
            let (a, z) = (at * SEGMENT, (at + len) * SEGMENT);
            let step = |i: usize, j: usize| (level(s.wave[i]) - level(s.wave[j])).abs();
            let mut inside: Vec<f32> = (a..z - 1).map(|i| step(i, i + 1)).collect();
            inside.sort_by(f32::total_cmp);
            let join = step(z - 1, a);
            println!("{n:12} join {join:.3}, steps at most {:.3}", inside[inside.len() - 1]);
            assert!(join <= inside[inside.len() - 1] * 1.05, "{n}");
        }
    }
}
