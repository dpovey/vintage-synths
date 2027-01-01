//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xcfa795faf89b5680,
    order: &[(0, 0), (4, 7), (7, 4), (1, 1), (2, 2), (6, 6), (3, 3), (5, 5)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 56] = r.first_chunk_mut().unwrap();
    let x4 = add(r[0], r[1]);
    let x18 = less(x4, r[17], r[15]);
    let x20 = less(x18, r[19], r[14]);
    let x24 = more(r[2], r[23], r[2]);
    let x28 = more(x24, r[26], x20);
    let x30 = mul(x28, r[29]);
    let x31 = more(x20, r[5], x30);
    let x32 = mul(x31, r[25]);
    let x34 = more(r[2], r[33], x30);
    let x36 = mul(x34, r[35]);
    let x37 = less(r[3], r[13], x32);
    let x38 = more(x37, r[10], x30);
    let x40 = mul(x38, r[39]);
    let x42 = mul(x32, r[41]);
    let x43 = sub(x42, r[0]);
    let x44 = sub(x32, r[15]);
    let x46 = mul(x44, r[45]);
    let x47 = sub(x46, r[1]);
    let x48 = add(x30, x36);
    let x50 = mul(x48, r[49]);
    let x51 = sub(x50, r[2]);
    let x52 = sub(x32, x40);
    let x54 = mul(x52, r[53]);
    let x55 = sub(x54, r[3]);
    r[32] = x32;
    r[40] = x40;
    r[43] = x43;
    r[47] = x47;
    r[51] = x51;
    r[55] = x55;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 56] = r.first_chunk_mut().unwrap();
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 56] = r.first_chunk_mut().unwrap();
}
