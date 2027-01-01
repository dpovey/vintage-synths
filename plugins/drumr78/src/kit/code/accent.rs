//! Made from `../swell.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x52bbe033e50f558c,
    order: &[(9, 9), (0, 0), (8, 8), (2, 2), (3, 3), (1, 1), (11, 11), (4, 4), (6, 5), (10, 10), (7, 7), (5, 6)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 154, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 18, divisors: 20, end: 25 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 154] = r.first_chunk_mut().unwrap();
    let x90 = less(r[16], r[89], r[65]);
    let x96 = mul(r[93], x90);
    let x99 = mul(r[98], r[64]);
    r[90] = x90;
    r[96] = x96;
    r[99] = x99;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 154] = r.first_chunk_mut().unwrap();
    let x37 = mul(r[5], r[36]);
    let x39 = add(r[38], x37);
    let x40 = add(r[5], x37);
    let x43 = mul(r[9], r[42]);
    let x56 = mul(r[6], r[55]);
    let x59 = add(r[6], x56);
    let x53 = add(r[52], r[6]);
    let x20 = add(x56, x53);
    let x61 = mul(r[10], r[60]);
    let x29 = add(r[28], r[4]);
    let x21 = sub(x29, r[95]);
    let x32 = add(r[16], r[8]);
    let x97 = add(r[96], x32);
    let x62 = sub(r[10], r[99]);
    let x100 = add(x61, x62);
    let x101 = inverse(x20);
    let x102 = mul(x56, x101);
    let x58 = sub(r[57], r[75]);
    let x76 = sub(x56, r[87]);
    let x88 = add(x58, x76);
    let x22 = less(x88, x102, x59);
    let x103 = less(x61, x102, x100);
    let x104 = inverse(x21);
    let x105 = mul(r[4], x104);
    let x31 = add(r[30], r[4]);
    let x106 = less(x31, x105, r[4]);
    let x109 = mul(x106, r[108]);
    let x112 = mul(x109, x37);
    let x114 = inverse(x22);
    let x115 = mul(r[83], x114);
    let x35 = add(r[34], r[5]);
    let x41 = sub(x37, r[81]);
    let x82 = add(x35, x41);
    let x23 = less(x82, x115, r[86]);
    let x44 = add(r[9], x43);
    let x116 = less(x44, x115, x103);
    let x117 = inverse(x23);
    let x118 = mul(x112, x117);
    let x111 = less(r[110], x109, x39);
    let x24 = more(x111, x118, x40);
    let x33 = add(r[17], r[8]);
    let x107 = less(x33, x105, x97);
    let x113 = more(x107, x109, x43);
    let x119 = less(x113, x118, x116);
    let x120 = inverse(x24);
    let x121 = mul(x119, x120);
    let x122 = more(x116, x40, x121);
    let x123 = mul(x122, x117);
    let x124 = less(x103, r[86], x123);
    let x125 = mul(x124, x114);
    let x126 = more(x43, x39, x121);
    let x127 = less(x126, x37, x123);
    let x129 = mul(x127, r[128]);
    let x130 = more(x97, r[4], x129);
    let x131 = mul(x130, x104);
    let x132 = less(x100, x59, x125);
    let x133 = mul(x132, x101);
    let x12 = sub(x129, x131);
    let x13 = sub(x121, x123);
    let x145 = sub(r[146], x125);
    let x14 = sub(x145, x133);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[129] = x129;
    r[131] = x131;
    r[133] = x133;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 154] = r.first_chunk_mut().unwrap();
    let x135 = more(r[90], r[134], r[131]);
    let x136 = mul(x135, r[91]);
    let x147 = add(x136, r[131]);
    let x149 = mul(x147, r[148]);
    let x18 = sub(x149, r[16]);
    let x151 = mul(r[129], r[150]);
    let x152 = add(x151, r[17]);
    let x19 = sub(r[153], x152);
    r[18] = x18;
    r[19] = x19;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 154] = r.first_chunk_mut().unwrap();
    let x27 = add(r[26], r[25]);
    let x47 = add(r[46], r[45]);
    let x49 = add(r[48], r[45]);
    let x51 = add(x49, r[50]);
    let x66 = inverse(x51);
    let x67 = mul(r[45], x66);
    let x68 = less(x47, x67, r[45]);
    let x70 = mul(x67, r[69]);
    let x72 = mul(r[71], x66);
    let x73 = mul(x72, r[45]);
    let x75 = mul(x72, r[74]);
    let x77 = inverse(x68);
    let x79 = mul(r[78], x77);
    let x81 = mul(x79, r[80]);
    let x83 = mul(x79, x70);
    let x84 = mul(x73, x77);
    let x86 = mul(x84, r[85]);
    let x87 = mul(x84, x70);
    let x91 = inverse(x27);
    let x93 = mul(r[92], x91);
    let x95 = mul(x93, r[94]);
    r[75] = x75;
    r[81] = x81;
    r[83] = x83;
    r[86] = x86;
    r[87] = x87;
    r[91] = x91;
    r[93] = x93;
    r[95] = x95;
}
