//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xf7aad99e6c137a6b,
    order: &[(4, 4), (7, 7), (1, 1), (9, 9), (5, 5), (0, 0), (11, 11), (2, 2), (8, 6), (6, 8), (10, 10), (3, 3)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 230, bunches: 2, kinds: [2, 2, 2, 2, 2], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 38, divisors: 44, end: 50 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 230] = r.first_chunk_mut().unwrap();
    let x50 = sub(r[34], r[33]);
    let x51 = sub(r[35], r[34]);
    let x52 = add(r[33], r[36]);
    let x53 = add(r[35], r[36]);
    let x54 = add(x52, r[37]);
    let x90 = less(x50, r[89], x51);
    let x94 = mul(r[93], x51);
    let x97 = mul(r[96], r[86]);
    let x102 = mul(r[101], r[37]);
    let x107 = mul(r[106], x90);
    let x114 = mul(r[113], x90);
    let x120 = mul(r[119], x90);
    let x123 = mul(r[122], r[85]);
    let x126 = mul(r[125], r[85]);
    r[51] = x51;
    r[53] = x53;
    r[54] = x54;
    r[90] = x90;
    r[94] = x94;
    r[97] = x97;
    r[102] = x102;
    r[107] = x107;
    r[114] = x114;
    r[120] = x120;
    r[123] = x123;
    r[126] = x126;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 230] = r.first_chunk_mut().unwrap();
    let x64 = mul(r[9], r[63]);
    let x68 = mul(r[17], r[67]);
    let x58 = add(r[57], r[8]);
    let x45 = add(r[11], x58);
    let x44 = add(r[84], r[12]);
    let x59 = sub(r[16], r[32]);
    let x83 = sub(r[19], r[97]);
    let x98 = add(x59, x83);
    let x72 = add(r[71], r[10]);
    let x78 = add(r[10], r[99]);
    let x100 = add(r[109], x72);
    let x110 = add(x78, x100);
    let x76 = sub(r[75], r[10]);
    let x46 = add(r[116], x76);
    let x66 = add(r[65], r[10]);
    let x74 = add(r[91], r[117]);
    let x92 = add(x64, x66);
    let x118 = add(x74, x92);
    let x69 = add(r[53], r[18]);
    let x79 = add(r[94], r[120]);
    let x95 = add(x68, x69);
    let x121 = add(x79, x95);
    let x127 = add(r[20], r[126]);
    let x128 = inverse(x44);
    let x130 = mul(r[129], x128);
    let x134 = inverse(x45);
    let x135 = mul(r[8], x134);
    let x137 = mul(x135, r[11]);
    let x139 = mul(r[11], x134);
    let x140 = mul(x139, r[8]);
    let x82 = add(r[81], r[11]);
    let x132 = less(x82, x130, r[131]);
    let x48 = less(x132, x139, r[11]);
    let x133 = less(r[19], x130, x127);
    let x141 = less(x133, x139, x98);
    let x142 = inverse(x46);
    let x144 = mul(r[143], x142);
    let x148 = less(r[147], x144, x118);
    let x150 = mul(x110, x142);
    let x153 = less(r[151], x150, r[152]);
    let x61 = add(r[60], r[9]);
    let x70 = add(r[10], r[10]);
    let x77 = add(r[111], x61);
    let x112 = sub(x77, x70);
    let x47 = less(x112, x150, x118);
    let x62 = sub(r[54], r[17]);
    let x73 = add(r[18], r[18]);
    let x80 = sub(r[102], r[114]);
    let x103 = sub(x62, r[123]);
    let x115 = add(x73, x80);
    let x124 = add(x103, x115);
    let x154 = more(x124, x150, x121);
    let x155 = inverse(x47);
    let x156 = mul(x148, x155);
    let x159 = inverse(x48);
    let x160 = mul(x137, x159);
    let x56 = add(r[55], r[8]);
    let x88 = add(r[87], r[104]);
    let x105 = add(x56, x88);
    let x136 = less(x105, x135, r[8]);
    let x146 = less(x136, x144, r[145]);
    let x157 = less(x146, x156, x153);
    let x49 = less(x157, x160, x140);
    let x108 = add(r[16], r[107]);
    let x138 = less(x108, x135, x98);
    let x149 = less(x138, x144, x121);
    let x158 = more(x149, x156, x154);
    let x161 = more(x158, x160, x141);
    let x162 = inverse(x49);
    let x163 = mul(x161, x162);
    let x164 = more(x141, x140, x163);
    let x165 = mul(x164, x159);
    let x166 = more(x154, x153, x163);
    let x25 = mul(x166, x155);
    let x168 = less(x121, r[167], x163);
    let x169 = more(x168, x118, x25);
    let x170 = mul(x169, x142);
    let x171 = less(x98, r[8], x163);
    let x172 = less(x171, r[11], x165);
    let x173 = mul(x172, x134);
    let x175 = less(x127, r[174], x165);
    let x176 = mul(x175, x128);
    let x201 = sub(r[202], x163);
    let x24 = sub(x201, x173);
    let x26 = add(x25, x170);
    let x203 = sub(r[204], x165);
    let x27 = sub(x203, x173);
    let x28 = sub(r[205], x176);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[44] = x44;
    r[45] = x45;
    r[46] = x46;
    r[47] = x47;
    r[48] = x48;
    r[49] = x49;
    r[163] = x163;
    r[170] = x170;
    r[173] = x173;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 230] = r.first_chunk_mut().unwrap();
    let x178 = more(r[90], r[177], r[163]);
    let x180 = more(x178, r[179], r[170]);
    let x182 = less(x180, r[181], r[25]);
    let x184 = mul(x182, r[183]);
    let x186 = less(r[37], r[185], r[170]);
    let x188 = mul(x186, r[187]);
    let x190 = less(r[51], r[189], x184);
    let x192 = less(x190, r[191], r[25]);
    let x194 = mul(x192, r[193]);
    let x206 = sub(r[86], r[173]);
    let x208 = mul(x206, r[207]);
    let x38 = sub(x208, r[32]);
    let x209 = add(r[170], x184);
    let x211 = mul(x209, r[210]);
    let x212 = add(x211, r[33]);
    let x39 = sub(r[213], x212);
    let x214 = sub(x184, x194);
    let x216 = mul(x214, r[215]);
    let x40 = sub(x216, r[34]);
    let x217 = sub(x194, r[25]);
    let x219 = mul(x217, r[218]);
    let x41 = sub(x219, r[35]);
    let x220 = add(r[170], r[25]);
    let x222 = mul(x220, r[221]);
    let x223 = add(x222, r[36]);
    let x42 = sub(r[224], x223);
    let x225 = sub(x188, r[170]);
    let x227 = mul(x225, r[226]);
    let x43 = sub(x227, r[37]);
    let x229 = sub(r[228], x188);
    r[38] = x38;
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
    r[42] = x42;
    r[43] = x43;
    r[229] = x229;
}

fn moved(_: &mut [[f64; 1]]) {}
