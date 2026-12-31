//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xa2ea95158d24a1df,
    order: &[(0, 0), (2, 2), (3, 3), (6, 6), (1, 1), (4, 4), (5, 5)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 67] = r.first_chunk_mut().unwrap();
    let x21 = sub(r[20], r[1]);
    let x23 = more(r[0], r[22], r[17]);
    let x27 = mul(r[26], x23);
    let x32 = mul(r[31], x21);
    let x35 = mul(r[34], r[19]);
    let x38 = mul(r[37], r[19]);
    let x49 = less(x21, r[48], r[19]);
    r[23] = x23;
    r[27] = x27;
    r[32] = x32;
    r[35] = x35;
    r[38] = x38;
    r[49] = x49;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 67] = r.first_chunk_mut().unwrap();
    let x6 = add(r[5], r[3]);
    let x7 = add(r[1], r[4]);
    let x9 = mul(r[3], r[8]);
    let x11 = add(r[10], x9);
    let x12 = add(r[3], x9);
    let x13 = add(x6, x9);
    let x15 = mul(r[4], r[14]);
    let x16 = add(x7, x15);
    let x25 = add(x11, r[24]);
    let x28 = sub(r[27], x15);
    let x30 = add(x13, r[29]);
    let x33 = sub(x16, r[32]);
    let x36 = sub(x28, r[35]);
    let x39 = sub(x33, r[38]);
    let x40 = inverse(x25);
    let x41 = mul(x12, x40);
    let x42 = less(x30, x41, x9);
    let x43 = more(x39, x41, x36);
    let x44 = inverse(x42);
    let x45 = mul(x43, x44);
    let x46 = more(x36, x9, x45);
    let x47 = mul(x46, x40);
    let x58 = sub(x47, x45);
    r[25] = x25;
    r[42] = x42;
    r[45] = x45;
    r[47] = x47;
    r[58] = x58;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 67] = r.first_chunk_mut().unwrap();
    let x51 = less(r[49], r[50], r[45]);
    let x53 = mul(x51, r[52]);
    let x55 = more(r[23], r[54], r[47]);
    let x57 = mul(x55, r[56]);
    let x59 = add(r[17], x57);
    let x61 = mul(x59, r[60]);
    let x62 = sub(x61, r[0]);
    let x63 = sub(r[45], x53);
    let x65 = mul(x63, r[64]);
    let x66 = sub(x65, r[1]);
    r[53] = x53;
    r[62] = x62;
    r[66] = x66;
}
