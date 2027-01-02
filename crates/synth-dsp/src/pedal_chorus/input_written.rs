//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xd63487dc3837c076,
    order: &[(5, 5), (7, 7), (1, 1), (9, 9), (2, 2), (11, 11), (10, 6), (6, 10), (0, 0), (8, 4), (3, 3), (4, 8)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 155, bunches: 2, kinds: [1, 1, 2, 2, 2], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 37, divisors: 42, end: 44 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 155] = r.first_chunk_mut().unwrap();
    let x44 = sub(r[35], r[34]);
    let x66 = more(r[33], r[65], r[62]);
    let x69 = mul(r[68], x66);
    let x72 = mul(r[71], r[63]);
    let x75 = mul(r[74], r[63]);
    let x78 = more(r[36], r[77], r[35]);
    let x80 = more(x44, r[79], r[35]);
    let x82 = less(x78, r[81], x80);
    let x84 = mul(r[83], x80);
    let x89 = mul(r[88], x82);
    let x94 = mul(r[93], x82);
    r[66] = x66;
    r[69] = x69;
    r[72] = x72;
    r[75] = x75;
    r[80] = x80;
    r[82] = x82;
    r[84] = x84;
    r[89] = x89;
    r[94] = x94;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 155] = r.first_chunk_mut().unwrap();
    let x49 = mul(r[8], r[48]);
    let x52 = add(r[8], x49);
    let x55 = mul(r[16], r[54]);
    let x51 = add(r[50], r[67]);
    let x42 = add(x49, x51);
    let x46 = add(r[45], r[8]);
    let x53 = add(r[86], x49);
    let x87 = add(x46, x53);
    let x58 = add(r[57], r[12]);
    let x60 = add(r[13], r[91]);
    let x92 = add(x58, x60);
    let x59 = sub(r[32], r[20]);
    let x61 = sub(r[21], r[75]);
    let x76 = add(r[84], r[94]);
    let x85 = more(x59, r[13], r[64]);
    let x95 = sub(x61, x76);
    let x96 = add(x95, x85);
    let x98 = mul(x49, r[97]);
    let x99 = mul(x98, x92);
    let x70 = sub(r[69], r[72]);
    let x73 = sub(x70, x55);
    let x100 = more(x73, x98, x96);
    let x102 = mul(x87, r[101]);
    let x106 = inverse(x42);
    let x107 = mul(x52, x106);
    let x104 = less(r[103], x102, x92);
    let x43 = more(x104, x107, x99);
    let x47 = add(r[34], r[16]);
    let x56 = sub(x55, r[89]);
    let x90 = add(x47, x56);
    let x105 = less(x90, x102, x96);
    let x108 = more(x105, x107, x100);
    let x109 = inverse(x43);
    let x28 = mul(x108, x109);
    let x110 = less(x100, x99, x28);
    let x111 = mul(x110, x106);
    let x112 = less(x96, x92, x28);
    let x114 = mul(x112, r[113]);
    let x24 = sub(x111, x114);
    let x29 = sub(r[64], x28);
    r[24] = x24;
    r[28] = x28;
    r[29] = x29;
    r[42] = x42;
    r[43] = x43;
    r[111] = x111;
    r[114] = x114;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 155] = r.first_chunk_mut().unwrap();
    let x116 = less(r[82], r[115], r[114]);
    let x118 = less(x116, r[117], r[28]);
    let x120 = mul(x118, r[119]);
    let x122 = less(r[80], r[121], r[114]);
    let x124 = less(x122, r[123], x120);
    let x126 = mul(x124, r[125]);
    let x128 = more(r[35], r[127], x126);
    let x130 = more(x128, r[129], x120);
    let x132 = mul(x130, r[131]);
    let x134 = more(r[66], r[133], r[111]);
    let x136 = mul(x134, r[135]);
    let x142 = mul(r[28], r[141]);
    let x37 = sub(x142, r[32]);
    let x143 = add(r[62], x136);
    let x145 = mul(x143, r[144]);
    let x38 = sub(x145, r[33]);
    let x146 = sub(r[114], x120);
    let x148 = mul(x146, r[147]);
    let x39 = sub(x148, r[34]);
    let x149 = add(x120, x132);
    let x151 = mul(x149, r[150]);
    let x40 = sub(x151, r[35]);
    let x152 = sub(x126, r[28]);
    let x154 = mul(x152, r[153]);
    let x41 = sub(x154, r[36]);
    r[37] = x37;
    r[38] = x38;
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
}

fn moved(_: &mut [[f64; 1]]) {}
