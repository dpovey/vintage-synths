//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xea453c4be2b05896,
    order: &[(0, 0), (1, 1), (2, 2), (5, 5), (6, 6), (7, 7), (3, 3), (4, 4)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 94, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 20, divisors: 24, end: 26 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 94] = r.first_chunk_mut().unwrap();
    let x43 = more(r[16], r[42], r[39]);
    let x45 = more(x43, r[44], r[40]);
    let x47 = more(r[17], r[46], x45);
    let x49 = less(r[18], r[48], x47);
    let x54 = mul(r[53], x49);
    let x61 = mul(r[60], x49);
    r[45] = x45;
    r[47] = x47;
    r[49] = x49;
    r[54] = x54;
    r[61] = x61;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 94] = r.first_chunk_mut().unwrap();
    let x30 = mul(r[4], r[29]);
    let x36 = mul(r[8], r[35]);
    let x32 = add(r[31], r[50]);
    let x24 = add(x30, x32);
    let x52 = sub(r[51], x30);
    let x37 = sub(r[19], r[54]);
    let x55 = sub(x37, x36);
    let x33 = sub(r[56], r[4]);
    let x57 = sub(x33, x30);
    let x63 = inverse(x24);
    let x64 = mul(x57, x63);
    let x27 = add(r[26], r[4]);
    let x34 = add(r[58], x30);
    let x59 = add(x27, x34);
    let x25 = less(x59, x64, x52);
    let x28 = sub(r[8], r[18]);
    let x38 = sub(x36, r[61]);
    let x62 = add(x28, x38);
    let x65 = less(x62, x64, x55);
    let x66 = inverse(x25);
    let x67 = mul(x65, x66);
    let x68 = less(x55, x52, x67);
    let x69 = mul(x68, x63);
    let x12 = sub(x69, x67);
    r[12] = x12;
    r[24] = x24;
    r[25] = x25;
    r[67] = x67;
    r[69] = x69;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 94] = r.first_chunk_mut().unwrap();
    let x71 = less(r[49], r[70], r[69]);
    let x73 = less(x71, r[72], r[67]);
    let x75 = mul(x73, r[74]);
    let x77 = less(r[47], r[76], x75);
    let x79 = mul(x77, r[78]);
    let x81 = more(r[45], r[80], x79);
    let x83 = mul(x81, r[82]);
    let x84 = add(r[39], x83);
    let x86 = mul(x84, r[85]);
    let x20 = sub(x86, r[16]);
    let x88 = mul(x79, r[87]);
    let x21 = sub(x88, r[17]);
    let x89 = sub(x75, r[67]);
    let x91 = mul(x89, r[90]);
    let x22 = sub(x91, r[18]);
    let x93 = mul(r[69], r[92]);
    let x23 = sub(x93, r[19]);
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
}

fn moved(_: &mut [[f64; 1]]) {}
