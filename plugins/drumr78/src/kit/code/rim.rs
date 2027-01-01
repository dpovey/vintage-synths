//! Made from `../struck.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x1e6ba7efe9d1e54a,
    order: &[(4, 4), (0, 0), (3, 5), (5, 6), (6, 3), (1, 1), (2, 2)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 87] = r.first_chunk_mut().unwrap();
    let x26 = add(r[18], r[19]);
    let x33 = mul(r[32], r[31]);
    let x36 = less(r[17], r[35], x26);
    let x38 = more(r[19], r[37], x36);
    let x42 = mul(r[41], x38);
    r[26] = x26;
    r[33] = x33;
    r[36] = x36;
    r[38] = x38;
    r[42] = x42;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 87] = r.first_chunk_mut().unwrap();
    let x28 = add(r[27], r[4]);
    let x24 = add(r[29], r[4]);
    let x30 = sub(r[8], r[16]);
    let x34 = sub(x30, r[33]);
    let x40 = add(x28, r[39]);
    let x43 = sub(r[42], r[8]);
    let x44 = inverse(x24);
    let x45 = mul(r[4], x44);
    let x25 = less(x40, x45, r[4]);
    let x46 = more(x43, x45, x34);
    let x47 = inverse(x25);
    let x48 = mul(x46, x47);
    let x49 = more(x34, r[4], x48);
    let x50 = mul(x49, x44);
    let x12 = sub(x48, x50);
    r[12] = x12;
    r[24] = x24;
    r[25] = x25;
    r[48] = x48;
    r[50] = x50;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 87] = r.first_chunk_mut().unwrap();
    let x52 = more(r[38], r[51], r[48]);
    let x54 = mul(x52, r[53]);
    let x56 = less(r[36], r[55], r[48]);
    let x58 = more(x56, r[57], x54);
    let x60 = mul(x58, r[59]);
    let x62 = less(r[26], r[61], r[48]);
    let x64 = more(x62, r[63], x54);
    let x66 = less(x64, r[65], x60);
    let x68 = mul(x66, r[67]);
    let x73 = sub(r[31], r[50]);
    let x75 = mul(x73, r[74]);
    let x20 = sub(x75, r[16]);
    let x77 = mul(x68, r[76]);
    let x21 = sub(x77, r[17]);
    let x79 = mul(x54, r[78]);
    let x80 = add(x79, r[18]);
    let x22 = sub(r[81], x80);
    let x82 = add(x54, x60);
    let x84 = mul(x82, r[83]);
    let x85 = add(x84, r[19]);
    let x23 = sub(r[86], x85);
    r[20] = x20;
    r[21] = x21;
    r[22] = x22;
    r[23] = x23;
    r[60] = x60;
}

fn moved(_: &mut [[f64; 1]]) {}
