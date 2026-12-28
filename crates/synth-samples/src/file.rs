//! Reads WAV and AIFF or AIFC files: whole numbers of 8 to 32 bits and floating point of 32 and 64, any usual rate, mixed to mono. Written from
//! the formats' published descriptions. What is damaged, packed or too large is refused with a text for the display.

/// Largest file, in bytes.
pub const LONGEST: u64 = 64 << 20;
/// Seconds that are kept: a sound of the original lasts a few at most.
pub const KEPT_S: f64 = 30.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Audio {
    pub rate: f64,
    pub samples: Vec<f32>,
    /// The MIDI note it was played at, if the file says.
    pub root: Option<f32>,
    /// A loop's first sample and the one after its last.
    pub looped: Option<(usize, usize)>,
}

#[derive(Clone, Copy)]
enum Form {
    /// Bytes of a sample, and whether 8 bits have their zero in the middle.
    Whole(usize, bool),
    Real(usize),
}
struct Shape {
    channels: usize,
    rate: f64,
    form: Form,
    little: bool,
}

const CUT: &str = "the file is cut short";
const PACKED: &str = "the file is packed: only plain PCM is read";

fn u16_at(b: &[u8], i: usize, little: bool) -> Option<u16> {
    let b = b.get(i..i + 2)?.try_into().ok()?;
    Some(if little { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) })
}
fn u32_at(b: &[u8], i: usize, little: bool) -> Option<u32> {
    let b = b.get(i..i + 4)?.try_into().ok()?;
    Some(if little { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) })
}
/// The 80-bit number of an AIFF's rate.
fn extended(b: &[u8]) -> Option<f64> {
    let (e, m) = (u16_at(b, 0, false)?, u64::from_be_bytes(b.get(2..10)?.try_into().ok()?));
    (e >> 15 == 0).then(|| m as f64 * 2f64.powi(e as i32 - 16383 - 63))
}

/// (name, contents) of each part, in order. The last may be longer than the file only if it is sound of unknown length. What comes after the sound may
/// be damaged: it is then left out.
fn parts(b: &[u8], little: bool) -> Result<Vec<([u8; 4], &[u8])>, String> {
    fn whole(all: &[([u8; 4], &[u8])]) -> bool {
        let has = |n: &[u8; 4]| all.iter().any(|p| p.0 == *n);
        has(b"fmt ") && has(b"data") || has(b"COMM") && has(b"SSND")
    }
    let mut all = Vec::new();
    let mut at = 12;
    while at + 8 <= b.len() {
        let name: [u8; 4] = b[at..at + 4].try_into().unwrap();
        let size = u32_at(b, at + 4, little).unwrap() as usize;
        let rest = &b[at + 8..];
        // a program that streams its sound can't know the length beforehand
        let open = &name == b"data" && (size >= 0x7fff_f000 && size > rest.len() || size == 0 && !(rest.len() >= 8 && rest[..4].iter().all(|c| c.is_ascii_graphic() || *c == b' ') && u32_at(rest, 4, little).is_some_and(|n| n as usize <= rest.len() - 8)));
        let size = if open { rest.len() } else { size };
        if size > rest.len() { return if whole(&all) { Ok(all) } else { Err(CUT.into()) } }
        all.push((name, &rest[..size]));
        at += 8 + size + size % 2;
    }
    Ok(all)
}

