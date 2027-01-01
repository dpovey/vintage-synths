//! Made from `../noises.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x1f87bd4be7541bdd,
    order: &[(3, 3), (1, 1), (6, 6), (4, 4), (0, 0), (2, 2), (5, 5)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 48, bunches: 0, kinds: [0, 0, 0, 0, 0], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 4, divisors: 8, end: 8 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 48] = r.first_chunk_mut().unwrap();
    let x11 = more(r[3], r[10], r[9]);
    let x13 = more(r[1], r[12], x11);
    let x15 = less(x13, r[14], r[0]);
    let x17 = more(r[2], r[16], r[8]);
    let x19 = more(x17, r[18], x15);
    let x21 = mul(x19, r[20]);
    let x23 = more(x15, r[22], x21);
    let x25 = mul(x23, r[24]);
    let x27 = less(r[0], r[26], x25);
    let x29 = mul(x27, r[28]);
    let x31 = more(x11, r[30], x25);
    let x33 = mul(x31, r[32]);
    let x39 = mul(x29, r[38]);
    let x4 = sub(x39, r[0]);
    let x41 = mul(x25, r[40]);
    let x5 = sub(x41, r[1]);
    let x42 = add(r[8], x21);
    let x44 = mul(x42, r[43]);
    let x6 = sub(x44, r[2]);
    let x45 = add(r[9], x33);
    let x47 = mul(x45, r[46]);
    let x7 = sub(x47, r[3]);
    r[4] = x4;
    r[5] = x5;
    r[6] = x6;
    r[7] = x7;
    r[25] = x25;
}

fn round(_: &mut [[f64; 1]]) {}

fn end(_: &mut [[f64; 1]]) {}

fn moved(_: &mut [[f64; 1]]) {}
