//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x17dfc4ab14d30edd,
    order: &[(3, 3), (8, 8), (0, 0), (1, 1), (10, 10), (9, 9), (4, 4), (5, 5), (2, 2), (6, 6), (7, 7)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 132, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 2, rest: 4, solved: 6, now: 8, next: 11, divisors: 14, end: 16 }, outputs: 2 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 132] = r.first_chunk_mut().unwrap();
    let x60 = mul(r[56], r[8]);
    let x61 = more(x60, r[58], r[41]);
    let x63 = more(r[10], r[62], r[10]);
    let x67 = mul(r[66], x63);
    let x76 = less(r[9], r[71], x61);
    let x84 = mul(r[79], x76);
    let x86 = mul(r[81], r[43]);
    let x95 = more(x76, r[72], r[43]);
    let x99 = less(x61, r[24], r[43]);
    let x112 = more(r[8], r[111], r[41]);
    r[63] = x63;
    r[67] = x67;
    r[84] = x84;
    r[86] = x86;
    r[95] = x95;
    r[99] = x99;
    r[112] = x112;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 132] = r.first_chunk_mut().unwrap();
    let x32 = mul(r[2], r[31]);
    let x35 = add(r[2], x32);
    let x38 = mul(r[4], r[37]);
    let x34 = sub(r[33], r[83]);
    let x14 = add(x32, x34);
    let x39 = add(r[9], r[84]);
    let x85 = add(r[86], x38);
    let x87 = add(x39, x85);
    let x88 = inverse(x14);
    let x89 = mul(x35, x88);
    let x30 = add(r[29], r[2]);
    let x36 = add(r[64], x32);
    let x65 = add(x30, x36);
    let x15 = less(x65, x89, x32);
    let x40 = sub(r[4], r[67]);
    let x68 = add(x38, x40);
    let x90 = less(x68, x89, x87);
    let x91 = inverse(x15);
    let x92 = mul(x90, x91);
    let x93 = less(x87, x32, x92);
    let x94 = mul(x93, x88);
    let x119 = sub(r[120], x92);
    let x6 = sub(x119, x94);
    r[6] = x6;
    r[14] = x14;
    r[15] = x15;
    r[92] = x92;
    r[94] = x94;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 132] = r.first_chunk_mut().unwrap();
    let x97 = more(r[95], r[96], r[94]);
    let x98 = mul(x97, r[77]);
    let x101 = less(r[99], r[100], x98);
    let x102 = mul(x101, r[69]);
    let x104 = less(r[63], r[103], r[92]);
    let x106 = mul(x104, r[105]);
    let x108 = more(r[10], r[107], x106);
    let x110 = mul(x108, r[109]);
    let x113 = more(r[112], r[51], x102);
    let x114 = mul(x113, r[55]);
    let x121 = add(r[41], x114);
    let x123 = mul(x121, r[122]);
    let x11 = sub(x123, r[8]);
    let x124 = add(x98, r[94]);
    let x126 = mul(x124, r[125]);
    let x12 = sub(x126, r[9]);
    let x127 = add(x106, x110);
    let x129 = mul(x127, r[128]);
    let x13 = sub(x129, r[10]);
    let x131 = sub(r[130], x110);
    r[11] = x11;
    r[12] = x12;
    r[13] = x13;
    r[102] = x102;
    r[131] = x131;
}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 132] = r.first_chunk_mut().unwrap();
    let x18 = add(r[17], r[16]);
    let x20 = add(r[19], r[16]);
    let x22 = add(x20, r[21]);
    let x24 = sub(r[23], r[21]);
    let x44 = inverse(x18);
    let x45 = mul(r[16], x44);
    let x46 = less(x22, x45, r[16]);
    let x48 = mul(x45, r[47]);
    let x50 = mul(r[49], x44);
    let x51 = mul(x50, r[16]);
    let x54 = less(r[52], x50, r[53]);
    let x55 = inverse(x54);
    let x56 = mul(x48, x55);
    let x58 = mul(x56, r[57]);
    let x59 = less(x46, x56, x51);
    let x69 = inverse(x59);
    let x71 = mul(r[70], x69);
    let x72 = mul(x71, x24);
    let x75 = less(r[73], x71, r[74]);
    let x77 = inverse(x75);
    let x79 = mul(r[78], x77);
    let x81 = more(r[80], x79, x72);
    let x83 = mul(x79, r[82]);
    r[24] = x24;
    r[51] = x51;
    r[55] = x55;
    r[56] = x56;
    r[58] = x58;
    r[69] = x69;
    r[71] = x71;
    r[72] = x72;
    r[77] = x77;
    r[79] = x79;
    r[81] = x81;
    r[83] = x83;
}
