//! Made from `overdrive_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xe19d9089af397270,
    order: &[(0, 0), (7, 6), (5, 5), (2, 2), (4, 4), (1, 1), (3, 3), (6, 7)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 87] = r.first_chunk_mut().unwrap();
    let x3 = sub(r[1], r[0]);
    let x43 = less(r[2], r[42], r[30]);
    let x47 = mul(r[46], r[0]);
    let x50 = mul(r[49], r[31]);
    let x53 = less(x43, r[52], r[31]);
    let x65 = less(r[0], r[64], r[31]);
    r[3] = x3;
    r[47] = x47;
    r[50] = x50;
    r[53] = x53;
    r[65] = x65;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 87] = r.first_chunk_mut().unwrap();
    let x16 = sub(r[15], r[10]);
    let x18 = add(r[17], r[10]);
    let x20 = add(r[3], r[11]);
    let x24 = add(x18, r[22]);
    let x25 = sub(x16, r[22]);
    let x28 = sub(x20, r[23]);
    let x33 = add(x28, r[32]);
    let x39 = sub(x24, r[38]);
    let x41 = add(x25, r[40]);
    let x45 = add(x39, r[44]);
    let x48 = sub(x33, r[47]);
    let x51 = sub(x48, r[50]);
    let x54 = inverse(x45);
    let x56 = mul(r[55], x54);
    let x58 = less(r[57], x56, x41);
    let x59 = less(r[53], x56, x51);
    let x60 = inverse(x58);
    let x61 = mul(x59, x60);
    let x62 = less(x51, x41, x61);
    let x63 = mul(x62, x54);
    let x74 = sub(x61, x63);
    let x75 = sub(x63, x61);
    r[45] = x45;
    r[58] = x58;
    r[61] = x61;
    r[63] = x63;
    r[74] = x74;
    r[75] = x75;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 87] = r.first_chunk_mut().unwrap();
    let x67 = less(r[65], r[66], r[63]);
    let x69 = mul(x67, r[68]);
    let x76 = sub(x69, r[63]);
    let x78 = mul(x76, r[77]);
    let x79 = sub(x78, r[0]);
    let x80 = sub(r[63], r[61]);
    let x82 = mul(x80, r[81]);
    let x83 = sub(x82, r[1]);
    let x85 = mul(r[61], r[84]);
    let x86 = sub(x85, r[2]);
    r[69] = x69;
    r[79] = x79;
    r[83] = x83;
    r[86] = x86;
}
