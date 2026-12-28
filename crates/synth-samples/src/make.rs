//! Makes and changes sounds as the original's pages did: from harmonics that move, from drawn cycles, and with a few tools.

use super::*;
use std::f32::consts::TAU;
use synth_dsp::Noise;

/// How far down the lowest drawn level is, in dB; nothing is nothing.
pub const DEPTH_DB: f32 = 48.0;
pub fn amount(drawn: u8) -> f32 {
    if drawn == 0 { 0.0 } else { 10f32.powf((drawn as f32 - 255.0) / 254.0 * DEPTH_DB / 20.0) }
}
pub fn drawn(amount: f32) -> u8 {
    if amount <= 0.0 { return 0 }
    (255.0 + 254.0 * 20.0 * amount.log10() / DEPTH_DB).round().clamp(0.0, 255.0) as u8
}

/// The wave from the harmonics, one cycle to a segment. They move in straight lines from one point in time to the next, and change only where a cycle
/// starts, at nothing, so no step is heard. The loudest point of the whole sound is full scale.
pub fn compute(s: &mut Sound) {
    let mut out = vec![0.0f32; LENGTH];
    let sine: [f32; SEGMENT] = std::array::from_fn(|i| (TAU * i as f32 / SEGMENT as f32).sin());
    for (n, seg) in out.chunks_mut(SEGMENT).enumerate() {
        let at = n as f32 * TIMES as f32 / SEGMENTS as f32;
        let (k, x) = (at as usize, at.fract());
        let (a, b) = (&s.harmonics[k], &s.harmonics[(k + 1).min(TIMES - 1)]);
        for h in 0..HARMONICS {
            let v = amount(a[h]) * (1.0 - x) + amount(b[h]) * x;
            if v > 0.0 { for (i, o) in seg.iter_mut().enumerate() { *o += v * sine[i * (h + 1) % SEGMENT] } }
        }
    }
    let peak = out.iter().fold(0.0, |m: f32, x| m.max(x.abs()));
    for (to, x) in s.wave.iter_mut().zip(&out) { *to = if peak > 0.0 { code(x / peak) } else { ZERO } }
    (s.cycles, s.drawn) = (1, true);
}

/// The harmonics and the loudness of a wave, so that a recording can be drawn on. The wave stays as it is until `compute`.
pub fn analyse(s: &mut Sound) {
    let c = s.cycles as usize;
    let mut found = [[0.0f32; HARMONICS]; TIMES];
    for (t, to) in found.iter_mut().enumerate() {
        let seg = &s.wave[t * SEGMENTS / TIMES * SEGMENT..][..SEGMENT];
        for (h, v) in to.iter_mut().enumerate().take_while(|(h, _)| (h + 1) * c < SEGMENT / 2) {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, x) in seg.iter().enumerate() {
                let a = TAU * ((i * (h + 1) * c) % SEGMENT) as f32 / SEGMENT as f32;
                re += level(*x) * a.cos();
                im += level(*x) * a.sin();
            }
            *v = (re * re + im * im).sqrt();
        }
    }
    let top = found.iter().flatten().fold(1e-9, |m: f32, x| m.max(*x));
    for (to, from) in s.harmonics.iter_mut().flatten().zip(found.iter().flatten()) { *to = drawn(from / top) }
    s.drawn = false;
}

/// A shape for one cycle.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Sine,
    Triangle,
    Ramp,
    /// High for this share of the cycle.
    Pulse(f32),
    Noise,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tool {
    Shape(Shape),
    Zero,
    Invert,
    /// Backwards.
    Reverse,
    /// An eighth of a cycle to the left.
    Rotate,
    /// The second half of a cycle mirrors the first.
    Reflect,
    /// As loud as it can be.
    Gain,
    /// Half as loud.
    Halve,
    /// Rounds the corners off.
    Smooth,
}

