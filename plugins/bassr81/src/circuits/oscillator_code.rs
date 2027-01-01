//! Made by `the_code_is_that_of_the_circuits` in `tests.rs`: change `oscillator.rs` instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xb6bae043fa2db9cd,
    order: &[(8, 8), (1, 1), (10, 10), (5, 5), (9, 9), (2, 2), (0, 0), (3, 3), (4, 4), (6, 6), (7, 7)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 0, bunches: 0, kinds: [0; 3], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 0, divisors: 0, end: 0 }, outputs: 0 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x109 = mul(r[108], r[86]);
    let x114 = more(r[34], r[113], r[34]);
    let x118 = mul(r[117], r[32]);
    let x123 = mul(r[122], r[32]);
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
    let x43 = add(r[42], r[12]);
    let x44 = add(r[32], r[20]);
    let x45 = sub(r[13], r[12]);
    let x49 = sub(x44, r[21]);
    let x52 = add(r[51], r[8]);
    let x53 = sub(r[33], r[16]);
    let x55 = mul(r[8], r[54]);
    let x56 = add(x52, x55);
    let x57 = add(r[8], x55);
    let x59 = add(r[58], x55);
    let x61 = mul(r[16], r[60]);
    let x62 = sub(x53, x61);
    let x64 = add(r[63], r[9]);
    let x65 = sub(r[8], r[9]);
    let x66 = sub(r[9], x57);
    let x67 = sub(r[16], r[17]);
    let x68 = add(x62, r[17]);
    let x70 = mul(r[9], r[69]);
    let x71 = add(x64, x70);
    let x72 = sub(x65, x70);
    let x73 = add(x59, x70);
    let x75 = mul(r[17], r[74]);
    let x76 = sub(x67, x75);
    let x77 = add(x61, x75);
    let x79 = add(x43, r[78]);
    let x83 = add(x71, r[82]);
    let x91 = sub(x79, r[90]);
    let x98 = sub(x83, r[97]);
    let x110 = sub(x76, r[109]);
    let x116 = add(x91, r[115]);
    let x119 = add(x49, r[118]);
    let x121 = add(x73, r[120]);
    let x124 = add(x77, r[123]);
    let x38 = sub(x116, r[127]);
    let x130 = sub(x119, r[129]);
    let x134 = sub(x98, r[133]);
    let x136 = sub(x110, r[135]);
    let x137 = less(x130, x45, r[87]);
    let x138 = more(x137, r[13], r[85]);
    let x141 = sub(x68, r[140]);
    let x142 = inverse(x38);
    let x144 = mul(r[143], x142);
    let x39 = less(x121, x144, r[145]);
    let x146 = less(x70, x144, r[128]);
    let x147 = less(x124, x144, x138);
    let x148 = mul(r[132], x142);
    let x150 = more(x72, x148, r[149]);
    let x151 = less(x134, x148, r[128]);
    let x152 = more(x136, x148, x138);
    let x153 = inverse(x39);
    let x154 = mul(x150, x153);
    let x40 = more(x151, x154, x146);
    let x155 = less(r[8], x154, x55);
    let x156 = less(x152, x154, x147);
    let x157 = mul(x66, x153);
    let x158 = less(r[9], x157, x146);
    let x159 = more(x56, x157, x55);
    let x160 = less(x141, x157, x147);
    let x161 = inverse(x40);
    let x162 = mul(x158, x161);
    let x41 = less(x159, x162, x155);
    let x163 = more(x160, x162, x156);
    let x164 = inverse(x41);
    let x165 = mul(x163, x164);
    let x166 = more(x156, x155, x165);
    let x167 = mul(x166, x161);
    let x168 = more(x147, x146, x167);
    let x169 = more(x168, x55, x165);
    let x170 = mul(x169, x153);
    let x172 = less(x138, r[171], x170);
    let x173 = more(x172, r[128], x167);
    let x174 = mul(x173, x142);
    let x28 = sub(r[87], x174);
    let x24 = sub(x165, x170);
    let x25 = sub(x167, x170);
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
    let x176 = less(x175, r[104], r[167]);
    let x177 = mul(x176, r[125]);
    let x179 = more(r[32], r[178], r[174]);
    let x181 = more(x179, r[180], r[170]);
    let x183 = mul(x181, r[182]);
    let x185 = more(r[34], r[184], x177);
    let x187 = mul(x185, r[186]);
    let x188 = mul(r[78], r[174]);
    let x189 = more(x188, r[82], r[167]);
    let x191 = less(x189, r[190], x177);
    let x192 = mul(x191, r[88]);
    let x193 = add(r[174], x183);
    let x195 = mul(x193, r[194]);
    let x35 = sub(x195, r[32]);
    let x197 = mul(r[165], r[196]);
    let x36 = sub(x197, r[33]);
    let x198 = add(x177, x187);
    let x200 = mul(x198, r[199]);
    let x37 = sub(x200, r[34]);
    r[35] = x35;
    r[36] = x36;
    r[37] = x37;
    r[192] = x192;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 201] = r.first_chunk_mut().unwrap();
    let x81 = add(r[80], r[78]);
    let x84 = add(x81, r[82]);
    let x88 = inverse(x84);
    let x89 = mul(r[78], x88);
    let x90 = mul(x89, r[78]);
    let x92 = mul(x89, r[82]);
    let x94 = mul(x89, r[93]);
    let x95 = mul(r[82], x88);
    let x96 = mul(x95, r[78]);
    let x97 = mul(x95, r[82]);
    let x100 = mul(x95, r[99]);
    let x102 = mul(r[101], x88);
    let x103 = mul(x102, r[78]);
    let x104 = mul(x102, r[82]);
    let x107 = less(r[105], x102, r[106]);
    let x112 = add(x107, r[111]);
    let x125 = inverse(x112);
    let x126 = mul(x94, x125);
    let x127 = mul(x126, x103);
    let x128 = more(x92, x126, x104);
    let x131 = mul(x100, x125);
    let x132 = more(x96, x131, x103);
    let x133 = mul(x131, x104);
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
