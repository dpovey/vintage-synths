//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xd269a66385a7a93,
    order: &[(0, 0), (4, 7), (7, 4), (1, 1), (2, 2), (6, 6), (3, 3), (5, 5)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 50] = r.first_chunk_mut().unwrap();
    let x16 = less(r[0], r[15], r[13]);
    let x18 = less(x16, r[17], r[12]);
    let x22 = more(r[1], r[21], r[1]);
    let x26 = more(x22, r[24], x18);
    let x28 = mul(x26, r[27]);
    let x29 = more(x18, r[3], x28);
    let x30 = mul(x29, r[23]);
    let x32 = more(r[1], r[31], x28);
    let x34 = mul(x32, r[33]);
    let x35 = less(r[2], r[11], x30);
    let x36 = more(x35, r[8], x28);
    let x38 = mul(x36, r[37]);
    let x40 = mul(x30, r[39]);
    let x41 = sub(x40, r[0]);
    let x42 = add(x28, x34);
    let x44 = mul(x42, r[43]);
    let x45 = sub(x44, r[1]);
    let x46 = sub(x30, x38);
    let x48 = mul(x46, r[47]);
    let x49 = sub(x48, r[2]);
    r[38] = x38;
    r[41] = x41;
    r[45] = x45;
    r[49] = x49;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 50] = r.first_chunk_mut().unwrap();
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 50] = r.first_chunk_mut().unwrap();
}
