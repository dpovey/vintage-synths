//! Patch files of the original: system-exclusive dumps of one patch or of its 64. A file comes from anywhere, so nothing in it is trusted:
//! framing, addresses and checksums must be right, and values outside a setting's range are brought into it.
//!
//! The original's memory is one run of 7-bit addresses: the patch being played at its start, the 64 stored ones from `STORED` on. A dump is
//! a row of messages, each a piece of that memory with its address; a patch counts once every byte of it has come.

use super::values::{COUNT, IDS, KEY_MODES, OURS, PARTIALS, PARTS, PATCH_AT, Pa, Pt, TONES, about, partial, patch, start};
use synth_panel::{Files, Loaded, Sound};

pub const BANK: usize = 64;
/// Seven blocks: the upper tone's two partials and what they share, the lower's, and what both share.
const PATCH: usize = 7 * BLOCK;
const BLOCK: usize = 64;
/// 02-00-00 in 7-bit digits.
const STORED: usize = 2 << 14;
/// No file with patches worth reading is longer; many dumps in a row still fit.
const MAX_FILE: usize = 1 << 20;
/// The maker's and the model's numbers, about a device number.
const MAKER: u8 = 0x41;
const MODEL: u8 = 0x14;
/// Data sent unasked, and data sent in answer.
const DT1: u8 = 0x12;
const DAT: u8 = 0x42;
/// Bytes of data in a message.
const PIECE: usize = 256;
/// The letters of names, from 0 on.
const LETTERS: &[u8; 64] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz1234567890-";
const NAME: usize = 18;
const TONE_NAME: usize = 10;
const MUTE: usize = 46;

type Memory = [u8; PATCH];

pub static FILES: Files = Files {
    extension: "syx",
    slots: BANK,
    read,
    write: |sounds| {
        let empty = Sound { name: "INIT".into(), values: Vec::new() };
        let all: Vec<Memory> = (0..BANK).map(|i| pack(sounds.get(i).unwrap_or(&empty))).collect();
        write(&all.concat(), STORED)
    },
};

/// Reads a file's patches: a bank, or the only one. Those sent as the one being played take the free places of the bank.
fn read(file: &[u8]) -> Result<Loaded, String> {
    if file.len() > MAX_FILE { return Err("too long for a patch file".into()) }
    let whole = |m: &[u8]| m.iter().all(|b| *b < 0x80);
    // what has come of the patch being played, and of the stored ones
    let mut memory = vec![0xffu8; (1 + BANK) * PATCH];
    let (mut other, mut played, mut last) = (None, Vec::new(), Vec::new());
    let mut rest = file;
    while let Some(start) = rest.iter().position(|b| *b == 0xf0) {
        rest = &rest[start + 1..];
        // a message ends with F7; any other byte above 7F means it was cut short
        let end = rest.iter().position(|b| *b >= 0x80).ok_or("the file is cut short")?;
        let (body, ended) = (&rest[..end], rest[end] == 0xf7);
        rest = &rest[end..];
        let [MAKER, _, model, command, data @ ..] = body else { continue };
        if *model != MODEL { other = Some("the file is for another instrument"); continue }
        if !matches!(*command, DT1 | DAT) { continue }
        // a bank with a hole in it would lose patches without a word, so one bad message spoils the file
        if !ended || data.len() < 5 { return Err("the file is cut short".into()) }
        if checksum(data) != 0 { return Err("a checksum is wrong".into()) }
        let (at, data) = (data[..3].iter().fold(0, |a, b| a << 7 | *b as usize), &data[3..data.len() - 1]);
        for (i, b) in data.iter().enumerate() {
            let at = at + i;
            let to = if at < PATCH { Some(at) } else { at.checked_sub(STORED).map(|a| a + PATCH) };
            if let Some(m) = to.and_then(|t| memory.get_mut(t)) { *m = *b }
        }
        // each patch sent as the one being played would take the place of the one before
        if whole(&memory[..PATCH]) {
            // the same one sent twice is still one
            if last != memory[..PATCH] { played.push(unpack(&memory[..PATCH])) }
            last = memory[..PATCH].to_vec();
            memory[..PATCH].fill(0xff);
        }
    }
    let mut bank: Vec<Option<Sound>> = memory[PATCH..].chunks(PATCH).map(|m| whole(m).then(|| unpack(m))).collect();
    let found = bank.iter().flatten().count() + played.len();
    if found > 0 && memory.chunks(PATCH).any(|m| !whole(m) && m.iter().any(|b| *b < 0x80)) { return Err("a patch is incomplete".into()) }
    if played.len() > 1 && found > BANK { return Err("more patches than a card holds".into()) }
    match found {
        0 => Err(other.unwrap_or("no whole patch in the file").into()),
        1 => Ok(Loaded::Sound(bank.into_iter().flatten().chain(played).next().unwrap())),
        _ => {
            // a full bank has no place for the patch that was being played as well
            for (place, s) in bank.iter_mut().filter(|b| b.is_none()).zip(played) { *place = Some(s) }
            let empty = pack(&Sound { name: "INIT".into(), values: Vec::new() });
            Ok(Loaded::Cartridge(bank.into_iter().map(|s| s.unwrap_or_else(|| unpack(&empty))).collect()))
        }
    }
}

