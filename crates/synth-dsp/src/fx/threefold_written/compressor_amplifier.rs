//! Made from `threefold_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<4> = Written {
    mark: 0xd6ecf5a923effee8,
    order: &[(0, 0), (1, 1), (2, 2), (7, 7), (5, 5), (3, 3), (4, 4), (6, 6)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 136] = r.first_chunk_mut().unwrap();
    let x72 = more(r[16], r[71], r[69]);
    let x74 = mul(r[73], r[70]);
    let x79 = mul(r[78], x72);
    r[72] = x72;
    r[74] = x74;
    r[79] = x79;
}

fn round(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 136] = r.first_chunk_mut().unwrap();
    let x28 = add(r[27], r[4]);
    let x29 = add(r[17], r[8]);
    let x31 = mul(r[4], r[30]);
    let x33 = add(r[32], x31);
    let x34 = add(r[4], x31);
    let x23 = add(x28, x31);
    let x36 = mul(r[8], r[35]);
    let x37 = add(x29, x36);
    let x38 = sub(r[5], x34);
    let x39 = sub(r[4], r[5]);
    let x41 = add(r[40], r[5]);
    let x42 = sub(x37, r[9]);
    let x43 = sub(r[9], r[8]);
    let x45 = mul(r[5], r[44]);
    let x46 = add(x33, x45);
    let x47 = sub(x39, x45);
    let x48 = add(x41, x45);
    let x50 = mul(r[9], r[49]);
    let x51 = add(x36, x50);
    let x52 = add(x43, x50);
    let x56 = add(r[55], r[6]);
    let x57 = add(r[18], r[10]);
    let x59 = mul(r[6], r[58]);
    let x60 = add(x48, x59);
    let x61 = add(r[6], x59);
    let x62 = add(x56, x59);
    let x64 = mul(r[10], r[63]);
    let x65 = sub(x52, x64);
    let x66 = add(x57, x64);
    let x22 = add(r[67], r[7]);
    let x68 = sub(r[11], r[18]);
    let x75 = sub(x65, r[74]);
    let x77 = add(x46, r[76]);
    let x80 = sub(r[79], x51);
    let x81 = inverse(x22);
    let x83 = mul(r[82], x81);
    let x85 = less(x62, x83, r[84]);
    let x86 = less(x66, x83, x68);
    let x87 = inverse(x23);
    let x88 = mul(x31, x87);
    let x24 = more(x77, x88, x38);
    let x89 = more(x45, x88, r[5]);
    let x90 = more(x80, x88, x42);
    let x91 = mul(r[4], x87);
    let x92 = more(x47, x91, x38);
    let x93 = less(x60, x91, r[5]);
    let x94 = more(x75, x91, x42);
    let x95 = inverse(x24);
    let x96 = mul(x92, x95);
    let x25 = more(x93, x96, x89);
    let x98 = more(x59, x96, r[97]);
    let x99 = less(x94, x96, x90);
    let x101 = mul(r[100], x95);
    let x102 = less(x61, x101, x89);
    let x104 = less(x85, x101, r[103]);
    let x105 = less(x86, x101, x90);
    let x106 = inverse(x25);
    let x107 = mul(x102, x106);
    let x26 = less(x104, x107, x98);
    let x108 = more(x105, x107, x99);
    let x109 = inverse(x26);
    let x110 = mul(x108, x109);
    let x111 = more(x99, x98, x110);
    let x112 = mul(x111, x106);
    let x113 = more(x90, x89, x112);
    let x115 = less(x113, r[114], x110);
    let x116 = mul(x115, x95);
    let x117 = less(x42, x38, x116);
    let x118 = more(x117, r[5], x112);
    let x119 = mul(x118, x87);
    let x121 = less(x68, r[120], x110);
    let x122 = mul(x121, x81);
    let x12 = sub(x116, x119);
    let x13 = sub(x116, x112);
    let x14 = sub(x112, x110);
    let x15 = sub(r[127], x122);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[110] = x110;
    r[116] = x116;
    r[119] = x119;
    r[122] = x122;
}

fn end(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 136] = r.first_chunk_mut().unwrap();
    let x124 = more(r[72], r[123], r[116]);
    let x126 = mul(x124, r[125]);
    let x128 = add(r[69], x126);
    let x130 = mul(x128, r[129]);
    let x19 = sub(x130, r[16]);
    let x132 = mul(r[119], r[131]);
    let x20 = sub(x132, r[17]);
    let x133 = sub(r[110], r[122]);
    let x135 = mul(x133, r[134]);
    let x21 = sub(x135, r[18]);
    r[19] = x19;
    r[20] = x20;
    r[21] = x21;
}

fn moved(_: &mut [[f64; 4]]) {}
