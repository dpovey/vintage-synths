//! Made by `the_code_is_that_of_the_circuits` in `tests.rs`: change `oscillator.rs` instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xdf6c858c3277839b,
    order: &[(8, 8), (1, 1), (10, 10), (5, 5), (9, 9), (2, 2), (0, 0), (3, 3), (4, 4), (6, 6), (7, 7)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 185] = r.first_chunk_mut().unwrap();
    let x82 = mul(r[81], r[59]);
    let x87 = more(r[2], r[86], r[2]);
    let x91 = mul(r[90], r[0]);
    let x96 = mul(r[95], r[0]);
    let x103 = mul(r[99], x87);
    let x109 = mul(r[105], x87);
    let x114 = mul(r[113], r[58]);
    let x171 = sub(r[60], r[58]);
    r[82] = x82;
    r[87] = x87;
    r[91] = x91;
    r[96] = x96;
    r[103] = x103;
    r[109] = x109;
    r[114] = x114;
    r[171] = x171;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 185] = r.first_chunk_mut().unwrap();
    let x7 = add(r[6], r[4]);
    let x8 = add(r[0], r[5]);
    let x12 = sub(r[10], r[4]);
    let x16 = sub(x8, r[11]);
    let x22 = add(r[21], r[19]);
    let x23 = sub(r[1], r[20]);
    let x25 = mul(r[19], r[24]);
    let x26 = add(x22, x25);
    let x27 = add(r[19], x25);
    let x29 = add(r[28], x25);
    let x31 = mul(r[20], r[30]);
    let x32 = sub(x23, x31);
    let x37 = add(r[36], r[34]);
    let x38 = sub(r[19], r[34]);
    let x39 = sub(r[34], x27);
    let x40 = sub(r[20], r[35]);
    let x41 = add(x32, r[35]);
    let x43 = mul(r[34], r[42]);
    let x44 = add(x37, x43);
    let x45 = sub(x38, x43);
    let x46 = add(x29, x43);
    let x48 = mul(r[35], r[47]);
    let x49 = sub(x40, x48);
    let x50 = add(x31, x48);
    let x52 = add(x7, r[51]);
    let x56 = add(x44, r[55]);
    let x64 = sub(x52, r[63]);
    let x71 = sub(x56, r[70]);
    let x83 = sub(x49, r[82]);
    let x89 = add(x64, r[88]);
    let x92 = add(x16, r[91]);
    let x94 = add(x46, r[93]);
    let x97 = add(x50, r[96]);
    let x101 = sub(x89, r[100]);
    let x104 = sub(x92, r[103]);
    let x108 = sub(x71, r[107]);
    let x110 = sub(x83, r[109]);
    let x111 = less(x104, x12, r[60]);
    let x112 = more(x111, r[10], r[58]);
    let x115 = sub(x41, r[114]);
    let x116 = inverse(x101);
    let x118 = mul(r[117], x116);
    let x120 = less(x94, x118, r[119]);
    let x121 = less(x43, x118, r[102]);
    let x122 = less(x97, x118, x112);
    let x123 = mul(r[106], x116);
    let x125 = more(x45, x123, r[124]);
    let x126 = less(x108, x123, r[102]);
    let x127 = more(x110, x123, x112);
    let x128 = inverse(x120);
    let x129 = mul(x125, x128);
    let x130 = more(x126, x129, x121);
    let x131 = less(r[19], x129, x25);
    let x132 = less(x127, x129, x122);
    let x133 = mul(x39, x128);
    let x134 = less(r[34], x133, x121);
    let x135 = more(x26, x133, x25);
    let x136 = less(x115, x133, x122);
    let x137 = inverse(x130);
    let x138 = mul(x134, x137);
    let x139 = less(x135, x138, x131);
    let x140 = more(x136, x138, x132);
    let x141 = inverse(x139);
    let x142 = mul(x140, x141);
    let x143 = more(x132, x131, x142);
    let x144 = mul(x143, x137);
    let x145 = more(x122, x121, x144);
    let x146 = more(x145, x25, x142);
    let x147 = mul(x146, x128);
    let x149 = less(x112, r[148], x147);
    let x150 = more(x149, r[102], x144);
    let x151 = mul(x150, x116);
    let x170 = sub(r[60], x151);
    let x172 = sub(x142, x147);
    let x173 = sub(x144, x147);
    r[101] = x101;
    r[120] = x120;
    r[130] = x130;
    r[139] = x139;
    r[142] = x142;
    r[144] = x144;
    r[147] = x147;
    r[151] = x151;
    r[170] = x170;
    r[172] = x172;
    r[173] = x173;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 185] = r.first_chunk_mut().unwrap();
    let x152 = less(r[87], r[76], r[151]);
    let x153 = less(x152, r[77], r[144]);
    let x154 = mul(x153, r[98]);
    let x156 = more(r[0], r[155], r[151]);
    let x158 = more(x156, r[157], r[147]);
    let x160 = mul(x158, r[159]);
    let x162 = more(r[2], r[161], x154);
    let x164 = mul(x162, r[163]);
    let x165 = mul(r[51], r[151]);
    let x166 = more(x165, r[55], r[144]);
    let x168 = less(x166, r[167], x154);
    let x169 = mul(x168, r[61]);
    let x174 = add(r[151], x160);
    let x176 = mul(x174, r[175]);
    let x177 = sub(x176, r[0]);
    let x179 = mul(r[142], r[178]);
    let x180 = sub(x179, r[1]);
    let x181 = add(x154, x164);
    let x183 = mul(x181, r[182]);
    let x184 = sub(x183, r[2]);
    r[169] = x169;
    r[177] = x177;
    r[180] = x180;
    r[184] = x184;
}