/// Works on these segments: a shape in each, the rest on the whole of them.
pub fn apply(s: &mut Sound, tool: Tool, segments: std::ops::Range<usize>) {
    let cycles = s.cycles as usize;
    let wave = &mut s.wave[segments.start * SEGMENT..segments.end.min(SEGMENTS) * SEGMENT];
    match tool {
        Tool::Shape(shape) => {
            let mut noise = Noise::new(segments.start as u32 * 77 + 5);
            for (i, x) in wave.iter_mut().enumerate() {
                let p = (i * cycles % SEGMENT) as f32 / SEGMENT as f32;
                *x = code(match shape {
                    Shape::Sine => (TAU * p).sin(),
                    Shape::Triangle => 1.0 - 4.0 * ((p + 0.75).fract() - 0.5).abs(),
                    Shape::Ramp => 2.0 * (p + 0.5).fract() - 1.0,
                    Shape::Pulse(w) => if p < w { 1.0 } else { -1.0 },
                    Shape::Noise => noise.next(),
                });
            }
        }
        Tool::Zero => wave.fill(ZERO),
        Tool::Invert => for x in wave { *x = 0u8.wrapping_sub(*x).max(1) },
        Tool::Reverse => wave.reverse(),
        Tool::Rotate => for g in wave.chunks_mut(SEGMENT) { g.rotate_left(SEGMENT / 8) },
        Tool::Reflect => for g in wave.chunks_mut(SEGMENT) { for i in 0..SEGMENT / 2 { g[SEGMENT - 1 - i] = g[i] } },
        Tool::Gain | Tool::Halve => {
            let peak = wave.iter().map(|x| level(*x).abs()).fold(0.0, f32::max);
            let by = if tool == Tool::Halve { 0.5 } else if peak > 0.0 { 1.0 / peak } else { 1.0 };
            for x in wave { *x = code(level(*x) * by) }
        }
        Tool::Smooth => for g in wave.chunks_mut(SEGMENT) {
            let was: Vec<f32> = g.iter().map(|x| level(*x)).collect();
            let n = was.len();
            for (i, x) in g.iter_mut().enumerate() { *x = code((was[(i + n - 1) % n] + 2.0 * was[i] + was[(i + 1) % n]) / 4.0) }
        },
    }
    s.drawn = false;
}

/// Copies a segment into these others.
pub fn fill(s: &mut Sound, from: usize, to: std::ops::Range<usize>) {
    let one = s.wave[from * SEGMENT..][..SEGMENT].to_vec();
    for g in s.wave[to.start * SEGMENT..to.end.min(SEGMENTS) * SEGMENT].chunks_mut(SEGMENT) { g.copy_from_slice(&one) }
    s.drawn = false;
}