fn unpack(data: &[u8], s: &Shape) -> Result<Vec<f32>, String> {
    if !(1..=64).contains(&s.channels) { return Err("the file has no channels, or too many".into()) }
    if !(1000.0..=768_000.0).contains(&s.rate) { return Err("the file's sampling rate makes no sense".into()) }
    let size = match s.form { Form::Whole(n, _) | Form::Real(n) => n };
    let frames = (data.len() / (size * s.channels)).min((KEPT_S * s.rate) as usize);
    if frames == 0 { return Err("the file has no sound in it".into()) }
    let one = |b: &[u8]| -> f64 {
        // the most significant byte first
        let mut v = [0; 8];
        for (i, to) in v[..size].iter_mut().enumerate() { *to = b[if s.little { size - 1 - i } else { i }] }
        match s.form {
            Form::Whole(1, true) => v[0] as f64 / 128.0 - 1.0,
            Form::Whole(..) => i32::from_be_bytes(v[..4].try_into().unwrap()) as f64 / 2f64.powi(31),
            Form::Real(4) => f32::from_be_bytes(v[..4].try_into().unwrap()) as f64,
            Form::Real(_) => f64::from_be_bytes(v),
        }
    };
    let out: Vec<f32> = data.chunks_exact(size * s.channels).take(frames).map(|f| {
        (f.chunks_exact(size).map(one).sum::<f64>() / s.channels as f64) as f32
    }).collect();
    if out.iter().any(|x| !x.is_finite() || x.abs() > 1e6) { return Err("the file has samples that aren't numbers".into()) }
    Ok(out)
}

fn wav(b: &[u8]) -> Result<Audio, String> {
    let parts = parts(b, true)?;
    let find = |n: &[u8; 4]| parts.iter().find(|p| p.0 == *n).map(|p| p.1);
    let f = find(b"fmt ").filter(|f| f.len() >= 16).ok_or("the file doesn't say what is in it")?;
    let word = |i| u16_at(f, i, true).unwrap_or(0);
    let (mut tag, bits) = (word(0), word(14) as usize);
    // WAVE_FORMAT_EXTENSIBLE has the real one in the first bytes of its GUID
    if tag == 0xfffe { tag = u16_at(f, 24, true).ok_or(CUT)? }
    let form = match (tag, bits) {
        (1, 8) => Form::Whole(1, true),
        (1, 16 | 24 | 32) => Form::Whole(bits / 8, false),
        // 12 and 20 bits come at the top of 16 and 24
        (1, 9..=31) => Form::Whole(bits.div_ceil(8), false),
        (3, 32 | 64) => Form::Real(bits / 8),
        (1 | 3, _) => return Err(format!("{bits}-bit samples aren't read")),
        _ => return Err(PACKED.into()),
    };
    let shape = Shape { channels: word(2) as usize, rate: u32_at(f, 4, true).unwrap_or(0) as f64, form, little: true };
    let samples = unpack(find(b"data").ok_or("the file has no sound in it")?, &shape)?;
    let smpl = find(b"smpl");
    let at = |i| smpl.and_then(|s| u32_at(s, i, true));
    let root = at(12).filter(|n| *n < 128).map(|n| n as f32 + at(16).unwrap_or(0) as f32 / 2f32.powi(32));
    // type 0 goes forward; the end is played
    let looped = at(28).filter(|n| *n > 0).and_then(|_| Some((at(40)? , at(44)? as usize, at(48)? as usize + 1))).filter(|l| l.0 == 0).map(|l| (l.1, l.2));
    Ok(Audio { rate: shape.rate, looped: looped.filter(|l| l.0 < l.1 && l.1 <= samples.len()), samples, root })
}

