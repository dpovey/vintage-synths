//! Made from `face_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0xb3fdb34bc1ca37d6,
    order: &[(2, 2), (5, 5), (1, 1), (9, 9), (0, 0), (3, 3), (4, 4), (8, 8), (6, 7), (7, 6)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 179, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 2, rest: 4, solved: 6, now: 8, next: 16, divisors: 24, end: 27 }, outputs: 1 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 179] = r.first_chunk_mut().unwrap();
    let x27 = sub(r[12], r[11]);
    let x28 = add(r[11], r[13]);
    let x29 = add(r[10], r[14]);
    let x30 = sub(x27, r[14]);
    let x31 = sub(r[15], r[12]);
    let x86 = sub(r[84], r[9]);
    let x92 = less(x86, r[91], r[8]);
    let x93 = less(x92, r[88], r[83]);
    let x97 = mul(r[96], r[13]);
    let x100 = mul(r[99], r[85]);
    let x103 = mul(r[102], r[85]);
    let x108 = more(x29, r[106], x93);
    let x115 = mul(r[111], x108);
    let x145 = less(r[8], r[144], r[83]);
    r[28] = x28;
    r[30] = x30;
    r[31] = x31;
    r[93] = x93;
    r[97] = x97;
    r[100] = x100;
    r[103] = x103;
    r[108] = x108;
    r[115] = x115;
    r[145] = x145;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 179] = r.first_chunk_mut().unwrap();
    let x56 = mul(r[2], r[55]);
    let x60 = sub(r[59], x56);
    let x52 = add(r[51], r[2]);
    let x24 = add(x56, x52);
    let x63 = mul(r[4], r[62]);
    let x50 = sub(r[49], r[2]);
    let x61 = sub(r[3], x56);
    let x66 = add(x50, x61);
    let x54 = add(r[31], r[4]);
    let x65 = sub(x63, r[5]);
    let x70 = add(x54, x65);
    let x73 = mul(r[3], r[72]);
    let x80 = mul(r[5], r[79]);
    let x117 = inverse(x24);
    let x118 = mul(x60, x117);
    let x58 = sub(r[57], r[113]);
    let x74 = add(x56, x73);
    let x114 = add(x58, x74);
    let x119 = less(x114, x118, x66);
    let x76 = sub(r[75], x73);
    let x25 = more(x76, x118, r[3]);
    let x64 = sub(r[30], r[100]);
    let x81 = add(r[115], x63);
    let x101 = sub(x64, x80);
    let x116 = sub(x101, x81);
    let x120 = less(x116, x118, x70);
    let x121 = mul(r[2], x117);
    let x69 = add(r[68], r[3]);
    let x78 = add(r[94], x73);
    let x95 = add(x69, x78);
    let x123 = less(x95, x121, r[3]);
    let x125 = inverse(x25);
    let x126 = mul(x123, x125);
    let x48 = add(r[47], r[2]);
    let x67 = add(r[3], x73);
    let x77 = sub(x48, x67);
    let x122 = more(x77, x121, x66);
    let x26 = less(x122, x126, x119);
    let x53 = sub(r[28], r[4]);
    let x71 = add(r[5], r[97]);
    let x82 = sub(x80, r[103]);
    let x98 = add(x53, x71);
    let x104 = add(x82, x98);
    let x124 = more(x104, x121, x70);
    let x127 = less(x124, x126, x120);
    let x128 = inverse(x26);
    let x129 = mul(x127, x128);
    let x130 = less(x120, x119, x129);
    let x131 = mul(x130, x125);
    let x132 = less(x70, x66, x129);
    let x133 = more(x132, r[3], x131);
    let x134 = mul(x133, x117);
    let x6 = sub(x129, x134);
    let x7 = sub(x129, x131);
    r[6] = x6;
    r[7] = x7;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[129] = x129;
    r[131] = x131;
    r[134] = x134;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 179] = r.first_chunk_mut().unwrap();
    let x136 = less(r[108], r[135], r[129]);
    let x137 = mul(x136, r[109]);
    let x138 = more(r[93], r[41], x137);
    let x139 = mul(x138, r[105]);
    let x141 = more(r[13], r[140], r[131]);
    let x143 = mul(x141, r[142]);
    let x147 = less(r[145], r[146], x139);
    let x149 = mul(x147, r[148]);
    let x157 = mul(x149, r[156]);
    let x16 = sub(x157, r[8]);
    let x158 = sub(r[83], x139);
    let x160 = mul(x158, r[159]);
    let x17 = sub(x160, r[9]);
    let x162 = mul(x137, r[161]);
    let x18 = sub(x162, r[10]);
    let x163 = sub(r[131], r[129]);
    let x165 = mul(x163, r[164]);
    let x19 = sub(x165, r[11]);
    let x166 = sub(r[129], r[134]);
    let x168 = mul(x166, r[167]);
    let x20 = sub(x168, r[12]);
    let x169 = add(r[131], x143);
    let x171 = mul(x169, r[170]);
    let x21 = sub(x171, r[13]);
    let x172 = sub(x137, r[129]);
    let x174 = mul(x172, r[173]);
    let x22 = sub(x174, r[14]);
    let x176 = mul(r[134], r[175]);
    let x23 = sub(x176, r[15]);
    let x178 = sub(r[177], x143);
    r[16] = x16;
    r[17] = x17;
    r[18] = x18;
    r[19] = x19;
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[178] = x178;
}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 179] = r.first_chunk_mut().unwrap();
    let x38 = sub(r[37], r[32]);
    let x40 = add(r[39], r[32]);
    let x42 = add(x40, r[41]);
    let x44 = add(r[43], r[41]);
    let x46 = add(x44, r[45]);
    let x88 = add(x38, r[87]);
    let x90 = add(x42, r[89]);
    let x105 = inverse(x90);
    let x106 = mul(r[41], x105);
    let x107 = less(x46, x106, r[41]);
    let x109 = inverse(x107);
    let x111 = mul(r[110], x109);
    let x113 = mul(x111, r[112]);
    r[88] = x88;
    r[105] = x105;
    r[106] = x106;
    r[109] = x109;
    r[111] = x111;
    r[113] = x113;
}
