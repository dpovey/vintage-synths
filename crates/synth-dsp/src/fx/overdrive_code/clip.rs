//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xba54e555341ef0e2,
    order: &[(5, 5), (7, 6), (0, 0), (2, 2), (1, 1), (4, 4), (3, 7), (6, 3)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 84, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 2, rest: 4, solved: 6, now: 8, next: 11, divisors: 14, end: 16 }, outputs: 2 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 84] = r.first_chunk_mut().unwrap();
    let x16 = sub(r[9], r[8]);
    let x49 = less(r[10], r[48], r[37]);
    let x51 = less(r[8], r[50], r[38]);
    let x53 = less(x49, r[52], r[38]);
    let x57 = mul(r[56], x51);
    r[16] = x16;
    r[51] = x51;
    r[53] = x53;
    r[57] = x57;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 84] = r.first_chunk_mut().unwrap();
    let x26 = sub(r[25], r[2]);
    let x32 = sub(r[47], r[3]);
    let x14 = add(x26, x32);
    let x28 = add(r[27], r[2]);
    let x31 = sub(r[3], r[45]);
    let x46 = add(r[54], x28);
    let x55 = add(x31, x46);
    let x30 = add(r[16], r[4]);
    let x35 = sub(r[39], r[5]);
    let x40 = sub(x30, r[57]);
    let x58 = add(x35, x40);
    let x59 = inverse(x14);
    let x61 = mul(r[60], x59);
    let x15 = less(r[62], x61, x55);
    let x63 = less(r[53], x61, x58);
    let x64 = inverse(x15);
    let x65 = mul(x63, x64);
    let x66 = less(x58, x55, x65);
    let x67 = mul(x66, x59);
    let x6 = sub(x67, x65);
    let x7 = sub(x65, x67);
    r[6] = x6;
    r[7] = x7;
    r[14] = x14;
    r[15] = x15;
    r[65] = x65;
    r[67] = x67;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 84] = r.first_chunk_mut().unwrap();
    let x69 = less(r[51], r[68], r[65]);
    let x71 = mul(x69, r[70]);
    let x76 = sub(x71, r[65]);
    let x78 = mul(x76, r[77]);
    let x11 = sub(x78, r[8]);
    let x79 = sub(r[65], r[67]);
    let x81 = mul(x79, r[80]);
    let x12 = sub(x81, r[9]);
    let x83 = mul(r[67], r[82]);
    let x13 = sub(x83, r[10]);
    r[11] = x11;
    r[12] = x12;
    r[13] = x13;
    r[71] = x71;
}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 84] = r.first_chunk_mut().unwrap();
    let x19 = add(r[18], r[17]);
    let x41 = inverse(x19);
    let x43 = mul(r[42], x41);
    let x45 = mul(x43, r[44]);
    let x47 = mul(x43, r[17]);
    r[45] = x45;
    r[47] = x47;
}
