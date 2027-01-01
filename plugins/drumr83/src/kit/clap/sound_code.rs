//! Made from `clap.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x13ab2f2bc4cee039,
    order: &[(12, 12), (11, 11), (5, 4), (8, 9), (6, 6), (2, 2), (0, 0), (1, 1), (13, 13), (3, 3), (10, 10), (4, 5), (14, 14), (9, 8), (15, 15), (7, 7)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 140, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 23, divisors: 30, end: 32 }, outputs: 2 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 140] = r.first_chunk_mut().unwrap();
    let x32 = add(r[17], r[18]);
    let x68 = less(x32, r[67], r[64]);
    let x70 = more(r[22], r[69], r[21]);
    let x72 = mul(r[71], r[66]);
    let x75 = more(r[17], r[74], x68);
    let x77 = more(x70, r[76], x75);
    let x80 = mul(r[79], x77);
    let x93 = mul(x75, r[92]);
    let x95 = more(x68, r[94], x93);
    let x97 = mul(x95, r[96]);
    let x99 = less(r[21], r[98], x93);
    let x105 = less(r[20], r[104], r[65]);
    let x107 = mul(x105, r[106]);
    let x109 = mul(r[108], x107);
    let x116 = less(r[19], r[115], x93);
    let x118 = mul(x116, r[117]);
    let x120 = mul(r[119], x118);
    let x122 = mul(x120, r[121]);
    let x126 = mul(x97, r[125]);
    let x24 = sub(x126, r[17]);
    let x127 = add(x97, x93);
    let x129 = mul(x127, r[128]);
    let x25 = sub(x129, r[18]);
    let x130 = sub(x118, x93);
    let x132 = mul(x130, r[131]);
    let x26 = sub(x132, r[19]);
    let x134 = mul(x107, r[133]);
    let x27 = sub(x134, r[20]);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[72] = x72;
    r[77] = x77;
    r[80] = x80;
    r[93] = x93;
    r[99] = x99;
    r[109] = x109;
    r[122] = x122;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 140] = r.first_chunk_mut().unwrap();
    let x39 = mul(r[4], r[38]);
    let x45 = mul(r[8], r[44]);
    let x55 = mul(r[5], r[54]);
    let x49 = sub(r[4], r[5]);
    let x57 = sub(x49, x55);
    let x60 = mul(r[9], r[59]);
    let x51 = add(r[50], r[5]);
    let x58 = add(r[78], x55);
    let x30 = add(x51, x58);
    let x53 = sub(r[9], r[8]);
    let x62 = sub(x60, r[80]);
    let x81 = add(x53, x62);
    let x82 = inverse(x30);
    let x83 = mul(x55, x82);
    let x41 = add(r[40], x39);
    let x56 = add(x55, x41);
    let x31 = more(x56, x83, x57);
    let x46 = sub(r[16], r[72]);
    let x61 = add(x45, x60);
    let x73 = sub(x46, x61);
    let x84 = more(x73, x83, x81);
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
    let r: &mut [[f64; 1]; 140] = r.first_chunk_mut().unwrap();
    let x37 = sub(r[8], r[20]);
    let x42 = add(r[4], r[39]);
    let x47 = add(x37, r[45]);
    let x48 = sub(r[5], x42);
    let x52 = sub(x47, r[9]);
    let x89 = less(r[77], r[88], r[87]);
    let x91 = mul(x89, r[90]);
    let x101 = more(r[99], r[100], x91);
    let x103 = mul(x101, r[102]);
    let x110 = sub(x52, r[109]);
    let x111 = less(x110, x48, r[12]);
    let x112 = more(x111, r[5], r[87]);
    let x114 = mul(x112, r[113]);
    let x124 = mul(r[12], r[123]);
    let x23 = sub(x124, r[16]);
    let x135 = sub(x103, r[93]);
    let x137 = mul(x135, r[136]);
    let x28 = sub(x137, r[21]);
    let x139 = mul(x91, r[138]);
    let x29 = sub(x139, r[22]);
    r[23] = x23;
    r[28] = x28;
    r[29] = x29;
    r[114] = x114;
}

fn moved(_: &mut [[f64; 1]]) {}
