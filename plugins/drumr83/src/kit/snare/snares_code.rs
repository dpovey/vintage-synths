//! Made from `snare.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xf2590b1f9c81c73d,
    order: &[(7, 6), (0, 0), (12, 13), (5, 4), (21, 21), (13, 12), (10, 11), (3, 3), (14, 14), (2, 2), (15, 15), (1, 1), (6, 19), (16, 16), (4, 5), (19, 7), (17, 17), (11, 10), (20, 20), (9, 9), (18, 18), (8, 8)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 213, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 26, divisors: 36, end: 40 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 213] = r.first_chunk_mut().unwrap();
    let x42 = sub(r[23], r[22]);
    let x103 = mul(r[102], r[101]);
    let x106 = more(r[18], r[105], r[18]);
    let x108 = mul(r[107], r[100]);
    let x111 = more(r[20], r[110], x106);
    let x113 = less(x111, r[112], r[99]);
    let x115 = more(x42, r[114], r[23]);
    let x117 = less(r[19], r[116], x113);
    let x119 = more(r[21], r[118], x117);
    let x121 = less(x115, r[120], x117);
    let x123 = mul(r[122], x121);
    let x127 = mul(r[126], x119);
    let x146 = mul(x121, r[145]);
    let x148 = mul(x117, r[147]);
    let x150 = less(x113, r[149], x148);
    let x152 = mul(x150, r[151]);
    let x154 = more(r[23], r[153], x146);
    let x156 = mul(x154, r[155]);
    let x158 = more(x106, r[157], r[99]);
    let x160 = more(x158, r[159], x152);
    let x162 = mul(x160, r[161]);
    let x164 = less(r[18], r[163], r[99]);
    let x166 = more(x164, r[165], x162);
    let x168 = mul(x166, r[167]);
    let x187 = add(x168, x162);
    let x189 = mul(x187, r[188]);
    let x28 = sub(x189, r[18]);
    let x191 = mul(x148, r[190]);
    let x29 = sub(x191, r[19]);
    let x192 = sub(x152, x148);
    let x194 = mul(x192, r[193]);
    let x30 = sub(x194, r[20]);
    let x198 = add(x148, x156);
    let x200 = mul(x198, r[199]);
    let x32 = sub(x200, r[22]);
    let x201 = add(x156, x146);
    let x203 = mul(x201, r[202]);
    let x204 = add(x203, r[23]);
    let x33 = sub(r[205], x204);
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[32] = x32;
    r[33] = x33;
    r[103] = x103;
    r[108] = x108;
    r[119] = x119;
    r[123] = x123;
    r[127] = x127;
    r[148] = x148;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 213] = r.first_chunk_mut().unwrap();
    let x48 = mul(r[4], r[47]);
    let x54 = mul(r[8], r[53]);
    let x64 = mul(r[5], r[63]);
    let x58 = sub(r[4], r[5]);
    let x66 = sub(x58, x64);
    let x69 = mul(r[9], r[68]);
    let x75 = mul(r[6], r[74]);
    let x81 = mul(r[10], r[80]);
    let x91 = mul(r[7], r[90]);
    let x85 = sub(r[6], r[7]);
    let x93 = sub(x85, x91);
    let x87 = add(r[86], r[7]);
    let x36 = add(x91, x87);
    let x95 = mul(r[11], r[94]);
    let x89 = sub(r[11], r[10]);
    let x97 = sub(x95, r[123]);
    let x124 = add(x89, x97);
    let x60 = add(r[59], r[5]);
    let x67 = add(r[125], x64);
    let x38 = add(x60, x67);
    let x62 = sub(r[9], r[8]);
    let x71 = add(r[127], x69);
    let x128 = add(x62, x71);
    let x129 = inverse(x36);
    let x130 = mul(x91, x129);
    let x77 = add(r[76], x75);
    let x92 = add(x91, x77);
    let x37 = more(x92, x130, x93);
    let x82 = sub(r[17], r[103]);
    let x96 = add(x81, x95);
    let x104 = sub(x82, x96);
    let x131 = more(x104, x130, x124);
    let x132 = inverse(x37);
    let x133 = inverse(x38);
    let x134 = mul(x64, x133);
    let x50 = add(r[49], x48);
    let x65 = add(x64, x50);
    let x39 = more(x65, x134, x66);
    let x55 = sub(r[16], r[108]);
    let x70 = add(x54, x69);
    let x109 = sub(x55, x70);
    let x135 = more(x109, x134, x128);
    let x136 = inverse(x39);
    let x12 = mul(x135, x136);
    let x137 = less(x128, x66, x12);
    let x138 = mul(x137, x133);
    let x14 = mul(x131, x132);
    let x139 = less(x124, x93, x14);
    let x140 = mul(x139, x129);
    let x13 = sub(x12, x138);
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
    r[138] = x138;
    r[140] = x140;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 213] = r.first_chunk_mut().unwrap();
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
    let x142 = more(r[119], r[141], r[138]);
    let x144 = mul(x142, r[143]);
    let x169 = less(x88, x57, r[12]);
    let x170 = less(x169, x84, r[14]);
    let x171 = more(x170, r[5], r[138]);
    let x172 = more(x171, r[7], r[140]);
    let x174 = mul(x172, r[173]);
    let x176 = more(r[25], r[175], x174);
    let x178 = mul(x176, r[177]);
    let x180 = mul(r[179], x178);
    let x182 = mul(x180, r[181]);
    let x184 = mul(r[12], r[183]);
    let x26 = sub(x184, r[16]);
    let x186 = mul(r[14], r[185]);
    let x27 = sub(x186, r[17]);
    let x195 = add(r[148], x144);
    let x197 = mul(x195, r[196]);
    let x31 = sub(x197, r[21]);
    let x207 = mul(x174, r[206]);
    let x208 = add(x207, r[24]);
    let x34 = sub(r[209], x208);
    let x210 = add(x174, x178);
    let x212 = mul(x210, r[211]);
    let x35 = sub(x212, r[25]);
    r[26] = x26;
    r[27] = x27;
    r[31] = x31;
    r[34] = x34;
    r[35] = x35;
    r[182] = x182;
}

fn moved(_: &mut [[f64; 1]]) {}
