//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xef467cd1aad8e31d,
    order: &[(3, 5), (2, 2), (1, 1), (6, 6), (0, 0), (4, 3), (5, 4)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 84, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 2, rest: 4, solved: 6, now: 8, next: 11, divisors: 14, end: 16 }, outputs: 2 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 84] = r.first_chunk_mut().unwrap();
    let x16 = sub(r[8], r[10]);
    let x49 = less(r[9], r[48], r[38]);
    let x51 = less(r[10], r[50], r[38]);
    let x55 = mul(r[54], x51);
    let x58 = less(x49, r[57], r[37]);
    r[16] = x16;
    r[51] = x51;
    r[55] = x55;
    r[58] = x58;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 84] = r.first_chunk_mut().unwrap();
    let x26 = sub(r[25], r[2]);
    let x32 = sub(r[44], r[3]);
    let x14 = add(x26, x32);
    let x28 = add(r[27], r[2]);
    let x31 = sub(r[3], r[46]);
    let x47 = add(r[52], x28);
    let x53 = add(x31, x47);
    let x30 = add(r[16], r[4]);
    let x35 = sub(r[39], r[5]);
    let x40 = sub(x30, r[55]);
    let x56 = add(x35, x40);
    let x59 = inverse(x14);
    let x61 = mul(r[60], x59);
    let x15 = less(r[62], x61, x53);
    let x63 = less(r[58], x61, x56);
    let x64 = inverse(x15);
    let x65 = mul(x63, x64);
    let x66 = less(x56, x53, x65);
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
    let x76 = sub(r[65], r[67]);
    let x78 = mul(x76, r[77]);
    let x11 = sub(x78, r[8]);
    let x80 = mul(r[67], r[79]);
    let x12 = sub(x80, r[9]);
    let x81 = sub(x71, r[65]);
    let x83 = mul(x81, r[82]);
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
    let x44 = mul(x43, r[17]);
    let x46 = mul(x43, r[45]);
    r[44] = x44;
    r[46] = x46;
}
