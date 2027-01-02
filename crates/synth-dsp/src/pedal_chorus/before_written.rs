//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xcf5993fcfed0f391,
    order: &[(0, 0), (5, 5), (1, 1), (2, 2), (6, 6), (7, 7), (8, 8), (3, 3), (4, 4)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 102, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 20, divisors: 24, end: 26 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 102] = r.first_chunk_mut().unwrap();
    let x45 = more(r[16], r[44], r[39]);
    let x47 = more(x45, r[46], r[40]);
    let x49 = more(r[17], r[48], x47);
    let x51 = less(r[18], r[50], x49);
    let x56 = mul(r[55], x51);
    let x63 = mul(r[62], x51);
    r[47] = x47;
    r[49] = x49;
    r[51] = x51;
    r[56] = x56;
    r[63] = x63;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 102] = r.first_chunk_mut().unwrap();
    let x30 = mul(r[4], r[29]);
    let x36 = mul(r[8], r[35]);
    let x32 = add(r[31], r[52]);
    let x24 = add(x30, x32);
    let x54 = sub(r[53], x30);
    let x37 = sub(r[19], r[56]);
    let x57 = sub(x37, x36);
    let x33 = sub(r[58], r[4]);
    let x59 = sub(x33, x30);
    let x65 = inverse(x24);
    let x66 = mul(x59, x65);
    let x27 = add(r[26], r[4]);
    let x34 = add(r[42], r[60]);
    let x43 = add(x30, x27);
    let x61 = add(x34, x43);
    let x25 = less(x61, x66, x54);
    let x28 = sub(r[8], r[18]);
    let x38 = sub(x36, r[63]);
    let x64 = add(x28, x38);
    let x67 = less(x64, x66, x57);
    let x68 = inverse(x25);
    let x69 = mul(x67, x68);
    let x70 = less(x57, x54, x69);
    let x71 = mul(x70, x65);
    let x12 = sub(x71, x69);
    r[12] = x12;
    r[24] = x24;
    r[25] = x25;
    r[69] = x69;
    r[71] = x71;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 102] = r.first_chunk_mut().unwrap();
    let x73 = less(r[51], r[72], r[71]);
    let x75 = less(x73, r[74], r[69]);
    let x77 = mul(x75, r[76]);
    let x79 = less(r[49], r[78], x77);
    let x81 = mul(x79, r[80]);
    let x83 = more(r[47], r[82], x81);
    let x85 = mul(x83, r[84]);
    let x87 = mul(r[86], r[69]);
    let x89 = mul(x87, r[88]);
    let x90 = add(r[39], x85);
    let x92 = mul(x90, r[91]);
    let x20 = sub(x92, r[16]);
    let x94 = mul(x81, r[93]);
    let x21 = sub(x94, r[17]);
    let x95 = sub(x77, r[69]);
    let x97 = mul(x95, r[96]);
    let x22 = sub(x97, r[18]);
    let x99 = mul(r[71], r[98]);
    let x23 = sub(x99, r[19]);
    let x101 = sub(r[100], x89);
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[101] = x101;
}

fn moved(_: &mut [[f64; 1]]) {}
