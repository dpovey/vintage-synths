//! Made from `threefold_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<4> = Written {
    mark: 0x7ed92ad126b54e28,
    order: &[(0, 0), (1, 1), (2, 2), (5, 5), (3, 3), (4, 4), (6, 6)],
    lists: [sample, round, end, sample],
};

fn sample(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 113] = r.first_chunk_mut().unwrap();
    let x54 = more(r[0], r[53], r[51]);
    let x56 = mul(r[55], r[52]);
    let x61 = mul(r[60], x54);
    r[54] = x54;
    r[56] = x56;
    r[61] = x61;
}

fn round(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 113] = r.first_chunk_mut().unwrap();
    let x6 = add(r[5], r[3]);
    let x7 = add(r[1], r[4]);
    let x9 = mul(r[3], r[8]);
    let x11 = add(r[10], x9);
    let x12 = add(r[3], x9);
    let x13 = add(x6, x9);
    let x15 = mul(r[4], r[14]);
    let x16 = add(x7, x15);
    let x20 = sub(r[18], x12);
    let x21 = sub(r[3], r[18]);
    let x23 = add(r[22], r[18]);
    let x24 = sub(x16, r[19]);
    let x25 = sub(r[19], r[4]);
    let x27 = mul(r[18], r[26]);
    let x28 = add(x11, x27);
    let x29 = sub(x21, x27);
    let x30 = add(x23, x27);
    let x32 = mul(r[19], r[31]);
    let x33 = add(x15, x32);
    let x34 = add(x25, x32);
    let x41 = add(r[40], r[36]);
    let x43 = mul(r[36], r[42]);
    let x44 = add(x30, x43);
    let x45 = add(r[36], x43);
    let x46 = add(x41, x43);
    let x48 = mul(r[37], r[47]);
    let x49 = sub(x34, x48);
    let x50 = add(r[37], x48);
    let x57 = sub(x49, r[56]);
    let x59 = add(x28, r[58]);
    let x62 = sub(r[61], x33);
    let x63 = inverse(x13);
    let x64 = mul(x9, x63);
    let x65 = more(x59, x64, x20);
    let x66 = more(x27, x64, r[18]);
    let x67 = more(x62, x64, x24);
    let x68 = mul(r[3], x63);
    let x69 = more(x29, x68, x20);
    let x70 = less(x44, x68, r[18]);
    let x71 = more(x57, x68, x24);
    let x72 = inverse(x65);
    let x73 = mul(x69, x72);
    let x74 = more(x70, x73, x66);
    let x76 = more(x43, x73, r[75]);
    let x77 = less(x71, x73, x67);
    let x79 = mul(r[78], x72);
    let x80 = less(x45, x79, x66);
    let x82 = less(x46, x79, r[81]);
    let x83 = less(x50, x79, x67);
    let x84 = inverse(x74);
    let x85 = mul(x80, x84);
    let x86 = less(x82, x85, x76);
    let x87 = more(x83, x85, x77);
    let x88 = inverse(x86);
    let x89 = mul(x87, x88);
    let x90 = more(x77, x76, x89);
    let x91 = mul(x90, x84);
    let x92 = more(x67, x66, x91);
    let x94 = less(x92, r[93], x89);
    let x95 = mul(x94, x72);
    let x96 = less(x24, x20, x95);
    let x97 = more(x96, r[18], x91);
    let x98 = mul(x97, x63);
    let x103 = sub(x95, x98);
    let x104 = sub(x95, x91);
    let x105 = sub(x91, x89);
    r[13] = x13;
    r[65] = x65;
    r[74] = x74;
    r[86] = x86;
    r[89] = x89;
    r[95] = x95;
    r[98] = x98;
    r[103] = x103;
    r[104] = x104;
    r[105] = x105;
}

fn end(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 113] = r.first_chunk_mut().unwrap();
    let x100 = more(r[54], r[99], r[95]);
    let x102 = mul(x100, r[101]);
    let x106 = add(r[51], x102);
    let x108 = mul(x106, r[107]);
    let x109 = sub(x108, r[0]);
    let x111 = mul(r[98], r[110]);
    let x112 = sub(x111, r[1]);
    r[109] = x109;
    r[112] = x112;
}
