//! Made from `jet_filter.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<4> = Written {
    mark: 0x89c1730c1bcca73c,
    order: &[(3, 1), (6, 5), (7, 6), (9, 8), (10, 9), (12, 11), (13, 12), (15, 14), (17, 17), (0, 0), (16, 16), (2, 3), (19, 19), (20, 15), (18, 18), (1, 2), (4, 4), (5, 7), (8, 10), (14, 20), (11, 13)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 205, bunches: 6, kinds: [0, 6, 6], side: Side { slope: 6, rest: 12, solved: 18, now: 24, next: 31, divisors: 38, end: 42 }, outputs: 2 };

fn sample(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 205] = r.first_chunk_mut().unwrap();
    let x49 = mul(r[48], r[47]);
    let x52 = mul(r[51], r[29]);
    let x55 = mul(r[54], r[30]);
    let x59 = mul(r[58], x55);
    let x62 = mul(r[61], x55);
    let x65 = mul(r[64], x55);
    let x68 = mul(r[67], x55);
    let x71 = mul(r[70], x55);
    r[49] = x49;
    r[52] = x52;
    r[55] = x55;
    r[59] = x59;
    r[62] = x62;
    r[65] = x65;
    r[68] = x68;
    r[71] = x71;
}

fn round(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 205] = r.first_chunk_mut().unwrap();
    let x42 = sub(r[25], r[12]);
    let x43 = sub(r[26], r[13]);
    let x44 = sub(r[27], r[14]);
    let x45 = sub(r[28], r[15]);
    let x46 = add(r[24], r[17]);
    let x50 = add(x46, r[49]);
    let x38 = add(r[11], r[53]);
    let x57 = add(r[10], r[56]);
    let x60 = sub(r[16], r[59]);
    let x63 = sub(x42, r[62]);
    let x66 = sub(x43, r[65]);
    let x69 = sub(x44, r[68]);
    let x72 = sub(x45, r[71]);
    let x74 = mul(r[10], r[73]);
    let x77 = more(r[75], x74, r[76]);
    let x78 = more(x60, x74, r[52]);
    let x79 = inverse(x38);
    let x80 = mul(x77, x79);
    let x81 = more(x78, x80, x50);
    let x83 = mul(r[6], r[82]);
    let x39 = less(r[84], x83, r[85]);
    let x88 = less(r[86], x83, r[87]);
    let x91 = less(r[89], x83, r[90]);
    let x93 = less(r[92], x83, x57);
    let x94 = less(x63, x83, x81);
    let x95 = inverse(x39);
    let x96 = mul(r[7], x95);
    let x40 = less(r[97], x96, x88);
    let x99 = less(r[98], x96, x91);
    let x101 = less(r[100], x96, x93);
    let x102 = less(x66, x96, x94);
    let x103 = inverse(x40);
    let x104 = mul(r[8], x103);
    let x106 = less(r[105], x104, x99);
    let x108 = less(r[107], x104, x101);
    let x109 = less(x69, x104, x102);
    let x111 = mul(x108, r[110]);
    let x41 = less(x106, x111, r[9]);
    let x112 = less(x109, x111, x72);
    let x113 = inverse(x41);
    let x21 = mul(x112, x113);
    let x114 = less(x72, r[9], x21);
    let x116 = mul(x114, r[115]);
    let x117 = less(x102, x99, x21);
    let x118 = less(x117, x101, x116);
    let x20 = mul(x118, x103);
    let x119 = less(x94, x88, x20);
    let x120 = less(x119, x91, x21);
    let x121 = less(x120, x93, x116);
    let x19 = mul(x121, x95);
    let x123 = less(x81, r[122], x19);
    let x125 = less(x123, r[124], x20);
    let x127 = less(x125, r[126], x21);
    let x128 = less(x127, x57, x116);
    let x18 = mul(x128, r[129]);
    let x130 = mul(x50, x79);
    let x132 = more(r[52], r[131], x130);
    let x134 = mul(x132, r[133]);
    let x22 = sub(x134, x116);
    let x23 = sub(r[179], x130);
    r[18] = x18;
    r[19] = x19;
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[38] = x38;
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
    r[116] = x116;
    r[130] = x130;
    r[134] = x134;
}

fn end(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 205] = r.first_chunk_mut().unwrap();
    let x136 = less(r[55], r[135], r[116]);
    let x138 = mul(x136, r[137]);
    let x140 = more(r[30], r[139], x138);
    let x142 = more(x140, r[141], r[116]);
    let x144 = mul(x142, r[143]);
    let x146 = mul(r[145], r[130]);
    let x148 = mul(x146, r[147]);
    let x150 = more(r[29], r[149], x148);
    let x152 = more(x150, r[151], r[134]);
    let x154 = mul(x152, r[153]);
    let x162 = mul(r[161], r[21]);
    let x164 = more(x162, r[163], x138);
    let x166 = mul(x164, r[165]);
    let x168 = mul(r[167], r[20]);
    let x170 = less(x168, r[169], x166);
    let x172 = mul(x170, r[171]);
    let x174 = mul(r[173], r[19]);
    let x176 = less(x174, r[175], x172);
    let x178 = mul(x176, r[177]);
    let x180 = sub(r[47], x148);
    let x182 = mul(x180, r[181]);
    let x31 = sub(x182, r[24]);
    let x184 = mul(x178, r[183]);
    let x185 = add(x184, r[25]);
    let x32 = sub(r[186], x185);
    let x188 = mul(x172, r[187]);
    let x189 = add(x188, r[26]);
    let x33 = sub(r[190], x189);
    let x192 = mul(x166, r[191]);
    let x193 = add(x192, r[27]);
    let x34 = sub(r[194], x193);
    let x196 = mul(x138, r[195]);
    let x35 = sub(x196, r[28]);
    let x197 = add(x148, x154);
    let x199 = mul(x197, r[198]);
    let x36 = sub(x199, r[29]);
    let x200 = add(x138, x144);
    let x202 = mul(x200, r[201]);
    let x37 = sub(x202, r[30]);
    let x204 = sub(r[203], x172);
    r[31] = x31;
    r[32] = x32;
    r[33] = x33;
    r[34] = x34;
    r[35] = x35;
    r[36] = x36;
    r[37] = x37;
    r[138] = x138;
    r[204] = x204;
}

fn moved(_: &mut [[f64; 4]]) {}
