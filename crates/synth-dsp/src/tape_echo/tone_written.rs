//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xf58c97deba747d4,
    order: &[(3, 2), (0, 0), (5, 6), (2, 3), (4, 1), (6, 7), (1, 4), (7, 5)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 122] = r.first_chunk_mut().unwrap();
    let x10 = sub(r[2], r[1]);
    let x11 = sub(r[4], r[3]);
    let x40 = more(r[0], r[39], r[38]);
    let x45 = more(r[2], r[42], x10);
    let x49 = more(x45, r[48], x11);
    let x56 = more(r[3], r[51], x11);
    let x62 = more(x40, r[58], r[1]);
    let x67 = more(x56, r[64], r[1]);
    let x72 = more(x62, r[69], x49);
    let x77 = more(x67, r[74], x49);
    let x81 = more(x77, r[79], x72);
    let x83 = mul(x81, r[82]);
    let x84 = less(x72, r[71], x83);
    let x85 = mul(x84, r[78]);
    let x86 = more(x49, r[43], x85);
    let x87 = more(x86, r[47], x83);
    let x89 = mul(x87, r[88]);
    let x90 = more(r[1], r[14], x85);
    let x91 = less(x90, r[16], x83);
    let x93 = mul(x91, r[92]);
    let x95 = less(x11, r[94], x83);
    let x97 = more(x95, r[96], x89);
    let x99 = mul(x97, r[98]);
    let x100 = more(x10, r[18], x85);
    let x101 = less(x100, r[22], x83);
    let x102 = mul(x101, r[41]);
    let x103 = sub(r[38], x93);
    let x105 = mul(x103, r[104]);
    let x5 = sub(x105, r[0]);
    let x106 = add(x85, x83);
    let x108 = mul(x106, r[107]);
    let x109 = add(x108, r[1]);
    let x6 = sub(r[110], x109);
    let x111 = sub(x83, x102);
    let x113 = mul(x111, r[112]);
    let x7 = sub(x113, r[2]);
    let x115 = mul(x89, r[114]);
    let x116 = add(x115, r[3]);
    let x8 = sub(r[117], x116);
    let x119 = mul(x99, r[118]);
    let x120 = add(x119, r[4]);
    let x9 = sub(r[121], x120);
    r[5] = x5;
    r[6] = x6;
    r[7] = x7;
    r[8] = x8;
    r[9] = x9;
    r[99] = x99;
}

fn round(_: &mut [[f64; 2]]) {}

fn end(_: &mut [[f64; 2]]) {}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 122] = r.first_chunk_mut().unwrap();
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
    let x41 = inverse(x24);
    let x42 = mul(x28, x41);
    let x43 = mul(x42, x18);
    let x44 = less(x26, x42, x22);
    let x47 = add(x44, r[46]);
    let x51 = mul(r[34], r[50]);
    let x53 = mul(x51, r[52]);
    let x55 = more(x35, x51, r[54]);
    let x58 = mul(x31, r[57]);
    let x60 = less(r[59], x58, x14);
    let x61 = mul(x58, x16);
    let x64 = mul(r[29], r[63]);
    let x65 = mul(x64, x14);
    let x66 = more(x53, x64, x16);
    let x69 = mul(r[29], r[68]);
    let x70 = less(x60, x69, x43);
    let x71 = less(x61, x69, x47);
    let x74 = mul(x55, r[73]);
    let x75 = more(x65, x74, x43);
    let x76 = less(x66, x74, x47);
    let x78 = inverse(x70);
    let x79 = mul(x75, x78);
    let x80 = more(x76, x79, x71);
    let x82 = inverse(x80);
    r[14] = x14;
    r[16] = x16;
    r[18] = x18;
    r[22] = x22;
    r[41] = x41;
    r[42] = x42;
    r[43] = x43;
    r[47] = x47;
    r[51] = x51;
    r[58] = x58;
    r[64] = x64;
    r[69] = x69;
    r[71] = x71;
    r[74] = x74;
    r[78] = x78;
    r[79] = x79;
    r[82] = x82;
}
