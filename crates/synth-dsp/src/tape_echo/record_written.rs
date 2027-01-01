//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xf3ffbdc9d32a48ac,
    order: &[(5, 5), (3, 4), (0, 0), (7, 7), (4, 1), (6, 6), (2, 3), (1, 2)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 72, bunches: 1, kinds: [0, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 19, divisors: 22, end: 22 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 72] = r.first_chunk_mut().unwrap();
    let x27 = mul(r[26], r[24]);
    let x29 = more(r[17], r[28], r[17]);
    let x31 = more(x27, r[30], r[25]);
    let x33 = mul(x31, r[32]);
    let x35 = more(x29, r[34], x33);
    let x37 = mul(x35, r[36]);
    let x39 = more(r[17], r[38], x37);
    let x41 = mul(x39, r[40]);
    let x43 = mul(r[42], r[25]);
    let x46 = mul(r[45], x33);
    let x49 = mul(r[48], x37);
    let x12 = sub(r[58], x41);
    let x64 = add(x37, x41);
    let x66 = mul(x64, r[65]);
    let x20 = sub(x66, r[17]);
    r[12] = x12;
    r[20] = x20;
    r[33] = x33;
    r[41] = x41;
    r[43] = x43;
    r[46] = x46;
    r[49] = x49;
}

fn round(_: &mut [[f64; 1]]) {}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 72] = r.first_chunk_mut().unwrap();
    let x23 = sub(r[16], r[8]);
    let x44 = sub(x23, r[43]);
    let x47 = add(x44, r[46]);
    let x50 = sub(x47, r[49]);
    let x51 = more(x50, r[4], r[41]);
    let x53 = mul(x51, r[52]);
    let x55 = more(r[18], r[54], x53);
    let x57 = mul(x55, r[56]);
    let x59 = add(r[33], x53);
    let x61 = mul(x59, r[60]);
    let x62 = add(x61, r[16]);
    let x19 = sub(r[63], x62);
    let x67 = add(x53, x57);
    let x69 = mul(x67, r[68]);
    let x21 = sub(x69, r[18]);
    let x71 = sub(r[70], x57);
    r[19] = x19;
    r[21] = x21;
    r[71] = x71;
}

fn moved(_: &mut [[f64; 1]]) {}
