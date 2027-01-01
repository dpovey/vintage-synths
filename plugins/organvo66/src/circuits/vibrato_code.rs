//! Made from `vibrato.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x148595e29a616af,
    order: &[(8, 8), (7, 7), (4, 4), (3, 3), (2, 2), (0, 0), (1, 1), (5, 5), (6, 6)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 196] = r.first_chunk_mut().unwrap();
    let x30 = sub(r[17], r[16]);
    let x31 = sub(r[18], r[17]);
    let x96 = less(r[19], r[94], r[20]);
    let x103 = mul(r[99], x96);
    let x108 = mul(r[107], x31);
    let x113 = less(x30, r[112], x31);
    let x123 = mul(r[116], x113);
    let x132 = mul(r[126], x113);
    let x138 = mul(r[137], r[92]);
    r[31] = x31;
    r[96] = x96;
    r[103] = x103;
    r[108] = x108;
    r[113] = x113;
    r[123] = x123;
    r[132] = x132;
    r[138] = x138;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 196] = r.first_chunk_mut().unwrap();
    let x33 = add(r[32], r[4]);
    let x34 = sub(r[16], r[8]);
    let x36 = mul(r[4], r[35]);
    let x38 = add(r[37], x36);
    let x40 = mul(r[8], r[39]);
    let x41 = add(r[18], x40);
    let x42 = sub(x33, r[5]);
    let x44 = add(r[43], r[5]);
    let x45 = add(x34, r[9]);
    let x47 = mul(r[5], r[46]);
    let x48 = add(x38, x47);
    let x50 = sub(r[49], x47);
    let x51 = sub(x42, x47);
    let x52 = add(x44, x47);
    let x54 = mul(r[9], r[53]);
    let x55 = add(x41, x54);
    let x56 = add(x45, x54);
    let x61 = add(r[60], r[6]);
    let x62 = add(r[19], r[10]);
    let x64 = mul(r[6], r[63]);
    let x66 = add(r[65], x64);
    let x67 = add(r[6], x64);
    let x68 = add(x61, x64);
    let x70 = mul(r[10], r[69]);
    let x71 = add(x62, x70);
    let x72 = sub(r[7], x67);
    let x76 = sub(x71, r[11]);
    let x79 = mul(r[7], r[78]);
    let x80 = add(x66, x79);
    let x84 = mul(r[11], r[83]);
    let x85 = add(x70, x84);
    let x102 = sub(x68, r[101]);
    let x104 = add(x76, r[103]);
    let x106 = add(x48, r[105]);
    let x109 = add(x55, r[108]);
    let x119 = sub(x52, r[118]);
    let x122 = sub(x51, r[121]);
    let x124 = sub(x56, r[123]);
    let x129 = sub(x50, r[128]);
    let x26 = sub(x106, r[131]);
    let x133 = add(x109, r[132]);
    let x134 = inverse(x26);
    let x135 = mul(x122, x134);
    let x27 = less(x119, x135, x129);
    let x136 = more(x124, x135, x133);
    let x139 = sub(x136, r[138]);
    let x140 = less(x85, x79, r[92]);
    let x141 = more(x104, r[7], r[92]);
    let x142 = inverse(x27);
    let x144 = mul(r[143], x142);
    let x28 = less(x80, x144, r[145]);
    let x146 = more(x140, x144, x139);
    let x147 = inverse(x28);
    let x148 = mul(x72, x147);
    let x29 = more(x102, x148, x64);
    let x149 = more(x141, x148, x146);
    let x150 = inverse(x29);
    let x151 = mul(x149, x150);
    let x152 = less(x146, x64, x151);
    let x153 = mul(x152, x147);
    let x155 = more(x139, r[154], x153);
    let x156 = mul(x155, x142);
    let x157 = more(x133, x129, x156);
    let x158 = mul(x157, x134);
    let x12 = sub(r[175], x158);
    let x176 = add(x158, x156);
    let x13 = sub(r[177], x176);
    let x178 = add(x153, x151);
    let x14 = sub(r[179], x178);
    let x180 = add(x153, r[92]);
    let x15 = sub(r[181], x180);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[151] = x151;
    r[156] = x156;
    r[158] = x158;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 196] = r.first_chunk_mut().unwrap();
    let x160 = less(r[113], r[159], r[156]);
    let x162 = more(x160, r[161], r[158]);
    let x163 = mul(x162, r[114]);
    let x165 = more(r[31], r[164], r[158]);
    let x167 = less(x165, r[166], x163);
    let x169 = mul(x167, r[168]);
    let x171 = more(r[96], r[170], r[151]);
    let x172 = mul(x171, r[97]);
    let x173 = less(r[20], r[87], x172);
    let x174 = mul(x173, r[93]);
    let x182 = sub(r[156], x163);
    let x184 = mul(x182, r[183]);
    let x21 = sub(x184, r[16]);
    let x185 = sub(x163, x169);
    let x187 = mul(x185, r[186]);
    let x22 = sub(x187, r[17]);
    let x188 = add(x169, r[158]);
    let x190 = mul(x188, r[189]);
    let x23 = sub(x190, r[18]);
    let x191 = add(r[151], x172);
    let x193 = mul(x191, r[192]);
    let x24 = sub(x193, r[19]);
    let x195 = mul(x174, r[194]);
    let x25 = sub(x195, r[20]);
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[174] = x174;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 196] = r.first_chunk_mut().unwrap();
    let x59 = add(r[58], r[57]);
    let x89 = add(r[88], r[87]);
    let x91 = add(r[90], r[87]);
    let x93 = inverse(x91);
    let x94 = mul(r[87], x93);
    let x95 = less(x89, x94, r[87]);
    let x97 = inverse(x95);
    let x99 = mul(r[98], x97);
    let x101 = mul(x99, r[100]);
    let x111 = add(x59, r[110]);
    let x114 = inverse(x111);
    let x116 = mul(r[115], x114);
    let x118 = mul(x116, r[117]);
    let x121 = mul(x116, r[120]);
    let x126 = mul(r[125], x114);
    let x128 = mul(x126, r[127]);
    let x131 = mul(x126, r[130]);
    r[93] = x93;
    r[94] = x94;
    r[97] = x97;
    r[99] = x99;
    r[101] = x101;
    r[114] = x114;
    r[116] = x116;
    r[118] = x118;
    r[121] = x121;
    r[126] = x126;
    r[128] = x128;
    r[131] = x131;
}