/// What the address, the data and this must add up to is a multiple of 128.
fn checksum(data: &[u8]) -> u8 {
    data.iter().fold(0u8, |s, b| s.wrapping_add(*b)).wrapping_neg() & 0x7f
}
fn write(memory: &[u8], from: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, piece) in memory.chunks(PIECE).enumerate() {
        let at = from + i * PIECE;
        let mut data = vec![(at >> 14) as u8 & 0x7f, (at >> 7) as u8 & 0x7f, at as u8 & 0x7f];
        data.extend(piece);
        out.extend([0xf0, MAKER, 0, MODEL, DT1]);
        out.extend(&data);
        out.extend([checksum(&data), 0xf7]);
    }
    out
}

/// The byte that holds a setting. None: the original's patch has no place for it.
fn place(i: usize) -> Option<usize> {
    let byte = about(i).1.byte;
    let block = if i < PATCH_AT - 2 * TONES { let n = i / PARTIALS; n + n / 2 } else if i < PATCH_AT { 2 + 3 * ((i - PARTS * PARTIALS) / TONES) } else { 6 };
    (byte != OURS).then_some(block * BLOCK + byte as usize)
}

/// Its nine key modes and our seven. Its two on two MIDI channels play both tones here.
const MODES: [u8; 9] = [0, 1, 2, 1, 3, 4, 5, 6, 4];

fn unpack(m: &[u8]) -> Sound {
    let mut values: Vec<(String, f32)> = (0..COUNT).filter_map(|i| {
        let (v, b) = (about(i).1, m[place(i)?] as i32);
        let x = if i == patch(Pt::key_mode) { MODES[b.min(8) as usize] as i32 } else { (b + v.lo).min(v.hi) };
        Some((IDS[i].to_string(), x as f32))
    }).collect();
    for n in 0..PARTS {
        let mute = m[(2 + 3 * (n / 2)) * BLOCK + MUTE];
        values.push((IDS[partial(n, Pa::on)].to_string(), (mute >> (n % 2) & 1) as f32));
    }
    let name: String = m[6 * BLOCK..][..NAME].iter().map(|b| LETTERS[*b as usize & 63] as char).collect();
    Sound { name: name.trim().into(), values }
}

fn pack(s: &Sound) -> Memory {
    let mut all: [f32; COUNT] = std::array::from_fn(start);
    for (id, x) in &s.values { if let Some(i) = IDS.iter().position(|j| j == id) { all[i] = *x } }
    let mut m = [0; PATCH];
    for (i, x) in all.iter().enumerate() {
        let (v, x) = (about(i).1, x.round() as i32);
        if let Some(at) = place(i) {
            m[at] = if i == patch(Pt::key_mode) { MODES.iter().position(|k| *k as i32 == x).unwrap_or(0) as u8 } else { (x.clamp(v.lo, v.hi) - v.lo) as u8 }
        }
    }
    let letter = |c: char| LETTERS.iter().position(|l| *l as char == c).unwrap_or(0) as u8;
    let name = |m: &mut Memory, at: usize, long: usize| for (k, c) in s.name.chars().take(long).enumerate() { m[at + k] = letter(c) };
    name(&mut m, 6 * BLOCK, NAME);
    for n in 0..2 {
        // the original names its tones; ours have none
        name(&mut m, (2 + 3 * n) * BLOCK, TONE_NAME);
        m[(2 + 3 * n) * BLOCK + MUTE] = (all[partial(2 * n, Pa::on)] > 0.5) as u8 | ((all[partial(2 * n + 1, Pa::on)] > 0.5) as u8) << 1;
    }
    m
}
const _: () = assert!(KEY_MODES.len() == 7);

#[cfg(test)]
mod tests {
    use super::super::values::{To, tone};
    use super::*;

