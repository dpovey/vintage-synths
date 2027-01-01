//! Made from `../bells.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0xa888060b1be58679,
    order: &[(0, 0), (3, 3), (4, 4), (1, 1), (2, 2)],
    lists: [sample, round, end, moved],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 100] = r.first_chunk_mut().unwrap();
    let x24 = sub(r[17], r[16]);
    let x25 = sub(r[18], r[17]);
    let x51 = mul(r[50], r[47]);
    let x56 = mul(r[55], x24);
    let x59 = less(x25, r[58], x24);
    let x64 = mul(r[63], x59);
    let x71 = mul(r[70], x59);
    r[24] = x24;
    r[51] = x51;
    r[56] = x56;
    r[59] = x59;
    r[64] = x64;
    r[71] = x71;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 100] = r.first_chunk_mut().unwrap();
    let x27 = add(r[26], r[4]);
    let x28 = sub(r[16], r[8]);
    let x30 = mul(r[4], r[29]);
    let x32 = add(r[31], x30);
    let x34 = mul(r[8], r[33]);
    let x35 = add(r[18], x34);
    let x36 = sub(x27, r[5]);
    let x38 = add(r[37], r[5]);
    let x39 = add(x28, r[9]);
    let x40 = add(x32, r[5]);
    let x42 = sub(r[41], r[5]);
    let x43 = sub(x36, r[5]);
    let x44 = add(x38, r[5]);
    let x45 = add(x35, r[9]);
    let x46 = add(x39, r[9]);
    let x49 = sub(r[48], x45);
    let x52 = sub(x46, r[51]);
    let x54 = add(x44, r[53]);
    let x57 = sub(x52, r[56]);
    let x22 = add(x40, r[60]);
    let x62 = add(x42, r[61]);
    let x65 = sub(x49, r[64]);
    let x67 = add(x43, r[66]);
    let x69 = add(x54, r[68]);
    let x72 = sub(x57, r[71]);
    let x73 = inverse(x22);
    let x74 = mul(x67, x73);
    let x23 = less(x69, x74, x62);
    let x75 = less(x72, x74, x65);
    let x76 = inverse(x23);
    let x77 = mul(x75, x76);
    let x78 = less(x65, x62, x77);
    let x12 = mul(x78, x73);
    let x13 = sub(x12, x77);
    r[12] = x12;
    r[13] = x13;
    r[22] = x22;
    r[23] = x23;
    r[77] = x77;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 100] = r.first_chunk_mut().unwrap();
    let x80 = less(r[59], r[79], r[12]);
    let x82 = less(x80, r[81], r[77]);
    let x84 = mul(x82, r[83]);
    let x86 = less(r[24], r[85], r[77]);
    let x88 = less(x86, r[87], x84);
    let x90 = mul(x88, r[89]);
    let x91 = sub(r[77], x90);
    let x93 = mul(x91, r[92]);
    let x19 = sub(x93, r[16]);
    let x94 = sub(x90, x84);
    let x96 = mul(x94, r[95]);
    let x20 = sub(x96, r[17]);
    let x97 = sub(x84, r[12]);
    let x99 = mul(x97, r[98]);
    let x21 = sub(x99, r[18]);
    r[19] = x19;
    r[20] = x20;
    r[21] = x21;
}

fn moved(_: &mut [[f64; 1]]) {}
