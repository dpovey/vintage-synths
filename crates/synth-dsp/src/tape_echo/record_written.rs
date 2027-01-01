//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x574969d1406baef6,
    order: &[(4, 1), (2, 3), (5, 5), (3, 4), (0, 0), (1, 2), (6, 6), (7, 7)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 62] = r.first_chunk_mut().unwrap();
    let x11 = less(r[1], r[10], r[8]);
    let x13 = less(x11, r[12], r[9]);
    let x15 = more(r[1], r[14], x13);
    let x17 = mul(x15, r[16]);
    let x19 = more(x13, r[18], x17);
    let x21 = mul(x19, r[20]);
    let x23 = mul(r[22], r[8]);
    let x26 = mul(r[25], r[9]);
    let x29 = mul(r[28], x21);
    let x39 = mul(r[38], r[8]);
    let x41 = more(x39, r[40], r[9]);
    let x43 = mul(x41, r[42]);
    let x45 = sub(r[44], x17);
    let x52 = add(x21, x17);
    let x54 = mul(x52, r[53]);
    let x55 = sub(x54, r[1]);
    r[17] = x17;
    r[23] = x23;
    r[26] = x26;
    r[29] = x29;
    r[43] = x43;
    r[45] = x45;
    r[55] = x55;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 62] = r.first_chunk_mut().unwrap();
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 62] = r.first_chunk_mut().unwrap();
    let x7 = sub(r[0], r[6]);
    let x24 = sub(x7, r[23]);
    let x27 = sub(x24, r[26]);
    let x30 = sub(x27, r[29]);
    let x31 = more(x30, r[5], r[17]);
    let x33 = mul(x31, r[32]);
    let x35 = more(r[2], r[34], x33);
    let x37 = mul(x35, r[36]);
    let x46 = add(r[43], x33);
    let x48 = mul(x46, r[47]);
    let x49 = add(x48, r[0]);
    let x51 = sub(r[50], x49);
    let x56 = add(x33, x37);
    let x58 = mul(x56, r[57]);
    let x59 = sub(x58, r[2]);
    let x61 = sub(r[60], x37);
    r[51] = x51;
    r[59] = x59;
    r[61] = x61;
}
