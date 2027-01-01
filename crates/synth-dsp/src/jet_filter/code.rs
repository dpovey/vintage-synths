//! Made from `jet_filter.rs` by its test, with WRITE=1: change that instead.
use crate::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<4> = Written {
    mark: 0x3daf54363e947857,
    order: &[(6, 5), (15, 14), (7, 6), (18, 17), (9, 8), (3, 1), (12, 12), (10, 9), (13, 11), (16, 16), (2, 3), (19, 19), (0, 0), (20, 15), (17, 18), (1, 2), (4, 4), (14, 20), (11, 13), (5, 7), (8, 10)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 206, bunches: 6, kinds: [0, 6, 6, 6, 6], side: Side { slope: 6, rest: 12, solved: 18, now: 24, next: 31, divisors: 38, end: 42 }, outputs: 2 };

fn sample(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 206] = r.first_chunk_mut().unwrap();
    let x49 = mul(r[48], r[29]);
    let x52 = mul(r[51], r[30]);
    let x54 = mul(r[53], r[47]);
    let x59 = mul(r[58], x52);
    let x62 = mul(r[61], x52);
    let x65 = mul(r[64], x52);
    let x68 = mul(r[67], x52);
    let x71 = mul(r[70], x52);
    r[49] = x49;
    r[52] = x52;
    r[54] = x54;
    r[59] = x59;
    r[62] = x62;
    r[65] = x65;
    r[68] = x68;
    r[71] = x71;
}

fn round(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 206] = r.first_chunk_mut().unwrap();
    let x38 = add(r[11], r[50]);
    let x46 = add(r[24], r[17]);
    let x55 = add(r[54], x46);
    let x57 = add(r[10], r[56]);
    let x45 = sub(r[28], r[15]);
    let x72 = sub(x45, r[71]);
    let x74 = mul(r[10], r[73]);
    let x77 = more(r[75], x74, r[76]);
    let x79 = inverse(x38);
    let x80 = mul(x77, x79);
    let x60 = sub(r[16], r[59]);
    let x78 = more(x60, x74, r[49]);
    let x81 = more(x78, x80, x55);
    let x83 = mul(r[6], r[82]);
    let x40 = less(r[84], x83, r[85]);
    let x93 = less(r[92], x83, x57);
    let x96 = mul(x93, r[95]);
    let x91 = less(r[89], x83, r[90]);
    let x97 = less(x91, x96, r[9]);
    let x101 = less(r[99], r[100], r[9]);
    let x39 = less(r[104], r[105], r[9]);
    let x44 = sub(r[27], r[14]);
    let x69 = sub(x44, r[68]);
    let x107 = less(x69, r[106], x72);
    let x108 = inverse(x39);
    let x109 = mul(x97, x108);
    let x88 = less(r[86], x83, r[87]);
    let x110 = less(x88, x109, r[8]);
    let x42 = sub(r[25], r[12]);
    let x63 = sub(x42, r[62]);
    let x94 = less(x63, x96, x72);
    let x98 = less(x94, x109, x107);
    let x111 = less(x98, x83, x81);
    let x112 = mul(x101, x108);
    let x116 = inverse(x40);
    let x117 = mul(r[7], x116);
    let x114 = less(r[113], x112, r[8]);
    let x41 = less(x114, x117, x110);
    let x43 = sub(r[26], r[13]);
    let x66 = sub(x43, r[65]);
    let x103 = less(x66, r[102], x72);
    let x115 = less(x103, x112, x107);
    let x118 = less(x115, x117, x111);
    let x119 = inverse(x41);
    let x20 = mul(x118, x119);
    let x120 = less(x111, x110, x20);
    let x19 = mul(x120, x116);
    let x121 = less(x107, r[8], x20);
    let x21 = mul(x121, x108);
    let x122 = less(x72, r[9], x21);
    let x124 = mul(x122, r[123]);
    let x126 = less(x81, r[127], x20);
    let x128 = less(x126, r[125], x19);
    let x130 = less(x128, r[129], x21);
    let x131 = less(x130, x57, x124);
    let x18 = mul(x131, r[132]);
    let x133 = mul(x55, x79);
    let x135 = more(r[49], r[134], x133);
    let x137 = mul(x135, r[136]);
    let x22 = sub(x137, x124);
    let x23 = sub(r[180], x133);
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
    r[124] = x124;
    r[133] = x133;
    r[137] = x137;
}

fn end(r: &mut [[f64; 4]]) {
    let r: &mut [[f64; 4]; 206] = r.first_chunk_mut().unwrap();
    let x139 = less(r[52], r[138], r[124]);
    let x141 = mul(x139, r[140]);
    let x143 = more(r[30], r[142], x141);
    let x145 = more(x143, r[144], r[124]);
    let x147 = mul(x145, r[146]);
    let x149 = mul(r[148], r[133]);
    let x151 = mul(x149, r[150]);
    let x153 = more(r[29], r[152], x151);
    let x155 = more(x153, r[154], r[137]);
    let x157 = mul(x155, r[156]);
    let x159 = mul(r[158], r[21]);
    let x161 = more(x159, r[160], x141);
    let x163 = mul(x161, r[162]);
    let x165 = mul(r[164], r[20]);
    let x167 = less(x165, r[166], x163);
    let x169 = mul(x167, r[168]);
    let x175 = mul(r[174], r[19]);
    let x177 = less(x175, r[176], x169);
    let x179 = mul(x177, r[178]);
    let x181 = sub(r[47], x151);
    let x183 = mul(x181, r[182]);
    let x31 = sub(x183, r[24]);
    let x185 = mul(x179, r[184]);
    let x186 = add(x185, r[25]);
    let x32 = sub(r[187], x186);
    let x189 = mul(x169, r[188]);
    let x190 = add(x189, r[26]);
    let x33 = sub(r[191], x190);
    let x193 = mul(x163, r[192]);
    let x194 = add(x193, r[27]);
    let x34 = sub(r[195], x194);
    let x197 = mul(x141, r[196]);
    let x35 = sub(x197, r[28]);
    let x198 = add(x151, x157);
    let x200 = mul(x198, r[199]);
    let x36 = sub(x200, r[29]);
    let x201 = add(x141, x147);
    let x203 = mul(x201, r[202]);
    let x37 = sub(x203, r[30]);
    let x205 = sub(r[204], x169);
    r[31] = x31;
    r[32] = x32;
    r[33] = x33;
    r[34] = x34;
    r[35] = x35;
    r[36] = x36;
    r[37] = x37;
    r[141] = x141;
    r[205] = x205;
}

fn moved(_: &mut [[f64; 4]]) {}
