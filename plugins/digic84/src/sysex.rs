//! Sound files of the original and its relatives: system-exclusive dumps of one tone, or of several in a row. A dump is the 128 bytes that the synth keeps for a
//! tone, each sent as two half bytes, the lower one first; the later CZ-1 adds a name. A file comes from anywhere, so nothing in it is trusted: framing and sizes
//! must be right for every tone, and values outside a parameter's range are brought into it. There is no checksum.

use crate::voice::scale;

/// An envelope as the panel has it: rates and levels of 0 to 99, the step that holds (0 for none) and the last one, counted from 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Envelope {
    pub rates: [u8; 8],
    pub levels: [u8; 8],
    pub sustain: u8,
    pub end: u8,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Line {
    /// The chip's numbers for the first wave, the second if there is one, and the window.
    pub first: u8,
    pub second: Option<u8>,
    pub window: u8,
    /// Key follow of amplitude and warp, 0 to 9.
    pub follow: [u8; 2],
    /// Amplitude, warp, pitch: the order of the dump.
    pub envelopes: [Envelope; 3],
}
#[derive(Clone, PartialEq, Debug)]
pub struct Tone {
    pub name: String,
    /// 0 line 1, 1 line 2, 2 line 1 twice, 3 both.
    pub select: u8,
    pub octave: i8,
    /// Down if it is `true`; 0 to 60, and notes of 0 to 47.
    pub detune: (bool, u8, u8),
    /// 0 triangle, 1 saw up, 2 saw down, 3 square; then delay, rate and depth, 0 to 99.
    pub vibrato: [u8; 4],
    pub ring: bool,
    /// The pitch follows something: line 1, or noise if `noise` is on too.
    pub pitch: bool,
    pub noise: bool,
    pub mute: bool,
    pub lines: [Line; 2],
}

pub const BYTES: usize = 128;
const NAME: usize = 16;
const MAX_FILE: usize = 1 << 20;
/// As many tones as one of the original's banks holds; a file may have more, up to this.
const MOST: usize = 64;

