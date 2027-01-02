//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xf40269f78f337711,
    order: &[(4, 4), (1, 1), (6, 6), (8, 8), (11, 11), (2, 2), (10, 10), (9, 9), (5, 5), (3, 3), (7, 7), (0, 0)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 124, bunches: 1, kinds: [0, 0, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 21, divisors: 26, end: 27 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 124] = r.first_chunk_mut().unwrap();
    let x27 = add(r[18], r[19]);
    let x54 = more(r[17], r[53], r[38]);
    let x56 = more(r[20], r[55], r[20]);
    let x58 = less(x27, r[57], r[39]);
    let x62 = more(x58, r[61], r[19]);
    let x68 = more(x62, r[64], x54);
    let x76 = mul(r[71], x68);
    let x78 = mul(r[73], r[40]);
    let x82 = more(x68, r[66], r[40]);
    let x87 = more(x54, r[86], r[40]);
    r[56] = x56;
    r[76] = x76;
    r[78] = x78;
    r[82] = x82;
    r[87] = x87;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 124] = r.first_chunk_mut().unwrap();
    let x34 = add(r[33], r[4]);
    let x36 = sub(r[5], r[75]);
    let x26 = add(x34, x36);
    let x80 = inverse(x26);
    let x35 = sub(r[16], r[8]);
    let x37 = sub(r[9], r[76]);
    let x77 = less(r[78], r[5], r[41]);
    let x79 = add(x35, x37);
    let x81 = sub(x79, x77);
    let x12 = mul(x81, x80);
    let x13 = sub(r[41], x12);
    r[12] = x12;
    r[13] = x13;
    r[26] = x26;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 124] = r.first_chunk_mut().unwrap();
    let x84 = less(r[82], r[83], r[12]);
    let x85 = mul(x84, r[69]);
    let x88 = more(r[87], r[49], x85);
    let x89 = mul(x88, r[63]);
    let x91 = more(r[19], r[90], x85);
    let x93 = more(x91, r[92], r[12]);
    let x95 = mul(x93, r[94]);
    let x97 = less(r[56], r[96], r[12]);
    let x99 = mul(x97, r[98]);
    let x101 = more(r[20], r[100], x99);
    let x103 = mul(x101, r[102]);
    let x109 = mul(r[12], r[108]);
    let x21 = sub(x109, r[16]);
    let x110 = add(r[38], x89);
    let x112 = mul(x110, r[111]);
    let x22 = sub(x112, r[17]);
    let x113 = sub(x85, r[12]);
    let x115 = mul(x113, r[114]);
    let x23 = sub(x115, r[18]);
    let x116 = add(x85, x95);
    let x118 = mul(x116, r[117]);
    let x24 = sub(x118, r[19]);
    let x119 = add(x99, x103);
    let x121 = mul(x119, r[120]);
    let x25 = sub(x121, r[20]);
    let x123 = sub(r[122], x103);
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[123] = x123;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 124] = r.first_chunk_mut().unwrap();
    let x30 = add(r[29], r[28]);
    let x32 = add(r[31], r[28]);
    let x42 = inverse(x30);
    let x43 = mul(r[28], x42);
    let x44 = less(x32, x43, r[28]);
    let x46 = mul(x43, r[45]);
    let x48 = mul(r[47], x42);
    let x49 = mul(x48, r[28]);
    let x52 = less(r[50], x48, r[51]);
    let x60 = add(x44, r[59]);
    let x63 = inverse(x52);
    let x64 = mul(x46, x63);
    let x66 = mul(x64, r[65]);
    let x67 = less(x60, x64, x49);
    let x69 = inverse(x67);
    let x71 = mul(r[70], x69);
    let x73 = more(r[72], x71, x66);
    let x75 = mul(x71, r[74]);
    r[49] = x49;
    r[63] = x63;
    r[64] = x64;
    r[66] = x66;
    r[69] = x69;
    r[71] = x71;
    r[73] = x73;
    r[75] = x75;
}
