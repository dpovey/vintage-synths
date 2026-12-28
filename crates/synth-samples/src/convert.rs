//! From a recording to a sound: a part of it, at a rate where whole cycles of its note fill each segment, in 8 bits.

use super::{file::Audio, *};
use synth_dsp::{note_hz, sinc::Sinc};

/// What the original's converter could be set to, in Hz.
pub const RATES: (f64, f64) = (2100.0, 30200.0);
/// The rate it starts at. Without another wish it is the lowest a sound gets, if that takes it all in.
pub const USUAL: f64 = 14080.0;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Wish {
    /// The part to take, in seconds; an end of 0 is the end of the sound.
    pub start: f64,
    pub end: f64,
    /// Its note, if it isn't to be found out.
    pub root: Option<f32>,
    /// About this rate, if it isn't to be found out.
    pub rate: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Converted {
    pub sound: Sound,
    /// The rate it is kept at.
    pub rate: f64,
    pub root: f32,
    /// The note was found in the sound or the file; else it is a guess, C4.
    pub sure: bool,
    /// Seconds of the recording that are in it.
    pub taken: (f64, f64),
    /// First segment and how many, from the file's own loop.
    pub looped: Option<(usize, usize)>,
}

/// Where the sound begins and ends: what is 48 dB below its peak is taken off, for the converter can't tell it from nothing.
pub fn trim(a: &Audio) -> (usize, usize) {
    // a loop that starts or ends quietly is still all of the sound's
    let peak = a.samples.iter().fold(0.0, |m: f32, x| m.max(x.abs()));
    let loud = |x: &f32| x.abs() > peak / 256.0;
    let from = a.samples.iter().position(loud).unwrap_or(0);
    let to = a.samples.iter().rposition(loud).map_or(a.samples.len(), |i| i + 1);
    a.looped.map_or((from, to), |(b, e)| (from.min(b), to.max(e.min(a.samples.len()))))
}

/// The note's frequency between 27 Hz and 2 kHz, or none if it has no clear one: the first strong peak of how like itself it is after a while
/// (after McLeod and Wyvill, 2005), in the loudest of a few places.
pub fn pitch(x: &[f32], rate: f64) -> Option<f64> {
    let longest = (rate / 27.0) as usize;
    let n = (2 * longest).min(x.len() / 2 * 2) / 2;
    if n < 32 { return None }
    let places = (0..=8).map(|i| (x.len() - 2 * n) * i / 8);
    let energy = |p: usize| x[p..p + 2 * n].iter().map(|x| x * x).sum::<f32>();
    let mut best = places.map(|p| (energy(p), p)).collect::<Vec<_>>();
    best.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut found: Vec<f64> = best.iter().take(3).filter_map(|(_, p)| period(&x[*p..p + 2 * n], (rate / 2000.0) as usize)).map(|t| rate / t).collect();
    if found.len() < 2 { return None }
    found.sort_by(f64::total_cmp);
    let mid = found[found.len() / 2];
    // two places must agree within half a semitone
    (found.iter().filter(|f| (**f / mid).log2().abs() < 1.0 / 24.0).count() >= 2).then_some(mid)
}
fn period(x: &[f32], shortest: usize) -> Option<f64> {
    let n = x.len() / 2;
    let same: Vec<f64> = (0..n).map(|t| {
        let (mut r, mut m) = (0.0f32, 1e-12f32);
        for (a, b) in x[..n].iter().zip(&x[t..]) {
            r += a * b;
            m += a * a + b * b;
        }
        (2.0 * r / m) as f64
    }).collect();
    // peaks after it first falls below nothing
    let first = same.iter().position(|v| *v < 0.0)?.max(shortest.max(2));
    // a curve through three points finds where a peak really is, and how high
    let peaks: Vec<(f64, f64)> = (first.max(1)..n - 1).filter(|&t| same[t] > 0.0 && same[t] >= same[t - 1] && same[t] > same[t + 1]).map(|t| {
        let (a, b, c) = (same[t - 1], same[t], same[t + 1]);
        let off = 0.5 * (a - c) / (a - 2.0 * b + c);
        (t as f64 + off, b - 0.25 * (a - c) * off)
    }).collect();
    let top = peaks.iter().map(|p| p.1).fold(0.0, f64::max);
    if top < 0.8 { return None }
    peaks.into_iter().find(|p| p.1 > 0.9 * top).map(|p| p.0)
}

/// Converts a part of a recording. It is quick enough to do again each time an end is moved, but not for the audio thread.
pub fn convert(a: &Audio, name: &str, wish: &Wish) -> Result<Converted, String> {
    let all = a.samples.len();
    let at = |s: f64| ((s.max(0.0) * a.rate).round() as usize).min(all);
    let (from, to) = if wish.start == 0.0 && wish.end <= 0.0 { trim(a) } else { (at(wish.start), if wish.end <= 0.0 { all } else { at(wish.end) }) };
    if to < from + 16 { return Err("nothing is left between the ends".into()) }
    let part = &a.samples[from..to];
    let mean = part.iter().sum::<f32>() / part.len() as f32;
    let peak = part.iter().fold(0.0, |m: f32, x| m.max((x - mean).abs()));
    if peak < 1e-5 { return Err("the sound is silent".into()) }
    let found = wish.root.or(a.root).map(|n| (note_hz(n) as f64, true)).or_else(|| pitch(part, a.rate).map(|f| (f, true)));
    let (hz, sure) = found.unwrap_or((note_hz(60.0) as f64, false));
    // the highest rate at which it all fits, but no lower than usual for a long one, whose end is then left out
    let seconds = part.len() as f64 / a.rate;
    let want = wish.rate.unwrap_or((LENGTH as f64 / seconds).max(USUAL)).clamp(RATES.0, RATES.1);
    // whole cycles in a segment. The lowest and highest few notes go beyond the range: their rate is what one cycle, or the most, needs
    let rate_of = |c: u32| SEGMENT as f64 * hz / c as f64;
    let cycles = (1..=CYCLES as u32).filter(|c| rate_of(*c) <= want * 1.0001).min().unwrap_or(CYCLES as u32);
    let rate = rate_of(cycles);
    let speed = a.rate / rate;
    let sinc = Sinc::new(16, 9.0);
    let cut = (1.0 / speed).min(1.0) * 0.96;
    let taken = ((LENGTH as f64 * speed) as usize).min(part.len());
    let mut out = vec![0.0f32; LENGTH];
    for (i, o) in out.iter_mut().enumerate() {
        let p = i as f64 * speed;
        if p >= taken as f64 { break }
        let whole = p as isize;
        // beyond the ends is silence: what is there was cut off on purpose
        [*o] = sinc.read((p - whole as f64) as f32, cut as f32, |k| [usize::try_from(whole + k).ok().and_then(|j| part.get(j)).map_or(0.0, |x| x - mean)]);
    }
    let peak = out.iter().fold(1e-9, |m: f32, x| m.max(x.abs()));
    let end = ((taken as f64 / speed - 1e-6).ceil() as usize).min(LENGTH);
    // a loop that isn't all there is none
    let segment = |s: usize| (s as f64 - from as f64) / speed / SEGMENT as f64;
    // its end moves to a segment's, but not to one that the sound no longer fills
    let looped = a.looped.filter(|l| l.0 >= from && l.1 <= from + taken).map(|(b, e)| (segment(b).round() as usize, (segment(e).round() as usize).min(end / SEGMENT))).filter(|(b, e)| e > b);
    // 3 ms at a cut end, so that it doesn't click; a loop up to there goes on instead
    let fade = ((0.003 * rate) as usize).clamp(4, 256).min(end);
    if looped.is_none_or(|l| l.1 * SEGMENT + fade <= end) {
        for (i, x) in out[end - fade..end].iter_mut().enumerate() { *x *= 1.0 - (i + 1) as f32 / fade as f32 }
    }
    let mut sound = Sound { name: tidy_name(name), cycles: cycles as u8, ..Sound::default() };
    for (to, x) in sound.wave.iter_mut().zip(&out) { *to = code(x / peak) }
    Ok(Converted { sound, rate, root: 69.0 + 12.0 * (hz / 440.0).log2() as f32, sure, taken: (from as f64 / a.rate, (from + taken) as f64 / a.rate), looped: looped.map(|(b, e)| (b, e - b)) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    fn tone(hz: f64, rate: f64, s: f64) -> Audio {
        let one = |t: f64| (1..6).map(|k| (TAU * hz * k as f64 * t).sin() / k as f64).sum::<f64>() * 0.4;
        Audio { rate, samples: (0..(s * rate) as usize).map(|i| one(i as f64 / rate) as f32).collect(), root: None, looped: None }
    }

    #[test]
    fn the_note_is_found() {
        for rate in [22050.0, 44100.0, 48000.0, 96000.0] {
            for hz in [41.2, 110.0, 261.6, 987.8, 1760.0] {
                let a = tone(hz, rate, 0.8);
                let got = pitch(&a.samples, rate).unwrap();
                let cents = 1200.0 * (got / hz).log2();
                assert!(cents.abs() < 6.0, "{hz} at {rate}: {got}, {cents} cents off");
            }
        }
        let mut n = synth_dsp::Noise::new(3);
        assert_eq!(pitch(&(0..40000).map(|_| n.next()).collect::<Vec<_>>(), 44100.0), None);
        assert_eq!(pitch(&[0.0; 40000], 44100.0), None);
    }

    /// Each segment must have whole cycles: then any loop of segments is smooth, and a key plays its own note.
    #[test]
    fn segments_hold_whole_cycles() {
        for hz in [55.0, 220.0, 311.1, 700.0] {
            let c = convert(&tone(hz, 48000.0, 1.0), "Tone 1", &Wish { root: Some(69.0 + 12.0 * (hz / 440.0).log2() as f32), ..Wish::default() }).unwrap();
            assert!((c.rate * c.sound.cycles as f64 / 128.0 / hz - 1.0).abs() < 1e-5);
            assert!(c.rate <= RATES.1 && c.rate > 3000.0, "{}", c.rate);
            let used = (c.taken.1 * c.rate / 128.0) as usize;
            let worst = (2..used.min(120) - 2).map(|s| (0..128).map(|i| (c.sound.wave[s * 128 + i] as i32 - c.sound.wave[s * 128 + 128 + i] as i32).abs()).max().unwrap()).max().unwrap();
            println!("{hz}: {} cycles at {:.0} Hz, segments differ by {worst}", c.sound.cycles, c.rate);
            assert!(worst <= 4, "{hz}: {worst}");
        }
    }

    /// A loop up to the end of the file keeps its level there, and one that the end cuts through is none.
    #[test]
    fn a_loop_at_the_end_has_no_fade_in_it() {
        let mut a = tone(220.0, 44100.0, 1.0);
        a.looped = Some((22050, 44100));
        let c = convert(&a, "loop", &Wish { root: Some(57.0), start: 0.0, end: 1.0, rate: None }).unwrap();
        let (b, n) = c.looped.unwrap();
        let loud = |s: usize| (96..128).map(|i| (c.sound.wave[s * 128 + i] as i32 - 128).abs()).max().unwrap();
        assert!(loud(b + n - 1) * 10 > loud(b + n - 2) * 9, "{} after {}", loud(b + n - 1), loud(b + n - 2));
        // to the last sample, in files of any length, by their ends in seconds as the panel has them or found: kept, and full to its end
        for n in (30_000..30_600).step_by(7) {
            let mut a = tone(220.0, 44100.0, 1.0);
            a.samples.truncate(n);
            a.looped = Some((n / 2, n));
            for end in [0.0, n as f64 / a.rate] {
                let c = convert(&a, "loop", &Wish { root: Some(57.0), start: 0.0, end, rate: None }).unwrap();
                let (b, len) = c.looped.unwrap_or_else(|| panic!("the loop of {n} samples is lost"));
                let last = &c.sound.wave[(b + len - 1) * 128..(b + len) * 128];
                assert!(last.chunks(32).all(|x| x.iter().any(|x| x.abs_diff(128) > 60)), "a gap in the loop of {n} samples");
            }
        }
        // all of a file, which starts at nothing and dies away: also with the ends the panel sends
        let mut a = tone(220.0, 44100.0, 1.0);
        let n = a.samples.len();
        for (i, x) in a.samples.iter_mut().enumerate() { *x *= (-12.0 * i as f32 / n as f32).exp() }
        a.looped = Some((0, n));
        let (from, to) = trim(&a);
        assert_eq!(convert(&a, "all", &Wish { start: from as f64 / a.rate, end: to as f64 / a.rate, ..Wish::default() }).unwrap().looped.unwrap().0, 0);
        let mut a = tone(220.0, 44100.0, 1.0);
        a.looped = Some((13230, 35280));
        assert_eq!(convert(&a, "cut", &Wish { root: Some(57.0), start: 0.0, end: 0.7, rate: None }).unwrap().looped, None);
        assert!(convert(&a, "whole", &Wish { root: Some(57.0), start: 0.0, end: 0.9, rate: None }).unwrap().looped.is_some());
    }

    #[test]
    fn a_part_is_taken_and_a_loop_kept() {
        let mut a = tone(220.0, 44100.0, 3.0);
        let c = convert(&a, "long", &Wish::default()).unwrap();
        assert!(c.sure && (c.root - 57.0).abs() < 0.05 && c.taken.1 < 1.3, "{:?}", c.taken);
        let c = convert(&a, "long", &Wish { rate: Some(5000.0), ..Wish::default() }).unwrap();
        assert!(c.taken.1 > 2.9 && c.rate <= 5001.0);
        let c = convert(&a, "part", &Wish { start: 1.0, end: 1.25, ..Wish::default() }).unwrap();
        assert!((c.taken.0 - 1.0).abs() < 1e-3 && (c.taken.1 - 1.25).abs() < 1e-3);
        a.looped = Some((44100 / 2, 44100));
        let c = convert(&a, "loop", &Wish { rate: Some(14080.0), ..Wish::default() }).unwrap();
        let (s, n) = c.looped.unwrap();
        assert!((s as f64 * 128.0 / c.rate - 0.5).abs() < 0.01 && (n as f64 * 128.0 / c.rate - 0.5).abs() < 0.01);
        assert!(convert(&a, "x", &Wish { start: 9.0, end: 10.0, ..Wish::default() }).is_err());
        assert!(convert(&Audio { samples: vec![0.0; 5000], ..a }, "x", &Wish::default()).is_err());
    }

    /// A tone above what the new rate can hold must be gone, not folded down.
    #[test]
    fn nothing_folds_on_the_way_in() {
        let rate = 48000.0;
        let two = |high: f64| Audio { rate, samples: (0..24000).map(|i| { let t = i as f64 / rate; (0.4 * (TAU * 220.0 * t).sin() + high * (TAU * 11003.0 * t).sin()) as f32 }).collect(), root: Some(57.0), looped: None };
        let wish = Wish { start: 0.01, end: 0.49, rate: Some(14080.0), root: None };
        let (a, b) = (convert(&two(0.0), "a", &wish).unwrap(), convert(&two(0.4), "b", &wish).unwrap());
        // each is as loud as it can be, so they are first made alike
        let part = |c: &Converted| c.sound.wave[200..5200].iter().map(|x| level(*x)).collect::<Vec<_>>();
        let (a, b) = (part(&a), part(&b));
        let by = a.iter().zip(&b).map(|(x, y)| x * y).sum::<f32>() / b.iter().map(|y| y * y).sum::<f32>();
        let off = a.iter().zip(&b).map(|(x, y)| (x - y * by).abs() * 127.0).fold(0.0, f32::max);
        assert!(off < 1.6, "{off} steps");
    }

    #[test]
    fn ten_seconds_convert_quickly() {
        let a = tone(110.0, 96000.0, 10.0);
        let t = std::time::Instant::now();
        convert(&a, "x", &Wish::default()).unwrap();
        println!("{:?}", t.elapsed());
        assert!(t.elapsed().as_millis() < 1000);
    }
}
