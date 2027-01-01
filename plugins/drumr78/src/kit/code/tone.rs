//! Made from `../tones.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x5c727c2ba27fcbca,
    order: &[(8, 9), (1, 1), (2, 2), (4, 5), (5, 4), (9, 8), (0, 0), (10, 10), (7, 7), (6, 6), (3, 3)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 132] = r.first_chunk_mut().unwrap();
    let x27 = sub(r[17], r[18]);
    let x28 = add(x27, r[20]);
    let x53 = more(r[16], r[52], r[49]);
    let x55 = less(r[16], r[54], r[50]);
    let x57 = more(x55, r[56], x53);
    let x61 = mul(r[60], x57);
    let x64 = mul(r[63], r[19]);
    let x67 = mul(r[66], r[48]);
    let x70 = mul(r[69], r[20]);
    let x89 = less(r[19], r[88], r[48]);
    r[28] = x28;
    r[53] = x53;
    r[57] = x57;
    r[61] = x61;
    r[64] = x64;
    r[67] = x67;
    r[70] = x70;
    r[89] = x89;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 132] = r.first_chunk_mut().unwrap();
    let x30 = add(r[29], r[4]);
    let x35 = sub(r[28], r[8]);
    let x37 = mul(r[4], r[36]);
    let x39 = add(r[38], x37);
    let x41 = sub(r[40], x37);
    let x45 = mul(r[8], r[44]);
    let x46 = add(r[17], x45);
    let x59 = add(x39, r[58]);
    let x62 = add(x46, r[61]);
    let x65 = sub(x35, r[64]);
    let x68 = sub(x65, r[67]);
    let x71 = add(x68, r[70]);
    let x73 = more(x41, r[72], r[4]);
    let x26 = less(x59, r[74], x30);
    let x76 = more(x62, r[75], x71);
    let x77 = inverse(x26);
    let x78 = more(x76, x73, r[51]);
    let x79 = mul(x78, x77);
    let x110 = add(x79, r[51]);
    let x12 = sub(r[111], x110);
    r[12] = x12;
    r[26] = x26;
    r[30] = x30;
    r[71] = x71;
    r[79] = x79;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 132] = r.first_chunk_mut().unwrap();
    let x80 = more(r[71], r[4], r[51]);
    let x81 = more(x80, r[30], r[79]);
    let x83 = mul(x81, r[82]);
    let x85 = more(r[20], r[84], x83);
    let x87 = mul(x85, r[86]);
    let x91 = less(r[89], r[90], x83);
    let x93 = mul(x91, r[92]);
    let x95 = more(r[57], r[94], r[79]);
    let x97 = mul(x95, r[96]);
    let x99 = more(r[53], r[98], x97);
    let x101 = less(x99, r[100], r[79]);
    let x103 = mul(x101, r[102]);
    let x105 = mul(r[104], x83);
    let x107 = more(x105, r[106], x93);
    let x109 = mul(x107, r[108]);
    let x112 = add(x103, x97);
    let x114 = mul(x112, r[113]);
    let x115 = add(x114, r[16]);
    let x21 = sub(r[116], x115);
    let x117 = add(x83, r[79]);
    let x119 = mul(x117, r[118]);
    let x22 = sub(x119, r[17]);
    let x120 = sub(r[48], x83);
    let x122 = mul(x120, r[121]);
    let x23 = sub(x122, r[18]);
    let x124 = mul(x109, r[123]);
    let x125 = add(x124, r[19]);
    let x24 = sub(r[126], x125);
    let x127 = add(x83, x87);
    let x129 = mul(x127, r[128]);
    let x25 = sub(x129, r[20]);
    let x131 = sub(r[130], x87);
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[97] = x97;
    r[131] = x131;
}

fn moved(_: &mut [[f64; 1]]) {}
