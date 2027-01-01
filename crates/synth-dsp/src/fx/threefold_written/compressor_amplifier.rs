//! Made from `threefold_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<4> = Written {
    mark: 0x17939b96581042e2,
    order: &[(0, 0), (1, 1), (2, 2), (7, 7), (5, 5), (3, 3), (4, 4), (6, 6)],
    lists: [sample, round, end, sample],
};

fn sample(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 136] = r.first_chunk_mut().unwrap();
    let x62 = more(r[0], r[61], r[59]);
    let x64 = mul(r[63], r[60]);
    let x69 = mul(r[68], x62);
    r[62] = x62;
    r[64] = x64;
    r[69] = x69;
}

fn round(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 136] = r.first_chunk_mut().unwrap();
    let x7 = add(r[6], r[4]);
    let x8 = add(r[1], r[5]);
    let x10 = mul(r[4], r[9]);
    let x12 = add(r[11], x10);
    let x13 = add(r[4], x10);
    let x14 = add(x7, x10);
    let x16 = mul(r[5], r[15]);
    let x17 = add(x8, x16);
    let x21 = sub(r[19], x13);
    let x22 = sub(r[4], r[19]);
    let x24 = add(r[23], r[19]);
    let x25 = sub(x17, r[20]);
    let x26 = sub(r[20], r[5]);
    let x28 = mul(r[19], r[27]);
    let x29 = add(x12, x28);
    let x30 = sub(x22, x28);
    let x31 = add(x24, x28);
    let x33 = mul(r[20], r[32]);
    let x34 = add(x16, x33);
    let x35 = add(x26, x33);
    let x42 = add(r[41], r[37]);
    let x43 = add(r[2], r[38]);
    let x45 = mul(r[37], r[44]);
    let x46 = add(x31, x45);
    let x47 = add(r[37], x45);
    let x48 = add(x42, x45);
    let x50 = mul(r[38], r[49]);
    let x51 = sub(x35, x50);
    let x52 = add(x43, x50);
    let x57 = add(r[56], r[54]);
    let x58 = sub(r[55], r[2]);
    let x65 = sub(x51, r[64]);
    let x67 = add(x29, r[66]);
    let x70 = sub(r[69], x34);
    let x71 = inverse(x57);
    let x73 = mul(r[72], x71);
    let x75 = less(x48, x73, r[74]);
    let x76 = less(x52, x73, x58);
    let x77 = inverse(x14);
    let x78 = mul(x10, x77);
    let x79 = more(x67, x78, x21);
    let x80 = more(x28, x78, r[19]);
    let x81 = more(x70, x78, x25);
    let x82 = mul(r[4], x77);
    let x83 = more(x30, x82, x21);
    let x84 = less(x46, x82, r[19]);
    let x85 = more(x65, x82, x25);
    let x86 = inverse(x79);
    let x87 = mul(x83, x86);
    let x88 = more(x84, x87, x80);
    let x90 = more(x45, x87, r[89]);
    let x91 = less(x85, x87, x81);
    let x93 = mul(r[92], x86);
    let x94 = less(x47, x93, x80);
    let x96 = less(x75, x93, r[95]);
    let x97 = less(x76, x93, x81);
    let x98 = inverse(x88);
    let x99 = mul(x94, x98);
    let x100 = less(x96, x99, x90);
    let x101 = more(x97, x99, x91);
    let x102 = inverse(x100);
    let x103 = mul(x101, x102);
    let x104 = more(x91, x90, x103);
    let x105 = mul(x104, x98);
    let x106 = more(x81, x80, x105);
    let x108 = less(x106, r[107], x103);
    let x109 = mul(x108, x86);
    let x110 = less(x25, x21, x109);
    let x111 = more(x110, r[19], x105);
    let x112 = mul(x111, x77);
    let x114 = less(x58, r[113], x103);
    let x115 = mul(x114, x71);
    let x120 = sub(x109, x112);
    let x121 = sub(x109, x105);
    let x122 = sub(x105, x103);
    let x124 = sub(r[123], x115);
    r[14] = x14;
    r[57] = x57;
    r[79] = x79;
    r[88] = x88;
    r[100] = x100;
    r[103] = x103;
    r[109] = x109;
    r[112] = x112;
    r[115] = x115;
    r[120] = x120;
    r[121] = x121;
    r[122] = x122;
    r[124] = x124;
}

fn end(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 136] = r.first_chunk_mut().unwrap();
    let x117 = more(r[62], r[116], r[109]);
    let x119 = mul(x117, r[118]);
    let x125 = add(r[59], x119);
    let x127 = mul(x125, r[126]);
    let x128 = sub(x127, r[0]);
    let x130 = mul(r[112], r[129]);
    let x131 = sub(x130, r[1]);
    let x132 = sub(r[103], r[115]);
    let x134 = mul(x132, r[133]);
    let x135 = sub(x134, r[2]);
    r[128] = x128;
    r[131] = x131;
    r[135] = x135;
}
