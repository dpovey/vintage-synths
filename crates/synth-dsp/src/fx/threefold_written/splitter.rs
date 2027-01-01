//! Made from `threefold_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xca6bf5ca707bee37,
    order: &[(0, 0), (6, 6), (7, 7), (2, 2), (1, 1), (3, 3), (4, 4), (5, 5)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 118] = r.first_chunk_mut().unwrap();
    let x52 = less(r[8], r[51], r[49]);
    let x56 = mul(r[55], r[9]);
    let x61 = mul(r[60], r[10]);
    let x68 = mul(r[65], x52);
    let x71 = mul(r[70], r[50]);
    let x74 = mul(r[73], r[50]);
    r[52] = x52;
    r[56] = x56;
    r[61] = x61;
    r[68] = x68;
    r[71] = x71;
    r[74] = x74;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 118] = r.first_chunk_mut().unwrap();
    let x21 = add(r[20], r[2]);
    let x22 = sub(r[9], r[4]);
    let x23 = add(r[10], r[4]);
    let x25 = mul(r[2], r[24]);
    let x27 = add(r[26], x25);
    let x28 = add(r[2], x25);
    let x29 = add(x21, x25);
    let x31 = mul(r[4], r[30]);
    let x32 = add(r[8], x31);
    let x33 = add(x23, x31);
    let x34 = sub(r[3], x28);
    let x35 = sub(r[2], r[3]);
    let x37 = add(r[36], r[3]);
    let x38 = sub(x33, r[5]);
    let x39 = add(x22, r[5]);
    let x41 = mul(r[3], r[40]);
    let x42 = add(x27, x41);
    let x43 = sub(x35, x41);
    let x44 = add(x37, x41);
    let x46 = mul(r[5], r[45]);
    let x47 = add(x32, x46);
    let x48 = add(x39, x46);
    let x54 = add(x44, r[53]);
    let x57 = add(x48, r[56]);
    let x59 = add(x29, r[58]);
    let x62 = add(x38, r[61]);
    let x14 = sub(x42, r[67]);
    let x69 = add(x47, r[68]);
    let x72 = add(x69, r[71]);
    let x75 = sub(x57, r[74]);
    let x76 = inverse(x14);
    let x77 = mul(x43, x76);
    let x15 = more(x54, x77, x41);
    let x78 = less(r[2], x77, x25);
    let x79 = more(x75, x77, x72);
    let x80 = mul(x34, x76);
    let x81 = less(r[3], x80, x41);
    let x82 = more(x59, x80, x25);
    let x83 = more(x62, x80, x72);
    let x84 = inverse(x15);
    let x85 = mul(x81, x84);
    let x16 = less(x82, x85, x78);
    let x86 = more(x83, x85, x79);
    let x87 = inverse(x16);
    let x88 = mul(x86, x87);
    let x89 = more(x79, x78, x88);
    let x90 = mul(x89, x84);
    let x91 = less(x72, x41, x90);
    let x92 = less(x91, x25, x88);
    let x93 = mul(x92, x76);
    let x105 = add(x93, x88);
    let x6 = sub(r[106], x105);
    let x107 = add(x93, x90);
    let x7 = sub(r[108], x107);
    r[6] = x6;
    r[7] = x7;
    r[14] = x14;
    r[15] = x15;
    r[16] = x16;
    r[88] = x88;
    r[90] = x90;
    r[93] = x93;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 118] = r.first_chunk_mut().unwrap();
    let x95 = more(r[52], r[94], r[93]);
    let x96 = mul(x95, r[63]);
    let x98 = more(r[10], r[97], r[88]);
    let x100 = mul(x98, r[99]);
    let x102 = more(r[9], r[101], r[90]);
    let x104 = mul(x102, r[103]);
    let x109 = add(x96, r[93]);
    let x111 = mul(x109, r[110]);
    let x11 = sub(x111, r[8]);
    let x112 = add(r[90], x104);
    let x114 = mul(x112, r[113]);
    let x12 = sub(x114, r[9]);
    let x115 = add(r[88], x100);
    let x117 = mul(x115, r[116]);
    let x13 = sub(x117, r[10]);
    r[11] = x11;
    r[12] = x12;
    r[13] = x13;
}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 118] = r.first_chunk_mut().unwrap();
    let x19 = add(r[18], r[17]);
    let x63 = inverse(x19);
    let x65 = mul(r[64], x63);
    let x67 = mul(x65, r[66]);
    r[63] = x63;
    r[65] = x65;
    r[67] = x67;
}
