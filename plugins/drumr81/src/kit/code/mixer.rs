//! Made from `../mixer.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x467307b1d2c7459d,
    order: &[(16, 16), (4, 4), (8, 8), (15, 15), (1, 1), (13, 13), (10, 10), (12, 12), (2, 2), (6, 6), (11, 11), (14, 14), (7, 7), (3, 3), (9, 9), (5, 5), (0, 0)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 236, bunches: 2, kinds: [1, 1, 2, 2, 2], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 44, divisors: 56, end: 58 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 236] = r.first_chunk_mut().unwrap();
    let x58 = add(r[34], r[35]);
    let x60 = add(r[39], r[40]);
    let x61 = sub(r[41], r[42]);
    let x93 = sub(r[92], r[34]);
    let x100 = less(x58, r[96], x93);
    let x106 = less(r[38], r[102], r[37]);
    let x110 = more(x106, r[109], r[38]);
    let x114 = mul(r[113], r[36]);
    let x119 = mul(r[118], x61);
    let x128 = more(r[39], r[123], x110);
    let x136 = more(x60, r[131], x128);
    let x143 = mul(r[139], x136);
    let x150 = mul(r[147], x100);
    let x173 = less(x61, r[172], r[91]);
    let x175 = mul(x173, r[174]);
    let x177 = less(r[36], r[176], r[91]);
    let x179 = mul(x177, r[178]);
    let x215 = mul(x179, r[214]);
    let x48 = sub(x215, r[36]);
    let x229 = mul(x175, r[228]);
    let x53 = sub(x229, r[41]);
    let x230 = sub(r[91], x175);
    let x232 = mul(x230, r[231]);
    let x54 = sub(x232, r[42]);
    r[48] = x48;
    r[53] = x53;
    r[54] = x54;
    r[93] = x93;
    r[100] = x100;
    r[110] = x110;
    r[114] = x114;
    r[119] = x119;
    r[128] = x128;
    r[136] = x136;
    r[143] = x143;
    r[150] = x150;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 236] = r.first_chunk_mut().unwrap();
    let x112 = sub(r[111], r[13]);
    let x117 = sub(r[116], r[15]);
    let x69 = add(r[68], r[14]);
    let x71 = sub(r[15], r[142]);
    let x56 = add(x69, x71);
    let x64 = add(r[63], r[12]);
    let x66 = sub(r[13], r[149]);
    let x57 = add(x64, x66);
    let x152 = inverse(x56);
    let x153 = inverse(x57);
    let x65 = sub(r[32], r[20]);
    let x67 = sub(r[21], r[114]);
    let x115 = more(r[150], x112, r[91]);
    let x151 = add(x65, x67);
    let x154 = sub(x151, x115);
    let x28 = mul(x154, x153);
    let x70 = sub(r[33], r[22]);
    let x72 = sub(r[23], r[119]);
    let x120 = more(r[143], x117, r[91]);
    let x144 = add(x70, x72);
    let x155 = sub(x144, x120);
    let x156 = more(x155, r[140], x28);
    let x30 = mul(x156, x152);
    let x29 = sub(r[91], x28);
    let x31 = sub(r[91], x30);
    let x24 = sub(x30, r[91]);
    let x25 = sub(r[203], x30);
    r[24] = x24;
    r[25] = x25;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[56] = x56;
    r[57] = x57;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 236] = r.first_chunk_mut().unwrap();
    let x158 = less(r[100], r[157], r[28]);
    let x159 = mul(x158, r[145]);
    let x160 = less(r[136], r[132], r[28]);
    let x162 = less(x160, r[161], r[30]);
    let x163 = mul(x162, r[137]);
    let x164 = less(r[128], r[124], r[28]);
    let x166 = more(x164, r[165], x163);
    let x167 = mul(x166, r[129]);
    let x168 = less(r[110], r[104], r[28]);
    let x170 = more(x168, r[169], x167);
    let x171 = mul(x170, r[121]);
    let x181 = more(r[38], r[180], x171);
    let x183 = mul(x181, r[182]);
    let x185 = more(r[37], r[184], r[28]);
    let x186 = less(x185, r[73], x171);
    let x187 = mul(x186, r[101]);
    let x193 = less(r[93], r[192], x159);
    let x194 = mul(x193, r[94]);
    let x196 = more(r[43], r[195], r[30]);
    let x198 = mul(x196, r[197]);
    let x200 = mul(r[199], x198);
    let x202 = mul(x200, r[201]);
    let x205 = mul(r[28], r[204]);
    let x44 = sub(x205, r[32]);
    let x207 = mul(r[30], r[206]);
    let x45 = sub(x207, r[33]);
    let x208 = sub(x159, x194);
    let x210 = mul(x208, r[209]);
    let x46 = sub(x210, r[34]);
    let x211 = sub(x159, r[28]);
    let x213 = mul(x211, r[212]);
    let x47 = sub(x213, r[35]);
    let x216 = add(r[28], x187);
    let x218 = mul(x216, r[217]);
    let x49 = sub(x218, r[37]);
    let x219 = add(x171, x183);
    let x221 = mul(x219, r[220]);
    let x50 = sub(x221, r[38]);
    let x222 = add(x163, x167);
    let x224 = mul(x222, r[223]);
    let x51 = sub(x224, r[39]);
    let x225 = sub(x163, r[30]);
    let x227 = mul(x225, r[226]);
    let x52 = sub(x227, r[40]);
    let x233 = add(r[30], x198);
    let x235 = mul(x233, r[234]);
    let x55 = sub(x235, r[43]);
    r[44] = x44;
    r[45] = x45;
    r[46] = x46;
    r[47] = x47;
    r[49] = x49;
    r[50] = x50;
    r[51] = x51;
    r[52] = x52;
    r[55] = x55;
    r[202] = x202;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 236] = r.first_chunk_mut().unwrap();
    let x75 = add(r[74], r[73]);
    let x77 = add(r[76], r[73]);
    let x79 = add(x77, r[78]);
    let x82 = add(r[81], r[80]);
    let x94 = inverse(x82);
    let x96 = mul(r[95], x94);
    let x99 = less(r[97], x96, r[98]);
    let x101 = inverse(x75);
    let x102 = mul(r[73], x101);
    let x104 = mul(x102, r[103]);
    let x105 = less(x79, x102, r[73]);
    let x108 = add(x105, r[107]);
    let x121 = inverse(x108);
    let x123 = mul(r[122], x121);
    let x124 = mul(x123, x104);
    let x127 = less(r[125], x123, r[126]);
    let x129 = inverse(x127);
    let x131 = mul(r[130], x129);
    let x132 = mul(x131, x124);
    let x135 = less(r[133], x131, r[134]);
    let x137 = inverse(x135);
    let x139 = mul(r[138], x137);
    let x140 = mul(x139, x132);
    let x142 = mul(x139, r[141]);
    let x145 = inverse(x99);
    let x147 = mul(r[146], x145);
    let x149 = mul(x147, r[148]);
    r[94] = x94;
    r[96] = x96;
    r[101] = x101;
    r[102] = x102;
    r[104] = x104;
    r[121] = x121;
    r[123] = x123;
    r[124] = x124;
    r[129] = x129;
    r[131] = x131;
    r[132] = x132;
    r[137] = x137;
    r[139] = x139;
    r[140] = x140;
    r[142] = x142;
    r[145] = x145;
    r[147] = x147;
    r[149] = x149;
}
