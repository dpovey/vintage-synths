//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xa9bad1efec5429d5,
    order: &[(3, 3), (1, 1), (5, 5), (4, 4), (2, 2), (7, 7), (0, 0), (10, 10), (11, 11), (6, 6), (9, 9), (8, 8)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 158, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 22, divisors: 28, end: 33 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 158] = r.first_chunk_mut().unwrap();
    let x65 = mul(r[64], r[63]);
    let x68 = less(r[19], r[67], r[20]);
    let x70 = less(x68, r[69], r[16]);
    let x73 = mul(r[72], x70);
    let x78 = mul(r[77], r[17]);
    let x83 = mul(r[82], r[17]);
    let x86 = mul(r[85], r[62]);
    let x89 = mul(r[88], r[62]);
    r[65] = x65;
    r[70] = x70;
    r[73] = x73;
    r[78] = x78;
    r[83] = x83;
    r[86] = x86;
    r[89] = x89;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 158] = r.first_chunk_mut().unwrap();
    let x34 = mul(r[4], r[33]);
    let x38 = mul(r[8], r[37]);
    let x44 = mul(r[5], r[43]);
    let x39 = sub(r[4], r[5]);
    let x46 = sub(x39, x44);
    let x49 = mul(r[9], r[48]);
    let x29 = add(r[59], r[7]);
    let x61 = sub(r[11], r[21]);
    let x66 = sub(x61, r[65]);
    let x54 = add(r[53], r[6]);
    let x28 = add(r[71], x54);
    let x56 = add(r[18], r[10]);
    let x74 = sub(x56, r[73]);
    let x91 = inverse(x28);
    let x92 = mul(r[6], x91);
    let x41 = add(r[40], r[5]);
    let x47 = add(r[6], x44);
    let x52 = add(x41, x47);
    let x31 = less(x52, x92, r[6]);
    let x42 = sub(r[9], r[8]);
    let x51 = add(r[10], r[89]);
    let x55 = add(x49, x42);
    let x90 = sub(x55, x51);
    let x93 = more(x90, x92, x74);
    let x94 = inverse(x29);
    let x95 = mul(r[7], x94);
    let x58 = add(r[57], r[7]);
    let x76 = add(r[75], x58);
    let x30 = less(x76, x95, r[7]);
    let x60 = add(r[17], r[11]);
    let x79 = add(r[78], x60);
    let x96 = less(x79, x95, x66);
    let x97 = inverse(x30);
    let x99 = mul(r[98], x97);
    let x103 = inverse(x31);
    let x104 = mul(x44, x103);
    let x36 = add(r[35], r[80]);
    let x45 = add(x34, x44);
    let x81 = add(x36, x45);
    let x101 = less(x81, x99, r[100]);
    let x32 = more(x101, x104, x46);
    let x50 = add(r[83], r[86]);
    let x84 = add(x38, x49);
    let x87 = add(x50, x84);
    let x102 = less(x87, x99, x96);
    let x105 = less(x102, x104, x93);
    let x106 = inverse(x32);
    let x107 = mul(x105, x106);
    let x108 = more(x93, x46, x107);
    let x109 = mul(x108, x103);
    let x111 = less(x96, r[110], x107);
    let x112 = mul(x111, x97);
    let x113 = less(x66, r[7], x112);
    let x114 = mul(x113, x94);
    let x115 = more(x74, r[6], x109);
    let x116 = mul(x115, x91);
    let x12 = sub(r[139], x107);
    let x140 = sub(r[141], x107);
    let x13 = sub(x140, x109);
    let x14 = sub(x109, x116);
    let x142 = sub(r[143], x112);
    let x15 = sub(x142, x114);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[32] = x32;
    r[107] = x107;
    r[112] = x112;
    r[114] = x114;
    r[116] = x116;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 158] = r.first_chunk_mut().unwrap();
    let x118 = more(r[17], r[117], r[112]);
    let x120 = more(x118, r[119], r[107]);
    let x122 = mul(x120, r[121]);
    let x124 = less(r[70], r[123], r[116]);
    let x126 = mul(x124, r[125]);
    let x128 = less(r[16], r[127], x126);
    let x130 = mul(x128, r[129]);
    let x132 = less(r[20], r[131], x126);
    let x134 = mul(x132, r[133]);
    let x145 = mul(x130, r[144]);
    let x22 = sub(x145, r[16]);
    let x146 = add(x122, r[112]);
    let x148 = mul(x146, r[147]);
    let x23 = sub(x148, r[17]);
    let x150 = mul(r[116], r[149]);
    let x24 = sub(x150, r[18]);
    let x152 = mul(x126, r[151]);
    let x25 = sub(x152, r[19]);
    let x154 = mul(x134, r[153]);
    let x26 = sub(x154, r[20]);
    let x155 = sub(r[63], r[114]);
    let x157 = mul(x155, r[156]);
    let x27 = sub(x157, r[21]);
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[134] = x134;
}

fn moved(_: &mut [[f64; 1]]) {}