/// Makes a loop smooth: its second half fades out while its first fades in, and is the new loop, half as long. What comes before flows into it as it did.
/// Halves that are alike add up as volts, others by their power. Returns the new loop, or none if there is nothing to halve.
pub fn blend(s: &mut Sound, start: usize, len: usize) -> Option<(usize, usize)> {
    let len = len.min(SEGMENTS - start.min(SEGMENTS));
    let half = len / 2;
    if half == 0 { return None }
    let from = start + len - half;
    let n = half * SEGMENT;
    let (a, b): (Vec<f32>, Vec<f32>) = (0..n).map(|i| (level(s.wave[(from - half) * SEGMENT + i]), level(s.wave[from * SEGMENT + i]))).unzip();
    let dot = |x: &[f32], y: &[f32]| x.iter().zip(y).map(|(x, y)| x * y).sum::<f32>();
    let alike = dot(&a, &b) / (dot(&a, &a) * dot(&b, &b)).sqrt().max(1e-9);
    let power = if alike > 0.5 { 1.0 } else { 0.5 };
    let new: Vec<f32> = (0..n).map(|i| {
        let x = i as f32 / n as f32;
        b[i] * (1.0 - x).powf(power) + a[i] * x.powf(power)
    }).collect();
    // two that add up by power can pass full scale
    let peak = new.iter().fold(1.0, |m: f32, x| m.max(x.abs()));
    for (i, x) in new.iter().enumerate() { s.wave[from * SEGMENT + i] = code(x / peak) }
    s.drawn = false;
    Some((from, half))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn partial(seg: &[u8], k: usize) -> f32 {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, x) in seg.iter().enumerate() {
            let a = TAU * (i * k) as f32 / 128.0;
            re += level(*x) * a.cos() / 64.0;
            im += level(*x) * a.sin() / 64.0;
        }
        (re * re + im * im).sqrt()
    }

    #[test]
    fn harmonics_are_what_was_drawn() {
        let mut s = Sound::default();
        for t in 0..TIMES { (s.harmonics[t][0], s.harmonics[t][2], s.harmonics[t][6]) = (255, 191, if t < 16 { 0 } else { 255 }) }
        compute(&mut s);
        let seg = &s.wave[..128];
        let ratio = 20.0 * (partial(seg, 3) / partial(seg, 1)).log10();
        assert!((ratio + 12.1).abs() < 0.3, "{ratio}");
        assert!(partial(seg, 7) < 0.01 && partial(&s.wave[100 * 128..101 * 128], 7) > 0.3);
        assert!(s.wave.iter().any(|x| *x == 1 || *x == 255), "it uses the whole scale");
        // and back again
        let was = s.harmonics;
        analyse(&mut s);
        for t in [2, 20, 30] { for h in [0, 2, 6] { assert!((s.harmonics[t][h] as i32 - was[t][h] as i32).abs() < 9, "{t} {h}: {} {}", s.harmonics[t][h], was[t][h]) } }
    }

    #[test]
    fn segments_join_without_a_step() {
        let mut s = Sound::default();
        for t in 0..TIMES { for h in 0..HARMONICS { s.harmonics[t][h] = if (t + h) % 3 == 0 { 255 } else { 40 } } }
        compute(&mut s);
        for n in 1..SEGMENTS { assert_eq!(s.wave[n * 128], ZERO) }
    }

    /// The step from the loop's end to its start is no larger than the steps inside it.
    #[test]
    fn a_blended_loop_doesn_t_click() {
        let mut s = factory::make("BREATH").unwrap();
        for (i, x) in s.wave.iter_mut().enumerate() { *x = code(0.9 * (i as f32 * 0.0713).sin()) }
        let step = |s: &Sound, a: usize, b: usize| (level(s.wave[a]) - level(s.wave[b])).abs();
        let before = step(&s, 90 * 128 - 1, 41 * 128);
        let (at, len) = blend(&mut s, 41, 49).unwrap();
        assert_eq!((at, len), (66, 24));
        let (a, z) = (at * 128, (at + len) * 128);
        let inside = (a..z - 1).map(|i| step(&s, i, i + 1)).fold(0.0, f32::max);
        println!("the step was {before}, is {}, inside {inside}", step(&s, z - 1, a));
        assert!(before > 0.2 && step(&s, z - 1, a) <= inside * 1.3 && step(&s, a - 1, a) <= inside * 1.3);
        assert_eq!(blend(&mut s, 5, 1), None);
        assert_eq!(blend(&mut s, 128, 9), None);
    }

    #[test]
    fn the_tools_do_what_they_say() {
        let mut s = Sound::default();
        apply(&mut s, Tool::Shape(Shape::Ramp), 3..5);
        assert!(s.wave[..3 * 128].iter().all(|x| *x == ZERO) && s.wave[3 * 128 + 63] == 253 && s.wave[4 * 128 + 64] == 1);
        apply(&mut s, Tool::Invert, 3..4);
        assert_eq!((s.wave[3 * 128 + 63], s.wave[3 * 128 + 64]), (3, 255));
        apply(&mut s, Tool::Halve, 3..4);
        apply(&mut s, Tool::Gain, 3..4);
        assert_eq!(s.wave[3 * 128 + 64], 255);
        apply(&mut s, Tool::Shape(Shape::Pulse(0.25)), 0..1);
        assert_eq!(s.wave[..128].iter().filter(|x| **x == 255).count(), 32);
        fill(&mut s, 0, 100..128);
        assert_eq!(s.wave[127 * 128..], s.wave[..128]);
        for t in [Tool::Reverse, Tool::Rotate, Tool::Reflect, Tool::Smooth, Tool::Zero, Tool::Shape(Shape::Noise), Tool::Shape(Shape::Sine), Tool::Shape(Shape::Triangle)] { apply(&mut s, t, 0..128) }
        assert!(!s.drawn);
    }

    #[test]
    fn drawn_levels_go_both_ways() {
        for v in 0..=255 { assert_eq!(drawn(amount(v)), v) }
    }
}
