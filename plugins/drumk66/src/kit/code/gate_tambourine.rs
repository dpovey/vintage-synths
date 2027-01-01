//! Made from `../gates.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xdd8b721ddcb1c794,
    order: &[(2, 2), (0, 0), (1, 1), (5, 5), (7, 7), (3, 3), (8, 8), (6, 4), (4, 6)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 120, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 19, divisors: 22, end: 26 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 120] = r.first_chunk_mut().unwrap();
    let x60 = mul(r[59], r[58]);
    let x63 = mul(r[62], r[56]);
    let x66 = mul(r[65], r[56]);
    let x69 = mul(r[68], r[57]);
    let x74 = mul(r[73], r[16]);
    let x79 = mul(r[78], r[16]);
    r[60] = x60;
    r[63] = x63;
    r[66] = x66;
    r[69] = x69;
    r[74] = x74;
    r[79] = x79;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 120] = r.first_chunk_mut().unwrap();
    let x30 = mul(r[4], r[29]);
    let x34 = mul(r[8], r[33]);
    let x39 = mul(r[5], r[38]);
    let x35 = sub(r[4], r[5]);
    let x41 = sub(x35, x39);
    let x44 = mul(r[9], r[43]);
    let x22 = add(r[48], r[6]);
    let x24 = add(r[53], r[7]);
    let x50 = add(r[17], r[10]);
    let x61 = sub(x50, r[60]);
    let x55 = sub(r[11], r[18]);
    let x70 = sub(x55, r[69]);
    let x81 = inverse(x22);
    let x82 = mul(r[6], x81);
    let x36 = add(r[28], r[5]);
    let x42 = add(r[6], x39);
    let x47 = add(x36, x42);
    let x23 = less(x47, x82, r[6]);
    let x37 = sub(r[9], r[8]);
    let x46 = add(r[10], r[63]);
    let x49 = add(x44, x37);
    let x64 = sub(x49, x46);
    let x83 = more(x64, x82, x61);
    let x84 = inverse(x23);
    let x85 = mul(x39, x84);
    let x32 = add(r[31], r[76]);
    let x40 = add(x30, x39);
    let x77 = add(x32, x40);
    let x86 = more(x77, x85, x41);
    let x45 = sub(r[79], r[66]);
    let x67 = add(x34, x44);
    let x80 = sub(x45, x67);
    let x87 = more(x80, x85, x83);
    let x88 = inverse(x24);
    let x89 = mul(r[7], x88);
    let x52 = add(r[51], r[7]);
    let x72 = add(r[71], x52);
    let x90 = less(x72, x89, r[7]);
    let x93 = mul(x90, r[92]);
    let x25 = less(r[94], x93, x86);
    let x54 = sub(r[16], r[11]);
    let x75 = add(r[74], x54);
    let x91 = more(x75, x89, x70);
    let x95 = less(x91, x93, x87);
    let x96 = inverse(x25);
    let x12 = mul(x95, x96);
    let x97 = less(x87, x86, x12);
    let x99 = mul(x97, r[98]);
    let x100 = more(x70, r[7], x99);
    let x101 = mul(x100, x88);
    let x102 = less(x83, x41, x12);
    let x103 = mul(x102, x84);
    let x104 = more(x61, r[6], x103);
    let x105 = mul(x104, x81);
    let x13 = sub(x12, x103);
    let x14 = sub(x103, x105);
    let x15 = sub(x99, x101);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[99] = x99;
    r[101] = x101;
    r[105] = x105;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 120] = r.first_chunk_mut().unwrap();
    let x107 = more(r[16], r[106], r[99]);
    let x109 = more(x107, r[108], r[12]);
    let x111 = mul(x109, r[110]);
    let x112 = add(r[99], x111);
    let x114 = mul(x112, r[113]);
    let x19 = sub(x114, r[16]);
    let x116 = mul(r[105], r[115]);
    let x20 = sub(x116, r[17]);
    let x117 = sub(r[57], r[101]);
    let x119 = mul(x117, r[118]);
    let x21 = sub(x119, r[18]);
    r[19] = x19;
    r[20] = x20;
    r[21] = x21;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 120] = r.first_chunk_mut().unwrap();
    let x28 = add(r[27], r[26]);
    r[28] = x28;
}