fn aiff(b: &[u8]) -> Result<Audio, String> {
    let parts = parts(b, false)?;
    let find = |n: &[u8; 4]| parts.iter().find(|p| p.0 == *n).map(|p| p.1);
    let c = find(b"COMM").filter(|c| c.len() >= 18).ok_or("the file doesn't say what is in it")?;
    let bits = u16_at(c, 6, false).unwrap_or(0) as usize;
    let packing: &[u8] = if b[8..12] == *b"AIFC" { c.get(18..22).ok_or(CUT)? } else { b"NONE" };
    let whole = || if (1..=32).contains(&bits) { Ok(Form::Whole(bits.div_ceil(8), false)) } else { Err(format!("{bits}-bit samples aren't read")) };
    let (form, little) = match packing {
        b"NONE" | b"twos" => (whole()?, false),
        b"sowt" => (whole()?, true),
        b"fl32" | b"FL32" => (Form::Real(4), false),
        b"fl64" | b"FL64" => (Form::Real(8), false),
        _ => return Err(PACKED.into()),
    };
    let shape = Shape { channels: u16_at(c, 0, false).unwrap_or(0) as usize, rate: extended(&c[8..18]).unwrap_or(0.0), form, little };
    let s = find(b"SSND").filter(|s| s.len() >= 8).ok_or("the file has no sound in it")?;
    let from = 8 + u32_at(s, 0, false).unwrap_or(0) as usize;
    let samples = unpack(s.get(from..).ok_or(CUT)?, &shape)?;
    let inst = find(b"INST").filter(|i| i.len() >= 20);
    let root = inst.filter(|i| i[0] < 128).map(|i| i[0] as f32 - i[1] as i8 as f32 / 100.0);
    let mark = |id: u16| -> Option<usize> {
        let m = find(b"MARK")?;
        let mut at = 2;
        for _ in 0..u16_at(m, 0, false)? {
            if u16_at(m, at, false)? == id { return Some(u32_at(m, at + 2, false)? as usize) }
            let n = *m.get(at + 6)? as usize + 1;
            at += 6 + n + n % 2;
        }
        None
    };
    let looped = inst.filter(|i| u16_at(i, 8, false) == Some(1)).and_then(|i| Some((mark(u16_at(i, 10, false)?)?, mark(u16_at(i, 12, false)?)?)));
    Ok(Audio { rate: shape.rate, looped: looped.filter(|l| l.0 < l.1 && l.1 <= samples.len()), samples, root })
}

/// Reads a file's bytes, or says what is wrong with it.
pub fn read(b: &[u8]) -> Result<Audio, String> {
    if b.len() as u64 > LONGEST { return Err(format!("the file is larger than {} MB", LONGEST >> 20)) }
    match (b.get(..4), b.get(8..12)) {
        (Some(b"RIFF"), Some(b"WAVE")) => wav(b),
        (Some(b"FORM"), Some(b"AIFF" | b"AIFC")) => aiff(b),
        (Some(b"RF64" | b"RIFX" | b"caff"), _) => Err("only WAV and AIFF files are read".into()),
        _ => Err("not a WAV or AIFF file".into()),
    }
}

/// From the disk; not for the audio thread.
pub fn open(path: &std::path::Path) -> Result<Audio, String> {
    use std::io::Read;
    let f = std::fs::File::open(path).map_err(|_| "can't open the file")?;
    if !f.metadata().is_ok_and(|m| m.is_file()) { return Err("not a file".into()) }
    let mut b = Vec::new();
    f.take(LONGEST + 1).read_to_end(&mut b).map_err(|_| "can't read the file")?;
    read(&b)
}

/// For tests of this crate and others.
pub mod write {
    /// A WAV of 16 bits.
    pub fn wav16(rate: u32, channels: u16, samples: &[f32]) -> Vec<u8> {
        let data: Vec<u8> = samples.iter().flat_map(|x| ((x * 32767.0).round() as i16).to_le_bytes()).collect();
        wav(rate, channels, 1, 16, &data, &[])
    }
    pub fn wav(rate: u32, channels: u16, tag: u16, bits: u16, data: &[u8], more: &[u8]) -> Vec<u8> {
        let mut b = b"RIFF____WAVEfmt \x10\0\0\0".to_vec();
        b.extend(tag.to_le_bytes());
        b.extend(channels.to_le_bytes());
        b.extend(rate.to_le_bytes());
        b.extend((rate * channels as u32 * bits as u32 / 8).to_le_bytes());
        b.extend((channels * bits / 8).to_le_bytes());
        b.extend(bits.to_le_bytes());
        b.extend(more);
        b.extend(b"data");
        b.extend((data.len() as u32).to_le_bytes());
        b.extend(data);
        if data.len() % 2 == 1 { b.push(0) }
        let n = b.len() as u32 - 8;
        b[4..8].copy_from_slice(&n.to_le_bytes());
        b
    }
}

#[cfg(test)]
mod tests {
    use super::{write::{wav, wav16}, PACKED, Audio, read};