    /// Every value different from its neighbours', and in range.
    fn sample(n: usize) -> Sound {
        let values = (0..COUNT).filter(|i| place(*i).is_some() || about(*i).1.name == "On").map(|i| {
            let v = about(i).1;
            (IDS[i].to_string(), (v.lo + ((i * 7 + n * 3) % (v.hi - v.lo + 1) as usize) as i32) as f32)
        }).collect();
        Sound { name: format!("Test-{n}"), values }
    }
    fn sorted(s: &Sound) -> (String, Vec<(String, i32)>) {
        let mut v: Vec<_> = s.values.iter().map(|(i, x)| (i.clone(), *x as i32)).collect();
        v.sort();
        (s.name.clone(), v)
    }
    fn bank(f: &[u8]) -> Vec<Sound> {
        match read(f) { Ok(Loaded::Cartridge(c)) => c, Ok(Loaded::Sound(_)) => panic!("one sound"), Err(e) => panic!("{e}") }
    }
    fn single(f: &[u8]) -> Sound {
        match read(f) { Ok(Loaded::Sound(s)) => s, Ok(_) => panic!("a bank"), Err(e) => panic!("{e}") }
    }

    #[test]
    fn a_bank_comes_back_as_it_was_written() {
        let sounds: Vec<Sound> = (0..64).map(sample).collect();
        let file = (FILES.write)(&sounds);
        assert_eq!(file.len(), 64 * 448 + 112 * 10);
        let back = bank(&file);
        assert_eq!(back.len(), 64);
        for (a, b) in sounds.iter().zip(&back) { assert_eq!(sorted(a), sorted(b)) }
        assert_eq!((FILES.write)(&back), file);
        // an empty one is a new sound
        let empty = &bank(&(FILES.write)(&[]))[63];
        assert_eq!(empty.name, "INIT");
        for (id, x) in &empty.values { assert_eq!(*x, start(IDS.iter().position(|i| i == id).unwrap()), "{id}") }
    }

