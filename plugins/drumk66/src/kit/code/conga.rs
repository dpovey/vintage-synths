//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xd41c680ba0611cc8,
    order: &[(3, 3), (4, 4), (9, 9), (5, 5), (1, 1), (0, 0), (11, 11), (7, 6), (8, 2), (2, 10), (10, 8), (6, 7)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 223, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 25, divisors: 34, end: 38 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 223] = r.first_chunk_mut().unwrap();
    let x38 = add(r[18], r[19]);
    let x39 = sub(r[20], r[19]);
    let x40 = add(x39, r[21]);
    let x41 = sub(r[22], r[21]);
    let x93 = mul(r[92], r[16]);
    let x101 = mul(r[100], x41);
    let x110 = mul(r[109], x41);
    let x115 = mul(r[114], r[23]);
    let x118 = mul(r[117], r[87]);
    let x172 = less(x41, r[171], r[86]);
    let x180 = less(r[16], r[179], r[86]);
    r[38] = x38;
    r[40] = x40;
    r[93] = x93;
    r[101] = x101;
    r[110] = x110;
    r[115] = x115;
    r[118] = x118;
    r[172] = x172;
    r[180] = x180;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 223] = r.first_chunk_mut().unwrap();
    let x44 = add(r[43], r[4]);
    let x46 = add(r[45], r[4]);
    let x47 = sub(r[38], r[8]);
    let x55 = mul(r[5], r[54]);
    let x61 = mul(r[9], r[60]);
    let x71 = mul(r[6], r[70]);
    let x78 = mul(r[10], r[77]);
    let x34 = add(r[83], r[7]);
    let x74 = add(r[73], r[88]);
    let x89 = sub(r[95], x71);
    let x96 = add(x74, x89);
    let x57 = add(r[56], r[90]);
    let x72 = add(r[97], x55);
    let x91 = add(x71, x57);
    let x98 = add(x72, x91);
    let x35 = sub(r[99], x55);
    let x104 = sub(r[103], r[6]);
    let x58 = sub(r[6], r[5]);
    let x64 = sub(r[105], x55);
    let x106 = add(x58, x64);
    let x51 = add(r[50], r[5]);
    let x59 = add(r[107], r[112]);
    let x108 = add(x55, x51);
    let x113 = add(x59, x108);
    let x85 = sub(r[11], r[24]);
    let x119 = sub(x85, r[118]);
    let x122 = inverse(x34);
    let x123 = mul(r[7], x122);
    let x82 = add(r[81], r[7]);
    let x124 = less(x82, x123, r[7]);
    let x127 = mul(x124, r[126]);
    let x130 = mul(x127, r[4]);
    let x133 = mul(x98, r[132]);
    let x134 = mul(x133, r[4]);
    let x136 = less(r[135], x133, x44);
    let x62 = sub(r[40], r[93]);
    let x79 = add(r[101], x61);
    let x94 = sub(x62, x78);
    let x102 = sub(x94, x79);
    let x120 = less(x102, x96, r[86]);
    let x137 = less(x120, x133, x47);
    let x139 = mul(x106, r[138]);
    let x140 = mul(x139, r[4]);
    let x141 = mul(x139, x44);
    let x143 = inverse(x35);
    let x144 = mul(x113, x143);
    let x145 = less(x140, x144, x134);
    let x36 = more(x141, x144, x136);
    let x53 = add(r[23], r[9]);
    let x63 = add(r[10], r[110]);
    let x68 = add(r[115], x61);
    let x111 = less(x53, x104, r[86]);
    let x116 = sub(x68, x63);
    let x121 = add(x111, x116);
    let x142 = less(x121, x139, x47);
    let x146 = less(x142, x144, x137);
    let x147 = inverse(x36);
    let x148 = mul(x130, x147);
    let x129 = less(r[128], x127, x46);
    let x37 = more(x129, x148, x145);
    let x84 = sub(r[17], r[11]);
    let x125 = more(x84, x123, x119);
    let x131 = less(x125, x127, r[8]);
    let x149 = more(x131, x148, x146);
    let x150 = inverse(x37);
    let x151 = mul(x149, x150);
    let x152 = less(x146, x145, x151);
    let x153 = mul(x152, x147);
    let x154 = less(x137, x134, x151);
    let x155 = more(x154, x136, x153);
    let x156 = mul(x155, x143);
    let x157 = more(x47, r[4], x151);
    let x158 = more(x157, x44, x153);
    let x160 = mul(x158, r[159]);
    let x161 = less(r[8], x46, x151);
    let x162 = less(x161, r[4], x153);
    let x164 = mul(x162, r[163]);
    let x165 = more(x119, r[7], x164);
    let x166 = mul(x165, x122);
    let x191 = sub(r[192], x151);
    let x12 = sub(x191, x153);
    let x13 = sub(x160, x156);
    let x14 = sub(x160, r[86]);
    let x15 = sub(x164, x166);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[34] = x34;
    r[35] = x35;
    r[36] = x36;
    r[37] = x37;
    r[153] = x153;
    r[156] = x156;
    r[160] = x160;
    r[164] = x164;
    r[166] = x166;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 223] = r.first_chunk_mut().unwrap();
    let x168 = more(r[23], r[167], r[156]);
    let x170 = mul(x168, r[169]);
    let x174 = less(r[172], r[173], r[160]);
    let x176 = less(x174, r[175], r[156]);
    let x178 = mul(x176, r[177]);
    let x182 = less(r[180], r[181], r[160]);
    let x184 = mul(x182, r[183]);
    let x194 = mul(x184, r[193]);
    let x25 = sub(x194, r[16]);
    let x196 = mul(r[164], r[195]);
    let x26 = sub(x196, r[17]);
    let x198 = mul(r[153], r[197]);
    let x199 = add(x198, r[18]);
    let x27 = sub(r[200], x199);
    let x201 = add(r[153], r[160]);
    let x203 = mul(x201, r[202]);
    let x204 = add(x203, r[19]);
    let x28 = sub(r[205], x204);
    let x206 = sub(r[160], r[86]);
    let x208 = mul(x206, r[207]);
    let x29 = sub(x208, r[20]);
    let x209 = sub(r[160], x178);
    let x211 = mul(x209, r[210]);
    let x30 = sub(x211, r[21]);
    let x212 = sub(x178, r[86]);
    let x214 = mul(x212, r[213]);
    let x31 = sub(x214, r[22]);
    let x215 = add(r[156], x170);
    let x217 = mul(x215, r[216]);
    let x32 = sub(x217, r[23]);
    let x218 = sub(r[87], r[166]);
    let x220 = mul(x218, r[219]);
    let x33 = sub(x220, r[24]);
    let x222 = sub(r[221], x170);
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[31] = x31;
    r[32] = x32;
    r[33] = x33;
    r[222] = x222;
}

fn moved(_: &mut [[f64; 1]]) {}
