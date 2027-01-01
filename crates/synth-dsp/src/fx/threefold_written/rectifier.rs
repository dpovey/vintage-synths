//! Made from `threefold_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xb01a4a261ed1a7df,
    order: &[(0, 0), (1, 1), (2, 2), (4, 4), (6, 5), (5, 6), (7, 3), (3, 7)],
    lists: [sample, round, end, sample],
};

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 140] = r.first_chunk_mut().unwrap();
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 140] = r.first_chunk_mut().unwrap();
    let x5 = add(r[4], r[2]);
    let x7 = mul(r[2], r[6]);
    let x8 = add(r[2], x7);
    let x9 = add(x5, x7);
    let x11 = mul(r[3], r[10]);
    let x12 = add(r[3], x11);
    let x16 = add(r[2], r[14]);
    let x17 = add(x9, r[14]);
    let x18 = add(r[3], r[15]);
    let x19 = add(x12, r[15]);
    let x21 = mul(r[14], r[20]);
    let x22 = add(r[14], x21);
    let x23 = add(x17, x21);
    let x25 = mul(r[15], r[24]);
    let x26 = add(x19, x25);
    let x34 = add(r[0], r[29]);
    let x36 = mul(r[28], r[35]);
    let x40 = sub(r[39], x36);
    let x42 = add(r[41], x36);
    let x44 = mul(r[29], r[43]);
    let x46 = sub(x44, x18);
    let x51 = add(r[50], r[48]);
    let x52 = sub(r[28], r[48]);
    let x54 = sub(x34, r[49]);
    let x57 = mul(r[48], r[56]);
    let x58 = add(x51, x57);
    let x59 = sub(x52, x57);
    let x60 = add(x42, x57);
    let x62 = mul(r[49], r[61]);
    let x63 = sub(x54, x62);
    let x64 = add(x46, x62);
    let x69 = add(r[68], r[66]);
    let x72 = mul(r[66], r[71]);
    let x74 = add(r[73], x72);
    let x75 = add(r[66], x72);
    let x76 = add(x69, x72);
    let x78 = mul(r[67], r[77]);
    let x79 = add(r[67], x78);
    let x81 = add(x76, r[80]);
    let x82 = add(x23, r[80]);
    let x86 = more(x26, x8, r[83]);
    let x87 = less(x64, r[2], r[83]);
    let x88 = more(x86, x22, r[84]);
    let x89 = less(x87, r[14], r[84]);
    let x90 = less(x89, x40, r[85]);
    let x91 = more(x63, r[28], r[85]);
    let x92 = inverse(x60);
    let x93 = mul(x59, x92);
    let x94 = mul(x93, x16);
    let x95 = more(x58, x93, x57);
    let x96 = less(x91, x93, x90);
    let x98 = mul(x95, r[97]);
    let x100 = less(r[99], x98, x74);
    let x101 = mul(x98, x72);
    let x102 = more(x96, x98, x78);
    let x103 = inverse(x100);
    let x104 = mul(x75, x103);
    let x105 = less(r[80], x104, x94);
    let x106 = more(x81, x104, x101);
    let x107 = more(x79, x104, x102);
    let x108 = inverse(x105);
    let x109 = mul(x82, x108);
    let x110 = less(r[80], x109, x106);
    let x111 = more(x88, x109, x107);
    let x112 = inverse(x110);
    let x113 = mul(x111, x112);
    let x114 = more(x107, x106, x113);
    let x115 = mul(x114, x108);
    let x116 = more(x102, x94, x115);
    let x117 = more(x116, x101, x113);
    let x118 = mul(x117, x103);
    let x119 = more(x78, x74, x118);
    let x120 = more(x119, x72, x113);
    let x122 = mul(x120, r[121]);
    let x123 = less(x90, x16, x115);
    let x124 = less(x123, x57, x122);
    let x125 = mul(x124, x92);
    let x126 = add(r[83], x115);
    let x127 = add(r[84], x115);
    let x128 = sub(r[85], x125);
    let x129 = add(x122, x125);
    let x131 = sub(r[130], x129);
    let x132 = add(x118, x113);
    r[60] = x60;
    r[100] = x100;
    r[105] = x105;
    r[110] = x110;
    r[113] = x113;
    r[122] = x122;
    r[126] = x126;
    r[127] = x127;
    r[128] = x128;
    r[131] = x131;
    r[132] = x132;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 140] = r.first_chunk_mut().unwrap();
    let x134 = mul(r[122], r[133]);
    let x135 = add(x134, r[0]);
    let x137 = sub(r[136], x135);
    let x139 = sub(r[138], r[113]);
    r[137] = x137;
    r[139] = x139;
}
