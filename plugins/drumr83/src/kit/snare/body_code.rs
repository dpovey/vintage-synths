//! Made from `snare.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x6d5c3a07964a71a,
    order: &[(0, 0), (6, 12), (1, 1), (2, 2), (7, 7), (8, 8), (3, 3), (12, 6), (4, 4), (5, 5), (9, 9), (10, 10), (11, 11)],
    lists: [sample, round, end, |_| {}],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 157] = r.first_chunk_mut().unwrap();
    let x94 = mul(r[93], r[89]);
    let x97 = mul(r[96], r[90]);
    let x100 = mul(r[99], r[91]);
    let x103 = mul(r[102], r[92]);
    r[94] = x94;
    r[97] = x97;
    r[100] = x100;
    r[103] = x103;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 157] = r.first_chunk_mut().unwrap();
    let x6 = add(r[5], r[3]);
    let x10 = add(x6, r[8]);
    let x11 = sub(r[4], r[9]);
    let x18 = mul(r[13], r[17]);
    let x20 = add(r[19], x18);
    let x24 = mul(r[14], r[23]);
    let x25 = sub(r[0], x24);
    let x31 = sub(r[13], r[28]);
    let x33 = add(r[32], r[28]);
    let x35 = sub(r[29], r[14]);
    let x37 = mul(r[28], r[36]);
    let x38 = add(x20, x37);
    let x39 = sub(x31, x37);
    let x40 = add(x33, x37);
    let x42 = mul(r[29], r[41]);
    let x43 = sub(x25, x42);
    let x44 = add(x35, x42);
    let x49 = add(r[48], r[46]);
    let x53 = add(x49, r[51]);
    let x54 = sub(r[47], r[52]);
    let x61 = mul(r[56], r[60]);
    let x63 = add(r[62], x61);
    let x67 = mul(r[57], r[66]);
    let x68 = sub(r[1], x67);
    let x74 = sub(r[56], r[71]);
    let x76 = add(r[75], r[71]);
    let x78 = sub(r[72], r[57]);
    let x80 = mul(r[71], r[79]);
    let x81 = add(x63, x80);
    let x82 = sub(x74, x80);
    let x83 = add(x76, x80);
    let x85 = mul(r[72], r[84]);
    let x86 = sub(x68, x85);
    let x87 = add(x78, x85);
    let x95 = sub(x11, r[94]);
    let x98 = sub(x43, r[97]);
    let x101 = sub(x54, r[100]);
    let x104 = sub(x86, r[103]);
    let x105 = inverse(x10);
    let x107 = mul(r[106], x105);
    let x109 = less(x40, x107, r[108]);
    let x110 = less(x44, x107, x95);
    let x111 = inverse(x109);
    let x112 = mul(x37, x111);
    let x113 = more(x38, x112, x39);
    let x114 = more(x98, x112, x110);
    let x115 = inverse(x113);
    let x116 = inverse(x53);
    let x118 = mul(r[117], x116);
    let x120 = less(x83, x118, r[119]);
    let x121 = less(x87, x118, x101);
    let x122 = inverse(x120);
    let x123 = mul(x80, x122);
    let x124 = more(x81, x123, x82);
    let x125 = more(x104, x123, x121);
    let x126 = inverse(x124);
    let x127 = mul(x125, x126);
    let x128 = less(x121, x82, x127);
    let x129 = mul(x128, x122);
    let x131 = less(x101, r[130], x129);
    let x132 = mul(x131, x116);
    let x133 = mul(x114, x115);
    let x134 = less(x110, x39, x133);
    let x135 = mul(x134, x111);
    let x137 = less(x95, r[136], x135);
    let x138 = mul(x137, x105);
    let x146 = sub(r[145], x138);
    let x147 = sub(x133, x135);
    let x149 = sub(r[148], x132);
    let x150 = sub(x127, x129);
    r[10] = x10;
    r[18] = x18;
    r[24] = x24;
    r[53] = x53;
    r[61] = x61;
    r[67] = x67;
    r[109] = x109;
    r[113] = x113;
    r[120] = x120;
    r[124] = x124;
    r[127] = x127;
    r[129] = x129;
    r[132] = x132;
    r[133] = x133;
    r[135] = x135;
    r[138] = x138;
    r[146] = x146;
    r[147] = x147;
    r[149] = x149;
    r[150] = x150;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 157] = r.first_chunk_mut().unwrap();
    let x21 = add(r[13], r[18]);
    let x26 = add(r[14], r[24]);
    let x30 = sub(r[28], x21);
    let x34 = sub(x26, r[29]);
    let x59 = add(x34, r[57]);
    let x64 = add(r[56], r[61]);
    let x69 = add(x59, r[67]);
    let x73 = sub(r[71], x64);
    let x77 = sub(x69, r[72]);
    let x139 = more(x77, r[28], r[135]);
    let x140 = less(x139, x30, r[133]);
    let x141 = more(x140, r[71], r[129]);
    let x142 = less(x141, x73, r[127]);
    let x144 = mul(x142, r[143]);
    let x152 = mul(r[133], r[151]);
    let x153 = sub(x152, r[0]);
    let x155 = mul(r[127], r[154]);
    let x156 = sub(x155, r[1]);
    r[144] = x144;
    r[153] = x153;
    r[156] = x156;
}
