//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x12e04322ff946712,
    order: &[(4, 4), (0, 0), (3, 5), (5, 6), (6, 3), (1, 1), (2, 2)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 75] = r.first_chunk_mut().unwrap();
    let x4 = add(r[2], r[3]);
    let x15 = mul(r[14], r[13]);
    let x18 = less(r[1], r[17], x4);
    let x20 = more(r[3], r[19], x18);
    let x24 = mul(r[23], x20);
    r[4] = x4;
    r[15] = x15;
    r[18] = x18;
    r[20] = x20;
    r[24] = x24;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 75] = r.first_chunk_mut().unwrap();
    let x9 = add(r[8], r[6]);
    let x11 = add(r[10], r[6]);
    let x12 = sub(r[7], r[0]);
    let x16 = sub(x12, r[15]);
    let x22 = add(x9, r[21]);
    let x25 = sub(r[24], r[7]);
    let x26 = inverse(x11);
    let x27 = mul(r[6], x26);
    let x28 = less(x22, x27, r[6]);
    let x29 = more(x25, x27, x16);
    let x30 = inverse(x28);
    let x31 = mul(x29, x30);
    let x32 = more(x16, r[6], x31);
    let x33 = mul(x32, x26);
    let x56 = sub(x31, x33);
    r[11] = x11;
    r[28] = x28;
    r[31] = x31;
    r[33] = x33;
    r[56] = x56;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 75] = r.first_chunk_mut().unwrap();
    let x35 = more(r[20], r[34], r[31]);
    let x37 = mul(x35, r[36]);
    let x39 = less(r[18], r[38], r[31]);
    let x41 = more(x39, r[40], x37);
    let x43 = mul(x41, r[42]);
    let x45 = less(r[4], r[44], r[31]);
    let x47 = more(x45, r[46], x37);
    let x49 = less(x47, r[48], x43);
    let x51 = mul(x49, r[50]);
    let x57 = sub(r[13], r[33]);
    let x59 = mul(x57, r[58]);
    let x60 = sub(x59, r[0]);
    let x62 = mul(x51, r[61]);
    let x63 = sub(x62, r[1]);
    let x65 = mul(x37, r[64]);
    let x66 = add(x65, r[2]);
    let x68 = sub(r[67], x66);
    let x69 = add(x37, x43);
    let x71 = mul(x69, r[70]);
    let x72 = add(x71, r[3]);
    let x74 = sub(r[73], x72);
    r[43] = x43;
    r[60] = x60;
    r[63] = x63;
    r[68] = x68;
    r[74] = x74;
}
