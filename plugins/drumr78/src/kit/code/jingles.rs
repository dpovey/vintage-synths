//! Made from `../gates.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x41c8a49fbee1e1ad,
    order: &[(1, 1), (2, 2), (0, 0), (8, 8), (3, 3), (4, 4), (6, 6), (7, 7), (5, 5), (10, 10), (9, 9), (11, 11)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 164] = r.first_chunk_mut().unwrap();
    let x85 = mul(r[84], r[81]);
    let x88 = mul(r[87], r[82]);
    let x91 = mul(r[90], r[80]);
    let x94 = mul(r[93], r[80]);
    let x97 = mul(r[96], r[83]);
    let x100 = mul(r[99], r[83]);
    r[85] = x85;
    r[88] = x88;
    r[91] = x91;
    r[94] = x94;
    r[97] = x97;
    r[100] = x100;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 164] = r.first_chunk_mut().unwrap();
    let x49 = add(r[48], r[8]);
    let x40 = add(r[50], r[8]);
    let x51 = sub(r[16], r[32]);
    let x53 = add(r[52], r[9]);
    let x42 = add(r[54], r[9]);
    let x55 = sub(r[17], r[33]);
    let x57 = mul(r[10], r[56]);
    let x59 = add(r[58], x57);
    let x61 = mul(r[18], r[60]);
    let x62 = sub(r[10], r[11]);
    let x64 = add(r[63], r[11]);
    let x65 = sub(r[19], r[18]);
    let x66 = add(x59, r[11]);
    let x67 = sub(x62, r[11]);
    let x68 = add(x64, r[11]);
    let x69 = add(x61, r[19]);
    let x70 = add(x65, r[19]);
    let x71 = add(x68, r[12]);
    let x45 = add(r[72], r[12]);
    let x73 = sub(x70, r[20]);
    let x74 = add(r[34], r[20]);
    let x75 = add(x71, r[13]);
    let x77 = add(r[76], r[13]);
    let x78 = sub(x73, r[21]);
    let x79 = add(r[35], r[21]);
    let x86 = sub(x51, r[85]);
    let x89 = sub(x55, r[88]);
    let x92 = add(x69, r[91]);
    let x95 = sub(x78, r[94]);
    let x98 = sub(x74, r[97]);
    let x101 = sub(x79, r[100]);
    let x102 = inverse(x40);
    let x103 = mul(r[8], x102);
    let x41 = less(x49, x103, r[8]);
    let x104 = less(r[16], x103, x86);
    let x105 = inverse(x41);
    let x107 = mul(r[106], x105);
    let x109 = less(x66, x107, r[108]);
    let x110 = less(x92, x107, x104);
    let x111 = inverse(x42);
    let x112 = mul(r[9], x111);
    let x43 = less(x53, x112, r[9]);
    let x113 = less(r[17], x112, x89);
    let x114 = inverse(x43);
    let x116 = mul(r[115], x114);
    let x44 = less(x109, x116, r[117]);
    let x118 = less(x110, x116, x113);
    let x119 = inverse(x44);
    let x120 = mul(x67, x119);
    let x121 = more(x75, x120, r[11]);
    let x122 = more(x95, x120, x118);
    let x123 = inverse(x45);
    let x124 = mul(r[12], x123);
    let x46 = less(x121, x124, r[12]);
    let x125 = more(x122, x124, x98);
    let x126 = inverse(x46);
    let x127 = mul(r[13], x126);
    let x47 = less(x77, x127, r[13]);
    let x128 = more(x101, x127, x125);
    let x129 = inverse(x47);
    let x130 = mul(x128, x129);
    let x131 = more(x125, r[13], x130);
    let x132 = mul(x131, x126);
    let x133 = more(x98, r[12], x132);
    let x134 = mul(x133, x123);
    let x135 = less(x118, r[11], x132);
    let x136 = mul(x135, x119);
    let x138 = less(x113, r[137], x136);
    let x139 = mul(x138, x114);
    let x140 = less(x89, r[9], x139);
    let x141 = mul(x140, x111);
    let x143 = less(x104, r[142], x136);
    let x144 = mul(x143, x105);
    let x145 = less(x86, r[8], x144);
    let x146 = mul(x145, x102);
    let x147 = add(x144, x146);
    let x24 = sub(r[148], x147);
    let x149 = add(x139, x141);
    let x25 = sub(r[150], x149);
    let x26 = sub(r[151], x136);
    let x152 = add(x136, x132);
    let x27 = sub(r[153], x152);
    let x28 = sub(x132, x134);
    let x29 = sub(x132, x130);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[40] = x40;
    r[41] = x41;
    r[42] = x42;
    r[43] = x43;
    r[44] = x44;
    r[45] = x45;
    r[46] = x46;
    r[47] = x47;
    r[130] = x130;
    r[134] = x134;
    r[141] = x141;
    r[146] = x146;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 164] = r.first_chunk_mut().unwrap();
    let x154 = sub(r[81], r[146]);
    let x156 = mul(x154, r[155]);
    let x36 = sub(x156, r[32]);
    let x157 = sub(r[82], r[141]);
    let x159 = mul(x157, r[158]);
    let x37 = sub(x159, r[33]);
    let x161 = mul(r[134], r[160]);
    let x38 = sub(x161, r[34]);
    let x163 = mul(r[130], r[162]);
    let x39 = sub(x163, r[35]);
    r[36] = x36;
    r[37] = x37;
    r[38] = x38;
    r[39] = x39;
}

fn moved(_: &mut [[f64; 1]]) {}