/// Why a message gave no tone.
enum No {
    /// It is something else, which a file may hold too.
    Tone(&'static str),
    Damaged(&'static str),
}

/// All tones in a file, or none: a bank with one left out would have the others in the wrong places.
pub fn read(file: &[u8]) -> Result<Vec<Tone>, String> {
    if file.len() > MAX_FILE { return Err("too long for a tone file".into()) }
    let (mut tones, mut other) = (Vec::new(), None);
    // a message as long as a tone that isn't one: another maker's, or a tone with a damaged head if the rest of the file is tones
    let mut odd = None;
    let mut rest = file;
    loop {
        let start = rest.iter().position(|b| *b == 0xf0);
        // the end of a message whose start is gone
        if rest[..start.unwrap_or(rest.len())].contains(&0xf7) { odd = odd.or(Some(tones.len() + 1)) }
        let Some(start) = start else { break };
        rest = &rest[start + 1..];
        let end = rest.iter().position(|b| *b >= 0x80);
        let body = &rest[..end.unwrap_or(rest.len())];
        match message(body, end.map(|e| rest[e] == 0xf7)) {
            Ok(_) if tones.len() == MOST => return Err(format!("the file has more than {MOST} tones")),
            Ok(t) => tones.push(t),
            Err(No::Damaged(why)) => return Err(format!("tone {}: {why}", tones.len() + 1)),
            Err(No::Tone(why)) => {
                other = other.or(Some(why));
                if [2 * BYTES, 2 * (BYTES + NAME)].iter().any(|n| (n + 4..=n + 6).contains(&body.len())) { odd = odd.or(Some(tones.len() + 1)) }
            }
        }
        let Some(end) = end else { break };
        rest = &rest[end + (rest[end] != 0xf0) as usize..];
    }
    if tones.is_empty() { return Err(other.unwrap_or("no tone dump in the file").into()) }
    if let Some(n) = odd { return Err(format!("tone {n}: its start is damaged")) }
    for (i, t) in tones.iter_mut().enumerate().filter(|(_, t)| t.name.is_empty()) { t.name = format!("Tone {}", i + 1) }
    Ok(tones)
}

/// `ends` is whether the message ends as it should, or `None` if the file ends first.
fn message(body: &[u8], ends: Option<bool>) -> Result<Tone, No> {
    const NONE: No = No::Tone("no tone dump in the file");
    if ends.is_none() { return Err(No::Damaged("the file is cut short")) }
    let [0x44, 0, 0, channel, data @ ..] = body else { return Err(NONE) };
    if channel >> 4 != 7 { return Err(NONE) }
    // to the synth it starts with 20 and a place, from the synth with 30, and some programs leave that out
    let data = match data {
        [0x20 | 0x21, _, d @ ..] if d.len() >= 2 * BYTES => d,
        [0x30 | 0x31, d @ ..] if d.len() >= 2 * BYTES => d,
        d if d.len() == 2 * BYTES || d.len() == 2 * (BYTES + NAME) => d,
        [0x10 | 0x19 | 0x40..=0x42, ..] => return Err(No::Tone("the file holds something else than tones")),
        _ => return Err(No::Damaged("the dump is not as long as a tone")),
    };
    if ends != Some(true) || data.len() != 2 * BYTES && data.len() != 2 * (BYTES + NAME) { return Err(No::Damaged("the dump is not as long as a tone")) }
    if data.iter().any(|b| *b > 15) { return Err(No::Damaged("the dump is not in half bytes")) }
    let bytes: Vec<u8> = data.chunks_exact(2).map(|p| p[0] | p[1] << 4).collect();
    let (tone, name) = bytes.split_at(BYTES);
    let mut t = unpack(tone);
    let name: String = name.iter().map(|b| if (0x20..0x7f).contains(b) { *b as char } else { ' ' }).collect();
    t.name = name.trim().into();
    Ok(t)
}

/// From what the chip takes back to the panel: the highest value that gives no more than this.
fn back(to: fn(u8) -> u8, byte: u8) -> u8 { (0..=99).rev().find(|v| to(*v) <= byte).unwrap_or(0) }
fn envelope_scales(which: usize) -> [fn(u8) -> u8; 2] {
    [[scale::amp_rate, scale::amp_level], [scale::warp_rate, scale::warp_level], [scale::pitch_rate, scale::pitch_level]][which]
}
/// Where each line's bytes start: its wave word, and then its three envelopes.
const LINE: [usize; 2] = [14, 71];

fn unpack(b: &[u8]) -> Tone {
    let line = |at: usize| {
        let (w, x) = (b[at], b[at + 1]);
        Line {
            first: w >> 5,
            second: (w & 2 != 0).then_some(w >> 2 & 7),
            window: (w & 1) << 2 | x >> 6,
            follow: [b[at + 2].min(9), b[at + 4].min(9)],
            envelopes: std::array::from_fn(|n| {
                let e = &b[at + 6 + 17 * n..][..17];
                let [rate, level] = envelope_scales(n);
                let holds = (0..8).find(|k| e[2 + 2 * k] & 0x80 != 0);
                Envelope {
                    rates: std::array::from_fn(|k| back(rate, e[1 + 2 * k] & 0x7f)),
                    levels: std::array::from_fn(|k| back(level, e[2 + 2 * k] & 0x7f)),
                    sustain: holds.map_or(0, |k| k as u8 + 1),
                    end: e[0].min(7) + 1,
                }
            }),
        }
    };
    let (flags, x) = (b[0], b[LINE[0] + 1]);
    // the fine detune skips three of 64 steps
    let fine = b[2] >> 2;
    Tone {
        name: String::new(),
        select: flags & 3,
        octave: if flags & 4 != 0 { 1 } else if flags & 8 != 0 { -1 } else { 0 },
        detune: (b[1] & 1 != 0, (0..=60).rev().find(|f| skipping(*f) <= fine).unwrap_or(0), b[3].min(47)),
        vibrato: [match b[4] { 4 => 1, 0x20 => 2, 2 => 3, _ => 0 }, b[5].min(99), b[8].min(99), b[11].min(99)],
        ring: x & 0x20 != 0,
        pitch: x & 0x10 != 0,
        noise: x & 8 != 0,
        mute: x & 4 != 0,
        lines: LINE.map(line),
    }
}
/// 0 to 60 as the original keeps it, in 1/64 semitone.
pub fn skipping(fine: u8) -> u8 { fine + (fine.saturating_sub(1) / 15).min(3) }

fn pack(t: &Tone) -> [u8; BYTES] {
    let mut b = [0; BYTES];
    b[0] = t.select & 3 | match t.octave { 1 => 4, -1 => 8, _ => 0 };
    (b[1], b[2], b[3]) = (t.detune.0 as u8, skipping(t.detune.1) << 2, t.detune.2);
    let [wave, delay, rate, depth] = t.vibrato;
    b[4] = [8, 4, 0x20, 2][wave.min(3) as usize];
    for (at, v, word) in [
        (5, delay, scale::doubling(delay as i32)), (8, rate, scale::doubling(rate as i32 + 1) << 5),
        (11, depth, if depth >= 99 { 0x300 } else { scale::doubling(depth as i32 + 1) }),
    ] { (b[at], b[at + 1], b[at + 2]) = (v, word as u8, (word >> 8) as u8) }
    for (n, (at, l)) in LINE.into_iter().zip(&t.lines).enumerate() {
        b[at] = l.first << 5 | l.second.map_or(0, |s| s << 2 | 2) | l.window >> 2;
        // the modulation stands with the first line only
        b[at + 1] = l.window << 6 | if n == 0 { (t.ring as u8) << 5 | (t.pitch as u8) << 4 | (t.noise as u8) << 3 | (t.mute as u8) << 2 } else { 0 };
        let follow = l.follow.map(|f| f.min(9));
        (b[at + 2], b[at + 3]) = (follow[0], scale::AMP_FOLLOW[follow[0] as usize]);
        (b[at + 4], b[at + 5]) = (follow[1], scale::WARP_FOLLOW[follow[1] as usize]);
        for (which, e) in l.envelopes.iter().enumerate() {
            let to = &mut b[at + 6 + 17 * which..][..17];
            let [rate, level] = envelope_scales(which);
            to[0] = e.end.clamp(1, 8) - 1;
            for k in 0..8 {
                let falls = k > 0 && e.levels[k] < e.levels[k - 1];
                to[1 + 2 * k] = rate(e.rates[k]) | (falls as u8) << 7;
                to[2 + 2 * k] = level(e.levels[k]) | ((k + 1 == e.sustain as usize) as u8) << 7;
            }
        }
    }
    b
}

/// One tone for the original's edit buffer, or several for its places in turn.
pub fn write(tones: &[Tone]) -> Vec<u8> {
    tones.iter().enumerate().flat_map(|(i, t)| {
        let place = if tones.len() == 1 { 0x60 } else { 0x20 | (i & 15) as u8 };
        let data = pack(t).into_iter().flat_map(|b| [b & 15, b >> 4]);
        [0xf0, 0x44, 0, 0, 0x70, 0x20, place].into_iter().chain(data).chain([0xf7]).collect::<Vec<_>>()
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn random(seed: u32) -> impl FnMut(u32) -> u8 {
        let mut z = seed;
        move |n| { z = z.wrapping_mul(1664525).wrapping_add(1013904223); ((z >> 16) % n) as u8 }
    }
    fn tone(seed: u32) -> Tone {
        let mut r = random(seed);
        let mut line = || Line {
            first: r(8), second: if r(2) == 0 { None } else { Some(r(8)) }, window: r(8), follow: [r(10), r(10)],
            envelopes: std::array::from_fn(|_| Envelope { rates: std::array::from_fn(|_| r(100)), levels: std::array::from_fn(|_| r(100)), sustain: r(9), end: 1 + r(8) }),
        };
        let lines = [line(), line()];
        Tone {
            name: "Tone 1".into(), select: r(4), octave: r(3) as i8 - 1, detune: (r(2) == 1, r(61), r(48)), vibrato: [r(4), r(100), r(100), r(100)],
            ring: r(2) == 1, pitch: r(2) == 1, noise: r(2) == 1, mute: r(2) == 1, lines,
        }
    }

    #[test]
    fn a_tone_comes_back_as_it_was_written() {
        for seed in 0..300 {
            let t = tone(seed);
            let file = write(std::slice::from_ref(&t));
            assert_eq!(file.len(), 264);
            assert_eq!(read(&file), Ok(vec![t]));
        }
        let all: Vec<Tone> = (0..16).map(|i| Tone { name: format!("Tone {}", i + 1), ..tone(i) }).collect();
        assert_eq!(read(&write(&all)), Ok(all));
    }

    #[test]
    fn the_layout_is_the_published_one() {
        let mut t = tone(1);
        (t.select, t.octave, t.detune, t.vibrato) = (3, -1, (true, 60, 13), [2, 31, 99, 99]);
        (t.ring, t.pitch, t.noise, t.mute) = (false, true, true, false);
        (t.lines[0].first, t.lines[0].second, t.lines[0].window, t.lines[0].follow) = (4, Some(6), 3, [9, 9]);
        t.lines[0].envelopes[0] = Envelope { rates: [99, 50, 0, 0, 0, 0, 0, 99], levels: [99, 1, 0, 0, 0, 0, 0, 0], sustain: 2, end: 8 };
        t.lines[1].envelopes[2] = Envelope { rates: [99; 8], levels: [66, 63, 64, 99, 0, 0, 0, 0], sustain: 0, end: 3 };
        let b = pack(&t);
        assert_eq!(b[..5], [0b1011, 1, 252, 13, 0x20]);
        assert_eq!((b[14], b[15]), (0b100_110_1_0, 0b11_0_11_0_00));
        assert_eq!(b[16..20], [9, 95, 9, 255]);
        assert_eq!(b[20..25], [7, 119, 127, 0x80 | 60, 0x80 | 29]);
        assert_eq!(b[36], 0);
        assert_eq!((b[111], &b[112..120]), (2, [127, 70, 0xff, 63, 127, 68, 127, 103].as_slice()));
        // 5 and 99 in the file are the vibrato's panel values; the words after them are for the processor
        assert_eq!((b[5], b[8], b[11], b[12], b[13]), (31, 99, 99, 0, 3));
    }

    #[test]
    fn a_dump_with_a_name_and_one_from_the_synth_are_read() {
        let t = tone(7);
        let file = write(std::slice::from_ref(&t));
        let half = |s: &[u8]| s.iter().flat_map(|b| [b & 15, b >> 4]).collect::<Vec<_>>();
        let mut named = file[..263].to_vec();
        named.extend(half(b"  GLASS\x07HARP    "));
        named.push(0xf7);
        assert_eq!(read(&named).unwrap()[0].name, "GLASS HARP");
        for head in [vec![0x30], vec![]] {
            let mut f = vec![0xf0, 0x44, 0, 0, 0x73];
            f.extend(head);
            f.extend(&file[7..]);
            assert_eq!(read(&f), Ok(vec![t.clone()]));
        }
        // after another maker's message
        let mut f = vec![0xf0, 0x43, 0, 9, 0xf7];
        f.extend(&file);
        assert_eq!(read(&f), Ok(vec![t]));
    }

    #[test]
    fn broken_files_are_refused() {
        let good = write(&[tone(1)]);
        let refused = |f: &[u8], why: &str| {
            let e = read(f).expect_err(why);
            assert!(e.contains(why), "{e} / {why}");
        };
        refused(&[], "no tone dump");
        refused(b"RIFF....WAVE", "no tone dump");
        refused(&[0xf0], "cut short");
        refused(&good[..263], "cut short");
        refused(&good[..100], "cut short");
        refused(&vec![0; MAX_FILE + 1], "too long");
        let change = |at: usize, to: u8| { let mut f = good.clone(); f[at] = to; f };
        refused(&change(1, 0x43), "no tone dump");
        refused(&change(4, 0x20), "no tone dump");
        refused(&change(100, 0x7f), "half bytes");
        refused(&change(100, 0x90), "not as long");
        refused(&change(100, 0xf7), "not as long");
        refused(&[0xf0, 0x44, 0, 0, 0x70, 0x40, 5, 0xf7], "something else");
        let mut f = good;
        f.insert(50, 0);
        refused(&f, "not as long");
    }

    /// Part of a bank would put its tones in other places than they had, so it is all or nothing, and the message says where to look.
    #[test]
    fn a_damaged_bank_is_refused_whole() {
        let bank = write(&(0..16).map(tone).collect::<Vec<_>>());
        let one = bank.len() / 16;
        let refused = |f: &[u8], n: usize| {
            let e = read(f).expect_err("damaged");
            assert!(e.contains(&format!("tone {n}")), "{e} / {n}");
        };
        for n in 1..16 {
            for cut in [1, 5, 6, 7, 100, one - 1] { refused(&bank[..one * n + cut], n + 1) }
        }
        assert_eq!(read(&bank[..one * 5]).map(|t| t.len()), Ok(5));
        // one wrong byte, anywhere in a tone: its frame, its head, its half bytes, its end
        for n in [0, 5, 15] {
            for (at, to) in [(0, 0x70), (1, 0x43), (2, 1), (4, 0x10), (100, 0x7f), (100, 0x90), (100, 0xf7), (100, 0xf0), (one - 1, 0), (one - 1, 0xf0)] {
                let mut f = bank.clone();
                f[one * n + at] = to;
                refused(&f, n + 1);
            }
        }
        let mut f = bank.clone();
        f.remove(one * 3 + 50);
        refused(&f, 4);
        // what else a file may hold: other messages before, between and after, and the zeros that fill up a block
        let mut f = vec![0xf0, 0x43, 0, 9, 0xf7];
        f.extend(&bank[..one]);
        f.extend([0xf0, 0x7e, 0x7f, 6, 1, 0xf7]);
        f.extend(&bank[one..]);
        f.extend([0; 100]);
        assert_eq!(read(&f).map(|t| t.len()), Ok(16));
        let many: Vec<u8> = (0..5).flat_map(|_| bank.clone()).collect();
        assert!(read(&many).unwrap_err().contains("64"));
    }

    #[test]
    fn any_bytes_give_values_in_range_and_no_panic() {
        let mut r = random(5);
        for _ in 0..2000 {
            let mut f = write(&[tone(3)]);
            for b in &mut f[7..263] { *b = r(16) }
            let t = &read(&f).unwrap()[0];
            assert!(t.detune.1 <= 60 && t.detune.2 < 48 && t.vibrato.iter().all(|v| *v < 100));
            for l in &t.lines {
                assert!(l.follow.iter().all(|f| *f < 10));
                for e in &l.envelopes { assert!(e.rates.iter().chain(&e.levels).all(|v| *v < 100) && e.sustain < 9 && (1..9).contains(&e.end)) }
            }
            let at = r(255) as usize;
            f[at] = 16 * r(16) + r(16);
            let _ = read(&f);
            f.truncate(at);
            let _ = read(&f);
        }
    }
}