    fn tone(n: usize, rate: f64) -> Vec<f64> {
        (0..n).map(|i| 0.7 * (std::f64::consts::TAU * 440.0 * i as f64 / rate).sin()).collect()
    }
    fn near(a: &Audio, to: &[f64], error: f64) {
        assert_eq!(a.samples.len(), to.len());
        for (x, y) in a.samples.iter().zip(to) { assert!((*x as f64 - y).abs() <= error, "{x} {y}") }
    }
    fn aiff(kind: &[u8; 4], packing: &[u8], channels: u16, bits: u16, rate: u32, data: &[u8], more: &[u8]) -> Vec<u8> {
        let mut b = b"FORM____".to_vec();
        b.extend(kind);
        b.extend(b"COMM");
        b.extend((18 + packing.len() as u32).to_be_bytes());
        b.extend(channels.to_be_bytes());
        b.extend((data.len() as u32 / (channels as u32 * bits as u32 / 8)).to_be_bytes());
        b.extend(bits.to_be_bytes());
        let e = rate.ilog2();
        b.extend((16383 + e as u16).to_be_bytes());
        b.extend(((rate as u64) << (63 - e)).to_be_bytes());
        b.extend(packing);
        b.extend(more);
        b.extend(b"SSND");
        b.extend((8 + data.len() as u32).to_be_bytes());
        b.extend([0; 8]);
        b.extend(data);
        b
    }

    #[test]
    fn every_depth_and_rate_of_wav() {
        for rate in [8000, 11025, 22050, 32000, 44100, 48000, 88200, 96000, 192000] {
            let t = tone(1000, rate as f64);
            let whole = |bits: u32| t.iter().flat_map(|x| (((x * (2f64.powi(bits as i32 - 1) - 1.0)).round() as i32) << (32 - bits)).to_le_bytes()[4 - bits as usize / 8..].to_vec()).collect::<Vec<u8>>();
            for bits in [16, 24, 32] {
                let a = read(&wav(rate, 1, 1, bits, &whole(bits as u32), &[])).unwrap();
                assert_eq!(a.rate, rate as f64);
                near(&a, &t, 2f64.powi(1 - bits as i32).max(1e-7) * 1.6);
            }
            near(&read(&wav(rate, 1, 1, 8, &t.iter().map(|x| (128.0 + x * 127.0).round() as u8).collect::<Vec<_>>(), &[])).unwrap(), &t, 0.01);
            near(&read(&wav(rate, 1, 3, 32, &t.iter().flat_map(|x| (*x as f32).to_le_bytes()).collect::<Vec<_>>(), &[])).unwrap(), &t, 1e-6);
            near(&read(&wav(rate, 1, 3, 64, &t.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>(), &[])).unwrap(), &t, 1e-6);
        }
    }

    #[test]
    fn aiff_and_its_kin() {
        let t = tone(500, 44100.0);
        let big: Vec<u8> = t.iter().flat_map(|x| ((x * 32767.0).round() as i16).to_be_bytes()).collect();
        let little: Vec<u8> = t.iter().flat_map(|x| ((x * 32767.0).round() as i16).to_le_bytes()).collect();
        let real: Vec<u8> = t.iter().flat_map(|x| (*x as f32).to_be_bytes()).collect();
        for b in [aiff(b"AIFF", b"", 1, 16, 44100, &big, &[]), aiff(b"AIFC", b"NONE\0\0", 1, 16, 44100, &big, &[]), aiff(b"AIFC", b"sowt\0\0", 1, 16, 44100, &little, &[]), aiff(b"AIFC", b"fl32\0\0", 1, 32, 44100, &real, &[])] {
            let a = read(&b).unwrap();
            assert_eq!(a.rate, 44100.0);
            near(&a, &t, 1e-4);
        }
        assert_eq!(read(&aiff(b"AIFC", b"ima4\0\0", 1, 16, 44100, &big, &[])).unwrap_err(), PACKED);
        // a loop between two marks, played at A3 and 20 cents flat
        let mut more = b"MARK\0\0\0\x12\0\x02\0\x01\0\0\0\x0a\x01a\0\x02\0\0\0\xc8\x01b".to_vec();
        more.extend(b"INST\0\0\0\x14\x39\x14\0\x7f\0\x7f\0\0\0\x01\0\x01\0\x02\0\0\0\0\0\0");
        let a = read(&aiff(b"AIFF", b"", 1, 16, 44100, &big, &more)).unwrap();
        assert_eq!(a.looped, Some((10, 200)));
        assert!((a.root.unwrap() - 56.8).abs() < 1e-4);
    }

