//! Made from `kit.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xabf66b5d8f60a61a,
    order: &[(10, 10), (15, 14), (17, 16), (0, 0), (1, 1), (11, 11), (9, 9), (14, 17), (16, 15), (2, 2), (5, 5), (4, 4), (3, 3), (6, 6), (7, 7), (8, 8), (12, 12), (13, 13)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 0, bunches: 0, kinds: [0; 3], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 0, divisors: 0, end: 0 }, outputs: 0 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 213] = r.first_chunk_mut().unwrap();
    let x79 = less(r[16], r[78], r[76]);
    let x81 = mul(r[80], r[77]);
    let x84 = more(r[18], r[83], r[19]);
    let x87 = mul(r[86], x84);
    let x90 = more(r[22], r[89], r[21]);
    let x94 = mul(r[93], x90);
    let x99 = mul(r[98], x79);
    let x102 = less(r[17], r[101], x79);
    let x106 = mul(r[105], x102);
    let x111 = mul(r[110], x102);
    r[79] = x79;
    r[81] = x81;
    r[84] = x84;
    r[87] = x87;
    r[90] = x90;
    r[94] = x94;
    r[99] = x99;
    r[102] = x102;
    r[106] = x106;
    r[111] = x111;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 213] = r.first_chunk_mut().unwrap();
    let x38 = add(r[37], r[4]);
    let x40 = add(r[39], r[4]);
    let x41 = sub(r[18], r[8]);
    let x42 = sub(r[8], r[16]);
    let x44 = add(r[43], r[5]);
    let x46 = add(r[45], r[5]);
    let x47 = sub(r[20], r[9]);
    let x48 = sub(r[9], r[17]);
    let x50 = add(r[49], r[6]);
    let x51 = sub(r[21], r[10]);
    let x53 = mul(r[6], r[52]);
    let x54 = add(x50, x53);
    let x55 = add(r[6], x53);
    let x57 = add(r[56], x53);
    let x59 = mul(r[10], r[58]);
    let x60 = sub(x51, x59);
    let x62 = add(r[61], r[7]);
    let x63 = sub(r[6], r[7]);
    let x64 = sub(r[7], x55);
    let x65 = sub(r[10], r[11]);
    let x66 = add(x60, r[11]);
    let x68 = mul(r[7], r[67]);
    let x69 = add(x62, x68);
    let x70 = sub(x63, x68);
    let x71 = add(x57, x68);
    let x73 = mul(r[11], r[72]);
    let x74 = sub(x65, x73);
    let x75 = add(x59, x73);
    let x82 = sub(x74, r[81]);
    let x30 = add(x38, r[85]);
    let x88 = add(x41, r[87]);
    let x92 = add(x54, r[91]);
    let x95 = sub(x66, r[94]);
    let x97 = add(x40, r[96]);
    let x100 = sub(x42, r[99]);
    let x104 = add(x97, r[103]);
    let x107 = sub(x100, r[106]);
    let x109 = add(x46, r[108]);
    let x112 = sub(x48, r[111]);
    let x113 = inverse(x30);
    let x114 = mul(r[4], x113);
    let x31 = less(x104, x114, r[4]);
    let x115 = more(x107, x114, x88);
    let x116 = inverse(x31);
    let x118 = mul(r[117], x116);
    let x32 = less(x109, x118, r[119]);
    let x120 = less(x112, x118, x115);
    let x121 = inverse(x32);
    let x122 = mul(r[5], x121);
    let x33 = less(x44, x122, r[5]);
    let x123 = more(x47, x122, x120);
    let x124 = inverse(x33);
    let x126 = mul(r[125], x124);
    let x34 = less(x71, x126, r[127]);
    let x128 = less(x75, x126, x123);
    let x129 = inverse(x34);
    let x130 = mul(x70, x129);
    let x35 = more(x69, x130, x68);
    let x131 = less(r[6], x130, x53);
    let x132 = less(x82, x130, x128);
    let x133 = mul(x64, x129);
    let x134 = less(r[7], x133, x68);
    let x135 = more(x92, x133, x53);
    let x136 = less(x95, x133, x128);
    let x137 = inverse(x35);
    let x138 = mul(x134, x137);
    let x36 = less(x135, x138, x131);
    let x139 = more(x136, x138, x132);
    let x140 = inverse(x36);
    let x141 = mul(x139, x140);
    let x142 = more(x132, x131, x141);
    let x143 = mul(x142, x137);
    let x144 = more(x128, x68, x143);
    let x145 = more(x144, x53, x141);
    let x146 = mul(x145, x129);
    let x148 = less(x123, r[147], x146);
    let x149 = mul(x148, x124);
    let x150 = more(x120, r[5], x149);
    let x151 = mul(x150, x121);
    let x153 = less(x115, r[152], x151);
    let x154 = mul(x153, x116);
    let x155 = more(x88, r[4], x154);
    let x156 = mul(x155, x113);
    let x12 = sub(x156, x154);
    let x13 = sub(x149, x151);
    let x14 = sub(x141, x146);
    let x15 = sub(x143, x146);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[30] = x30;
    r[31] = x31;
    r[32] = x32;
    r[33] = x33;
    r[34] = x34;
    r[35] = x35;
    r[36] = x36;
    r[141] = x141;
    r[149] = x149;
    r[151] = x151;
    r[154] = x154;
    r[156] = x156;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 213] = r.first_chunk_mut().unwrap();
    let x158 = less(r[102], r[157], r[154]);
    let x160 = less(x158, r[159], r[151]);
    let x162 = mul(x160, r[161]);
    let x164 = less(r[79], r[163], r[154]);
    let x166 = less(x164, r[165], x162);
    let x168 = mul(x166, r[167]);
    let x170 = less(r[90], r[169], r[141]);
    let x172 = mul(x170, r[171]);
    let x174 = more(r[21], r[173], r[141]);
    let x176 = more(x174, r[175], x172);
    let x178 = mul(x176, r[177]);
    let x180 = more(r[84], r[179], r[156]);
    let x182 = mul(x180, r[181]);
    let x184 = more(r[19], r[183], x182);
    let x186 = mul(x184, r[185]);
    let x188 = mul(r[187], x182);
    let x190 = less(x188, r[189], x186);
    let x192 = mul(x190, r[191]);
    let x193 = sub(x168, r[154]);
    let x195 = mul(x193, r[194]);
    let x23 = sub(x195, r[16]);
    let x196 = sub(x162, r[151]);
    let x198 = mul(x196, r[197]);
    let x24 = sub(x198, r[17]);
    let x199 = add(r[156], x182);
    let x201 = mul(x199, r[200]);
    let x25 = sub(x201, r[18]);
    let x203 = mul(x186, r[202]);
    let x26 = sub(x203, r[19]);
    let x205 = mul(r[149], r[204]);
    let x27 = sub(x205, r[20]);
    let x206 = sub(r[141], x172);
    let x208 = mul(x206, r[207]);
    let x28 = sub(x208, r[21]);
    let x210 = mul(x178, r[209]);
    let x29 = sub(x210, r[22]);
    let x212 = sub(r[211], x178);
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[192] = x192;
    r[212] = x212;
}

fn moved(_: &mut [[f64; 1]]) {}
