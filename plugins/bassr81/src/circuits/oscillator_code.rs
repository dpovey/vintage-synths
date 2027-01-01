//! Made by `the_code_is_that_of_the_circuits` in `tests.rs`: change `oscillator.rs` instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x386d96100ff3ea2,
    order: &[(4, 4), (1, 1), (7, 7), (9, 9), (6, 6), (2, 2), (0, 0), (3, 3), (5, 5), (8, 8), (10, 10)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x109 = mul(r[108], r[86]);
    let x114 = more(r[32], r[113], r[32]);
    let x118 = mul(r[117], r[33]);
    let x123 = mul(r[122], r[33]);
    let x129 = mul(r[126], x114);
    let x135 = mul(r[131], x114);
    let x140 = mul(r[139], r[85]);
    let x29 = sub(r[87], r[85]);
    r[29] = x29;
    r[109] = x109;
    r[114] = x114;
    r[118] = x118;
    r[123] = x123;
    r[129] = x129;
    r[135] = x135;
    r[140] = x140;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x51 = add(r[44], r[12]);
    let x52 = add(r[33], r[20]);
    let x53 = sub(r[13], r[12]);
    let x57 = sub(x52, r[21]);
    let x60 = add(r[59], r[8]);
    let x61 = sub(r[34], r[16]);
    let x63 = mul(r[8], r[62]);
    let x64 = add(x60, x63);
    let x65 = add(r[8], x63);
    let x67 = add(r[66], x63);
    let x69 = mul(r[16], r[68]);
    let x70 = sub(x61, x69);
    let x71 = add(r[49], r[9]);
    let x72 = sub(r[8], r[9]);
    let x73 = sub(r[9], x65);
    let x74 = sub(r[16], r[17]);
    let x75 = add(x70, r[17]);
    let x77 = mul(r[9], r[76]);
    let x78 = add(x71, x77);
    let x79 = sub(x72, x77);
    let x80 = add(x67, x77);
    let x82 = mul(r[17], r[81]);
    let x83 = sub(x74, x82);
    let x84 = add(x69, x82);
    let x91 = sub(x51, r[90]);
    let x98 = sub(x78, r[97]);
    let x110 = sub(x83, r[109]);
    let x116 = add(x91, r[115]);
    let x119 = add(x57, r[118]);
    let x121 = add(x80, r[120]);
    let x124 = add(x84, r[123]);
    let x38 = sub(x116, r[127]);
    let x130 = sub(x119, r[129]);
    let x134 = sub(x98, r[133]);
    let x136 = sub(x110, r[135]);
    let x137 = less(x130, x53, r[87]);
    let x138 = more(x137, r[13], r[85]);
    let x141 = sub(x75, r[140]);
    let x142 = inverse(x38);
    let x143 = mul(r[132], x142);
    let x39 = less(x134, x143, r[128]);
    let x145 = more(x79, x143, r[144]);
    let x146 = more(x136, x143, x138);
    let x148 = mul(r[147], x142);
    let x149 = less(x77, x148, r[128]);
    let x151 = less(x121, x148, r[150]);
    let x152 = less(x124, x148, x138);
    let x153 = inverse(x39);
    let x154 = mul(x149, x153);
    let x40 = more(x151, x154, x145);
    let x155 = more(x63, x154, r[8]);
    let x156 = more(x152, x154, x146);
    let x157 = mul(r[9], x153);
    let x158 = more(x73, x157, x145);
    let x159 = less(x64, x157, r[8]);
    let x160 = more(x141, x157, x146);
    let x161 = inverse(x40);
    let x162 = mul(x158, x161);
    let x41 = more(x159, x162, x155);
    let x163 = less(x160, x162, x156);
    let x164 = inverse(x41);
    let x165 = mul(x163, x164);
    let x166 = more(x156, x155, x165);
    let x167 = mul(x166, x161);
    let x168 = less(x146, x145, x167);
    let x169 = more(x168, r[8], x165);
    let x170 = mul(x169, x153);
    let x171 = more(x138, r[128], x170);
    let x173 = less(x171, r[172], x167);
    let x174 = mul(x173, x142);
    let x28 = sub(r[87], x174);
    let x24 = sub(x165, x167);
    let x25 = sub(x170, x167);
    r[24] = x24;
    r[25] = x25;
    r[28] = x28;
    r[38] = x38;
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
    r[165] = x165;
    r[167] = x167;
    r[170] = x170;
    r[174] = x174;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x175 = less(r[114], r[103], r[174]);
    let x176 = less(x175, r[104], r[170]);
    let x177 = mul(x176, r[125]);
    let x179 = more(r[33], r[178], r[174]);
    let x181 = more(x179, r[180], r[167]);
    let x183 = mul(x181, r[182]);
    let x185 = more(r[32], r[184], x177);
    let x187 = mul(x185, r[186]);
    let x188 = mul(r[42], r[174]);
    let x189 = more(x188, r[47], r[170]);
    let x191 = less(x189, r[190], x177);
    let x192 = mul(x191, r[88]);
    let x193 = add(x177, x187);
    let x195 = mul(x193, r[194]);
    let x35 = sub(x195, r[32]);
    let x196 = add(r[174], x183);
    let x198 = mul(x196, r[197]);
    let x36 = sub(x198, r[33]);
    let x200 = mul(r[165], r[199]);
    let x37 = sub(x200, r[34]);
    r[35] = x35;
    r[36] = x36;
    r[37] = x37;
    r[192] = x192;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x44 = add(r[43], r[42]);
    let x46 = add(r[45], r[42]);
    let x49 = add(r[48], r[47]);
    let x50 = add(x46, r[47]);
    let x88 = inverse(x50);
    let x89 = mul(r[42], x88);
    let x90 = mul(x89, r[42]);
    let x92 = mul(x89, r[47]);
    let x94 = mul(x89, r[93]);
    let x95 = mul(r[47], x88);
    let x96 = mul(x95, r[42]);
    let x97 = mul(x95, r[47]);
    let x100 = mul(x95, r[99]);
    let x102 = mul(r[101], x88);
    let x103 = mul(x102, r[42]);
    let x104 = mul(x102, r[47]);
    let x107 = less(r[105], x102, r[106]);
    let x112 = add(x107, r[111]);
    let x125 = inverse(x112);
    let x126 = mul(x94, x125);
    let x127 = mul(x126, x103);
    let x128 = more(x92, x126, x104);
    let x131 = mul(x100, x125);
    let x132 = more(x96, x131, x103);
    let x133 = mul(x131, x104);
    r[44] = x44;
    r[49] = x49;
    r[88] = x88;
    r[90] = x90;
    r[97] = x97;
    r[103] = x103;
    r[104] = x104;
    r[125] = x125;
    r[126] = x126;
    r[127] = x127;
    r[128] = x128;
    r[131] = x131;
    r[132] = x132;
    r[133] = x133;
}
