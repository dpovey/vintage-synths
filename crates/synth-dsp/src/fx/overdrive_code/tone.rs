//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x8bdb227f0077c154,
    order: &[(0, 0), (4, 7), (7, 4), (1, 1), (2, 2), (6, 6), (3, 3), (5, 5)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 56, bunches: 0, kinds: [0, 0, 0, 0, 0], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 4, divisors: 8, end: 8 }, outputs: 2 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 56] = r.first_chunk_mut().unwrap();
    let x8 = add(r[0], r[1]);
    let x22 = less(x8, r[21], r[19]);
    let x24 = less(x22, r[23], r[18]);
    let x28 = more(r[2], r[27], r[2]);
    let x32 = more(x28, r[30], x24);
    let x34 = mul(x32, r[33]);
    let x35 = more(x24, r[9], x34);
    let x36 = mul(x35, r[29]);
    let x38 = more(r[2], r[37], x34);
    let x40 = mul(x38, r[39]);
    let x41 = less(r[3], r[17], x36);
    let x42 = more(x41, r[14], x34);
    let x44 = mul(x42, r[43]);
    let x46 = mul(x36, r[45]);
    let x4 = sub(x46, r[0]);
    let x47 = sub(x36, r[19]);
    let x49 = mul(x47, r[48]);
    let x5 = sub(x49, r[1]);
    let x50 = add(x34, x40);
    let x52 = mul(x50, r[51]);
    let x6 = sub(x52, r[2]);
    let x53 = sub(x36, x44);
    let x55 = mul(x53, r[54]);
    let x7 = sub(x55, r[3]);
    r[4] = x4;
    r[5] = x5;
    r[6] = x6;
    r[7] = x7;
    r[36] = x36;
    r[44] = x44;
}

fn round(_: &mut [[f64; 2]]) {}

fn end(_: &mut [[f64; 2]]) {}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 56] = r.first_chunk_mut().unwrap();
    let x11 = add(r[10], r[9]);
    let x13 = add(r[12], r[9]);
    let x15 = add(x13, r[14]);
    let x17 = add(r[16], r[14]);
    let x20 = add(r[9], r[14]);
    let x26 = add(x15, r[25]);
    let x29 = inverse(x11);
    let x30 = mul(x20, x29);
    let x31 = less(x26, x30, r[9]);
    let x33 = inverse(x31);
    r[17] = x17;
    r[29] = x29;
    r[30] = x30;
    r[33] = x33;
}
