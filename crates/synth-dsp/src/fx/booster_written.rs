//! Made from `face_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xde581d8141c70e61,
    order: &[(1, 1), (4, 4), (9, 9), (0, 0), (2, 2), (3, 3), (5, 5), (6, 6), (7, 7), (8, 8)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 179] = r.first_chunk_mut().unwrap();
    let x8 = add(r[2], r[3]);
    let x9 = add(r[3], r[4]);
    let x10 = sub(r[5], x9);
    let x11 = sub(r[6], r[5]);
    let x12 = add(r[4], r[7]);
    let x74 = sub(r[72], r[1]);
    let x80 = less(x74, r[79], r[0]);
    let x84 = mul(r[83], r[7]);
    let x86 = less(x80, r[76], r[71]);
    let x90 = more(x8, r[88], x86);
    let x97 = mul(r[93], x90);
    let x100 = mul(r[99], r[73]);
    let x103 = mul(r[102], r[73]);
    let x135 = less(r[0], r[134], r[71]);
    r[10] = x10;
    r[11] = x11;
    r[12] = x12;
    r[84] = x84;
    r[86] = x86;
    r[90] = x90;
    r[97] = x97;
    r[100] = x100;
    r[103] = x103;
    r[135] = x135;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 179] = r.first_chunk_mut().unwrap();
    let x32 = add(r[31], r[29]);
    let x34 = sub(r[33], r[29]);
    let x36 = add(r[35], r[29]);
    let x37 = sub(r[12], r[30]);
    let x38 = add(r[11], r[30]);
    let x40 = mul(r[29], r[39]);
    let x42 = add(r[41], x40);
    let x44 = sub(r[43], x40);
    let x45 = sub(x34, x40);
    let x46 = add(x36, x40);
    let x48 = mul(r[30], r[47]);
    let x49 = sub(r[10], x48);
    let x50 = add(x38, x48);
    let x54 = add(x45, r[52]);
    let x55 = sub(x32, r[52]);
    let x57 = add(r[56], r[52]);
    let x58 = sub(x50, r[53]);
    let x59 = add(x37, r[53]);
    let x61 = mul(r[52], r[60]);
    let x62 = add(x42, x61);
    let x64 = sub(r[63], x61);
    let x65 = sub(x55, x61);
    let x66 = add(x57, x61);
    let x68 = mul(r[53], r[67]);
    let x69 = sub(x49, x68);
    let x70 = add(x59, x68);
    let x82 = add(x66, r[81]);
    let x85 = add(x70, r[84]);
    let x96 = sub(x62, r[95]);
    let x98 = sub(x69, r[97]);
    let x101 = sub(x98, r[100]);
    let x104 = sub(x85, r[103]);
    let x105 = inverse(x96);
    let x106 = mul(x65, x105);
    let x107 = less(x82, x106, x64);
    let x108 = more(r[29], x106, x44);
    let x109 = less(x104, x106, x101);
    let x110 = mul(x54, x105);
    let x111 = more(r[52], x110, x64);
    let x112 = less(x46, x110, x44);
    let x113 = less(x58, x110, x101);
    let x114 = inverse(x107);
    let x115 = mul(x111, x114);
    let x116 = less(x112, x115, x108);
    let x117 = more(x113, x115, x109);
    let x118 = inverse(x116);
    let x119 = mul(x117, x118);
    let x120 = more(x109, x108, x119);
    let x121 = mul(x120, x114);
    let x122 = less(x101, x64, x121);
    let x123 = less(x122, x44, x119);
    let x124 = mul(x123, x105);
    let x146 = sub(x124, x119);
    let x147 = sub(x124, x121);
    r[96] = x96;
    r[107] = x107;
    r[116] = x116;
    r[119] = x119;
    r[121] = x121;
    r[124] = x124;
    r[146] = x146;
    r[147] = x147;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 179] = r.first_chunk_mut().unwrap();
    let x126 = less(r[90], r[125], r[124]);
    let x127 = mul(x126, r[91]);
    let x128 = more(r[86], r[22], x127);
    let x129 = mul(x128, r[87]);
    let x131 = more(r[7], r[130], r[121]);
    let x133 = mul(x131, r[132]);
    let x137 = less(r[135], r[136], x129);
    let x139 = mul(x137, r[138]);
    let x149 = mul(x139, r[148]);
    let x150 = sub(x149, r[0]);
    let x151 = sub(r[71], x129);
    let x153 = mul(x151, r[152]);
    let x154 = sub(x153, r[1]);
    let x156 = mul(x127, r[155]);
    let x157 = sub(x156, r[2]);
    let x158 = sub(x127, r[124]);
    let x160 = mul(x158, r[159]);
    let x161 = sub(x160, r[3]);
    let x162 = sub(r[121], r[124]);
    let x164 = mul(x162, r[163]);
    let x165 = sub(x164, r[4]);
    let x166 = sub(r[124], r[119]);
    let x168 = mul(x166, r[167]);
    let x169 = sub(x168, r[5]);
    let x171 = mul(r[119], r[170]);
    let x172 = sub(x171, r[6]);
    let x173 = add(r[121], x133);
    let x175 = mul(x173, r[174]);
    let x176 = sub(x175, r[7]);
    let x178 = sub(r[177], x133);
    r[150] = x150;
    r[154] = x154;
    r[157] = x157;
    r[161] = x161;
    r[165] = x165;
    r[169] = x169;
    r[172] = x172;
    r[176] = x176;
    r[178] = x178;
}
