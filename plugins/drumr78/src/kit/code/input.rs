//! Made from `../amp.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xed38db085fef502f,
    order: &[(11, 1), (4, 3), (0, 0), (9, 9), (1, 11), (10, 10), (3, 4), (2, 2), (5, 5), (6, 7), (7, 6), (8, 8)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 151] = r.first_chunk_mut().unwrap();
    let x26 = add(r[16], r[17]);
    let x27 = add(r[17], r[19]);
    let x58 = less(r[18], r[57], r[48]);
    let x60 = mul(r[59], x58);
    let x63 = more(r[19], r[62], r[49]);
    let x65 = mul(r[64], x63);
    let x75 = more(r[16], r[68], r[51]);
    let x76 = less(x75, r[71], r[50]);
    let x83 = mul(r[79], x76);
    r[26] = x26;
    r[27] = x27;
    r[58] = x58;
    r[60] = x60;
    r[63] = x63;
    r[65] = x65;
    r[76] = x76;
    r[83] = x83;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 151] = r.first_chunk_mut().unwrap();
    let x32 = add(r[31], r[4]);
    let x34 = sub(r[33], r[4]);
    let x36 = add(r[35], r[4]);
    let x37 = sub(r[27], r[8]);
    let x39 = mul(r[4], r[38]);
    let x41 = add(r[40], x39);
    let x42 = add(r[4], x39);
    let x43 = add(x36, x39);
    let x45 = mul(r[8], r[44]);
    let x46 = add(r[26], x45);
    let x47 = add(r[8], x45);
    let x61 = sub(x37, r[60]);
    let x66 = add(x61, r[65]);
    let x82 = sub(x41, r[81]);
    let x84 = add(x46, r[83]);
    let x24 = less(x32, r[85], x82);
    let x87 = more(x34, r[86], x39);
    let x89 = more(x66, r[88], x84);
    let x91 = more(x42, r[90], x82);
    let x93 = more(x43, r[92], x39);
    let x95 = more(x47, r[94], x84);
    let x96 = inverse(x24);
    let x97 = mul(x91, x96);
    let x25 = more(x93, x97, x87);
    let x98 = more(x95, x97, x89);
    let x99 = inverse(x25);
    let x100 = mul(x98, x99);
    let x101 = less(x89, x87, x100);
    let x102 = mul(x101, x96);
    let x12 = sub(x102, x100);
    r[12] = x12;
    r[24] = x24;
    r[25] = x25;
    r[39] = x39;
    r[82] = x82;
    r[84] = x84;
    r[100] = x100;
    r[102] = x102;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 151] = r.first_chunk_mut().unwrap();
    let x103 = more(r[84], r[82], r[102]);
    let x104 = less(x103, r[39], r[100]);
    let x106 = mul(x104, r[105]);
    let x108 = less(r[76], r[107], r[102]);
    let x109 = mul(x108, r[77]);
    let x116 = less(r[63], r[115], x106);
    let x118 = mul(x116, r[117]);
    let x120 = more(r[49], r[119], x118);
    let x122 = mul(x120, r[121]);
    let x124 = more(r[58], r[123], x106);
    let x126 = mul(x124, r[125]);
    let x138 = sub(x109, r[102]);
    let x140 = mul(x138, r[139]);
    let x20 = sub(x140, r[16]);
    let x141 = add(x106, r[102]);
    let x143 = mul(x141, r[142]);
    let x144 = add(x143, r[17]);
    let x21 = sub(r[145], x144);
    let x147 = mul(x126, r[146]);
    let x22 = sub(x147, r[18]);
    let x148 = sub(x118, x106);
    let x150 = mul(x148, r[149]);
    let x23 = sub(x150, r[19]);
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[122] = x122;
}

fn moved(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 151] = r.first_chunk_mut().unwrap();
    let x30 = add(r[29], r[28]);
    let x54 = less(r[52], r[53], x30);
    let x56 = mul(r[55], x30);
    let x67 = inverse(x54);
    let x68 = mul(x56, x67);
    let x71 = more(r[69], x68, r[70]);
    let x74 = more(r[72], x68, r[73]);
    let x77 = inverse(x74);
    let x79 = mul(r[78], x77);
    let x81 = mul(x79, r[80]);
    r[68] = x68;
    r[71] = x71;
    r[77] = x77;
    r[79] = x79;
    r[81] = x81;
}
