//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x540dc5273b907454,
    order: &[(0, 0), (7, 6), (5, 5), (2, 2), (4, 4), (1, 1), (3, 3), (6, 7)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 87, bunches: 1, kinds: [1, 1, 1], side: Side { slope: 2, rest: 4, solved: 6, now: 8, next: 11, divisors: 14, end: 16 }, outputs: 2 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 87] = r.first_chunk_mut().unwrap();
    let x16 = sub(r[9], r[8]);
    let x50 = less(r[10], r[49], r[37]);
    let x53 = mul(r[52], r[8]);
    let x56 = mul(r[55], r[38]);
    let x59 = less(x50, r[58], r[38]);
    let x70 = less(r[8], r[69], r[38]);
    r[16] = x16;
    r[53] = x53;
    r[56] = x56;
    r[59] = x59;
    r[70] = x70;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 87] = r.first_chunk_mut().unwrap();
    let x26 = sub(r[25], r[2]);
    let x28 = add(r[27], r[2]);
    let x30 = add(r[16], r[4]);
    let x31 = add(x28, r[3]);
    let x32 = sub(x26, r[3]);
    let x35 = sub(x30, r[5]);
    let x40 = add(x35, r[39]);
    let x46 = sub(x31, r[45]);
    let x48 = add(x32, r[47]);
    let x14 = add(x46, r[51]);
    let x54 = sub(x40, r[53]);
    let x57 = sub(x54, r[56]);
    let x60 = inverse(x14);
    let x62 = mul(r[61], x60);
    let x15 = less(r[63], x62, x48);
    let x64 = less(r[59], x62, x57);
    let x65 = inverse(x15);
    let x66 = mul(x64, x65);
    let x67 = less(x57, x48, x66);
    let x68 = mul(x67, x60);
    let x6 = sub(x66, x68);
    let x7 = sub(x68, x66);
    r[6] = x6;
    r[7] = x7;
    r[14] = x14;
    r[15] = x15;
    r[66] = x66;
    r[68] = x68;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 87] = r.first_chunk_mut().unwrap();
    let x72 = less(r[70], r[71], r[68]);
    let x74 = mul(x72, r[73]);
    let x79 = sub(x74, r[68]);
    let x81 = mul(x79, r[80]);
    let x11 = sub(x81, r[8]);
    let x82 = sub(r[68], r[66]);
    let x84 = mul(x82, r[83]);
    let x12 = sub(x84, r[9]);
    let x86 = mul(r[66], r[85]);
    let x13 = sub(x86, r[10]);
    r[11] = x11;
    r[12] = x12;
    r[13] = x13;
    r[74] = x74;
}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 87] = r.first_chunk_mut().unwrap();
    let x19 = add(r[18], r[17]);
    let x41 = inverse(x19);
    let x43 = mul(r[42], x41);
    let x45 = mul(x43, r[44]);
    let x47 = mul(x43, r[17]);
    r[45] = x45;
    r[47] = x47;
}
