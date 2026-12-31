//! Made from `face_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xe4330180851f3893,
    order: &[(1, 1), (4, 4), (9, 9), (0, 0), (2, 2), (3, 3), (5, 5), (6, 6), (7, 7), (8, 8)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 174] = r.first_chunk_mut().unwrap();
    let x7 = add(r[2], r[3]);
    let x8 = sub(r[4], x7);
    let x9 = sub(r[5], r[4]);
    let x10 = add(r[3], r[6]);
    let x72 = sub(r[70], r[1]);
    let x78 = less(x72, r[77], r[0]);
    let x82 = mul(r[81], r[6]);
    let x84 = less(x78, r[74], r[69]);
    let x88 = more(r[2], r[86], x84);
    let x95 = mul(r[91], x88);
    let x98 = mul(r[97], r[71]);
    let x101 = mul(r[100], r[71]);
    let x133 = less(r[0], r[132], r[69]);
    r[8] = x8;
    r[9] = x9;
    r[10] = x10;
    r[82] = x82;
    r[84] = x84;
    r[88] = x88;
    r[95] = x95;
    r[98] = x98;
    r[101] = x101;
    r[133] = x133;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 174] = r.first_chunk_mut().unwrap();
    let x30 = add(r[29], r[27]);
    let x32 = sub(r[31], r[27]);
    let x34 = add(r[33], r[27]);
    let x35 = sub(r[10], r[28]);
    let x36 = add(r[9], r[28]);
    let x38 = mul(r[27], r[37]);
    let x40 = add(r[39], x38);
    let x42 = sub(r[41], x38);
    let x43 = sub(x32, x38);
    let x44 = add(x34, x38);
    let x46 = mul(r[28], r[45]);
    let x47 = sub(r[8], x46);
    let x48 = add(x36, x46);
    let x52 = add(x43, r[50]);
    let x53 = sub(x30, r[50]);
    let x55 = add(r[54], r[50]);
    let x56 = sub(x48, r[51]);
    let x57 = add(x35, r[51]);
    let x59 = mul(r[50], r[58]);
    let x60 = add(x40, x59);
    let x62 = sub(r[61], x59);
    let x63 = sub(x53, x59);
    let x64 = add(x55, x59);
    let x66 = mul(r[51], r[65]);
    let x67 = sub(x47, x66);
    let x68 = add(x57, x66);
    let x80 = add(x64, r[79]);
    let x83 = add(x68, r[82]);
    let x94 = sub(x60, r[93]);
    let x96 = sub(x67, r[95]);
    let x99 = sub(x96, r[98]);
    let x102 = sub(x83, r[101]);
    let x103 = inverse(x94);
    let x104 = mul(x63, x103);
    let x105 = less(x80, x104, x62);
    let x106 = more(r[27], x104, x42);
    let x107 = less(x102, x104, x99);
    let x108 = mul(x52, x103);
    let x109 = more(r[50], x108, x62);
    let x110 = less(x44, x108, x42);
    let x111 = less(x56, x108, x99);
    let x112 = inverse(x105);
    let x113 = mul(x109, x112);
    let x114 = less(x110, x113, x106);
    let x115 = more(x111, x113, x107);
    let x116 = inverse(x114);
    let x117 = mul(x115, x116);
    let x118 = more(x107, x106, x117);
    let x119 = mul(x118, x112);
    let x120 = less(x99, x62, x119);
    let x121 = less(x120, x42, x117);
    let x122 = mul(x121, x103);
    let x144 = sub(x122, x117);
    let x145 = sub(x122, x119);
    r[94] = x94;
    r[105] = x105;
    r[114] = x114;
    r[117] = x117;
    r[119] = x119;
    r[122] = x122;
    r[144] = x144;
    r[145] = x145;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 174] = r.first_chunk_mut().unwrap();
    let x124 = less(r[88], r[123], r[122]);
    let x125 = mul(x124, r[89]);
    let x126 = more(r[84], r[20], x125);
    let x127 = mul(x126, r[85]);
    let x129 = more(r[6], r[128], r[119]);
    let x131 = mul(x129, r[130]);
    let x135 = less(r[133], r[134], x127);
    let x137 = mul(x135, r[136]);
    let x147 = mul(x137, r[146]);
    let x148 = sub(x147, r[0]);
    let x149 = sub(r[69], x127);
    let x151 = mul(x149, r[150]);
    let x152 = sub(x151, r[1]);
    let x153 = sub(x125, r[122]);
    let x155 = mul(x153, r[154]);
    let x156 = sub(x155, r[2]);
    let x157 = sub(r[119], r[122]);
    let x159 = mul(x157, r[158]);
    let x160 = sub(x159, r[3]);
    let x161 = sub(r[122], r[117]);
    let x163 = mul(x161, r[162]);
    let x164 = sub(x163, r[4]);
    let x166 = mul(r[117], r[165]);
    let x167 = sub(x166, r[5]);
    let x168 = add(r[119], x131);
    let x170 = mul(x168, r[169]);
    let x171 = sub(x170, r[6]);
    let x173 = sub(r[172], x131);
    r[148] = x148;
    r[152] = x152;
    r[156] = x156;
    r[160] = x160;
    r[164] = x164;
    r[167] = x167;
    r[171] = x171;
    r[173] = x173;
}
