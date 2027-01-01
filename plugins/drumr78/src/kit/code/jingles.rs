//! Made from `../gates.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xcf7e9f9e9d093f7e,
    order: &[(1, 1), (2, 2), (8, 8), (0, 0), (11, 11), (3, 3), (10, 10), (6, 6), (7, 7), (4, 4), (9, 9), (5, 5)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 164, bunches: 2, kinds: [2, 2, 2, 2, 2], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 36, divisors: 40, end: 48 }, outputs: 2 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 164] = r.first_chunk_mut().unwrap();
    let x84 = mul(r[83], r[80]);
    let x87 = mul(r[86], r[81]);
    let x90 = mul(r[89], r[82]);
    let x93 = mul(r[92], r[82]);
    let x96 = mul(r[95], r[79]);
    let x99 = mul(r[98], r[79]);
    r[84] = x84;
    r[87] = x87;
    r[90] = x90;
    r[93] = x93;
    r[96] = x96;
    r[99] = x99;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 164] = r.first_chunk_mut().unwrap();
    let x41 = add(r[50], r[8]);
    let x43 = add(r[54], r[9]);
    let x57 = mul(r[10], r[56]);
    let x61 = mul(r[18], r[60]);
    let x62 = sub(r[10], r[11]);
    let x67 = sub(x62, r[11]);
    let x42 = add(r[72], r[12]);
    let x40 = add(r[76], r[13]);
    let x51 = sub(r[16], r[32]);
    let x85 = sub(x51, r[84]);
    let x55 = sub(r[17], r[33]);
    let x88 = sub(x55, r[87]);
    let x74 = add(r[34], r[20]);
    let x91 = sub(x74, r[90]);
    let x78 = add(r[35], r[21]);
    let x94 = sub(x78, r[93]);
    let x101 = inverse(x40);
    let x102 = mul(r[13], x101);
    let x105 = inverse(x41);
    let x106 = mul(r[8], x105);
    let x49 = add(r[48], r[8]);
    let x45 = less(x49, x106, r[8]);
    let x107 = less(r[16], x106, x85);
    let x108 = inverse(x42);
    let x109 = mul(r[12], x108);
    let x64 = add(r[63], r[11]);
    let x68 = add(r[11], r[12]);
    let x71 = add(r[13], x64);
    let x75 = add(x68, x71);
    let x103 = less(x75, x102, r[13]);
    let x46 = less(x103, x109, r[12]);
    let x65 = sub(r[19], r[18]);
    let x70 = sub(r[19], r[20]);
    let x73 = add(r[21], r[99]);
    let x77 = add(x65, x70);
    let x100 = sub(x77, x73);
    let x104 = more(x100, x102, x94);
    let x110 = more(x104, x109, x91);
    let x111 = inverse(x43);
    let x112 = mul(r[9], x111);
    let x53 = add(r[52], r[9]);
    let x44 = less(x53, x112, r[9]);
    let x113 = less(r[17], x112, x88);
    let x114 = inverse(x44);
    let x116 = mul(r[115], x114);
    let x120 = inverse(x45);
    let x122 = mul(r[121], x120);
    let x126 = inverse(x46);
    let x127 = mul(r[11], x126);
    let x59 = add(r[58], r[11]);
    let x66 = add(x57, x59);
    let x118 = less(x66, x116, r[117]);
    let x124 = less(x118, x122, r[123]);
    let x47 = more(x124, x127, x67);
    let x69 = add(r[19], r[96]);
    let x97 = add(x61, x69);
    let x119 = less(x97, x116, x113);
    let x125 = less(x119, x122, x107);
    let x128 = less(x125, x127, x110);
    let x129 = inverse(x47);
    let x130 = mul(x128, x129);
    let x131 = more(x110, x67, x130);
    let x132 = mul(x131, x126);
    let x134 = less(x107, r[133], x130);
    let x135 = mul(x134, x120);
    let x137 = less(x113, r[136], x130);
    let x138 = mul(x137, x114);
    let x139 = less(x88, r[9], x138);
    let x140 = mul(x139, x111);
    let x141 = more(x91, r[12], x132);
    let x142 = mul(x141, x108);
    let x143 = less(x85, r[8], x135);
    let x144 = mul(x143, x105);
    let x145 = more(x94, r[13], x132);
    let x146 = mul(x145, x101);
    let x147 = sub(r[148], x135);
    let x24 = sub(x147, x144);
    let x149 = sub(r[150], x138);
    let x25 = sub(x149, x140);
    let x26 = sub(r[151], x130);
    let x152 = sub(r[153], x130);
    let x27 = sub(x152, x132);
    let x28 = sub(x132, x142);
    let x29 = sub(x132, x146);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[40] = x40;
    r[41] = x41;
    r[42] = x42;
    r[43] = x43;
    r[44] = x44;
    r[45] = x45;
    r[46] = x46;
    r[47] = x47;
    r[140] = x140;
    r[142] = x142;
    r[144] = x144;
    r[146] = x146;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 164] = r.first_chunk_mut().unwrap();
    let x154 = sub(r[80], r[144]);
    let x156 = mul(x154, r[155]);
    let x36 = sub(x156, r[32]);
    let x157 = sub(r[81], r[140]);
    let x159 = mul(x157, r[158]);
    let x37 = sub(x159, r[33]);
    let x161 = mul(r[142], r[160]);
    let x38 = sub(x161, r[34]);
    let x163 = mul(r[146], r[162]);
    let x39 = sub(x163, r[35]);
    r[36] = x36;
    r[37] = x37;
    r[38] = x38;
    r[39] = x39;
}

fn moved(_: &mut [[f64; 1]]) {}