    #[test]
    fn no_two_settings_share_a_byte_and_none_lies_on_a_name() {
        let mut all: Vec<usize> = (0..COUNT).filter_map(place).collect();
        for t in [2, 5] { all.extend((0..TONE_NAME).map(|k| t * BLOCK + k)); all.push(t * BLOCK + MUTE) }
        all.extend((0..NAME).map(|k| 6 * BLOCK + k));
        let n = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), n);
        assert!(all.iter().all(|a| *a < PATCH));
    }

    #[test]
    fn checksums_are_those_of_the_makers_examples() {
        // two bytes, 24H and 32H, to address 00-00-00; and requests for the patch being played and for a stored one
        assert_eq!(checksum(&[0, 0, 0, 0x24, 0x32]), 0x2a);
        assert_eq!(checksum(&[0, 0, 0, 0, 3, 0x40]), 0x3d);
        assert_eq!(checksum(&[2, 0, 0, 0, 3, 0x40]), 0x3b);
        assert_eq!(write(&[0x24, 0x32], 0), [0xf0, 0x41, 0, 0x14, 0x12, 0, 0, 0, 0x24, 0x32, 0x2a, 0xf7]);
        // the last patch is at 02-00-00 and 63 times 00-03-40
        let last = write(&[0; 448], STORED + 63 * PATCH);
        assert_eq!(last[5..8], [3, 0x5c, 0x40]);
    }

    #[test]
    fn settings_are_where_the_published_table_has_them() {
        let mut m = pack(&Sound { name: String::new(), values: Vec::new() });
        (m[0], m[64 + 7], m[128 + 10], m[128 + 46], m[192 + 1], m[320 + 47], m[384 + 18], m[384 + 22]) = (0x24, 99, 4, 2, 0, 100, 6, 0);
        (m[384], m[385], m[386], m[387], m[388]) = (1, 27, 53, 62, 63);
        let s = single(&write(&m, 0));
        let get = |i: usize| s.values.iter().find(|v| v.0 == IDS[i]).unwrap().1;
        assert_eq!(s.name, "Aa10-");
        for (i, want) in [
            (partial(0, Pa::coarse), 36.0), (partial(1, Pa::sound), 99.0), (tone(0, To::structure), 5.0), (partial(0, Pa::on), 0.0), (partial(1, Pa::on), 1.0),
            (partial(2, Pa::fine), -50.0), (tone(1, To::part_bal), 100.0), (patch(Pt::key_mode), 5.0), (patch(Pt::u_shift), -24.0),
        ] { assert_eq!(get(i), want, "{}", IDS[i]) }
    }

    #[test]
    fn pieces_of_any_size_in_any_order_make_a_patch_and_other_messages_are_passed_over() {
        let m = pack(&sample(5));
        let mut file = vec![0xf0, 0x7e, 0x7f, 6, 1, 0xf7];
        for k in (0..7).rev() { file.extend(write(&m[k * 64..][..64], STORED + 9 * PATCH + k * 64)) }
        assert_eq!(sorted(&single(&file)), sorted(&sample(5)));
        // sent in answer to a request
        let mut file = write(&m, 0);
        let n = file.iter().filter(|b| **b == 0xf0).count();
        for at in (0..file.len()).filter(|i| file[*i] == 0xf0).collect::<Vec<_>>() { file[at + 4] = DAT }
        assert_eq!((n, sorted(&single(&file))), (2, sorted(&sample(5))));
        // the reverbs of a bank lie beyond its patches
        let mut file = (FILES.write)(&[sample(1), sample(2)]);
        file.extend(write(&[1; 376], (3 << 14) + (0x60 << 7)));
        assert_eq!(sorted(&bank(&file)[1]), sorted(&sample(2)));
    }

    #[test]
    fn patches_sent_one_by_one_are_all_kept() {
        let mut file = (0..3).flat_map(|n| write(&pack(&sample(n)), 0)).collect::<Vec<_>>();
        let card = bank(&file);
        for n in 0..3 { assert_eq!(sorted(&card[n]), sorted(&sample(n))) }
        file.extend(write(&pack(&sample(7)), STORED));
        assert_eq!([0, 1, 3].map(|n| card_name(&file, n)), ["Test-7", "Test-0", "Test-2"]);
        assert_eq!(sorted(&single(&write(&pack(&sample(1)), 0).repeat(2))), sorted(&sample(1)));
        let many = (0..65).flat_map(|n| write(&pack(&sample(n)), 0)).collect::<Vec<_>>();
        assert!(read(&many).is_err_and(|e| e.contains("more patches")));
        // one that lacks its end
        file.extend(write(&pack(&sample(8))[..256], STORED + 9 * PATCH));
        assert!(read(&file).is_err_and(|e| e.contains("incomplete")));
    }
    fn card_name(file: &[u8], n: usize) -> String { bank(file)[n].name.clone() }

    #[test]
    fn broken_files_are_refused() {
        let good = (FILES.write)(&[sample(1)]);
        let refused = |f: &[u8], why: &str| {
            let Err(e) = read(f) else { panic!("{why}") };
            assert!(e.contains(why), "{e} / {why}");
        };
        refused(&[], "no whole patch");
        refused(b"RIFF....WAVE", "no whole patch");
        refused(&write(&[0; 256], 0), "no whole patch");
        refused(&good[..good.len() - 1], "cut short");
        refused(&good[..2000], "cut short");
        refused(&[0xf0], "cut short");
        refused(&vec![0; MAX_FILE + 1], "too long");
        let changed = |at: usize, to: u8| { let mut f = good.clone(); f[at] = to; f };
        refused(&changed(100, good[100] ^ 1), "checksum");
        refused(&changed(100, 0x90), "cut short");
        let mut f = write(&pack(&sample(1)), 0);
        for at in (0..f.len()).filter(|i| f[*i] == 0xf0).collect::<Vec<_>>() { f[at + 3] = 0x16 }
        refused(&f, "another instrument");
    }

    #[test]
    fn values_out_of_range_are_brought_into_it() {
        let s = single(&write(&[0x7f; PATCH], 0));
        for (id, x) in &s.values {
            let v = about(IDS.iter().position(|i| i == id).unwrap()).1;
            assert!((v.lo as f32..=v.hi as f32).contains(x), "{id} {x}");
        }
        let wild = Sound { name: "É\u{1f3b9}~".into(), values: IDS.iter().map(|i| (i.to_string(), f32::NAN)).chain([("nothing".into(), 1e30), (IDS[0].into(), -1e30)]).collect() };
        assert!(pack(&wild).iter().all(|b| *b < 0x80));
    }

    #[test]
    fn no_bytes_at_all_make_it_panic() {
        let mut seed = 1u32;
        let mut byte = move || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 24) as u8 };
        let good = write(&pack(&sample(1)), STORED + 60 * PATCH);
        for _ in 0..3000 {
            let mut f = good.clone();
            for _ in 0..1 + byte() % 4 {
                let at = (byte() as usize * 256 + byte() as usize) % f.len();
                match byte() % 3 { 0 => f[at] = byte(), 1 => f.truncate(at.max(1)), _ => f.insert(at, byte()) }
            }
            let _ = read(&f);
        }
        // the highest address there is
        let _ = read(&write(&[1; 256], (1 << 21) - 1));
    }
}
