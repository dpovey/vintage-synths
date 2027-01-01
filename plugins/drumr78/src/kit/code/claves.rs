//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xf8264feb51f22a45,
    order: &[(5, 5), (6, 6), (8, 8), (0, 0), (7, 7), (4, 4), (3, 3), (1, 1), (2, 2)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 115, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 24, divisors: 32, end: 34 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 115] = r.first_chunk_mut().unwrap();
    let x34 = add(r[17], r[18]);
    let x35 = sub(r[20], r[18]);
    let x36 = add(x35, r[21]);
    let x37 = sub(r[22], r[21]);
    let x38 = add(x37, r[23]);
    let x45 = less(x36, r[44], r[19]);
    let x47 = more(x38, r[46], r[23]);
    let x49 = mul(r[48], r[43]);
    let x52 = less(x45, r[51], x47);
    let x54 = less(x34, r[53], x52);
    let x58 = mul(r[57], x54);
    r[47] = x47;
    r[49] = x49;
    r[52] = x52;
    r[54] = x54;
    r[58] = x58;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 115] = r.first_chunk_mut().unwrap();
    let x32 = add(r[41], r[4]);
    let x42 = sub(r[8], r[16]);
    let x50 = sub(x42, r[49]);
    let x60 = inverse(x32);
    let x61 = mul(r[4], x60);
    let x40 = add(r[39], r[4]);
    let x56 = add(r[55], x40);
    let x33 = less(x56, x61, r[4]);
    let x59 = add(r[8], r[58]);
    let x62 = less(x59, x61, x50);
    let x63 = inverse(x33);
    let x64 = mul(x62, x63);
    let x65 = less(x50, r[4], x64);
    let x66 = mul(x65, x60);
    let x91 = sub(r[92], x64);
    let x12 = sub(x91, x66);
    r[12] = x12;
    r[32] = x32;
    r[33] = x33;
    r[64] = x64;
    r[66] = x66;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 115] = r.first_chunk_mut().unwrap();
    let x68 = more(r[54], r[67], r[64]);
    let x70 = mul(x68, r[69]);
    let x72 = less(r[52], r[71], x70);
    let x74 = mul(x72, r[73]);
    let x76 = less(r[47], r[75], x74);
    let x78 = mul(x76, r[77]);
    let x80 = more(r[23], r[79], x78);
    let x82 = mul(x80, r[81]);
    let x84 = less(r[19], r[83], x74);
    let x86 = mul(x84, r[85]);
    let x93 = sub(r[43], r[66]);
    let x95 = mul(x93, r[94]);
    let x24 = sub(x95, r[16]);
    let x97 = mul(x70, r[96]);
    let x25 = sub(x97, r[17]);
    let x98 = sub(x70, x74);
    let x100 = mul(x98, r[99]);
    let x26 = sub(x100, r[18]);
    let x102 = mul(x86, r[101]);
    let x27 = sub(x102, r[19]);
    let x104 = mul(x74, r[103]);
    let x28 = sub(x104, r[20]);
    let x105 = sub(x74, x78);
    let x107 = mul(x105, r[106]);
    let x29 = sub(x107, r[21]);
    let x109 = mul(x78, r[108]);
    let x30 = sub(x109, r[22]);
    let x110 = add(x78, x82);
    let x112 = mul(x110, r[111]);
    let x31 = sub(x112, r[23]);
    let x114 = sub(r[113], x82);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[114] = x114;
}

fn moved(_: &mut [[f64; 1]]) {}
