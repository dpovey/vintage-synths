//! Made from `threefold_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<4> = Written {
    mark: 0xd8bac68c92b5fa63,
    order: &[(0, 0), (1, 1), (2, 2), (5, 5), (3, 3), (4, 4), (6, 6)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 113] = r.first_chunk_mut().unwrap();
    let x62 = more(r[12], r[61], r[59]);
    let x64 = mul(r[63], r[60]);
    let x69 = mul(r[68], x62);
    r[62] = x62;
    r[64] = x64;
    r[69] = x69;
}

fn round(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 113] = r.first_chunk_mut().unwrap();
    let x21 = add(r[20], r[3]);
    let x22 = add(r[13], r[6]);
    let x24 = mul(r[3], r[23]);
    let x26 = add(r[25], x24);
    let x27 = add(r[3], x24);
    let x16 = add(x21, x24);
    let x29 = mul(r[6], r[28]);
    let x30 = add(x22, x29);
    let x31 = sub(r[4], x27);
    let x32 = sub(r[3], r[4]);
    let x34 = add(r[33], r[4]);
    let x35 = sub(x30, r[7]);
    let x36 = sub(r[7], r[6]);
    let x38 = mul(r[4], r[37]);
    let x39 = add(x26, x38);
    let x40 = sub(x32, x38);
    let x41 = add(x34, x38);
    let x43 = mul(r[7], r[42]);
    let x44 = add(x29, x43);
    let x45 = add(x36, x43);
    let x49 = add(r[48], r[5]);
    let x51 = mul(r[5], r[50]);
    let x52 = add(x41, x51);
    let x53 = add(r[5], x51);
    let x54 = add(x49, x51);
    let x56 = mul(r[8], r[55]);
    let x57 = sub(x45, x56);
    let x58 = add(r[8], x56);
    let x65 = sub(x57, r[64]);
    let x67 = add(x39, r[66]);
    let x70 = sub(r[69], x44);
    let x71 = inverse(x16);
    let x72 = mul(x24, x71);
    let x17 = more(x67, x72, x31);
    let x73 = more(x38, x72, r[4]);
    let x74 = more(x70, x72, x35);
    let x75 = mul(r[3], x71);
    let x76 = more(x40, x75, x31);
    let x77 = less(x52, x75, r[4]);
    let x78 = more(x65, x75, x35);
    let x79 = inverse(x17);
    let x80 = mul(x76, x79);
    let x18 = more(x77, x80, x73);
    let x82 = more(x51, x80, r[81]);
    let x83 = less(x78, x80, x74);
    let x85 = mul(r[84], x79);
    let x86 = less(x53, x85, x73);
    let x88 = less(x54, x85, r[87]);
    let x89 = less(x58, x85, x74);
    let x90 = inverse(x18);
    let x91 = mul(x86, x90);
    let x19 = less(x88, x91, x82);
    let x92 = more(x89, x91, x83);
    let x93 = inverse(x19);
    let x94 = mul(x92, x93);
    let x95 = more(x83, x82, x94);
    let x96 = mul(x95, x90);
    let x97 = more(x74, x73, x96);
    let x99 = less(x97, r[98], x94);
    let x100 = mul(x99, x79);
    let x101 = less(x35, x31, x100);
    let x102 = more(x101, r[4], x96);
    let x103 = mul(x102, x71);
    let x9 = sub(x100, x103);
    let x10 = sub(x100, x96);
    let x11 = sub(x96, x94);
    r[9] = x9;
    r[10] = x10;
    r[11] = x11;
    r[16] = x16;
    r[17] = x17;
    r[18] = x18;
    r[19] = x19;
    r[94] = x94;
    r[100] = x100;
    r[103] = x103;
}

fn end(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 113] = r.first_chunk_mut().unwrap();
    let x105 = more(r[62], r[104], r[100]);
    let x107 = mul(x105, r[106]);
    let x108 = add(r[59], x107);
    let x110 = mul(x108, r[109]);
    let x14 = sub(x110, r[12]);
    let x112 = mul(r[103], r[111]);
    let x15 = sub(x112, r[13]);
    r[14] = x14;
    r[15] = x15;
}

fn moved(_: &mut [[f64; 4]]) {}
