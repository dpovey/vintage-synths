//! Made from `percussion.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xb2daeeef831f01e9,
    order: &[(6, 0), (7, 3), (5, 5), (0, 6), (8, 8), (1, 1), (3, 2), (4, 4), (2, 7)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 164] = r.first_chunk_mut().unwrap();
    let x44 = add(r[32], r[33]);
    let x45 = sub(r[34], r[32]);
    let x46 = add(r[33], r[35]);
    let x70 = mul(r[69], r[35]);
    let x73 = less(r[36], r[72], r[59]);
    let x77 = mul(r[76], x73);
    let x80 = mul(r[79], r[60]);
    let x83 = mul(r[82], r[60]);
    let x121 = less(r[35], r[120], r[60]);
    r[44] = x44;
    r[45] = x45;
    r[46] = x46;
    r[70] = x70;
    r[73] = x73;
    r[77] = x77;
    r[80] = x80;
    r[83] = x83;
    r[121] = x121;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 164] = r.first_chunk_mut().unwrap();
    let x47 = add(r[46], r[16]);
    let x48 = add(r[45], r[16]);
    let x50 = add(r[49], r[12]);
    let x52 = sub(r[51], r[12]);
    let x54 = sub(r[53], r[12]);
    let x56 = add(r[55], r[12]);
    let x57 = sub(r[44], r[20]);
    let x58 = add(x48, r[20]);
    let x62 = add(x50, r[61]);
    let x64 = add(x52, r[63]);
    let x66 = add(r[8], r[65]);
    let x68 = add(x66, r[67]);
    let x71 = add(x47, r[70]);
    let x75 = add(x68, r[74]);
    let x78 = add(x71, r[77]);
    let x81 = sub(x57, r[80]);
    let x84 = add(x78, r[83]);
    let x86 = mul(x62, r[85]);
    let x88 = less(x64, x86, r[87]);
    let x90 = less(r[89], x86, x75);
    let x91 = more(x81, x86, x84);
    let x93 = mul(x54, r[92]);
    let x42 = less(x56, x93, r[94]);
    let x95 = more(r[8], x93, x75);
    let x96 = more(x58, x93, x84);
    let x97 = inverse(x42);
    let x98 = mul(x88, x97);
    let x43 = more(x90, x98, x95);
    let x99 = less(x91, x98, x96);
    let x100 = inverse(x43);
    let x24 = mul(x99, x100);
    let x101 = more(x96, x95, x24);
    let x102 = mul(x101, x97);
    let x104 = more(x84, r[103], x102);
    let x105 = more(x104, x75, x24);
    let x107 = mul(x105, r[106]);
    let x144 = add(x107, x102);
    let x28 = sub(r[145], x144);
    r[24] = x24;
    r[28] = x28;
    r[42] = x42;
    r[43] = x43;
    r[102] = x102;
    r[107] = x107;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 164] = r.first_chunk_mut().unwrap();
    let x109 = more(r[73], r[108], r[107]);
    let x111 = less(x109, r[110], r[102]);
    let x113 = less(x111, r[112], r[24]);
    let x115 = mul(x113, r[114]);
    let x117 = less(r[59], r[116], x115);
    let x119 = mul(x117, r[118]);
    let x123 = more(r[121], r[122], r[107]);
    let x125 = less(x123, r[124], r[102]);
    let x127 = less(x125, r[126], r[24]);
    let x129 = mul(x127, r[128]);
    let x131 = mul(r[130], r[107]);
    let x133 = less(x131, r[132], r[102]);
    let x135 = less(x133, r[134], r[24]);
    let x137 = mul(x135, r[136]);
    let x146 = add(r[107], r[102]);
    let x148 = mul(x146, r[147]);
    let x149 = add(x148, r[32]);
    let x37 = sub(r[150], x149);
    let x151 = add(r[107], x137);
    let x153 = mul(x151, r[152]);
    let x154 = add(x153, r[33]);
    let x38 = sub(r[155], x154);
    let x157 = mul(r[102], r[156]);
    let x39 = sub(x157, r[34]);
    let x158 = sub(x129, x137);
    let x160 = mul(x158, r[159]);
    let x40 = sub(x160, r[35]);
    let x162 = mul(x115, r[161]);
    let x41 = sub(x162, r[36]);
    let x163 = sub(x119, x137);
    r[37] = x37;
    r[38] = x38;
    r[39] = x39;
    r[40] = x40;
    r[41] = x41;
    r[163] = x163;
}

fn moved(_: &mut [[f64; 1]]) {}
