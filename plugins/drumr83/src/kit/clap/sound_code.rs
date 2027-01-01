//! Made from `clap.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x56767cd68d1beb2a,
    order: &[(10, 15), (8, 8), (9, 9), (6, 5), (7, 7), (0, 0), (2, 2), (3, 3), (1, 1), (4, 4), (5, 6), (11, 11), (12, 12), (15, 10), (13, 13), (14, 14)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 138, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 23, divisors: 30, end: 32 }, outputs: 2 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 138] = r.first_chunk_mut().unwrap();
    let x32 = add(r[16], r[17]);
    let x68 = mul(r[67], r[66]);
    let x71 = less(x32, r[70], r[64]);
    let x73 = more(r[16], r[72], x71);
    let x75 = less(r[20], r[74], x73);
    let x77 = more(r[21], r[76], x75);
    let x80 = mul(r[79], x77);
    let x97 = mul(x73, r[96]);
    let x99 = more(x71, r[98], x97);
    let x101 = mul(x99, r[100]);
    let x103 = less(r[18], r[102], x97);
    let x105 = mul(x103, r[104]);
    let x107 = less(r[19], r[106], r[65]);
    let x109 = mul(x107, r[108]);
    let x111 = mul(r[110], x105);
    let x113 = mul(x111, r[112]);
    let x115 = mul(r[114], x109);
    let x122 = mul(x101, r[121]);
    let x23 = sub(x122, r[16]);
    let x123 = add(x101, x97);
    let x125 = mul(x123, r[124]);
    let x24 = sub(x125, r[17]);
    let x126 = sub(x105, x97);
    let x128 = mul(x126, r[127]);
    let x25 = sub(x128, r[18]);
    let x130 = mul(x109, r[129]);
    let x26 = sub(x130, r[19]);
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[68] = x68;
    r[75] = x75;
    r[77] = x77;
    r[80] = x80;
    r[97] = x97;
    r[113] = x113;
    r[115] = x115;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 138] = r.first_chunk_mut().unwrap();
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
    let x46 = sub(r[22], r[68]);
    let x61 = add(x45, x60);
    let x69 = sub(x46, x61);
    let x84 = more(x69, x83, x81);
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
    let r: &mut [[f64; 1]; 138] = r.first_chunk_mut().unwrap();
    let x37 = sub(r[8], r[19]);
    let x42 = add(r[4], r[39]);
    let x47 = add(x37, r[45]);
    let x48 = sub(r[5], x42);
    let x52 = sub(x47, r[9]);
    let x89 = less(r[77], r[88], r[87]);
    let x91 = mul(x89, r[90]);
    let x93 = more(r[75], r[92], x91);
    let x95 = mul(x93, r[94]);
    let x116 = sub(x52, r[115]);
    let x117 = more(x116, r[5], r[87]);
    let x118 = less(x117, x48, r[12]);
    let x120 = mul(x118, r[119]);
    let x131 = sub(x95, r[97]);
    let x133 = mul(x131, r[132]);
    let x27 = sub(x133, r[20]);
    let x135 = mul(x91, r[134]);
    let x28 = sub(x135, r[21]);
    let x137 = mul(r[12], r[136]);
    let x29 = sub(x137, r[22]);
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[120] = x120;
}

fn moved(_: &mut [[f64; 1]]) {}
