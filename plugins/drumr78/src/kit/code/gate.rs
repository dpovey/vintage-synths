//! Made from `../gates.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x30c01d960f8a744f,
    order: &[(1, 1), (7, 7), (0, 0), (6, 6), (5, 5), (2, 2), (3, 3), (4, 4), (9, 9), (8, 8), (10, 10)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 160] = r.first_chunk_mut().unwrap();
    let x84 = mul(r[83], r[81]);
    let x87 = mul(r[86], r[82]);
    let x90 = mul(r[89], r[82]);
    let x93 = mul(r[92], r[80]);
    let x96 = mul(r[95], r[80]);
    let x99 = mul(r[98], r[80]);
    r[84] = x84;
    r[87] = x87;
    r[90] = x90;
    r[93] = x93;
    r[96] = x96;
    r[99] = x99;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 160] = r.first_chunk_mut().unwrap();
    let x47 = add(r[46], r[8]);
    let x49 = add(r[48], r[8]);
    let x50 = sub(r[16], r[32]);
    let x52 = add(r[51], r[9]);
    let x53 = add(x49, r[9]);
    let x54 = add(x50, r[17]);
    let x38 = add(r[55], r[10]);
    let x57 = mul(r[11], r[56]);
    let x59 = add(r[58], x57);
    let x61 = mul(r[19], r[60]);
    let x62 = sub(r[11], r[12]);
    let x64 = add(r[63], r[12]);
    let x65 = sub(r[20], r[19]);
    let x66 = add(x59, r[12]);
    let x67 = sub(x62, r[12]);
    let x68 = add(x64, r[12]);
    let x69 = add(x61, r[20]);
    let x70 = add(x65, r[20]);
    let x71 = add(x68, r[13]);
    let x43 = add(r[72], r[13]);
    let x73 = sub(x70, r[21]);
    let x74 = add(r[33], r[21]);
    let x75 = add(x71, r[14]);
    let x77 = add(r[76], r[14]);
    let x78 = sub(x73, r[22]);
    let x79 = add(r[34], r[22]);
    let x85 = sub(x54, r[84]);
    let x88 = sub(x74, r[87]);
    let x91 = sub(x79, r[90]);
    let x94 = add(x69, r[93]);
    let x97 = add(r[18], r[96]);
    let x100 = sub(x78, r[99]);
    let x101 = inverse(x38);
    let x103 = mul(r[102], x101);
    let x39 = less(x52, x103, r[104]);
    let x105 = less(r[17], x103, x97);
    let x106 = inverse(x39);
    let x107 = mul(r[9], x106);
    let x40 = less(x53, x107, r[9]);
    let x108 = less(x85, x107, x105);
    let x109 = inverse(x40);
    let x110 = mul(r[8], x109);
    let x41 = less(x47, x110, r[8]);
    let x111 = less(r[16], x110, x108);
    let x112 = inverse(x41);
    let x114 = mul(r[113], x112);
    let x42 = less(x66, x114, r[115]);
    let x116 = less(x94, x114, x111);
    let x117 = inverse(x42);
    let x118 = mul(x67, x117);
    let x119 = more(x75, x118, r[12]);
    let x120 = more(x100, x118, x116);
    let x121 = inverse(x43);
    let x122 = mul(r[13], x121);
    let x44 = less(x119, x122, r[13]);
    let x123 = more(x120, x122, x88);
    let x124 = inverse(x44);
    let x125 = mul(r[14], x124);
    let x45 = less(x77, x125, r[14]);
    let x126 = more(x91, x125, x123);
    let x127 = inverse(x45);
    let x128 = mul(x126, x127);
    let x129 = more(x123, r[14], x128);
    let x130 = mul(x129, x124);
    let x131 = more(x88, r[13], x130);
    let x132 = mul(x131, x121);
    let x133 = less(x116, r[12], x130);
    let x134 = mul(x133, x117);
    let x136 = less(x111, r[135], x134);
    let x137 = mul(x136, x112);
    let x138 = less(x108, r[8], x137);
    let x139 = mul(x138, x109);
    let x140 = less(x105, r[9], x139);
    let x141 = mul(x140, x106);
    let x143 = less(x97, r[142], x141);
    let x144 = mul(x143, x101);
    let x145 = add(x137, x139);
    let x24 = sub(r[146], x145);
    let x147 = add(x141, x139);
    let x25 = sub(r[148], x147);
    let x26 = sub(r[149], x144);
    let x27 = sub(r[150], x134);
    let x151 = add(x134, x130);
    let x28 = sub(r[152], x151);
    let x29 = sub(x130, x132);
    let x30 = sub(x130, x128);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[38] = x38;
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
    r[42] = x42;
    r[43] = x43;
    r[44] = x44;
    r[45] = x45;
    r[128] = x128;
    r[132] = x132;
    r[139] = x139;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 160] = r.first_chunk_mut().unwrap();
    let x153 = sub(r[81], r[139]);
    let x155 = mul(x153, r[154]);
    let x35 = sub(x155, r[32]);
    let x157 = mul(r[132], r[156]);
    let x36 = sub(x157, r[33]);
    let x159 = mul(r[128], r[158]);
    let x37 = sub(x159, r[34]);
    r[35] = x35;
    r[36] = x36;
    r[37] = x37;
}

fn moved(_: &mut [[f64; 1]]) {}
