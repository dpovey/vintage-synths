//! Made from `threefold_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xb7ae987b21efdb0,
    order: &[(8, 8), (7, 7), (5, 5), (6, 6), (0, 0), (2, 2), (9, 9), (1, 1), (4, 4), (3, 3)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 101, bunches: 1, kinds: [0, 0, 0, 1, 1], side: Side { slope: 2, rest: 4, solved: 6, now: 8, next: 13, divisors: 18, end: 19 }, outputs: 1 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 101] = r.first_chunk_mut().unwrap();
    let x19 = sub(r[9], r[8]);
    let x20 = add(r[10], r[11]);
    let x21 = sub(x19, r[11]);
    let x22 = sub(x20, r[12]);
    let x35 = more(r[8], r[23], r[33]);
    let x42 = mul(r[38], x35);
    let x45 = less(x22, r[44], r[12]);
    let x47 = less(x45, r[46], r[34]);
    r[21] = x21;
    r[35] = x35;
    r[42] = x42;
    r[47] = x47;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 101] = r.first_chunk_mut().unwrap();
    let x27 = add(r[26], r[2]);
    let x31 = sub(x27, r[3]);
    let x49 = mul(x31, r[48]);
    let x30 = add(r[29], r[3]);
    let x41 = sub(x30, r[40]);
    let x18 = less(x41, x49, r[50]);
    let x28 = add(r[21], r[4]);
    let x32 = add(r[5], r[42]);
    let x43 = sub(x28, x32);
    let x51 = less(x43, x49, r[47]);
    let x52 = inverse(x18);
    let x53 = mul(x51, x52);
    let x55 = less(r[47], r[54], x53);
    let x57 = mul(x55, r[56]);
    let x6 = sub(r[85], x57);
    let x7 = sub(x53, x57);
    r[6] = x6;
    r[7] = x7;
    r[18] = x18;
    r[53] = x53;
    r[57] = x57;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 101] = r.first_chunk_mut().unwrap();
    let x59 = less(r[12], r[58], r[53]);
    let x61 = less(x59, r[60], r[57]);
    let x63 = mul(x61, r[62]);
    let x65 = less(r[35], r[64], r[53]);
    let x66 = mul(x65, r[36]);
    let x68 = mul(r[53], r[67]);
    let x86 = sub(x66, r[53]);
    let x88 = mul(x86, r[87]);
    let x13 = sub(x88, r[8]);
    let x90 = mul(r[53], r[89]);
    let x14 = sub(x90, r[9]);
    let x92 = mul(r[57], r[91]);
    let x15 = sub(x92, r[10]);
    let x93 = sub(r[57], r[53]);
    let x95 = mul(x93, r[94]);
    let x16 = sub(x95, r[11]);
    let x96 = sub(x63, r[57]);
    let x98 = mul(x96, r[97]);
    let x17 = sub(x98, r[12]);
    let x100 = sub(r[99], x68);
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[16] = x16;
    r[17] = x17;
    r[100] = x100;
}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 101] = r.first_chunk_mut().unwrap();
    let x25 = add(r[24], r[23]);
    let x36 = inverse(x25);
    let x38 = mul(r[37], x36);
    let x40 = mul(x38, r[39]);
    r[36] = x36;
    r[38] = x38;
    r[40] = x40;
}
