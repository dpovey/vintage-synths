//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xd3f237be3fceaba,
    order: &[(3, 2), (5, 6), (0, 0), (6, 4), (7, 7), (1, 1), (2, 3), (4, 5)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 116, bunches: 0, kinds: [0, 0, 0, 0, 0], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 5, divisors: 10, end: 10 }, outputs: 1 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 116] = r.first_chunk_mut().unwrap();
    let x10 = sub(r[2], r[1]);
    let x11 = sub(r[4], r[3]);
    let x43 = more(r[2], r[40], x10);
    let x45 = more(r[0], r[44], r[38]);
    let x52 = more(x45, r[48], x43);
    let x57 = less(r[1], r[53], x43);
    let x62 = less(x52, r[59], r[3]);
    let x68 = less(x11, r[64], r[3]);
    let x74 = more(x68, r[70], x62);
    let x79 = more(x57, r[76], x62);
    let x83 = less(x79, r[81], x74);
    let x85 = mul(x83, r[84]);
    let x86 = less(x74, r[73], x85);
    let x87 = mul(x86, r[80]);
    let x88 = more(x62, r[61], x87);
    let x89 = more(x88, r[51], x85);
    let x90 = mul(x89, r[69]);
    let x91 = less(r[3], r[29], x90);
    let x92 = more(x91, r[34], x87);
    let x93 = mul(x92, r[58]);
    let x95 = more(x43, r[94], x87);
    let x96 = more(x95, r[42], x85);
    let x97 = mul(x96, r[46]);
    let x98 = less(x10, r[18], x97);
    let x99 = less(x98, r[22], x85);
    let x100 = mul(x99, r[39]);
    let x101 = add(r[38], x90);
    let x103 = mul(x101, r[102]);
    let x5 = sub(x103, r[0]);
    let x104 = sub(x97, x85);
    let x106 = mul(x104, r[105]);
    let x6 = sub(x106, r[1]);
    let x107 = sub(x85, x100);
    let x109 = mul(x107, r[108]);
    let x7 = sub(x109, r[2]);
    let x111 = mul(x93, r[110]);
    let x8 = sub(x111, r[3]);
    let x113 = mul(x87, r[112]);
    let x114 = add(x113, r[4]);
    let x9 = sub(r[115], x114);
    r[5] = x5;
    r[6] = x6;
    r[7] = x7;
    r[8] = x8;
    r[9] = x9;
    r[87] = x87;
}

fn round(_: &mut [[f64; 2]]) {}

fn end(_: &mut [[f64; 2]]) {}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 116] = r.first_chunk_mut().unwrap();
    let x14 = add(r[13], r[12]);
    let x16 = sub(r[15], r[12]);
    let x18 = sub(r[17], r[12]);
    let x20 = add(r[19], r[12]);
    let x22 = add(x20, r[21]);
    let x24 = sub(r[23], r[21]);
    let x26 = sub(r[25], r[21]);
    let x28 = add(r[27], r[21]);
    let x31 = add(r[30], r[29]);
    let x33 = add(r[32], r[29]);
    let x35 = add(x33, r[34]);
    let x39 = inverse(x24);
    let x40 = mul(x28, x39);
    let x41 = mul(x40, x18);
    let x42 = less(x26, x40, x22);
    let x46 = inverse(x41);
    let x48 = mul(r[47], x46);
    let x50 = mul(x48, r[49]);
    let x51 = mul(x48, x42);
    let x53 = mul(x14, x46);
    let x55 = mul(x53, r[54]);
    let x56 = more(x16, x53, x42);
    let x58 = inverse(x35);
    let x59 = mul(r[29], x58);
    let x60 = less(x31, x59, r[29]);
    let x61 = less(x50, x59, r[34]);
    let x64 = mul(r[63], x58);
    let x65 = mul(x64, r[29]);
    let x67 = more(r[66], x64, r[34]);
    let x69 = inverse(x60);
    let x70 = mul(x65, x69);
    let x71 = less(x67, x70, x61);
    let x73 = less(r[72], x70, x51);
    let x76 = mul(r[75], x69);
    let x77 = less(x55, x76, x61);
    let x78 = less(x56, x76, x51);
    let x80 = inverse(x71);
    let x81 = mul(x77, x80);
    let x82 = less(x78, x81, x73);
    let x84 = inverse(x82);
    r[18] = x18;
    r[22] = x22;
    r[39] = x39;
    r[40] = x40;
    r[42] = x42;
    r[46] = x46;
    r[48] = x48;
    r[51] = x51;
    r[53] = x53;
    r[58] = x58;
    r[59] = x59;
    r[61] = x61;
    r[64] = x64;
    r[69] = x69;
    r[70] = x70;
    r[73] = x73;
    r[76] = x76;
    r[80] = x80;
    r[81] = x81;
    r[84] = x84;
}
