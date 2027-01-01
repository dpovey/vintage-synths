//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xb6b2376b3d7f5f49,
    order: &[(4, 1), (2, 3), (5, 5), (3, 4), (0, 0), (1, 2), (6, 6), (7, 7)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 74] = r.first_chunk_mut().unwrap();
    let x27 = less(r[17], r[26], r[24]);
    let x29 = less(x27, r[28], r[25]);
    let x31 = more(r[17], r[30], x29);
    let x33 = mul(x31, r[32]);
    let x35 = more(x29, r[34], x33);
    let x37 = mul(x35, r[36]);
    let x39 = mul(r[38], r[24]);
    let x42 = mul(r[41], r[25]);
    let x45 = mul(r[44], x37);
    let x55 = mul(r[54], r[24]);
    let x57 = more(x55, r[56], r[25]);
    let x59 = mul(x57, r[58]);
    let x12 = sub(r[60], x33);
    let x66 = add(x37, x33);
    let x68 = mul(x66, r[67]);
    let x20 = sub(x68, r[17]);
    r[12] = x12;
    r[20] = x20;
    r[33] = x33;
    r[39] = x39;
    r[42] = x42;
    r[45] = x45;
    r[59] = x59;
}

fn round(_: &mut [[f64; 1]]) {}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 74] = r.first_chunk_mut().unwrap();
    let x23 = sub(r[16], r[8]);
    let x40 = sub(x23, r[39]);
    let x43 = sub(x40, r[42]);
    let x46 = sub(x43, r[45]);
    let x47 = more(x46, r[4], r[33]);
    let x49 = mul(x47, r[48]);
    let x51 = more(r[18], r[50], x49);
    let x53 = mul(x51, r[52]);
    let x61 = add(r[59], x49);
    let x63 = mul(x61, r[62]);
    let x64 = add(x63, r[16]);
    let x19 = sub(r[65], x64);
    let x69 = add(x49, x53);
    let x71 = mul(x69, r[70]);
    let x21 = sub(x71, r[18]);
    let x73 = sub(r[72], x53);
    r[19] = x19;
    r[21] = x21;
    r[73] = x73;
}

fn moved(_: &mut [[f64; 1]]) {}
