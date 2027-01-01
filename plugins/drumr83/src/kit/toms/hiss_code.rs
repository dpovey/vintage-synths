//! Made from `toms.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x83b5de5371574ec8,
    order: &[(4, 3), (5, 6), (0, 0), (2, 2), (9, 9), (3, 10), (10, 4), (11, 11), (1, 1), (6, 5), (12, 12), (8, 8), (13, 13), (7, 7), (14, 14)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 192] = r.first_chunk_mut().unwrap();
    let x51 = add(r[34], r[35]);
    let x52 = sub(r[36], r[35]);
    let x106 = less(x51, r[105], r[102]);
    let x108 = mul(r[107], r[104]);
    let x111 = less(x52, r[110], x106);
    let x113 = more(x111, r[112], r[36]);
    let x115 = more(r[37], r[114], x113);
    let x118 = mul(r[117], x115);
    let x154 = mul(x113, r[153]);
    let x156 = more(r[36], r[155], x154);
    let x158 = mul(x156, r[157]);
    let x160 = more(x106, r[159], x158);
    let x162 = mul(x160, r[161]);
    let x164 = mul(r[163], x154);
    let x178 = mul(x162, r[177]);
    let x41 = sub(x178, r[34]);
    let x179 = add(x162, x158);
    let x181 = mul(x179, r[180]);
    let x42 = sub(x181, r[35]);
    let x182 = add(x158, x154);
    let x184 = mul(x182, r[183]);
    let x185 = add(x184, r[36]);
    let x43 = sub(r[186], x185);
    r[41] = x41;
    r[42] = x42;
    r[43] = x43;
    r[108] = x108;
    r[115] = x115;
    r[118] = x118;
    r[154] = x154;
    r[164] = x164;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 192] = r.first_chunk_mut().unwrap();
    let x56 = mul(r[8], r[55]);
    let x58 = add(r[57], x56);
    let x62 = mul(r[16], r[61]);
    let x63 = sub(r[33], x62);
    let x66 = sub(r[8], r[9]);
    let x68 = add(r[67], r[9]);
    let x70 = sub(r[17], r[16]);
    let x72 = mul(r[9], r[71]);
    let x73 = add(x58, x72);
    let x74 = sub(x66, x72);
    let x75 = add(x68, x72);
    let x77 = mul(r[17], r[76]);
    let x78 = sub(x63, x77);
    let x79 = add(x70, x77);
    let x48 = add(r[80], r[10]);
    let x81 = add(r[38], r[18]);
    let x82 = sub(r[32], r[19]);
    let x84 = mul(r[11], r[83]);
    let x86 = add(r[85], x84);
    let x88 = mul(r[19], r[87]);
    let x89 = sub(r[11], r[12]);
    let x91 = add(r[90], r[12]);
    let x92 = add(x82, r[20]);
    let x94 = mul(r[12], r[93]);
    let x95 = add(x86, x94);
    let x96 = sub(x89, x94);
    let x97 = add(x91, x94);
    let x99 = mul(r[20], r[98]);
    let x100 = add(x88, x99);
    let x101 = add(x92, x99);
    let x109 = add(x100, r[108]);
    let x46 = add(x75, r[116]);
    let x119 = add(x79, r[118]);
    let x120 = more(x81, r[10], r[103]);
    let x121 = inverse(x46);
    let x122 = mul(x72, x121);
    let x47 = more(x73, x122, x74);
    let x123 = more(x78, x122, x119);
    let x124 = inverse(x47);
    let x126 = mul(r[125], x124);
    let x128 = less(x97, x126, r[127]);
    let x129 = less(x101, x126, x123);
    let x130 = inverse(x48);
    let x132 = mul(r[131], x130);
    let x49 = less(x128, x132, r[133]);
    let x134 = less(x129, x132, x120);
    let x135 = inverse(x49);
    let x136 = mul(x94, x135);
    let x50 = more(x95, x136, x96);
    let x137 = less(x109, x136, x134);
    let x138 = inverse(x50);
    let x139 = mul(x137, x138);
    let x140 = more(x134, x96, x139);
    let x141 = mul(x140, x135);
    let x143 = less(x120, r[142], x141);
    let x144 = mul(x143, x130);
    let x146 = less(x123, r[145], x141);
    let x24 = mul(x146, x124);
    let x147 = less(x119, x74, x24);
    let x148 = mul(x147, x121);
    let x25 = sub(x24, x148);
    let x26 = sub(r[103], x144);
    let x27 = sub(r[170], x139);
    let x171 = add(x139, x141);
    let x28 = sub(r[172], x171);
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
    r[141] = x141;
    r[144] = x144;
    r[148] = x148;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 192] = r.first_chunk_mut().unwrap();
    let x59 = add(r[8], r[56]);
    let x64 = add(r[16], r[62]);
    let x65 = sub(r[9], x59);
    let x69 = sub(x64, r[17]);
    let x150 = more(r[115], r[149], r[148]);
    let x152 = mul(x150, r[151]);
    let x165 = sub(x69, r[164]);
    let x166 = less(x165, x65, r[24]);
    let x167 = more(x166, r[9], r[148]);
    let x169 = mul(x167, r[168]);
    let x174 = mul(r[141], r[173]);
    let x39 = sub(x174, r[32]);
    let x176 = mul(r[24], r[175]);
    let x40 = sub(x176, r[33]);
    let x187 = add(r[154], x152);
    let x189 = mul(x187, r[188]);
    let x44 = sub(x189, r[37]);
    let x191 = mul(r[144], r[190]);
    let x45 = sub(x191, r[38]);
    r[39] = x39;
    r[40] = x40;
    r[44] = x44;
    r[45] = x45;
    r[169] = x169;
}

fn moved(_: &mut [[f64; 1]]) {}
