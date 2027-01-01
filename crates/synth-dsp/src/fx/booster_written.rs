//! Made from `face_circuit.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<2> = Written {
    mark: 0x8a56e9faee900bca,
    order: &[(1, 1), (2, 4), (0, 0), (9, 9), (4, 2), (3, 3), (5, 5), (8, 8), (7, 7), (6, 6)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 182, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 2, rest: 4, solved: 6, now: 8, next: 16, divisors: 24, end: 27 }, outputs: 1 };

fn sample(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 182] = r.first_chunk_mut().unwrap();
    let x27 = add(r[10], r[11]);
    let x28 = add(r[11], r[12]);
    let x29 = sub(r[13], x28);
    let x30 = sub(r[14], r[13]);
    let x31 = add(r[12], r[15]);
    let x86 = sub(r[84], r[9]);
    let x96 = less(r[8], r[95], x86);
    let x97 = less(x96, r[89], r[83]);
    let x101 = mul(r[100], r[15]);
    let x106 = more(x27, r[104], x97);
    let x113 = mul(r[109], x106);
    let x116 = mul(r[115], r[85]);
    let x119 = mul(r[118], r[85]);
    let x148 = less(x86, r[38], r[83]);
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[97] = x97;
    r[101] = x101;
    r[106] = x106;
    r[113] = x113;
    r[116] = x116;
    r[119] = x119;
    r[148] = x148;
}

fn round(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 182] = r.first_chunk_mut().unwrap();
    let x56 = mul(r[2], r[55]);
    let x60 = sub(r[59], x56);
    let x52 = add(r[51], r[2]);
    let x24 = add(x56, x52);
    let x63 = mul(r[4], r[62]);
    let x50 = sub(r[49], r[2]);
    let x61 = sub(r[3], x56);
    let x66 = add(x50, x61);
    let x54 = add(r[30], r[4]);
    let x65 = sub(x63, r[5]);
    let x70 = add(x54, x65);
    let x73 = mul(r[3], r[72]);
    let x80 = mul(r[5], r[79]);
    let x121 = inverse(x24);
    let x122 = mul(x60, x121);
    let x76 = sub(r[75], x73);
    let x124 = more(x76, x122, r[3]);
    let x126 = mul(r[2], x121);
    let x48 = add(r[47], r[2]);
    let x67 = add(r[3], x73);
    let x77 = sub(x48, x67);
    let x127 = more(x77, x126, x66);
    let x69 = add(r[68], r[3]);
    let x78 = add(r[98], x73);
    let x99 = add(x69, x78);
    let x25 = less(x99, x126, r[3]);
    let x53 = sub(r[31], r[4]);
    let x71 = add(r[5], r[101]);
    let x82 = sub(x80, r[119]);
    let x102 = add(x53, x71);
    let x120 = add(x82, x102);
    let x128 = more(x120, x126, x70);
    let x129 = inverse(x25);
    let x130 = mul(x124, x129);
    let x58 = sub(r[57], r[111]);
    let x74 = add(x56, x73);
    let x112 = add(x58, x74);
    let x123 = less(x112, x122, x66);
    let x26 = less(x123, x130, x127);
    let x64 = sub(r[29], r[113]);
    let x81 = add(r[116], x63);
    let x114 = sub(x64, x80);
    let x117 = sub(x114, x81);
    let x125 = less(x117, x122, x70);
    let x131 = less(x125, x130, x128);
    let x132 = inverse(x26);
    let x133 = mul(x131, x132);
    let x134 = less(x128, x127, x133);
    let x135 = mul(x134, x129);
    let x136 = less(x70, x66, x133);
    let x137 = more(x136, r[3], x135);
    let x138 = mul(x137, x121);
    let x6 = sub(x133, x138);
    let x7 = sub(x133, x135);
    r[6] = x6;
    r[7] = x7;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[133] = x133;
    r[135] = x135;
    r[138] = x138;
}

fn end(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 182] = r.first_chunk_mut().unwrap();
    let x140 = less(r[106], r[139], r[133]);
    let x141 = mul(x140, r[107]);
    let x142 = less(r[97], r[94], x141);
    let x143 = mul(x142, r[103]);
    let x145 = more(r[15], r[144], r[135]);
    let x147 = mul(x145, r[146]);
    let x149 = less(r[148], r[42], x143);
    let x150 = more(x149, r[41], x141);
    let x152 = mul(x150, r[151]);
    let x160 = mul(x152, r[159]);
    let x16 = sub(x160, r[8]);
    let x161 = sub(r[83], x143);
    let x163 = mul(x161, r[162]);
    let x17 = sub(x163, r[9]);
    let x165 = mul(x141, r[164]);
    let x18 = sub(x165, r[10]);
    let x166 = sub(x141, r[133]);
    let x168 = mul(x166, r[167]);
    let x19 = sub(x168, r[11]);
    let x169 = sub(r[135], r[133]);
    let x171 = mul(x169, r[170]);
    let x20 = sub(x171, r[12]);
    let x172 = sub(r[133], r[138]);
    let x174 = mul(x172, r[173]);
    let x21 = sub(x174, r[13]);
    let x176 = mul(r[138], r[175]);
    let x22 = sub(x176, r[14]);
    let x177 = add(r[135], x147);
    let x179 = mul(x177, r[178]);
    let x23 = sub(x179, r[15]);
    let x181 = sub(r[180], x147);
    r[16] = x16;
    r[17] = x17;
    r[18] = x18;
    r[19] = x19;
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[181] = x181;
}

fn moved(r: &mut [[f64; 2]]) {
    let r: &mut [[f64; 2]; 182] = r.first_chunk_mut().unwrap();
    let x38 = sub(r[37], r[32]);
    let x40 = add(r[39], r[32]);
    let x42 = add(x40, r[41]);
    let x44 = add(r[43], r[41]);
    let x46 = add(x44, r[45]);
    let x89 = less(r[87], r[88], x38);
    let x92 = less(r[90], r[91], x42);
    let x94 = mul(r[93], r[41]);
    let x103 = inverse(x92);
    let x104 = mul(r[41], x103);
    let x105 = more(x46, x104, x94);
    let x107 = inverse(x105);
    let x109 = mul(r[108], x107);
    let x111 = mul(x109, r[110]);
    r[38] = x38;
    r[42] = x42;
    r[89] = x89;
    r[94] = x94;
    r[103] = x103;
    r[104] = x104;
    r[107] = x107;
    r[109] = x109;
    r[111] = x111;
}
