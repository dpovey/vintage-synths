//! Made from `../voices.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xb9a9e36f4543d65c,
    order: &[(4, 4), (0, 0), (1, 1), (2, 2), (5, 5), (6, 6), (3, 3)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 52, bunches: 0, kinds: [0, 0, 0, 0, 0], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 2, divisors: 4, end: 4 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 52] = r.first_chunk_mut().unwrap();
    let x4 = add(r[0], r[1]);
    let x19 = less(r[0], r[18], r[12]);
    let x21 = less(r[1], r[20], r[13]);
    let x23 = more(x4, r[22], r[14]);
    let x27 = more(x23, r[26], x19);
    let x31 = more(x27, r[30], x21);
    let x33 = mul(x31, r[32]);
    let x35 = more(x21, r[34], x33);
    let x37 = mul(x35, r[36]);
    let x39 = more(x19, r[38], x33);
    let x41 = mul(x39, r[40]);
    let x42 = mul(r[5], x33);
    let x43 = mul(x42, r[15]);
    let x44 = add(x41, x33);
    let x46 = mul(x44, r[45]);
    let x2 = sub(x46, r[0]);
    let x47 = add(x37, x33);
    let x49 = mul(x47, r[48]);
    let x3 = sub(x49, r[1]);
    let x51 = sub(r[50], x43);
    r[2] = x2;
    r[3] = x3;
    r[51] = x51;
}

fn round(_: &mut [[f64; 1]]) {}

fn end(_: &mut [[f64; 1]]) {}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 52] = r.first_chunk_mut().unwrap();
    let x7 = add(r[6], r[5]);
    let x9 = add(r[8], r[5]);
    let x11 = add(x9, r[10]);
    let x15 = inverse(x11);
    let x16 = mul(r[5], x15);
    let x17 = less(x7, x16, r[5]);
    let x25 = add(x17, r[24]);
    let x29 = add(x25, r[28]);
    let x32 = inverse(x29);
    r[15] = x15;
    r[32] = x32;
}
