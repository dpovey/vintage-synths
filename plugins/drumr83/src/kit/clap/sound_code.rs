//! Made from `clap.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xc447166fb091d680,
    order: &[(0, 0), (6, 5), (8, 7), (7, 8), (10, 15), (9, 9), (2, 2), (1, 1), (3, 3), (4, 4), (5, 6), (11, 11), (12, 12), (15, 10), (13, 13), (14, 14)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 0, bunches: 0, kinds: [0; 3], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 0, divisors: 0, end: 0 }, outputs: 0 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 142] = r.first_chunk_mut().unwrap();
    let x32 = add(r[16], r[17]);
    let x68 = less(x32, r[67], r[64]);
    let x70 = mul(r[69], r[66]);
    let x73 = more(r[16], r[72], x68);
    let x75 = less(r[20], r[74], x73);
    let x77 = more(r[21], r[76], x75);
    let x80 = mul(r[79], x77);
    let x97 = mul(x73, r[96]);
    let x99 = more(x68, r[98], x97);
    let x101 = mul(x99, r[100]);
    let x103 = less(r[19], r[102], r[65]);
    let x105 = mul(x103, r[104]);
    let x107 = mul(r[106], x105);
    let x114 = less(r[18], r[113], x97);
    let x116 = mul(x114, r[115]);
    let x118 = mul(r[117], x116);
    let x120 = mul(x118, r[119]);
    let x122 = mul(x101, r[121]);
    let x23 = sub(x122, r[16]);
    let x123 = add(x101, x97);
    let x125 = mul(x123, r[124]);
    let x24 = sub(x125, r[17]);
    let x126 = add(x97, x120);
    let x128 = mul(x126, r[127]);
    let x129 = add(x128, r[18]);
    let x25 = sub(r[130], x129);
    let x132 = mul(x105, r[131]);
    let x26 = sub(x132, r[19]);
    let x141 = sub(r[140], x116);
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[70] = x70;
    r[75] = x75;
    r[77] = x77;
    r[80] = x80;
    r[97] = x97;
    r[107] = x107;
    r[141] = x141;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 142] = r.first_chunk_mut().unwrap();
    let x39 = mul(r[4], r[38]);
    let x41 = add(r[40], x39);
    let x45 = mul(r[8], r[44]);
    let x46 = sub(r[22], x45);
    let x49 = sub(r[4], r[5]);
    let x51 = add(r[50], r[5]);
    let x53 = sub(r[9], r[8]);
    let x55 = mul(r[5], r[54]);
    let x56 = add(x41, x55);
    let x57 = sub(x49, x55);
    let x58 = add(x51, x55);
    let x60 = mul(r[9], r[59]);
    let x61 = sub(x46, x60);
    let x62 = add(x53, x60);
    let x71 = sub(x61, r[70]);
    let x30 = add(x58, r[78]);
    let x81 = sub(x62, r[80]);
    let x82 = inverse(x30);
    let x83 = mul(x55, x82);
    let x31 = more(x56, x83, x57);
    let x84 = more(x71, x83, x81);
    let x85 = inverse(x31);
    let x12 = mul(x84, x85);
    let x86 = less(x81, x57, x12);
    let x87 = mul(x86, x82);
    let x13 = sub(x12, x87);
    r[12] = x12;
    r[13] = x13;
    r[30] = x30;
    r[31] = x31;
    r[39] = x39;
    r[45] = x45;
    r[87] = x87;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 142] = r.first_chunk_mut().unwrap();
    let x37 = sub(r[8], r[19]);
    let x42 = add(r[4], r[39]);
    let x47 = add(x37, r[45]);
    let x48 = sub(r[5], x42);
    let x52 = sub(x47, r[9]);
    let x89 = less(r[77], r[88], r[87]);
    let x91 = mul(x89, r[90]);
    let x93 = more(r[75], r[92], x91);
    let x95 = mul(x93, r[94]);
    let x108 = sub(x52, r[107]);
    let x109 = more(x108, r[5], r[87]);
    let x110 = less(x109, x48, r[12]);
    let x112 = mul(x110, r[111]);
    let x133 = sub(x95, r[97]);
    let x135 = mul(x133, r[134]);
    let x27 = sub(x135, r[20]);
    let x137 = mul(x91, r[136]);
    let x28 = sub(x137, r[21]);
    let x139 = mul(r[12], r[138]);
    let x29 = sub(x139, r[22]);
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[112] = x112;
}

fn moved(_: &mut [[f64; 1]]) {}
