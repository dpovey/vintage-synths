//! Made from `../amp.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x4e9854add449a599,
    order: &[(4, 4), (1, 1), (3, 3), (0, 0), (8, 8), (7, 7), (5, 5), (6, 6), (2, 2)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 173, bunches: 1, kinds: [1, 1, 1, 1, 1], side: Side { slope: 4, rest: 8, solved: 12, now: 16, next: 18, divisors: 20, end: 25 }, outputs: 1 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 173] = r.first_chunk_mut().unwrap();
    let x95 = mul(r[91], r[17]);
    let x97 = mul(r[96], r[89]);
    let x106 = mul(r[100], x95);
    let x116 = mul(r[109], x95);
    let x118 = mul(r[101], r[88]);
    let x151 = less(x95, r[93], r[88]);
    let x157 = less(r[17], r[156], r[88]);
    r[97] = x97;
    r[106] = x106;
    r[116] = x116;
    r[118] = x118;
    r[151] = x151;
    r[157] = x157;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 173] = r.first_chunk_mut().unwrap();
    let x39 = mul(r[4], r[38]);
    let x45 = mul(r[8], r[44]);
    let x42 = sub(r[5], r[4]);
    let x48 = sub(x42, x39);
    let x54 = mul(r[5], r[53]);
    let x41 = add(r[40], x39);
    let x22 = add(x54, x41);
    let x56 = sub(r[55], x54);
    let x35 = add(r[34], r[4]);
    let x49 = add(r[5], x54);
    let x57 = sub(x35, x49);
    let x60 = mul(r[9], r[59]);
    let x66 = mul(r[6], r[65]);
    let x64 = add(r[63], r[6]);
    let x20 = add(x66, x64);
    let x71 = mul(r[10], r[70]);
    let x69 = sub(r[7], r[6]);
    let x73 = sub(x69, x66);
    let x80 = mul(r[7], r[79]);
    let x85 = mul(r[11], r[84]);
    let x46 = add(r[16], r[97]);
    let x61 = add(x45, x60);
    let x98 = add(x46, x61);
    let x111 = add(r[110], x80);
    let x72 = sub(r[10], r[11]);
    let x77 = more(x71, r[7], r[88]);
    let x121 = add(x72, x77);
    let x122 = inverse(x20);
    let x123 = mul(x66, x122);
    let x68 = sub(r[67], r[114]);
    let x81 = add(x66, x80);
    let x115 = add(x68, x81);
    let x21 = more(x115, x123, x73);
    let x86 = add(r[116], x71);
    let x117 = less(x85, x111, r[88]);
    let x120 = add(x86, x117);
    let x124 = less(x120, x123, x121);
    let x125 = inverse(x21);
    let x126 = mul(r[105], x125);
    let x129 = inverse(x22);
    let x130 = mul(x57, x129);
    let x132 = less(r[4], x130, x39);
    let x134 = mul(x48, x129);
    let x135 = more(r[5], x134, x56);
    let x37 = add(r[36], r[4]);
    let x43 = add(x39, x37);
    let x23 = more(x43, x134, x39);
    let x47 = sub(r[8], r[9]);
    let x51 = add(x45, x47);
    let x136 = more(x51, x134, x98);
    let x137 = inverse(x23);
    let x138 = mul(x132, x137);
    let x50 = add(r[27], r[5]);
    let x58 = sub(x54, r[102]);
    let x103 = add(x50, x58);
    let x127 = less(x103, x130, x56);
    let x131 = less(x127, x126, r[112]);
    let x24 = less(x131, x138, x135);
    let x52 = sub(r[9], r[8]);
    let x62 = sub(r[106], r[118]);
    let x107 = add(x60, x52);
    let x119 = add(x62, x107);
    let x128 = more(x119, x130, x98);
    let x133 = more(x128, x126, x124);
    let x139 = more(x133, x138, x136);
    let x140 = inverse(x24);
    let x141 = mul(x139, x140);
    let x142 = more(x136, x135, x141);
    let x143 = mul(x142, x137);
    let x144 = more(x98, x56, x141);
    let x145 = less(x144, x39, x143);
    let x146 = mul(x145, x129);
    let x147 = more(x124, r[112], x141);
    let x148 = mul(x147, x125);
    let x149 = more(x121, x73, x148);
    let x150 = mul(x149, x122);
    let x160 = sub(r[161], x143);
    let x12 = sub(x160, x146);
    let x162 = sub(r[163], x141);
    let x13 = sub(x162, x146);
    let x164 = sub(r[165], x148);
    let x14 = sub(x164, x150);
    let x166 = sub(r[167], r[88]);
    let x15 = sub(x166, x148);
    r[12] = x12;
    r[13] = x13;
    r[14] = x14;
    r[15] = x15;
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[141] = x141;
    r[146] = x146;
    r[148] = x148;
    r[150] = x150;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 173] = r.first_chunk_mut().unwrap();
    let x152 = more(r[151], r[25], r[141]);
    let x154 = more(x152, r[153], r[148]);
    let x155 = mul(x154, r[99]);
    let x158 = more(r[157], r[30], x155);
    let x159 = mul(x158, r[90]);
    let x168 = add(r[89], r[146]);
    let x170 = mul(x168, r[169]);
    let x18 = sub(x170, r[16]);
    let x172 = mul(x159, r[171]);
    let x19 = sub(x172, r[17]);
    r[18] = x18;
    r[19] = x19;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 173] = r.first_chunk_mut().unwrap();
    let x27 = add(r[26], r[25]);
    let x29 = add(r[28], r[25]);
    let x31 = add(x29, r[30]);
    let x33 = add(r[32], r[30]);
    let x90 = inverse(x33);
    let x91 = mul(r[30], x90);
    let x93 = mul(x91, r[92]);
    let x94 = less(x31, x91, r[30]);
    let x99 = inverse(x94);
    let x100 = mul(r[25], x99);
    let x101 = mul(x100, x93);
    let x102 = mul(x100, r[25]);
    let x105 = mul(x100, r[104]);
    let x109 = mul(r[108], x99);
    let x110 = mul(x109, x93);
    let x112 = mul(x109, r[25]);
    let x114 = mul(x109, r[113]);
    r[27] = x27;
    r[90] = x90;
    r[91] = x91;
    r[93] = x93;
    r[99] = x99;
    r[100] = x100;
    r[101] = x101;
    r[102] = x102;
    r[105] = x105;
    r[109] = x109;
    r[110] = x110;
    r[112] = x112;
    r[114] = x114;
}
