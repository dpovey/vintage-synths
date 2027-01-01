//! Made from `../gates.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x2274b93bb74d9eeb,
    order: &[(1, 1), (2, 2), (0, 0), (8, 8), (3, 3), (4, 4), (6, 6), (7, 7), (5, 5), (10, 10), (9, 9), (11, 11)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 156] = r.first_chunk_mut().unwrap();
    let x62 = mul(r[61], r[58]);
    let x65 = mul(r[64], r[59]);
    let x68 = mul(r[67], r[57]);
    let x71 = mul(r[70], r[57]);
    let x74 = mul(r[73], r[60]);
    let x77 = mul(r[76], r[60]);
    r[62] = x62;
    r[65] = x65;
    r[68] = x68;
    r[71] = x71;
    r[74] = x74;
    r[77] = x77;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 156] = r.first_chunk_mut().unwrap();
    let x8 = add(r[7], r[5]);
    let x10 = add(r[9], r[5]);
    let x11 = sub(r[6], r[0]);
    let x16 = add(r[15], r[13]);
    let x18 = add(r[17], r[13]);
    let x19 = sub(r[14], r[1]);
    let x24 = mul(r[21], r[23]);
    let x26 = add(r[25], x24);
    let x28 = mul(r[22], r[27]);
    let x32 = sub(r[21], r[30]);
    let x34 = add(r[33], r[30]);
    let x35 = sub(r[31], r[22]);
    let x36 = add(x26, r[30]);
    let x37 = sub(x32, r[30]);
    let x38 = add(x34, r[30]);
    let x39 = add(x28, r[31]);
    let x40 = add(x35, r[31]);
    let x44 = add(x38, r[42]);
    let x46 = add(r[45], r[42]);
    let x47 = sub(x40, r[43]);
    let x48 = add(r[2], r[43]);
    let x52 = add(x44, r[50]);
    let x54 = add(r[53], r[50]);
    let x55 = sub(x47, r[51]);
    let x56 = add(r[3], r[51]);
    let x63 = sub(x11, r[62]);
    let x66 = sub(x19, r[65]);
    let x69 = add(x39, r[68]);
    let x72 = sub(x55, r[71]);
    let x75 = sub(x48, r[74]);
    let x78 = sub(x56, r[77]);
    let x79 = inverse(x10);
    let x80 = mul(r[5], x79);
    let x81 = less(x8, x80, r[5]);
    let x82 = less(r[6], x80, x63);
    let x83 = inverse(x81);
    let x85 = mul(r[84], x83);
    let x87 = less(x36, x85, r[86]);
    let x88 = less(x69, x85, x82);
    let x89 = inverse(x18);
    let x90 = mul(r[13], x89);
    let x91 = less(x16, x90, r[13]);
    let x92 = less(r[14], x90, x66);
    let x93 = inverse(x91);
    let x95 = mul(r[94], x93);
    let x97 = less(x87, x95, r[96]);
    let x98 = less(x88, x95, x92);
    let x99 = inverse(x97);
    let x100 = mul(x37, x99);
    let x101 = more(x52, x100, r[30]);
    let x102 = more(x72, x100, x98);
    let x103 = inverse(x46);
    let x104 = mul(r[42], x103);
    let x105 = less(x101, x104, r[42]);
    let x106 = more(x102, x104, x75);
    let x107 = inverse(x105);
    let x108 = mul(r[50], x107);
    let x109 = less(x54, x108, r[50]);
    let x110 = more(x78, x108, x106);
    let x111 = inverse(x109);
    let x112 = mul(x110, x111);
    let x113 = more(x106, r[50], x112);
    let x114 = mul(x113, x107);
    let x115 = more(x75, r[42], x114);
    let x116 = mul(x115, x103);
    let x117 = less(x98, r[30], x114);
    let x118 = mul(x117, x99);
    let x120 = less(x92, r[119], x118);
    let x121 = mul(x120, x93);
    let x122 = less(x66, r[13], x121);
    let x123 = mul(x122, x89);
    let x125 = less(x82, r[124], x118);
    let x126 = mul(x125, x83);
    let x127 = less(x63, r[5], x126);
    let x128 = mul(x127, x79);
    let x129 = add(x126, x128);
    let x131 = sub(r[130], x129);
    let x132 = add(x121, x123);
    let x134 = sub(r[133], x132);
    let x136 = sub(r[135], x118);
    let x137 = add(x118, x114);
    let x139 = sub(r[138], x137);
    let x140 = sub(x114, x116);
    let x141 = sub(x114, x112);
    r[10] = x10;
    r[18] = x18;
    r[46] = x46;
    r[81] = x81;
    r[91] = x91;
    r[97] = x97;
    r[105] = x105;
    r[109] = x109;
    r[112] = x112;
    r[116] = x116;
    r[123] = x123;
    r[128] = x128;
    r[131] = x131;
    r[134] = x134;
    r[136] = x136;
    r[139] = x139;
    r[140] = x140;
    r[141] = x141;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 156] = r.first_chunk_mut().unwrap();
    let x142 = sub(r[58], r[128]);
    let x144 = mul(x142, r[143]);
    let x145 = sub(x144, r[0]);
    let x146 = sub(r[59], r[123]);
    let x148 = mul(x146, r[147]);
    let x149 = sub(x148, r[1]);
    let x151 = mul(r[116], r[150]);
    let x152 = sub(x151, r[2]);
    let x154 = mul(r[112], r[153]);
    let x155 = sub(x154, r[3]);
    r[145] = x145;
    r[149] = x149;
    r[152] = x152;
    r[155] = x155;
}
