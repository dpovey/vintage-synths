//! Made from `../mixer.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xe157b06828c0e799,
    order: &[(14, 14), (13, 13), (8, 8), (2, 2), (11, 11), (4, 4), (10, 10), (1, 1), (12, 12), (6, 6), (7, 7), (3, 3), (9, 9), (5, 5), (0, 0)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 222, bunches: 2, kinds: [1, 1, 2, 2, 2], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 43, divisors: 54, end: 56 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 222] = r.first_chunk_mut().unwrap();
    let x56 = add(r[34], r[35]);
    let x58 = add(r[38], r[39]);
    let x59 = sub(r[40], r[41]);
    let x91 = sub(r[90], r[34]);
    let x95 = mul(r[94], r[36]);
    let x113 = less(r[38], r[109], r[37]);
    let x120 = less(x56, r[116], x91);
    let x128 = more(x58, r[123], x113);
    let x132 = mul(r[131], x59);
    let x140 = mul(r[136], x128);
    let x147 = mul(r[144], x120);
    let x162 = less(x59, r[161], r[89]);
    let x164 = mul(x162, r[163]);
    let x181 = less(r[36], r[180], r[89]);
    let x183 = mul(x181, r[182]);
    let x204 = mul(x183, r[203]);
    let x47 = sub(x204, r[36]);
    let x215 = mul(x164, r[214]);
    let x51 = sub(x215, r[40]);
    let x216 = sub(r[89], x164);
    let x218 = mul(x216, r[217]);
    let x52 = sub(x218, r[41]);
    r[47] = x47;
    r[51] = x51;
    r[52] = x52;
    r[91] = x91;
    r[95] = x95;
    r[113] = x113;
    r[120] = x120;
    r[128] = x128;
    r[132] = x132;
    r[140] = x140;
    r[147] = x147;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 222] = r.first_chunk_mut().unwrap();
    let x93 = sub(r[92], r[13]);
    let x130 = sub(r[129], r[15]);
    let x67 = add(r[66], r[14]);
    let x69 = sub(r[15], r[139]);
    let x54 = add(x67, x69);
    let x62 = add(r[61], r[12]);
    let x64 = sub(r[13], r[146]);
    let x55 = add(x62, x64);
    let x149 = inverse(x54);
    let x150 = inverse(x55);
    let x63 = sub(r[32], r[20]);
    let x65 = sub(r[21], r[95]);
    let x96 = more(r[147], x93, r[89]);
    let x148 = add(x63, x65);
    let x151 = sub(x148, x96);
    let x28 = mul(x151, x150);
    let x68 = sub(r[33], r[22]);
    let x70 = sub(r[23], r[132]);
    let x133 = more(r[140], x130, r[89]);
    let x141 = add(x68, x70);
    let x152 = sub(x141, x133);
    let x153 = more(x152, r[137], x28);
    let x30 = mul(x153, x149);
    let x29 = sub(r[89], x28);
    let x31 = sub(r[89], x30);
    let x24 = sub(x30, r[89]);
    let x25 = sub(r[192], x30);
    r[24] = x24;
    r[25] = x25;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[54] = x54;
    r[55] = x55;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 222] = r.first_chunk_mut().unwrap();
    let x155 = less(r[120], r[154], r[28]);
    let x156 = mul(x155, r[142]);
    let x157 = less(r[128], r[124], r[28]);
    let x159 = less(x157, r[158], r[30]);
    let x160 = mul(x159, r[134]);
    let x165 = less(r[113], r[111], r[28]);
    let x167 = more(x165, r[166], x160);
    let x168 = mul(x167, r[121]);
    let x170 = less(r[91], r[169], x156);
    let x171 = mul(x170, r[114]);
    let x173 = more(r[37], r[172], r[28]);
    let x174 = less(x173, r[101], x168);
    let x175 = mul(x174, r[108]);
    let x185 = more(r[42], r[184], r[30]);
    let x187 = mul(x185, r[186]);
    let x189 = mul(r[188], x187);
    let x191 = mul(x189, r[190]);
    let x194 = mul(r[28], r[193]);
    let x43 = sub(x194, r[32]);
    let x196 = mul(r[30], r[195]);
    let x44 = sub(x196, r[33]);
    let x197 = sub(x156, x171);
    let x199 = mul(x197, r[198]);
    let x45 = sub(x199, r[34]);
    let x200 = sub(x156, r[28]);
    let x202 = mul(x200, r[201]);
    let x46 = sub(x202, r[35]);
    let x205 = add(r[28], x175);
    let x207 = mul(x205, r[206]);
    let x48 = sub(x207, r[37]);
    let x208 = add(x160, x168);
    let x210 = mul(x208, r[209]);
    let x49 = sub(x210, r[38]);
    let x211 = sub(x160, r[30]);
    let x213 = mul(x211, r[212]);
    let x50 = sub(x213, r[39]);
    let x219 = add(r[30], x187);
    let x221 = mul(x219, r[220]);
    let x53 = sub(x221, r[42]);
    r[43] = x43;
    r[44] = x44;
    r[45] = x45;
    r[46] = x46;
    r[48] = x48;
    r[49] = x49;
    r[50] = x50;
    r[53] = x53;
    r[191] = x191;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 222] = r.first_chunk_mut().unwrap();
    let x73 = add(r[72], r[71]);
    let x75 = add(r[74], r[71]);
    let x77 = add(x75, r[76]);
    let x80 = add(r[79], r[78]);
    let x97 = inverse(x77);
    let x98 = mul(r[71], x97);
    let x99 = less(x73, x98, r[71]);
    let x101 = mul(x98, r[100]);
    let x103 = mul(r[102], x97);
    let x104 = mul(x103, r[71]);
    let x107 = less(r[105], x103, r[106]);
    let x108 = inverse(x99);
    let x109 = mul(x104, x108);
    let x111 = mul(x109, r[110]);
    let x112 = less(x107, x109, x101);
    let x114 = inverse(x80);
    let x116 = mul(r[115], x114);
    let x119 = less(r[117], x116, r[118]);
    let x121 = inverse(x112);
    let x123 = mul(r[122], x121);
    let x124 = mul(x123, x111);
    let x127 = less(r[125], x123, r[126]);
    let x134 = inverse(x127);
    let x136 = mul(r[135], x134);
    let x137 = mul(x136, x124);
    let x139 = mul(x136, r[138]);
    let x142 = inverse(x119);
    let x144 = mul(r[143], x142);
    let x146 = mul(x144, r[145]);
    r[101] = x101;
    r[108] = x108;
    r[109] = x109;
    r[111] = x111;
    r[114] = x114;
    r[116] = x116;
    r[121] = x121;
    r[123] = x123;
    r[124] = x124;
    r[134] = x134;
    r[136] = x136;
    r[137] = x137;
    r[139] = x139;
    r[142] = x142;
    r[144] = x144;
    r[146] = x146;
}
