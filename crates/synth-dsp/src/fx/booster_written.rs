//! Made from `face_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x520142d96fad4a9c,
    order: &[(1, 1), (4, 4), (9, 9), (0, 0), (2, 2), (3, 3), (5, 5), (6, 6), (7, 7), (8, 8)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 179, bunches: 1, kinds: [1, 1, 1], side: Side { slope: 2, rest: 4, solved: 6, now: 8, next: 16, divisors: 24, end: 27 }, outputs: 1 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 179] = r.first_chunk_mut().unwrap();
    let x27 = add(r[10], r[11]);
    let x28 = add(r[11], r[12]);
    let x29 = sub(r[13], x28);
    let x30 = sub(r[14], r[13]);
    let x31 = add(r[12], r[15]);
    let x87 = sub(r[85], r[9]);
    let x93 = less(x87, r[92], r[8]);
    let x97 = mul(r[96], r[15]);
    let x99 = less(x93, r[89], r[84]);
    let x103 = more(x27, r[101], x99);
    let x109 = mul(r[106], x103);
    let x112 = mul(r[111], r[86]);
    let x115 = mul(r[114], r[86]);
    let x145 = less(r[8], r[144], r[84]);
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[97] = x97;
    r[99] = x99;
    r[103] = x103;
    r[109] = x109;
    r[112] = x112;
    r[115] = x115;
    r[145] = x145;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 179] = r.first_chunk_mut().unwrap();
    let x48 = add(r[47], r[2]);
    let x50 = sub(r[49], r[2]);
    let x52 = add(r[51], r[2]);
    let x53 = sub(r[31], r[4]);
    let x54 = add(r[30], r[4]);
    let x56 = mul(r[2], r[55]);
    let x58 = add(r[57], x56);
    let x60 = sub(r[59], x56);
    let x61 = sub(x50, x56);
    let x62 = add(x52, x56);
    let x64 = mul(r[4], r[63]);
    let x65 = sub(r[29], x64);
    let x66 = add(x54, x64);
    let x67 = add(x61, r[3]);
    let x68 = sub(x48, r[3]);
    let x70 = add(r[69], r[3]);
    let x71 = sub(x66, r[5]);
    let x72 = add(x53, r[5]);
    let x74 = mul(r[3], r[73]);
    let x75 = add(x58, x74);
    let x77 = sub(r[76], x74);
    let x78 = sub(x68, x74);
    let x79 = add(x70, x74);
    let x81 = mul(r[5], r[80]);
    let x82 = sub(x65, x81);
    let x83 = add(x72, x81);
    let x95 = add(x79, r[94]);
    let x98 = add(x83, r[97]);
    let x24 = sub(x75, r[108]);
    let x110 = sub(x82, r[109]);
    let x113 = sub(x110, r[112]);
    let x116 = sub(x98, r[115]);
    let x117 = inverse(x24);
    let x118 = mul(x78, x117);
    let x25 = less(x95, x118, x77);
    let x119 = more(r[2], x118, x60);
    let x120 = less(x116, x118, x113);
    let x121 = mul(x67, x117);
    let x122 = more(r[3], x121, x77);
    let x123 = less(x62, x121, x60);
    let x124 = less(x71, x121, x113);
    let x125 = inverse(x25);
    let x126 = mul(x122, x125);
    let x26 = less(x123, x126, x119);
    let x127 = more(x124, x126, x120);
    let x128 = inverse(x26);
    let x129 = mul(x127, x128);
    let x130 = more(x120, x119, x129);
    let x131 = mul(x130, x125);
    let x132 = less(x113, x77, x131);
    let x133 = less(x132, x60, x129);
    let x134 = mul(x133, x117);
    let x6 = sub(x134, x129);
    let x7 = sub(x134, x131);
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
    let x136 = less(r[103], r[135], r[134]);
    let x137 = mul(x136, r[104]);
    let x138 = more(r[99], r[41], x137);
    let x139 = mul(x138, r[100]);
    let x141 = more(r[15], r[140], r[131]);
    let x143 = mul(x141, r[142]);
    let x147 = less(r[145], r[146], x139);
    let x149 = mul(x147, r[148]);
    let x157 = mul(x149, r[156]);
    let x16 = sub(x157, r[8]);
    let x158 = sub(r[84], x139);
    let x160 = mul(x158, r[159]);
    let x17 = sub(x160, r[9]);
    let x162 = mul(x137, r[161]);
    let x18 = sub(x162, r[10]);
    let x163 = sub(x137, r[134]);
    let x165 = mul(x163, r[164]);
    let x19 = sub(x165, r[11]);
    let x166 = sub(r[131], r[134]);
    let x168 = mul(x166, r[167]);
    let x20 = sub(x168, r[12]);
    let x169 = sub(r[134], r[129]);
    let x171 = mul(x169, r[170]);
    let x21 = sub(x171, r[13]);
    let x173 = mul(r[129], r[172]);
    let x22 = sub(x173, r[14]);
    let x174 = add(r[131], x143);
    let x176 = mul(x174, r[175]);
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
    let x89 = add(x38, r[88]);
    let x91 = add(x42, r[90]);
    let x100 = inverse(x91);
    let x101 = mul(r[41], x100);
    let x102 = less(x46, x101, r[41]);
    let x104 = inverse(x102);
    let x106 = mul(r[105], x104);
    let x108 = mul(x106, r[107]);
    r[89] = x89;
    r[100] = x100;
    r[101] = x101;
    r[104] = x104;
    r[106] = x106;
    r[108] = x108;
}
