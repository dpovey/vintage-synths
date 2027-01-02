//! Made from `../voices.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x8e6011c401c98f08,
    order: &[(1, 1), (3, 3), (0, 0), (2, 2), (6, 6), (7, 7), (10, 10), (9, 9), (4, 4), (5, 5), (8, 8)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 214, bunches: 3, kinds: [3, 3, 3, 3, 3], side: Side { slope: 12, rest: 24, solved: 36, now: 48, next: 49, divisors: 50, end: 57 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 214] = r.first_chunk_mut().unwrap();
    let x146 = mul(r[145], r[142]);
    let x152 = mul(r[151], r[141]);
    r[146] = x146;
    r[152] = x152;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 214] = r.first_chunk_mut().unwrap();
    let x70 = mul(r[15], r[69]);
    let x73 = mul(r[27], r[72]);
    let x80 = mul(r[16], r[79]);
    let x64 = add(r[63], r[13]);
    let x67 = add(r[14], x70);
    let x71 = add(x80, x64);
    let x50 = add(x67, x71);
    let x75 = sub(r[15], r[16]);
    let x81 = sub(x75, x80);
    let x84 = mul(r[28], r[83]);
    let x92 = mul(r[17], r[91]);
    let x96 = sub(r[95], x92);
    let x100 = mul(r[29], r[99]);
    let x108 = mul(r[18], r[107]);
    let x102 = add(r[59], r[18]);
    let x54 = add(x108, x102);
    let x103 = sub(r[17], r[18]);
    let x109 = sub(x103, x108);
    let x112 = mul(r[30], r[111]);
    let x119 = mul(r[19], r[118]);
    let x116 = add(r[115], r[19]);
    let x52 = add(x119, x116);
    let x123 = mul(r[31], r[122]);
    let x121 = sub(r[20], r[19]);
    let x126 = sub(x121, x119);
    let x125 = sub(r[31], r[32]);
    let x130 = add(x123, x125);
    let x133 = mul(r[20], r[132]);
    let x138 = mul(r[32], r[137]);
    let x105 = sub(r[29], r[30]);
    let x113 = less(x112, r[17], r[141]);
    let x149 = sub(x105, x113);
    let x68 = add(r[25], r[26]);
    let x74 = less(r[146], r[14], r[144]);
    let x85 = less(x73, r[13], r[143]);
    let x147 = add(x84, x68);
    let x148 = add(x74, x147);
    let x155 = add(x85, x148);
    let x156 = inverse(x50);
    let x157 = mul(x81, x156);
    let x77 = add(r[76], r[16]);
    let x82 = add(x80, x77);
    let x51 = more(x82, x157, x80);
    let x78 = sub(r[28], r[27]);
    let x86 = add(x84, x78);
    let x158 = more(x86, x157, x155);
    let x159 = inverse(x51);
    let x161 = mul(r[160], x159);
    let x165 = inverse(x52);
    let x166 = mul(x119, x165);
    let x168 = more(x133, x166, r[20]);
    let x170 = mul(r[19], x165);
    let x127 = sub(r[19], r[20]);
    let x135 = sub(x127, x133);
    let x171 = more(x135, x170, x126);
    let x129 = add(r[128], r[20]);
    let x136 = add(x133, x129);
    let x53 = less(x136, x170, r[20]);
    let x117 = sub(r[48], r[31]);
    let x131 = sub(r[32], r[152]);
    let x140 = add(x138, x117);
    let x153 = add(x131, x140);
    let x172 = more(x153, x170, x130);
    let x173 = inverse(x53);
    let x174 = mul(x168, x173);
    let x177 = inverse(x54);
    let x178 = mul(r[57], x177);
    let x62 = add(r[61], r[12]);
    let x120 = add(x119, x133);
    let x134 = add(x62, x120);
    let x167 = more(x134, x166, x126);
    let x175 = less(x167, x178, r[57]);
    let x55 = more(x175, x174, x171);
    let x179 = mul(x178, x109);
    let x124 = more(r[24], r[12], r[143]);
    let x139 = add(x123, x138);
    let x154 = sub(x124, x139);
    let x169 = more(x154, x166, x130);
    let x176 = more(x169, x178, x149);
    let x180 = more(x176, x174, x172);
    let x181 = mul(x108, x177);
    let x182 = mul(x181, r[57]);
    let x185 = inverse(x55);
    let x186 = mul(x182, x185);
    let x98 = add(r[97], x92);
    let x110 = add(x108, x98);
    let x163 = more(x110, x181, x109);
    let x183 = less(x163, x161, r[162]);
    let x56 = more(x183, x186, x179);
    let x114 = add(x100, x112);
    let x150 = less(x114, x96, r[141]);
    let x164 = more(x150, x181, x149);
    let x184 = less(x164, x161, x158);
    let x187 = more(x184, x186, x180);
    let x188 = inverse(x56);
    let x189 = mul(x187, x188);
    let x190 = less(x180, x179, x189);
    let x191 = mul(x190, x185);
    let x192 = less(x149, x109, x189);
    let x193 = more(x192, r[57], x191);
    let x194 = mul(x193, x177);
    let x195 = less(x172, x171, x191);
    let x196 = mul(x195, x173);
    let x197 = less(x130, x126, x191);
    let x198 = more(x197, r[20], x196);
    let x199 = mul(x198, x165);
    let x201 = less(x158, r[200], x189);
    let x202 = mul(x201, x159);
    let x203 = less(x155, x80, x202);
    let x204 = mul(x203, x156);
    let x36 = sub(r[143], x191);
    let x205 = sub(r[206], r[143]);
    let x37 = sub(x205, x204);
    let x207 = sub(r[208], r[144]);
    let x38 = sub(x207, x204);
    let x39 = sub(r[209], x204);
    let x210 = sub(r[211], x202);
    let x40 = sub(x210, x204);
    let x41 = sub(r[141], x189);
    let x42 = sub(x194, x189);
    let x43 = sub(x191, x199);
    let x44 = sub(x191, x196);
    r[36] = x36;
    r[37] = x37;
    r[38] = x38;
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
    r[42] = x42;
    r[43] = x43;
    r[44] = x44;
    r[50] = x50;
    r[51] = x51;
    r[52] = x52;
    r[53] = x53;
    r[54] = x54;
    r[55] = x55;
    r[56] = x56;
    r[196] = x196;
    r[199] = x199;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 214] = r.first_chunk_mut().unwrap();
    let x213 = mul(r[196], r[212]);
    let x49 = sub(x213, r[48]);
    r[49] = x49;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 214] = r.first_chunk_mut().unwrap();
    let x59 = add(r[58], r[57]);
    let x61 = add(r[60], r[57]);
    r[59] = x59;
    r[61] = x61;
}
