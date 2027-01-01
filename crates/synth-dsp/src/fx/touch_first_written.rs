//! Made from `touch_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xbb393e507cea0ec,
    order: &[(5, 5), (1, 1), (0, 0), (2, 2), (4, 4), (3, 6), (6, 3)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 77] = r.first_chunk_mut().unwrap();
    let x4 = sub(r[1], r[0]);
    let x31 = less(r[0], r[27], r[23]);
    let x38 = less(x4, r[34], x31);
    let x52 = mul(r[2], r[51]);
    let x72 = mul(x52, r[71]);
    let x73 = sub(x72, r[2]);
    r[31] = x31;
    r[38] = x38;
    r[52] = x52;
    r[73] = x73;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 77] = r.first_chunk_mut().unwrap();
    let x11 = add(r[3], r[10]);
    let x16 = add(r[15], r[13]);
    let x17 = sub(x11, r[14]);
    let x21 = add(x16, r[19]);
    let x22 = add(x17, r[20]);
    let x40 = mul(r[9], r[39]);
    let x41 = more(x22, x40, r[2]);
    let x43 = mul(x21, r[42]);
    let x44 = less(r[9], x43, r[37]);
    let x45 = less(x41, x43, r[38]);
    let x46 = inverse(x44);
    let x47 = mul(x45, x46);
    let x48 = less(r[38], r[37], x47);
    let x50 = mul(x48, r[49]);
    let x60 = sub(r[52], x47);
    let x62 = sub(r[61], x50);
    r[44] = x44;
    r[47] = x47;
    r[50] = x50;
    r[60] = x60;
    r[62] = x62;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 77] = r.first_chunk_mut().unwrap();
    let x54 = less(r[31], r[53], r[47]);
    let x55 = mul(x54, r[32]);
    let x63 = sub(x55, r[47]);
    let x65 = mul(x63, r[64]);
    let x66 = sub(x65, r[0]);
    let x67 = sub(r[47], r[50]);
    let x69 = mul(x67, r[68]);
    let x70 = sub(x69, r[1]);
    let x75 = mul(r[50], r[74]);
    let x76 = sub(x75, r[3]);
    r[66] = x66;
    r[70] = x70;
    r[76] = x76;
}
