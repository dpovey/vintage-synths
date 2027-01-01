//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x78fd08004dd23c4,
    order: &[(0, 0), (2, 2), (3, 3), (6, 6), (1, 1), (4, 4), (5, 5)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 71, bunches: 1, kinds: [1, 1, 1], side: Side { slope: 2, rest: 4, solved: 6, now: 8, next: 10, divisors: 12, end: 14 }, outputs: 1 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 71] = r.first_chunk_mut().unwrap();
    let x30 = sub(r[29], r[9]);
    let x32 = more(r[8], r[31], r[26]);
    let x35 = mul(r[34], x32);
    let x40 = mul(r[39], x30);
    let x43 = mul(r[42], r[28]);
    let x46 = mul(r[45], r[28]);
    let x56 = less(x30, r[55], r[28]);
    r[32] = x32;
    r[35] = x35;
    r[40] = x40;
    r[43] = x43;
    r[46] = x46;
    r[56] = x56;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 71] = r.first_chunk_mut().unwrap();
    let x15 = add(r[14], r[2]);
    let x16 = add(r[9], r[4]);
    let x18 = mul(r[2], r[17]);
    let x20 = add(r[19], x18);
    let x21 = add(r[2], x18);
    let x22 = add(x15, x18);
    let x24 = mul(r[4], r[23]);
    let x25 = add(x16, x24);
    let x12 = add(x20, r[33]);
    let x36 = sub(r[35], x24);
    let x38 = add(x22, r[37]);
    let x41 = sub(x25, r[40]);
    let x44 = sub(x36, r[43]);
    let x47 = sub(x41, r[46]);
    let x48 = inverse(x12);
    let x49 = mul(x21, x48);
    let x13 = less(x38, x49, x18);
    let x50 = more(x47, x49, x44);
    let x51 = inverse(x13);
    let x52 = mul(x50, x51);
    let x53 = more(x44, x18, x52);
    let x54 = mul(x53, x48);
    let x6 = sub(x54, x52);
    r[6] = x6;
    r[12] = x12;
    r[13] = x13;
    r[52] = x52;
    r[54] = x54;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 71] = r.first_chunk_mut().unwrap();
    let x58 = less(r[56], r[57], r[52]);
    let x60 = mul(x58, r[59]);
    let x62 = more(r[32], r[61], r[54]);
    let x64 = mul(x62, r[63]);
    let x65 = add(r[26], x64);
    let x67 = mul(x65, r[66]);
    let x10 = sub(x67, r[8]);
    let x68 = sub(r[52], x60);
    let x70 = mul(x68, r[69]);
    let x11 = sub(x70, r[9]);
    r[10] = x10;
    r[11] = x11;
    r[60] = x60;
}

fn moved(_: &mut [[f64; 2]]) {}
