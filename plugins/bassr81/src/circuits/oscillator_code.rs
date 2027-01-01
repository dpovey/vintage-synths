//! Made by `the_code_is_that_of_the_circuits` in `tests.rs`: change `oscillator.rs` instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xe96616de44d0fa21,
    order: &[(10, 10), (8, 9), (1, 1), (5, 5), (9, 8), (0, 0), (2, 2), (7, 7), (4, 3), (3, 4), (6, 6)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 185, bunches: 2, kinds: [1, 1, 2, 2, 2], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 35, divisors: 38, end: 41 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 185] = r.first_chunk_mut().unwrap();
    let x87 = more(r[34], r[86], r[34]);
    let x96 = mul(r[95], r[84]);
    let x101 = mul(r[100], r[32]);
    let x106 = mul(r[105], r[32]);
    let x113 = mul(r[109], x87);
    let x119 = mul(r[115], x87);
    let x123 = mul(r[122], r[83]);
    let x29 = sub(r[85], r[83]);
    r[29] = x29;
    r[87] = x87;
    r[96] = x96;
    r[101] = x101;
    r[106] = x106;
    r[113] = x113;
    r[119] = x119;
    r[123] = x123;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 185] = r.first_chunk_mut().unwrap();
    let x44 = sub(r[13], r[12]);
    let x54 = mul(r[8], r[53]);
    let x51 = add(r[50], r[8]);
    let x38 = add(x54, x51);
    let x59 = mul(r[16], r[58]);
    let x55 = sub(r[9], r[8]);
    let x64 = sub(x55, x54);
    let x68 = mul(r[9], r[67]);
    let x73 = mul(r[17], r[72]);
    let x42 = add(r[41], r[12]);
    let x77 = add(r[76], r[98]);
    let x99 = add(r[110], x42);
    let x111 = add(x77, x99);
    let x52 = sub(r[33], r[16]);
    let x60 = sub(r[17], r[123]);
    let x66 = sub(x52, x59);
    let x124 = add(x60, x66);
    let x126 = inverse(x38);
    let x127 = mul(x54, x126);
    let x57 = add(r[56], r[103]);
    let x71 = add(x54, x68);
    let x104 = add(x57, x71);
    let x128 = more(x104, x127, x64);
    let x129 = more(x68, x127, r[9]);
    let x75 = add(r[106], x59);
    let x107 = add(x73, x75);
    let x130 = more(x107, x127, x124);
    let x131 = mul(r[8], x126);
    let x136 = mul(x111, r[135]);
    let x39 = less(r[137], x136, x128);
    let x138 = more(r[112], x136, x129);
    let x43 = add(r[32], r[20]);
    let x48 = sub(r[101], r[21]);
    let x102 = more(r[113], r[13], r[83]);
    let x114 = less(x43, x44, r[85]);
    let x121 = add(x48, x102);
    let x125 = add(x114, x121);
    let x139 = less(x125, x136, x130);
    let x63 = sub(r[8], r[9]);
    let x70 = sub(x63, x68);
    let x132 = more(x70, x131, x64);
    let x142 = less(x132, r[141], x128);
    let x145 = inverse(x39);
    let x146 = mul(x142, x145);
    let x62 = add(r[61], r[9]);
    let x69 = add(r[80], r[117]);
    let x81 = add(x68, x62);
    let x118 = add(x69, x81);
    let x133 = less(x118, x131, r[9]);
    let x143 = more(x133, r[141], x129);
    let x40 = less(x143, x146, x138);
    let x65 = sub(r[16], r[17]);
    let x74 = sub(r[119], r[96]);
    let x97 = sub(x65, x73);
    let x120 = add(x74, x97);
    let x134 = more(x120, x131, x124);
    let x144 = less(x134, r[141], x130);
    let x147 = less(x144, x146, x139);
    let x148 = inverse(x40);
    let x149 = mul(x147, x148);
    let x150 = less(x139, x138, x149);
    let x151 = mul(x150, x145);
    let x152 = more(x130, x129, x149);
    let x153 = less(x152, x128, x151);
    let x155 = mul(x153, r[154]);
    let x156 = more(x124, r[9], x149);
    let x157 = less(x156, x64, x151);
    let x158 = mul(x157, x126);
    let x28 = sub(r[85], x155);
    let x24 = sub(x158, x151);
    let x25 = sub(x149, x151);
    r[24] = x24;
    r[25] = x25;
    r[28] = x28;
    r[38] = x38;
    r[39] = x39;
    r[40] = x40;
    r[149] = x149;
    r[151] = x151;
    r[155] = x155;
    r[158] = x158;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 185] = r.first_chunk_mut().unwrap();
    let x159 = less(r[87], r[89], r[155]);
    let x160 = less(x159, r[91], r[149]);
    let x161 = mul(x160, r[108]);
    let x163 = more(r[32], r[162], r[155]);
    let x165 = more(x163, r[164], r[151]);
    let x167 = mul(x165, r[166]);
    let x168 = mul(r[76], r[155]);
    let x169 = more(x168, r[80], r[149]);
    let x170 = less(x169, r[82], x161);
    let x172 = mul(x170, r[171]);
    let x174 = more(r[34], r[173], x172);
    let x176 = mul(x174, r[175]);
    let x177 = add(r[155], x167);
    let x179 = mul(x177, r[178]);
    let x35 = sub(x179, r[32]);
    let x181 = mul(r[158], r[180]);
    let x36 = sub(x181, r[33]);
    let x182 = add(x172, x176);
    let x184 = mul(x182, r[183]);
    let x37 = sub(x184, r[34]);
    r[35] = x35;
    r[36] = x36;
    r[37] = x37;
    r[161] = x161;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 185] = r.first_chunk_mut().unwrap();
    let x79 = add(r[78], r[76]);
    let x82 = add(x79, r[80]);
    let x89 = mul(r[88], r[76]);
    let x91 = mul(r[90], r[80]);
    let x94 = less(r[92], r[93], x82);
    let x108 = inverse(x94);
    let x109 = mul(r[76], x108);
    let x110 = mul(x109, x89);
    let x112 = mul(x109, x91);
    let x115 = mul(r[80], x108);
    let x116 = mul(x115, x89);
    let x117 = mul(x115, x91);
    let x141 = mul(x116, r[140]);
    r[82] = x82;
    r[89] = x89;
    r[91] = x91;
    r[108] = x108;
    r[109] = x109;
    r[110] = x110;
    r[112] = x112;
    r[115] = x115;
    r[117] = x117;
    r[141] = x141;
}
