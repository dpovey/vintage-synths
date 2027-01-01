//! Made from `../gates.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xb99fe054aebda4e3,
    order: &[(1, 1), (7, 7), (0, 0), (9, 9), (10, 10), (6, 6), (2, 2), (4, 4), (8, 8), (5, 5), (3, 3)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 173, bunches: 2, kinds: [2, 2, 2, 2, 2], side: Side { slope: 8, rest: 16, solved: 24, now: 32, next: 35, divisors: 38, end: 46 }, outputs: 2 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 173] = r.first_chunk_mut().unwrap();
    let x81 = mul(r[80], r[78]);
    let x84 = mul(r[83], r[79]);
    let x87 = mul(r[86], r[79]);
    let x90 = mul(r[89], r[77]);
    let x93 = mul(r[92], r[77]);
    let x96 = mul(r[95], r[77]);
    r[81] = x81;
    r[84] = x84;
    r[87] = x87;
    r[90] = x90;
    r[93] = x93;
    r[96] = x96;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 173] = r.first_chunk_mut().unwrap();
    let x49 = add(r[48], r[8]);
    let x41 = add(r[9], x49);
    let x40 = add(r[54], r[10]);
    let x56 = mul(r[11], r[55]);
    let x60 = mul(r[19], r[59]);
    let x58 = add(r[57], r[12]);
    let x42 = add(x56, x58);
    let x61 = sub(r[11], r[12]);
    let x65 = sub(x61, r[12]);
    let x38 = add(r[70], r[13]);
    let x39 = add(r[74], r[14]);
    let x50 = sub(r[16], r[32]);
    let x53 = sub(r[17], r[81]);
    let x82 = add(x50, x53);
    let x72 = add(r[33], r[21]);
    let x85 = sub(x72, r[84]);
    let x76 = add(r[34], r[22]);
    let x88 = sub(x76, r[87]);
    let x67 = add(r[20], r[90]);
    let x91 = add(x60, x67);
    let x94 = add(r[18], r[93]);
    let x98 = inverse(x38);
    let x99 = mul(r[13], x98);
    let x102 = inverse(x39);
    let x103 = mul(r[14], x102);
    let x106 = inverse(x40);
    let x108 = mul(r[107], x106);
    let x112 = inverse(x41);
    let x113 = mul(r[8], x112);
    let x115 = mul(x113, r[9]);
    let x117 = mul(r[9], x112);
    let x118 = mul(x117, r[8]);
    let x52 = add(r[51], r[9]);
    let x110 = less(x52, x108, r[109]);
    let x44 = less(x110, x117, r[9]);
    let x111 = less(r[17], x108, x94);
    let x119 = less(x111, x117, x82);
    let x120 = inverse(x42);
    let x122 = mul(r[121], x120);
    let x125 = mul(x122, r[12]);
    let x127 = mul(x65, x120);
    let x129 = mul(x127, r[128]);
    let x63 = add(r[62], r[12]);
    let x66 = add(r[12], r[13]);
    let x69 = add(r[14], x63);
    let x73 = add(x66, x69);
    let x100 = less(x73, x99, r[13]);
    let x104 = less(x100, x103, r[14]);
    let x43 = more(x104, x127, r[12]);
    let x64 = sub(r[20], r[19]);
    let x68 = sub(r[20], r[21]);
    let x71 = add(r[22], r[96]);
    let x75 = add(x64, x68);
    let x97 = sub(x75, x71);
    let x101 = more(x97, x99, x85);
    let x105 = more(x101, x103, x88);
    let x130 = more(x105, x127, x91);
    let x131 = inverse(x43);
    let x132 = mul(x125, x131);
    let x135 = inverse(x44);
    let x136 = mul(x115, x135);
    let x47 = add(r[46], r[8]);
    let x114 = less(x47, x113, r[8]);
    let x124 = less(x114, x122, r[123]);
    let x133 = less(x124, x136, x118);
    let x45 = more(x133, x132, x129);
    let x116 = less(r[16], x113, x82);
    let x126 = less(x116, x122, x91);
    let x134 = more(x126, x136, x119);
    let x137 = more(x134, x132, x130);
    let x138 = inverse(x45);
    let x139 = mul(x137, x138);
    let x140 = more(x119, x118, x139);
    let x141 = mul(x140, x135);
    let x142 = less(x130, x129, x139);
    let x143 = mul(x142, x131);
    let x145 = less(x91, r[144], x139);
    let x146 = less(x145, r[12], x143);
    let x147 = mul(x146, x120);
    let x148 = less(x82, r[8], x139);
    let x149 = less(x148, r[9], x141);
    let x150 = mul(x149, x112);
    let x152 = less(x94, r[151], x141);
    let x153 = mul(x152, x106);
    let x154 = more(x88, r[14], x143);
    let x155 = mul(x154, x102);
    let x156 = more(x85, r[13], x143);
    let x157 = mul(x156, x98);
    let x158 = sub(r[159], x139);
    let x24 = sub(x158, x150);
    let x160 = sub(r[161], x141);
    let x25 = sub(x160, x150);
    let x26 = sub(r[162], x153);
    let x27 = sub(r[163], x147);
    let x164 = sub(r[165], x143);
    let x28 = sub(x164, x147);
    let x29 = sub(x143, x157);
    let x30 = sub(x143, x155);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[29] = x29;
    r[30] = x30;
    r[38] = x38;
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
    r[42] = x42;
    r[43] = x43;
    r[44] = x44;
    r[45] = x45;
    r[150] = x150;
    r[155] = x155;
    r[157] = x157;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 173] = r.first_chunk_mut().unwrap();
    let x166 = sub(r[78], r[150]);
    let x168 = mul(x166, r[167]);
    let x35 = sub(x168, r[32]);
    let x170 = mul(r[157], r[169]);
    let x36 = sub(x170, r[33]);
    let x172 = mul(r[155], r[171]);
    let x37 = sub(x172, r[34]);
    r[35] = x35;
    r[36] = x36;
    r[37] = x37;
}

fn moved(_: &mut [[f64; 1]]) {}
