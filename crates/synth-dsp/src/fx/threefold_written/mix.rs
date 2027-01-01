//! Made from `threefold_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x73c78330503d46a6,
    order: &[(3, 3), (6, 6), (8, 8), (0, 0), (1, 1), (2, 2), (5, 5), (7, 7), (4, 4), (9, 9)],
    lists: [sample, round, end, moved],
};

fn sample(_: &mut [[f64; 2]]) {}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 116] = r.first_chunk_mut().unwrap();
    let x29 = add(r[28], r[6]);
    let x31 = mul(r[6], r[30]);
    let x32 = add(r[6], x31);
    let x33 = add(x29, x31);
    let x35 = mul(r[12], r[34]);
    let x36 = add(r[12], x35);
    let x37 = add(x33, r[7]);
    let x39 = add(r[38], r[7]);
    let x40 = sub(x36, r[13]);
    let x42 = add(r[41], r[8]);
    let x45 = mul(r[8], r[44]);
    let x46 = add(r[8], x45);
    let x47 = add(x42, x45);
    let x49 = mul(r[14], r[48]);
    let x50 = add(r[14], x49);
    let x51 = add(x47, r[9]);
    let x52 = add(x39, r[9]);
    let x53 = sub(x50, r[15]);
    let x54 = add(r[13], r[15]);
    let x56 = add(r[55], r[10]);
    let x59 = mul(r[10], r[58]);
    let x60 = add(r[10], x59);
    let x61 = add(x56, x59);
    let x63 = mul(r[16], r[62]);
    let x64 = add(r[16], x63);
    let x65 = add(x61, r[11]);
    let x66 = add(x52, r[11]);
    let x67 = sub(x64, r[17]);
    let x68 = add(x54, r[17]);
    let x74 = add(x66, r[73]);
    let x76 = sub(r[75], r[7]);
    let x78 = sub(r[77], r[7]);
    let x24 = add(x37, r[79]);
    let x25 = add(x51, r[80]);
    let x81 = more(x40, x32, r[69]);
    let x82 = more(x53, x46, r[70]);
    let x83 = more(x67, x60, r[71]);
    let x84 = inverse(x24);
    let x85 = mul(x76, x84);
    let x86 = less(x74, x85, x78);
    let x87 = less(x68, x85, x81);
    let x88 = inverse(x25);
    let x89 = mul(r[9], x88);
    let x26 = less(x86, x89, r[9]);
    let x90 = more(x87, x89, x82);
    let x91 = inverse(x26);
    let x92 = mul(r[11], x91);
    let x27 = less(x65, x92, r[11]);
    let x93 = more(x83, x92, x90);
    let x94 = inverse(x27);
    let x95 = mul(x93, x94);
    let x96 = more(x90, r[11], x95);
    let x97 = mul(x96, x91);
    let x98 = more(x82, r[9], x97);
    let x99 = mul(x98, x88);
    let x100 = less(x81, x78, x97);
    let x101 = mul(x100, x84);
    let x18 = sub(r[69], x101);
    let x19 = sub(x101, x97);
    let x20 = sub(r[70], x99);
    let x21 = sub(x99, x97);
    let x22 = sub(r[71], x95);
    let x23 = sub(x95, x97);
    r[18] = x18;
    r[19] = x19;
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[95] = x95;
    r[97] = x97;
    r[99] = x99;
    r[101] = x101;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 116] = r.first_chunk_mut().unwrap();
    let x103 = mul(r[102], r[99]);
    let x105 = mul(x103, r[104]);
    let x107 = mul(r[106], r[97]);
    let x109 = more(x107, r[108], r[101]);
    let x111 = mul(x109, r[110]);
    let x113 = sub(r[112], x111);
    let x115 = sub(r[114], x105);
    r[113] = x113;
    r[115] = x115;
}

fn moved(_: &mut [[f64; 2]]) {}
