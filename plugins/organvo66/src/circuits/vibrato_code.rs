//! Made from `vibrato.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xf7b28c1b366206ed,
    order: &[(8, 8), (7, 7), (4, 4), (3, 3), (2, 2), (0, 0), (1, 1), (5, 5), (6, 6)],
    lists: [sample, round, end, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 196] = r.first_chunk_mut().unwrap();
    let x5 = sub(r[1], r[0]);
    let x6 = sub(r[2], r[1]);
    let x83 = less(r[3], r[81], r[4]);
    let x90 = mul(r[86], x83);
    let x95 = mul(r[94], x6);
    let x100 = less(x5, r[99], x6);
    let x110 = mul(r[103], x100);
    let x120 = mul(r[113], x100);
    let x127 = mul(r[126], r[79]);
    r[6] = x6;
    r[83] = x83;
    r[90] = x90;
    r[95] = x95;
    r[100] = x100;
    r[110] = x110;
    r[120] = x120;
    r[127] = x127;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 196] = r.first_chunk_mut().unwrap();
    let x11 = add(r[10], r[8]);
    let x12 = sub(r[0], r[9]);
    let x14 = mul(r[8], r[13]);
    let x16 = add(r[15], x14);
    let x18 = mul(r[9], r[17]);
    let x19 = add(r[2], x18);
    let x23 = sub(x11, r[21]);
    let x25 = add(r[24], r[21]);
    let x26 = add(x12, r[22]);
    let x28 = mul(r[21], r[27]);
    let x29 = add(x16, x28);
    let x31 = sub(r[30], x28);
    let x32 = sub(x23, x28);
    let x33 = add(x25, x28);
    let x35 = mul(r[22], r[34]);
    let x36 = add(x19, x35);
    let x37 = add(x26, x35);
    let x45 = add(r[44], r[42]);
    let x46 = add(r[3], r[43]);
    let x48 = mul(r[42], r[47]);
    let x50 = add(r[49], x48);
    let x51 = add(r[42], x48);
    let x52 = add(x45, x48);
    let x54 = mul(r[43], r[53]);
    let x55 = add(x46, x54);
    let x59 = sub(r[57], x51);
    let x63 = sub(x55, r[58]);
    let x66 = mul(r[57], r[65]);
    let x67 = add(x50, x66);
    let x71 = mul(r[58], r[70]);
    let x72 = add(x54, x71);
    let x89 = sub(x52, r[88]);
    let x91 = add(x63, r[90]);
    let x93 = add(x29, r[92]);
    let x96 = add(x36, r[95]);
    let x106 = sub(x33, r[105]);
    let x109 = sub(x32, r[108]);
    let x111 = sub(x37, r[110]);
    let x116 = sub(x31, r[115]);
    let x119 = sub(x93, r[118]);
    let x121 = add(x96, r[120]);
    let x122 = inverse(x119);
    let x123 = mul(x109, x122);
    let x124 = less(x106, x123, x116);
    let x125 = more(x111, x123, x121);
    let x128 = sub(x125, r[127]);
    let x129 = less(x72, x66, r[79]);
    let x130 = more(x91, r[57], r[79]);
    let x131 = inverse(x124);
    let x133 = mul(r[132], x131);
    let x135 = less(x67, x133, r[134]);
    let x136 = more(x129, x133, x128);
    let x137 = inverse(x135);
    let x138 = mul(x59, x137);
    let x139 = more(x89, x138, x48);
    let x140 = more(x130, x138, x136);
    let x141 = inverse(x139);
    let x142 = mul(x140, x141);
    let x143 = less(x136, x48, x142);
    let x144 = mul(x143, x137);
    let x146 = more(x128, r[145], x144);
    let x147 = mul(x146, x131);
    let x148 = more(x121, x116, x147);
    let x149 = mul(x148, x122);
    let x167 = sub(r[166], x149);
    let x168 = add(x149, x147);
    let x170 = sub(r[169], x168);
    let x171 = add(x144, x142);
    let x173 = sub(r[172], x171);
    let x174 = add(x144, r[79]);
    let x176 = sub(r[175], x174);
    r[119] = x119;
    r[124] = x124;
    r[135] = x135;
    r[139] = x139;
    r[142] = x142;
    r[147] = x147;
    r[149] = x149;
    r[167] = x167;
    r[170] = x170;
    r[173] = x173;
    r[176] = x176;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 196] = r.first_chunk_mut().unwrap();
    let x151 = less(r[100], r[150], r[147]);
    let x153 = more(x151, r[152], r[149]);
    let x154 = mul(x153, r[101]);
    let x156 = more(r[6], r[155], r[149]);
    let x158 = less(x156, r[157], x154);
    let x160 = mul(x158, r[159]);
    let x162 = more(r[83], r[161], r[142]);
    let x163 = mul(x162, r[84]);
    let x164 = less(r[4], r[74], x163);
    let x165 = mul(x164, r[80]);
    let x177 = sub(r[147], x154);
    let x179 = mul(x177, r[178]);
    let x180 = sub(x179, r[0]);
    let x181 = sub(x154, x160);
    let x183 = mul(x181, r[182]);
    let x184 = sub(x183, r[1]);
    let x185 = add(x160, r[149]);
    let x187 = mul(x185, r[186]);
    let x188 = sub(x187, r[2]);
    let x189 = add(r[142], x163);
    let x191 = mul(x189, r[190]);
    let x192 = sub(x191, r[3]);
    let x194 = mul(x165, r[193]);
    let x195 = sub(x194, r[4]);
    r[165] = x165;
    r[180] = x180;
    r[184] = x184;
    r[188] = x188;
    r[192] = x192;
    r[195] = x195;
}
