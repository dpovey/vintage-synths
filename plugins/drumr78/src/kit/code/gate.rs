//! Made from `../gates.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xa86f3b5a3e574166,
    order: &[(1, 1), (7, 7), (0, 0), (6, 6), (5, 5), (2, 2), (3, 3), (4, 4), (9, 9), (8, 8), (10, 10)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 156] = r.first_chunk_mut().unwrap();
    let x64 = mul(r[63], r[61]);
    let x67 = mul(r[66], r[62]);
    let x70 = mul(r[69], r[62]);
    let x73 = mul(r[72], r[60]);
    let x76 = mul(r[75], r[60]);
    let x79 = mul(r[78], r[60]);
    r[64] = x64;
    r[67] = x67;
    r[70] = x70;
    r[73] = x73;
    r[76] = x76;
    r[79] = x79;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 156] = r.first_chunk_mut().unwrap();
    let x7 = add(r[6], r[4]);
    let x9 = add(r[8], r[4]);
    let x10 = sub(r[5], r[0]);
    let x15 = add(r[14], r[12]);
    let x16 = add(x9, r[12]);
    let x17 = add(x10, r[13]);
    let x22 = add(r[21], r[19]);
    let x27 = mul(r[24], r[26]);
    let x29 = add(r[28], x27);
    let x31 = mul(r[25], r[30]);
    let x35 = sub(r[24], r[33]);
    let x37 = add(r[36], r[33]);
    let x38 = sub(r[34], r[25]);
    let x39 = add(x29, r[33]);
    let x40 = sub(x35, r[33]);
    let x41 = add(x37, r[33]);
    let x42 = add(x31, r[34]);
    let x43 = add(x38, r[34]);
    let x47 = add(x41, r[45]);
    let x49 = add(r[48], r[45]);
    let x50 = sub(x43, r[46]);
    let x51 = add(r[1], r[46]);
    let x55 = add(x47, r[53]);
    let x57 = add(r[56], r[53]);
    let x58 = sub(x50, r[54]);
    let x59 = add(r[2], r[54]);
    let x65 = sub(x17, r[64]);
    let x68 = sub(x51, r[67]);
    let x71 = sub(x59, r[70]);
    let x74 = add(x42, r[73]);
    let x77 = add(r[20], r[76]);
    let x80 = sub(x58, r[79]);
    let x81 = inverse(x22);
    let x83 = mul(r[82], x81);
    let x85 = less(x15, x83, r[84]);
    let x86 = less(r[13], x83, x77);
    let x87 = inverse(x85);
    let x88 = mul(r[12], x87);
    let x89 = less(x16, x88, r[12]);
    let x90 = less(x65, x88, x86);
    let x91 = inverse(x89);
    let x92 = mul(r[4], x91);
    let x93 = less(x7, x92, r[4]);
    let x94 = less(r[5], x92, x90);
    let x95 = inverse(x93);
    let x97 = mul(r[96], x95);
    let x99 = less(x39, x97, r[98]);
    let x100 = less(x74, x97, x94);
    let x101 = inverse(x99);
    let x102 = mul(x40, x101);
    let x103 = more(x55, x102, r[33]);
    let x104 = more(x80, x102, x100);
    let x105 = inverse(x49);
    let x106 = mul(r[45], x105);
    let x107 = less(x103, x106, r[45]);
    let x108 = more(x104, x106, x68);
    let x109 = inverse(x107);
    let x110 = mul(r[53], x109);
    let x111 = less(x57, x110, r[53]);
    let x112 = more(x71, x110, x108);
    let x113 = inverse(x111);
    let x114 = mul(x112, x113);
    let x115 = more(x108, r[53], x114);
    let x116 = mul(x115, x109);
    let x117 = more(x68, r[45], x116);
    let x118 = mul(x117, x105);
    let x119 = less(x100, r[33], x116);
    let x120 = mul(x119, x101);
    let x122 = less(x94, r[121], x120);
    let x123 = mul(x122, x95);
    let x124 = less(x90, r[4], x123);
    let x125 = mul(x124, x91);
    let x126 = less(x86, r[12], x125);
    let x127 = mul(x126, x87);
    let x129 = less(x77, r[128], x127);
    let x130 = mul(x129, x81);
    let x131 = add(x123, x125);
    let x133 = sub(r[132], x131);
    let x134 = add(x127, x125);
    let x136 = sub(r[135], x134);
    let x138 = sub(r[137], x130);
    let x140 = sub(r[139], x120);
    let x141 = add(x120, x116);
    let x143 = sub(r[142], x141);
    let x144 = sub(x116, x118);
    let x145 = sub(x116, x114);
    r[22] = x22;
    r[49] = x49;
    r[85] = x85;
    r[89] = x89;
    r[93] = x93;
    r[99] = x99;
    r[107] = x107;
    r[111] = x111;
    r[114] = x114;
    r[118] = x118;
    r[125] = x125;
    r[133] = x133;
    r[136] = x136;
    r[138] = x138;
    r[140] = x140;
    r[143] = x143;
    r[144] = x144;
    r[145] = x145;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 156] = r.first_chunk_mut().unwrap();
    let x146 = sub(r[61], r[125]);
    let x148 = mul(x146, r[147]);
    let x149 = sub(x148, r[0]);
    let x151 = mul(r[118], r[150]);
    let x152 = sub(x151, r[1]);
    let x154 = mul(r[114], r[153]);
    let x155 = sub(x154, r[2]);
    r[149] = x149;
    r[152] = x152;
    r[155] = x155;
}
