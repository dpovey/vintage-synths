//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x2d91494ae2ac4236,
    order: &[(3, 2), (0, 0), (5, 6), (2, 3), (4, 1), (6, 7), (1, 4), (7, 5)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 122] = r.first_chunk_mut().unwrap();
    let x5 = sub(r[2], r[1]);
    let x6 = sub(r[4], r[3]);
    let x35 = more(r[0], r[34], r[33]);
    let x40 = more(r[2], r[37], x5);
    let x44 = more(x40, r[43], x6);
    let x51 = more(r[3], r[46], x6);
    let x57 = more(x35, r[53], r[1]);
    let x62 = more(x51, r[59], r[1]);
    let x67 = more(x57, r[64], x44);
    let x72 = more(x62, r[69], x44);
    let x76 = more(x72, r[74], x67);
    let x78 = mul(x76, r[77]);
    let x79 = less(x67, r[66], x78);
    let x80 = mul(x79, r[73]);
    let x81 = more(x44, r[38], x80);
    let x82 = more(x81, r[42], x78);
    let x84 = mul(x82, r[83]);
    let x85 = more(r[1], r[9], x80);
    let x86 = less(x85, r[11], x78);
    let x88 = mul(x86, r[87]);
    let x90 = less(x6, r[89], x78);
    let x92 = more(x90, r[91], x84);
    let x94 = mul(x92, r[93]);
    let x95 = more(x5, r[13], x80);
    let x96 = less(x95, r[17], x78);
    let x97 = mul(x96, r[36]);
    let x98 = sub(r[33], x88);
    let x100 = mul(x98, r[99]);
    let x101 = sub(x100, r[0]);
    let x102 = add(x80, x78);
    let x104 = mul(x102, r[103]);
    let x105 = add(x104, r[1]);
    let x107 = sub(r[106], x105);
    let x108 = sub(x78, x97);
    let x110 = mul(x108, r[109]);
    let x111 = sub(x110, r[2]);
    let x113 = mul(x84, r[112]);
    let x114 = add(x113, r[3]);
    let x116 = sub(r[115], x114);
    let x118 = mul(x94, r[117]);
    let x119 = add(x118, r[4]);
    let x121 = sub(r[120], x119);
    r[94] = x94;
    r[101] = x101;
    r[107] = x107;
    r[111] = x111;
    r[116] = x116;
    r[121] = x121;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 122] = r.first_chunk_mut().unwrap();
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 122] = r.first_chunk_mut().unwrap();
}