    #[test]
    fn channels_are_mixed_and_the_loop_is_found() {
        let mut more = b"smpl\x3c\0\0\0".to_vec();
        let mut words = [0u32; 15];
        (words[3], words[7], words[11], words[12]) = (60, 1, 100, 299);
        // the first word of the loop is its name, the second its type
        (words[9], words[10], words[11], words[12]) = (0, 0, 100, 299);
        more.extend(words.iter().flat_map(|w| w.to_le_bytes()));
        let both: Vec<u8> = (0..400).flat_map(|_| [16384i16, -8192]).flat_map(|x| x.to_le_bytes()).collect();
        let a = read(&wav(44100, 2, 1, 16, &both, &more)).unwrap();
        assert_eq!((a.samples.len(), a.samples[7], a.root, a.looped), (400, 0.125, Some(60.0), Some((100, 300))));
    }

    /// What comes after the sound doesn't spoil it, and an empty sound isn't what comes after it.
    #[test]
    fn an_untidy_tail_is_left_out() {
        let t = tone(400, 44100.0);
        let data: Vec<u8> = t.iter().flat_map(|x| ((x * 32767.0).round() as i16).to_le_bytes()).collect();
        let good = wav(44100, 1, 1, 16, &data, &[]);
        for tail in [&b"TAG some loose words"[..], b"LIST\xff\0\0\0INFO", b"\0\0\0"] {
            near(&read(&[&good, tail].concat()).unwrap(), &t, 1e-4);
        }
        // the length a program writes before it knows it
        let mut open = good.clone();
        let at = open.windows(4).position(|w| w == b"data").unwrap() + 4;
        for n in [0u32, u32::MAX, 0x7fff_f000] {
            open[at..at + 4].copy_from_slice(&n.to_le_bytes());
            near(&read(&open).unwrap(), &t, 1e-4);
        }
        let empty = [&wav(44100, 1, 1, 16, &[], &[])[..], b"LIST\x0c\0\0\0INFOabcdefgh"].concat();
        assert!(read(&empty).is_err());
    }

    #[test]
    fn damaged_files_are_refused() {
        let good = wav16(44100, 1, &[0.5; 64]);
        assert!(read(&good).is_ok());
        for n in 0..good.len() { assert!(read(&good[..n]).is_err(), "cut at {n}") }
        for (b, why) in [
            (wav(44100, 1, 2, 4, &[0; 64], &[]), PACKED), (wav(44100, 1, 1, 7, &[0; 64], &[]), "7-bit"), (wav(0, 1, 1, 16, &[0; 64], &[]), "rate"),
            (wav(44100, 0, 1, 16, &[0; 64], &[]), "channels"), (wav(44100, 1, 1, 16, &[], &[]), "no sound"),
            (wav(44100, 1, 3, 32, &f32::NAN.to_le_bytes(), &[]), "numbers"), (b"MThd0000MTrk".to_vec(), "not a WAV"), (Vec::new(), "not a WAV"),
        ] {
            let e = read(&b).unwrap_err();
            assert!(e.contains(why), "{e}");
        }
        // any byte of the head changed: an answer, never a fall
        for i in 0..44 { for v in [0, 1, 0x7f, 0xff] { let mut b = good.clone(); b[i] = v; let _ = read(&b); } }
        let a = aiff(b"AIFF", b"", 1, 16, 44100, &[1; 64], &[]);
        for i in 0..a.len() { for v in [0, 0x7f, 0xff] { let mut b = a.clone(); b[i] = v; let _ = read(&b); } }
        for n in 0..a.len() { assert!(read(&a[..n]).is_err()) }
        // a long one is kept to its first part
        assert_eq!(read(&wav(8000, 1, 1, 8, &vec![128; 400_000], &[])).unwrap().samples.len(), 240_000);
    }
}
