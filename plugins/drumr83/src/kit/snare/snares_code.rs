//! Made from `snare.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xdd70903cb50588ea,
    order: &[(0, 0), (8, 7), (15, 14), (21, 20), (20, 21), (19, 19), (12, 18), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6), (9, 9), (13, 13), (14, 15), (7, 8), (18, 12), (10, 10), (11, 11), (16, 16), (17, 17)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 0, bunches: 0, kinds: [0; 3], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 0, divisors: 0, end: 0 }, outputs: 0 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 215] = r.first_chunk_mut().unwrap();
    let x42 = sub(r[22], r[21]);
    let x103 = less(r[16], r[102], r[99]);
    let x105 = mul(r[104], r[100]);
    let x108 = mul(r[107], r[101]);
    let x111 = more(r[16], r[110], x103);
    let x113 = more(r[18], r[112], x111);
    let x115 = less(r[17], r[114], x113);
    let x118 = mul(r[117], r[19]);
    let x121 = more(r[22], r[120], x42);
    let x123 = mul(r[122], x121);
    let x126 = mul(r[125], x115);
    let x129 = mul(r[128], x115);
    let x144 = mul(x115, r[143]);
    let x146 = more(x121, r[145], x144);
    let x148 = mul(x146, r[147]);
    let x150 = less(x42, r[149], x144);
    let x152 = more(x150, r[151], x148);
    let x154 = mul(x152, r[153]);
    let x156 = more(r[19], r[155], x144);
    let x162 = less(x113, r[161], x144);
    let x164 = mul(x162, r[163]);
    let x166 = more(x111, r[165], x164);
    let x168 = mul(x166, r[167]);
    let x170 = more(x103, r[169], x168);
    let x172 = mul(x170, r[171]);
    let x187 = add(x172, x168);
    let x189 = mul(x187, r[188]);
    let x26 = sub(x189, r[16]);
    let x191 = mul(x144, r[190]);
    let x27 = sub(x191, r[17]);
    let x192 = sub(x164, x144);
    let x194 = mul(x192, r[193]);
    let x28 = sub(x194, r[18]);
    let x200 = sub(x144, x154);
    let x202 = mul(x200, r[201]);
    let x31 = sub(x202, r[21]);
    let x203 = add(x154, x148);
    let x205 = mul(x203, r[204]);
    let x32 = sub(x205, r[22]);
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[31] = x31;
    r[32] = x32;
    r[105] = x105;
    r[108] = x108;
    r[118] = x118;
    r[123] = x123;
    r[126] = x126;
    r[129] = x129;
    r[144] = x144;
    r[156] = x156;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 215] = r.first_chunk_mut().unwrap();
    let x48 = mul(r[4], r[47]);
    let x50 = add(r[49], x48);
    let x54 = mul(r[8], r[53]);
    let x55 = sub(r[20], x54);
    let x58 = sub(r[4], r[5]);
    let x60 = add(r[59], r[5]);
    let x62 = sub(r[9], r[8]);
    let x64 = mul(r[5], r[63]);
    let x65 = add(x50, x64);
    let x66 = sub(x58, x64);
    let x67 = add(x60, x64);
    let x69 = mul(r[9], r[68]);
    let x70 = sub(x55, x69);
    let x71 = add(x62, x69);
    let x75 = mul(r[6], r[74]);
    let x77 = add(r[76], x75);
    let x81 = mul(r[10], r[80]);
    let x82 = sub(r[23], x81);
    let x85 = sub(r[6], r[7]);
    let x87 = add(r[86], r[7]);
    let x89 = sub(r[11], r[10]);
    let x91 = mul(r[7], r[90]);
    let x92 = add(x77, x91);
    let x93 = sub(x85, x91);
    let x38 = add(x87, x91);
    let x95 = mul(r[11], r[94]);
    let x96 = sub(x82, x95);
    let x97 = add(x89, x95);
    let x106 = sub(x70, r[105]);
    let x109 = sub(x96, r[108]);
    let x36 = add(x67, r[116]);
    let x119 = add(x71, r[118]);
    let x124 = add(x97, r[123]);
    let x127 = sub(x119, r[126]);
    let x130 = sub(x124, r[129]);
    let x131 = inverse(x36);
    let x132 = mul(x64, x131);
    let x37 = more(x65, x132, x66);
    let x133 = more(x106, x132, x127);
    let x134 = inverse(x37);
    let x135 = inverse(x38);
    let x136 = mul(x91, x135);
    let x39 = more(x92, x136, x93);
    let x137 = more(x109, x136, x130);
    let x138 = inverse(x39);
    let x14 = mul(x137, x138);
    let x139 = less(x130, x93, x14);
    let x140 = mul(x139, x135);
    let x12 = mul(x133, x134);
    let x141 = less(x127, x66, x12);
    let x142 = mul(x141, x131);
    let x13 = sub(x12, x142);
    let x15 = sub(x14, x140);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[36] = x36;
    r[37] = x37;
    r[38] = x38;
    r[39] = x39;
    r[48] = x48;
    r[54] = x54;
    r[75] = x75;
    r[81] = x81;
    r[140] = x140;
    r[142] = x142;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 215] = r.first_chunk_mut().unwrap();
    let x46 = add(r[24], r[8]);
    let x51 = add(r[4], r[48]);
    let x56 = add(x46, r[54]);
    let x57 = sub(r[5], x51);
    let x61 = sub(x56, r[9]);
    let x73 = add(x61, r[10]);
    let x78 = add(r[6], r[75]);
    let x83 = add(x73, r[81]);
    let x84 = sub(r[7], x78);
    let x88 = sub(x83, r[11]);
    let x158 = more(r[156], r[157], r[142]);
    let x160 = mul(x158, r[159]);
    let x173 = more(x88, r[5], r[142]);
    let x174 = less(x173, x57, r[12]);
    let x175 = more(x174, r[7], r[140]);
    let x176 = less(x175, x84, r[14]);
    let x178 = mul(x176, r[177]);
    let x180 = more(r[25], r[179], x178);
    let x182 = mul(x180, r[181]);
    let x184 = mul(r[183], x182);
    let x186 = mul(x184, r[185]);
    let x195 = add(r[144], x160);
    let x197 = mul(x195, r[196]);
    let x29 = sub(x197, r[19]);
    let x199 = mul(r[12], r[198]);
    let x30 = sub(x199, r[20]);
    let x207 = mul(r[14], r[206]);
    let x33 = sub(x207, r[23]);
    let x209 = mul(x178, r[208]);
    let x210 = add(x209, r[24]);
    let x34 = sub(r[211], x210);
    let x212 = add(x178, x182);
    let x214 = mul(x212, r[213]);
    let x35 = sub(x214, r[25]);
    r[29] = x29;
    r[30] = x30;
    r[33] = x33;
    r[34] = x34;
    r[35] = x35;
    r[186] = x186;
}

fn moved(_: &mut [[f64; 1]]) {}
