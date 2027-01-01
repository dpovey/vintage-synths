//! Made from `vibrato.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xf336c647a7e31432,
    order: &[(8, 8), (7, 7), (3, 3), (4, 4), (0, 0), (2, 1), (6, 6), (1, 2), (5, 5)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 201, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 21, divisors: 26, end: 30 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x30 = sub(r[17], r[16]);
    let x31 = sub(r[18], r[17]);
    let x96 = less(r[19], r[94], r[20]);
    let x102 = mul(r[99], x96);
    let x112 = mul(r[106], x30);
    let x121 = less(x31, r[115], x30);
    let x129 = mul(r[123], x121);
    let x137 = mul(r[132], x121);
    let x140 = mul(r[139], r[92]);
    r[30] = x30;
    r[96] = x96;
    r[102] = x102;
    r[112] = x112;
    r[121] = x121;
    r[129] = x129;
    r[137] = x137;
    r[140] = x140;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x36 = mul(r[4], r[35]);
    let x40 = mul(r[8], r[39]);
    let x47 = mul(r[5], r[46]);
    let x54 = mul(r[9], r[53]);
    let x64 = mul(r[6], r[63]);
    let x70 = mul(r[10], r[69]);
    let x67 = sub(r[7], r[6]);
    let x72 = sub(x67, x64);
    let x79 = mul(r[7], r[78]);
    let x84 = mul(r[11], r[83]);
    let x61 = add(r[60], r[6]);
    let x68 = sub(x64, r[101]);
    let x27 = add(x61, x68);
    let x44 = add(r[43], r[5]);
    let x52 = add(r[108], r[124]);
    let x109 = add(x47, x44);
    let x125 = sub(x109, x52);
    let x50 = add(r[49], r[133]);
    let x26 = sub(x50, x47);
    let x38 = sub(r[37], r[135]);
    let x48 = add(x36, x47);
    let x136 = add(x38, x48);
    let x41 = add(r[18], r[137]);
    let x55 = add(x40, x54);
    let x138 = add(x41, x55);
    let x62 = add(r[19], r[10]);
    let x71 = sub(r[102], r[11]);
    let x76 = more(x70, r[7], r[92]);
    let x103 = add(x62, x71);
    let x143 = add(x103, x76);
    let x144 = inverse(x26);
    let x145 = mul(x125, x144);
    let x33 = add(r[32], r[4]);
    let x42 = sub(r[127], r[5]);
    let x51 = sub(x33, x47);
    let x128 = add(x42, x51);
    let x28 = less(x128, x145, x136);
    let x34 = sub(r[16], r[8]);
    let x45 = sub(r[9], r[112]);
    let x56 = sub(r[129], r[140]);
    let x113 = add(x54, x34);
    let x130 = add(x45, x56);
    let x141 = add(x113, x130);
    let x146 = more(x141, x145, x138);
    let x148 = mul(r[147], x144);
    let x149 = mul(x148, x136);
    let x151 = inverse(x27);
    let x152 = mul(x64, x151);
    let x155 = inverse(x28);
    let x156 = mul(x149, x155);
    let x66 = add(r[65], x64);
    let x80 = add(x79, x66);
    let x153 = more(x80, x152, x72);
    let x29 = more(x153, x156, r[157]);
    let x85 = add(x70, x84);
    let x142 = less(x85, x79, r[92]);
    let x150 = less(x142, x148, x138);
    let x154 = less(x150, x152, x143);
    let x158 = less(x154, x156, x146);
    let x159 = inverse(x29);
    let x160 = mul(x158, x159);
    let x162 = more(x146, r[161], x160);
    let x12 = mul(x162, x155);
    let x163 = more(x143, x72, x160);
    let x164 = mul(x163, x151);
    let x165 = more(x138, x136, x12);
    let x166 = mul(x165, x144);
    let x13 = add(x12, x166);
    let x181 = sub(r[182], x160);
    let x14 = sub(x181, x164);
    let x183 = sub(r[184], r[92]);
    let x15 = sub(x183, x160);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[164] = x164;
    r[166] = x166;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x167 = less(r[121], r[117], r[166]);
    let x169 = less(x167, r[168], r[12]);
    let x170 = mul(x169, r[122]);
    let x172 = more(r[30], r[171], r[166]);
    let x174 = less(x172, r[173], x170);
    let x175 = mul(x174, r[104]);
    let x177 = more(r[96], r[176], r[164]);
    let x178 = mul(x177, r[97]);
    let x179 = less(r[20], r[87], x178);
    let x180 = mul(x179, r[93]);
    let x185 = add(r[166], x175);
    let x187 = mul(x185, r[186]);
    let x188 = add(x187, r[16]);
    let x21 = sub(r[189], x188);
    let x190 = sub(x175, x170);
    let x192 = mul(x190, r[191]);
    let x22 = sub(x192, r[17]);
    let x193 = sub(x170, r[12]);
    let x195 = mul(x193, r[194]);
    let x23 = sub(x195, r[18]);
    let x196 = add(r[164], x178);
    let x198 = mul(x196, r[197]);
    let x24 = sub(x198, r[19]);
    let x200 = mul(x180, r[199]);
    let x25 = sub(x200, r[20]);
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[180] = x180;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x59 = add(r[58], r[57]);
    let x89 = add(r[88], r[87]);
    let x91 = add(r[90], r[87]);
    let x93 = inverse(x91);
    let x94 = mul(r[87], x93);
    let x95 = less(x89, x94, r[87]);
    let x97 = inverse(x95);
    let x99 = mul(r[98], x97);
    let x101 = mul(x99, r[100]);
    let x104 = inverse(x59);
    let x106 = mul(r[105], x104);
    let x108 = mul(x106, r[107]);
    let x111 = mul(x106, r[110]);
    let x115 = mul(r[114], x104);
    let x117 = mul(x115, r[116]);
    let x120 = less(r[118], x115, r[119]);
    let x122 = inverse(x120);
    let x123 = mul(x111, x122);
    let x124 = mul(x123, x117);
    let x127 = mul(x123, r[126]);
    let x132 = mul(r[131], x122);
    let x133 = mul(x132, x117);
    let x135 = mul(x132, r[134]);
    r[93] = x93;
    r[94] = x94;
    r[97] = x97;
    r[99] = x99;
    r[101] = x101;
    r[104] = x104;
    r[106] = x106;
    r[108] = x108;
    r[115] = x115;
    r[117] = x117;
    r[122] = x122;
    r[123] = x123;
    r[124] = x124;
    r[127] = x127;
    r[132] = x132;
    r[133] = x133;
    r[135] = x135;
}
