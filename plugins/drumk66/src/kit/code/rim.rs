//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xb1fe658bcb22f460,
    order: &[(2, 2), (4, 4), (3, 3), (1, 1), (0, 0), (7, 7), (8, 8), (6, 5), (5, 6)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 107, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 22, divisors: 28, end: 31 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 107] = r.first_chunk_mut().unwrap();
    let x31 = sub(r[18], r[17]);
    let x32 = add(x31, r[19]);
    let x33 = sub(r[20], r[19]);
    let x45 = less(x32, r[44], x33);
    let x47 = less(x45, r[46], r[16]);
    let x50 = mul(r[49], x47);
    let x53 = mul(r[52], r[43]);
    r[33] = x33;
    r[47] = x47;
    r[50] = x50;
    r[53] = x53;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 107] = r.first_chunk_mut().unwrap();
    let x29 = add(r[41], r[5]);
    let x35 = add(r[34], r[4]);
    let x28 = add(r[48], x35);
    let x38 = sub(r[17], r[8]);
    let x51 = sub(x38, r[50]);
    let x42 = sub(r[9], r[21]);
    let x54 = sub(x42, r[53]);
    let x55 = inverse(x28);
    let x56 = mul(r[4], x55);
    let x37 = add(r[36], r[4]);
    let x57 = less(x37, x56, r[4]);
    let x58 = more(r[8], x56, x51);
    let x59 = inverse(x29);
    let x60 = mul(r[5], x59);
    let x40 = add(r[39], r[5]);
    let x61 = less(x40, x60, r[5]);
    let x64 = mul(x61, r[63]);
    let x30 = less(r[65], x64, x57);
    let x62 = less(r[9], x60, x54);
    let x66 = more(x62, x64, x58);
    let x67 = inverse(x30);
    let x68 = mul(x66, x67);
    let x69 = more(x58, x57, x68);
    let x71 = mul(x69, r[70]);
    let x72 = more(x54, r[5], x71);
    let x73 = mul(x72, x59);
    let x74 = less(x51, r[4], x68);
    let x75 = mul(x74, x55);
    let x12 = add(x68, x75);
    let x13 = sub(x71, x73);
    r[12] = x12;
    r[13] = x13;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[73] = x73;
    r[75] = x75;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 107] = r.first_chunk_mut().unwrap();
    let x77 = less(r[47], r[76], r[75]);
    let x79 = mul(x77, r[78]);
    let x81 = less(r[16], r[80], x79);
    let x83 = mul(x81, r[82]);
    let x85 = less(r[33], r[84], x79);
    let x87 = mul(x85, r[86]);
    let x93 = mul(x83, r[92]);
    let x22 = sub(x93, r[16]);
    let x94 = sub(r[75], x79);
    let x96 = mul(x94, r[95]);
    let x23 = sub(x96, r[17]);
    let x98 = mul(x79, r[97]);
    let x24 = sub(x98, r[18]);
    let x99 = sub(x79, x87);
    let x101 = mul(x99, r[100]);
    let x25 = sub(x101, r[19]);
    let x103 = mul(x87, r[102]);
    let x26 = sub(x103, r[20]);
    let x104 = sub(r[43], r[73]);
    let x106 = mul(x104, r[105]);
    let x27 = sub(x106, r[21]);
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[87] = x87;
}

fn moved(_: &mut [[f64; 1]]) {}
