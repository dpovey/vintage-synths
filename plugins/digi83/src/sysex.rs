//! Patch files of the original and of everything that speaks its format: system-exclusive dumps of one voice or of a
//! cartridge's 32. A file comes from anywhere, so nothing in it is trusted: framing, sizes and checksums must be right,
//! and values outside a parameter's range are brought into it.

/// One voice: the parameter bytes in the order of a single dump, without the name.
#[derive(Clone, PartialEq, Debug)]
pub struct Voice {
    pub name: String,
    pub values: [u8; COUNT],
}

pub const COUNT: usize = 145;
pub const BANK: usize = 32;
/// Bytes of a single voice, and of one packed in a bank.
const SINGLE: usize = 155;
const PACKED: usize = 128;
/// No file with voices worth reading is longer; many dumps in a row still fit.
const MAX_FILE: usize = 1 << 20;

/// The highest value of each byte: 21 for each operator, the sixth first, then what they share.
pub const HIGHEST: [u8; COUNT] = {
    let operator = [99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 3, 3, 7, 3, 7, 99, 1, 31, 99, 14];
    let common = [99, 99, 99, 99, 99, 99, 99, 99, 31, 7, 1, 99, 99, 99, 99, 1, 5, 7, 48];
    let mut all = [0; COUNT];
    let mut i = 0;
    while i < COUNT {
        all[i] = if i < 126 { operator[i % 21] } else { common[i - 126] };
        i += 1;
    }
    all
};

/// What a file held.
#[derive(Debug, PartialEq)]
pub enum File {
    Bank(Vec<Voice>),
    Single(Box<Voice>),
}

/// Reads the first bank in a file, or if there is none its first voice.
pub fn read(file: &[u8]) -> Result<File, String> {
    if file.len() > MAX_FILE { return Err("too long for a voice file".into()) }
    let (mut single, mut wrong) = (None, None);
    let mut rest = file;
    while let Some(start) = rest.iter().position(|b| *b == 0xf0) {
        rest = &rest[start + 1..];
        // a message ends with F7; any other byte above 7F means it was cut short
        let Some(end) = rest.iter().position(|b| *b >= 0x80) else {
            wrong = wrong.or(Some("the file is cut short"));
            break;
        };
        let (body, whole) = (&rest[..end], rest[end] == 0xf7);
        rest = &rest[end..];
        match message(body, whole) {
            Ok(File::Bank(b)) => return Ok(File::Bank(b)),
            Ok(s) => single = single.or(Some(s)),
            Err(e) => wrong = wrong.or(Some(e)),
        }
    }
    single.ok_or_else(|| wrong.unwrap_or("no voice dump in the file").into())
}

fn message(body: &[u8], whole: bool) -> Result<File, &'static str> {
    let [0x43, channel, format, high, low, data @ ..] = body else { return Err("no voice dump in the file") };
    let size = (*high as usize) << 7 | *low as usize;
    match (channel >> 4, format) {
        (0, 0) if size == SINGLE => {}
        (0, 9) if size == BANK * PACKED => {}
        (0, 0 | 9) => return Err("the dump gives a wrong size"),
        _ => return Err("the file holds something else than voices"),
    }
    if !whole || data.len() != size + 1 { return Err("the dump is not as long as it says") }
    let (data, sum) = (&data[..size], data[size]);
    if checksum(data) != sum { return Err("the checksum is wrong") }
    Ok(if size == SINGLE {
        let (values, name) = data.split_at(COUNT);
        File::Single(Box::new(voice(std::array::from_fn(|i| values[i]), name)))
    } else {
        File::Bank(data.chunks_exact(PACKED).map(unpack).collect())
    })
}

/// It and the data's bytes add up to a multiple of 128.
fn checksum(data: &[u8]) -> u8 {
    data.iter().fold(0u8, |s, b| s.wrapping_add(*b)).wrapping_neg() & 0x7f
}

fn voice(mut values: [u8; COUNT], name: &[u8]) -> Voice {
    for (v, top) in values.iter_mut().zip(HIGHEST) { *v = (*v).min(top) }
    let name: String = name.iter().map(|b| if (0x20..0x7f).contains(b) { *b as char } else { ' ' }).collect();
    Voice { name: name.trim().into(), values }
}

