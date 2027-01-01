//! Made from `../bells.rs` by its test, with WRITE=1: change that instead.
use synth_dsp::steps::{Written, sums::*};

pub const WRITTEN: Written<1> = Written {
    mark: 0x7879dd7def461873,
    order: &[(0, 0), (3, 3), (4, 4), (1, 1), (2, 2)],
    lists: [sample, round, end],
};

fn sample(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 92] = r.first_chunk_mut().unwrap();
    let x3 = sub(r[1], r[0]);
    let x4 = sub(r[2], r[1]);
    let x36 = mul(r[35], r[32]);
    let x41 = mul(r[40], x3);
    let x44 = less(x4, r[43], x3);
    let x50 = mul(r[49], x44);
    let x57 = mul(r[56], x44);
    r[3] = x3;
    r[36] = x36;
    r[41] = x41;
    r[44] = x44;
    r[50] = x50;
    r[57] = x57;
}

fn round(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 92] = r.first_chunk_mut().unwrap();
    let x9 = add(r[8], r[6]);
    let x10 = sub(r[0], r[7]);
    let x12 = mul(r[6], r[11]);
    let x14 = add(r[13], x12);
    let x16 = mul(r[7], r[15]);
    let x17 = add(r[2], x16);
    let x21 = sub(x9, r[19]);
    let x23 = add(r[22], r[19]);
    let x24 = add(x10, r[20]);
    let x25 = add(x14, r[19]);
    let x27 = sub(r[26], r[19]);
    let x28 = sub(x21, r[19]);
    let x29 = add(x23, r[19]);
    let x30 = add(x17, r[20]);
    let x31 = add(x24, r[20]);
    let x34 = sub(r[33], x30);
    let x37 = sub(x31, r[36]);
    let x39 = add(x29, r[38]);
    let x42 = sub(x37, r[41]);
    let x46 = add(x25, r[45]);
    let x48 = add(x27, r[47]);
    let x51 = sub(x34, r[50]);
    let x53 = add(x28, r[52]);
    let x55 = add(x39, r[54]);
    let x58 = sub(x42, r[57]);
    let x59 = inverse(x46);
    let x60 = mul(x53, x59);
    let x61 = less(x55, x60, x48);
    let x62 = less(x58, x60, x51);
    let x63 = inverse(x61);
    let x64 = mul(x62, x63);
    let x65 = less(x51, x48, x64);
    let x66 = mul(x65, x59);
    let x79 = sub(x66, x64);
    r[46] = x46;
    r[61] = x61;
    r[64] = x64;
    r[66] = x66;
    r[79] = x79;
}

fn end(r: &mut [[f64; 1]]) {
    let r: &mut [[f64; 1]; 92] = r.first_chunk_mut().unwrap();
    let x68 = less(r[44], r[67], r[66]);
    let x70 = less(x68, r[69], r[64]);
    let x72 = mul(x70, r[71]);
    let x74 = less(r[3], r[73], r[64]);
    let x76 = less(x74, r[75], x72);
    let x78 = mul(x76, r[77]);
    let x80 = sub(r[64], x78);
    let x82 = mul(x80, r[81]);
    let x83 = sub(x82, r[0]);
    let x84 = sub(x78, x72);
    let x86 = mul(x84, r[85]);
    let x87 = sub(x86, r[1]);
    let x88 = sub(x72, r[66]);
    let x90 = mul(x88, r[89]);
    let x91 = sub(x90, r[2]);
    r[83] = x83;
    r[87] = x87;
    r[91] = x91;
}
