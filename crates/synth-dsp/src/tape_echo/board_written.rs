//! Made from `circuits.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x3b7924aac2a80ebe,
    order: &[(7, 7), (5, 5), (13, 13), (6, 6), (2, 2), (10, 10), (3, 3), (1, 1), (14, 14), (4, 4), (15, 15), (0, 0), (9, 9), (11, 11), (8, 8), (12, 12)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 189, bunches: 0, kinds: [0, 0, 0, 0, 0], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 7, divisors: 14, end: 14 }, outputs: 4 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 189] = r.first_chunk_mut().unwrap();
    let x14 = add(r[4], r[6]);
    let x82 = more(r[2], r[81], r[43]);
    let x86 = more(x14, r[85], r[1]);
    let x88 = more(r[3], r[87], r[44]);
    let x90 = less(x86, r[89], r[42]);
    let x96 = more(r[5], r[93], r[5]);
    let x102 = more(x90, r[98], r[0]);
    let x108 = more(x102, r[105], r[6]);
    let x109 = more(x108, r[100], r[41]);
    let x116 = more(x82, r[112], x109);
    let x122 = more(x96, r[119], x116);
    let x126 = more(x88, r[124], x122);
    let x128 = mul(x126, r[127]);
    let x129 = more(x122, r[73], x128);
    let x130 = mul(x129, r[123]);
    let x132 = more(x116, r[131], x130);
    let x133 = mul(x132, r[117]);
    let x135 = more(x109, r[134], x133);
    let x136 = mul(x135, r[110]);
    let x138 = more(r[6], r[137], x136);
    let x139 = mul(x138, r[103]);
    let x141 = more(r[0], r[140], r[41]);
    let x142 = more(x141, r[49], x136);
    let x143 = mul(x142, r[97]);
    let x145 = more(r[5], r[144], x130);
    let x146 = mul(x145, r[91]);
    let x148 = more(r[1], r[147], r[42]);
    let x150 = more(x148, r[149], x136);
    let x152 = mul(x150, r[151]);
    let x153 = mul(r[63], x143);
    let x154 = mul(x153, r[78]);
    let x163 = mul(r[22], x143);
    let x165 = more(x163, r[164], x136);
    let x166 = mul(x165, r[45]);
    let x167 = add(r[41], x143);
    let x169 = mul(x167, r[168]);
    let x7 = sub(x169, r[0]);
    let x170 = add(r[42], x152);
    let x172 = mul(x170, r[171]);
    let x8 = sub(x172, r[1]);
    let x173 = add(r[43], x133);
    let x175 = mul(x173, r[174]);
    let x9 = sub(x175, r[2]);
    let x176 = add(r[44], x128);
    let x178 = mul(x176, r[177]);
    let x10 = sub(x178, r[3]);
    let x180 = mul(x136, r[179]);
    let x11 = sub(x180, r[4]);
    let x181 = add(x130, x146);
    let x183 = mul(x181, r[182]);
    let x12 = sub(x183, r[5]);
    let x184 = add(x136, x139);
    let x186 = mul(x184, r[185]);
    let x13 = sub(x186, r[6]);
    let x188 = sub(r[187], x166);
    r[7] = x7;
    r[8] = x8;
    r[9] = x9;
    r[10] = x10;
    r[11] = x11;
    r[12] = x12;
    r[13] = x13;
    r[130] = x130;
    r[136] = x136;
    r[154] = x154;
    r[188] = x188;
}

fn round(_: &mut [[f64; 1]]) {}

fn end(_: &mut [[f64; 1]]) {}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 189] = r.first_chunk_mut().unwrap();
    let x17 = add(r[16], r[15]);
    let x19 = add(r[18], r[15]);
    let x21 = add(x19, r[20]);
    let x23 = add(x17, r[22]);
    let x25 = add(r[24], r[22]);
    let x27 = add(x25, r[26]);
    let x30 = add(r[29], r[28]);
    let x32 = add(r[31], r[28]);
    let x34 = add(x32, r[33]);
    let x37 = add(r[36], r[35]);
    let x40 = add(r[39], r[38]);
    let x45 = inverse(x27);
    let x46 = mul(r[22], x45);
    let x47 = less(x23, x46, r[22]);
    let x49 = mul(x46, r[48]);
    let x51 = mul(r[50], x45);
    let x52 = mul(x51, r[22]);
    let x55 = less(r[53], x51, r[54]);
    let x56 = inverse(x21);
    let x57 = mul(r[15], x56);
    let x58 = less(x47, x57, r[15]);
    let x60 = mul(x57, r[59]);
    let x62 = mul(r[61], x56);
    let x63 = mul(x62, r[15]);
    let x66 = less(r[64], x62, r[65]);
    let x67 = inverse(x34);
    let x69 = mul(r[68], x67);
    let x72 = less(r[70], x69, r[71]);
    let x73 = mul(x69, r[28]);
    let x74 = mul(r[28], x67);
    let x76 = mul(x74, r[75]);
    let x77 = less(x30, x74, r[28]);
    let x78 = inverse(x66);
    let x79 = mul(x60, x78);
    let x80 = less(x58, x79, x63);
    let x84 = add(x55, r[83]);
    let x91 = inverse(x37);
    let x93 = mul(r[92], x91);
    let x95 = less(x72, x93, r[94]);
    let x97 = inverse(x80);
    let x98 = mul(x52, x97);
    let x100 = mul(x98, r[99]);
    let x101 = less(x84, x98, x49);
    let x103 = inverse(x40);
    let x105 = mul(r[104], x103);
    let x107 = less(x101, x105, r[106]);
    let x110 = inverse(x107);
    let x112 = mul(r[111], x110);
    let x115 = less(r[113], x112, r[114]);
    let x117 = inverse(x115);
    let x119 = mul(r[118], x117);
    let x121 = less(x95, x119, r[120]);
    let x123 = inverse(x121);
    let x124 = mul(x76, x123);
    let x125 = less(x77, x124, x73);
    let x127 = inverse(x125);
    r[45] = x45;
    r[49] = x49;
    r[63] = x63;
    r[73] = x73;
    r[78] = x78;
    r[91] = x91;
    r[93] = x93;
    r[97] = x97;
    r[98] = x98;
    r[100] = x100;
    r[103] = x103;
    r[105] = x105;
    r[110] = x110;
    r[112] = x112;
    r[117] = x117;
    r[119] = x119;
    r[123] = x123;
    r[124] = x124;
    r[127] = x127;
}