fn unpack(p: &[u8]) -> Voice {
    let mut v = [0; COUNT];
    for n in 0..6 {
        let (from, to) = (&p[17 * n..], &mut v[21 * n..]);
        to[..11].copy_from_slice(&from[..11]);
        to[11..21].copy_from_slice(&[
            from[11] & 3, from[11] >> 2 & 3, from[12] & 7, from[13] & 3, from[13] >> 2 & 7, from[14], from[15] & 1, from[15] >> 1 & 31, from[16], from[12] >> 3 & 15,
        ]);
    }
    v[126..135].copy_from_slice(&p[102..111]);
    v[134] &= 31;
    v[135..].copy_from_slice(&[p[111] & 7, p[111] >> 3 & 1, p[112], p[113], p[114], p[115], p[116] & 1, p[116] >> 1 & 7, p[116] >> 4 & 7, p[117]]);
    voice(v, &p[118..])
}

fn pack(voice: &Voice) -> [u8; PACKED] {
    let (v, mut p) = (&voice.values, [0; PACKED]);
    for n in 0..6 {
        let (from, to) = (&v[21 * n..], &mut p[17 * n..]);
        to[..11].copy_from_slice(&from[..11]);
        to[11..17].copy_from_slice(&[
            from[11] | from[12] << 2, from[13] | from[20] << 3, from[14] | from[15] << 2, from[16], from[17] | from[18] << 1, from[19],
        ]);
    }
    p[102..111].copy_from_slice(&v[126..135]);
    p[111] = v[135] | v[136] << 3;
    p[112..116].copy_from_slice(&v[137..141]);
    p[116] = v[141] | v[142] << 1 | v[143] << 4;
    p[117] = v[144];
    let name = voice.name.chars().map(|c| if (' '..='~').contains(&c) { c as u8 } else { b' ' }).chain(std::iter::repeat(b' '));
    p[118..].iter_mut().zip(name).for_each(|(p, c)| *p = c);
    p
}

/// A cartridge's dump. Missing voices are filled with `Voice::init`.
pub fn write(voices: &[Voice]) -> Vec<u8> {
    let init = Voice::init();
    let data: Vec<u8> = (0..BANK).flat_map(|i| pack(voices.get(i).unwrap_or(&init))).collect();
    let mut out = vec![0xf0, 0x43, 0, 9, 0x20, 0];
    out.extend(&data);
    out.extend([checksum(&data), 0xf7]);
    out
}

