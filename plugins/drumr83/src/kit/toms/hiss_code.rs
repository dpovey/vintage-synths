//! Made from `toms.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x95f90d8e1d63732f,
    order: &[(0, 0), (5, 6), (4, 3), (9, 9), (10, 10), (3, 4), (11, 11), (2, 2), (1, 1), (6, 5), (13, 13), (12, 12), (8, 8), (14, 14), (7, 7)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 190, bunches: 2, kinds: [2, 2, 2, 2, 2], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 39, divisors: 46, end: 51 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 190] = r.first_chunk_mut().unwrap();
    let x51 = add(r[34], r[35]);
    let x52 = sub(r[36], r[35]);
    let x105 = less(x51, r[104], r[101]);
    let x107 = less(x52, r[106], x105);
    let x109 = more(r[36], r[108], x107);
    let x111 = less(r[37], r[110], x109);
    let x114 = mul(r[113], x111);
    let x117 = mul(r[116], r[103]);
    let x154 = mul(x109, r[153]);
    let x156 = more(x107, r[155], x154);
    let x158 = mul(x156, r[157]);
    let x160 = less(x105, r[159], x158);
    let x162 = mul(x160, r[161]);
    let x164 = mul(r[163], x154);
    let x178 = mul(x162, r[177]);
    let x41 = sub(x178, r[34]);
    let x179 = sub(x162, x158);
    let x181 = mul(x179, r[180]);
    let x42 = sub(x181, r[35]);
    let x182 = add(x158, x154);
    let x184 = mul(x182, r[183]);
    let x43 = sub(x184, r[36]);
    r[41] = x41;
    r[42] = x42;
    r[43] = x43;
    r[111] = x111;
    r[114] = x114;
    r[117] = x117;
    r[154] = x154;
    r[164] = x164;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 190] = r.first_chunk_mut().unwrap();
    let x56 = mul(r[8], r[55]);
    let x62 = mul(r[16], r[61]);
    let x72 = mul(r[9], r[71]);
    let x66 = sub(r[8], r[9]);
    let x74 = sub(x66, x72);
    let x77 = mul(r[17], r[76]);
    let x46 = add(r[80], r[10]);
    let x84 = mul(r[11], r[83]);
    let x88 = mul(r[19], r[87]);
    let x94 = mul(r[12], r[93]);
    let x86 = add(r[85], x84);
    let x49 = add(x94, x86);
    let x89 = sub(r[11], r[12]);
    let x95 = sub(x89, x94);
    let x98 = mul(r[20], r[97]);
    let x68 = add(r[67], r[9]);
    let x75 = add(r[112], x72);
    let x47 = add(x68, x75);
    let x70 = sub(r[17], r[16]);
    let x79 = add(r[114], x77);
    let x115 = add(x70, x79);
    let x99 = add(r[117], x88);
    let x118 = add(x98, x99);
    let x81 = add(r[38], r[18]);
    let x119 = more(x81, r[10], r[102]);
    let x120 = inverse(x46);
    let x122 = mul(r[121], x120);
    let x126 = inverse(x47);
    let x127 = mul(x72, x126);
    let x58 = add(r[57], x56);
    let x73 = add(x72, x58);
    let x48 = more(x73, x127, x74);
    let x63 = sub(r[33], x62);
    let x78 = sub(x63, x77);
    let x128 = more(x78, x127, x115);
    let x129 = inverse(x48);
    let x131 = mul(r[130], x129);
    let x135 = inverse(x49);
    let x136 = mul(x95, x135);
    let x91 = add(r[90], r[12]);
    let x96 = add(x94, x91);
    let x124 = less(x96, x122, r[123]);
    let x133 = more(x124, x136, x94);
    let x50 = less(x133, x131, r[132]);
    let x82 = sub(r[32], r[19]);
    let x92 = add(r[20], x98);
    let x100 = add(x82, x92);
    let x125 = less(x100, x122, x119);
    let x134 = more(x125, x136, x118);
    let x137 = less(x134, x131, x128);
    let x138 = inverse(x50);
    let x139 = mul(x137, x138);
    let x140 = less(x118, x94, x139);
    let x141 = mul(x140, x135);
    let x143 = less(x128, r[142], x139);
    let x24 = mul(x143, x129);
    let x144 = less(x115, x74, x24);
    let x145 = mul(x144, x126);
    let x147 = less(x119, r[146], x139);
    let x148 = mul(x147, x120);
    let x25 = sub(x24, x145);
    let x26 = sub(r[102], x148);
    let x27 = sub(r[170], x141);
    let x171 = sub(r[172], x139);
    let x28 = sub(x171, x141);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[46] = x46;
    r[47] = x47;
    r[48] = x48;
    r[49] = x49;
    r[50] = x50;
    r[56] = x56;
    r[62] = x62;
    r[139] = x139;
    r[145] = x145;
    r[148] = x148;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 190] = r.first_chunk_mut().unwrap();
    let x59 = add(r[8], r[56]);
    let x64 = add(r[16], r[62]);
    let x65 = sub(r[9], x59);
    let x69 = sub(x64, r[17]);
    let x150 = more(r[111], r[149], r[145]);
    let x152 = mul(x150, r[151]);
    let x165 = add(x69, r[164]);
    let x166 = less(x165, x65, r[24]);
    let x167 = more(x166, r[9], r[145]);
    let x169 = mul(x167, r[168]);
    let x174 = mul(r[139], r[173]);
    let x39 = sub(x174, r[32]);
    let x176 = mul(r[24], r[175]);
    let x40 = sub(x176, r[33]);
    let x185 = sub(x152, r[154]);
    let x187 = mul(x185, r[186]);
    let x44 = sub(x187, r[37]);
    let x189 = mul(r[148], r[188]);
    let x45 = sub(x189, r[38]);
    r[39] = x39;
    r[40] = x40;
    r[44] = x44;
    r[45] = x45;
    r[169] = x169;
}

fn moved(_: &mut [[f64; 1]]) {}
