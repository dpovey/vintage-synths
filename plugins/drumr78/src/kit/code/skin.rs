//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xd9c2fcaaf0c1202,
    order: &[(4, 4), (0, 0), (1, 1), (7, 7), (11, 11), (5, 8), (8, 5), (2, 2), (10, 10), (3, 3), (9, 6), (6, 9)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 216, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 22, divisors: 28, end: 33 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 216] = r.first_chunk_mut().unwrap();
    let x33 = sub(r[18], r[17]);
    let x34 = sub(r[19], r[18]);
    let x35 = sub(r[20], r[19]);
    let x36 = add(r[17], r[21]);
    let x77 = mul(r[76], r[72]);
    let x80 = mul(r[79], r[73]);
    let x83 = less(x33, r[82], x34);
    let x85 = less(x35, r[84], x34);
    let x89 = mul(r[88], r[21]);
    let x92 = less(x85, r[91], x83);
    let x96 = mul(r[95], x83);
    let x101 = mul(r[100], x92);
    let x108 = mul(r[107], x92);
    let x115 = mul(r[114], x92);
    r[34] = x34;
    r[36] = x36;
    r[77] = x77;
    r[80] = x80;
    r[83] = x83;
    r[89] = x89;
    r[92] = x92;
    r[96] = x96;
    r[101] = x101;
    r[108] = x108;
    r[115] = x115;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 216] = r.first_chunk_mut().unwrap();
    let x28 = add(r[39], r[4]);
    let x44 = sub(r[43], r[5]);
    let x49 = mul(r[5], r[48]);
    let x46 = add(r[45], r[5]);
    let x29 = add(x49, x46);
    let x54 = mul(r[9], r[53]);
    let x52 = sub(r[6], r[5]);
    let x57 = sub(x52, x49);
    let x59 = sub(r[58], r[6]);
    let x56 = sub(r[9], r[10]);
    let x63 = add(x54, x56);
    let x40 = sub(r[8], r[16]);
    let x81 = sub(x40, r[80]);
    let x117 = inverse(x28);
    let x118 = mul(r[4], x117);
    let x38 = add(r[37], r[4]);
    let x75 = add(r[74], r[98]);
    let x99 = add(x38, x75);
    let x30 = less(x99, x118, r[4]);
    let x102 = add(r[8], r[101]);
    let x119 = less(x102, x118, x81);
    let x120 = inverse(x29);
    let x121 = mul(x44, x120);
    let x125 = mul(x49, x120);
    let x129 = inverse(x30);
    let x131 = mul(r[130], x129);
    let x62 = add(r[61], r[6]);
    let x69 = add(r[6], r[86]);
    let x87 = add(r[103], x62);
    let x104 = add(x69, x87);
    let x122 = less(x104, x121, x59);
    let x133 = less(x122, x131, r[132]);
    let x138 = mul(r[137], x129);
    let x67 = sub(r[66], r[6]);
    let x94 = add(r[93], r[110]);
    let x111 = add(x67, x94);
    let x126 = more(x111, x125, x59);
    let x31 = less(x126, x138, r[139]);
    let x51 = add(r[50], r[6]);
    let x65 = add(r[112], x49);
    let x113 = add(x51, x65);
    let x127 = more(x113, x125, x57);
    let x141 = less(x127, x138, r[140]);
    let x55 = add(r[20], r[10]);
    let x70 = add(r[96], r[115]);
    let x97 = add(x54, x55);
    let x116 = add(x70, x97);
    let x128 = less(x116, x125, x63);
    let x142 = less(x128, x138, x119);
    let x143 = inverse(x31);
    let x144 = mul(x133, x143);
    let x42 = add(r[41], r[5]);
    let x60 = add(r[6], r[6]);
    let x68 = add(r[105], x42);
    let x106 = sub(x68, x60);
    let x123 = less(x106, x121, x57);
    let x135 = less(x123, x131, r[134]);
    let x32 = less(x135, x144, x141);
    let x47 = sub(r[36], r[9]);
    let x64 = add(r[10], r[10]);
    let x71 = sub(r[89], r[77]);
    let x78 = sub(x47, r[108]);
    let x90 = add(x64, x71);
    let x109 = add(x78, x90);
    let x124 = less(x109, x121, x63);
    let x136 = more(x124, x131, x119);
    let x145 = more(x136, x144, x142);
    let x146 = inverse(x32);
    let x147 = mul(x145, x146);
    let x148 = more(x142, x141, x147);
    let x149 = mul(x148, x143);
    let x151 = more(x119, r[152], x147);
    let x153 = less(x151, r[150], x149);
    let x154 = mul(x153, x129);
    let x155 = less(x63, x57, x147);
    let x156 = more(x155, x59, x149);
    let x157 = mul(x156, x120);
    let x158 = less(x81, r[4], x154);
    let x159 = mul(x158, x117);
    let x192 = sub(r[193], x154);
    let x12 = sub(x192, x159);
    let x13 = sub(x147, x157);
    let x14 = add(x147, x149);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[32] = x32;
    r[147] = x147;
    r[149] = x149;
    r[154] = x154;
    r[159] = x159;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 216] = r.first_chunk_mut().unwrap();
    let x161 = more(r[92], r[160], r[154]);
    let x163 = more(x161, r[162], r[149]);
    let x165 = less(x163, r[164], r[147]);
    let x167 = mul(x165, r[166]);
    let x169 = more(r[83], r[168], r[154]);
    let x171 = less(x169, r[170], x167);
    let x173 = more(x171, r[172], r[149]);
    let x175 = mul(x173, r[174]);
    let x177 = less(r[21], r[176], r[149]);
    let x179 = mul(x177, r[178]);
    let x181 = less(r[34], r[180], x167);
    let x183 = less(x181, r[182], x175);
    let x185 = mul(x183, r[184]);
    let x194 = sub(r[73], r[159]);
    let x196 = mul(x194, r[195]);
    let x22 = sub(x196, r[16]);
    let x197 = add(r[149], x167);
    let x199 = mul(x197, r[198]);
    let x200 = add(x199, r[17]);
    let x23 = sub(r[201], x200);
    let x202 = sub(x167, x185);
    let x204 = mul(x202, r[203]);
    let x24 = sub(x204, r[18]);
    let x205 = sub(x185, x175);
    let x207 = mul(x205, r[206]);
    let x25 = sub(x207, r[19]);
    let x208 = sub(x175, r[147]);
    let x210 = mul(x208, r[209]);
    let x26 = sub(x210, r[20]);
    let x211 = sub(x179, r[149]);
    let x213 = mul(x211, r[212]);
    let x27 = sub(x213, r[21]);
    let x215 = sub(r[214], x179);
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[215] = x215;
}

fn moved(_: &mut [[f64; 1]]) {}
