//! Made from `../tones.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x6dd92140d4e8f93d,
    order: &[(7, 6), (1, 1), (2, 2), (3, 4), (4, 3), (10, 10), (9, 9), (0, 0), (8, 7), (6, 8), (5, 5)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 149] = r.first_chunk_mut().unwrap();
    let x29 = sub(r[17], r[19]);
    let x30 = add(x29, r[20]);
    let x31 = sub(r[21], r[20]);
    let x49 = more(r[16], r[48], r[46]);
    let x51 = less(r[16], r[50], r[47]);
    let x53 = more(x51, r[52], x49);
    let x57 = mul(r[56], x53);
    let x62 = more(x31, r[61], r[21]);
    let x72 = mul(r[65], x62);
    let x75 = mul(r[74], r[45]);
    let x78 = less(r[18], r[77], r[45]);
    let x80 = mul(r[79], x78);
    let x86 = mul(r[83], x78);
    r[30] = x30;
    r[49] = x49;
    r[53] = x53;
    r[57] = x57;
    r[62] = x62;
    r[72] = x72;
    r[75] = x75;
    r[78] = x78;
    r[80] = x80;
    r[86] = x86;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 149] = r.first_chunk_mut().unwrap();
    let x33 = add(r[32], r[4]);
    let x34 = sub(r[30], r[8]);
    let x36 = mul(r[4], r[35]);
    let x38 = add(r[37], x36);
    let x40 = mul(r[8], r[39]);
    let x41 = add(r[17], x40);
    let x55 = add(x38, r[54]);
    let x58 = add(x41, r[57]);
    let x73 = sub(x34, r[72]);
    let x76 = sub(x73, r[75]);
    let x81 = add(x58, r[80]);
    let x87 = sub(x76, r[86]);
    let x28 = less(x55, r[90], x33);
    let x91 = more(x81, r[90], x87);
    let x92 = inverse(x28);
    let x93 = mul(x91, x92);
    let x12 = sub(r[125], x93);
    r[12] = x12;
    r[28] = x28;
    r[33] = x33;
    r[87] = x87;
    r[93] = x93;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 149] = r.first_chunk_mut().unwrap();
    let x94 = more(r[87], r[33], r[93]);
    let x95 = mul(x94, r[88]);
    let x97 = less(r[78], r[96], x95);
    let x99 = mul(x97, r[98]);
    let x101 = less(r[62], r[100], x99);
    let x103 = less(x101, r[102], x95);
    let x104 = mul(x103, r[63]);
    let x106 = more(r[21], r[105], x104);
    let x108 = mul(x106, r[107]);
    let x110 = more(r[53], r[109], r[93]);
    let x112 = mul(x110, r[111]);
    let x114 = more(r[49], r[113], x112);
    let x116 = less(x114, r[115], r[93]);
    let x118 = mul(x116, r[117]);
    let x120 = mul(r[119], x99);
    let x122 = more(x120, r[121], x95);
    let x124 = mul(x122, r[123]);
    let x126 = add(x118, x112);
    let x128 = mul(x126, r[127]);
    let x129 = add(x128, r[16]);
    let x22 = sub(r[130], x129);
    let x131 = sub(r[93], x124);
    let x133 = mul(x131, r[132]);
    let x23 = sub(x133, r[17]);
    let x135 = mul(x95, r[134]);
    let x24 = sub(x135, r[18]);
    let x136 = add(r[45], x124);
    let x138 = mul(x136, r[137]);
    let x25 = sub(x138, r[19]);
    let x139 = add(x124, x104);
    let x141 = mul(x139, r[140]);
    let x142 = add(x141, r[20]);
    let x26 = sub(r[143], x142);
    let x144 = add(x104, x108);
    let x146 = mul(x144, r[145]);
    let x27 = sub(x146, r[21]);
    let x148 = sub(r[147], x108);
    r[22] = x22;
    r[23] = x23;
    r[24] = x24;
    r[25] = x25;
    r[26] = x26;
    r[27] = x27;
    r[112] = x112;
    r[148] = x148;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 149] = r.first_chunk_mut().unwrap();
    let x44 = add(r[43], r[42]);
    let x60 = add(x44, r[59]);
    let x63 = inverse(x60);
    let x65 = mul(r[64], x63);
    let x68 = less(r[66], x65, r[67]);
    let x71 = less(r[69], x65, r[70]);
    let x83 = mul(x68, r[82]);
    let x85 = less(x71, x83, r[84]);
    let x88 = inverse(x85);
    let x90 = mul(r[89], x88);
    r[63] = x63;
    r[65] = x65;
    r[83] = x83;
    r[88] = x88;
    r[90] = x90;
}
