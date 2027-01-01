//! Made from `../gates.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xb88f3a842c32a75c,
    order: &[(2, 2), (1, 1), (8, 8), (4, 4), (0, 0), (9, 9), (3, 3), (7, 7), (6, 6), (5, 5)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 135, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 20, divisors: 24, end: 29 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 135] = r.first_chunk_mut().unwrap();
    let x29 = add(r[17], r[18]);
    let x63 = more(r[18], r[62], r[61]);
    let x65 = mul(r[64], r[60]);
    let x69 = mul(r[68], x63);
    let x74 = mul(r[73], r[16]);
    let x79 = mul(r[78], r[16]);
    let x82 = mul(r[81], r[59]);
    let x85 = mul(r[84], r[59]);
    r[29] = x29;
    r[63] = x63;
    r[65] = x65;
    r[69] = x69;
    r[74] = x74;
    r[79] = x79;
    r[82] = x82;
    r[85] = x85;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 135] = r.first_chunk_mut().unwrap();
    let x31 = mul(r[4], r[30]);
    let x35 = mul(r[8], r[34]);
    let x41 = mul(r[5], r[40]);
    let x36 = sub(r[4], r[5]);
    let x43 = sub(x36, x41);
    let x46 = mul(r[9], r[45]);
    let x24 = add(r[56], r[7]);
    let x58 = sub(r[11], r[19]);
    let x66 = sub(x58, r[65]);
    let x51 = add(r[50], r[6]);
    let x26 = add(r[67], x51);
    let x53 = add(r[29], r[10]);
    let x70 = add(r[69], x53);
    let x87 = inverse(x24);
    let x88 = mul(r[7], x87);
    let x55 = add(r[54], r[7]);
    let x72 = add(r[71], x55);
    let x25 = less(x72, x88, r[7]);
    let x57 = sub(r[16], r[11]);
    let x75 = add(r[74], x57);
    let x89 = more(x75, x88, x66);
    let x90 = inverse(x25);
    let x92 = mul(r[91], x90);
    let x96 = inverse(x26);
    let x97 = mul(r[6], x96);
    let x38 = add(r[37], r[5]);
    let x44 = add(r[6], x41);
    let x49 = add(x38, x44);
    let x27 = less(x49, x97, r[6]);
    let x39 = sub(r[9], r[8]);
    let x48 = add(r[10], r[85]);
    let x52 = add(x46, x39);
    let x86 = sub(x52, x48);
    let x98 = more(x86, x97, x70);
    let x99 = inverse(x27);
    let x100 = mul(x41, x99);
    let x33 = add(r[32], r[76]);
    let x42 = add(x31, x41);
    let x77 = add(x33, x42);
    let x94 = less(x77, x92, r[93]);
    let x28 = more(x94, x100, x43);
    let x47 = sub(r[79], r[82]);
    let x80 = add(x35, x46);
    let x83 = sub(x47, x80);
    let x95 = less(x83, x92, x89);
    let x101 = more(x95, x100, x98);
    let x102 = inverse(x28);
    let x12 = mul(x101, x102);
    let x103 = less(x98, x43, x12);
    let x104 = mul(x103, x99);
    let x105 = more(x70, r[6], x104);
    let x106 = mul(x105, x96);
    let x108 = less(x89, r[107], x12);
    let x109 = mul(x108, x90);
    let x110 = more(x66, r[7], x109);
    let x111 = mul(x110, x87);
    let x13 = sub(x12, x104);
    let x14 = sub(x104, x106);
    let x15 = sub(x109, x111);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[106] = x106;
    r[109] = x109;
    r[111] = x111;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 135] = r.first_chunk_mut().unwrap();
    let x113 = more(r[16], r[112], r[109]);
    let x115 = more(x113, r[114], r[12]);
    let x117 = mul(x115, r[116]);
    let x119 = more(r[63], r[118], r[106]);
    let x121 = mul(x119, r[120]);
    let x122 = add(r[109], x117);
    let x124 = mul(x122, r[123]);
    let x20 = sub(x124, r[16]);
    let x126 = mul(r[106], r[125]);
    let x21 = sub(x126, r[17]);
    let x127 = add(r[106], x121);
    let x129 = mul(x127, r[128]);
    let x22 = sub(x129, r[18]);
    let x130 = sub(r[60], r[111]);
    let x132 = mul(x130, r[131]);
    let x23 = sub(x132, r[19]);
    let x134 = sub(r[133], x121);
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[134] = x134;
}

fn moved(_: &mut [[f64; 1]]) {}
