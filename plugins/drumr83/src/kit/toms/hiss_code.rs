//! Made from `toms.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Shape, Side, Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x9d5e8c833c208b49,
    order: &[(0, 0), (7, 6), (10, 15), (1, 1), (3, 3), (4, 4), (5, 5), (6, 7), (8, 8), (2, 2), (15, 10), (9, 9), (11, 11), (13, 13), (12, 12), (14, 14)],
    lists: [sample, round, end, moved],
    shape: SHAPE,
    play: |s| s.play(SHAPE, sample, round, end),
};
const SHAPE: Shape = Shape { registers: 0, bunches: 0, kinds: [0; 3], side: Side { slope: 0, rest: 0, solved: 0, now: 0, next: 0, divisors: 0, end: 0 }, outputs: 0 };

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 191] = r.first_chunk_mut().unwrap();
    let x51 = add(r[32], r[33]);
    let x52 = sub(r[34], r[33]);
    let x107 = less(x51, r[106], r[103]);
    let x109 = mul(r[108], r[105]);
    let x112 = less(x52, r[111], x107);
    let x114 = more(r[34], r[113], x112);
    let x116 = less(r[35], r[115], x114);
    let x119 = mul(r[118], x116);
    let x155 = mul(x114, r[154]);
    let x157 = more(x112, r[156], x155);
    let x159 = mul(x157, r[158]);
    let x161 = less(x107, r[160], x159);
    let x163 = mul(x161, r[162]);
    let x165 = mul(r[164], x155);
    let x175 = mul(x163, r[174]);
    let x39 = sub(x175, r[32]);
    let x176 = sub(x163, x159);
    let x178 = mul(x176, r[177]);
    let x40 = sub(x178, r[33]);
    let x179 = add(x159, x155);
    let x181 = mul(x179, r[180]);
    let x41 = sub(x181, r[34]);
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
    r[109] = x109;
    r[116] = x116;
    r[119] = x119;
    r[155] = x155;
    r[165] = x165;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 191] = r.first_chunk_mut().unwrap();
    let x47 = add(r[53], r[8]);
    let x54 = add(r[36], r[16]);
    let x55 = sub(r[37], r[17]);
    let x57 = mul(r[9], r[56]);
    let x59 = add(r[58], x57);
    let x61 = mul(r[17], r[60]);
    let x62 = sub(r[9], r[10]);
    let x64 = add(r[63], r[10]);
    let x65 = add(x55, r[18]);
    let x67 = mul(r[10], r[66]);
    let x68 = add(x59, x67);
    let x69 = sub(x62, x67);
    let x70 = add(x64, x67);
    let x72 = mul(r[18], r[71]);
    let x73 = add(x61, x72);
    let x74 = add(x65, x72);
    let x78 = mul(r[11], r[77]);
    let x80 = add(r[79], x78);
    let x84 = mul(r[19], r[83]);
    let x85 = sub(r[38], x84);
    let x88 = sub(r[11], r[12]);
    let x90 = add(r[89], r[12]);
    let x92 = sub(r[20], r[19]);
    let x94 = mul(r[12], r[93]);
    let x95 = add(x80, x94);
    let x96 = sub(x88, x94);
    let x97 = add(x90, x94);
    let x99 = mul(r[20], r[98]);
    let x100 = sub(x85, x99);
    let x101 = add(x92, x99);
    let x110 = add(x73, r[109]);
    let x46 = add(x97, r[117]);
    let x120 = add(x101, r[119]);
    let x121 = more(x54, r[8], r[104]);
    let x122 = inverse(x46);
    let x123 = mul(x94, x122);
    let x48 = more(x95, x123, x96);
    let x124 = more(x100, x123, x120);
    let x125 = inverse(x47);
    let x127 = mul(r[126], x125);
    let x129 = less(x70, x127, r[128]);
    let x130 = less(x74, x127, x121);
    let x131 = inverse(x48);
    let x133 = mul(r[132], x131);
    let x49 = less(x129, x133, r[134]);
    let x135 = less(x130, x133, x124);
    let x136 = inverse(x49);
    let x137 = mul(x67, x136);
    let x50 = more(x68, x137, x69);
    let x138 = less(x110, x137, x135);
    let x139 = inverse(x50);
    let x140 = mul(x138, x139);
    let x141 = more(x135, x69, x140);
    let x142 = mul(x141, x136);
    let x144 = less(x124, r[143], x142);
    let x27 = mul(x144, x131);
    let x146 = less(x121, r[145], x142);
    let x147 = mul(x146, x125);
    let x148 = less(x120, x96, x27);
    let x149 = mul(x148, x122);
    let x24 = sub(r[104], x147);
    let x25 = sub(r[171], x140);
    let x172 = add(x140, x142);
    let x26 = sub(r[173], x172);
    let x28 = sub(x27, x149);
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[28] = x28;
    r[46] = x46;
    r[47] = x47;
    r[48] = x48;
    r[49] = x49;
    r[50] = x50;
    r[78] = x78;
    r[84] = x84;
    r[142] = x142;
    r[147] = x147;
    r[149] = x149;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 191] = r.first_chunk_mut().unwrap();
    let x81 = add(r[11], r[78]);
    let x86 = add(r[19], r[84]);
    let x87 = sub(r[12], x81);
    let x91 = sub(x86, r[20]);
    let x151 = more(r[116], r[150], r[149]);
    let x153 = mul(x151, r[152]);
    let x166 = add(x91, r[165]);
    let x167 = more(x166, r[12], r[149]);
    let x168 = less(x167, x87, r[27]);
    let x170 = mul(x168, r[169]);
    let x182 = sub(x153, r[155]);
    let x184 = mul(x182, r[183]);
    let x42 = sub(x184, r[35]);
    let x186 = mul(r[147], r[185]);
    let x43 = sub(x186, r[36]);
    let x188 = mul(r[142], r[187]);
    let x44 = sub(x188, r[37]);
    let x190 = mul(r[27], r[189]);
    let x45 = sub(x190, r[38]);
    r[42] = x42;
    r[43] = x43;
    r[44] = x44;
    r[45] = x45;
    r[170] = x170;
}

fn moved(_: &mut [[f64; 1]]) {}
