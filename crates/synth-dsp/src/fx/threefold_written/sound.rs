//! Made from `threefold_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x6e76c12f717ed6ef,
    order: &[(5, 5), (6, 6), (7, 7), (8, 8), (1, 1), (4, 9), (0, 0), (2, 2), (9, 3), (3, 4)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 101] = r.first_chunk_mut().unwrap();
    let x19 = sub(r[9], r[8]);
    let x20 = add(r[10], r[11]);
    let x21 = sub(x19, r[11]);
    let x22 = sub(x20, r[12]);
    let x36 = less(x22, r[35], r[34]);
    let x38 = less(r[12], r[37], x36);
    let x39 = more(r[8], r[23], r[33]);
    let x46 = mul(r[42], x39);
    r[21] = x21;
    r[36] = x36;
    r[38] = x38;
    r[39] = x39;
    r[46] = x46;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 101] = r.first_chunk_mut().unwrap();
    let x27 = add(r[26], r[2]);
    let x28 = add(r[21], r[4]);
    let x30 = add(r[29], r[3]);
    let x31 = sub(x27, r[3]);
    let x32 = sub(x28, r[5]);
    let x45 = sub(x30, r[44]);
    let x47 = sub(x32, r[46]);
    let x49 = mul(x45, r[48]);
    let x18 = less(x31, x49, r[50]);
    let x51 = less(x47, x49, r[38]);
    let x52 = inverse(x18);
    let x53 = mul(x51, x52);
    let x55 = less(r[38], r[54], x53);
    let x57 = mul(x55, r[56]);
    let x6 = sub(r[85], x53);
    let x7 = sub(x57, x53);
    r[6] = x6;
    r[7] = x7;
    r[18] = x18;
    r[53] = x53;
    r[57] = x57;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 101] = r.first_chunk_mut().unwrap();
    let x59 = less(r[39], r[58], r[57]);
    let x60 = mul(x59, r[40]);
    let x62 = less(r[36], r[61], r[57]);
    let x64 = less(x62, r[63], r[53]);
    let x66 = mul(x64, r[65]);
    let x80 = mul(r[57], r[79]);
    let x86 = sub(x60, r[57]);
    let x88 = mul(x86, r[87]);
    let x13 = sub(x88, r[8]);
    let x90 = mul(r[57], r[89]);
    let x14 = sub(x90, r[9]);
    let x92 = mul(r[53], r[91]);
    let x15 = sub(x92, r[10]);
    let x93 = sub(r[53], r[57]);
    let x95 = mul(x93, r[94]);
    let x16 = sub(x95, r[11]);
    let x96 = sub(x66, r[53]);
    let x98 = mul(x96, r[97]);
    let x17 = sub(x98, r[12]);
    let x100 = sub(r[99], x80);
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[16] = x16;
    r[17] = x17;
    r[100] = x100;
}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 101] = r.first_chunk_mut().unwrap();
    let x25 = add(r[24], r[23]);
    let x40 = inverse(x25);
    let x42 = mul(r[41], x40);
    let x44 = mul(x42, r[43]);
    r[40] = x40;
    r[42] = x42;
    r[44] = x44;
}