impl Voice {
    /// The plain sine that the original starts a new voice from.
    pub fn init() -> Self {
        let mut v = [0; COUNT];
        for n in 0..6 {
            v[21 * n..][..21].copy_from_slice(&[99, 99, 99, 99, 99, 99, 99, 0, 39, 0, 0, 0, 0, 0, 0, 0, if n == 5 { 99 } else { 0 }, 0, 1, 0, 7]);
        }
        v[126..].copy_from_slice(&[99, 99, 99, 99, 50, 50, 50, 50, 0, 0, 1, 35, 0, 0, 0, 1, 0, 3, 24]);
        Self { name: "INIT VOICE".into(), values: v }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every value different from its neighbours', and in range.
    fn sample(n: usize) -> Voice {
        Voice { name: format!("TEST {n}"), values: std::array::from_fn(|i| ((i * 7 + n * 3) % (HIGHEST[i] as usize + 1)) as u8) }
    }
    fn single(v: &Voice) -> Vec<u8> {
        let mut data = v.values.to_vec();
        data.extend(format!("{:10}", v.name).bytes());
        let mut out = vec![0xf0, 0x43, 0, 0, 1, 0x1b];
        out.extend(&data);
        out.extend([checksum(&data), 0xf7]);
        out
    }
    fn mend(file: &mut [u8]) {
        let n = file.len();
        file[n - 2] = checksum(&file[6..n - 2]);
    }

    #[test]
    fn a_bank_comes_back_as_it_was_written() {
        let voices: Vec<Voice> = (0..32).map(sample).collect();
        let file = write(&voices);
        assert_eq!(file.len(), 4104);
        assert_eq!(read(&file), Ok(File::Bank(voices)));
        let Ok(File::Bank(b)) = read(&write(&[])) else { panic!() };
        assert!(b.len() == 32 && b.iter().all(|v| *v == Voice::init()));
    }

    #[test]
    fn a_single_voice_is_read_even_after_other_messages() {
        let mut file = vec![0xf0, 0x7e, 0x7f, 6, 1, 0xf7, 0xf0, 0x43, 0x10, 1, 2, 3, 0xf7];
        file.extend(single(&sample(4)));
        assert_eq!(read(&file), Ok(File::Single(Box::new(sample(4)))));
        file.extend(write(&[sample(9)]));
        assert!(matches!(read(&file), Ok(File::Bank(b)) if b[0] == sample(9)), "a bank comes first");
    }

    #[test]
    fn the_packed_layout_is_the_published_one() {
        let mut v = Voice::init();
        // operator 6: right curve 2, left curve 1; detune 14, rate scaling 5; velocity 6, amplitude 3; coarse 17, fixed
        (v.values[11], v.values[12], v.values[13], v.values[20]) = (1, 2, 5, 14);
        (v.values[14], v.values[15], v.values[17], v.values[18]) = (3, 6, 1, 17);
        (v.values[135], v.values[136], v.values[141], v.values[142], v.values[143]) = (7, 1, 1, 4, 5);
        let p = pack(&v);
        assert_eq!((p[11], p[12], p[13], p[15]), (0b1001, 0b1110101, 0b11011, 0b100011));
        assert_eq!((p[111], p[116], &p[118..128]), (0b1111, 0b1011001, b"INIT VOICE".as_slice()));
    }

    #[test]
    fn broken_files_are_refused() {
        let bank = write(&[sample(1)]);
        let refused = |f: &[u8], why: &str| {
            let e = read(f).expect_err(why);
            assert!(e.contains(why), "{e} / {why}");
        };
        refused(&[], "no voice dump");
        refused(b"RIFF....WAVE", "no voice dump");
        refused(&[0; 4096], "no voice dump");
        refused(&bank[..bank.len() - 1], "cut short");
        refused(&bank[..2000], "cut short");
        refused(&[0xf0], "cut short");
        refused(&[0xf0, 0xf7], "no voice dump");
        refused(&vec![0; MAX_FILE + 1], "too long");
        let mut f = bank.clone();
        f[100] ^= 1;
        refused(&f, "checksum");
        f = bank.clone();
        f[2000] = 0xf7;
        refused(&f, "not as long");
        f = bank.clone();
        f[2000] = 0x90;
        refused(&f, "not as long");
        f = bank.clone();
        f[4] = 0x10;
        refused(&f, "wrong size");
        f = bank.clone();
        f[3] = 5;
        refused(&f, "something else");
        f = bank.clone();
        f[1] = 0x41;
        refused(&f, "no voice dump");
        f = bank;
        f.insert(3000, 0);
        refused(&f, "not as long");
    }

    #[test]
    fn values_out_of_range_are_brought_into_it_and_names_made_readable() {
        let mut f = single(&sample(0));
        f[6..6 + COUNT].fill(0x7f);
        f[6 + COUNT..6 + SINGLE].copy_from_slice(b"\x00A\x07B\x7f\x1b[2JZ");
        mend(&mut f);
        let Ok(File::Single(v)) = read(&f) else { panic!() };
        assert_eq!((v.values, v.name.as_str()), (HIGHEST, "A B  [2JZ"));
        let mut f = write(&[]);
        let n = f.len();
        f[6..n - 2].fill(0x7f);
        mend(&mut f);
        let Ok(File::Bank(b)) = read(&f) else { panic!() };
        assert!(b.iter().all(|v| v.values.iter().zip(HIGHEST).all(|(v, top)| *v <= top)));
    }

    #[test]
    fn no_bytes_at_all_make_it_panic() {
        let mut seed = 1u32;
        let mut byte = move || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 24) as u8 };
        let good = write(&[sample(1), sample(2)]);
        for _ in 0..3000 {
            let mut f = good.clone();
            for _ in 0..1 + byte() % 4 {
                let at = (byte() as usize * 256 + byte() as usize) % f.len();
                match byte() % 3 { 0 => f[at] = byte(), 1 => f.truncate(at.max(1)), _ => f.insert(at, byte()) }
            }
            let _ = read(&f);
            let _ = read(&(0..byte()).map(|_| byte() | 0x80 * (byte() & 1)).collect::<Vec<_>>());
        }
    }
}
