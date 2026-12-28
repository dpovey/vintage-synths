//! Sounds as text, for a project's state: a mark, then the eight packed and in base64. An empty text has none.

use super::*;
use miniz_oxide::{deflate::compress_to_vec, inflate::decompress_to_vec_with_limit};

const MARK: &str = "S1:";
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
/// Bytes of a sound that isn't packed.
const EACH: usize = 1 + NAME + 2 + TIMES + TIMES * HARMONICS + LENGTH;

fn to_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let v = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { out.push(if i <= c.len() { LETTERS[(v >> (18 - 6 * i) & 63) as usize] as char } else { '=' }) }
    }
    out
}
fn from_base64(text: &str) -> Option<Vec<u8>> {
    let text = text.trim_end_matches('=').as_bytes();
    if text.len() % 4 == 1 { return None }
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for c in text.chunks(4) {
        let mut v = 0;
        for i in 0..4 { v = v << 6 | match c.get(i) { Some(l) => LETTERS.iter().position(|x| x == l)? as u32, None => 0 } }
        out.extend(&v.to_be_bytes()[1..c.len()]);
    }
    Some(out)
}

pub fn write(all: &[Sound; SLOTS]) -> String {
    let mut raw = Vec::with_capacity(SLOTS * EACH);
    for s in all {
        let name = tidy_name(&s.name);
        raw.push(name.len() as u8);
        raw.extend(name.bytes().chain(std::iter::repeat(0)).take(NAME));
        raw.extend([s.cycles, s.drawn as u8]);
        raw.extend(s.energy);
        raw.extend(s.harmonics.iter().flatten());
        // the difference from the sample before packs better, and is as exact
        let mut was = ZERO;
        raw.extend(s.wave.iter().map(|x| x.wrapping_sub(std::mem::replace(&mut was, *x))));
    }
    format!("{MARK}{}", to_base64(&compress_to_vec(&raw, 8)))
}

/// What `write` wrote, or that it is damaged.
pub fn read(text: &str) -> Result<[Sound; SLOTS], String> {
    let bad = || "the sounds are damaged".to_string();
    let raw = text.strip_prefix(MARK).and_then(from_base64).and_then(|b| decompress_to_vec_with_limit(&b, SLOTS * EACH).ok()).ok_or_else(bad)?;
    if raw.len() != SLOTS * EACH { return Err(bad()) }
    let one = |b: &[u8]| -> Option<Sound> {
        let (head, rest) = b.split_at(1 + NAME + 2);
        let (energy, rest) = rest.split_at(TIMES);
        let (harmonics, wave) = rest.split_at(TIMES * HARMONICS);
        let (n, cycles, drawn) = (head[0] as usize, head[1 + NAME], head[2 + NAME]);
        if n > NAME || !(1..=CYCLES).contains(&cycles) || drawn > 1 { return None }
        let mut s = Sound { name: tidy_name(std::str::from_utf8(&head[1..1 + n]).ok()?), cycles, drawn: drawn == 1, energy: energy.try_into().ok()?, ..Sound::default() };
        for (to, from) in s.harmonics.iter_mut().zip(harmonics.chunks(HARMONICS)) { to.copy_from_slice(from) }
        let mut was = ZERO;
        for (to, d) in s.wave.iter_mut().zip(wave) {
            was = was.wrapping_add(*d);
            *to = was;
        }
        Some(s)
    };
    let all: Option<Vec<Sound>> = raw.chunks(EACH).map(one).collect();
    all.and_then(|v| v.try_into().ok()).ok_or_else(bad)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_full_sounds_come_back_in_200_kb() {
        let mut r = synth_dsp::Noise::new(7);
        // noise is the worst case: nothing in it repeats
        let all: [Sound; SLOTS] = std::array::from_fn(|i| {
            let mut s = Sound { name: format!("NOISE {i}"), cycles: i as u8 + 1, drawn: i % 2 == 0, ..Sound::default() };
            s.wave.iter_mut().for_each(|x| *x = code(r.next()));
            s.harmonics.iter_mut().flatten().chain(&mut s.energy).for_each(|x| *x = code(r.next()));
            s
        });
        let text = write(&all);
        println!("{} bytes of noise, {} of silence", text.len(), write(&std::array::from_fn(|_| Sound::default())).len());
        assert!(text.len() <= 200_000);
        assert!(read(&text).unwrap() == all);
    }

    #[test]
    fn damage_is_refused() {
        let good = write(&std::array::from_fn(|_| factory::make("BREATH").unwrap()));
        assert!(read(&good).is_ok());
        for n in (0..good.len()).step_by(997).chain([1, 2, 3, 4, good.len() - 1]) { assert!(read(&good[..n]).is_err(), "cut at {n}") }
        for t in ["", "S1:", "S2:AAAA", "S1:A", "S1:é", "S1:====", "S1:AAAAAAAA"] { assert!(read(t).is_err(), "{t}") }
        // a stream that would unpack to far more than it may
        assert!(read(&format!("{MARK}{}", to_base64(&compress_to_vec(&vec![0; 50_000_000], 9)))).is_err());
        // any one byte changed: refused, or still sounds of the right shape
        for i in (3..good.len()).step_by(211) {
            let mut b = good.clone().into_bytes();
            b[i] = if b[i] == b'A' { b'B' } else { b'A' };
            if let Ok(all) = read(std::str::from_utf8(&b).unwrap()) { assert!(all.iter().all(|s| (1..=CYCLES).contains(&s.cycles) && s.name.len() <= NAME)) }
        }
    }
}
