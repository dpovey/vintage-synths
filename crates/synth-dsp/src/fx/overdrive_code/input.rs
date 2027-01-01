//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xa35d80caa22fbafc,
    order: &[(0, 0), (2, 2), (3, 3), (1, 1), (6, 6), (4, 4), (5, 5)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 68, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 2, rest: 4, solved: 6, now: 8, next: 10, divisors: 12, end: 14 }, outputs: 1 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 68] = r.first_chunk_mut().unwrap();
    let x30 = sub(r[29], r[9]);
    let x32 = more(r[8], r[31], r[26]);
    let x35 = mul(r[34], x32);
    let x38 = mul(r[37], r[28]);
    let x41 = less(x30, r[40], r[28]);
    let x45 = mul(r[44], x41);
    r[32] = x32;
    r[35] = x35;
    r[38] = x38;
    r[41] = x41;
    r[45] = x45;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 68] = r.first_chunk_mut().unwrap();
    let x18 = mul(r[2], r[17]);
    let x21 = add(r[2], x18);
    let x24 = mul(r[4], r[23]);
    let x20 = add(r[19], r[33]);
    let x12 = add(x18, x20);
    let x36 = sub(r[35], r[38]);
    let x39 = sub(x36, x24);
    let x47 = inverse(x12);
    let x48 = mul(x21, x47);
    let x15 = add(r[14], r[2]);
    let x22 = add(r[42], x18);
    let x43 = add(x15, x22);
    let x13 = less(x43, x48, x18);
    let x16 = add(r[9], r[4]);
    let x25 = sub(x24, r[45]);
    let x46 = add(x16, x25);
    let x49 = more(x46, x48, x39);
    let x50 = inverse(x13);
    let x51 = mul(x49, x50);
    let x52 = more(x39, x18, x51);
    let x53 = mul(x52, x47);
    let x6 = sub(x53, x51);
    r[6] = x6;
    r[12] = x12;
    r[13] = x13;
    r[51] = x51;
    r[53] = x53;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 68] = r.first_chunk_mut().unwrap();
    let x55 = less(r[41], r[54], r[51]);
    let x57 = mul(x55, r[56]);
    let x59 = more(r[32], r[58], r[53]);
    let x61 = mul(x59, r[60]);
    let x62 = add(r[26], x61);
    let x64 = mul(x62, r[63]);
    let x10 = sub(x64, r[8]);
    let x65 = sub(r[51], x57);
    let x67 = mul(x65, r[66]);
    let x11 = sub(x67, r[9]);
    r[10] = x10;
    r[11] = x11;
    r[57] = x57;
}

fn moved(_: &mut [[f64; 2]]) {}
