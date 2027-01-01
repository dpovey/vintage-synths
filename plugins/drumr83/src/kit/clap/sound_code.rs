//! Made from `clap.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xd50996b333939155,
    order: &[(0, 0), (6, 5), (8, 7), (7, 8), (10, 15), (9, 9), (2, 2), (1, 1), (3, 3), (4, 4), (5, 6), (11, 11), (12, 12), (15, 10), (13, 13), (14, 14)],
    lists: [sample, round, end, |_| {}],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 134] = r.first_chunk_mut().unwrap();
    let x7 = add(r[0], r[1]);
    let x49 = less(x7, r[48], r[45]);
    let x51 = mul(r[50], r[47]);
    let x54 = more(r[0], r[53], x49);
    let x56 = less(r[4], r[55], x54);
    let x58 = more(r[5], r[57], x56);
    let x62 = mul(r[61], x58);
    let x81 = mul(x54, r[80]);
    let x83 = more(x49, r[82], x81);
    let x85 = mul(x83, r[84]);
    let x87 = less(r[3], r[86], r[46]);
    let x89 = mul(x87, r[88]);
    let x91 = mul(r[90], x89);
    let x98 = less(r[2], r[97], x81);
    let x100 = mul(x98, r[99]);
    let x102 = mul(r[101], x100);
    let x104 = mul(x102, r[103]);
    let x107 = mul(x85, r[106]);
    let x108 = sub(x107, r[0]);
    let x109 = add(x85, x81);
    let x111 = mul(x109, r[110]);
    let x112 = sub(x111, r[1]);
    let x113 = add(x81, x104);
    let x115 = mul(x113, r[114]);
    let x116 = add(x115, r[2]);
    let x118 = sub(r[117], x116);
    let x120 = mul(x89, r[119]);
    let x121 = sub(x120, r[3]);
    let x133 = sub(r[132], x100);
    r[51] = x51;
    r[56] = x56;
    r[58] = x58;
    r[62] = x62;
    r[81] = x81;
    r[91] = x91;
    r[108] = x108;
    r[112] = x112;
    r[118] = x118;
    r[121] = x121;
    r[133] = x133;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 134] = r.first_chunk_mut().unwrap();
    let x17 = mul(r[11], r[16]);
    let x19 = add(r[18], x17);
    let x23 = mul(r[12], r[22]);
    let x24 = sub(r[6], x23);
    let x30 = sub(r[11], r[27]);
    let x32 = add(r[31], r[27]);
    let x34 = sub(r[28], r[12]);
    let x36 = mul(r[27], r[35]);
    let x37 = add(x19, x36);
    let x38 = sub(x30, x36);
    let x39 = add(x32, x36);
    let x41 = mul(r[28], r[40]);
    let x42 = sub(x24, x41);
    let x43 = add(x34, x41);
    let x52 = sub(x42, r[51]);
    let x60 = add(x39, r[59]);
    let x63 = sub(x43, r[62]);
    let x64 = inverse(x60);
    let x65 = mul(x36, x64);
    let x66 = more(x37, x65, x38);
    let x67 = more(x52, x65, x63);
    let x68 = inverse(x66);
    let x69 = mul(x67, x68);
    let x70 = less(x63, x38, x69);
    let x71 = mul(x70, x64);
    let x105 = sub(x69, x71);
    r[17] = x17;
    r[23] = x23;
    r[60] = x60;
    r[66] = x66;
    r[69] = x69;
    r[71] = x71;
    r[105] = x105;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 134] = r.first_chunk_mut().unwrap();
    let x15 = sub(r[12], r[3]);
    let x20 = add(r[11], r[17]);
    let x25 = add(x15, r[23]);
    let x29 = sub(r[27], x20);
    let x33 = sub(x25, r[28]);
    let x73 = less(r[58], r[72], r[71]);
    let x75 = mul(x73, r[74]);
    let x77 = more(r[56], r[76], x75);
    let x79 = mul(x77, r[78]);
    let x92 = sub(x33, r[91]);
    let x93 = more(x92, r[27], r[71]);
    let x94 = less(x93, x29, r[69]);
    let x96 = mul(x94, r[95]);
    let x122 = sub(x79, r[81]);
    let x124 = mul(x122, r[123]);
    let x125 = sub(x124, r[4]);
    let x127 = mul(x75, r[126]);
    let x128 = sub(x127, r[5]);
    let x130 = mul(r[69], r[129]);
    let x131 = sub(x130, r[6]);
    r[96] = x96;
    r[125] = x125;
    r[128] = x128;
    r[131] = x131;
}
