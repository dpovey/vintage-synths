//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x29a7d196abf5beaf,
    order: &[(14, 17), (17, 14), (11, 11), (2, 2), (4, 4), (5, 5), (6, 6), (1, 1), (16, 16), (13, 13), (8, 8), (3, 3), (7, 7), (15, 9), (9, 15), (10, 10), (0, 0), (12, 12)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 201, bunches: 1, kinds: [0, 0, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 24, divisors: 32, end: 33 }, outputs: 2 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x63 = more(r[23], r[62], r[23]);
    let x65 = less(r[21], r[64], r[58]);
    let x67 = more(r[19], r[66], r[60]);
    let x76 = less(r[18], r[69], r[17]);
    let x84 = more(r[18], r[79], x76);
    let x85 = less(x84, r[80], r[57]);
    let x87 = less(x65, r[86], r[22]);
    let x91 = more(r[19], r[90], x67);
    let x95 = less(x85, r[93], x91);
    let x96 = less(x95, r[81], r[59]);
    let x98 = mul(r[97], r[59]);
    let x103 = less(r[20], r[101], x96);
    let x111 = more(x103, r[105], r[20]);
    let x117 = less(x87, r[114], x111);
    let x123 = mul(r[120], x117);
    let x152 = less(x76, r[71], r[57]);
    let x153 = less(x152, r[74], r[59]);
    let x158 = more(r[17], r[157], r[57]);
    let x160 = more(x158, r[159], r[59]);
    r[63] = x63;
    r[67] = x67;
    r[91] = x91;
    r[96] = x96;
    r[98] = x98;
    r[111] = x111;
    r[117] = x117;
    r[123] = x123;
    r[153] = x153;
    r[160] = x160;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x53 = add(r[52], r[4]);
    let x55 = sub(r[5], r[122]);
    let x32 = add(x53, x55);
    let x54 = sub(r[16], r[8]);
    let x56 = sub(r[9], r[98]);
    let x99 = less(r[123], r[5], r[61]);
    let x124 = add(x54, x56);
    let x125 = sub(x124, x99);
    let x126 = inverse(x32);
    let x12 = mul(x125, x126);
    let x13 = sub(r[61], x12);
    r[12] = x12;
    r[13] = x13;
    r[32] = x32;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x128 = less(r[117], r[127], r[12]);
    let x129 = mul(x128, r[118]);
    let x130 = more(r[111], r[107], x129);
    let x131 = mul(x130, r[112]);
    let x133 = more(r[20], r[132], x129);
    let x135 = more(x133, r[134], x131);
    let x137 = mul(x135, r[136]);
    let x138 = more(r[96], r[46], x137);
    let x139 = mul(x138, r[100]);
    let x140 = less(r[91], r[39], x139);
    let x141 = mul(x140, r[92]);
    let x143 = more(r[67], r[142], x141);
    let x145 = mul(x143, r[144]);
    let x147 = less(r[22], r[146], x129);
    let x149 = less(x147, r[148], r[12]);
    let x151 = mul(x149, r[150]);
    let x155 = more(r[153], r[154], x139);
    let x156 = mul(x155, r[77]);
    let x161 = less(r[160], r[34], x156);
    let x162 = mul(x161, r[68]);
    let x164 = less(r[63], r[163], r[12]);
    let x166 = mul(x164, r[165]);
    let x168 = more(r[23], r[167], x166);
    let x170 = mul(x168, r[169]);
    let x172 = mul(r[12], r[171]);
    let x24 = sub(x172, r[16]);
    let x173 = add(r[57], x162);
    let x175 = mul(x173, r[174]);
    let x25 = sub(x175, r[17]);
    let x176 = add(x156, x139);
    let x178 = mul(x176, r[177]);
    let x26 = sub(x178, r[18]);
    let x179 = add(x141, x145);
    let x181 = mul(x179, r[180]);
    let x27 = sub(x181, r[19]);
    let x182 = add(x137, x131);
    let x184 = mul(x182, r[183]);
    let x185 = add(x184, r[20]);
    let x28 = sub(r[186], x185);
    let x187 = sub(x129, r[12]);
    let x189 = mul(x187, r[188]);
    let x29 = sub(x189, r[21]);
    let x190 = sub(x151, r[12]);
    let x192 = mul(x190, r[191]);
    let x30 = sub(x192, r[22]);
    let x193 = add(x170, x166);
    let x195 = mul(x193, r[194]);
    let x196 = add(x195, r[23]);
    let x31 = sub(r[197], x196);
    let x198 = add(x145, r[60]);
    let x200 = sub(r[199], x198);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[166] = x166;
    r[200] = x200;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x36 = add(r[35], r[34]);
    let x38 = add(r[37], r[34]);
    let x41 = add(r[40], r[39]);
    let x43 = add(r[42], r[39]);
    let x45 = add(x43, r[44]);
    let x47 = add(x41, r[46]);
    let x49 = add(r[48], r[46]);
    let x51 = add(x49, r[50]);
    let x68 = inverse(x36);
    let x69 = mul(r[34], x68);
    let x71 = mul(x69, r[70]);
    let x74 = more(r[72], x69, r[73]);
    let x75 = less(x38, x69, r[34]);
    let x77 = inverse(x75);
    let x79 = mul(r[78], x77);
    let x80 = mul(x79, x71);
    let x81 = mul(x79, x74);
    let x83 = less(x47, x79, r[82]);
    let x89 = add(x45, r[88]);
    let x92 = inverse(x89);
    let x93 = mul(r[39], x92);
    let x94 = less(x83, x93, r[39]);
    let x100 = inverse(x94);
    let x101 = mul(r[46], x100);
    let x102 = less(x51, x101, r[46]);
    let x105 = mul(x102, r[104]);
    let x107 = mul(x105, r[106]);
    let x110 = less(r[108], x105, r[109]);
    let x112 = inverse(x110);
    let x114 = mul(r[113], x112);
    let x116 = more(r[115], x114, x107);
    let x118 = inverse(x116);
    let x120 = mul(r[119], x118);
    let x122 = mul(x120, r[121]);
    r[68] = x68;
    r[69] = x69;
    r[71] = x71;
    r[74] = x74;
    r[77] = x77;
    r[79] = x79;
    r[80] = x80;
    r[81] = x81;
    r[92] = x92;
    r[93] = x93;
    r[100] = x100;
    r[101] = x101;
    r[105] = x105;
    r[107] = x107;
    r[112] = x112;
    r[114] = x114;
    r[118] = x118;
    r[120] = x120;
    r[122] = x122;
}
