//! Made from `widest_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x244df2694c7be4b3,
    order: &[(12, 12), (11, 11), (7, 7), (2, 2), (14, 14), (13, 13), (1, 1), (3, 3), (4, 4), (8, 8), (0, 0), (5, 6), (9, 10), (15, 15), (6, 5), (10, 9)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 201, bunches: 4, kinds: [1, 2, 4, 4, 4], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 37, divisors: 42, end: 45 }, outputs: 1 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 201] = r.first_chunk_mut().unwrap();
    let x85 = more(r[34], r[84], r[70]);
    let x88 = mul(r[87], r[36]);
    let x93 = mul(r[91], r[35]);
    let x95 = more(x85, r[94], r[72]);
    let x98 = mul(r[97], r[72]);
    let x109 = mul(r[105], x93);
    let x179 = mul(x95, r[178]);
    let x194 = add(r[70], x179);
    let x196 = mul(x194, r[195]);
    let x39 = sub(x196, r[34]);
    r[39] = x39;
    r[88] = x88;
    r[93] = x93;
    r[95] = x95;
    r[98] = x98;
    r[109] = x109;
    r[179] = x179;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 201] = r.first_chunk_mut().unwrap();
    let x47 = add(r[46], r[12]);
    let x49 = add(r[13], x47);
    let x53 = add(r[52], r[14]);
    let x55 = add(r[15], x53);
    let x63 = add(r[62], r[8]);
    let x66 = add(r[9], r[86]);
    let x42 = add(x63, x66);
    let x69 = add(r[16], r[17]);
    let x89 = add(r[88], r[98]);
    let x99 = add(x69, x89);
    let x101 = mul(r[10], r[100]);
    let x110 = add(r[16], r[109]);
    let x111 = mul(r[10], r[103]);
    let x113 = mul(x111, r[112]);
    let x65 = add(r[64], r[8]);
    let x108 = sub(r[115], r[107]);
    let x116 = add(x65, x108);
    let x68 = add(r[67], r[9]);
    let x118 = add(r[117], x68);
    let x120 = mul(r[11], r[119]);
    let x122 = mul(x120, r[121]);
    let x124 = mul(x120, r[123]);
    let x128 = mul(x49, r[127]);
    let x131 = mul(x128, r[130]);
    let x132 = mul(x128, r[8]);
    let x135 = mul(x55, r[134]);
    let x139 = mul(x135, r[9]);
    let x141 = inverse(x42);
    let x142 = mul(x132, x141);
    let x129 = more(x113, x128, x116);
    let x43 = less(x129, x142, r[8]);
    let x143 = less(x131, x142, r[9]);
    let x45 = add(r[32], r[18]);
    let x48 = sub(r[21], r[20]);
    let x50 = more(x45, r[13], r[71]);
    let x102 = less(x48, x101, r[95]);
    let x114 = more(x50, x111, r[93]);
    let x125 = less(x102, x128, x110);
    let x133 = add(x114, x125);
    let x144 = more(x133, x142, x99);
    let x145 = mul(x139, x141);
    let x137 = more(x122, x135, r[136]);
    let x146 = less(x137, x145, r[8]);
    let x149 = inverse(x43);
    let x150 = mul(x146, x149);
    let x138 = more(x124, x135, x118);
    let x147 = less(x138, x145, r[9]);
    let x44 = less(x147, x150, x143);
    let x51 = add(r[33], r[19]);
    let x54 = sub(r[23], r[22]);
    let x56 = more(x51, r[11], r[72]);
    let x96 = more(x54, r[15], r[71]);
    let x126 = add(x56, x96);
    let x140 = less(x126, x135, r[17]);
    let x148 = more(x140, x145, x99);
    let x151 = less(x148, x150, x144);
    let x152 = inverse(x44);
    let x153 = mul(x151, x152);
    let x154 = less(x144, x143, x153);
    let x155 = mul(x154, x149);
    let x156 = more(x99, r[9], x153);
    let x157 = more(x156, r[8], x155);
    let x158 = mul(x157, x141);
    let x160 = more(r[17], x118, x153);
    let x161 = more(x160, r[159], x155);
    let x162 = less(x161, r[9], x158);
    let x30 = mul(x162, r[163]);
    let x164 = more(x110, r[165], x153);
    let x166 = more(x164, x116, x155);
    let x167 = less(x166, r[8], x158);
    let x28 = mul(x167, r[168]);
    let x170 = mul(r[169], x155);
    let x172 = more(x170, r[171], x153);
    let x174 = mul(x172, r[173]);
    let x176 = less(r[93], r[175], x155);
    let x177 = mul(x176, r[103]);
    let x26 = sub(x177, r[179]);
    let x29 = sub(r[71], x28);
    let x27 = sub(r[72], x174);
    let x31 = sub(r[71], x30);
    let x24 = sub(x155, x158);
    let x25 = sub(x153, x158);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[42] = x42;
    r[43] = x43;
    r[44] = x44;
    r[158] = x158;
    r[177] = x177;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 201] = r.first_chunk_mut().unwrap();
    let x180 = more(r[35], r[82], r[177]);
    let x181 = mul(x180, r[90]);
    let x183 = more(r[36], r[182], r[158]);
    let x185 = mul(x183, r[184]);
    let x191 = mul(r[28], r[190]);
    let x37 = sub(x191, r[32]);
    let x193 = mul(r[30], r[192]);
    let x38 = sub(x193, r[33]);
    let x198 = mul(x181, r[197]);
    let x40 = sub(x198, r[35]);
    let x200 = mul(x185, r[199]);
    let x41 = sub(x200, r[36]);
    r[37] = x37;
    r[38] = x38;
    r[40] = x40;
    r[41] = x41;
    r[185] = x185;
}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 201] = r.first_chunk_mut().unwrap();
    let x59 = add(r[58], r[57]);
    let x61 = add(r[60], r[57]);
    let x73 = inverse(x59);
    let x75 = mul(r[74], x73);
    let x78 = less(r[76], x75, r[77]);
    let x79 = mul(x75, r[57]);
    let x80 = mul(r[57], x73);
    let x82 = mul(x80, r[81]);
    let x83 = less(x61, x80, r[57]);
    let x90 = inverse(x83);
    let x91 = mul(x79, x90);
    let x92 = less(x78, x91, x82);
    let x103 = inverse(x92);
    let x105 = mul(r[104], x103);
    let x107 = mul(x105, r[106]);
    r[82] = x82;
    r[90] = x90;
    r[91] = x91;
    r[103] = x103;
    r[105] = x105;
    r[107] = x107;
}
