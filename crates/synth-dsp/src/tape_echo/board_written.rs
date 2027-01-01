//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xbf566bf3c17802b6,
    order: &[(6, 6), (5, 5), (7, 4), (13, 12), (0, 0), (1, 1), (2, 2), (3, 3), (9, 10), (4, 7), (12, 13), (8, 14), (11, 8), (14, 11), (15, 9), (10, 15)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 182] = r.first_chunk_mut().unwrap();
    let x14 = add(r[4], r[6]);
    let x61 = more(r[0], r[60], r[41]);
    let x63 = more(r[1], r[62], r[42]);
    let x65 = more(r[2], r[64], r[43]);
    let x67 = more(r[3], r[66], r[44]);
    let x69 = more(x63, r[68], x14);
    let x75 = more(x69, r[72], x61);
    let x81 = less(r[5], r[78], x67);
    let x88 = more(r[5], r[83], x81);
    let x95 = less(x88, r[90], x65);
    let x100 = more(x75, r[98], x95);
    let x105 = less(x100, r[102], r[6]);
    let x107 = mul(x105, r[106]);
    let x108 = less(r[6], r[40], x107);
    let x110 = mul(x108, r[109]);
    let x111 = more(x95, r[92], x110);
    let x112 = mul(x111, r[96]);
    let x114 = less(x65, r[113], x110);
    let x116 = more(x114, r[115], x112);
    let x118 = mul(x116, r[117]);
    let x119 = more(x81, r[80], x118);
    let x121 = less(x119, r[120], x112);
    let x123 = mul(x121, r[122]);
    let x124 = less(x67, r[58], x118);
    let x125 = mul(x124, r[76]);
    let x126 = less(x61, r[54], x110);
    let x127 = mul(x126, r[70]);
    let x129 = less(x14, r[128], x127);
    let x131 = more(x129, r[130], x110);
    let x133 = less(x131, r[132], x112);
    let x135 = more(x133, r[134], x107);
    let x137 = mul(x135, r[136]);
    let x139 = mul(r[138], x118);
    let x140 = less(x139, r[34], x125);
    let x141 = mul(x140, r[55]);
    let x142 = mul(r[27], x127);
    let x144 = less(x142, r[143], x110);
    let x145 = mul(x144, r[50]);
    let x146 = mul(r[15], x145);
    let x147 = mul(x146, r[47]);
    let x149 = mul(r[148], x147);
    let x151 = mul(x149, r[150]);
    let x152 = sub(r[41], x145);
    let x154 = mul(x152, r[153]);
    let x7 = sub(x154, r[0]);
    let x155 = sub(r[42], x137);
    let x157 = mul(x155, r[156]);
    let x8 = sub(x157, r[1]);
    let x158 = sub(r[43], x112);
    let x160 = mul(x158, r[159]);
    let x9 = sub(x160, r[2]);
    let x161 = add(r[44], x141);
    let x163 = mul(x161, r[162]);
    let x10 = sub(x163, r[3]);
    let x165 = mul(x110, r[164]);
    let x166 = add(x165, r[4]);
    let x11 = sub(r[167], x166);
    let x168 = add(x118, x123);
    let x170 = mul(x168, r[169]);
    let x171 = add(x170, r[5]);
    let x12 = sub(r[172], x171);
    let x173 = sub(x107, x110);
    let x175 = mul(x173, r[174]);
    let x13 = sub(x175, r[6]);
    let x177 = sub(r[176], x118);
    let x179 = sub(r[178], x110);
    let x181 = sub(r[180], x151);
    r[7] = x7;
    r[8] = x8;
    r[9] = x9;
    r[10] = x10;
    r[11] = x11;
    r[12] = x12;
    r[13] = x13;
    r[127] = x127;
    r[177] = x177;
    r[179] = x179;
    r[181] = x181;
}

fn round(_: &mut [[f64; 1]]) {}

fn end(_: &mut [[f64; 1]]) {}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 182] = r.first_chunk_mut().unwrap();
    let x17 = add(r[16], r[15]);
    let x19 = add(r[18], r[15]);
    let x21 = add(x19, r[20]);
    let x23 = add(x17, r[22]);
    let x25 = add(r[24], r[22]);
    let x27 = add(x25, r[26]);
    let x30 = add(r[29], r[28]);
    let x32 = add(r[31], r[28]);
    let x34 = add(x32, r[33]);
    let x37 = add(r[36], r[35]);
    let x40 = add(r[39], r[38]);
    let x46 = add(x21, r[45]);
    let x47 = inverse(x46);
    let x48 = mul(r[15], x47);
    let x49 = less(x23, x48, r[15]);
    let x50 = inverse(r[22]);
    let x51 = mul(x49, x50);
    let x52 = less(r[22], x51, x27);
    let x54 = mul(x51, r[53]);
    let x55 = inverse(r[28]);
    let x56 = mul(x30, x55);
    let x58 = mul(x56, r[57]);
    let x59 = less(r[28], x56, x34);
    let x70 = inverse(x52);
    let x72 = mul(r[71], x70);
    let x74 = more(r[73], x72, x54);
    let x76 = inverse(x59);
    let x78 = mul(r[77], x76);
    let x80 = more(r[79], x78, x58);
    let x83 = mul(x37, r[82]);
    let x85 = less(r[84], x83, x80);
    let x87 = mul(x83, r[86]);
    let x90 = mul(x85, r[89]);
    let x92 = mul(x90, r[91]);
    let x94 = more(x87, x90, r[93]);
    let x96 = inverse(x94);
    let x98 = mul(r[97], x96);
    let x99 = less(x74, x98, x92);
    let x102 = mul(x99, r[101]);
    let x104 = less(r[103], x102, x40);
    let x106 = inverse(x104);
    r[27] = x27;
    r[34] = x34;
    r[40] = x40;
    r[47] = x47;
    r[50] = x50;
    r[54] = x54;
    r[55] = x55;
    r[58] = x58;
    r[70] = x70;
    r[72] = x72;
    r[76] = x76;
    r[78] = x78;
    r[80] = x80;
    r[83] = x83;
    r[90] = x90;
    r[92] = x92;
    r[96] = x96;
    r[98] = x98;
    r[102] = x102;
    r[106] = x106;
}
